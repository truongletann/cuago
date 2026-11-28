# CLAUDE.md — `cua` (Bộ gõ Telex thuần Rust)

Bộ gõ tiếng Việt **chỉ Telex**, Rust thuần, **1 file `.exe`** cho dev. v1 chỉ Windows 10/11. License **MIT**.
Yêu cầu tính năng đầy đủ: **`SPEC.md`** — đọc trước khi làm bất kỳ tính năng nào.

## Kiến trúc (Cargo Workspace)
- `crates/core` — Telex engine, Smart Bypass, Auto Restore, Macro, parser config. **Không phụ thuộc OS, không dependency ngoài.**
- `crates/app` — CLI, tray V/E, update, OS adapter (hook bàn phím + chuột, `SendInput`, Task Scheduler).

## Stack (hướng B — mục tiêu binary < 1MB, giới hạn cứng 2MB)
| Việc | Dùng | Không dùng |
|---|---|---|
| Win32 (hook, SendInput, tray, WinHTTP) | `windows-sys` | `windows`, `tray-icon`, `winit` |
| CLI | `lexopt` | `clap` |
| Config/Macro | parser tập con TOML tự viết | `serde`, `toml` |
| Update | WinHTTP + link `releases/latest/download/...` | `ureq`, rustls, `serde_json`, `tokio` |
| Chữ ký update | `ed25519-compact` | — |

Thêm dependency mới: phải nêu lý do + mức tăng dung lượng (đo bằng `cargo bloat`).

## Nguồn tham khảo (`_ref/`, không commit)
| Repo | License | Tra cứu khi cần |
|---|---|---|
| `cay` (C++) | GPL-3.0 | Smart Visual Backspace, Bypass, Auto Restore, kiến trúc tối giản |
| `OpenKey` (C++) | GPL-3.0 | Per-App State, fix autocomplete Chrome/Excel, hook ổn định |
| `VKey` (C++) | GPL-3.0 | Tầng Windows hiện đại, phím tắt, reset buffer |
| `ibus-bamboo` (Go) | GPL-3.0 | Xử lý backspace, nhận diện ứng dụng |
| `bamboo-core` (Go) | MIT | Luật âm vị, bỏ dấu tự do, kiểm tra âm tiết hợp lệ |
| `vi-rs` (Rust) | MIT | Quy tắc dấu, vị trí đặt dấu |

- **GPL-3.0: chỉ đọc để hiểu cơ chế, tự viết lại.** Không copy, không dịch từng dòng, không port code.
- MIT: được tái sử dụng code, ghi công trong `THIRD_PARTY_NOTICES`.
- Bài toán khó (vd. lặp chữ Chrome Omnibox, nhận diện tiếng Anh): so sánh ngắn cách các repo trên giải quyết, nêu ưu/nhược, rồi mới chốt.

## Quy tắc bắt buộc
- **TDD cho `crates/core`:** viết test trước cho mọi luật gõ / bug fix. Dạng test: chuỗi phím → chuỗi kết quả + số Backspace.
- **Trước khi báo xong:** `cargo test --workspace` và `cargo clippy --workspace --all-targets -- -D warnings` phải pass (hook Stop tự chạy, lỗi thì phải sửa).
- **`unsafe`:** chỉ trong `crates/app` (tầng Win32). Mỗi block có comment `// SAFETY: ...`.
- **Debug app thật** (Chrome, VS Code, Terminal, Excel): dựa vào log `cua --debug` (phím bắt được, buffer, số Backspace) để tìm nguyên nhân gốc trước khi sửa.
- **Test đầu-cuối tầng Windows:** sau khi sửa `crates/app/src/win/`, build debug (`cargo build`) rồi chạy `tools/e2e-winforms.ps1` và `tools/e2e-notepad.ps1` (bản debug + biến `CUA_TEST_INJECTED` cho hook xử lý phím giả lập). Script mở cửa sổ/tab thử và gõ tự động — báo người dùng không chạm chuột/phím trong lúc chạy.
- **Notepad Windows 11:** SendInput nhiều ký tự Unicode sau Backspace bị hỏng ("is" → "ss"); `notepad.exe` dùng kênh `EM_REPLACESEL` (`win/edit_channel.rs`).
