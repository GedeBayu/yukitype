//! Pengaturan persisten di %APPDATA%\YukiType\settings.json.
//! Semua field punya default serde supaya file lama tetap terbaca setelah
//! update; pengaturan pengguna tidak pernah di-reset diam-diam.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Aplikasi yang koreksinya mati secara default (nama exe huruf kecil).
pub const DEFAULT_OFF_APPS: &[&str] = &[
    "valorant.exe",
    "valorant-win64-shipping.exe",
    "riotclientservices.exe",
    "windowsterminal.exe",
    "wt.exe",
    "conhost.exe",
    "cmd.exe",
    "powershell.exe",
    "pwsh.exe",
    "consent.exe",
    "credentialuibroker.exe",
    "logonui.exe",
    "acad.exe",
    "revit.exe",
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub enabled: bool,
    pub log_enabled: bool,
    /// Aturan per aplikasi: nama exe (huruf kecil) -> koreksi aktif?
    /// Aplikasi yang tidak ada di peta mengikuti default: aktif, kecuali
    /// daftar bawaan di DEFAULT_OFF_APPS yang dimasukkan saat pertama jalan.
    pub app_rules: BTreeMap<String, bool>,
    /// Kamus pribadi + pengecualian hasil undo (huruf kecil, terurut).
    pub personal_words: Vec<String>,
    /// State buka/tutup bagian yang bisa dilipat di UI.
    /// Periksa pembaruan otomatis saat aplikasi dibuka (milestone
    /// 1.1; file milestone 1 tanpa field ini terbaca menyala).
    pub auto_update_check: bool,
    pub log_expanded: bool,
    pub personal_expanded: bool,
    pub apps_expanded: bool,
    pub tab: usize,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            enabled: true,
            log_enabled: true,
            app_rules: DEFAULT_OFF_APPS
                .iter()
                .map(|a| (a.to_string(), false))
                .collect(),
            personal_words: Vec::new(),
            auto_update_check: true,
            log_expanded: false,
            personal_expanded: false,
            apps_expanded: false,
            tab: 0,
        }
    }
}

impl Settings {
    /// Apakah koreksi boleh jalan di aplikasi ini?
    pub fn app_enabled(&self, exe_lower: &str) -> bool {
        self.app_rules.get(exe_lower).copied().unwrap_or(true)
    }

    pub fn add_personal(&mut self, word: &str) -> bool {
        let w = word.trim().to_lowercase();
        if w.is_empty() || self.personal_words.contains(&w) {
            return false;
        }
        self.personal_words.push(w);
        self.personal_words.sort();
        true
    }

    pub fn remove_personal(&mut self, word: &str) {
        self.personal_words.retain(|w| w != word);
    }
}

pub fn app_dir() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join("YukiType"))
}

pub fn settings_path() -> Option<PathBuf> {
    app_dir().map(|d| d.join("settings.json"))
}

pub fn dictionaries_dir() -> Option<PathBuf> {
    app_dir().map(|d| d.join("dictionaries"))
}

impl Settings {
    pub fn load() -> Self {
        settings_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if let Some(path) = settings_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Ok(s) = serde_json::to_string_pretty(self) {
                // Tulis ke file sementara lalu rename supaya file tidak
                // rusak bila aplikasi mati di tengah penulisan.
                let tmp = path.with_extension("json.tmp");
                if std::fs::write(&tmp, s).is_ok() {
                    let _ = std::fs::rename(&tmp, &path);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_off_for_games_terminals_credentials_autodesk() {
        let s = Settings::default();
        for app in [
            "valorant.exe",
            "windowsterminal.exe",
            "conhost.exe",
            "consent.exe",
            "acad.exe",
            "revit.exe",
        ] {
            assert!(!s.app_enabled(app), "{app} harus mati default");
        }
        assert!(s.app_enabled("discord.exe"));
        assert!(s.app_enabled("notepad.exe"));
    }

    #[test]
    fn settings_round_trip() {
        let mut s = Settings {
            enabled: false,
            auto_update_check: false,
            log_expanded: true,
            ..Settings::default()
        };
        s.app_rules.insert("discord.exe".into(), false);
        s.add_personal("Mmebuat");
        let json = serde_json::to_string(&s).unwrap();
        let back: Settings = serde_json::from_str(&json).unwrap();
        assert!(!back.enabled);
        assert!(!back.app_enabled("discord.exe"));
        assert_eq!(back.personal_words, vec!["mmebuat".to_string()]);
        assert!(back.log_expanded);
        assert!(!back.auto_update_check);
    }

    #[test]
    fn old_settings_file_still_loads() {
        // File dari versi lama yang hanya punya sebagian field.
        let back: Settings = serde_json::from_str(r#"{"enabled":false}"#).unwrap();
        assert!(!back.enabled);
        assert!(back.log_enabled);
        assert!(!back.app_enabled("valorant.exe"));
    }

    #[test]
    fn milestone1_settings_file_loads_with_auto_update_on() {
        // Bentuk persis file milestone 1 (tanpa auto_update_check):
        // semua nilai pengguna utuh, cek otomatis menyala.
        let back: Settings = serde_json::from_str(
            r#"{"enabled":true,"log_enabled":false,
                "app_rules":{"valorant.exe":false,"discord.exe":false},
                "personal_words":["mmebuat"],
                "log_expanded":true,"personal_expanded":false,
                "apps_expanded":true,"tab":2}"#,
        )
        .unwrap();
        assert!(back.auto_update_check);
        assert!(!back.log_enabled);
        assert!(!back.app_enabled("discord.exe"));
        assert_eq!(back.personal_words, vec!["mmebuat".to_string()]);
        assert_eq!(back.tab, 2);
    }

    #[test]
    fn personal_words_sorted_unique() {
        let mut s = Settings::default();
        assert!(s.add_personal("Zebra"));
        assert!(s.add_personal("apel"));
        assert!(!s.add_personal("apel"));
        assert_eq!(s.personal_words, vec!["apel", "zebra"]);
        s.remove_personal("apel");
        assert_eq!(s.personal_words, vec!["zebra"]);
    }
}
