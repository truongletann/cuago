//! `cua-release` — công cụ của người phát hành `cua`:
//!
//! ```text
//! cua-release keygen [KEY]        tạo cặp khóa; in khóa công khai để nhúng vào cua
//! cua-release sign FILE [KEY]     ký FILE → FILE.sig (64 byte chữ ký ed25519)
//! cua-release verify FILE PUBHEX  kiểm tra FILE.sig bằng khóa công khai
//! ```
//!
//! KEY mặc định: `%USERPROFILE%\.cua\release.key` (hex 64 byte). Khóa bí mật không bao giờ
//! được in ra màn hình hay commit vào repo.

use std::path::PathBuf;
use std::process::ExitCode;

use ed25519_compact::{KeyPair, PublicKey, Signature};

fn default_key() -> PathBuf {
    let home = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .unwrap_or_default();
    PathBuf::from(home).join(".cua").join("release.key")
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str) -> Result<Vec<u8>, String> {
    let s = s.trim();
    if !s.len().is_multiple_of(2) {
        return Err("chuỗi hex có độ dài lẻ".into());
    }
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|e| e.to_string()))
        .collect()
}

fn keygen(path: PathBuf) -> Result<(), String> {
    if path.exists() {
        return Err(format!(
            "{} đã tồn tại — không ghi đè (mất khóa cũ thì các bản cài sẵn không cập nhật được nữa)",
            path.display()
        ));
    }
    let kp = KeyPair::generate();
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(&path, hex(kp.sk.as_ref())).map_err(|e| e.to_string())?;
    println!("Đã lưu khóa bí mật: {}", path.display());
    println!("→ Sao lưu file này ở nơi an toàn. KHÔNG commit, KHÔNG chia sẻ.");
    println!("Khóa công khai (nhúng vào crates/app/src/update.rs):");
    println!("{}", hex(kp.pk.as_ref()));
    Ok(())
}

fn load_keypair(path: PathBuf) -> Result<KeyPair, String> {
    let text = std::fs::read_to_string(&path)
        .map_err(|e| format!("không đọc được khóa {}: {e}", path.display()))?;
    KeyPair::from_slice(&unhex(&text)?).map_err(|e| format!("khóa hỏng: {e}"))
}

fn sign(file: PathBuf, key: PathBuf) -> Result<(), String> {
    let kp = load_keypair(key)?;
    let data = std::fs::read(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    let sig = kp.sk.sign(&data, None);
    // Tự kiểm tra lại trước khi ghi.
    kp.pk
        .verify(&data, &sig)
        .map_err(|e| format!("tự kiểm tra thất bại: {e}"))?;
    let out = PathBuf::from(format!("{}.sig", file.display()));
    std::fs::write(&out, sig.as_ref()).map_err(|e| e.to_string())?;
    println!("Đã ký: {}", out.display());
    println!("Khóa công khai: {}", hex(kp.pk.as_ref()));
    Ok(())
}

fn verify(file: PathBuf, pubhex: &str) -> Result<(), String> {
    let pk = PublicKey::from_slice(&unhex(pubhex)?).map_err(|e| e.to_string())?;
    let data = std::fs::read(&file).map_err(|e| e.to_string())?;
    let sig_path = PathBuf::from(format!("{}.sig", file.display()));
    let sig = std::fs::read(&sig_path).map_err(|e| format!("{}: {e}", sig_path.display()))?;
    let sig = Signature::from_slice(&sig).map_err(|e| e.to_string())?;
    pk.verify(&data, &sig)
        .map_err(|_| "CHỮ KÝ KHÔNG HỢP LỆ".to_string())?;
    println!("Chữ ký hợp lệ.");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let arg = |i: usize| args.get(i).map(PathBuf::from);
    let result = match args.first().map(String::as_str) {
        Some("keygen") => keygen(arg(1).unwrap_or_else(default_key)),
        Some("sign") if args.len() >= 2 => {
            sign(arg(1).unwrap(), arg(2).unwrap_or_else(default_key))
        }
        Some("verify") if args.len() == 3 => verify(arg(1).unwrap(), &args[2]),
        _ => {
            Err("cách dùng: cua-release keygen [KEY] | sign FILE [KEY] | verify FILE PUBHEX".into())
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("lỗi: {e}");
            ExitCode::FAILURE
        }
    }
}
