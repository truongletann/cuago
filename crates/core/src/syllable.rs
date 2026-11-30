//! Âm tiết tiếng Việt: tách phụ âm đầu / vần / phụ âm cuối, chọn vị trí đặt dấu
//! (kiểu cũ) và kiểm tra tính hợp lệ để phát hiện từ tiếng Anh.

use crate::chars::{Mark, TONE_NANG, TONE_NONE, TONE_SAC, compose, decompose, is_vowel};

/// Một chữ cái trong từ, đã bỏ hoa/thường và dấu thanh.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Letter {
    pub base: char,
    pub mark: Mark,
}

impl Letter {
    pub fn is_vowel(self) -> bool {
        is_vowel(self.base)
    }
    fn render(self) -> char {
        compose(self.base, self.mark, TONE_NONE)
    }
}

/// Vị trí các phần của âm tiết trong mảng chữ cái: [0, nucleus) là phụ âm đầu,
/// [nucleus, coda) là vần (nguyên âm), [coda, len) là phụ âm cuối.
#[derive(Clone, Copy, Debug)]
pub struct Parts {
    pub nucleus: usize,
    pub coda: usize,
    pub len: usize,
}

/// Tách âm tiết. Trả về `None` nếu có nguyên âm đứng sau phụ âm cuối.
pub fn parse(ls: &[Letter]) -> Option<Parts> {
    let mut i = ls.iter().take_while(|l| !l.is_vowel()).count();
    // "qu": u thuộc phụ âm đầu. "gi" + nguyên âm: i thuộc phụ âm đầu.
    if i == 1 && ls.len() > 1 {
        let first = ls[0].base;
        let next = ls[1];
        let after_is_vowel = ls.get(2).is_some_and(|l| l.is_vowel());
        if (first == 'q' && next.base == 'u')
            || (first == 'g' && next.base == 'i' && after_is_vowel)
        {
            i = 2;
        }
    }
    let nucleus = i;
    while i < ls.len() && ls[i].is_vowel() {
        i += 1;
    }
    let coda = i;
    if ls[coda..].iter().any(|l| l.is_vowel()) {
        return None;
    }
    Some(Parts {
        nucleus,
        coda,
        len: ls.len(),
    })
}

/// Vị trí đặt dấu thanh theo kiểu cũ (hòa, thủy, khỏe).
pub fn tone_position(ls: &[Letter]) -> Option<usize> {
    let p = parse(ls)?;
    let n = &ls[p.nucleus..p.coda];
    if n.is_empty() {
        return None;
    }
    if let Some(i) = n.iter().rposition(|l| l.mark != Mark::None) {
        return Some(p.nucleus + i);
    }
    let i = match n.len() {
        1 => 0,
        2 if p.coda < p.len => 1,
        2 => 0,
        _ => 1,
    };
    Some(p.nucleus + i)
}

const INITIALS: &[&str] = &[
    "", "b", "c", "ch", "d", "đ", "g", "gh", "gi", "h", "k", "kh", "l", "m", "n", "ng", "ngh",
    "nh", "p", "ph", "qu", "r", "s", "t", "th", "tr", "v", "x",
];

const FINALS: &[&str] = &["", "c", "ch", "m", "n", "ng", "nh", "p", "t"];

/// Vần hợp lệ: (vần, yêu cầu phụ âm cuối). 'F' = bắt buộc có, 'N' = không được có, 'E' = tùy.
const NUCLEI: &[(&str, char)] = &[
    ("a", 'E'),
    ("ă", 'F'),
    ("â", 'F'),
    ("e", 'E'),
    ("ê", 'E'),
    ("i", 'E'),
    ("o", 'E'),
    ("ô", 'E'),
    ("ơ", 'E'),
    ("u", 'E'),
    ("ư", 'E'),
    ("y", 'E'),
    ("ai", 'N'),
    ("ao", 'N'),
    ("au", 'N'),
    ("ay", 'N'),
    ("âu", 'N'),
    ("ây", 'N'),
    ("eo", 'N'),
    ("êu", 'N'),
    ("ia", 'N'),
    ("iê", 'F'),
    ("iu", 'N'),
    ("oa", 'E'),
    ("oă", 'F'),
    ("oe", 'E'),
    ("oi", 'N'),
    ("oo", 'F'),
    ("ôi", 'N'),
    ("ơi", 'N'),
    ("ua", 'N'),
    ("uâ", 'F'),
    ("uê", 'E'),
    ("ui", 'N'),
    ("uô", 'F'),
    ("uơ", 'N'),
    ("uy", 'E'),
    ("ưa", 'N'),
    ("ưi", 'N'),
    ("ưu", 'N'),
    ("ươ", 'F'),
    ("yê", 'F'),
    ("iêu", 'N'),
    ("yêu", 'N'),
    ("oai", 'N'),
    ("oay", 'N'),
    ("oeo", 'N'),
    ("uây", 'N'),
    ("uôi", 'N'),
    ("uya", 'N'),
    ("uyê", 'F'),
    ("uyu", 'N'),
    ("ươi", 'N'),
    ("ươu", 'N'),
];

fn render(ls: &[Letter]) -> String {
    ls.iter().map(|l| l.render()).collect()
}

fn letters_of(s: &str) -> Vec<Letter> {
    s.chars()
        .filter_map(decompose)
        .map(|(base, mark, _, _)| Letter { base, mark })
        .collect()
}

/// `have` khớp lỏng với vần mẫu `want`: cùng chữ gốc, và dấu phụ hoặc bằng nhau
/// hoặc `have` chưa có dấu (người dùng có thể gõ dấu phụ sau).
fn loose_prefix(have: &[Letter], want: &[Letter]) -> bool {
    have.len() <= want.len()
        && have
            .iter()
            .zip(want)
            .all(|(h, w)| h.base == w.base && (h.mark == w.mark || h.mark == Mark::None))
}

fn stop_final(f: &str) -> bool {
    matches!(f, "c" | "ch" | "p" | "t")
}

/// Chữ viết tắt toàn phụ âm bắt đầu bằng đ ("đc", "đt", "đk") — hay dùng khi chat.
fn d_abbreviation(ls: &[Letter]) -> bool {
    ls.first()
        .is_some_and(|l| l.base == 'd' && l.mark == Mark::Bar)
        && ls
            .iter()
            .all(|l| !l.is_vowel() && !matches!(l.base, 'f' | 'j' | 'w' | 'z'))
}

/// Phụ âm đầu đi được với vần "oe" (hoe, khỏe, loe, toe, xòe, chóe, nhòe, ngoẻo, tróe, đoe…).
const OE_INITIALS: &[&str] = &[
    "", "h", "kh", "l", "t", "th", "x", "ch", "nh", "ng", "s", "tr", "đ",
];

/// Luật chính tả ghép phụ âm đầu với vần, và vần "i" với phụ âm cuối.
/// `complete`: đã hết từ (phụ âm cuối "c" không còn thể thành "ch").
fn spelling_ok(initial: &str, nucleus: &[Letter], fin: &str, complete: bool, tone: u8) -> bool {
    let Some(first) = nucleus.first() else {
        return true;
    };
    // e, ê, i, y: nguyên âm hàng trước.
    let front = matches!(first.base, 'e' | 'i' | 'y');
    let initial_ok = match initial {
        "c" | "ng" => !front,
        "k" | "gh" | "ngh" => front,
        "g" => first.base != 'e',
        _ => true,
    };
    let only_i = nucleus.len() == 1 && first.base == 'i';
    let final_ok = !(only_i && (fin == "ng" || (complete && fin == "c")));
    let oe = nucleus.len() >= 2 && first.base == 'o' && nucleus[1].base == 'e';
    // "c" không đi với âm đệm /w/ (oa, oă, oe, uâ, uê, uy) — tiếng Việt viết là "qu"
    // (quát, què, quân, quế, quý): loại "coast" → "coát", "coax" → "cõa".
    let glide = nucleus.get(1).is_some_and(|second| {
        (first.base == 'o' && matches!(second.base, 'a' | 'e'))
            || (first.base == 'u'
                && ((second.base == 'a' && second.mark == Mark::Hat)
                    || matches!(second.base, 'e' | 'y')))
    });
    // "mọe" (khẩu ngữ) chỉ có dấu nặng; "more" → "mỏe" thì không.
    let oe_ok = !oe
        || OE_INITIALS.contains(&initial)
        || (initial == "m" && (tone == TONE_NANG || (!complete && tone == TONE_NONE)));
    initial_ok && final_ok && oe_ok && !(initial == "c" && glide)
}

/// Có thể là phần đầu của một âm tiết tiếng Việt (gõ tiếp còn thành từ hợp lệ) không.
pub fn valid_prefix(ls: &[Letter], tone: u8) -> bool {
    if d_abbreviation(ls) {
        return true;
    }
    let Some(p) = parse(ls) else { return false };
    let initial = render(&ls[..p.nucleus]);
    let nucleus = &ls[p.nucleus..p.coda];
    let fin = render(&ls[p.coda..]);

    if nucleus.is_empty() {
        return fin.is_empty() && INITIALS.iter().any(|i| i.starts_with(&initial));
    }
    if !INITIALS.contains(&initial.as_str()) || !spelling_ok(&initial, nucleus, &fin, false, tone) {
        return false;
    }
    if fin.is_empty() {
        return NUCLEI
            .iter()
            .any(|(n, _)| loose_prefix(nucleus, &letters_of(n)));
    }
    let nucleus_ok = NUCLEI.iter().any(|(n, req)| {
        let w = letters_of(n);
        *req != 'N' && w.len() == nucleus.len() && loose_prefix(nucleus, &w)
    });
    let final_ok = FINALS.iter().any(|f| f.starts_with(&fin));
    let tone_ok = !stop_final(&fin) || matches!(tone, TONE_NONE | TONE_SAC | TONE_NANG);
    nucleus_ok && final_ok && tone_ok
}

/// Là một âm tiết tiếng Việt hoàn chỉnh, đúng chính tả.
pub fn valid_complete(ls: &[Letter], tone: u8) -> bool {
    if d_abbreviation(ls) {
        return tone == TONE_NONE;
    }
    let Some(p) = parse(ls) else { return false };
    let initial = render(&ls[..p.nucleus]);
    let nucleus = render(&ls[p.nucleus..p.coda]);
    let fin = render(&ls[p.coda..]);

    if !INITIALS.contains(&initial.as_str()) || !FINALS.contains(&fin.as_str()) {
        return false;
    }
    if nucleus.is_empty() {
        // Chỉ có phụ âm (vd. "đ" viết tắt của "đồng").
        return fin.is_empty() && tone == TONE_NONE;
    }
    // Tên chữ cái "â", "ă" đứng một mình (không phụ âm, không dấu thanh), vd. "chữ ă".
    if initial.is_empty()
        && fin.is_empty()
        && tone == TONE_NONE
        && matches!(nucleus.as_str(), "â" | "ă")
    {
        return true;
    }
    if !spelling_ok(&initial, &ls[p.nucleus..p.coda], &fin, true, tone) {
        return false;
    }
    let Some((_, req)) = NUCLEI.iter().find(|(n, _)| *n == nucleus) else {
        return false;
    };
    let req_ok = match req {
        'F' => !fin.is_empty(),
        'N' => fin.is_empty(),
        _ => true,
    };
    let tone_ok = !stop_final(&fin) || matches!(tone, TONE_SAC | TONE_NANG);
    req_ok && tone_ok
}
