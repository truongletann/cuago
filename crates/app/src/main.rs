//! `cua` — bộ gõ Telex cho lập trình viên.

mod keys;
#[cfg(windows)]
mod win;

use std::process::ExitCode;

const HELP: &str = "\
cua — bộ gõ Telex cho lập trình viên

Cách dùng:
  cua              chạy bộ gõ
  cua --debug      chạy và in phím bắt được, bộ đệm, số Backspace gửi đi
  cua install      đăng ký chạy cùng Windows
  cua uninstall [--all]
  cua update
  cua --version
";

enum Cmd {
    Run { debug: bool },
    Install,
    #[allow(dead_code)] // dùng khi làm lệnh uninstall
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
            (Value(v), Cmd::Run { .. }) => match v.to_str() {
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
    let cmd = match parse() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("lỗi: {e}\n\n{HELP}");
            return ExitCode::FAILURE;
        }
    };
    match cmd {
        Cmd::Help => print!("{HELP}"),
        Cmd::Version => println!("cua {}", env!("CARGO_PKG_VERSION")),
        Cmd::Run { debug } => return run(debug),
        Cmd::Install | Cmd::Uninstall { all: _ } | Cmd::Update => {
            eprintln!("lệnh này chưa được làm trong bản hiện tại");
            return ExitCode::FAILURE;
        }
    }
    ExitCode::SUCCESS
}

#[cfg(windows)]
fn run(debug: bool) -> ExitCode {
    match win::run(debug) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("lỗi: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(not(windows))]
fn run(_debug: bool) -> ExitCode {
    eprintln!("cua v1 chỉ hỗ trợ Windows");
    ExitCode::FAILURE
}
