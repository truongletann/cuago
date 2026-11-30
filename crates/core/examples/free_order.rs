//! Kiểm tra gõ tự do trên toàn bộ âm tiết sinh ra từ phụ âm đầu × vần × phụ âm cuối × dấu:
//! đáp án là kết quả gõ chuẩn (dấu liền: "vieetj"), so với các kiểu dồn dấu về cuối.
//! `cargo run -q -p cua-core --example free_order [-- -v]`

use cua_core::Engine;

const INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];
const NUCLEI: &[&str] = &[
    "a", "ă", "â", "e", "ê", "i", "o", "ô", "ơ", "u", "ư", "y", "ai", "ao", "au", "ay", "âu", "ây",
    "eo", "êu", "ia", "iê", "iu", "oa", "oă", "oe", "oi", "ôi", "ơi", "ua", "uâ", "uê", "ui", "uô",
    "uơ", "uy", "ưa", "ưi", "ưu", "ươ", "yê", "iêu", "yêu", "oai", "oay", "oeo", "uây", "uôi",
    "uya", "uyê", "uyu", "ươi", "ươu",
];
const FINALS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];
const TONES: &[&str] = &["", "s", "f", "r", "x", "j"];

fn run(keys: &str) -> String {
    let mut e = Engine::new();
    let mut screen: Vec<char> = Vec::new();
    for k in keys.chars() {
        let a = e.press(k);
        for _ in 0..a.delete {
            screen.pop();
        }
        screen.extend(a.insert.chars());
        if a.pass {
            screen.push(k);
        }
    }
    screen.iter().collect::<String>().trim_end().to_string()
}

/// Chữ gốc không dấu, và chuỗi phím dấu phụ (mũ / w) theo thứ tự nguyên âm.
fn split(s: &str) -> (String, String, String) {
    let mut base = String::new();
    let mut std = String::new();
    let mut mods = String::new();
    let horn_pair = s.contains("ươ");
    for c in s.chars() {
        let (b, m) = match c {
            'â' => ('a', "a"),
            'ê' => ('e', "e"),
            'ô' => ('o', "o"),
            'ă' => ('a', "w"),
            'ơ' => ('o', "w"),
            'ư' => ('u', "w"),
            'đ' => ('d', "d"),
            c => (c, ""),
        };
        base.push(b);
        std.push(b);
        std.push_str(m);
        // "ươ": một phím w là đủ.
        if !(horn_pair && c == 'ư') && b != 'd' {
            mods.push_str(m);
        }
    }
    (base, std, mods)
}

fn main() {
    let verbose = std::env::args().any(|a| a == "-v");
    let names = [
        "A: dấu phụ cuối, đ cuối, thanh cuối (vietej, dangwd)",
        "B: đ ngay sau chữ, dấu phụ cuối, thanh cuối",
        "C: thanh trước dấu phụ (vietje)",
        "D: dấu phụ cuối, thanh cuối, d cuối cùng (dangwfd)",
    ];
    let mut fails: Vec<Vec<(String, String, String)>> = vec![Vec::new(); names.len()];
    let mut total = 0;
    for ini in INITIALS {
        for nu in NUCLEI {
            for fi in FINALS {
                for t in TONES {
                    let word = format!("{ini}{nu}{fi}");
                    let (base, std_keys, mods) = split(&word);
                    let standard = format!("{std_keys}{t}");
                    let want = run(&format!("{standard} "));
                    // Chỉ xét âm tiết engine nhận khi gõ chuẩn, và có dấu phụ để dời.
                    if want == standard || want.is_ascii() {
                        continue;
                    }
                    let bar = if ini.starts_with('đ') { "d" } else { "" };
                    if mods.is_empty() && bar.is_empty() {
                        continue;
                    }
                    total += 1;
                    let b_rest = base.strip_prefix('d').unwrap_or(&base);
                    let variants = [
                        format!("{base}{mods}{bar}{t}"),
                        if bar.is_empty() {
                            String::new()
                        } else {
                            format!("dd{b_rest}{mods}{t}")
                        },
                        if mods.is_empty() {
                            String::new()
                        } else {
                            format!("{base}{t}{mods}{bar}")
                        },
                        format!("{base}{mods}{t}{bar}"),
                    ];
                    for (i, v) in variants.iter().enumerate() {
                        if v.is_empty() || *v == standard {
                            continue;
                        }
                        let got = run(&format!("{v} "));
                        if got != want {
                            fails[i].push((v.clone(), got, want.clone()));
                        }
                    }
                }
            }
        }
    }
    println!("Âm tiết có dấu phụ: {total}");
    for (i, f) in fails.iter().enumerate() {
        println!("\n{} — sai {}", names[i], f.len());
        let shown = if verbose { f.len() } else { 25 };
        for (v, got, want) in f.iter().take(shown) {
            println!("  {v:>12} -> {got:<12} muốn {want}");
        }
    }
}
