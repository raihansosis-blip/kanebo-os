use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime};

use regex::Regex;
use regex::bytes::Regex as BytesRegex;
use serde_json::Value;

const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36";

fn get_track_id(raw: &str) -> Option<String> {
    let raw = raw.trim();
    let re_uri = Regex::new(r"spotify:track:([a-zA-Z0-9]{22})").unwrap();
    if let Some(c) = re_uri.captures(raw) {
        return c.get(1).map(|m| m.as_str().to_string());
    }
    let re_full = Regex::new(r"^[a-zA-Z0-9]{22}$").unwrap();
    if re_full.is_match(raw) {
        return Some(raw.to_string());
    }
    let re_url = Regex::new(r"track/([a-zA-Z0-9]{22})").unwrap();
    if let Some(c) = re_url.captures(raw) {
        return c.get(1).map(|m| m.as_str().to_string());
    }
    None
}

fn discover_spotify_track_id() -> Option<String> {
    let players = Command::new("playerctl").arg("-l").output().ok()?;
    let stdout = String::from_utf8_lossy(&players.stdout);
    for player in stdout.lines() {
        if !player.to_lowercase().contains("spotify") {
            continue;
        }
        let result = Command::new("playerctl")
            .args(["-p", player, "metadata", "xesam:url"])
            .output();
        if let Ok(result) = result {
            if let Some(id) = get_track_id(&String::from_utf8_lossy(&result.stdout)) {
                return Some(id);
            }
        }
    }
    None
}

fn log_err(cache_dir: &str, msg: &str) {
    if fs::create_dir_all(cache_dir).is_ok() {
        if let Ok(mut f) = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(Path::new(cache_dir).join("last-error.log"))
        {
            let _ = writeln!(f, "{}", msg);
        }
    }
}

fn expand_home(path: &str) -> String {
    if let Some(rest) = path.strip_prefix("~/") {
        if let Ok(home) = env::var("HOME") {
            return format!("{}/{}", home.trim_end_matches('/'), rest);
        }
    } else if path == "~" {
        if let Ok(home) = env::var("HOME") {
            return home;
        }
    }
    path.to_string()
}

fn read_sp_dc() -> String {
    if let Ok(v) = env::var("SP_DC") {
        let v = v.trim();
        if !v.is_empty() {
            return v.to_string();
        }
    }
    fs::read_to_string(expand_home("~/.config/maclock/sp_dc"))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn varint(mut n: u64) -> Vec<u8> {
    let mut out = Vec::new();
    loop {
        let mut b = (n & 0x7F) as u8;
        n >>= 7;
        if n != 0 {
            b |= 0x80;
        }
        out.push(b);
        if n == 0 {
            return out;
        }
    }
}

fn ld(tag: u8, payload: &[u8]) -> Vec<u8> {
    let mut out = vec![(tag << 3) | 2];
    out.extend_from_slice(&varint(payload.len() as u64));
    out.extend_from_slice(payload);
    out
}

fn get_token(cache_dir: &str, ua: &str) -> Option<String> {
    let sp_dc = read_sp_dc();
    let url = "https://open.spotify.com/get_access_token?reason=transport&productType=web_player";
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .build();
    let mut req = agent
        .get(url)
        .set("User-Agent", ua)
        .set("App-Platform", "WebPlayer")
        .set("Accept", "application/json");
    if !sp_dc.is_empty() {
        req = req.set("Cookie", &format!("sp_dc={}", sp_dc));
    }
    match req.call() {
        Ok(resp) => {
            let body = resp.into_string().unwrap_or_default();
            let data: Value = serde_json::from_str(&body).unwrap_or(Value::Null);
            if let Some(token) = data.get("accessToken").and_then(|v| v.as_str()) {
                if !token.is_empty() {
                    return Some(token.to_string());
                }
            }
            log_err(cache_dir, "token: no accessToken in response");
        }
        Err(e) => {
            log_err(
                cache_dir,
                &format!(
                    "token request failed: {} (sp_dc {})",
                    e,
                    if sp_dc.is_empty() { "not set" } else { "set" }
                ),
            );
        }
    }
    None
}

fn fetch_canvas(track_id: &str, cache_dir: &str) -> Option<String> {
    let _ = fs::create_dir_all(cache_dir);
    let video_path = Path::new(cache_dir)
        .join(format!("{}.mp4", track_id))
        .to_string_lossy()
        .into_owned();
    if let Ok(meta) = fs::metadata(&video_path) {
        if meta.len() > 1000 {
            return Some(video_path);
        }
    }
    let miss = Path::new(cache_dir)
        .join(format!("{}.none", track_id))
        .to_string_lossy()
        .into_owned();
    if let Ok(meta) = fs::metadata(&miss) {
        if let Ok(modified) = meta.modified() {
            if let Ok(age) = SystemTime::now().duration_since(modified) {
                if age.as_secs() < 7 * 86400 {
                    return None;
                }
            }
        }
    }

    let token = get_token(cache_dir, UA)?;
    let entity = ld(1, format!("spotify:track:{}", track_id).as_bytes());
    let payload = ld(1, &entity);
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(8))
        .build();
    let resp = agent
        .post("https://spclient.wg.spotify.com/canvaz-cache/v0/canvases")
        .set("User-Agent", "Spotify/8.9.0 Android/34 (Pixel 8)")
        .set("Content-Type", "application/x-protobuf")
        .set("Accept", "application/protobuf")
        .set("Authorization", &format!("Bearer {}", token))
        .send_bytes(&payload);
    let body = match resp {
        Ok(resp) => match resp.into_reader().bytes().collect::<Result<Vec<u8>, _>>() {
            Ok(b) => b,
            Err(e) => {
                log_err(cache_dir, &format!("canvaz request failed: {}", e));
                return None;
            }
        },
        Err(e) => {
            log_err(cache_dir, &format!("canvaz request failed: {}", e));
            return None;
        }
    };
    let re_mp4 = BytesRegex::new(r"https?://[a-zA-Z0-9\.\-\/_]+\.mp4").unwrap();
    let canvas_url = match re_mp4.find(&body) {
        Some(m) => String::from_utf8_lossy(m.as_bytes()).into_owned(),
        None => {
            let _ = fs::File::create(&miss);
            return None;
        }
    };

    let dl_agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(15))
        .build();
    match dl_agent.get(&canvas_url).set("User-Agent", UA).call() {
        Ok(resp) => {
            let content = match resp.into_reader().bytes().collect::<Result<Vec<u8>, _>>() {
                Ok(b) => b,
                Err(e) => {
                    log_err(cache_dir, &format!("canvas download failed: {}", e));
                    return None;
                }
            };
            if content.len() > 1000 {
                let tmp_path: PathBuf = PathBuf::from(format!("{}.tmp", video_path));
                if fs::write(&tmp_path, &content).is_err() {
                    return None;
                }
                if fs::rename(&tmp_path, &video_path).is_err() {
                    return None;
                }
                return Some(video_path);
            }
        }
        Err(e) => {
            log_err(cache_dir, &format!("canvas download failed: {}", e));
        }
    }
    None
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        return;
    }
    let raw = args[1].trim();
    let track_id = get_track_id(raw).or_else(discover_spotify_track_id);
    let cache_dir = if args.len() > 2 && !args[2].trim().is_empty() {
        args[2].trim().to_string()
    } else {
        expand_home("~/.cache/maclock/canvas")
    };
    let track_id = match track_id {
        Some(id) => id,
        None => return,
    };
    if let Some(video_path) = fetch_canvas(&track_id, &cache_dir) {
        if Path::new(&video_path).exists() {
            println!("{}", video_path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn track_id_parsing() {
        assert_eq!(
            get_track_id("spotify:track:4cOdK2wGLETKBW3PvgPWqT").as_deref(),
            Some("4cOdK2wGLETKBW3PvgPWqT")
        );
        assert_eq!(
            get_track_id("https://open.spotify.com/track/4cOdK2wGLETKBW3PvgPWqT?si=x").as_deref(),
            Some("4cOdK2wGLETKBW3PvgPWqT")
        );
        assert_eq!(
            get_track_id(" 4cOdK2wGLETKBW3PvgPWqT ").as_deref(),
            Some("4cOdK2wGLETKBW3PvgPWqT")
        );
        assert_eq!(get_track_id("spotify:album:4cOdK2wGLETKBW3PvgPWqT"), None);
    }

    #[test]
    fn protobuf_encoding() {
        assert_eq!(varint(0), vec![0]);
        assert_eq!(varint(127), vec![127]);
        assert_eq!(varint(128), vec![0x80, 0x01]);
        assert_eq!(ld(1, b"abc"), vec![0x0a, 3, b'a', b'b', b'c']);
    }
}
