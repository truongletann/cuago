use std::collections::HashMap;

use cua_core::{Action, Config, Engine};

fn typed_with(macros: &[(&str, &str)], keys: &str) -> String {
    let mut e = Engine::new();
    e.set_macros(
        macros
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect(),
    );
    let mut screen: Vec<char> = Vec::new();
    for k in keys.chars() {
        let a: Action = if k == '<' { e.backspace() } else { e.press(k) };
        for _ in 0..a.delete {
            screen.pop();
        }
        screen.extend(a.insert.chars());
        if a.pass {
            if k == '<' {
                screen.pop();
            } else {
                screen.push(k);
            }
        }
    }
    screen.into_iter().collect()
}

#[test]
fn macro_khi_go_space() {
    let m = [
        ("@@", "me@example.com"),
        ("btw", "by the way"),
        ("vn", "Việt Nam"),
    ];
    assert_eq!(typed_with(&m, "@@ "), "me@example.com ");
    assert_eq!(typed_with(&m, "xem btw "), "xem by the way ");
    assert_eq!(typed_with(&m, "vn\n"), "Việt Nam\n");
}

#[test]
fn macro_chi_khop_ca_cum() {
    let m = [("@@", "me@example.com"), ("btw", "by the way")];
    assert_eq!(typed_with(&m, "a@@ "), "a@@ ");
    assert_eq!(typed_with(&m, "btwx "), "btwx ");
    // Chưa gõ Space thì chưa bung.
    assert_eq!(typed_with(&m, "btw"), "btw");
    // Dấu câu không kích hoạt macro.
    assert_eq!(typed_with(&m, "btw,"), "btw,");
}

#[test]
fn macro_sau_backspace() {
    let m = [("@@", "me@example.com")];
    assert_eq!(typed_with(&m, "@@@< "), "me@example.com ");
}

#[test]
fn doc_config() {
    let text = r#"
# gõ tắt
[macros]
"@@" = "me@example.com"
btw = "by the way"   # chú thích cuối dòng
nl = "dòng 1\ndòng 2 \"trích\""

[apps]
"Code.exe" = "V"
chrome.exe = "E"
"#;
    let c = Config::parse(text).unwrap();
    assert_eq!(c.macros["@@"], "me@example.com");
    assert_eq!(c.macros["btw"], "by the way");
    assert_eq!(c.macros["nl"], "dòng 1\ndòng 2 \"trích\"");
    assert_eq!(
        c.apps,
        HashMap::from([("Code.exe".into(), true), ("chrome.exe".into(), false)])
    );
}

#[test]
fn config_rong_va_loi() {
    assert!(Config::parse("").unwrap().macros.is_empty());
    let err = Config::parse("[macros]\nbtw = by the way\n").unwrap_err();
    assert!(err.contains("dòng 2"), "{err}");
    assert!(Config::parse("[apps]\nx.exe = \"Q\"\n").is_err());
    assert!(Config::parse("[la]\na = \"b\"\n").is_err());
}

#[test]
fn ghi_va_doc_lai_che_do_app() {
    let apps = HashMap::from([
        ("code.exe".to_string(), true),
        ("windowsterminal.exe".to_string(), false),
        ("lạ \"q\".exe".to_string(), true),
    ]);
    let text = Config::write_apps(&apps);
    assert!(text.starts_with("[apps]\n"));
    assert_eq!(Config::parse(&text).unwrap().apps, apps);
    // Thứ tự ổn định (sắp xếp theo tên) để file không đổi lung tung.
    assert_eq!(text, Config::write_apps(&apps));
}

#[test]
fn macro_ghi_ro_chu_bi_xoa() {
    let mut e = Engine::new();
    e.set_macros(HashMap::from([("@@".to_string(), "me@x.com".to_string())]));
    e.press('@');
    e.press('@');
    let a = e.press(' ');
    assert_eq!((a.removed.as_str(), a.insert.as_str()), ("@@", "me@x.com"));
}
