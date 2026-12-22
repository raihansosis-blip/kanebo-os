use std::env;
use std::fs;
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

const RESET: &str = "\x1b[0m";
const CYAN: &str = "\x1b[1;36m";
const BLUE: &str = "\x1b[1;34m";
const MAGENTA: &str = "\x1b[1;35m";
const WHITE: &str = "\x1b[1;37m";

const ART: [(&str, &str); 10] = [
    (CYAN, "    ╔═════════════╗"),
    (CYAN, "    ║   ██╗  ██╗  ║"),
    (CYAN, "    ║   ██║ ██╔╝  ║"),
    (BLUE, "    ║   █████╔╝   ║"),
    (BLUE, "    ║   ██╔═██╗   ║"),
    (MAGENTA, "    ║   ██║  ██╗  ║"),
    (MAGENTA, "    ║   ╚═╝  ╚═╝  ║"),
    (CYAN, "    ╚═════════════╝"),
    (WHITE, "       K A N E B O "),
    (WHITE, "     ~ Kanebo OS ~ "),
];

fn has_cmd(name: &str) -> bool {
    if name.contains('/') {
        return is_exec(Path::new(name));
    }
    if let Some(paths) = env::var_os("PATH") {
        for dir in env::split_paths(&paths) {
            if is_exec(&dir.join(name)) {
                return true;
            }
        }
    }
    false
}

fn process_names() -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir("/proc") {
        for entry in entries.flatten() {
            let name = entry.file_name();
            let Some(pid) = name.to_str().and_then(|name| name.parse::<u32>().ok()) else {
                continue;
            };
            if let Ok(comm) = fs::read_to_string(format!("/proc/{pid}/comm")) {
                names.push(comm.trim().to_string());
            }
        }
    }
    names
}

fn is_exec(path: &Path) -> bool {
    fs::metadata(path)
        .map(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
        .unwrap_or(false)
}

fn cmd_out(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if out.status.success() {
        Some(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        None
    }
}

fn read_trim(path: &str) -> Option<String> {
    fs::read_to_string(path).ok().map(|s| s.trim().to_string())
}

fn env_nonempty(key: &str) -> Option<String> {
    match env::var(key) {
        Ok(v) if !v.is_empty() => Some(v),
        _ => None,
    }
}

fn os_name() -> String {
    if let Ok(text) = fs::read_to_string("/etc/os-release") {
        let mut name = None;
        let mut pretty = None;
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let v = v.trim();
                let v = if v.len() >= 2
                    && ((v.starts_with('"') && v.ends_with('"'))
                        || (v.starts_with('\'') && v.ends_with('\'')))
                {
                    &v[1..v.len() - 1]
                } else {
                    v
                };
                if k == "PRETTY_NAME" && !v.is_empty() {
                    pretty = Some(v.to_string());
                } else if k == "NAME" && !v.is_empty() {
                    name = Some(v.to_string());
                }
            }
        }
        if let Some(v) = pretty.or(name) {
            return v;
        }
        return "Linux".to_string();
    }
    cmd_out("uname", &["-s"])
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Linux".to_string())
}

fn host_name() -> String {
    let mut host = String::new();
    if fs::read_to_string("/sys/devices/virtual/dmi/id/product_name").is_ok() {
        let vendor = read_trim("/sys/devices/virtual/dmi/id/sys_vendor").unwrap_or_default();
        let product =
            read_trim("/sys/devices/virtual/dmi/id/product_name").unwrap_or_default();
        host = format!("{} {}", vendor, product).trim().to_string();
    } else if let Ok(bytes) = fs::read("/proc/device-tree/model") {
        host = String::from_utf8_lossy(&bytes).replace('\0', "");
    }
    if host.is_empty() {
        host = cmd_out("uname", &["-n"])
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
    }
    host
}

fn packages() -> String {
    // Reading the local database is much faster than running `pacman -Qq`.
    if let Ok(entries) = fs::read_dir("/var/lib/pacman/local") {
        let n = entries.flatten().filter(|entry| entry.path().is_dir()).count();
        if n > 0 {
            return format!("{} (pacman)", n);
        }
    }
    if has_cmd("pacman") {
        let out = cmd_out("pacman", &["-Qq"]).unwrap_or_default();
        let n = out.lines().count();
        return format!("{} (pacman)", n);
    }
    "unknown".to_string()
}

fn display_res() -> String {
    let mut res = String::new();
    if env_nonempty("DISPLAY").is_some() && has_cmd("xrandr") {
        if let Some(out) = cmd_out("xrandr", &[]) {
            for line in out.lines() {
                if line.contains('*') {
                    if let Some(tok) = line.split_whitespace().next() {
                        res = tok.to_string();
                    }
                    break;
                }
            }
        }
    } else if env_nonempty("WAYLAND_DISPLAY").is_some() && has_cmd("swaymsg") {
        if let Some(out) = cmd_out("swaymsg", &["-t", "get_outputs"]) {
            for line in out.lines() {
                let sep = match (line.find("Current mode: "), line.find("current mode: ")) {
                    (Some(a), Some(b)) => Some(a.min(b)),
                    (Some(a), None) => Some(a),
                    (None, Some(b)) => Some(b),
                    (None, None) => None,
                };
                if let Some(idx) = sep {
                    let sep_len = if line[idx..].starts_with("Current") {
                        "Current mode: ".len()
                    } else {
                        "current mode: ".len()
                    };
                    let tail = &line[idx + sep_len..];
                    let val = match tail.find(" @") {
                        Some(i) => &tail[..i],
                        None => tail,
                    };
                    let val = val.trim();
                    if !val.is_empty() {
                        res = val.to_string();
                        break;
                    }
                }
            }
        }
    } else if env_nonempty("WAYLAND_DISPLAY").is_some() && has_cmd("hyprctl") {
        if let Some(out) = cmd_out("hyprctl", &["monitors"]) {
            for line in out.lines() {
                let t = line.trim_start();
                let bytes = t.as_bytes();
                let mut i = 0;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == 0 || i >= bytes.len() || bytes[i] != b'x' {
                    continue;
                }
                i += 1;
                let d0 = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                if i == d0 || i >= bytes.len() || bytes[i] != b'@' {
                    continue;
                }
                if let Some(tok) = t.split_whitespace().next() {
                    res = tok.to_string();
                    break;
                }
            }
        }
    }
    if res.is_empty() {
        if let Ok(rd) = fs::read_dir("/sys/class/drm") {
            let mut names: Vec<String> = rd
                .filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| n.starts_with("card") && n.contains('-'))
                .collect();
            names.sort();
            for name in names {
                let path = format!("/sys/class/drm/{}/modes", name);
                if let Ok(text) = fs::read_to_string(&path) {
                    if let Some(tok) = text
                        .lines()
                        .find(|l| !l.trim().is_empty())
                        .and_then(|l| l.split_whitespace().next())
                    {
                        res = tok.to_string();
                        break;
                    }
                }
            }
        }
    }
    if res.is_empty() {
        let stty = Command::new("stty")
            .arg("size")
            .stdin(Stdio::inherit())
            .stderr(Stdio::null())
            .output();
        if let Ok(out) = stty {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout);
                let mut it = s.split_whitespace();
                if let (Some(rows), Some(cols)) = (it.next(), it.next()) {
                    res = format!("{}x{} (TTY)", cols, rows);
                }
            }
        }
    }
    if res.is_empty() {
        res = "Headless / Unknown".to_string();
    }
    res
}

fn wm_de() -> String {
    let mut wm = env_nonempty("XDG_CURRENT_DESKTOP")
        .or_else(|| env_nonempty("DESKTOP_SESSION"))
        .unwrap_or_default();
    if wm.is_empty() && has_cmd("pgrep") {
        let procs = [
            "hyprland",
            "mango",
            "sway",
            "gnome-shell",
            "plasmashell",
            "kwin_wayland",
            "kwin_x11",
            "i3",
            "bspwm",
            "openbox",
            "xfwm4",
            "awesome",
            "dwm",
            "qtile",
            "river",
            "labwc",
            "wayfire",
        ];
        let running = process_names();
        for p in procs {
            if running.iter().any(|name| name == p) {
                wm = p.to_string();
                break;
            }
        }
    }
    if wm.is_empty() {
        if env_nonempty("DISPLAY").is_none() && env_nonempty("WAYLAND_DISPLAY").is_none() {
            let term = env_nonempty("TERM").unwrap_or_else(|| "linux".to_string());
            wm = format!("TTY ({})", term);
        } else {
            wm = "Unknown".to_string();
        }
    }
    wm
}

fn cpu() -> String {
    let mut model = String::new();
    if let Ok(text) = fs::read_to_string("/proc/cpuinfo") {
        for line in text.lines() {
            if line.starts_with("model name") {
                if let Some((_, v)) = line.split_once(": ") {
                    model = v.to_string();
                }
                break;
            }
        }
    }
    if model.is_empty() {
        model = cmd_out("uname", &["-m"])
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
    }
    let cores = std::thread::available_parallelism()
        .map(|n| n.get().to_string())
        .unwrap_or_else(|_| "1".to_string());
    format!("{} ({})", model, cores)
}

fn gpu() -> String {
    let mut gpu = String::new();
    if gpu.is_empty() {
        if let Ok(rd) = fs::read_dir("/sys/class/drm") {
            let mut names: Vec<String> = rd
                .filter_map(|e| e.ok())
                .filter_map(|e| e.file_name().into_string().ok())
                .filter(|n| n.starts_with("card"))
                .collect();
            names.sort();
            for name in names {
                let path = format!("/sys/class/drm/{}/device/uevent", name);
                if let Ok(text) = fs::read_to_string(&path) {
                    let mut pci = String::new();
                    let mut drv = String::new();
                    for line in text.lines() {
                        if let Some(v) = line.strip_prefix("PCI_ID=") {
                            pci = v.trim().to_string();
                        } else if let Some(v) = line.strip_prefix("DRIVER=") {
                            drv = v.trim().to_string();
                        }
                    }
                    if !pci.is_empty() {
                        gpu = if drv.is_empty() {
                            pci
                        } else {
                            format!("{} ({})", pci, drv)
                        };
                        break;
                    }
                }
            }
        }
    }
    if gpu.is_empty() {
        gpu = "Unknown / Virtual".to_string();
    }
    if gpu.is_empty() && has_cmd("lspci") {
        if let Some(out) = cmd_out("lspci", &[]) {
            let mut parts = Vec::new();
            for line in out.lines() {
                let lower = line.to_lowercase();
                if lower.contains("vga") || lower.contains("3d") || lower.contains("display") {
                    let val = match line.find(':') {
                        Some(i) if line[i + 1..].starts_with(' ') => &line[i + 2..],
                        _ => line,
                    };
                    parts.push(val.to_string());
                }
            }
            if !parts.is_empty() {
                gpu = parts.join(", ");
            }
        }
    }
    gpu
}

fn memory() -> String {
    let mut total: f64 = 0.0;
    let mut avail: f64 = 0.0;
    if let Ok(text) = fs::read_to_string("/proc/meminfo") {
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("MemTotal:") {
                if let Some(tok) = v.split_whitespace().next() {
                    total = tok.parse().unwrap_or(0.0);
                }
            } else if let Some(v) = line.strip_prefix("MemAvailable:") {
                if let Some(tok) = v.split_whitespace().next() {
                    avail = tok.parse().unwrap_or(0.0);
                }
            }
        }
    }
    if total > 0.0 {
        let used = total - avail;
        let pct = used / total * 100.0;
        if total >= 1048576.0 {
            format!(
                "{:.1} GiB / {:.1} GiB ({:.0}%)",
                used / 1048576.0,
                total / 1048576.0,
                pct
            )
        } else {
            format!(
                "{:.0} MiB / {:.0} MiB ({:.0}%)",
                used / 1024.0,
                total / 1024.0,
                pct
            )
        }
    } else {
        "Unknown".to_string()
    }
}

fn disk() -> String {
    if let Some(out) = cmd_out("df", &["-h", "/"]) {
        if let Some(line) = out.lines().nth(1) {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() >= 5 {
                return format!("{} / {} ({})", f[2], f[1], f[4]);
            }
        }
    }
    "Unknown".to_string()
}

fn battery() -> String {
    let mut names: Vec<String> = Vec::new();
    if let Ok(rd) = fs::read_dir("/sys/class/power_supply") {
        names = rd
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
    }
    names.sort();
    let mut ordered: Vec<String> = Vec::new();
    ordered.extend(names.iter().filter(|n| n.starts_with("BAT")).cloned());
    ordered.extend(names.iter().filter(|n| n.starts_with("battery")).cloned());
    for name in ordered {
        let base = format!("/sys/class/power_supply/{}", name);
        if !Path::new(&base).is_dir() {
            continue;
        }
        let cap = read_trim(&format!("{}/capacity", base)).unwrap_or_default();
        if !cap.is_empty() {
            let stat = read_trim(&format!("{}/status", base))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Unknown".to_string());
            return format!("{}% ({})", cap, stat);
        }
    }
    "None / AC".to_string()
}

fn main() {
    let kernel = cmd_out("uname", &["-r"])
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let mut info: Vec<String> = Vec::new();
    let mut add = |label: &str, value: &str| {
        info.push(format!(
            "  {}{:<9}{} : {}",
            CYAN, label, RESET, value
        ));
    };
    add("OS", &format!("{} ({})", os_name(), kernel));
    add("Host", &host_name());
    add("Packages", &packages());
    add("Display", &display_res());
    add("WM/DE", &wm_de());
    add("CPU", &cpu());
    add("GPU", &gpu());
    add("Memory", &memory());
    add("Disk", &disk());
    add("Battery", &battery());

    let mut out = String::new();
    let rows = ART.len().max(info.len());
    for i in 0..rows {
        let left = if i < ART.len() {
            format!("{}{}{}", ART[i].0, ART[i].1, RESET)
        } else {
            "                   ".to_string()
        };
        if i < info.len() {
            out.push_str(&format!("{}   {}\n", left, info[i]));
        } else {
            out.push_str(&format!("{}\n", left));
        }
    }
    let stdout = io::stdout();
    let mut lock = stdout.lock();
    let _ = lock.write_all(out.as_bytes());
    let _ = lock.flush();
}
