//! `cua install` / `cua uninstall [--all]`.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use windows_sys::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{
    IsUserAnAdmin, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

use super::wide;
use crate::install::{TASK_NAME, task_xml};

const CREATE_NO_WINDOW: u32 = 0x0800_0000;
const DETACHED_PROCESS: u32 = 0x0000_0008;

fn env_dir(var: &str) -> Result<PathBuf, String> {
    std::env::var_os(var)
        .map(PathBuf::from)
        .ok_or_else(|| format!("thiếu biến môi trường {var}"))
}

/// Thư mục cài binary: %LOCALAPPDATA%\Programs\cua
pub fn install_dir() -> Result<PathBuf, String> {
    Ok(env_dir("LOCALAPPDATA")?.join("Programs").join("cua"))
}

/// Thư mục cấu hình: %APPDATA%\cua
pub fn config_dir() -> Result<PathBuf, String> {
    Ok(env_dir("APPDATA")?.join("cua"))
}

fn run(program: &str, args: &[&str]) -> Result<(), String> {
    let out = Command::new(program)
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("không chạy được {program}: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        let msg = String::from_utf8_lossy(&out.stderr);
        Err(format!("{program} lỗi: {}", msg.trim()))
    }
}

fn is_admin() -> bool {
    // SAFETY: không có tiền điều kiện.
    unsafe { IsUserAnAdmin() != 0 }
}

/// Chạy lại chính `cua` với quyền Admin (hiện hộp UAC), chờ xong và trả về mã thoát.
fn relaunch_elevated(args: &str) -> Result<u32, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let (file, params, verb) = (wide(&exe.to_string_lossy()), wide(args), wide("runas"));
    // SAFETY: SHELLEXECUTEINFOW là POD, khởi tạo 0 hợp lệ; các chuỗi sống tới hết hàm.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = params.as_ptr();
    info.nShow = SW_HIDE;
    // SAFETY: `info` hợp lệ; hProcess được trả về khi thành công (SEE_MASK_NOCLOSEPROCESS).
    if unsafe { ShellExecuteExW(&mut info) } == 0 || info.hProcess.is_null() {
        return Err("cần quyền Admin (hộp UAC đã bị từ chối)".into());
    }
    let mut code = 1u32;
    // SAFETY: hProcess là handle tiến trình hợp lệ vừa nhận; chờ rồi đọc mã thoát.
    unsafe {
        WaitForSingleObject(info.hProcess, INFINITE);
        GetExitCodeProcess(info.hProcess, &mut code);
        windows_sys::Win32::Foundation::CloseHandle(info.hProcess);
    }
    Ok(code)
}

/// Dừng các bản `cua` khác đang chạy (trừ chính tiến trình này).
fn stop_others() {
    let filter = format!("PID ne {}", std::process::id());
    let _ = run("taskkill", &["/F", "/IM", "cua.exe", "/FI", &filter]);
}

fn write_task_xml(xml: &str) -> Result<PathBuf, String> {
    // schtasks đọc XML dạng UTF-16 LE có BOM.
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(xml.encode_utf16().flat_map(u16::to_le_bytes));
    let path = std::env::temp_dir().join("cua-task.xml");
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

pub fn install() -> Result<(), String> {
    if !is_admin() {
        return match relaunch_elevated("install")? {
            0 => {
                println!(
                    "Đã cài: cua sẽ tự chạy mỗi lần đăng nhập Windows và đang chạy ở khay hệ thống."
                );
                Ok(())
            }
            c => Err(format!("cài đặt thất bại (mã {c})")),
        };
    }
    let dir = install_dir()?;
    let target = dir.join("cua.exe");
    let current = std::env::current_exe().map_err(|e| e.to_string())?;

    stop_others();
    if !same_file(&current, &target) {
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::copy(&current, &target).map_err(|e| format!("không chép được binary: {e}"))?;
    }

    let user = format!(
        "{}\\{}",
        std::env::var("USERDOMAIN").unwrap_or_default(),
        std::env::var("USERNAME").unwrap_or_default()
    );
    let xml = write_task_xml(&task_xml(&target.to_string_lossy(), &user))?;
    let result = run(
        "schtasks",
        &[
            "/Create",
            "/TN",
            TASK_NAME,
            "/XML",
            &xml.to_string_lossy(),
            "/F",
        ],
    );
    let _ = std::fs::remove_file(&xml);
    result?;
    run("schtasks", &["/Run", "/TN", TASK_NAME])?;
    if let Err(e) = super::user_path::add(&dir.to_string_lossy()) {
        eprintln!("cảnh báo: không thêm được vào PATH ({e}); dùng đường dẫn đầy đủ tới cua.exe");
    }
    println!("Đã cài vào {}", target.display());
    Ok(())
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

pub fn uninstall(all: bool) -> Result<(), String> {
    if !is_admin() {
        let args = if all { "uninstall --all" } else { "uninstall" };
        return match relaunch_elevated(args)? {
            0 => {
                println!("Đã gỡ cua.");
                Ok(())
            }
            c => Err(format!("gỡ cài đặt thất bại (mã {c})")),
        };
    }
    stop_others();
    // Task có thể chưa từng được tạo: bỏ qua lỗi.
    let _ = run("schtasks", &["/Delete", "/TN", TASK_NAME, "/F"]);
    if !all {
        return Ok(());
    }

    let config = config_dir()?;
    let _ = std::fs::remove_dir_all(&config);

    // Không xóa được file .exe đang chạy: nhờ cmd xóa sau khi tiến trình này thoát.
    let dir = install_dir()?;
    let _ = super::user_path::remove(&dir.to_string_lossy());
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let script = format!(
        "ping -n 3 127.0.0.1 >nul & rmdir /S /Q \"{}\" & del /F /Q \"{}\"",
        dir.display(),
        exe.display()
    );
    Command::new("cmd")
        .raw_arg(format!("/C {script}"))
        .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
