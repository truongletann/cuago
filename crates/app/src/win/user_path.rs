//! Thêm/bỏ thư mục cài `cua` trong PATH của user (HKCU\Environment\Path),
//! để gõ được `cua --debug`, `cua uninstall` ở cửa sổ terminal mới.

use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_SUCCESS};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_QUERY_VALUE, KEY_SET_VALUE, REG_EXPAND_SZ, RegCloseKey,
    RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
};

use super::wide;
use crate::install::{path_with, path_without};

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: khóa mở thành công ở `open`, đóng đúng một lần.
        unsafe { RegCloseKey(self.0) };
    }
}

/// `write`: cần ghi PATH; chỉ đọc thì xin quyền đọc thôi (chạy được nơi registry chỉ cho đọc).
fn open(write: bool) -> Result<Key, String> {
    let sub = wide("Environment");
    let mut key: HKEY = null_mut();
    // SAFETY: chuỗi kết thúc bằng 0; `key` là biến cục bộ nhận handle.
    let rc = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            sub.as_ptr(),
            0,
            if write {
                KEY_QUERY_VALUE | KEY_SET_VALUE
            } else {
                KEY_QUERY_VALUE
            },
            &mut key,
        )
    };
    if rc == ERROR_SUCCESS {
        Ok(Key(key))
    } else {
        Err(format!("không mở được HKCU\\Environment (mã {rc})"))
    }
}

/// Đọc PATH của user. Chưa có giá trị → chuỗi rỗng; lỗi khác → Err (để không ghi đè
/// mất PATH cũ khi không đọc được).
fn read(key: &Key) -> Result<String, String> {
    let name = wide("Path");
    let mut size = 0u32;
    // SAFETY: lần gọi đầu chỉ hỏi kích thước (lpdata null).
    let rc = unsafe {
        RegQueryValueExW(
            key.0,
            name.as_ptr(),
            null_mut(),
            null_mut(),
            null_mut(),
            &mut size,
        )
    };
    if rc == ERROR_FILE_NOT_FOUND {
        return Ok(String::new());
    }
    if rc != ERROR_SUCCESS {
        return Err(format!("không đọc được PATH (mã {rc})"));
    }
    if size == 0 {
        return Ok(String::new());
    }
    let mut buf = vec![0u16; size as usize / 2 + 1];
    let mut bytes = (buf.len() * 2) as u32;
    // SAFETY: `buf` đủ `bytes` byte, Windows ghi tối đa chừng đó.
    let rc = unsafe {
        RegQueryValueExW(
            key.0,
            name.as_ptr(),
            null_mut(),
            null_mut(),
            buf.as_mut_ptr().cast(),
            &mut bytes,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!("không đọc được PATH (mã {rc})"));
    }
    let units = (bytes as usize / 2).min(buf.len());
    Ok(String::from_utf16_lossy(&buf[..units])
        .trim_end_matches('\0')
        .to_string())
}

fn write(key: &Key, value: &str) -> Result<(), String> {
    let name = wide("Path");
    let data = wide(value);
    // SAFETY: `data` là UTF-16 kết thúc bằng 0, độ dài byte truyền đúng.
    let rc = unsafe {
        RegSetValueExW(
            key.0,
            name.as_ptr(),
            0,
            REG_EXPAND_SZ,
            data.as_ptr().cast(),
            (data.len() * 2) as u32,
        )
    };
    if rc != ERROR_SUCCESS {
        return Err(format!("không ghi được PATH (mã {rc})"));
    }
    // Báo cho Explorer/terminal mới biết biến môi trường đã đổi.
    let env = wide("Environment");
    let mut result = 0usize;
    // SAFETY: chuỗi sống suốt lời gọi đồng bộ; timeout để không treo nếu có cửa sổ bị treo.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            0,
            env.as_ptr() as isize,
            SMTO_ABORTIFHUNG,
            2000,
            &mut result,
        );
    }
    Ok(())
}

pub fn add(dir: &str) -> Result<(), String> {
    let key = open(true)?;
    match path_with(&read(&key)?, dir) {
        Some(new) => write(&key, &new),
        None => Ok(()),
    }
}

pub fn remove(dir: &str) -> Result<(), String> {
    let key = open(true)?;
    match path_without(&read(&key)?, dir) {
        Some(new) => write(&key, &new),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chỉ đọc (không ghi): PATH đọc được phải trùng với PATH user mà Windows báo.
    #[test]
    fn doc_path_user_that() {
        let path = read(&open(false).unwrap()).unwrap();
        assert!(!path.contains('\0'));
        if let Ok(expected) = std::env::var("CUA_EXPECT_USER_PATH") {
            assert_eq!(path, expected);
        }
    }
}
