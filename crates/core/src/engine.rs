//! Engine: nhận phím, trả về việc cần làm trên màn hình (xóa N ký tự, gõ chuỗi X).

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
    pub insert: String,
    pub pass: bool,
}

impl Action {
    fn pass() -> Self {
        Action { delete: 0, insert: String::new(), pass: true }
    }
}

#[derive(Debug)]
pub struct Engine {
    word: Word,
    /// Những gì engine tin là đang hiện trên màn hình cho từ hiện tại.
    shown: String,
}

impl Default for Engine {
    fn default() -> Self {
        Self::new()
    }
}

/// Tính Action đưa màn hình từ `old` sang `new` (giữ phần đầu chung).
fn diff(old: &str, new: &str) -> Action {
    let common = old.chars().zip(new.chars()).take_while(|(a, b)| a == b).count();
    Action {
        delete: old.chars().count() - common,
        insert: new.chars().skip(common).collect(),
        pass: false,
    }
}

impl Engine {
    pub fn new() -> Self {
        Engine { word: Word::new(), shown: String::new() }
    }

    /// Xóa bộ đệm (click chuột, phím điều hướng, phím tắt...).
    pub fn reset(&mut self) {
        self.word = Word::new();
        self.shown.clear();
    }

    /// Chuỗi đang hiện của từ hiện tại (dùng cho chế độ --debug).
    pub fn current(&self) -> &str {
        &self.shown
    }

    /// Phím ký tự in được.
    pub fn press(&mut self, c: char) -> Action {
        if !c.is_ascii_alphabetic() {
            return self.commit();
        }
        self.word.push(c);
        let new = self.word.display();
        let mut expected = self.shown.clone();
        expected.push(c);
        let action = if new == expected { Action::pass() } else { diff(&self.shown, &new) };
        self.shown = new;
        action
    }

    /// Kết thúc từ (Space, dấu câu, số...): khôi phục tiếng Anh nếu cần, rồi cho phím đi.
    fn commit(&mut self) -> Action {
        let action = if self.word.should_restore() {
            let mut a = diff(&self.shown, self.word.raw());
            a.pass = true;
            a
        } else {
            Action::pass()
        };
        self.reset();
        action
    }

    pub fn backspace(&mut self) -> Action {
        if self.shown.pop().is_some() {
            self.word = Word::from_display(&self.shown);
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
        self.word.force_raw();
        self.shown = raw;
        a
    }
}
