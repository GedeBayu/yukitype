//! State bersama antara UI, thread hook, worker koreksi, dan tray.

use crate::engine::Engine;
use crate::settings::Settings;
use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, RwLock};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DictStatus {
    /// Belum dicoba / sedang memuat dari disk.
    Loading,
    Downloading,
    /// Kamus unduhan terpasang. freq_count = kata frekuensi wordfreq
    /// (0 bila data frekuensi belum tersedia; ranking nonaktif).
    Ready {
        id_count: usize,
        en_count: usize,
        freq_count: usize,
    },
    /// Hanya kata umum bawaan; unduhan gagal atau belum selesai.
    Fallback {
        reason: String,
    },
}

impl DictStatus {
    pub fn describe(&self) -> String {
        match self {
            DictStatus::Loading => "Kamus: memuat…".into(),
            DictStatus::Downloading => "Kamus: mengunduh…".into(),
            DictStatus::Ready {
                id_count,
                en_count,
                freq_count,
            } => {
                if *freq_count > 0 {
                    format!(
                        "Kamus: Indonesia {id_count} kata, Inggris {en_count} kata, \
                         frekuensi {freq_count} kata"
                    )
                } else {
                    format!(
                        "Kamus: Indonesia {id_count} kata, Inggris {en_count} kata \
                         (data frekuensi belum tersedia, ranking nonaktif)"
                    )
                }
            }
            DictStatus::Fallback { reason } => {
                format!("Kamus: hanya kata umum bawaan ({reason})")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PasswordState {
    /// Belum diperiksa / tidak relevan.
    Unknown,
    NotPassword,
    Password,
    /// UI Automation tidak bisa memastikan; koreksi tetap jalan kecuali
    /// aplikasi kredensial yang memang mati default. Dicatat di log sekali.
    Undetermined,
}

#[derive(Debug, Clone)]
pub struct ForegroundInfo {
    pub exe: String,
    pub correction_allowed: bool,
    pub reason: String,
    pub password: PasswordState,
}

impl Default for ForegroundInfo {
    fn default() -> Self {
        Self {
            exe: String::new(),
            correction_allowed: true,
            reason: String::new(),
            password: PasswordState::Unknown,
        }
    }
}

pub struct Shared {
    pub settings: Mutex<Settings>,
    /// Cermin cepat settings.enabled untuk dibaca di dalam hook callback.
    pub enabled: AtomicBool,
    /// true bila aplikasi depan diblokir (daftar mati/password/sensitif):
    /// hook tidak menampung ketikan sama sekali.
    pub blocked: AtomicBool,
    /// true sesaat setelah koreksi: Backspace berikutnya adalah undo.
    pub undo_armed: AtomicBool,
    pub quit: AtomicBool,
    pub engine: RwLock<Engine>,
    pub dict_status: Mutex<DictStatus>,
    pub dict_downloading: AtomicBool,
    pub foreground: Mutex<ForegroundInfo>,
    /// Status password aplikasi depan tidak bisa dipastikan dan
    /// pemeriksaan ulang sebelum koreksi pertama belum dilakukan
    /// untuk aplikasi ini (milestone 2).
    pub password_recheck_needed: AtomicBool,
    pub hook_status: Mutex<String>,
    pub last_correction: Mutex<Option<String>>,
    pub corrections_count: AtomicU64,
    log: Mutex<VecDeque<String>>,
}

impl Shared {
    pub fn new(settings: Settings) -> Self {
        let enabled = settings.enabled;
        Self {
            settings: Mutex::new(settings),
            enabled: AtomicBool::new(enabled),
            blocked: AtomicBool::new(false),
            undo_armed: AtomicBool::new(false),
            quit: AtomicBool::new(false),
            engine: RwLock::new(Engine::fallback()),
            dict_status: Mutex::new(DictStatus::Loading),
            dict_downloading: AtomicBool::new(false),
            foreground: Mutex::new(ForegroundInfo::default()),
            password_recheck_needed: AtomicBool::new(false),
            hook_status: Mutex::new("Pemantauan ketikan: menyiapkan…".into()),
            last_correction: Mutex::new(None),
            corrections_count: AtomicU64::new(0),
            log: Mutex::new(VecDeque::new()),
        }
    }

    pub fn set_enabled(&self, on: bool) {
        self.enabled.store(on, Ordering::Relaxed);
        {
            let mut s = self.settings.lock().unwrap();
            s.enabled = on;
            s.save();
        }
        if !on {
            self.undo_armed.store(false, Ordering::Relaxed);
        }
        self.log(&format!(
            "Koreksi {}",
            if on { "diaktifkan" } else { "dimatikan" }
        ));
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Relaxed)
    }

    /// Tulis satu baris log diagnostik. Hanya kata yang dikoreksi yang
    /// pernah dicatat, tidak pernah isi ketikan secara utuh.
    pub fn log(&self, msg: &str) {
        let enabled = self.settings.lock().map(|s| s.log_enabled).unwrap_or(true);
        if !enabled {
            return;
        }
        let stamp = timestamp_hms();
        let mut log = self.log.lock().unwrap();
        log.push_back(format!("[{stamp}] {msg}"));
        while log.len() > 500 {
            log.pop_front();
        }
    }

    pub fn log_lines(&self) -> Vec<String> {
        self.log.lock().unwrap().iter().cloned().collect()
    }

    pub fn clear_log(&self) {
        self.log.lock().unwrap().clear();
    }
}

/// Tanggal + jam lokal: (YYYY-MM-DD, HH:MM:SS). Windows memakai
/// GetLocalTime (jam laptop pengguna); platform lain UTC dari
/// SystemTime (hanya untuk pengembangan/screenshot).
pub fn local_now() -> (String, String) {
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::GetLocalTime;
        let t = unsafe { GetLocalTime() };
        (
            format!("{:04}-{:02}-{:02}", t.wYear, t.wMonth, t.wDay),
            format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond),
        )
    }
    #[cfg(not(windows))]
    {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let days = (secs / 86_400) as i64;
        let h = (secs / 3600) % 24;
        let m = (secs / 60) % 60;
        let s = secs % 60;
        (
            crate::settings::days_to_date(days),
            format!("{h:02}:{m:02}:{s:02} UTC"),
        )
    }
}

pub fn local_date() -> String {
    local_now().0
}

pub fn timestamp_hms() -> String {
    local_now().1
}
