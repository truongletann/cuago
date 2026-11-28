//! Kênh sửa chữ bằng message trực tiếp vào ô soạn thảo (EM_SETSEL + EM_REPLACESEL).
//!
//! Notepad Windows 11 (lớp `RichEditD2DPT`) xử lý phím giả lập bất đồng bộ: nhiều ký tự
//! Unicode gửi qua SendInput sau Backspace bị thay hết bằng ký tự cuối ("is" → "ss",
//! "ươ" → "ơơ"). Gửi message đồng bộ thì Notepad sửa chữ một lần, không có hàng đợi.
//! Ý tưởng tham khảo VKey (RichEditEmReplaceSelInjector); code viết riêng cho cua.
//!
//! An toàn khi gõ nhanh: message gửi thẳng được xử lý trước các phím thật còn trong hàng
//! đợi của Notepad, nên trước khi thay phải đọc lại đúng các ký tự sắp xóa. Chưa khớp thì
//! chờ Notepad xử lý kịp (cả lượt tối đa ~80ms, dưới giới hạn 300ms của LL hook), quá hạn thì trả về false để dùng SendInput.

use std::ptr::null_mut;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetFocus;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetClassNameW, GetForegroundWindow, GetQueueStatus, GetWindowThreadProcessId, QS_KEY,
    SMTO_ABORTIFHUNG, SendMessageTimeoutW,
};

const WM_GETTEXT: u32 = 0x000D;
const WM_GETTEXTLENGTH: u32 = 0x000E;
const EM_GETSEL: u32 = 0x00B0;
const EM_SETSEL: u32 = 0x00B1;
const EM_REPLACESEL: u32 = 0x00C2;

/// Notepad treo thì bỏ cuộc nhanh, không giữ hook quá lâu.
const TIMEOUT_MS: u32 = 50;
/// Tổng thời gian tối đa cho cả lượt sửa chữ (chờ hàng đợi + kiểm tra + thay), dùng chung một
/// mốc cho mọi bước để hook luôn trả về kịp trước giới hạn 300ms của Windows.
pub const BUDGET: Duration = Duration::from_millis(80);
/// EM_GETSEL chỉ trả vị trí 16 bit qua giá trị trả về.
const MAX_LEN: usize = 0xFFFF;

pub struct Target {
    hwnd: HWND,
    /// RichEdit đếm xuống dòng là 1 ký tự ('\r'), còn WM_GETTEXT trả "\r\n".
    rich: bool,
}

fn send(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> Option<usize> {
    let mut result = 0usize;
    // SAFETY: hwnd là cửa sổ của tiến trình khác; SendMessageTimeoutW an toàn với hwnd
    // không hợp lệ (trả 0). Con trỏ trong l (nếu có) sống suốt lời gọi đồng bộ này.
    let ok =
        unsafe { SendMessageTimeoutW(hwnd, msg, w, l, SMTO_ABORTIFHUNG, TIMEOUT_MS, &mut result) };
    (ok != 0).then_some(result)
}

/// Ô soạn thảo đang focus trong cửa sổ foreground, nếu là Edit/RichEdit.
///
/// Trong lúc gắn vào luồng nhập của app (AttachThreadInput), hai luồng dùng chung hàng đợi
/// phím, nên chờ tới khi hàng đợi hết phím: mọi phím thật gõ trước phím hiện tại đã được
/// app xử lý, message sửa chữ gửi sau đó không bị chen trước chúng.
pub fn focused_edit(deadline: Instant) -> Option<Target> {
    // SAFETY: các hàm chỉ đọc trạng thái; AttachThreadInput luôn được gỡ trước khi ra khỏi khối.
    let hwnd = unsafe {
        let fg = GetForegroundWindow();
        let thread = GetWindowThreadProcessId(fg, null_mut());
        let me = GetCurrentThreadId();
        if thread == 0 || AttachThreadInput(me, thread, 1) == 0 {
            return None;
        }
        let mut drained = false;
        loop {
            if (GetQueueStatus(QS_KEY) >> 16) & QS_KEY == 0 {
                drained = true;
                break;
            }
            if Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        let focus = GetFocus();
        AttachThreadInput(me, thread, 0);
        if !drained {
            return None;
        }
        focus
    };
    if hwnd.is_null() {
        return None;
    }
    let mut buf = [0u16; 64];
    // SAFETY: buf đủ chỗ, độ dài truyền đúng.
    let n = unsafe { GetClassNameW(hwnd, buf.as_mut_ptr(), buf.len() as i32) };
    let class = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
    let rich = class.starts_with("RichEdit");
    (rich || class.eq_ignore_ascii_case("Edit")).then_some(Target { hwnd, rich })
}

impl Target {
    /// Vị trí con trỏ (không có vùng chọn) và nội dung trước con trỏ.
    fn caret_and_text(&self) -> Option<(usize, Vec<char>)> {
        let len = send(self.hwnd, WM_GETTEXTLENGTH, 0, 0)?;
        if len > MAX_LEN {
            return None;
        }
        let sel = send(self.hwnd, EM_GETSEL, 0, 0)?;
        let (start, end) = (sel & 0xFFFF, (sel >> 16) & 0xFFFF);
        if start != end {
            return None;
        }
        let mut buf = vec![0u16; len + 1];
        let n = send(self.hwnd, WM_GETTEXT, buf.len(), buf.as_mut_ptr() as LPARAM)?;
        let mut text = String::from_utf16_lossy(&buf[..n.min(len)]);
        if self.rich {
            text = text.replace("\r\n", "\r");
        }
        Some((end, text.chars().collect()))
    }

    /// Thay `deleted` (các ký tự ngay trước con trỏ) bằng `insert`.
    /// Trả về false nếu không làm được — khi đó chưa có gì thay đổi trên màn hình.
    pub fn replace(&self, deleted: &str, insert: &str, deadline: Instant) -> bool {
        let deleted: Vec<char> = deleted.chars().collect();

        let caret = loop {
            let (caret, text) = match self.caret_and_text() {
                Some(v) => v,
                None => return false,
            };
            let matches = caret <= text.len()
                && caret >= deleted.len()
                && text[caret - deleted.len()..caret] == deleted[..];
            if matches {
                break caret;
            }
            if Instant::now() >= deadline {
                return false;
            }
            std::thread::sleep(Duration::from_millis(1));
        };
        if send(self.hwnd, EM_SETSEL, caret - deleted.len(), caret as LPARAM).is_none() {
            return false;
        }
        let wide: Vec<u16> = insert.encode_utf16().chain(Some(0)).collect();
        if send(self.hwnd, EM_REPLACESEL, 1, wide.as_ptr() as LPARAM).is_some() {
            return true;
        }
        // Thay thất bại: bỏ vùng chọn để SendInput không gõ đè lên nó.
        let _ = send(self.hwnd, EM_SETSEL, caret, caret as LPARAM);
        false
    }
}
