//! Đọc file cấu hình: tập con TOML siêu gọn (mục `[macros]` và `[apps]`, giá trị chuỗi).
//!
//! ```toml
//! [macros]
//! "@@" = "me@example.com"
//! btw = "by the way"
//!
//! [apps]          # chế độ mặc định theo ứng dụng: "V" hoặc "E"
//! "code.exe" = "V"
//! ```

use std::collections::HashMap;

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Config {
    pub macros: HashMap<String, String>,
    /// Tên file thực thi → true nếu mặc định tiếng Việt.
    pub apps: HashMap<String, bool>,
}

/// Đọc một chuỗi trong ngoặc kép bắt đầu từ `s` (đã bỏ dấu `"` mở). Trả về (chuỗi, phần còn lại).
fn quoted(s: &str) -> Option<(String, &str)> {
    let mut out = String::new();
    let mut chars = s.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return Some((out, &s[i + 1..])),
            '\\' => out.push(match chars.next()?.1 {
                'n' => '\n',
                't' => '\t',
                c @ ('"' | '\\') => c,
                _ => return None,
            }),
            c => out.push(c),
        }
    }
    None
}

fn key(s: &str) -> Option<(String, &str)> {
    if let Some(rest) = s.strip_prefix('"') {
        return quoted(rest);
    }
    let end = s
        .find(|c: char| c.is_whitespace() || c == '=')
        .unwrap_or(s.len());
    let k = &s[..end];
    let bare = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.');
    (!k.is_empty() && k.chars().all(bare)).then(|| (k.to_string(), &s[end..]))
}

fn line(s: &str) -> Option<(String, String)> {
    let (k, rest) = key(s.trim_start())?;
    let rest = rest.trim_start().strip_prefix('=')?.trim_start();
    let (v, rest) = quoted(rest.strip_prefix('"')?)?;
    let rest = rest.trim_start();
    (rest.is_empty() || rest.starts_with('#')).then_some((k, v))
}

fn quote(s: &str) -> String {
    let mut out = String::from('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

impl Config {
    /// Ghi bảng chế độ theo app thành file TOML (mục `[apps]`), thứ tự ổn định.
    pub fn write_apps(apps: &HashMap<String, bool>) -> String {
        let mut keys: Vec<_> = apps.keys().collect();
        keys.sort();
        let mut out = String::from("[apps]\n");
        for k in keys {
            let mode = if apps[k] { "V" } else { "E" };
            out.push_str(&format!("{} = \"{mode}\"\n", quote(k)));
        }
        out
    }

    pub fn parse(text: &str) -> Result<Config, String> {
        // Một số editor (Notepad cũ) lưu UTF-8 kèm BOM ở đầu file.
        let text = text.strip_prefix('\u{feff}').unwrap_or(text);
        let mut cfg = Config::default();
        let mut section = "";
        for (n, raw) in text.lines().enumerate() {
            let s = raw.trim();
            let err = |what: &str| format!("config dòng {}: {what}: {raw}", n + 1);
            if s.is_empty() || s.starts_with('#') {
                continue;
            }
            if let Some(name) = s.strip_prefix('[') {
                section = name.split(']').next().unwrap_or("").trim();
                if !matches!(section, "macros" | "apps") {
                    return Err(err("mục không hỗ trợ"));
                }
                continue;
            }
            let (k, v) = line(s).ok_or_else(|| err("sai cú pháp, cần dạng key = \"giá trị\""))?;
            match section {
                "macros" => {
                    cfg.macros.insert(k, v);
                }
                "apps" => {
                    let mode = match v.as_str() {
                        "V" | "v" => true,
                        "E" | "e" => false,
                        _ => return Err(err("chế độ phải là \"V\" hoặc \"E\"")),
                    };
                    cfg.apps.insert(k, mode);
                }
                _ => return Err(err("khóa nằm ngoài mục [macros]/[apps]")),
            }
        }
        Ok(cfg)
    }
}
