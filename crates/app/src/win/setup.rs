//! `cua install` / `cua uninstall [--all]`.

use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::ptr::null_mut;

use windows_sys::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{
    IsUserAnAdmin, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    IDYES, MB_ICONERROR, MB_ICONINFORMATION, MB_ICONQUESTION, MB_SETFOREGROUND, MB_YESNO,
    MessageBoxW, SW_HIDE,
};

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

fn write_task_xml(xml: &str) -> Result<PathBuf, String> {
    // schtasks đọc XML dạng UTF-16 LE có BOM.
    let mut bytes = vec![0xFF, 0xFE];
    bytes.extend(xml.encode_utf16().flat_map(u16::to_le_bytes));
    let path = std::env::temp_dir().join("cua-task.xml");
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Tùy chọn chung cho install/uninstall.
#[derive(Clone, Copy, Default)]
pub struct Opts {
    /// Hiện hộp thoại báo kết quả (khi chạy bằng nhấp đúp / từ menu khay, không có terminal).
    pub notify: bool,
    /// PID tiến trình cha đang chờ bản chạy quyền Admin — không được dừng nó.
    pub parent: Option<u32>,
}

/// Dừng các bản `cua` khác đang chạy (trừ chính tiến trình này và tiến trình cha).
fn stop_others(parent: Option<u32>) {
    let mut args = vec!["/F".to_string(), "/IM".into(), "cua.exe".into()];
    for pid in std::iter::once(std::process::id()).chain(parent) {
        args.push("/FI".into());
        args.push(format!("PID ne {pid}"));
    }
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let _ = run("taskkill", &args);
}

/// Chạy lại với quyền Admin, báo PID của mình để bản con không dừng nhầm.
fn elevate(command: &str) -> Result<u32, String> {
    relaunch_elevated(&format!("{command} --parent {}", std::process::id()))
}

/// Hộp thoại thông báo (dùng khi không có terminal).
pub fn message(text: &str, error: bool) {
    let (text, title) = (wide(text), wide("cua"));
    let icon = if error {
        MB_ICONERROR
    } else {
        MB_ICONINFORMATION
    };
    // SAFETY: chuỗi kết thúc bằng 0, sống suốt lời gọi đồng bộ.
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            icon | MB_SETFOREGROUND,
        )
    };
}

/// Hỏi Có/Không. Trả về true nếu chọn Có.
pub fn ask(text: &str) -> bool {
    let (text, title) = (wide(text), wide("cua"));
    // SAFETY: chuỗi kết thúc bằng 0, sống suốt lời gọi đồng bộ.
    let r = unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND,
        )
    };
    r == IDYES
}

/// Đang chạy bản đã cài (trong %LOCALAPPDATA%\Programs\cua) hay chưa.
pub fn is_installed_copy() -> bool {
    match (std::env::current_exe(), install_dir()) {
        (Ok(exe), Ok(dir)) => same_file(&exe, &dir.join("cua.exe")),
        _ => false,
    }
}

/// Từ menu khay: chạy `cua uninstall --all` ở tiến trình riêng (không chặn luồng hook).
pub fn spawn_uninstall_all() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    Command::new(exe)
        .args(["uninstall", "--all", "--notify"])
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

const INSTALLED_MSG: &str = "Đã cài cua. Icon V ở khay hệ thống; Ctrl+Shift để chuyển Anh/Việt.\ncua sẽ tự chạy mỗi lần đăng nhập Windows.";

pub fn install(o: Opts) -> Result<(), String> {
    if !is_admin() {
        return match elevate("install")? {
            0 => {
                println!("{INSTALLED_MSG}");
                if o.notify {
                    message(INSTALLED_MSG, false);
                }
                Ok(())
            }
            c => Err(format!("cài đặt thất bại (mã {c})")),
        };
    }
    let dir = install_dir()?;
    let target = dir.join("cua.exe");
    let current = std::env::current_exe().map_err(|e| e.to_string())?;

    stop_others(o.parent);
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
    // Chạy thẳng với quyền Admin (không có tiến trình cha chờ) thì tự báo.
    if o.notify && o.parent.is_none() {
        message(INSTALLED_MSG, false);
    }
    Ok(())
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => false,
    }
}

pub fn uninstall(all: bool, o: Opts) -> Result<(), String> {
    let done = if all {
        "Đã gỡ sạch cua (khởi động cùng Windows, cấu hình, file cua.exe)."
    } else {
        "Đã gỡ cua khỏi khởi động cùng Windows."
    };
    if !is_admin() {
        let command = if all { "uninstall --all" } else { "uninstall" };
        return match elevate(command)? {
            0 => {
                println!("{done}");
                if o.notify {
                    message(done, false);
                }
                Ok(())
            }
            c => Err(format!("gỡ cài đặt thất bại (mã {c})")),
        };
    }
    stop_others(o.parent);
    // Task có thể chưa từng được tạo: bỏ qua lỗi.
    let _ = run("schtasks", &["/Delete", "/TN", TASK_NAME, "/F"]);
    if all {
        let _ = std::fs::remove_dir_all(config_dir()?);
        let dir = install_dir()?;
        let _ = super::user_path::remove(&dir.to_string_lossy());
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        // File .exe còn đang chạy (cả tiến trình cha đang hiện thông báo) nên chưa xóa được:
        // nhờ cmd thử lại mỗi giây, tối đa ~60 giây, xóa xong thì dừng.
        let (d, e) = (dir.display(), exe.display());
        let script = format!(
            "for /L %i in (1,1,60) do @(ping -n 2 127.0.0.1 >nul & rmdir /S /Q \"{d}\" 2>nul & del /F /Q \"{e}\" 2>nul & if not exist \"{d}\" if not exist \"{e}\" exit)"
        );
        Command::new("cmd")
            .raw_arg(format!("/C {script}"))
            .creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS)
            .spawn()
            .map_err(|e| e.to_string())?;
    }
    println!("{done}");
    if o.notify && o.parent.is_none() {
        message(done, false);
    }
    Ok(())
}
