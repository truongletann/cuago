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

    pub fn remember(&mut self, app: &str, vietnamese: bool) {
        self.remembered.insert(app.to_lowercase(), vietnamese);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn cau_hinh_ghi_de_mac_dinh() {
        let m = AppModes::new(HashMap::from([("Code.exe".to_string(), true)]));
        assert!(m.mode_for("code.exe"));
    }
}
