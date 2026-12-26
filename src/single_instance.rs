//! Satu instance saja (milestone 3): mutex bernama per sesi pengguna
//! mencegah dua YukiType berjalan bersamaan (dua hook = koreksi
//! dobel). Peluncuran kedua memberi sinyal event bernama supaya
//! instance yang berjalan menampilkan jendelanya, lalu keluar diam.
//!
//! Nama mutex yang sama dipakai `AppMutex` di installer Inno Setup
//! (installer/YukiType.iss) supaya installer tahu YukiType sedang
//! berjalan dan bisa meminta menutupnya sebelum memasang — termasuk
//! salinan lama di folder Downloads. Jangan ganti nama ini tanpa
//! mengganti di installer juga.
//!
//! Serah-terima updater: proses lama membuka exe baru lalu keluar.
//! Updater memberi argumen `--after-update`; instance baru dengan
//! argumen itu menunggu mutex bebas (proses lama sedang keluar)
//! alih-alih menyerah sebagai instance kedua. Peluncuran biasa yang
//! menemukan mutex langsung memberi sinyal tampil + keluar.

/// Nama mutex single-instance (namespace sesi pengguna; tanpa awalan
/// `Local\` artinya memang namespace sesi itu). Harus sama persis
/// dengan `AppMutex` di installer/YukiType.iss.
pub const MUTEX_NAME: &str = "YukiType.SingleInstance.e7ccc8d9-c764-4624-ac20-ac0feadf71f3";

/// Nama event "tampilkan jendela" yang diberi sinyal peluncuran kedua.
pub const SHOW_EVENT_NAME: &str = "YukiType.ShowWindow.e7ccc8d9-c764-4624-ac20-ac0feadf71f3";

/// Argumen yang diberikan updater saat membuka ulang exe baru.
pub const AFTER_UPDATE_ARG: &str = "--after-update";

/// Apakah proses ini dibuka ulang oleh updater setelah tukar exe?
pub fn wants_after_update<I, S>(args: I) -> bool
where
    I: IntoIterator<Item = S>,
    S: AsRef<str>,
{
    args.into_iter().any(|a| a.as_ref() == AFTER_UPDATE_ARG)
}

/// Keputusan peluncuran dari keadaan mutex. Dipisah sebagai logika
/// murni supaya bisa dites tanpa Windows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LaunchDecision {
    /// Mutex bebas: proses ini instance utama, jalan seperti biasa.
    Primary,
    /// Instance lain berjalan dan peluncuran ini manual: beri sinyal
    /// tampilkan jendela instance itu, lalu keluar.
    SecondaryShowExisting,
    /// Instance lain berjalan dan peluncuran ini dari autostart
    /// (--minimized): keluar diam, jangan memunculkan jendela saat
    /// Windows baru menyala.
    SecondaryQuiet,
    /// Instance lain berjalan tapi proses ini dibuka updater:
    /// tunggu mutex bebas (proses lama sedang keluar), coba lagi.
    WaitForPredecessor,
}

pub fn decide(mutex_already_exists: bool, minimized: bool, after_update: bool) -> LaunchDecision {
    if !mutex_already_exists {
        LaunchDecision::Primary
    } else if after_update {
        LaunchDecision::WaitForPredecessor
    } else if minimized {
        LaunchDecision::SecondaryQuiet
    } else {
        LaunchDecision::SecondaryShowExisting
    }
}

/// Penjaga instance utama: memegang handle mutex + event selama
/// proses hidup. Di platform selain Windows selalu "utama"
/// (pengembangan/screenshot saja; koreksi memang khusus Windows).
pub struct InstanceGuard {
    #[cfg(windows)]
    _mutex: isize,
    #[cfg(windows)]
    _show_event: isize,
}

/// Coba menjadi instance utama. `Some(guard)` = jalan seperti biasa;
/// `None` = instance lain sudah berjalan (sinyal tampil sudah
/// dikirim bila peluncuran manual), proses ini harus keluar diam.
pub fn acquire(minimized: bool, after_update: bool) -> Option<InstanceGuard> {
    #[cfg(windows)]
    {
        win::acquire(minimized, after_update)
    }
    #[cfg(not(windows))]
    {
        let _ = (minimized, after_update);
        Some(InstanceGuard {})
    }
}

/// Thread pendengar sinyal tampil dari peluncuran kedua: mencatat di
/// log instance yang berjalan dan menampilkan jendelanya. Dipanggil
/// sekali dari shell setelah UI siap.
pub fn spawn_show_listener(
    shared: std::sync::Arc<crate::state::Shared>,
    ctx: eframe::egui::Context,
) {
    #[cfg(windows)]
    win::spawn_show_listener(shared, ctx);
    #[cfg(not(windows))]
    {
        let _ = (shared, ctx);
    }
}

#[cfg(windows)]
mod win {
    use super::{decide, InstanceGuard, LaunchDecision, MUTEX_NAME, SHOW_EVENT_NAME};
    use std::sync::atomic::{AtomicIsize, Ordering};
    use std::time::{Duration, Instant};
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
    use windows::Win32::System::Threading::{
        CreateEventW, CreateMutexW, OpenEventW, SetEvent, WaitForSingleObject, EVENT_MODIFY_STATE,
        INFINITE,
    };

    /// Handle event tampil milik instance utama, untuk thread
    /// pendengar (0 = belum ada).
    static SHOW_EVENT: AtomicIsize = AtomicIsize::new(0);

    /// Berapa lama instance hasil update menunggu proses lama keluar.
    const PREDECESSOR_WAIT: Duration = Duration::from_secs(10);

    pub fn acquire(minimized: bool, after_update: bool) -> Option<InstanceGuard> {
        let deadline = Instant::now() + PREDECESSOR_WAIT;
        loop {
            let (handle, already_exists) = unsafe {
                match CreateMutexW(None, false, &HSTRING::from(MUTEX_NAME)) {
                    Ok(h) => (h, GetLastError() == ERROR_ALREADY_EXISTS),
                    // Gagal membuat mutex sama sekali: jangan blokir
                    // aplikasi karena itu; jalan tanpa penjaga.
                    Err(_) => {
                        return Some(InstanceGuard {
                            _mutex: 0,
                            _show_event: 0,
                        })
                    }
                }
            };
            match decide(already_exists, minimized, after_update) {
                LaunchDecision::Primary => {
                    // Event auto-reset: sinyal dari peluncuran kedua
                    // bertahan sampai thread pendengar mengonsumsinya,
                    // jadi sinyal yang datang sebelum pendengar siap
                    // tidak hilang.
                    let event = unsafe {
                        CreateEventW(None, false, false, &HSTRING::from(SHOW_EVENT_NAME))
                            .map(|h| h.0 as isize)
                            .unwrap_or(0)
                    };
                    SHOW_EVENT.store(event, Ordering::Relaxed);
                    return Some(InstanceGuard {
                        _mutex: handle.0 as isize,
                        _show_event: event,
                    });
                }
                LaunchDecision::WaitForPredecessor => {
                    unsafe {
                        let _ = CloseHandle(handle);
                    }
                    if Instant::now() >= deadline {
                        // Proses lama tidak kunjung keluar: perlakukan
                        // seperti peluncuran kedua biasa.
                        signal_show();
                        return None;
                    }
                    std::thread::sleep(Duration::from_millis(100));
                }
                LaunchDecision::SecondaryShowExisting => {
                    unsafe {
                        let _ = CloseHandle(handle);
                    }
                    signal_show();
                    return None;
                }
                LaunchDecision::SecondaryQuiet => {
                    unsafe {
                        let _ = CloseHandle(handle);
                    }
                    return None;
                }
            }
        }
    }

    fn signal_show() {
        unsafe {
            if let Ok(event) =
                OpenEventW(EVENT_MODIFY_STATE, false, &HSTRING::from(SHOW_EVENT_NAME))
            {
                let _ = SetEvent(event);
                let _ = CloseHandle(event);
            }
        }
    }

    pub fn spawn_show_listener(
        shared: std::sync::Arc<crate::state::Shared>,
        ctx: eframe::egui::Context,
    ) {
        let event = SHOW_EVENT.load(Ordering::Relaxed);
        if event == 0 {
            return;
        }
        let shared_log = shared.clone();
        let spawned = std::thread::Builder::new()
            .name("yukitype-show-listener".into())
            .spawn(move || loop {
                let waited = unsafe { WaitForSingleObject(HANDLE(event as *mut _), INFINITE) };
                if waited.0 != 0 {
                    break; // WAIT_FAILED dan kawan-kawan: berhenti diam.
                }
                shared
                    .log("YukiType dibuka lagi; menampilkan jendela instance yang sudah berjalan.");
                crate::win::show_main_window();
                ctx.request_repaint();
            });
        if let Err(e) = spawned {
            shared_log.log(&format!("Pendengar instance kedua gagal dimulai: {e}"));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn free_mutex_is_primary() {
        assert_eq!(decide(false, false, false), LaunchDecision::Primary);
        assert_eq!(decide(false, true, false), LaunchDecision::Primary);
        assert_eq!(decide(false, false, true), LaunchDecision::Primary);
    }

    #[test]
    fn second_manual_launch_shows_existing() {
        assert_eq!(
            decide(true, false, false),
            LaunchDecision::SecondaryShowExisting
        );
    }

    #[test]
    fn second_autostart_launch_is_quiet() {
        assert_eq!(decide(true, true, false), LaunchDecision::SecondaryQuiet);
    }

    #[test]
    fn updater_relaunch_waits_for_predecessor() {
        assert_eq!(
            decide(true, false, true),
            LaunchDecision::WaitForPredecessor
        );
        assert_eq!(decide(true, true, true), LaunchDecision::WaitForPredecessor);
    }

    #[test]
    fn after_update_arg_detected() {
        assert!(wants_after_update(["YukiType.exe", "--after-update"]));
        assert!(!wants_after_update(["YukiType.exe"]));
        assert!(!wants_after_update(["YukiType.exe", "--after-updatex"]));
        assert!(!wants_after_update(["YukiType.exe", "--minimized"]));
    }

    #[test]
    fn mutex_and_event_names_are_distinct_and_session_scoped() {
        assert_ne!(MUTEX_NAME, SHOW_EVENT_NAME);
        // Tanpa backslash: namespace sesi pengguna, sama seperti yang
        // diperiksa AppMutex installer.
        assert!(!MUTEX_NAME.contains('\\'));
        assert!(!SHOW_EVENT_NAME.contains('\\'));
    }
}
