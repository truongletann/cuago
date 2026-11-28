//! Engine: nhận phím, trả về việc cần làm trên màn hình (xóa N ký tự, gõ chuỗi X).

use std::collections::HashMap;

use crate::word::Word;

/// Việc tầng hệ điều hành cần làm sau mỗi phím.
///
/// Thứ tự thực hiện: gửi `delete` lần Backspace, gõ `insert`, rồi nếu `pass`
/// thì cho phím gốc đi tiếp tới ứng dụng (ngược lại thì nuốt phím gốc).
/// Số ký tự tính theo `char`; mọi chữ tiếng Việt dựng sẵn đều nằm trong BMP
/// nên 1 `char` = 1 đơn vị UTF-16 = 1 lần Backspace.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Action {
    pub delete: usize,
    /// Đúng `delete` ký tự sẽ bị xóa (ngay trước con trỏ), để tầng app kiểm tra màn hình.
    pub removed: String,
    pub insert: String,
    pub pass: bool,
}

impl Action {
    fn pass() -> Self {
        Action {
            delete: 0,
            removed: String::new(),
            insert: String::new(),
            pass: true,
        }
    }
}

#[derive(Debug)]
pub struct Engine {
    word: Word,
    /// Những gì engine tin là đang hiện trên màn hình cho từ hiện tại.
    shown: String,
    /// Phần chữ đã chốt trên màn hình kể từ khoảng trắng gần nhất (để khớp macro như "@@").
    token: String,
    macros: HashMap<String, String>,
    /// Trạng thái trước mỗi phím của từ hiện tại (từ, chữ đang hiện), để Backspace quay lại
    /// đúng trạng thái cũ (giữ phím gốc, dấu móc) thay vì dựng lại từ chữ đang hiện.
    history: Vec<(Word, String)>,
    /// Đang trong cụm code (sau `_`, `::`, `://`, `@`…): không bỏ dấu tới khoảng trắng.
    code: bool,
    /// Phím gốc của `token` (để trả cả cụm về nguyên văn khi phát hiện là code).
    token_raw: String,
    /// Cụm vào chế độ code vì có chữ ngay sau dấu chấm ("test.rs", "req.post").
    code_from_dot: bool,
    /// Từ hiện tại đã bấm Esc: không bung macro.
    escaped: bool,
}

/// Đuôi file / tên miền quen thuộc: "x.<đuôi>" là tên file hoặc địa chỉ, trả cả cụm về phím gốc.
const EXTENSIONS: &[&str] = &[
    "rs", "ts", "tsx", "js", "jsx", "py", "md", "go", "c", "h", "cpp", "cs", "java", "kt", "rb",
    "php", "css", "scss", "html", "json", "toml", "yaml", "yml", "xml", "txt", "sh", "ps1", "exe",
    "dll", "lock", "sql", "com", "io", "vn", "net", "org", "dev", "app",
];

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Tính Action đưa màn hình từ `old` sang `new` (giữ phần đầu chung).
fn diff(old: &str, new: &str) -> Action {
    let common = old
        .chars()
        .zip(new.chars())
        .take_while(|(a, b)| a == b)
        .count();
    let removed: String = old.chars().skip(common).collect();
    Action {
        delete: removed.chars().count(),
        removed,
        insert: new.chars().skip(common).collect(),
        pass: false,
    }
}

impl Engine {
    pub fn new() -> Self {
        Engine {
            word: Word::new(),
            shown: String::new(),
            token: String::new(),
            macros: HashMap::new(),
            history: Vec::new(),
            code: false,
            token_raw: String::new(),
            code_from_dot: false,
            escaped: false,
        }
    }

    /// Đặt danh sách gõ tắt: cụm chữ → nội dung bung ra khi gõ Space/Enter/Tab.
    pub fn set_macros(&mut self, macros: HashMap<String, String>) {
        self.macros = macros;
    }

    /// Xóa bộ đệm (click chuột, phím điều hướng, phím tắt...).
    pub fn reset(&mut self) {
        self.end_word();
        self.token.clear();
        self.token_raw.clear();
        self.code = false;
        self.code_from_dot = false;
    }

    fn end_word(&mut self) {
        self.word = Word::new();
        self.shown.clear();
        self.history.clear();
        self.escaped = false;
    }

    /// Chuỗi đang hiện của từ hiện tại (dùng cho chế độ --debug).
    pub fn current(&self) -> &str {
        &self.shown
    }

    /// Phím ký tự in được. Ký tự không phải chữ cái (Space, Enter, Tab, số, dấu câu)
    /// kết thúc từ hiện tại.
    pub fn press(&mut self, c: char) -> Action {
        if !c.is_ascii_alphabetic() {
            return self.commit(c);
        }
        // Chữ ngay sau dấu chấm không có khoảng trắng ("test.rs", "req.post"): phần sau là code.
        if !self.code && self.word.is_empty() && self.token.ends_with('.') {
            self.code = true;
            self.code_from_dot = true;
        }
        if self.code && self.word.is_empty() {
            self.word.force_raw();
        }
        self.history.push((self.word.clone(), self.shown.clone()));
        self.word.push(c);
        let new = self.word.display();
        let mut expected = self.shown.clone();
        expected.push(c);
        let action = if new == expected {
            Action::pass()
        } else {
            diff(&self.shown, &new)
        };
        self.shown = new;
        action
    }

    /// Kết thúc từ: khôi phục tiếng Anh nếu cần, bung macro nếu gõ khoảng trắng, rồi cho phím đi.
    fn commit(&mut self, c: char) -> Action {
        let raw = self.word.raw().to_string();
        let leading = self.token.is_empty() && self.shown.is_empty();
        // Dấu hiệu code dính liền chữ (không có trong cách viết tiếng Việt):
        // snake_case, "\", email/handle "@", "#tag"/"$var"/"--flag" đầu cụm, đường dẫn bắt đầu
        // bằng "/" hoặc có từ 2 dấu "/" (giữ "anh/chị"), Rust "::", URL "://".
        let code_mark = c == '_'
            || c == '\\'
            || c == '@'
            || (matches!(c, '#' | '$') && leading)
            || (c == '-' && self.token == "-" && self.shown.is_empty())
            || (c == '/' && (leading || self.token.contains('/')))
            || (matches!(c, ':' | '/') && self.shown.is_empty() && self.token.ends_with(':'));
        let entering_code = code_mark && !self.code;
        let changed = raw.is_ascii() && self.shown != raw;
        // Dấu nháy đơn sau từ: từ rút gọn tiếng Anh ("isn't", "hasn't").
        let restore_word = self.word.should_restore() || ((code_mark || c == '\'') && changed);
        // Kết thúc cụm "x.<đuôi file/tên miền>": trả cả cụm về phím gốc ("test.rs").
        let ext = self.code_from_dot
            && c.is_whitespace()
            && EXTENSIONS.contains(&raw.to_ascii_lowercase().as_str());
        let restore_token =
            (entering_code || ext) && self.token != self.token_raw && self.token_raw.is_ascii();

        let word = if restore_word || ext {
            raw.clone()
        } else {
            self.shown.clone()
        };
        let prefix = if restore_token {
            &self.token_raw
        } else {
            &self.token
        };
        let full = format!("{prefix}{word}");
        let on_screen = format!("{}{}", self.token, self.shown);

        let action = match self.macros.get(&full) {
            Some(expansion) if c.is_whitespace() && !self.escaped => Action {
                delete: on_screen.chars().count(),
                removed: on_screen,
                insert: expansion.clone(),
                pass: true,
            },
            _ if restore_token || full != on_screen => {
                let mut a = diff(&on_screen, &full);
                a.pass = true;
                a
            }
            _ => Action::pass(),
        };
        self.end_word();
        self.code |= code_mark;
        if c.is_whitespace() {
            self.token.clear();
            self.token_raw.clear();
            self.code = false;
            self.code_from_dot = false;
        } else {
            self.token = full;
            self.token.push(c);
            if restore_token {
                self.token_raw = self.token.clone();
            } else {
                self.token_raw.push_str(&raw);
                self.token_raw.push(c);
            }
        }
        action
    }

    pub fn backspace(&mut self) -> Action {
        if self.shown.pop().is_some() {
            match self
                .history
                .iter()
                .rposition(|(_, shown)| *shown == self.shown)
            {
                Some(i) => {
                    self.word = self.history[i].0.clone();
                    self.history.truncate(i);
                }
                None => {
                    self.word = Word::from_display(&self.shown);
                    self.history.clear();
                }
            }
        } else {
            self.token.pop();
            // Không biết chắc phím gốc của ký tự vừa xóa: coi phần còn lại đúng như đang hiện.
            self.token_raw = self.token.clone();
        }
        Action::pass()
    }

    /// Esc: trả từ hiện tại về đúng các phím đã gõ và ngừng bỏ dấu tới hết từ.
    pub fn escape(&mut self) -> Action {
        if self.word.is_empty() {
            return Action::pass();
        }
        let raw = self.word.raw().to_string();
        let mut a = diff(&self.shown, &raw);
        a.pass = true;
        self.escaped = true;
        self.word.force_raw();
        self.shown = raw;
        a
    }
}
