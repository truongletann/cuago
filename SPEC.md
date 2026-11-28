# SPEC v1.0 — Bộ gõ Telex thuần Rust cho Lập trình viên

> **License: MIT. Engine tự viết.** [`tctvn/cay`](https://github.com/tctvn/cay) (C++) là nguồn tham khảo chính cho thuật toán lõi Telex, cơ chế *Smart Visual Backspace* (chống nuốt/lặp chữ trên Chrome, VS Code, IntelliJ), *Smart Bypass* (camelCase, snake_case) và *Auto Restore*. Vì cay, OpenKey, VKey và ibus-bamboo dùng **GPL-3.0**, chỉ được đọc để hiểu ý tưởng rồi tự viết lại, **không copy/port code**. Code chỉ được tái sử dụng từ nguồn MIT: `vi-rs`, `bamboo-core` (giữ ghi công trong `THIRD_PARTY_NOTICES`).

## 1. Định hướng & Kiến trúc cốt lõi

- **Ngôn ngữ:** Rust thuần 100%, biên dịch ra 1 file chạy duy nhất (Single Binary).
- **Tối ưu build (`Cargo.toml`):** `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`, `panic = "abort"`.
- **Hiệu năng mục tiêu:** Dung lượng mục tiêu **< 1MB** (giới hạn cứng 2MB, kiểm tra trong CI bằng `cargo-bloat`), RAM ~3–5MB, độ trễ xử lý phím gần như bằng 0, không chạy dịch vụ nền thừa.
- **Kiến trúc Cargo Workspace:**
  - `crates/core`: Thuần logic Telex, Smart Bypass, Auto Restore, Macro. Không phụ thuộc OS, có bộ Unit Test (`cargo test`) phủ đầy đủ các case biên.
  - `crates/app`: Tầng CLI, System Tray, Auto-Update và OS Hook Adapter.
- **Lộ trình đa nền tảng:** **v1 chỉ hỗ trợ Windows 10/11.** Các giai đoạn sau: macOS (Intel/Apple Silicon), rồi Linux (Fcitx5) và Android. Lưu ý: Linux (addon Fcitx5) và Android (InputMethodService, Rust qua JNI) không giữ được nguyên tắc single binary thuần Rust.

## 2. Bộ quy tắc gõ Telex

- **Cú pháp Telex chuẩn:**
  - Dấu mũ/móc: `aa` → â, `oo` → ô, `ee` → ê, `dd` → đ, `w` → ă/ư/ơ.
  - Dấu thanh: `s` (sắc), `f` (huyền), `r` (hỏi), `x` (ngã), `j` (nặng), `z` (xóa dấu).
- **Gõ nhanh móc:** `w` đặt sau tổ hợp phím (`luuw` → lưu, `huouw` → hươu).
- **Bỏ dấu tự do:** Cho phép đặt dấu thanh ở bất kỳ vị trí nào trong từ (`tiengs` → tiếng).
- **Kiểu đặt dấu cố định:** Mặc định **kiểu cũ** (dấu ở nguyên âm đầu: `hòa`, `thúy`, `khỏe`). Kiểu mới (`hoà`, `thuý`, `khoẻ`) không hỗ trợ trong v1.
- **Gõ đúp để ra ký tự gốc:** Gõ phím dấu lần 2 để hủy dấu và giữ chữ cái (`ss` → `s`, `ww` → `w`, `aaa` → `aa`).
- **Chữ hoa:** Giữ đúng hoa/thường theo phím gõ, kể cả Caps Lock (`Vieejt` → Việt, `VIEEJT` → VIỆT).

## 3. Trải nghiệm gõ chuẩn Dev (Core UX)

- **Direct Input (Không Preedit):** Văn bản xuất hiện trực tiếp, không gạch chân/vùng nháp, không chớp giật màn hình.
- **Chống nuốt chữ & lặp chữ:** Xử lý triệt để lỗi nhảy con trỏ/lặp ký tự trên thanh địa chỉ Chrome/Edge, VS Code, IntelliJ, Excel (tham khảo Smart Visual Backspace từ cay).
- **Smart Bypass & Auto Restore:**
  - Tự nhận diện camelCase, snake_case, cú pháp code để ngừng bỏ dấu.
  - Tự khôi phục từ tiếng Anh khi nhấn Space nếu lỡ bị biến dạng. Dựa trên luật âm vị (không dùng từ điển): từ đã biến đổi mà không phải âm tiết tiếng Việt hợp lệ thì trả về phím gốc (`text`, `class`, `return`). Thêm danh sách nhỏ từ Anh ra chữ Việt hiếm gặp: `is`, `if`, `of`, `or`, `us`. Giới hạn chấp nhận: từ Anh trùng chữ Việt thật (`this` → thí, `mix` → Mĩ, `as` → á) không khôi phục — dùng `Esc`.
  - Không cản trở teencode hoặc kéo dài chữ (`trờiiiiiiii`).
- **Reset buffer thông minh:** Tự động xóa bộ đệm từ đang gõ khi click chuột (bắt qua mouse hook `WH_MOUSE_LL`), nhấn phím điều hướng (Arrow, Home, End, Tab, Enter) hoặc tổ hợp phím tắt (Ctrl/Win + phím).
- **Per-App State:** Tự động nhớ hoặc chuyển chế độ Anh–Việt theo ứng dụng đang focus (ví dụ: mặc định Tiếng Anh ở Terminal/VS Code, Tiếng Việt ở Chrome/Slack/Zalo). Nhận diện app theo tên file thực thi (`code.exe`). Lựa chọn của người dùng (Ctrl+Shift / click icon) được ghi lại vào `%APPDATA%\cua\apps.toml` và nhớ cả sau khi khởi động lại (giống SmartSwitchKey của OpenKey). Ưu tiên: lựa chọn đã lưu → mục `[apps]` trong `config.toml` → mặc định có sẵn.
- **Phím tắt:**
  - Chuyển Anh/Việt: `Ctrl + Shift` (Windows; macOS sau này là `Cmd + Shift`). **Chỉ kích hoạt khi nhả phím** và giữa lúc nhấn–nhả không có phím nào khác, để không xung đột với `Ctrl+Shift+P/F/K…`. v1 không cho đổi tổ hợp.
  - Tạm tắt bỏ dấu cho từ hiện tại: nhấn `Esc` (phím `Esc` vẫn được chuyển tiếp cho app). Không dùng "giữ Shift" vì xung đột với gõ chữ hoa.
- **Gõ tắt (Macro):** Đọc danh sách gõ tắt cơ bản (ví dụ `@@` → email) từ 1 file TOML siêu gọn (tùy chọn, không có file vẫn chạy bình thường). File: `%APPDATA%\cua\config.toml`, mục `[macros]`. Macro bung khi gõ Space/Enter/Tab ngay sau cụm khớp chính xác (phân biệt hoa thường); dấu câu không kích hoạt.

## 4. Giao diện, Cài đặt, Gỡ bỏ & Cập nhật (CLI-first)

- **Zero-Config:** Tải về bật lên là dùng ngay với bộ cấu hình tối ưu sẵn.
- **Chỉ báo trạng thái (Indicator):** Icon tối giản trên System Tray / Menu Bar hiển thị chữ `V` hoặc `E`.
- **Bộ lệnh CLI tích hợp sẵn trong binary:**
  - `app install`: Tự đăng ký khởi động cùng hệ thống. Trên Windows, tạo Task Scheduler chạy với quyền cao nhất để gõ được mượt mà trong Terminal Admin / Task Manager (vượt UIPI). Lần `install` đầu cần xác nhận UAC một lần; các lần khởi động sau không hiện UAC. Trên macOS (giai đoạn sau), tạo LaunchAgent.
  - `app uninstall --all`: Dừng tiến trình đang chạy, gỡ khởi động cùng hệ thống, xóa sạch file config/macro và tự xóa binary — không để lại thư mục rác.
  - `app update`: Kiểm tra bản mới trên GitHub Releases, tải về, **xác thực chữ ký ed25519** (khóa công khai nhúng trong binary) rồi mới thay thế nóng. Bản đã cài tự kiểm tra (3 phút sau khởi động, rồi mỗi 24 giờ) và tự cài ngầm bản mới có chữ ký hợp lệ (người dùng chọn tự cài hoàn toàn); `cua update` để cập nhật ngay. Tìm bản mới qua chuyển hướng của `releases/latest` (không cần JSON); bản phát hành phải kèm `cua.exe.sig` (ký bằng `cua-release sign`). `cua update --check` chỉ kiểm tra.
  - `app --debug`: Chạy ở chế độ gỡ lỗi, in ra terminal chuỗi phím bắt được, trạng thái buffer và số phím Backspace đã gửi để dễ bắt bệnh trên từng app cụ thể.

### Ngoài phạm vi v1
- macOS, Linux (Fcitx5), Android.
- Kiểu gõ VNI/VIQR, bảng mã cũ (TCVN3, VNI-Windows), kiểu đặt dấu mới.
- Kiểm tra chính tả bằng từ điển, cửa sổ cài đặt (GUI).

## 5. Tech Stack (Hướng B — cân bằng, ước tính ~300–500KB)

Chốt hướng: Rust có `std`, nhưng thay các crate nặng bằng API hệ điều hành gọi trực tiếp hoặc code tự viết gọn. Ước tính theo stack gợi ý ban đầu (`clap` + `tray-icon` + `serde`/`toml` + `ureq`/rustls + `serde_json`) là ~3–4MB, chủ yếu do rustls.

| Thành phần | Lựa chọn | Mục đích | Ước tính |
|---|---|---|---|
| Lõi Telex | Tự viết trong `crates/core`, không dependency | Xử lý dấu, Smart Bypass, Auto Restore | ~50KB |
| OS Hook (Windows) | `windows-sys` | `SetWindowsHookExW` (`WH_KEYBOARD_LL` + `WH_MOUSE_LL`), `SendInput`, lấy tên tiến trình focus | ~30KB |
| OS Hook (macOS, giai đoạn sau) | `core-graphics`, `objc2` | `CGEventTap`, gửi phím, kiểm tra quyền Accessibility | — |
| CLI | `lexopt` | `install`, `uninstall --all`, `update`, `--debug` | ~15KB |
| System Tray | Win32 trực tiếp (`Shell_NotifyIconW` qua `windows-sys`) | Icon V / E + menu chuột phải tối giản | ~10KB |
| Config / Macro | Parser tập con TOML tự viết (`key = "value"`, `[section]`) | Đọc cấu hình & gõ tắt | ~10KB |
| Auto Update | WinHTTP (TLS của hệ điều hành) qua `windows-sys`; tải qua link `releases/latest/download/...`, không cần JSON | Kiểm tra & tải bản mới | ~20KB |
| Xác thực bản cập nhật | `ed25519-compact` (khóa công khai nhúng trong binary) | Chống thay binary độc hại | ~40KB |

**Nguyên tắc:** Thêm dependency mới phải ghi rõ lý do và mức tăng dung lượng đo bằng `cargo-bloat`.
