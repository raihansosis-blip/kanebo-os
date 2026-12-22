//! Add MacLock to Hypridle's pre-suspend hook without replacing existing idle settings.
//! Lid-close is covered when logind's lid policy suspends the machine.
//!
//! This is the Rust replacement for the old `enable-sleep-lock.sh`
//! (bash + inline Python): same behaviour, no Python at runtime.

use regex::Regex;
use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

fn config_home() -> PathBuf {
    if let Some(dir) = env::var_os("XDG_CONFIG_HOME").filter(|d| !d.is_empty()) {
        return PathBuf::from(dir);
    }
    let home = env::var_os("HOME").map(PathBuf::from).unwrap_or_default();
    home.join(".config")
}

fn main() {
    if let Err(err) = run() {
        eprintln!("enable-sleep-lock: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let cfg_home = config_home();
    let hypr_dir = cfg_home.join("hypr");
    let path = hypr_dir.join("hypridle.conf");
    let lock_cmd = format!(
        "sh {}/quickshell/MacLock/lock-via-ipc.sh",
        cfg_home.display()
    );
    fs::create_dir_all(&hypr_dir)?;

    let original = fs::read_to_string(&path).unwrap_or_default();
    let changed = update_conf(&original, &lock_cmd);

    if changed != original {
        let backup = PathBuf::from(format!("{}.macshell-backup", path.display()));
        if path.exists() && !backup.exists() {
            fs::write(&backup, &original)?;
        }
        write_atomic(&path, &changed)?;
    }

    // MacShell starts Hypridle itself; restart it so the newly written hook takes effect.
    if which("hypridle") {
        let _ = Command::new("pkill").args(["-x", "hypridle"]).status();
        let _ = Command::new("hypridle")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    Ok(())
}

/// Mirror of the old Python: make sure `general { before_sleep_cmd = ... }`
/// contains the lock command, keeping everything else in the file as it is.
fn update_conf(original: &str, lock_cmd: &str) -> String {
    if original.contains(lock_cmd) {
        return original.to_string();
    }

    let general = Regex::new(r"^\s*general\s*\{\s*(?:#.*)?$").unwrap();
    let hook = Regex::new(r"^\s*before_sleep_cmd\s*=").unwrap();
    let value = Regex::new(r"^(\s*before_sleep_cmd\s*=\s*)(.*?)(\s+#.*)?$").unwrap();

    let mut lines: Vec<String> = original.lines().map(str::to_string).collect();
    let mut start = None;
    let mut end = None;
    let mut depth = 0i32;

    for (i, line) in lines.iter().enumerate() {
        if start.is_none() && general.is_match(line) {
            start = Some(i);
            depth = 1;
            continue;
        }
        if start.is_some() {
            let code = line.split('#').next().unwrap_or("");
            depth += code.matches('{').count() as i32 - code.matches('}').count() as i32;
            if depth <= 0 {
                end = Some(i);
                break;
            }
        }
    }

    match start {
        None => {
            if !original.is_empty() && !original.ends_with('\n') {
                lines.push(String::new());
            }
            lines.push("general {".to_string());
            lines.push(format!("    before_sleep_cmd = {lock_cmd}"));
            lines.push("}".to_string());
        }
        Some(start) => {
            let end = match end {
                Some(end) => end,
                None => {
                    lines.push("}".to_string());
                    lines.len() - 1
                }
            };
            match (start + 1..end).find(|&i| hook.is_match(&lines[i])) {
                None => lines.insert(end, format!("    before_sleep_cmd = {lock_cmd}")),
                Some(i) => {
                    let line = lines[i].clone();
                    match value.captures(&line) {
                        Some(caps) => {
                            let existing = caps.get(2).map(|m| m.as_str().trim()).unwrap_or("");
                            let suffix = caps.get(3).map(|m| m.as_str()).unwrap_or("");
                            let combined = if existing.is_empty() {
                                lock_cmd.to_string()
                            } else {
                                format!("{existing}; {lock_cmd}")
                            };
                            lines[i] = format!("{}{}{}", &caps[1], combined, suffix);
                        }
                        None => lines[i] = format!("    before_sleep_cmd = {lock_cmd}"),
                    }
                }
            }
        }
    }

    format!("{}\n", lines.join("\n").trim_end())
}

/// Write through a temporary file in the same directory, then rename it over the
/// target so a crash can never leave a half-written hypridle.conf behind.
fn write_atomic(path: &Path, contents: &str) -> std::io::Result<()> {
    let dir = path.parent().unwrap_or_else(|| Path::new("."));
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = dir.join(format!(".hypridle.{}.{stamp}", std::process::id()));
    {
        let mut file = fs::File::create(&tmp)?;
        file.write_all(contents.as_bytes())?;
        file.sync_all()?;
    }
    if let Err(err) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(err);
    }
    Ok(())
}

fn which(cmd: &str) -> bool {
    env::var_os("PATH")
        .map(|paths| env::split_paths(&paths).any(|dir| dir.join(cmd).is_file()))
        .unwrap_or(false)
}
