//! Trạng thái của từ đang gõ: nhận từng phím chữ cái, áp luật Telex.

use crate::chars::{self, Mark, TONE_HOI, TONE_HUYEN, TONE_NANG, TONE_NGA, TONE_NONE, TONE_SAC};
use crate::syllable::{self, Letter};

#[derive(Clone, Copy, Debug)]
struct Ch {
    l: Letter,
    upper: bool,
    /// Sinh ra từ phím 'w' đứng riêng (w → ư); gõ 'w' lần nữa thì bỏ hẳn.
    from_w: bool,
    /// Dựng lại từ chữ đang hiện (sau Backspace): giữ nguyên dấu móc, không chuẩn hóa ươ → uơ.
    keep: bool,
}

/// Lý do từ đang ở chế độ Literal (ngừng biến đổi).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lit {
    /// Gõ đúp phím dấu để hủy ("ass" → "as"). Gõ tiếp chữ khác sau đó → từ tiếng Anh
    /// ("err"+"or" → "error"): hết từ thì trả về phím gốc.
    Undo,
    /// Kéo dài chữ ("trờiii"). `gap`: chữ lặp đầu tiên đứng sau phím khác (vd. phím dấu
    /// "her"+"e"); nếu tới hết từ vẫn chỉ thừa 1 chữ thì đó là từ tiếng Anh ("here").
    Elongation { gap: bool },
    /// Dựng lại sau Backspace mà không khớp luật hiện tại: giữ nguyên.
    Restored,
}

#[derive(Clone, Debug, PartialEq)]
enum Mode {
    /// Đang áp luật Telex bình thường.
    Normal,
    /// Ngừng biến đổi: giữ nguyên phần đã hiện, các phím sau nối thẳng vào.
    /// Dùng cho gõ đúp hủy dấu ("ass" → "as") và kéo dài chữ ("trờiii").
    Literal {
        frozen: String,
        tail: String,
        why: Lit,
    },
    /// Không phải tiếng Việt: hiện đúng các phím đã gõ.
    Raw,
}

#[derive(Clone, Debug)]
pub struct Word {
    chs: Vec<Ch>,
    tone: u8,
    raw: String,
    mode: Mode,
}

/// Từ tiếng Anh gõ Telex ra âm tiết Việt hợp lệ nhưng vô nghĩa hoặc rất hiếm (í, ì, hẻ, ửa…).
/// Không đưa vào những từ trùng chữ Việt thật: "this" (thí), "rust" (rút), "list" (lít),
/// "host" (hót), "now" (nơ), "docs" (dóc), "as" (á).
const ENGLISH: &[&str] = &[
    "is", "if", "of", "or", "us", "her", "hex", "per", "war", "how", "soon", "was", "row",
    // Kết thúc bằng phím dấu gõ đúp: nếu không có trong danh sách thì thành "dif", "pas"…
    // (gõ đúp ở cuối từ là cách hủy dấu của Telex: "ass" → "as").
    "diff", "off", "pass", "less", "miss", "boss", "loss", "mass", "mess", "guess", "kiss", "toss",
    "buff", "puff", "staff", "stuff", "cliff", "sniff", "err",
    // Mũ gõ sau + phím dấu: "honor" → "hổn".
    "honor", "honors", "donor", "donors", "sense", "tense", "dense", "lense", "reuse", "refuse",
    "mama", "nana", "mono", "maya", "congo", "bongo",
];

/// Chữ đang hiện (đã có dấu) có phải âm tiết tiếng Việt hợp lệ không.
fn valid_display(s: &str) -> bool {
    let mut tone = TONE_NONE;
    let mut letters = Vec::new();
    for c in s.chars() {
        let Some((base, mark, t, _)) = chars::decompose(c) else {
            return false;
        };
        if t != TONE_NONE {
            tone = t;
        }
        letters.push(Letter { base, mark });
    }
    syllable::valid_complete(&letters, tone)
}

fn tone_of(key: char) -> Option<u8> {
    match key {
        's' => Some(TONE_SAC),
        'f' => Some(TONE_HUYEN),
        'r' => Some(TONE_HOI),
        'x' => Some(TONE_NGA),
        'j' => Some(TONE_NANG),
        _ => None,
    }
}

impl Word {
    pub fn new() -> Self {
        Word {
            chs: Vec::new(),
            tone: TONE_NONE,
            raw: String::new(),
            mode: Mode::Normal,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.raw.is_empty()
    }

    pub fn raw(&self) -> &str {
        &self.raw
    }

    /// Chữ cái sau khi chuẩn hóa chính tả: vần "ươ" đứng cuối từ (không có phụ âm
    /// cuối, không có i/u theo sau) được viết là "uơ" (thuở, huơ).
    fn normalized(&self) -> Vec<Ch> {
        let mut chs = self.chs.clone();
        let ls: Vec<Letter> = chs.iter().map(|c| c.l).collect();
        if let Some(p) = syllable::parse(&ls) {
            let n = &ls[p.nucleus..p.coda];
            let horn = |l: &Letter, b| l.base == b && l.mark == Mark::Horn;
            // ư gõ bằng 'w' đứng riêng (người dùng chủ động muốn ư) hoặc dựng lại sau
            // Backspace ("đường" xóa còn "đườ") → giữ nguyên.
            let typed_u = chs.get(p.nucleus).is_some_and(|c| !c.from_w && !c.keep);
            if n.len() == 2 && p.coda == p.len && horn(&n[0], 'u') && horn(&n[1], 'o') && typed_u {
                chs[p.nucleus].l.mark = Mark::None;
            }
            // "ư" + "o" không dấu mà có chữ theo sau ("nguwoi", "dduwong"): tiếng Việt không có vần
            // "ưo", luôn là "ươ".
            let followed = n.len() > 2 || p.coda < p.len;
            if n.len() >= 2
                && horn(&n[0], 'u')
                && n[1].base == 'o'
                && n[1].mark == Mark::None
                && followed
            {
                chs[p.nucleus + 1].l.mark = Mark::Horn;
            }
        }
        chs
    }

    fn letters(&self) -> Vec<Letter> {
        self.normalized().iter().map(|c| c.l).collect()
    }

    fn render_normal(&self) -> String {
        let pos = if self.tone == TONE_NONE {
            None
        } else {
            syllable::tone_position(&self.letters())
        };
        self.normalized()
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let tone = if Some(i) == pos { self.tone } else { TONE_NONE };
                let ch = chars::compose(c.l.base, c.l.mark, tone);
                if c.upper { chars::to_upper(ch) } else { ch }
            })
            .collect()
    }

    /// Chuỗi đang hiện trên màn hình cho từ này.
    pub fn display(&self) -> String {
        match &self.mode {
            Mode::Normal => self.render_normal(),
            Mode::Literal { frozen, tail, .. } => format!("{frozen}{tail}"),
            Mode::Raw => self.raw.clone(),
        }
    }

    /// Từ đã biến đổi nhưng không phải âm tiết tiếng Việt hoàn chỉnh, hoặc là từ tiếng Anh
    /// thông dụng mà Telex biến thành chữ Việt hiếm gặp → nên trả về phím gốc.
    pub fn should_restore(&self) -> bool {
        // Raw dựng lại từ chữ đang hiện (sau Backspace) không phải phím gốc thật: không khôi phục.
        if !self.raw.is_ascii() || self.display() == self.raw {
            return false;
        }
        if let Mode::Literal { tail, why, .. } = &self.mode {
            let extra = tail.chars().count();
            let english = ENGLISH.contains(&self.raw.to_ascii_lowercase().as_str());
            return match why {
                // Gõ đúp rồi gõ tiếp:
                // - ngay sau là phụ âm cuối tiếng Việt (c, m, n, p, t): người dùng chủ động hủy
                //   dấu, giữ 1 chữ như Telex chuẩn ("tess"+"t" → "test", "xoo"+"ng" → "xoong");
                // - còn lại (nguyên âm, l, s…) là chữ đôi tiếng Anh ("err"+"or", "off"+"line")
                //   → trả phím gốc, trừ khi ra chữ Việt hợp lệ.
                // - phím dấu (s f r x j) gõ thêm lần nữa ngay sau cặp đúp ("errr"+"or",
                //   "sss"): người dùng dùng luật "gõ đúp phím dấu = 1 chữ" → giữ chữ đang hiện.
                Lit::Undo => {
                    let mut t = tail.chars().map(|c| c.to_ascii_lowercase());
                    let (undo_key, after) = (t.next(), t.next());
                    let tone_key = undo_key.is_some_and(|k| tone_of(k).is_some());
                    // Phụ âm cuối chỉ tính khi từ kết thúc ngay sau nó ("tess"+"t"); từ ghép
                    // tiếng Anh dài hơn ("pass"+"port", "off"+"topic") là chữ đôi thật.
                    let deliberate = (extra == 2
                        && matches!(after, Some('c' | 'm' | 'n' | 'p' | 't')))
                        || (tone_key && after == undo_key);
                    // Hiện ít hơn phím gõ từ 2 chữ trở lên: đã nuốt cả phím dấu khác trước đó
                    // ("tariff" → "taif"), không phải hủy dấu 1 phím → tiếng Anh.
                    let lost = self.raw.chars().count() - self.display().chars().count();
                    english
                        || lost >= 2
                        || (extra > 1 && !deliberate && !valid_display(&self.display()))
                }
                Lit::Elongation { gap: true } => extra == 1,
                _ => false,
            };
        }
        self.mode == Mode::Normal
            && self.display() != self.raw
            && (!syllable::valid_complete(&self.letters(), self.tone)
                || ENGLISH.contains(&self.raw.to_ascii_lowercase().as_str()))
    }

    /// Chuyển sang hiện phím gốc cho tới hết từ (phím Esc).
    pub fn force_raw(&mut self) {
        self.mode = Mode::Raw;
    }

    /// Dựng lại trạng thái từ chữ đang hiện (sau Backspace).
    pub fn from_display(s: &str) -> Self {
        let mut w = Word::new();
        w.raw = s.to_string();
        for c in s.chars() {
            match chars::decompose(c) {
                Some((base, mark, tone, upper)) => {
                    if tone != TONE_NONE {
                        w.tone = tone;
                    }
                    w.chs.push(Ch {
                        l: Letter { base, mark },
                        upper,
                        from_w: false,
                        keep: true,
                    });
                }
                None => {
                    w.mode = Mode::Raw;
                    return w;
                }
            }
        }
        if w.render_normal() != s {
            w.mode = Mode::Literal {
                frozen: s.to_string(),
                tail: String::new(),
                why: Lit::Restored,
            };
        }
        w
    }

    /// Hủy dấu bằng phím đúp: ngừng biến đổi, phím vừa gõ nối thẳng vào.
    fn freeze(&mut self, key: char) {
        self.freeze_as(key, Lit::Undo);
    }

    fn freeze_as(&mut self, key: char, why: Lit) {
        self.mode = Mode::Literal {
            frozen: self.render_normal(),
            tail: key.to_string(),
            why,
        };
    }

    /// Nhận 1 phím chữ cái (a–z, A–Z).
    pub fn push(&mut self, key: char) {
        let prev_raw = self.raw.chars().last();
        self.raw.push(key);
        let upper = key.is_uppercase();
        let k = key.to_ascii_lowercase();

        // camelCase: chữ hoa ngay sau chữ thường → là code, không bỏ dấu ("errorCode").
        if upper && prev_raw.is_some_and(|p| p.is_lowercase()) && self.raw.is_ascii() {
            self.mode = Mode::Raw;
            return;
        }
        match &mut self.mode {
            Mode::Raw => return,
            Mode::Literal { tail, why, .. } => {
                // Kéo dài chữ chỉ lặp đúng một nguyên âm; gõ chữ khác ("ăa"+"it") là từ khác.
                let repeated = tail.chars().next().map(|c| c.to_ascii_lowercase());
                if matches!(why, Lit::Elongation { .. }) && repeated != Some(k) {
                    self.mode = Mode::Raw;
                    return;
                }
                tail.push(key);
                return;
            }
            Mode::Normal => {}
        }

        let before = (self.chs.clone(), self.tone);
        if !self.apply_modifier(k, key, prev_raw) {
            self.chs.push(Ch {
                l: Letter {
                    base: k,
                    mark: Mark::None,
                },
                upper,
                from_w: false,
                keep: false,
            });
        }
        if self.mode != Mode::Normal {
            return;
        }

        if self.render_normal() != self.raw && !syllable::valid_prefix(&self.letters(), self.tone) {
            // Kéo dài chữ ("trờiii"): lặp lại nguyên âm cuối.
            // Chỉ nguyên âm không dấu phụ mới kéo dài được ("trờiii"); "ă"+"a" (await),
            // "ơ"+"o" (cowork) là từ khác.
            // Và chỉ sau một âm tiết Việt hoàn chỉnh ("trời"+"ii"); "ưo"+"o" (woo) thì không.
            let before_letters: Vec<Letter> = before.0.iter().map(|c| c.l).collect();
            let elongation = chars::is_vowel(k)
                && before
                    .0
                    .last()
                    .is_some_and(|c| c.l.base == k && c.l.mark == Mark::None)
                && syllable::valid_complete(&before_letters, before.1);
            if elongation {
                let gap = prev_raw.map(|p| p.to_ascii_lowercase()) != Some(k);
                (self.chs, self.tone) = before;
                self.freeze_as(key, Lit::Elongation { gap });
            } else {
                self.mode = Mode::Raw;
            }
        }
    }

    /// Thử dùng phím như phím bỏ dấu. Trả về true nếu phím đã được tiêu thụ.
    fn apply_modifier(&mut self, k: char, key: char, prev_raw: Option<char>) -> bool {
        let consecutive = prev_raw.map(|p| p.to_ascii_lowercase()) == Some(k);
        if let Some(t) = tone_of(k) {
            // Chưa có vần (vd. "qu", "gh"): phím dấu là chữ cái thường ("qus").
            let letters: Vec<Letter> = self.chs.iter().map(|c| c.l).collect();
            if !syllable::parse(&letters).is_some_and(|p| p.coda > p.nucleus) {
                return false;
            }
            if self.tone == t {
                self.tone = TONE_NONE;
                if consecutive {
                    // "ass" → "as": hủy dấu chủ động.
                    self.freeze(key);
                } else {
                    // Phím dấu lặp không liền nhau ("posts", "tests"): từ tiếng Anh.
                    self.mode = Mode::Raw;
                }
            } else {
                self.tone = t;
            }
            return true;
        }

        match k {
            'z' if self.tone != TONE_NONE => {
                self.tone = TONE_NONE;
                true
            }
            // Mũ chỉ khi phím ngay trước là cùng chữ: "here" không thành "hể" vì có 'r' xen giữa.
            'a' | 'e' | 'o' if consecutive => self.apply_hat(k, key),
            'a' | 'e' | 'o' => self.apply_late_hat(k),
            'd' => self.apply_bar(key),
            'w' => self.apply_horn(key),
            _ => false,
        }
    }

    /// aa → â, ee → ê, oo → ô (hai phím phải gõ liền nhau, không xen phím dấu thanh).
    fn apply_hat(&mut self, k: char, key: char) -> bool {
        let Some(last) = self.chs.last_mut() else {
            return false;
        };
        if last.l.base != k {
            return false;
        }
        if last.l.mark == Mark::Hat {
            last.l.mark = Mark::None;
            self.freeze(key);
        } else {
            last.l.mark = Mark::Hat;
        }
        true
    }

    /// dd → đ (chỉ ở đầu từ).
    fn apply_bar(&mut self, key: char) -> bool {
        if self.chs.len() > 1 {
            return self.apply_late_bar();
        }
        if self.chs.len() != 1 || self.chs[0].l.base != 'd' {
            return false;
        }
        if self.chs[0].l.mark == Mark::Bar {
            self.chs[0].l.mark = Mark::None;
            self.freeze(key);
        } else {
            self.chs[0].l.mark = Mark::Bar;
        }
        true
    }

    /// Dấu mũ gõ sau phụ âm cuối hoặc sau nguyên âm khác ("vietej" → việt, "khongo" → không,
    /// "toio" → tôi), kể cả sau phím dấu thanh ("vietje", "toifo"). Vần mở một nguyên âm thì
    /// không: "here", "there", "these" giữ nguyên.
    fn apply_late_hat(&mut self, k: char) -> bool {
        let letters: Vec<Letter> = self.chs.iter().map(|c| c.l).collect();
        let Some(p) = syllable::parse(&letters) else {
            return false;
        };
        if p.coda == p.nucleus {
            return false;
        }
        // Không có phụ âm cuối: chỉ khi vần đã có nguyên âm khác theo sau ("toio" → tôi,
        // "quaya" → quây). "queue" giữ nguyên ("quêu" không có trong tiếng Việt).
        let queue = p.nucleus == 2 && self.chs[0].l.base == 'q' && k == 'e';
        if p.coda == p.len && (p.coda - p.nucleus < 2 || queue) {
            return false;
        }
        let target = (p.nucleus..p.coda)
            .find(|&i| self.chs[i].l.base == k && self.chs[i].l.mark == Mark::None);
        match target {
            Some(i) => {
                self.chs[i].l.mark = Mark::Hat;
                // Mũ phải ra vần có thật: "ngoe"+"o" là ngoeo, không phải "ngôe".
                if !syllable::valid_prefix(&self.letters(), self.tone) {
                    self.chs[i].l.mark = Mark::None;
                    return false;
                }
                true
            }
            None => false,
        }
    }

    /// "d" gõ sau đổi "d" đầu từ thành "đ" ("dangwd" → đăng, "dongd" → đong), khi từ đã có phụ
    /// âm cuối hoặc đã có dấu — "did", "dad" giữ nguyên tiếng Anh.
    fn apply_late_bar(&mut self) -> bool {
        if self.chs[0].l.base != 'd' || self.chs[0].l.mark != Mark::None {
            return false;
        }
        let letters: Vec<Letter> = self.chs.iter().map(|c| c.l).collect();
        let Some(p) = syllable::parse(&letters) else {
            return false;
        };
        let has_coda = p.coda < p.len && p.coda > p.nucleus;
        // Vần mở 1 nguyên âm chỉ có mũ ("deed", "did", "dad") là tiếng Anh; cần dấu thanh, dấu
        // từ w ("dowd" → đơ) hoặc vần 2 nguyên âm ("daod" → đao).
        let horn = self
            .chs
            .iter()
            .any(|c| matches!(c.l.mark, Mark::Horn | Mark::Breve));
        let open_ok = self.tone != TONE_NONE || horn || p.coda - p.nucleus >= 2;
        if p.nucleus > 1 || !(has_coda || open_ok) {
            return false;
        }
        self.chs[0].l.mark = Mark::Bar;
        if !syllable::valid_prefix(&self.letters(), self.tone) {
            self.chs[0].l.mark = Mark::None;
            return false;
        }
        true
    }

    /// w → ă / ơ / ư / ươ, áp vào vần ở bất kỳ vị trí nào sau đó.
    fn apply_horn(&mut self, key: char) -> bool {
        let letters = self.letters();
        let Some(p) = syllable::parse(&letters) else {
            return false;
        };
        let (s, e) = (p.nucleus, p.coda);
        let n = &letters[s..e];

        if n.is_empty() {
            if self.chs.iter().any(|c| c.l.is_vowel()) {
                return false;
            }
            let upper = key.is_uppercase();
            self.chs.push(Ch {
                l: Letter {
                    base: 'u',
                    mark: Mark::Horn,
                },
                upper,
                from_w: true,
                keep: false,
            });
            return true;
        }

        // "uo" → "ươ" (cả khi đã có ư hoặc ô).
        for i in 0..n.len().saturating_sub(1) {
            let (u, o) = (n[i], n[i + 1]);
            let fresh = !(u.mark == Mark::Horn && o.mark == Mark::Horn);
            if u.base == 'u'
                && o.base == 'o'
                && matches!(u.mark, Mark::None | Mark::Horn)
                && matches!(o.mark, Mark::None | Mark::Hat)
                && fresh
            {
                self.chs[s + i].l.mark = Mark::Horn;
                self.chs[s + i + 1].l.mark = Mark::Horn;
                return true;
            }
        }

        // Đã có móc/trăng → gõ w lần nữa là hủy.
        if n.iter().any(|l| matches!(l.mark, Mark::Horn | Mark::Breve)) {
            self.chs.retain(|c| !c.from_w);
            for c in &mut self.chs {
                if matches!(c.l.mark, Mark::Horn | Mark::Breve) {
                    c.l.mark = Mark::None;
                }
            }
            self.freeze(key);
            return true;
        }

        let find = |base: char| n.iter().position(|l| l.base == base);
        let target = if let Some(i) = n
            .windows(2)
            .position(|w| w[0].base == 'o' && w[1].base == 'a')
        {
            Some((i + 1, Mark::Breve))
        } else if let Some(i) = find('u') {
            Some((i, Mark::Horn))
        } else if let Some(i) = find('o') {
            Some((i, Mark::Horn))
        } else {
            find('a').map(|i| (i, Mark::Breve))
        };
        match target {
            Some((i, m)) => {
                self.chs[s + i].l.mark = m;
                true
            }
            None => false,
        }
    }
}
