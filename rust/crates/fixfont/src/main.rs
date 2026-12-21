use std::env;
use std::fs;

use regex::bytes::Regex;

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    if needle.is_empty() || haystack.len() < needle.len() {
        return None;
    }
    haystack
        .windows(needle.len())
        .position(|w| w == needle)
}

fn strip_strings(t: &[u8]) -> Vec<u8> {
    let mut out = t.to_vec();
    let n = t.len();
    let mut i = 0usize;
    while i < n {
        let c = t[i];
        if c == b'"' || c == b'\'' {
            let q = c;
            let mut j = i + 1;
            while j < n && t[j] != q && t[j] != b'\n' {
                if t[j] == b'\\' {
                    j += 1;
                }
                j += 1;
            }
            let end = j.min(n);
            for k in (i + 1)..end {
                out[k] = b' ';
            }
            i = j + 1;
        } else if i + 1 < n && t[i] == b'/' && t[i + 1] == b'/' {
            let j = match t[i..].iter().position(|&b| b == b'\n') {
                Some(rel) => i + rel,
                None => n,
            };
            for k in i..j {
                out[k] = b' ';
            }
            i = j;
        } else if i + 1 < n && t[i] == b'/' && t[i + 1] == b'*' {
            let j = match find_subslice(&t[i..], b"*/") {
                Some(rel) => (i + rel + 2).min(n),
                None => n,
            };
            for k in i..j {
                if out[k] != b'\n' {
                    out[k] = b' ';
                }
            }
            i = j;
        } else {
            i += 1;
        }
    }
    out
}

fn value_at(t: &[u8], pos: usize) -> String {
    let mut d: isize = 0;
    let mut j = pos;
    let n = t.len();
    let mut q: Option<u8> = None;
    while j < n {
        let c = t[j];
        if let Some(qc) = q {
            if c == b'\\' {
                j += 1;
            } else if c == qc {
                q = None;
            }
        } else if c == b'"' || c == b'\'' {
            q = Some(c);
        } else if c == b'(' || c == b'[' || c == b'{' {
            d += 1;
        } else if c == b')' || c == b']' || c == b'}' {
            if d == 0 {
                break;
            }
            d -= 1;
        } else if d == 0 && (c == b';' || c == b'\n') {
            break;
        }
        j += 1;
    }
    let end = j.min(n);
    String::from_utf8_lossy(&t[pos.min(end)..end])
        .trim()
        .to_string()
}

fn line_number(s: &[u8], pos: usize) -> usize {
    s[..pos.min(s.len())].iter().filter(|&&b| b == b'\n').count() + 1
}

fn py_repr(s: &str) -> String {
    let mut out = String::from("'");
    for ch in s.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '\'' => out.push_str("\\'"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 32 => out.push_str(&format!("\\x{:02x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('\'');
    out
}

fn fmt_list(items: &[(String, usize, String)]) -> String {
    let parts: Vec<String> = items
        .iter()
        .map(|(f, line, v)| format!("({}, {}, {})", py_repr(f), line, py_repr(v)))
        .collect();
    format!("[{}]", parts.join(", "))
}

fn main() {
    let dry = env::args().skip(1).any(|a| a == "--dry");
    let pat = Regex::new(
        r"((?:Fonts\.|root\.)?[fF]ontForWeight|Fonts\.forWeight)\(\s*font\.weight\s*,",
    )
    .unwrap();
    let re_mw = Regex::new(r"font\.weight\s*:\s*").unwrap();
    let re_mb = Regex::new(r"font\.bold\s*:\s*").unwrap();
    let re_dyn = Regex::new(r"[?:&|]").unwrap();

    let mut files: Vec<String> = Vec::new();
    if let Ok(rd) = fs::read_dir(".") {
        for entry in rd.filter_map(|e| e.ok()) {
            if let Ok(name) = entry.file_name().into_string() {
                if name.ends_with(".qml")
                    && !name.starts_with('.')
                    && entry.file_type().map(|t| t.is_file()).unwrap_or(false)
                {
                    files.push(name);
                }
            }
        }
    }
    files.sort();

    let mut tot = 0usize;
    let mut unk: Vec<(String, usize, String)> = Vec::new();
    let mut dyn_items: Vec<(String, usize, String)> = Vec::new();

    for f in &files {
        let orig = match fs::read(f) {
            Ok(b) => b,
            Err(_) => continue,
        };
        if !pat.is_match(&orig) {
            continue;
        }
        let c = strip_strings(&orig);
        let mut s = orig.clone();
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for m in pat.find_iter(&orig) {
            let p = m.start();
            let mut depth: isize = 0;
            let mut i: isize = p as isize - 1;
            while i >= 0 {
                let idx = i as usize;
                if c[idx] == b'}' {
                    depth += 1;
                } else if c[idx] == b'{' {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                i -= 1;
            }
            let start = i;
            let mut depth2: isize = 0;
            let mut j: isize = start + 1;
            let c_len = c.len() as isize;
            while j < c_len {
                let idx = j as usize;
                if c[idx] == b'{' {
                    depth2 += 1;
                } else if c[idx] == b'}' {
                    if depth2 == 0 {
                        break;
                    }
                    depth2 -= 1;
                }
                j += 1;
            }
            let end = j;
            let body_start = (start + 1) as usize;
            let end_usize = end as usize;
            let mut body = if body_start <= end_usize {
                c[body_start..end_usize].to_vec()
            } else {
                Vec::new()
            };
            let mut d: isize = 0;
            for k in 0..body.len() {
                let ch = body[k];
                if ch == b'{' {
                    d += 1;
                } else if ch == b'}' {
                    d -= 1;
                    if d >= 0 {
                        body[k] = b' ';
                    }
                } else if d > 0 && ch != b'\n' {
                    body[k] = b' ';
                }
            }
            let line = line_number(&orig, p);
            let mut repl_opt: Option<String> = None;
            if let Some(mw) = re_mw.find(&body) {
                let v = value_at(&orig, body_start + mw.end());
                if v.contains("font.") {
                    unk.push((f.clone(), line, v));
                    continue;
                }
                let repl = if re_dyn.is_match(v.as_bytes()) {
                    format!("({})", v)
                } else {
                    v
                };
                repl_opt = Some(repl);
            } else if let Some(mb) = re_mb.find(&body) {
                let v = value_at(&orig, body_start + mb.end());
                if v.contains("font.") {
                    unk.push((f.clone(), line, v));
                    continue;
                }
                let repl = if v == "true" {
                    "Font.Bold".to_string()
                } else if v == "false" {
                    "Font.Normal".to_string()
                } else {
                    format!("(({}) ? Font.Bold : Font.Normal)", v)
                };
                repl_opt = Some(repl);
            }
            let repl = repl_opt.unwrap_or_else(|| "Font.Normal".to_string());
            if re_dyn.is_match(repl.as_bytes()) {
                dyn_items.push((f.clone(), line, repl.clone()));
            }
            let match_bytes = m.as_bytes();
            let rel = find_subslice(match_bytes, b"font.weight").unwrap_or(0);
            let a = m.start() + rel;
            let b = a + "font.weight".len();
            edits.push((a, b, repl));
        }
        edits.sort_by(|x, y| y.0.cmp(&x.0));
        let n_edits = edits.len();
        for (a, b, r) in edits {
            let mut ns = Vec::with_capacity(s.len() - (b - a) + r.len());
            ns.extend_from_slice(&s[..a]);
            ns.extend_from_slice(r.as_bytes());
            ns.extend_from_slice(&s[b..]);
            s = ns;
        }
        tot += n_edits;
        if n_edits > 0 && !dry {
            let _ = fs::copy(f, format!("{}.bak", f));
            let _ = fs::write(f, &s);
        }
    }

    let suffix = if dry {
        " (dry run, nothing written)"
    } else {
        ""
    };
    println!("replaced {} font.family bindings{}", tot, suffix);
    println!("UNRESOLVED {}", fmt_list(&unk));
    println!("DYNAMIC {}", fmt_list(&dyn_items));
}
