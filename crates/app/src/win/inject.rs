//! Gửi phím giả lập bằng SendInput.

use cua_core::Action;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP,
    KEYEVENTF_UNICODE, SendInput, VK_BACK,
};

/// Đánh dấu phím do chính `cua` gửi, để hook bỏ qua (không xử lý lại).
pub const MAGIC: usize = 0x6375_6100; // "cua\0"

/// Ký tự giả gõ trước khi xóa: thay thế đoạn gợi ý autocomplete đang bôi đen
/// (thanh địa chỉ Chrome/Edge, Excel) để Backspace sau đó xóa đúng ký tự.
/// Ký tự này bị xóa ngay trong cùng lô SendInput nên không hiện lên màn hình.
const AUTOCOMPLETE_BREAKER: u16 = b'~' as u16;

fn key(vk: u16, scan: u16, flags: u32) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: scan,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: MAGIC,
            },
        },
    }
}

fn unicode(buf: &mut Vec<INPUT>, unit: u16) {
    buf.push(key(0, unit, KEYEVENTF_UNICODE));
    buf.push(key(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
}

fn backspace(buf: &mut Vec<INPUT>) {
    buf.push(key(VK_BACK, 0x0E, 0));
    buf.push(key(VK_BACK, 0x0E, KEYEVENTF_KEYUP));
}

/// Phím gốc cần gửi lại sau khi sửa chữ (vd. Space sau khi khôi phục từ tiếng Anh).
pub struct Original {
    pub vk: u16,
    pub scan: u16,
    pub extended: bool,
}

/// Thực hiện Action trong một lần SendInput duy nhất (không để phím thật chen giữa).
pub fn send(action: &Action, original: Option<&Original>) {
    let mut buf = Vec::with_capacity(4 + 2 * (action.delete + action.insert.len()));
    if action.delete > 0 {
        unicode(&mut buf, AUTOCOMPLETE_BREAKER);
        for _ in 0..=action.delete {
            backspace(&mut buf);
        }
    }
    for unit in action.insert.encode_utf16() {
        unicode(&mut buf, unit);
    }
    if let Some(o) = original {
        let flags = if o.extended { KEYEVENTF_EXTENDEDKEY } else { 0 };
        buf.push(key(o.vk, o.scan, flags));
    }
    if buf.is_empty() {
        return;
    }
    // SAFETY: `buf` là mảng INPUT hợp lệ, độ dài và kích thước phần tử truyền đúng;
    // SendInput chỉ đọc mảng trong thời gian gọi.
    unsafe {
        SendInput(buf.len() as u32, buf.as_ptr(), size_of::<INPUT>() as i32);
    }
}
