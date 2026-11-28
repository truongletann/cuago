//! `cua` — bộ gõ Telex cho lập trình viên.

// Không mở cửa sổ console khi chạy nền; lệnh CLI tự gắn vào console của terminal cha.
#![cfg_attr(windows, windows_subsystem = "windows")]

mod apps;
mod install;
mod keys;
#[cfg(windows)]
mod win;

use std::process::ExitCode;

const HELP: &str = "\
cua — bộ gõ Telex cho lập trình viên

Cách dùng:
  cua                    chạy bộ gõ (icon V/E ở khay hệ thống)
  cua --debug            chạy và in phím bắt được, bộ đệm, số Backspace gửi đi
  cua install            đăng ký chạy cùng Windows (hỏi quyền Admin 1 lần)
  cua uninstall          gỡ khởi động cùng Windows, dừng cua
  cua uninstall --all    như trên + xóa cấu hình và chính file cua.exe
  cua update             cập nhật bản mới
  cua --version

Cấu hình (tùy chọn): %APPDATA%\\cua\\config.toml
";

enum Cmd {
    Run { debug: bool },
    Install,
    Uninstall { all: bool },
    Update,
    Help,
    Version,
}

fn parse() -> Result<Cmd, lexopt::Error> {
    use lexopt::prelude::*;
    let mut p = lexopt::Parser::from_env();
    let mut cmd = Cmd::Run { debug: false };
    while let Some(arg) = p.next()? {
        cmd = match (arg, cmd) {
            (Long("debug"), Cmd::Run { .. }) => Cmd::Run { debug: true },
            (Long("all"), Cmd::Uninstall { .. }) => Cmd::Uninstall { all: true },
            (Long("help") | Short('h'), _) => Cmd::Help,
            (Long("version") | Short('V'), _) => Cmd::Version,
            (Value(v), Cmd::Run { debug: false }) => match v.to_str() {
                Some("install") => Cmd::Install,
                Some("uninstall") => Cmd::Uninstall { all: false },
                Some("update") => Cmd::Update,
                _ => return Err(Value(v).unexpected()),
            },
            (arg, _) => return Err(arg.unexpected()),
        };
    }
    Ok(cmd)
}

fn main() -> ExitCode {
    #[cfg(windows)]
    win::attach_console();

    let cmd = match parse() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("lỗi: {e}\n\n{HELP}");
            return ExitCode::FAILURE;
        }
    };
    let result = match cmd {
        Cmd::Help => {
            print!("{HELP}");
            Ok(())
        }
        Cmd::Version => {
            println!("cua {}", env!("CARGO_PKG_VERSION"));
            Ok(())
        }
        Cmd::Run { debug } => run(debug),
        Cmd::Install => install(),
        Cmd::Uninstall { all } => uninstall(all),
        Cmd::Update => Err(
            "lệnh update chưa có: cần chốt repo GitHub phát hành và khóa ký bản cập nhật".into(),
        ),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("lỗi: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(windows)]
fn load_config() -> Result<cua_core::Config, String> {
    let path = win::setup::config_dir()?.join("config.toml");
    match std::fs::read_to_string(&path) {
        Ok(text) => cua_core::Config::parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(cua_core::Config::default()),
        Err(e) => Err(format!("không đọc được {}: {e}", path.display())),
    }
}

/// Lựa chọn Anh/Việt theo app đã lưu từ lần chạy trước. File hỏng thì bỏ qua (tự ghi lại sau).
#[cfg(windows)]
fn load_saved_apps() -> std::collections::HashMap<String, bool> {
    win::apps_file()
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok())
        .and_then(|t| cua_core::Config::parse(&t).ok())
        .map(|c| c.apps)
        .unwrap_or_default()
}

#[cfg(windows)]
fn run(debug: bool) -> Result<(), String> {
    win::run(debug, load_config()?, load_saved_apps())
}

#[cfg(windows)]
fn install() -> Result<(), String> {
    win::setup::install()
}

#[cfg(windows)]
fn uninstall(all: bool) -> Result<(), String> {
    win::setup::uninstall(all)
}

#[cfg(not(windows))]
fn run(_debug: bool) -> Result<(), String> {
    Err("cua v1 chỉ hỗ trợ Windows".into())
}

#[cfg(not(windows))]
fn install() -> Result<(), String> {
    run(false)
}

#[cfg(not(windows))]
fn uninstall(_all: bool) -> Result<(), String> {
    run(false)
}
