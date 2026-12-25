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

/// Statistik koreksi lokal (milestone 2): hanya hitungan, tidak pernah
/// isi ketikan. Kunci per_day adalah tanggal lokal "YYYY-MM-DD".
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Stats {
    pub total_corrections: u64,
    pub total_undos: u64,
    /// Tanggal lokal -> (koreksi, undo) hari itu.
    pub per_day: BTreeMap<String, DayStats>,
    /// Kata asli yang dikoreksi -> berapa kali (untuk "paling sering").
    pub corrected_words: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct DayStats {
    pub corrections: u64,
    pub undos: u64,
}

impl Stats {
    pub fn record_correction(&mut self, date: &str, original_lower: Option<&str>) {
        self.total_corrections += 1;
        self.per_day
            .entry(date.to_string())
            .or_default()
            .corrections += 1;
        if let Some(w) = original_lower {
            *self.corrected_words.entry(w.to_string()).or_insert(0) += 1;
            // Jaga peta tetap kecil: buang yang paling jarang.
            if self.corrected_words.len() > 500 {
                if let Some((k, _)) = self
                    .corrected_words
                    .iter()
                    .min_by_key(|(_, v)| *v)
                    .map(|(k, v)| (k.clone(), *v))
                {
                    self.corrected_words.remove(&k);
                }
            }
        }
        self.prune_old_days(date);
    }

    pub fn record_undo(&mut self, date: &str) {
        self.total_undos += 1;
        self.per_day.entry(date.to_string()).or_default().undos += 1;
        self.prune_old_days(date);
    }

    fn prune_old_days(&mut self, today: &str) {
        // Simpan 31 hari terakhir saja.
        if let Some(today_days) = date_to_days(today) {
            self.per_day
                .retain(|d, _| date_to_days(d).is_some_and(|dd| today_days - dd < 31));
        }
    }

    pub fn today_corrections(&self, today: &str) -> u64 {
        self.per_day.get(today).map_or(0, |d| d.corrections)
    }

    pub fn most_corrected(&self) -> Option<(&str, u64)> {
        self.corrected_words
            .iter()
            .max_by_key(|(_, v)| *v)
            .map(|(k, v)| (k.as_str(), *v))
    }

    /// 7 hari terakhir termasuk hari ini: (label "DD/MM", koreksi).
    pub fn last_7_days(&self, today: &str) -> Vec<(String, u64)> {
        let Some(today_days) = date_to_days(today) else {
            return Vec::new();
        };
        (0..7)
            .rev()
            .map(|back| {
                let date = days_to_date(today_days - back);
                let label = format!("{}/{}", &date[8..10], &date[5..7]);
                let n = self.per_day.get(&date).map_or(0, |d| d.corrections);
                (label, n)
            })
            .collect()
    }

    pub fn reset(&mut self) {
        *self = Stats::default();
    }
}

/// "YYYY-MM-DD" -> hari sejak epoch sipil (algoritme Howard Hinnant).
pub fn date_to_days(date: &str) -> Option<i64> {
    let mut it = date.split('-');
    let y: i64 = it.next()?.parse().ok()?;
    let m: i64 = it.next()?.parse().ok()?;
    let d: i64 = it.next()?.parse().ok()?;
    if it.next().is_some() || !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Kebalikan date_to_days.
pub fn days_to_date(days: i64) -> String {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    format!("{y:04}-{m:02}-{d:02}")
}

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
    /// Belajar dari kebiasaan mengetik (milestone 2, default menyala).
    pub learning_enabled: bool,
    /// Kapitalisasi awal kalimat (milestone 2, default mati).
    pub sentence_capitalization: bool,
    /// Jalan otomatis saat Windows menyala (milestone 2, dimajukan dari
    /// milestone 3; default menyala atas permintaan pemilik, jadi file
    /// pengaturan lama tanpa field ini terbaca menyala).
    pub autostart_enabled: bool,
    /// Singkatan kustom pengguna: singkatan (huruf kecil) -> pengembangan.
    pub abbreviations: BTreeMap<String, String>,
    /// Hitungan kata valid yang diketik (belajar); hanya kata + angka.
    pub learned_counts: BTreeMap<String, u32>,
    /// Kata tujuan koreksi -> berapa kali; menaikkan prioritas ranking.
    pub correction_boosts: BTreeMap<String, u32>,
    pub stats: Stats,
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
            learning_enabled: true,
            sentence_capitalization: false,
            autostart_enabled: true,
            abbreviations: BTreeMap::new(),
            learned_counts: BTreeMap::new(),
            correction_boosts: BTreeMap::new(),
            stats: Stats::default(),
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

    /// Tambah singkatan kustom. Err berisi alasan yang ditampilkan ke
    /// pengguna (tidak pernah ditolak diam-diam).
    pub fn add_abbreviation(&mut self, abbr: &str, expansion: &str) -> Result<(), String> {
        let abbr = abbr.trim().to_lowercase();
        let expansion = expansion.trim().to_string();
        if abbr.chars().count() < 2 {
            return Err("Singkatan minimal 2 karakter.".into());
        }
        if abbr.chars().count() > 20 {
            return Err("Singkatan maksimal 20 karakter.".into());
        }
        if !abbr
            .chars()
            .all(|c| c.is_alphanumeric() || c == '-' || c == '\'')
        {
            return Err("Singkatan hanya boleh huruf, angka, tanda hubung, apostrof.".into());
        }
        if expansion.is_empty() {
            return Err("Pengembangannya kosong.".into());
        }
        if expansion.chars().count() > 80 {
            return Err("Pengembangan maksimal 80 karakter.".into());
        }
        if expansion.contains(['\n', '\r', '\t']) {
            return Err("Pengembangan tidak boleh mengandung baris baru/tab.".into());
        }
        if !expansion.chars().any(|c| c.is_alphabetic()) {
            return Err("Pengembangan harus mengandung huruf.".into());
        }
        if expansion.to_lowercase() == abbr {
            return Err("Pengembangan sama dengan singkatannya.".into());
        }
        if self.abbreviations.contains_key(&abbr) {
            return Err(format!("Singkatan \"{abbr}\" sudah ada."));
        }
        self.abbreviations.insert(abbr, expansion);
        Ok(())
    }

    pub fn remove_abbreviation(&mut self, abbr: &str) {
        self.abbreviations.remove(abbr);
    }

    /// Catat satu kata valid yang diketik. Mengembalikan true bila kata
    /// ini baru saja naik ke kamus pribadi (ambang 5 kali).
    pub fn note_valid_word(&mut self, word_lower: &str) -> bool {
        if !self.learning_enabled
            || word_lower.chars().count() < 3
            || self.personal_words.iter().any(|w| w == word_lower)
        {
            return false;
        }
        let count = self
            .learned_counts
            .entry(word_lower.to_string())
            .or_insert(0);
        *count += 1;
        let promoted = *count >= 5;
        if promoted {
            self.learned_counts.remove(word_lower);
            self.add_personal(word_lower);
        }
        // Jaga peta hitungan tetap kecil.
        if self.learned_counts.len() > 2000 {
            if let Some((k, _)) = self
                .learned_counts
                .iter()
                .min_by_key(|(_, v)| *v)
                .map(|(k, v)| (k.clone(), *v))
            {
                self.learned_counts.remove(&k);
            }
        }
        promoted
    }

    pub fn note_correction_boost(&mut self, corrected_lower: &str) {
        if self.learning_enabled {
            *self
                .correction_boosts
                .entry(corrected_lower.to_string())
                .or_insert(0) += 1;
        }
    }

    /// Hapus satu kata dari data belajar (hitungan + prioritas).
    pub fn forget_learned(&mut self, word: &str) {
        self.learned_counts.remove(word);
        self.correction_boosts.remove(word);
    }

    /// Hapus semua data belajar (hitungan + prioritas). Kamus pribadi
    /// dan singkatan tidak disentuh.
    pub fn clear_learning(&mut self) {
        self.learned_counts.clear();
        self.correction_boosts.clear();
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
            autostart_enabled: false,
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
        assert!(!back.autostart_enabled);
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
    fn milestone11_settings_load_with_m2_defaults() {
        let back: Settings = serde_json::from_str(
            r#"{"enabled":true,"log_enabled":true,"auto_update_check":true,
                "app_rules":{"valorant.exe":false},
                "personal_words":["mmebuat"],"tab":0}"#,
        )
        .unwrap();
        assert!(back.learning_enabled);
        assert!(!back.sentence_capitalization);
        // Autostart default menyala untuk file pengaturan lama.
        assert!(back.autostart_enabled);
        assert!(back.abbreviations.is_empty());
        assert_eq!(back.personal_words, vec!["mmebuat".to_string()]);
        assert_eq!(back.stats.total_corrections, 0);
    }

    #[test]
    fn learning_promotes_after_five_and_toggle_off_stops() {
        let mut s = Settings::default();
        for _ in 0..4 {
            assert!(!s.note_valid_word("ferratune"));
        }
        assert!(s.note_valid_word("ferratune"));
        assert!(s.personal_words.contains(&"ferratune".to_string()));
        assert!(!s.learned_counts.contains_key("ferratune"));
        s.learning_enabled = false;
        for _ in 0..6 {
            assert!(!s.note_valid_word("yukisurf"));
        }
        assert!(!s.personal_words.contains(&"yukisurf".to_string()));
        s.learning_enabled = true;
        s.note_correction_boost("membuat");
        s.clear_learning();
        assert!(s.correction_boosts.is_empty());
        assert!(s.learned_counts.is_empty());
    }

    #[test]
    fn stats_aggregation_and_7_day_buckets() {
        let mut st = Stats::default();
        st.record_correction("2026-12-26", Some("mmebuat"));
        st.record_correction("2026-12-26", Some("mmebuat"));
        st.record_correction("2026-12-25", Some("sofware"));
        st.record_correction("2026-12-20", None);
        st.record_undo("2026-12-26");
        assert_eq!(st.total_corrections, 4);
        assert_eq!(st.total_undos, 1);
        assert_eq!(st.today_corrections("2026-12-26"), 2);
        assert_eq!(st.most_corrected(), Some(("mmebuat", 2)));
        let days = st.last_7_days("2026-12-26");
        assert_eq!(days.len(), 7);
        assert_eq!(days[0], ("20/12".to_string(), 1));
        assert_eq!(days[5], ("25/12".to_string(), 1));
        assert_eq!(days[6], ("26/12".to_string(), 2));
        st.reset();
        assert_eq!(st.total_corrections, 0);
        assert!(st.per_day.is_empty());
    }

    #[test]
    fn date_math_round_trip() {
        for date in ["2026-12-26", "2024-02-29", "2000-01-01", "1999-12-31"] {
            assert_eq!(days_to_date(date_to_days(date).unwrap()), date);
        }
        assert_eq!(date_to_days("2026-13-01"), None);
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
