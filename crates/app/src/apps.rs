//! Nhớ chế độ Anh/Việt theo ứng dụng đang focus — logic thuần.

use std::collections::HashMap;

/// Ứng dụng mặc định gõ tiếng Anh (terminal, IDE). Tên file thực thi, chữ thường.
const ENGLISH_BY_DEFAULT: &[&str] = &[
    "code.exe",
    "code - insiders.exe",
    "cursor.exe",
    "windsurf.exe",
    "zed.exe",
    "sublime_text.exe",
    "devenv.exe",
    "idea64.exe",
    "pycharm64.exe",
    "goland64.exe",
    "webstorm64.exe",
    "clion64.exe",
    "rider64.exe",
    "rustrover64.exe",
    "windowsterminal.exe",
    "wt.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "conhost.exe",
    "alacritty.exe",
    "wezterm-gui.exe",
    "mintty.exe",
];

/// App có ô gợi ý tự hoàn thành bôi đen chữ (thanh địa chỉ trình duyệt, Excel): cần gõ ký tự
/// giả trước khi xóa. App khác không cần — ký tự giả còn có thể bị chặn (ô `maxlength` đầy)
/// làm Backspace thừa xóa mất 1 chữ.
const AUTOCOMPLETE_APPS: &[&str] = &[
    "chrome.exe",
    "msedge.exe",
    "brave.exe",
    "firefox.exe",
    "opera.exe",
    "vivaldi.exe",
    "arc.exe",
    "excel.exe",
];

pub fn needs_autocomplete_breaker(app: &str) -> bool {
    AUTOCOMPLETE_APPS.contains(&app.to_lowercase().as_str())
}

#[derive(Default, Debug)]
pub struct AppModes {
    /// Chế độ người dùng đã chọn cho từng app trong phiên này.
    remembered: HashMap<String, bool>,
    /// Mặc định do người dùng cấu hình (mục [apps] trong config).
    configured: HashMap<String, bool>,
}

impl AppModes {
    pub fn new(configured: HashMap<String, bool>) -> Self {
        let configured = configured
            .into_iter()
            .map(|(k, v)| (k.to_lowercase(), v))
            .collect();
        AppModes {
            remembered: HashMap::new(),
            configured,
        }
    }

    /// true = tiếng Việt.
    pub fn mode_for(&self, app: &str) -> bool {
        let app = app.to_lowercase();
        if let Some(&v) = self
            .remembered
            .get(&app)
            .or_else(|| self.configured.get(&app))
        {
            return v;
        }
        !ENGLISH_BY_DEFAULT.contains(&app.as_str())
    }

    /// Nạp lựa chọn đã lưu từ lần chạy trước (ưu tiên hơn cấu hình).
    pub fn load_saved(&mut self, saved: HashMap<String, bool>) {
        self.remembered
            .extend(saved.into_iter().map(|(k, v)| (k.to_lowercase(), v)));
    }

    /// Ghi nhớ lựa chọn. Trả về true nếu có thay đổi (cần lưu xuống file).
    pub fn remember(&mut self, app: &str, vietnamese: bool) -> bool {
        self.remembered.insert(app.to_lowercase(), vietnamese) != Some(vietnamese)
    }

    pub fn remembered(&self) -> &HashMap<String, bool> {
        &self.remembered
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ky_tu_gia_chi_cho_trinh_duyet_va_excel() {
        assert!(needs_autocomplete_breaker("Chrome.exe"));
        assert!(needs_autocomplete_breaker("EXCEL.EXE"));
        assert!(!needs_autocomplete_breaker("code.exe"));
        assert!(!needs_autocomplete_breaker("windowsterminal.exe"));
    }

    #[test]
    fn mac_dinh_theo_loai_app() {
        let m = AppModes::default();
        assert!(!m.mode_for("Code.exe"));
        assert!(!m.mode_for("WindowsTerminal.exe"));
        assert!(m.mode_for("chrome.exe"));
        assert!(m.mode_for("Zalo.exe"));
    }

    #[test]
    fn nho_lua_chon_cua_nguoi_dung() {
        let mut m = AppModes::default();
        m.remember("code.exe", true);
        assert!(m.mode_for("Code.exe"));
        m.remember("chrome.exe", false);
        assert!(!m.mode_for("chrome.exe"));
    }

    #[test]
    fn lua_chon_da_luu_uu_tien_hon_cau_hinh() {
        let saved = HashMap::from([("code.exe".to_string(), false)]);
        let mut m = AppModes::new(HashMap::from([("code.exe".to_string(), true)]));
        m.load_saved(saved);
        assert!(!m.mode_for("code.exe"));
    }

    #[test]
    fn remember_bao_khi_co_thay_doi() {
        let mut m = AppModes::default();
        assert!(m.remember("chrome.exe", false));
        assert!(!m.remember("chrome.exe", false));
        assert_eq!(m.remembered().get("chrome.exe"), Some(&false));
    }

    #[test]
    fn cau_hinh_ghi_de_mac_dinh() {
        let m = AppModes::new(HashMap::from([("Code.exe".to_string(), true)]));
        assert!(m.mode_for("code.exe"));
    }
}
