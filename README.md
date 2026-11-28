<p align="center"><img src="assets/logo.png" width="96" alt="cua"></p>

# cua

Bộ gõ tiếng Việt **chỉ Telex**, viết bằng Rust, 1 file `.exe` (~400KB) cho lập trình viên. Windows 10/11.

- Chữ hiện thẳng, không gạch chân; chống nuốt/lặp chữ trên thanh địa chỉ Chrome/Edge.
- Bỏ dấu tự do (`tieesng`, `tieengs` → tiếng), `w` sau vần (`luuw` → lưu), đặt dấu kiểu cũ (hòa, thủy).
- Tự trả từ tiếng Anh về nguyên văn (`text`, `class`, `return`), không đụng `camelCase`, cho kéo dài chữ (`trờiiii`).
- Nhớ Anh/Việt theo từng app, kể cả sau khi khởi động lại (mặc định tiếng Anh ở terminal/IDE; bấm Ctrl+Shift trong app nào thì app đó nhớ lựa chọn mới).

## Dùng

```powershell
cua install            # chạy cùng Windows (hỏi quyền Admin 1 lần), bắt đầu chạy luôn
cua uninstall --all    # gỡ sạch: dừng, bỏ khởi động cùng Windows, xóa cấu hình và file exe
cua --debug            # in phím bắt được, bộ đệm, số Backspace gửi đi
```

| Phím | Tác dụng |
|---|---|
| `Ctrl+Shift` (bấm rồi nhả) | Chuyển Anh/Việt (không đụng `Ctrl+Shift+P`…) |
| `Esc` | Trả từ đang gõ về đúng phím đã gõ |
| Click icon khay | Chuyển Anh/Việt; chuột phải: menu |

## Cấu hình (tùy chọn)

`%APPDATA%\cua\config.toml`:

```toml
[macros]               # bung khi gõ Space/Enter/Tab
"@@" = "me@example.com"
btw = "by the way"

[apps]                 # chế độ mặc định theo app: "V" hoặc "E"
"code.exe" = "V"
```

## Phát triển

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release
```

Yêu cầu chi tiết: [SPEC.md](SPEC.md). Quy tắc code: [CLAUDE.md](CLAUDE.md). License: MIT.
