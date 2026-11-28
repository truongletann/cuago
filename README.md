<p align="center">
  <img src="assets/logo.png" width="112" alt="cua logo">
</p>

<h1 align="center">cua</h1>

<p align="center">
  <b>Bộ gõ Telex siêu nhẹ cho lập trình viên — viết bằng Rust, 1 file <code>.exe</code>, không cần cài đặt rườm rà.</b>
</p>

<p align="center">
  <a href="https://github.com/truongletann/cuago/releases/latest"><img src="https://img.shields.io/github/v/release/truongletann/cuago?style=for-the-badge&color=FF6A3D&label=phi%C3%AAn%20b%E1%BA%A3n" alt="Release"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0078D4?style=for-the-badge&logo=windows&logoColor=white" alt="Windows 10/11">
  <img src="https://img.shields.io/badge/Rust-100%25-B7410E?style=for-the-badge&logo=rust&logoColor=white" alt="Rust">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-MIT-1FA99A?style=for-the-badge" alt="MIT"></a>
</p>

---

## Vì sao có `cua`?

Bộ gõ tiếng Việt quen thuộc hay "phá" lúc viết code: biến `camelCase` bị bỏ dấu, gõ `return` thành `rể…`, thanh địa chỉ Chrome nuốt chữ, terminal lặp ký tự. `cua` sinh ra để **gõ tiếng Việt khi cần và tránh đường khi đang code**.

- 🪶 **Siêu nhẹ** — 1 file `cua.exe` khoảng 400 KB, không chạy dịch vụ nền thừa.
- ⌨️ **Chỉ Telex, gõ thẳng** — chữ hiện ngay, không gạch chân, không khung gợi ý.
- 🧠 **Hiểu code** — tự trả từ tiếng Anh về nguyên văn (`text`, `class`, `return`, `is`, `if`), không đụng `camelCase`, cho phép kéo dài chữ (`trờiiii`).
- 🗂️ **Nhớ theo từng app** — mặc định tiếng Anh trong terminal/IDE, tiếng Việt ở trình duyệt/chat; bạn đổi ở app nào, `cua` nhớ cho app đó (kể cả sau khi khởi động lại).
- 🛡️ **Không nuốt/lặp chữ** — xử lý riêng thanh địa chỉ Chrome/Edge và Notepad Windows 11.
- 🔒 **Gõ được trong app chạy Admin** (Terminal Admin, Task Manager) khi cài bằng `cua install`.
- 🧰 **CLI-first** — `install`, `uninstall --all`, `--debug`; không có cửa sổ cài đặt phức tạp.

## 🚀 Cài đặt

### Cách 1 — một dòng lệnh (khuyên dùng)

Mở **PowerShell** và dán:

```powershell
irm https://raw.githubusercontent.com/truongletann/cuago/main/scripts/install.ps1 | iex
```

Script tải `cua.exe` bản mới nhất rồi chạy `cua install`. Windows hỏi quyền Admin **một lần** (để `cua` gõ được cả trong app chạy Admin) — bấm **Yes**. Xong là icon **V** hiện ở khay hệ thống và `cua` tự chạy mỗi lần đăng nhập.

### Cách 2 — tải về và nhấp đúp

1. Tải [`cua.exe`](https://github.com/truongletann/cuago/releases/latest/download/cua.exe) từ trang [Releases](https://github.com/truongletann/cuago/releases/latest).
2. **Nhấp đúp** `cua.exe` → hộp thoại hỏi *Cài cua vào máy?* → chọn **Yes**, rồi bấm **Yes** ở hộp quyền Admin của Windows.

Chọn **No** nếu chỉ muốn chạy thử lần này (không cài gì).

> [!NOTE]
> `cua.exe` chưa được ký số nên lần đầu Windows SmartScreen có thể cảnh báo. Chọn **More info → Run anyway**. Mã nguồn công khai ở repo này, bạn có thể tự build (xem [Phát triển](#-phát-triển)).

> [!TIP]
> Thích dòng lệnh? Chạy `.\cua.exe install` trong PowerShell cũng được.

### Cập nhật lên bản mới

**Tự động:** bản đã cài tự kiểm tra bản mới 3 phút sau khi khởi động và mỗi 24 giờ. Có bản mới thì tự tải, **kiểm chữ ký ed25519** (khớp khóa công khai nhúng sẵn — file bị sửa hay giả mạo sẽ bị từ chối) rồi tự cài, không hiện UAC. Bộ gõ khởi động lại khoảng 1 giây, sau đó hiện thông báo *"Đã tự cập nhật lên vX"*. Gõ tắt và lựa chọn Anh/Việt theo từng app được giữ nguyên.

Muốn cập nhật ngay không chờ:

```powershell
cua update            # tải bản mới nhất, kiểm chữ ký rồi cài
cua update --check    # chỉ xem có bản mới không
```

Hoặc chuột phải icon khay → **Kiểm tra cập nhật…**.

> [!NOTE]
> Bản v0.1.3 trở về trước chưa có cập nhật: chạy lại lệnh cài ở trên một lần. Bản v0.1.4–v0.1.5 cập nhật bằng `cua update`. Từ v0.1.6 trở đi tự cập nhật.

Xem đang dùng bản nào: rê chuột lên icon khay, hoặc `cua --version`. Những gì thay đổi ở từng bản: trang [Releases](https://github.com/truongletann/cuago/releases).

### Gỡ cài đặt

Chuột phải icon khay → **Gỡ cài đặt cua…** → xác nhận. Hoặc bằng dòng lệnh:

```powershell
cua uninstall          # dừng cua + bỏ khởi động cùng Windows (giữ cấu hình)
cua uninstall --all    # gỡ sạch: thêm xóa cấu hình và chính file cua.exe
```

Nếu `cua` không có trong PATH, dùng đường dẫn đầy đủ: `%LOCALAPPDATA%\Programs\cua\cua.exe uninstall --all`.

## 📖 Hướng dẫn dùng

### Gõ Telex

| Gõ | Ra | | Gõ | Ra (dấu thanh) |
|---|---|---|---|---|
| `aa` | â | | `s` | sắc — `as` → á |
| `aw` | ă | | `f` | huyền — `af` → à |
| `ee` | ê | | `r` | hỏi — `ar` → ả |
| `oo` | ô | | `x` | ngã — `ax` → ã |
| `ow` | ơ | | `j` | nặng — `aj` → ạ |
| `uw` hoặc `w` | ư | | `z` | xóa dấu — `asz` → a |
| `dd` | đ | | | |

Mẹo gõ nhanh:

- **Dấu ở đâu cũng được** — `tieengs`, `tieesng` đều ra **tiếng**.
- **`w` cuối vần** — `luuw` → **lưu**, `huouw` → **hươu**, `nguoiwf` → **người**.
- **Gõ đúp để lấy lại chữ gốc** — `ass` → `as`, `aaa` → `aa`, `ww` → `w`.
- **Chữ hoa giữ nguyên** — `Vieejt` → **Việt**, `VIEEJT` → **VIỆT**.
- **Viết tắt với đ** — `ddc` → **đc**, `ddt` → **đt**.
- Đặt dấu **kiểu cũ**: hòa, thủy, khỏe.

### Phím tắt & icon khay

| Thao tác | Tác dụng |
|---|---|
| `Ctrl` + `Shift` (bấm rồi **nhả**) | Chuyển Anh ↔ Việt. Không ảnh hưởng `Ctrl+Shift+P/F/K…` của IDE |
| `Esc` | Trả từ đang gõ về đúng các phím đã gõ (vd. lỡ ra `thí` mà muốn `this`) |
| Click trái icon khay | Chuyển Anh ↔ Việt |
| Rê chuột lên icon khay | Xem phiên bản đang chạy và chế độ hiện tại |
| Click phải icon khay | Menu: phiên bản, bật/tắt tiếng Việt, **Kiểm tra cập nhật…**, **Gỡ cài đặt cua…**, **Thoát cua** |

Icon <img src="assets/tray-v.svg" width="16"> **V** = tiếng Việt, <img src="assets/tray-e.svg" width="16"> **E** = English.

### Theo từng ứng dụng

- Mặc định **E** trong: VS Code, Cursor, Zed, Sublime, Visual Studio, IntelliJ/PyCharm/GoLand/WebStorm/CLion/Rider/RustRover, Windows Terminal, cmd, PowerShell, Alacritty, WezTerm…
- Mặc định **V** ở mọi app khác (Chrome, Edge, Zalo, Slack, Word…).
- Đang ở VS Code muốn viết comment tiếng Việt? Bấm `Ctrl+Shift` → **V**. `cua` nhớ lựa chọn này cho VS Code, lần sau mở lại vẫn là **V**.

### Gõ chữ tiếng Anh khi đang ở chế độ V

**Cứ gõ bình thường.** `cua` tự trả từ tiếng Anh về nguyên văn khi gõ Space: `error`, `buffer`, `session`, `class`, `return`, `pass`, `diff`, `is`, `if`, `of`… `camelCase` (`getString`), `snake_case` (`max_width`), `std::io`, URL cũng không bị đụng.

**Chỉ khi từ tiếng Anh trùng chữ Việt thật** (`test` → *tét*, `list` → *lít*, `rust` → *rút*, `this` → *thí*) thì `cua` giữ chữ Việt. Khi đó dùng một trong hai cách:

| Cách | Ví dụ |
|---|---|
| **Gõ phím dấu 2 lần liền = 1 chữ cái** (s f r x j) | `tesst` → test, `lisst` → list, `russt` → rust |
| Gõ xong bấm **`Esc`** → trả về đúng các phím đã gõ | `test` + `Esc` → test |

Luật gõ đúp áp dụng cho mọi từ, nên gõ đúp ở từ tiếng Anh có sẵn chữ đôi cũng ra đúng: `errror` → error, `passs` → pass. Đang viết code nhiều thì chuyển hẳn sang **E** (`Ctrl+Shift`) cho nhanh.

### Gõ tắt & cấu hình (tùy chọn)

Không cấu hình gì `cua` vẫn chạy. Muốn thêm gõ tắt, tạo file `%APPDATA%\cua\config.toml`:

```toml
[macros]               # bung ra khi gõ Space / Enter / Tab
"@@" = "me@example.com"
btw  = "by the way"
vn   = "Việt Nam"

[apps]                 # chế độ mặc định theo app: "V" hoặc "E"
"code.exe"   = "V"
"chrome.exe" = "E"
```

Khởi động lại `cua` để áp dụng. Lựa chọn Anh/Việt bạn đổi khi dùng được lưu riêng ở `%APPDATA%\cua\apps.toml`.

### Chế độ gỡ lỗi

Gõ lỗi ở app nào đó? Thoát `cua` rồi chạy:

```powershell
cua --debug
```

Terminal in ra từng phím bắt được, chữ trong bộ đệm, số ký tự xóa/gõ và cách gửi. Gửi log đó kèm tên app khi [báo lỗi](https://github.com/truongletann/cuago/issues).

## ❓ Câu hỏi thường gặp

<details>
<summary><b>Dùng chung với Unikey / EVKey / OpenKey được không?</b></summary>

Không nên. Hai bộ gõ cùng bắt phím sẽ bỏ dấu hai lần. Hãy tắt hẳn bộ gõ kia (hoặc để nó ở chế độ tiếng Anh) khi dùng `cua`.
</details>

<details>
<summary><b>Không gõ được tiếng Việt trong Terminal Admin / Task Manager?</b></summary>

Windows chặn chương trình thường gửi phím vào app chạy quyền Admin. Cài bằng `cua install` để `cua` chạy với quyền cao nhất qua Task Scheduler (chỉ hỏi UAC một lần lúc cài).
</details>

<details>
<summary><b>Gõ trong Notepad Windows 11 có lỗi lặp chữ không?</b></summary>

Không. Notepad mới xử lý phím giả lập bất đồng bộ (gây lỗi kiểu `is` → `ss` ở nhiều bộ gõ), nên với Notepad `cua` sửa chữ bằng message trực tiếp vào ô soạn thảo thay vì gửi phím.
</details>

<details>
<summary><b>Có hỗ trợ VNI, macOS, Linux không?</b></summary>

Bản hiện tại chỉ Telex trên Windows 10/11. macOS và Linux nằm trong lộ trình (xem [SPEC.md](SPEC.md)).
</details>

## 🛠 Phát triển

Cần [Rust](https://rustup.rs) và Visual Studio Build Tools (C++).

```powershell
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release          # → target\release\cua.exe
```

| Thư mục | Nội dung |
|---|---|
| `crates/core` | Engine Telex thuần Rust: luật dấu, đặt dấu, kiểm tra âm tiết, khôi phục tiếng Anh, macro, đọc config. Không phụ thuộc hệ điều hành, phủ unit test. |
| `crates/app` | Tầng Windows: keyboard/mouse hook, gửi phím, icon khay, nhớ theo app, `install`/`uninstall`. |
| `crates/release` | `cua-release`: công cụ của người phát hành (tạo khóa ký, ký `cua.exe`). Không nằm trong `cua.exe`. |
| `tools/` | Script test đầu-cuối gõ tự động vào ô nhập và Notepad. |

Yêu cầu chi tiết: [SPEC.md](SPEC.md) · Quy tắc đóng góp code: [CLAUDE.md](CLAUDE.md).

## 🙏 Ghi công

`cua` được viết mới hoàn toàn bằng Rust, không dùng lại code hay DLL của bộ gõ nào. Một số ý tưởng được học từ các dự án mã nguồn mở rất đáng tham khảo:

- [**tctvn/cay**](https://github.com/tctvn/cay) — triết lý bộ gõ tối giản cho coder, mẹo ký tự giả chống autocomplete trên Chrome.
- [**tuyenvm/OpenKey**](https://github.com/tuyenvm/OpenKey) — nhớ chế độ Anh/Việt theo từng ứng dụng.
- [**phatMT97/VKey**](https://github.com/phatMT97/VKey) — cách sửa chữ ổn định trên Notepad Windows 11.
- [**BambooEngine/bamboo-core**](https://github.com/BambooEngine/bamboo-core) & [**ZeroX-DG/vi-rs**](https://github.com/ZeroX-DG/vi-rs) — luật âm vị và đặt dấu tiếng Việt.

## 📄 License

[MIT](LICENSE)
