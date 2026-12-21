use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Duration;

use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

const UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/128.0.0.0 Safari/537.36";

#[derive(Serialize, Deserialize)]
struct LyricLine {
    t: i64,
    text: String,
}

#[derive(Serialize, Deserialize)]
struct LyricsResult {
    plain: String,
    lines: Vec<LyricLine>,
    source: String,
}

fn decode_entity(body: &str) -> Option<String> {
    if let Some(rest) = body.strip_prefix('#') {
        let code = if let Some(hex) = rest.strip_prefix('x').or_else(|| rest.strip_prefix('X')) {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            rest.parse::<u32>().ok()?
        };
        if code == 0 {
            return Some("\u{FFFD}".to_string());
        }
        return char::from_u32(code).map(|c| c.to_string());
    }
    let s = match body {
        "amp" => "&",
        "lt" => "<",
        "gt" => ">",
        "quot" => "\"",
        "apos" => "'",
        "nbsp" => "\u{a0}",
        "ndash" => "–",
        "mdash" => "—",
        "hellip" => "…",
        "rsquo" => "’",
        "lsquo" => "‘",
        "rdquo" => "”",
        "ldquo" => "“",
        "copy" => "©",
        "reg" => "®",
        "trade" => "™",
        _ => return None,
    };
    Some(s.to_string())
}

fn decode_entities(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < s.len() {
        if bytes[i] == b'&' {
            if let Some(rel) = s[i + 1..].find(';') {
                let semi = i + 1 + rel;
                let body = &s[i + 1..semi];
                if body.len() <= 32 && !body.is_empty() {
                    if let Some(decoded) = decode_entity(body) {
                        out.push_str(&decoded);
                        i = semi + 1;
                        continue;
                    }
                }
            }
        }
        let ch = s[i..].chars().next().unwrap();
        out.push(ch);
        i += ch.len_utf8();
    }
    out
}

fn find_tag_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    let mut quote: Option<u8> = None;
    while i < bytes.len() {
        let b = bytes[i];
        if let Some(q) = quote {
            if b == q {
                quote = None;
            }
        } else if b == b'"' || b == b'\'' {
            quote = Some(b);
        } else if b == b'>' {
            return i;
        }
        i += 1;
    }
    bytes.len()
}

fn is_ignore_tag(tag: &str) -> bool {
    matches!(tag, "script" | "style" | "header" | "nav" | "footer")
}

struct GeniusLyricsParser {
    in_lyrics_container: usize,
    lyrics_parts: Vec<String>,
    current_ignore: usize,
}

impl GeniusLyricsParser {
    fn new() -> Self {
        Self {
            in_lyrics_container: 0,
            lyrics_parts: Vec::new(),
            current_ignore: 0,
        }
    }

    fn handle_starttag(&mut self, tag: &str, attrs: &[(String, String)]) {
        if is_ignore_tag(tag) {
            self.current_ignore += 1;
            return;
        }
        let mut is_container = false;
        for (k, v) in attrs {
            if k == "data-lyrics-container" && v == "true" {
                is_container = true;
            } else if k == "class" && v.contains("Lyrics__Container") {
                is_container = true;
            }
        }
        if is_container {
            self.in_lyrics_container += 1;
        } else if self.in_lyrics_container > 0 && matches!(tag, "br" | "p" | "div") {
            self.lyrics_parts.push("\n".to_string());
        }
    }

    fn handle_endtag(&mut self, tag: &str) {
        if is_ignore_tag(tag) {
            self.current_ignore = self.current_ignore.saturating_sub(1);
            return;
        }
        if self.in_lyrics_container > 0 && matches!(tag, "p" | "div") {
            self.lyrics_parts.push("\n".to_string());
        }
    }

    fn handle_data(&mut self, data: &str) {
        if self.current_ignore > 0 {
            return;
        }
        if self.in_lyrics_container > 0 {
            self.lyrics_parts.push(data.to_string());
        }
    }

    fn feed(&mut self, html: &str) {
        let bytes = html.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            if bytes[i] != b'<' {
                let mut next = i + 1;
                while next < bytes.len() && bytes[next] != b'<' {
                    next += 1;
                }
                let text = decode_entities(&html[i..next]);
                self.handle_data(&text);
                i = next;
                continue;
            }
            if html[i..].starts_with("<!--") {
                match html[i + 4..].find("-->") {
                    Some(rel) => i = i + 4 + rel + 3,
                    None => i = bytes.len(),
                }
                continue;
            }
            if html[i..].starts_with("<!") || html[i..].starts_with("<?") {
                match html[i..].find('>') {
                    Some(rel) => i = i + rel + 1,
                    None => i = bytes.len(),
                }
                continue;
            }
            if html[i..].starts_with("</") {
                let end = match html[i..].find('>') {
                    Some(rel) => i + rel,
                    None => bytes.len(),
                };
                let raw = &html[i + 2..end];
                let name: String = raw
                    .trim()
                    .chars()
                    .take_while(|c| !c.is_whitespace())
                    .collect();
                self.handle_endtag(&name.to_ascii_lowercase());
                i = (end + 1).min(bytes.len());
                continue;
            }
            let end = find_tag_end(bytes, i + 1);
            let inner = &html[i + 1..end];
            let trimmed_end = inner.trim_end();
            let self_closing = trimmed_end.ends_with('/');
            let inner = if self_closing {
                trimmed_end[..trimmed_end.len() - 1].trim_end()
            } else {
                inner
            };
            let name_end = inner
                .char_indices()
                .find(|(_, c)| c.is_whitespace() || *c == '/' || *c == '>')
                .map(|(idx, _)| idx)
                .unwrap_or(inner.len());
            let tag = inner[..name_end].to_ascii_lowercase();
            if tag.is_empty() {
                self.handle_data("<");
                i += 1;
                continue;
            }
            let attrs = parse_attrs(&inner[name_end..]);
            self.handle_starttag(&tag, &attrs);
            if self_closing {
                self.handle_endtag(&tag);
            }
            i = (end + 1).min(bytes.len());
        }
    }

    fn get_lyrics(&self) -> String {
        let text = self.lyrics_parts.concat();
        let mut cleaned: Vec<String> = Vec::new();
        for line in text.split('\n') {
            let s = line.trim();
            if !s.is_empty() {
                cleaned.push(s.to_string());
            } else if !cleaned.is_empty() && !cleaned.last().unwrap().is_empty() {
                cleaned.push(String::new());
            }
        }
        cleaned.join("\n").trim().to_string()
    }
}

fn parse_attrs(rest: &str) -> Vec<(String, String)> {
    let bytes = rest.as_bytes();
    let mut attrs = Vec::new();
    let mut p = 0;
    while p < bytes.len() {
        while p < bytes.len()
            && (bytes[p].is_ascii_whitespace() || bytes[p] == b'/' || bytes[p] == b'>')
        {
            p += 1;
        }
        if p >= bytes.len() {
            break;
        }
        let start = p;
        while p < bytes.len()
            && !bytes[p].is_ascii_whitespace()
            && bytes[p] != b'='
            && bytes[p] != b'/'
            && bytes[p] != b'>'
        {
            p += 1;
        }
        if p == start {
            p += 1;
            continue;
        }
        let name = rest[start..p].to_ascii_lowercase();
        while p < bytes.len() && bytes[p].is_ascii_whitespace() {
            p += 1;
        }
        let mut value = String::new();
        if p < bytes.len() && bytes[p] == b'=' {
            p += 1;
            while p < bytes.len() && bytes[p].is_ascii_whitespace() {
                p += 1;
            }
            if p < bytes.len() && (bytes[p] == b'"' || bytes[p] == b'\'') {
                let q = bytes[p];
                p += 1;
                let vstart = p;
                while p < bytes.len() && bytes[p] != q {
                    p += 1;
                }
                value = decode_entities(&rest[vstart..p]);
                if p < bytes.len() {
                    p += 1;
                }
            } else {
                let vstart = p;
                while p < bytes.len()
                    && !bytes[p].is_ascii_whitespace()
                    && bytes[p] != b'>'
                {
                    p += 1;
                }
                value = decode_entities(&rest[vstart..p]);
            }
        }
        attrs.push((name, value));
    }
    attrs
}

fn http_get(url: &str, timeout_secs: u64, headers: &[(&str, &str)]) -> Option<String> {
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(timeout_secs))
        .build();
    let mut req = agent
        .get(url)
        .set("Accept", "*/*")
        .set("Accept-Language", "en-US,en;q=0.9")
        .set("Accept-Encoding", "identity");
    for (k, v) in headers {
        req = req.set(k, v);
    }
    match req.call() {
        Ok(resp) => resp.into_string().ok(),
        Err(_) => None,
    }
}

fn clean_title(title: &str) -> String {
    let re_brackets = Regex::new(r"[\(\[][^\)\]]*[\)\]]").unwrap();
    let t = re_brackets.replace_all(title, "");
    let re_dash = Regex::new(r" - .*$").unwrap();
    let t = re_dash.replace_all(&t, "");
    t.trim().to_string()
}

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        let c = *b;
        if c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_' | b'.' | b'~' | b'/') {
            out.push(c as char);
        } else {
            out.push_str(&format!("%{:02X}", c));
        }
    }
    out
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

fn fetch_genius_lyrics(artist: &str, title: &str, cache_dir: &str) -> Option<LyricsResult> {
    let _ = fs::create_dir_all(cache_dir);
    let key_source = format!("{}_{}", artist, title).to_lowercase();
    let re_key = Regex::new(r"[^a-zA-Z0-9]").unwrap();
    let key_clean = re_key.replace_all(&key_source, "_");
    let cache_key: String = key_clean.chars().take(32).collect();
    let cache_file: PathBuf = PathBuf::from(cache_dir).join(format!("genius_{}.json", cache_key));

    if let Ok(meta) = fs::metadata(&cache_file) {
        if meta.len() > 10 {
            if let Ok(text) = fs::read_to_string(&cache_file) {
                if let Ok(parsed) = serde_json::from_str::<LyricsResult>(&text) {
                    return Some(parsed);
                }
            }
        }
    }

    let query = format!("{} {}", artist, clean_title(title)).trim().to_string();
    let search_url = format!(
        "https://genius.com/api/search/multi?q={}",
        percent_encode(&query)
    );
    let headers = [("User-Agent", UA)];
    let search_body = http_get(&search_url, 7, &headers)?;
    let data: Value = serde_json::from_str(&search_body).ok()?;
    let sections = data
        .get("response")?
        .get("sections")?
        .as_array()?;
    let mut song_path: Option<String> = None;
    for sec in sections {
        if sec.get("type").and_then(|v| v.as_str()) == Some("song") {
            let hits = sec.get("hits").and_then(|v| v.as_array());
            if let Some(hits) = hits {
                if !hits.is_empty() {
                    song_path = hits[0]
                        .get("result")
                        .and_then(|r| r.get("path"))
                        .and_then(|p| p.as_str())
                        .map(|s| s.to_string());
                }
                break;
            }
        }
    }
    let song_path = song_path?;
    let song_url = format!("https://genius.com{}", song_path);
    let html = http_get(&song_url, 8, &headers)?;

    let mut parser = GeniusLyricsParser::new();
    parser.feed(&html);
    let mut lyrics_text = parser.get_lyrics();

    if lyrics_text.is_empty() || lyrics_text.chars().count() < 20 {
        let re_container =
            Regex::new(r#"(?s)<div[^>]*data-lyrics-container="true"[^>]*>(.*?)</div>"#).unwrap();
        let containers: Vec<String> = re_container
            .captures_iter(&html)
            .filter_map(|c| c.get(1).map(|m| m.as_str().to_string()))
            .collect();
        if !containers.is_empty() {
            let mut raw = containers.join("\n");
            let re_br = Regex::new(r"(?i)<br\s*/?>").unwrap();
            raw = re_br.replace_all(&raw, "\n").into_owned();
            let re_tag = Regex::new(r"<[^>]+>").unwrap();
            raw = re_tag.replace_all(&raw, "").into_owned();
            lyrics_text = raw.trim().to_string();
        }
    }

    if !lyrics_text.is_empty() && lyrics_text.chars().count() >= 20 {
        let lines_data: Vec<LyricLine> = lyrics_text
            .split('\n')
            .filter_map(|l| {
                let s = l.trim();
                if s.is_empty() {
                    None
                } else {
                    Some(LyricLine {
                        t: -1,
                        text: s.to_string(),
                    })
                }
            })
            .collect();
        let result = LyricsResult {
            plain: lyrics_text,
            lines: lines_data,
            source: "genius".to_string(),
        };
        if let Ok(serialized) = serde_json::to_string(&result) {
            let _ = fs::write(&cache_file, serialized);
        }
        return Some(result);
    }
    None
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 3 {
        println!("{{}}");
        return;
    }
    let artist = args[1].trim();
    let title = args[2].trim();
    let cache_dir = if args.len() > 3 && !args[3].trim().is_empty() {
        args[3].trim().to_string()
    } else {
        expand_home("~/.cache/macshell/lyrics")
    };
    match fetch_genius_lyrics(artist, title, &cache_dir) {
        Some(result) => {
            println!(
                "{}",
                serde_json::to_string(&result).unwrap_or_else(|_| "{}".to_string())
            );
        }
        None => println!("{{}}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_title_strips_extras() {
        assert_eq!(clean_title("Song (feat. Guest)"), "Song");
        assert_eq!(clean_title("Song [Remastered] - Live"), "Song");
        assert_eq!(clean_title("Plain Title"), "Plain Title");
    }

    #[test]
    fn parser_extracts_lyrics_and_skips_chrome() {
        let html = r#"<html><body><header>header text</header>
            <div data-lyrics-container="true">Line one<br>Line&nbsp;two<p>Para</p></div>
            <footer>footer text</footer></body></html>"#;
        let mut parser = GeniusLyricsParser::new();
        parser.feed(html);
        assert_eq!(parser.get_lyrics(), "Line one\nLine\u{a0}two\nPara");
    }

    #[test]
    fn percent_encoding_matches_quote() {
        assert_eq!(percent_encode("A B/C~"), "A%20B/C~");
    }
}
