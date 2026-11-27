//! Tầng Windows: low-level keyboard hook + SendInput.

mod inject;

use std::cell::RefCell;
use std::ptr::null_mut;

use cua_core::{Action, Engine};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, GetKeyState};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetMessageW, HC_ACTION, KBDLLHOOKSTRUCT, LLKHF_EXTENDED,
    LLKHF_INJECTED, MSG, SetWindowsHookExW, TranslateMessage, WH_KEYBOARD_LL, WM_KEYDOWN, WM_KEYUP,
    WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::keys::{self, Kind, Mods, ToggleDetector, vk};
use inject::{MAGIC, Original};

struct State {
    engine: Engine,
    vietnamese: bool,
    toggle: ToggleDetector,
    debug: bool,
}

thread_local! {
    static STATE: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn pressed(v: u32) -> bool {
    // SAFETY: GetAsyncKeyState chỉ đọc trạng thái phím, không có tiền điều kiện.
    unsafe { GetAsyncKeyState(v as i32) < 0 }
}

fn current_mods() -> Mods {
    // SAFETY: GetKeyState chỉ đọc trạng thái phím, không có tiền điều kiện.
    let caps = unsafe { GetKeyState(vk::CAPITAL as i32) } & 1 != 0;
    Mods {
        shift: pressed(vk::SHIFT),
        caps,
        command: pressed(vk::CONTROL) || pressed(vk::MENU) || pressed(vk::LWIN) || pressed(vk::RWIN),
    }
}

/// Việc cần làm sau khi xử lý xong (thực hiện ngoài `RefCell` để tránh gọi lồng).
enum Outcome {
    Pass,
    /// Nuốt phím gốc, gửi Action (và gửi lại phím gốc nếu `pass`).
    Replace(Action),
}

fn handle(st: &mut State, kb: &KBDLLHOOKSTRUCT, down: bool) -> Outcome {
    if st.toggle.event(kb.vkCode, down) {
        st.vietnamese = !st.vietnamese;
        st.engine.reset();
        if st.debug {
            println!("== chế độ: {}", if st.vietnamese { "V (tiếng Việt)" } else { "E (English)" });
        }
    }
    if !down || !st.vietnamese {
        return Outcome::Pass;
    }

    let kind = keys::classify(kb.vkCode, current_mods());
    let before = st.engine.current().to_string();
    let action = match kind {
        Kind::Letter(c) => st.engine.press(c),
        Kind::Boundary => st.engine.press(' '),
        Kind::Backspace => st.engine.backspace(),
        Kind::Escape => st.engine.escape(),
        Kind::Reset => {
            st.engine.reset();
            return Outcome::Pass;
        }
        Kind::Ignore => return Outcome::Pass,
    };
    if st.debug {
        println!(
            "{kind:?}  {before:?} -> {:?}  | xóa {} gõ {:?} {}",
            st.engine.current(),
            action.delete,
            action.insert,
            if action.pass { "+ phím gốc" } else { "(nuốt phím)" },
        );
    }
    if action.pass && action.delete == 0 && action.insert.is_empty() {
        Outcome::Pass
    } else {
        Outcome::Replace(action)
    }
}

unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        // SAFETY: với WH_KEYBOARD_LL và code == HC_ACTION, lparam trỏ tới KBDLLHOOKSTRUCT
        // hợp lệ trong suốt lời gọi này.
        let kb = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
        let msg = wparam as u32;
        let down = msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN;
        let up = msg == WM_KEYUP || msg == WM_SYSKEYUP;
        let ours = kb.dwExtraInfo == MAGIC;
        let injected = kb.flags & LLKHF_INJECTED != 0;

        if (down || up) && !ours && !injected {
            let outcome = STATE.with(|s| match s.try_borrow_mut() {
                Ok(mut s) => s.as_mut().map(|st| handle(st, kb, down)),
                Err(_) => None,
            });
            if let Some(Outcome::Replace(action)) = outcome {
                let original = action.pass.then_some(Original {
                    vk: kb.vkCode as u16,
                    scan: kb.scanCode as u16,
                    extended: kb.flags & LLKHF_EXTENDED != 0,
                });
                inject::send(&action, original.as_ref());
                return 1;
            }
        }
    }
    // SAFETY: chuyển tiếp nguyên vẹn tham số hook cho hook kế tiếp.
    unsafe { CallNextHookEx(null_mut(), code, wparam, lparam) }
}

pub fn run(debug: bool) -> Result<(), String> {
    STATE.with(|s| {
        *s.borrow_mut() = Some(State {
            engine: Engine::new(),
            vietnamese: true,
            toggle: ToggleDetector::default(),
            debug,
        })
    });

    // SAFETY: lấy handle của chính module đang chạy (tham số null), luôn hợp lệ.
    let module = unsafe { GetModuleHandleW(null_mut()) };
    // SAFETY: hook_proc có đúng chữ ký HOOKPROC và sống suốt chương trình;
    // hook gắn vào luồng hiện tại, luồng này chạy vòng lặp message bên dưới.
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), module, 0) };
    if hook.is_null() {
        return Err("không cài được keyboard hook".into());
    }
    if debug {
        println!("cua --debug: đang chạy, chế độ V. Ctrl+Shift để chuyển Anh/Việt, Ctrl+C để thoát.");
    }

    // SAFETY: MSG là POD, khởi tạo toàn 0 là hợp lệ.
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    // SAFETY: con trỏ tới `msg` hợp lệ trong suốt vòng lặp; hwnd null = mọi message của luồng.
    while unsafe { GetMessageW(&mut msg, null_mut(), 0, 0) } > 0 {
        // SAFETY: `msg` vừa được GetMessageW điền dữ liệu hợp lệ.
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    Ok(())
}
