//! Antarmuka YukiType: tema Yukino Glass, empat tab (Status, Kamus
//! Pribadi, Aplikasi, Log), layout grid padat responsif (milestone
//! 3.1, pilihan A pemilik) yang mengisi lebar DAN tinggi penuh
//! jendela (3.1.1): kartu berkolom banyak saat lebar, menyusut jadi
//! satu kolom saat sempit, dan area isi nyata (grafik statistik,
//! log pembaruan, daftar belajar/aturan/log) mengembang mengisi
//! tinggi yang tersedia supaya tidak ada panel menggantung di atas
//! dengan ruang kosong di bawahnya. Tanpa sebutan teknologi di
//! UI; nomor versi hanya tampil di bagian Pembaruan tab Status
//! (pengecualian yang disetujui pemilik, sama seperti FerraTune).
//! Daftar/log panjang bisa dilipat, tertutup secara default, dan
//! state-nya diingat. Header + tab tetap di atas area scroll.

use crate::dict_fetch;
use crate::settings::{Settings, DEFAULT_OFF_APPS};
use crate::state::{DictStatus, PasswordState, Shared};
use crate::theme;
use crate::updater::{self, Release, UpdateEvent};
use eframe::egui;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Receiver};
use std::sync::Arc;
use std::time::{Duration, Instant};

const TABS: [&str; 4] = ["Status", "Kamus Pribadi", "Aplikasi", "Log"];

pub struct YukiTypeApp {
    shared: Arc<Shared>,
    new_personal: String,
    new_app: String,
    new_abbr: String,
    new_expansion: String,
    abbr_error: Option<String>,
    // Updater (milestone 1.1): dua klik, log live, worker thread.
    update_rx: Option<Receiver<UpdateEvent>>,
    checking_update: bool,
    installing_update: bool,
    update_available: Option<Release>,
    update_status: Option<String>,
    update_log: Vec<String>,
    update_progress: Option<(u64, Option<u64>)>,
    notes_expanded: bool,
    last_update_check: Option<Instant>,
    #[cfg(windows)]
    tray: Option<crate::win::Tray>,
}

impl YukiTypeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let settings = Settings::load();
        let shared = Arc::new(Shared::new(settings));
        shared.log("YukiType dimulai");
        // Segarkan nilai Run autostart ke path exe saat ini setiap
        // start (tahan exe dipindah/diganti updater); mati = dihapus.
        #[cfg(windows)]
        {
            let enabled = shared.settings.lock().unwrap().autostart_enabled;
            match crate::autostart::apply(enabled) {
                Ok(message) => shared.log(&message),
                Err(message) => shared.log(&message),
            }
        }
        // Peluncuran kedua memberi sinyal tampil ke instance ini.
        crate::single_instance::spawn_show_listener(shared.clone(), cc.egui_ctx.clone());
        dict_fetch::spawn_load(shared.clone(), false);
        #[cfg(windows)]
        let tray = {
            crate::win::start(shared.clone());
            crate::win::install_close_to_tray();
            crate::win::Tray::new(shared.clone(), cc.egui_ctx.clone())
        };
        #[cfg(not(windows))]
        {
            *shared.hook_status.lock().unwrap() =
                "Pemantauan ketikan: tidak tersedia di sistem ini".into();
        }
        let mut app = Self {
            shared,
            new_personal: String::new(),
            new_app: String::new(),
            new_abbr: String::new(),
            new_expansion: String::new(),
            abbr_error: None,
            update_rx: None,
            checking_update: false,
            installing_update: false,
            update_available: None,
            update_status: None,
            update_log: Vec::new(),
            update_progress: None,
            notes_expanded: false,
            last_update_check: None,
            #[cfg(windows)]
            tray,
        };
        if updater::cleanup_old_exe() {
            app.update_log_line("Exe versi lama sisa pembaruan dibersihkan.".into());
        }
        if app.shared.settings.lock().unwrap().auto_update_check {
            app.start_update_check(&cc.egui_ctx, true);
        }
        app
    }

    /// Baris log pembaruan: tampil di bagian Pembaruan sekaligus
    /// masuk log diagnostik utama.
    fn update_log_line(&mut self, message: String) {
        self.shared.log(&message);
        self.update_log
            .push(format!("[{}] {message}", crate::state::timestamp_hms()));
        while self.update_log.len() > 300 {
            self.update_log.remove(0);
        }
    }

    /// Klik pertama: periksa pembaruan di worker thread. Hasil cek
    /// yang masih segar (<1 menit) dipakai ulang supaya klik beruntun
    /// tidak membakar kuota API GitHub.
    fn start_update_check(&mut self, ctx: &egui::Context, automatic: bool) {
        if self.checking_update || self.installing_update {
            return;
        }
        if !automatic {
            if let Some(last) = self.last_update_check {
                if last.elapsed() < Duration::from_secs(60) {
                    self.update_log_line(
                        "Hasil pemeriksaan terakhir masih segar (kurang dari 1 menit), \
                         memakai hasil tersimpan."
                            .into(),
                    );
                    return;
                }
            }
        }
        self.checking_update = true;
        if automatic {
            self.update_log_line("Memeriksa pembaruan otomatis saat aplikasi dibuka…".into());
        }
        let (tx, rx) = mpsc::channel::<UpdateEvent>();
        self.update_rx = Some(rx);
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("yukitype-update-check".into())
            .spawn(move || {
                let result = updater::check_for_update(&tx);
                let _ = tx.send(UpdateEvent::CheckDone(result));
                ctx.request_repaint();
            });
        if let Err(e) = spawned {
            self.checking_update = false;
            self.update_status = Some(format!("Gagal memulai pemeriksaan: {e}"));
            self.update_log_line(format!("Gagal memulai pemeriksaan pembaruan: {e}"));
        }
    }

    /// Klik kedua: unduh dan pasang di worker thread. Tidak ada
    /// unduhan sebelum klik ini.
    fn start_update_install(&mut self, ctx: &egui::Context) {
        let Some(release) = self.update_available.clone() else {
            return;
        };
        if self.installing_update || self.checking_update {
            return;
        }
        self.installing_update = true;
        self.update_progress = None;
        self.update_log_line(format!(
            "Pengguna menekan \"Unduh dan pasang\" untuk versi {}.",
            release.version()
        ));
        let (tx, rx) = mpsc::channel::<UpdateEvent>();
        self.update_rx = Some(rx);
        let ctx = ctx.clone();
        let spawned = std::thread::Builder::new()
            .name("yukitype-update-install".into())
            .spawn(move || {
                let result = updater::download_and_install(&release, &tx);
                let _ = tx.send(UpdateEvent::InstallDone(result));
                ctx.request_repaint();
            });
        if let Err(e) = spawned {
            self.installing_update = false;
            self.update_status = Some(format!("Gagal memulai pemasangan: {e}"));
            self.update_log_line(format!("Gagal memulai pemasangan pembaruan: {e}"));
        }
    }

    fn drain_update_events(&mut self) {
        let Some(rx) = self.update_rx.take() else {
            return;
        };
        let mut keep_rx = true;
        while let Ok(event) = rx.try_recv() {
            match event {
                UpdateEvent::Log(message) => self.update_log_line(message),
                UpdateEvent::Progress { downloaded, total } => {
                    self.update_progress = Some((downloaded, total));
                }
                UpdateEvent::CheckDone(result) => {
                    self.checking_update = false;
                    keep_rx = false;
                    match result {
                        Ok(Some(release)) => {
                            self.last_update_check = Some(Instant::now());
                            self.update_status =
                                Some(format!("Pembaruan tersedia: {}", release.name));
                            self.update_available = Some(release);
                            self.notes_expanded = false;
                        }
                        Ok(None) => {
                            self.last_update_check = Some(Instant::now());
                            self.update_status = Some(format!(
                                "Sudah versi terbaru ({})",
                                updater::CURRENT_VERSION
                            ));
                            self.update_available = None;
                        }
                        Err(e) => {
                            self.update_status = Some(format!("Gagal memeriksa pembaruan: {e}"));
                            self.update_log_line(format!("Pemeriksaan pembaruan gagal: {e}"));
                        }
                    }
                }
                UpdateEvent::InstallDone(result) => {
                    self.installing_update = false;
                    self.update_progress = None;
                    keep_rx = false;
                    match result {
                        Ok(()) => {
                            // Instance baru sudah dibuka updater;
                            // simpan pengaturan lalu keluar. Data di
                            // %APPDATA% tidak disentuh updater.
                            self.save_settings();
                            self.update_log_line(
                                "Menutup versi lama; YukiType versi baru sudah berjalan.".into(),
                            );
                            std::process::exit(0);
                        }
                        Err(e) => {
                            self.update_status = Some(format!("Pembaruan gagal: {e}"));
                        }
                    }
                }
            }
        }
        if keep_rx {
            self.update_rx = Some(rx);
        }
    }

    fn save_settings(&self) {
        self.shared.settings.lock().unwrap().save();
    }

    /// Jarak antar kartu dalam satu baris/kolom.
    const GAP: f32 = 10.0;
    /// Margin dalam kartu kaca (16 kiri + 16 kanan).
    const CARD_MARGIN: f32 = 32.0;

    /// Kartu kaca selebar `outer_w` (termasuk margin); isi vertikal
    /// selebar sisanya. Lebar eksplisit membuat baris grid selalu
    /// memakai lebar penuh jendela tanpa meluber. `outer_h` memberi
    /// tinggi minimum kartu (termasuk margin) supaya baris/kolom
    /// mengisi tinggi penuh jendela (3.1.1); isi yang lebih tinggi
    /// tetap membuat kartu tumbuh dan halaman scroll.
    fn card(
        ui: &mut egui::Ui,
        outer_w: f32,
        outer_h: Option<f32>,
        add: impl FnOnce(&mut egui::Ui),
    ) {
        theme::glass_card().show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width((outer_w - Self::CARD_MARGIN).max(180.0));
                if let Some(h) = outer_h {
                    ui.set_min_height((h - Self::CARD_MARGIN).max(60.0));
                }
                add(ui);
            });
        });
    }

    /// Lebar tiap kartu dalam satu baris menurut pecahan lebar
    /// tersedia (dikurangi jarak antar kartu).
    fn row_widths(avail: f32, fractions: &[f32]) -> Vec<f32> {
        let usable = avail - Self::GAP * (fractions.len().saturating_sub(1)) as f32;
        fractions.iter().map(|f| usable * f).collect()
    }

    /// Jumlah kolom yang muat untuk sel selebar minimal `min_cell`.
    fn cols_for(avail: f32, min_cell: f32, max: usize) -> usize {
        let n = ((avail + Self::GAP) / (min_cell + Self::GAP)).floor() as usize;
        n.clamp(1, max)
    }

    /// Satu baris kartu berdampingan, rata atas.
    fn card_row(ui: &mut egui::Ui, add: impl FnOnce(&mut egui::Ui)) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = Self::GAP;
            add(ui);
        });
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let (rect, _) = ui.allocate_exact_size(egui::vec2(30.0, 30.0), egui::Sense::hover());
            theme::snowflake(ui.painter(), rect.center(), 13.0, theme::ACCENT);
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("YukiType")
                        .size(22.0)
                        .strong()
                        .color(theme::ACCENT),
                );
                ui.label(
                    egui::RichText::new("Auto koreksi Indonesia + Inggris, di semua aplikasi")
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let on = self.shared.is_enabled();
                let label = if on {
                    "Koreksi: AKTIF"
                } else {
                    "Koreksi: MATI"
                };
                if ui
                    .add(egui::Button::new(
                        egui::RichText::new(label).strong().color(if on {
                            theme::ACCENT
                        } else {
                            theme::WARN
                        }),
                    ))
                    .clicked()
                {
                    self.shared.set_enabled(!on);
                }
                ui.label(
                    egui::RichText::new("Ctrl+Alt+Y")
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                );
            });
        });
        ui.add_space(4.0);
        theme::glass_bar().show(ui, |ui| {
            ui.horizontal(|ui| {
                let mut tab = self.shared.settings.lock().unwrap().tab.min(3);
                for (i, name) in TABS.iter().enumerate() {
                    if ui.selectable_label(tab == i, *name).clicked() {
                        tab = i;
                        self.shared.settings.lock().unwrap().tab = i;
                        self.save_settings();
                    }
                }
            });
        });
    }

    /// Perkiraan tinggi kartu Batas kemampuan pada lebar ini
    /// (teks membungkus); dipakai membagi tinggi tab Status supaya
    /// baris Statistik + Pembaruan mengembang mengisi sisa tinggi
    /// dan kartu batas tetap ringkas di bawah.
    fn batas_height(avail: f32) -> f32 {
        let inner = (avail - Self::CARD_MARGIN).max(200.0);
        let chars_per_line = (inner / 6.3).max(40.0);
        let lines = (560.0 / chars_per_line).ceil();
        42.0 + 20.0 + lines * 17.0
    }

    fn status_tab(&mut self, ui: &mut egui::Ui, avail_h: f32) {
        let avail = ui.available_width();
        let batas_h = Self::batas_height(avail);
        // Tinggi baris kartu atas (isi alaminya segitu di layar
        // lebar/sedang); sisanya untuk Statistik + Pembaruan.
        let top_h = (avail_h * 0.19).clamp(168.0, 188.0);
        if avail >= 1120.0 {
            // Layar lebar: tiga kartu sejajar, lalu Statistik +
            // Pembaruan berdampingan mengisi sisa tinggi.
            let flex_h = (avail_h - top_h - batas_h - Self::GAP * 2.0 - 20.0).max(320.0);
            let w = Self::row_widths(avail, &[1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0]);
            Self::card_row(ui, |ui| {
                self.status_card(ui, w[0], Some(top_h));
                self.foreground_card(ui, w[1], Some(top_h));
                self.monitoring_card(ui, w[2], Some(top_h));
            });
            ui.add_space(Self::GAP);
            let w = Self::row_widths(avail, &[0.42, 0.58]);
            Self::card_row(ui, |ui| {
                self.stats_section(ui, w[0], Some(flex_h));
                self.update_section(ui, w[1], Some(flex_h));
            });
        } else if avail >= 700.0 {
            // Sedang: dua kartu atas, Pemantauan selebar penuh,
            // Statistik + Pembaruan berdampingan mengisi sisa tinggi.
            let monitoring_h = 156.0;
            let flex_h =
                (avail_h - top_h - monitoring_h - batas_h - Self::GAP * 3.0 - 24.0).max(320.0);
            let w = Self::row_widths(avail, &[0.5, 0.5]);
            Self::card_row(ui, |ui| {
                self.status_card(ui, w[0], Some(top_h));
                self.foreground_card(ui, w[1], Some(top_h));
            });
            ui.add_space(Self::GAP);
            self.monitoring_card(ui, avail, Some(monitoring_h));
            ui.add_space(Self::GAP);
            let w = Self::row_widths(avail, &[0.45, 0.55]);
            Self::card_row(ui, |ui| {
                self.stats_section(ui, w[0], Some(flex_h));
                self.update_section(ui, w[1], Some(flex_h));
            });
        } else {
            // Sempit: satu kolom selebar penuh; Pembaruan menyerap
            // sisa tinggi bila jendela sangat tinggi, selain itu
            // halaman scroll seperti biasa.
            let update_h = (avail_h - 720.0 - batas_h).max(380.0);
            self.status_card(ui, avail, None);
            ui.add_space(Self::GAP);
            self.foreground_card(ui, avail, None);
            ui.add_space(Self::GAP);
            self.monitoring_card(ui, avail, None);
            ui.add_space(Self::GAP);
            self.stats_section(ui, avail, None);
            ui.add_space(Self::GAP);
            self.update_section(ui, avail, Some(update_h));
        }
        ui.add_space(Self::GAP);
        Self::card(ui, avail, Some(batas_h), |ui| {
            ui.label(egui::RichText::new("Batas kemampuan, apa adanya").strong());
            ui.label(
                "Koreksi hanya untuk typo yang sangat yakin: satu kandidat, atau satu \
                 kandidat yang jauh lebih umum dipakai daripada pesaingnya (ranking \
                 frekuensi). Kata slang, nama, dan kata yang sudah valid tidak diubah. \
                 Koreksi mati default di Valorant, terminal, aplikasi kredensial, \
                 AutoCAD, dan Revit. Bila status kolom password tidak bisa dipastikan, \
                 statusnya diperiksa ulang sebelum koreksi pertama; bila ternyata kolom \
                 password, koreksi ditahan. Aplikasi yang berjalan sebagai administrator \
                 tidak bisa dikoreksi kecuali YukiType juga dijalankan sebagai administrator.",
            );
        });
    }

    /// Kartu Status koreksi; jumlah kata kamus menyatu di sini
    /// (milestone 3.1) supaya tidak ada kartu Kamus yang renggang.
    fn status_card(&mut self, ui: &mut egui::Ui, outer_w: f32, outer_h: Option<f32>) {
        let on = self.shared.is_enabled();
        let dict = self.shared.dict_status.lock().unwrap().clone();
        let count = self.shared.corrections_count.load(Ordering::Relaxed);
        let last = self.shared.last_correction.lock().unwrap().clone();
        Self::card(ui, outer_w, outer_h, |ui| {
            ui.label(egui::RichText::new("Status koreksi").strong());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if on { "AKTIF" } else { "MATI" })
                        .size(26.0)
                        .strong()
                        .color(if on { theme::ACCENT } else { theme::WARN }),
                );
                ui.vertical(|ui| {
                    ui.label(format!("Koreksi sesi ini: {count}"));
                    ui.label(format!(
                        "Terakhir: {}",
                        last.as_deref().unwrap_or("belum ada")
                    ));
                });
            });
            ui.label(dict.describe());
            if matches!(dict, DictStatus::Fallback { .. }) && ui.button("Coba unduh lagi").clicked()
            {
                dict_fetch::spawn_load(self.shared.clone(), true);
            }
            ui.label(
                egui::RichText::new(
                    "Kamus + data frekuensi diunduh sekali saat pertama jalan, \
                     lalu tersimpan di laptop ini beserta lisensinya. Koreksi \
                     sendiri selalu offline. Backspace tepat setelah koreksi \
                     mengembalikan kata asli.",
                )
                .size(12.0)
                .color(theme::TEXT_DIM),
            );
        });
    }

    fn foreground_card(&mut self, ui: &mut egui::Ui, outer_w: f32, outer_h: Option<f32>) {
        let fg = self.shared.foreground.lock().unwrap().clone();
        Self::card(ui, outer_w, outer_h, |ui| {
            ui.label(egui::RichText::new("Aplikasi depan").strong());
            ui.label(
                egui::RichText::new(if fg.exe.is_empty() {
                    "—".to_string()
                } else {
                    fg.exe.clone()
                })
                .strong(),
            );
            ui.label(if fg.correction_allowed {
                "Koreksi boleh jalan di sini".to_string()
            } else if fg.reason.is_empty() {
                "Koreksi ditahan di sini".to_string()
            } else {
                format!("Koreksi ditahan: {}", fg.reason)
            });
            ui.label(
                egui::RichText::new(match fg.password {
                    PasswordState::Password => "Kolom password: ketikan tidak ditampung",
                    PasswordState::NotPassword => "Bukan kolom password",
                    PasswordState::Undetermined => "Status kolom password tidak bisa dipastikan",
                    PasswordState::Unknown => "Kolom password: belum diperiksa",
                })
                .size(12.0)
                .color(theme::TEXT_DIM),
            );
            ui.label(
                egui::RichText::new("Aturan per aplikasi diatur di tab Aplikasi.")
                    .size(12.0)
                    .color(theme::TEXT_DIM),
            );
        });
    }

    fn monitoring_card(&mut self, ui: &mut egui::Ui, outer_w: f32, outer_h: Option<f32>) {
        let hook = self.shared.hook_status.lock().unwrap().clone();
        Self::card(ui, outer_w, outer_h, |ui| {
            ui.label(egui::RichText::new("Pemantauan").strong());
            ui.label(hook);
            // Empat toggle dalam grid 2x2 ringkas; menyusut jadi
            // satu kolom bila kartu sempit.
            let inner = outer_w - Self::CARD_MARGIN;
            let cols = if inner >= 460.0 { 2 } else { 1 };
            egui::Grid::new("monitoring-grid")
                .num_columns(cols)
                .spacing([16.0, 4.0])
                .show(ui, |ui| {
                    let mut log_enabled = self.shared.settings.lock().unwrap().log_enabled;
                    if ui
                        .checkbox(&mut log_enabled, "Catat log diagnostik")
                        .changed()
                    {
                        self.shared.settings.lock().unwrap().log_enabled = log_enabled;
                        self.save_settings();
                    }
                    if cols == 1 {
                        ui.end_row();
                    }
                    let mut cap = self.shared.settings.lock().unwrap().sentence_capitalization;
                    if ui.checkbox(&mut cap, "Kapitalisasi awal kalimat").changed() {
                        self.shared.settings.lock().unwrap().sentence_capitalization = cap;
                        self.save_settings();
                        self.shared.log(&format!(
                            "Kapitalisasi awal kalimat: {}",
                            if cap { "menyala" } else { "mati" }
                        ));
                    }
                    ui.end_row();
                    let mut learning = self.shared.settings.lock().unwrap().learning_enabled;
                    if ui
                        .checkbox(&mut learning, "Belajar dari kebiasaan mengetik")
                        .changed()
                    {
                        self.shared.settings.lock().unwrap().learning_enabled = learning;
                        self.save_settings();
                        self.shared.log(&format!(
                            "Belajar dari kebiasaan: {}",
                            if learning { "menyala" } else { "mati" }
                        ));
                    }
                    if cols == 1 {
                        ui.end_row();
                    }
                    let mut autostart = self.shared.settings.lock().unwrap().autostart_enabled;
                    if ui
                        .checkbox(&mut autostart, "Jalan otomatis saat Windows menyala")
                        .changed()
                    {
                        self.shared.settings.lock().unwrap().autostart_enabled = autostart;
                        self.save_settings();
                        match crate::autostart::apply(autostart) {
                            Ok(message) => self.shared.log(&message),
                            Err(message) => self.shared.log(&message),
                        }
                    }
                    ui.end_row();
                });
            ui.label(
                egui::RichText::new(
                    "Log hanya mencatat kata yang dikoreksi, tidak pernah \
                     isi ketikanmu secara utuh.",
                )
                .size(12.0)
                .color(theme::TEXT_DIM),
            );
        });
    }

    /// Bagian Pembaruan: dua klik — Periksa pembaruan, lalu Unduh
    /// dan pasang — lengkap catatan rilis dan log pembaruan live.
    /// Nomor versi hanya tampil di bagian ini.
    fn update_section(&mut self, ui: &mut egui::Ui, outer_w: f32, outer_h: Option<f32>) {
        let inner_w = outer_w - Self::CARD_MARGIN;
        Self::card(ui, outer_w, outer_h, |ui| {
            ui.label(egui::RichText::new("Pembaruan").strong());
            ui.label(
                egui::RichText::new(format!("Versi saat ini: {}", updater::CURRENT_VERSION))
                    .small()
                    .color(theme::TEXT_DIM),
            );
            let mut auto = self.shared.settings.lock().unwrap().auto_update_check;
            if ui
                .checkbox(&mut auto, "Periksa pembaruan otomatis saat aplikasi dibuka")
                .changed()
            {
                self.shared.settings.lock().unwrap().auto_update_check = auto;
                self.save_settings();
                self.update_log_line(format!(
                    "Periksa pembaruan otomatis saat dibuka: {}.",
                    if auto { "menyala" } else { "mati" }
                ));
            }
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                // Klik pertama.
                let check_enabled = !self.checking_update && !self.installing_update;
                if ui
                    .add_enabled(check_enabled, egui::Button::new("Periksa pembaruan"))
                    .clicked()
                {
                    let ctx = ui.ctx().clone();
                    self.start_update_check(&ctx, false);
                }
                // Klik kedua: hanya aktif bila ada versi lebih baru.
                let install_enabled = self.update_available.is_some()
                    && !self.installing_update
                    && !self.checking_update;
                if ui
                    .add_enabled(install_enabled, egui::Button::new("Unduh dan pasang"))
                    .clicked()
                {
                    let ctx = ui.ctx().clone();
                    self.start_update_install(&ctx);
                }
                if self.checking_update {
                    ui.add(egui::Spinner::new().size(16.0));
                    ui.label(egui::RichText::new("Memeriksa…").color(theme::TEXT_DIM));
                } else if self.installing_update {
                    ui.add(egui::Spinner::new().size(16.0));
                    ui.label(egui::RichText::new("Mengunduh dan memasang…").color(theme::TEXT_DIM));
                }
            });
            if let Some((downloaded, total)) = self.update_progress {
                let (fraction, text) = match total {
                    Some(total) if total > 0 => (
                        downloaded as f32 / total as f32,
                        format!(
                            "{:.2} / {:.2} MB",
                            downloaded as f64 / 1_048_576.0,
                            total as f64 / 1_048_576.0
                        ),
                    ),
                    _ => (0.0, format!("{:.2} MB", downloaded as f64 / 1_048_576.0)),
                };
                ui.add(
                    egui::ProgressBar::new(fraction)
                        .desired_width(inner_w - 8.0)
                        .text(text),
                );
            }
            if let Some(status) = &self.update_status {
                ui.label(egui::RichText::new(status).color(theme::ACCENT));
            }
            if let Some(release) = self.update_available.clone() {
                if let Some(body) = release.body.as_deref().filter(|b| !b.trim().is_empty()) {
                    let label = if self.notes_expanded {
                        "–  Sembunyikan catatan rilis"
                    } else {
                        "+  Catatan rilis"
                    };
                    if ui
                        .add(
                            egui::Button::new(
                                egui::RichText::new(label).small().color(theme::TEXT_DIM),
                            )
                            .fill(egui::Color32::TRANSPARENT)
                            .stroke(egui::Stroke::NONE),
                        )
                        .clicked()
                    {
                        self.notes_expanded = !self.notes_expanded;
                    }
                    if self.notes_expanded {
                        egui::ScrollArea::vertical()
                            .id_salt("release-notes-scroll")
                            .max_height(180.0)
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(body).small().color(theme::TEXT_DIM),
                                    )
                                    .selectable(true),
                                );
                            });
                    }
                }
            }
            ui.label(
                egui::RichText::new(
                    "Unduhan diverifikasi SHA-256 sebelum dipasang. \
                     Tidak ada pembaruan diam-diam.",
                )
                .small()
                .color(theme::TEXT_DIM),
            );
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Log pembaruan").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Bersihkan").clicked() {
                        self.update_log.clear();
                        self.update_log_line("Log pembaruan dibersihkan.".to_string());
                    }
                    if ui.button("Salin log").clicked() {
                        let text = self.update_log.join("\n");
                        #[cfg(windows)]
                        {
                            if !crate::win::copy_to_clipboard(&text) {
                                ui.ctx().copy_text(text);
                            }
                        }
                        #[cfg(not(windows))]
                        ui.ctx().copy_text(text);
                    }
                });
            });
            // Area log mengembang mengisi sisa tinggi kartu (3.1.1);
            // catatan rilis yang terbuka mengambil jatahnya.
            let log_h = outer_h
                .map(|h| {
                    let notes_h = if self.notes_expanded { 196.0 } else { 0.0 };
                    (h - 276.0 - notes_h).max(90.0)
                })
                .unwrap_or(170.0);
            egui::ScrollArea::vertical()
                .id_salt("update-log-scroll")
                .max_height(log_h)
                .auto_shrink([false, false])
                .stick_to_bottom(true)
                .show(ui, |ui| {
                    if self.update_log.is_empty() {
                        ui.label(
                            egui::RichText::new("Belum ada catatan pembaruan.")
                                .small()
                                .color(theme::TEXT_DIM),
                        );
                    }
                    for line in &self.update_log {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(line)
                                    .monospace()
                                    .small()
                                    .color(theme::TEXT_DIM),
                            )
                            .selectable(true),
                        );
                    }
                });
        });
    }

    /// Statistik koreksi lokal (milestone 2): ringkas, grafik 7 hari.
    fn stats_section(&mut self, ui: &mut egui::Ui, outer_w: f32, outer_h: Option<f32>) {
        let inner_w = outer_w - Self::CARD_MARGIN;
        let today = crate::state::local_date();
        let stats = self.shared.settings.lock().unwrap().stats.clone();
        Self::card(ui, outer_w, outer_h, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Statistik koreksi").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Reset statistik").clicked() {
                        self.shared.settings.lock().unwrap().stats.reset();
                        self.save_settings();
                        self.shared.log("Statistik koreksi direset");
                    }
                });
            });
            let most = stats
                .most_corrected()
                .map(|(w, n)| format!("{w} ({n}x)"))
                .unwrap_or_else(|| "belum ada".to_string());
            egui::Grid::new("stats-grid")
                .num_columns(4)
                .spacing([(inner_w / 14.0).clamp(10.0, 28.0), 2.0])
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(format!("{}", stats.total_corrections))
                            .size(20.0)
                            .strong()
                            .color(theme::ACCENT),
                    );
                    ui.label(
                        egui::RichText::new(format!("{}", stats.today_corrections(&today)))
                            .size(20.0)
                            .strong()
                            .color(theme::ACCENT),
                    );
                    ui.label(
                        egui::RichText::new(format!("{}", stats.total_undos))
                            .size(20.0)
                            .strong()
                            .color(theme::ACCENT),
                    );
                    ui.label(egui::RichText::new(most).strong().color(theme::ACCENT));
                    ui.end_row();
                    for label in [
                        "total koreksi",
                        "hari ini",
                        "undo",
                        "paling sering dikoreksi",
                    ] {
                        ui.label(egui::RichText::new(label).size(11.0).color(theme::TEXT_DIM));
                    }
                    ui.end_row();
                });
            ui.add_space(6.0);
            // Grafik batang 7 hari terakhir.
            let days = stats.last_7_days(&today);
            let max_n = days.iter().map(|(_, n)| *n).max().unwrap_or(0).max(1);
            let chart_w = inner_w.max(240.0);
            // Grafik meninggi mengisi sisa tinggi kartu (3.1.1),
            // dibatasi supaya batang tidak raksasa di layar penuh;
            // sisa ruang dibagi rata di atas/bawah grafik.
            let chart_h = outer_h
                .map(|h| (h - 198.0).clamp(74.0, 380.0))
                .unwrap_or(74.0);
            if let Some(h) = outer_h {
                let spare = (h - 198.0 - chart_h).max(0.0);
                if spare > 0.0 {
                    ui.add_space(spare / 2.0);
                }
            }
            let (rect, _) =
                ui.allocate_exact_size(egui::vec2(chart_w, chart_h), egui::Sense::hover());
            let painter = ui.painter();
            let col_w = chart_w / 7.0;
            for (i, (label, n)) in days.iter().enumerate() {
                let x = rect.left() + col_w * i as f32;
                let bar_h = (chart_h - 30.0).max(10.0) * (*n as f32 / max_n as f32);
                let bar = egui::Rect::from_min_size(
                    egui::pos2(x + col_w * 0.22, rect.bottom() - 18.0 - bar_h),
                    egui::vec2(col_w * 0.56, bar_h.max(2.0)),
                );
                painter.rect_filled(bar, 3.0, theme::ACCENT);
                painter.text(
                    egui::pos2(x + col_w / 2.0, rect.bottom() - 22.0 - bar_h),
                    egui::Align2::CENTER_BOTTOM,
                    n.to_string(),
                    egui::FontId::proportional(11.0),
                    theme::TEXT_DIM,
                );
                painter.text(
                    egui::pos2(x + col_w / 2.0, rect.bottom() - 2.0),
                    egui::Align2::CENTER_BOTTOM,
                    label,
                    egui::FontId::proportional(11.0),
                    theme::TEXT_DIM,
                );
            }
            ui.label(
                egui::RichText::new("Hitungan lokal saja, tersimpan antar-update.")
                    .size(11.0)
                    .color(theme::TEXT_DIM),
            );
        });
    }

    fn personal_tab(&mut self, ui: &mut egui::Ui, avail_h: f32) {
        let avail = ui.available_width();
        if avail >= 980.0 {
            // Lebar: kiri kamus + singkatan bertumpuk, kanan data
            // belajar; kedua kolom sama tinggi mengisi jendela
            // (3.1.1), area daftar di dalamnya mengembang.
            let w = Self::row_widths(avail, &[0.46, 0.54]);
            let col_h = avail_h - 16.0;
            let personal_h = ((col_h - Self::GAP) * 0.48).max(240.0);
            let abbr_h = (col_h - Self::GAP - personal_h).max(240.0);
            Self::card_row(ui, |ui| {
                ui.vertical(|ui| {
                    ui.set_width(w[0]);
                    self.personal_card(ui, w[0], Some(personal_h));
                    ui.add_space(Self::GAP);
                    self.abbr_card(ui, w[0], Some(abbr_h));
                });
                self.learning_card(ui, w[1], Some(col_h.max(320.0)));
            });
        } else {
            // Sempit bertumpuk; data belajar menyerap sisa tinggi
            // bila jendela sangat tinggi, selain itu scroll.
            let learning_h = (avail_h - 470.0).max(380.0);
            self.personal_card(ui, avail, None);
            ui.add_space(Self::GAP);
            self.abbr_card(ui, avail, None);
            ui.add_space(Self::GAP);
            self.learning_card(ui, avail, Some(learning_h));
        }
    }

    fn personal_card(&mut self, ui: &mut egui::Ui, outer_w: f32, outer_h: Option<f32>) {
        let inner = outer_w - Self::CARD_MARGIN;
        Self::card(ui, outer_w, outer_h, |ui| {
            ui.label(egui::RichText::new("Kamus pribadi & pengecualian").strong());
            ui.label(
                egui::RichText::new(
                    "Kata di daftar ini tidak pernah dikoreksi. Undo (Backspace tepat \
                     setelah koreksi) otomatis menambahkan kata aslinya ke sini.",
                )
                .size(12.0)
                .color(theme::TEXT_DIM),
            );
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_personal)
                        .hint_text("kata yang tidak boleh dikoreksi")
                        .desired_width((inner - 110.0).clamp(180.0, 460.0)),
                );
                if ui.button("Tambah").clicked() {
                    let word = self.new_personal.trim().to_lowercase();
                    if !word.is_empty() {
                        let added = self.shared.settings.lock().unwrap().add_personal(&word);
                        if added {
                            self.save_settings();
                            self.shared
                                .log(&format!("Kamus pribadi: \"{word}\" ditambahkan"));
                        }
                        self.new_personal.clear();
                    }
                }
            });
            let words = self.shared.settings.lock().unwrap().personal_words.clone();
            let mut expanded = self.shared.settings.lock().unwrap().personal_expanded;
            let header = format!("Daftar kata ({})", words.len());
            let resp = egui::CollapsingHeader::new(header)
                .open(Some(expanded))
                .show(ui, |ui| {
                    if words.is_empty() {
                        ui.label(egui::RichText::new("Belum ada kata.").color(theme::TEXT_DIM));
                    } else {
                        let cols = Self::cols_for(inner, 250.0, 3);
                        let cell_w = (inner - Self::GAP * (cols - 1) as f32) / cols as f32;
                        let list_h = outer_h
                            .map(|h| (h - 196.0).max(80.0))
                            .unwrap_or(320.0);
                        egui::ScrollArea::vertical()
                            .id_salt("personal-scroll")
                            .max_height(list_h)
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                egui::Grid::new("personal-grid")
                                    .num_columns(cols)
                                    .spacing([Self::GAP, 4.0])
                                    .show(ui, |ui| {
                                        for (i, word) in words.iter().enumerate() {
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(cell_w, 24.0),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    ui.allocate_ui_with_layout(
                                                        egui::vec2((cell_w - 70.0).max(60.0), 24.0),
                                                        egui::Layout::left_to_right(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            ui.add(
                                                                egui::Label::new(word).truncate(),
                                                            )
                                                            .on_hover_text(word);
                                                        },
                                                    );
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            if ui.small_button("Hapus").clicked() {
                                                                self.shared
                                                                    .settings
                                                                    .lock()
                                                                    .unwrap()
                                                                    .remove_personal(word);
                                                                self.save_settings();
                                                                self.shared.log(&format!(
                                                                    "Kamus pribadi: \"{word}\" dihapus"
                                                                ));
                                                            }
                                                        },
                                                    );
                                                },
                                            );
                                            if (i + 1) % cols == 0 {
                                                ui.end_row();
                                            }
                                        }
                                    });
                            });
                    }
                });
            if resp.header_response.clicked() {
                expanded = !expanded;
                self.shared.settings.lock().unwrap().personal_expanded = expanded;
                self.save_settings();
            }
        });
    }

    fn abbr_card(&mut self, ui: &mut egui::Ui, outer_w: f32, outer_h: Option<f32>) {
        let inner = outer_w - Self::CARD_MARGIN;
        Self::card(ui, outer_w, outer_h, |ui| {
            ui.label(egui::RichText::new("Singkatan kustom").strong());
            ui.label(
                egui::RichText::new(
                    "Singkatan buatanmu sendiri, mengembang saat spasi (mis. mksh -> makasih, \
                     otw -> on the way). Tidak ada singkatan bawaan; slang tidak diubah \
                     kecuali kamu yang mengaturnya. Undo Backspace mengembalikan singkatannya.",
                )
                .size(12.0)
                .color(theme::TEXT_DIM),
            );
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_abbr)
                        .hint_text("singkatan")
                        .desired_width(130.0),
                );
                ui.label("->");
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_expansion)
                        .hint_text("pengembangan")
                        .desired_width((inner - 280.0).clamp(170.0, 460.0)),
                );
                if ui.button("Tambah").clicked() {
                    let result = self
                        .shared
                        .settings
                        .lock()
                        .unwrap()
                        .add_abbreviation(&self.new_abbr, &self.new_expansion);
                    match result {
                        Ok(()) => {
                            self.save_settings();
                            self.shared.log(&format!(
                                "Singkatan kustom: \"{}\" -> \"{}\" ditambahkan",
                                self.new_abbr.trim().to_lowercase(),
                                self.new_expansion.trim()
                            ));
                            self.new_abbr.clear();
                            self.new_expansion.clear();
                            self.abbr_error = None;
                        }
                        Err(reason) => {
                            self.shared
                                .log(&format!("Singkatan kustom ditolak: {reason}"));
                            self.abbr_error = Some(reason);
                        }
                    }
                }
            });
            if let Some(error) = &self.abbr_error {
                ui.label(egui::RichText::new(error).color(theme::WARN));
            }
            let abbrs = self.shared.settings.lock().unwrap().abbreviations.clone();
            if abbrs.is_empty() {
                ui.label(
                    egui::RichText::new("Belum ada singkatan.")
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                );
            } else {
                let cols = Self::cols_for(inner, 320.0, 3);
                let cell_w = (inner - Self::GAP * (cols - 1) as f32) / cols as f32;
                let list_h = outer_h.map(|h| (h - 208.0).max(80.0)).unwrap_or(240.0);
                egui::ScrollArea::vertical()
                    .id_salt("abbr-scroll")
                    .max_height(list_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Grid::new("abbr-grid")
                            .num_columns(cols)
                            .spacing([Self::GAP, 4.0])
                            .show(ui, |ui| {
                                for (i, (abbr, expansion)) in abbrs.iter().enumerate() {
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(cell_w, 24.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            let text = format!("{abbr} -> {expansion}");
                                            ui.allocate_ui_with_layout(
                                                egui::vec2((cell_w - 70.0).max(60.0), 24.0),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    ui.add(egui::Label::new(&text).truncate())
                                                        .on_hover_text(&text);
                                                },
                                            );
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Hapus").clicked() {
                                                        self.shared
                                                            .settings
                                                            .lock()
                                                            .unwrap()
                                                            .remove_abbreviation(abbr);
                                                        self.save_settings();
                                                        self.shared.log(&format!(
                                                            "Singkatan kustom: \"{abbr}\" dihapus"
                                                        ));
                                                    }
                                                },
                                            );
                                        },
                                    );
                                    if (i + 1) % cols == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            }
        });
    }

    fn learning_card(&mut self, ui: &mut egui::Ui, outer_w: f32, outer_h: Option<f32>) {
        let inner = outer_w - Self::CARD_MARGIN;
        Self::card(ui, outer_w, outer_h, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Data belajar").strong());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("Hapus semua data belajar").clicked() {
                        self.shared.settings.lock().unwrap().clear_learning();
                        self.save_settings();
                        self.shared.log("Data belajar dihapus semua");
                    }
                });
            });
            let mut learning = self.shared.settings.lock().unwrap().learning_enabled;
            if ui
                .checkbox(&mut learning, "Belajar dari kebiasaan mengetik")
                .changed()
            {
                self.shared.settings.lock().unwrap().learning_enabled = learning;
                self.save_settings();
            }
            ui.label(
                egui::RichText::new(
                    "Kata valid yang diketik 5 kali masuk kamus pribadi otomatis; kata yang \
                     sering jadi tujuan koreksi naik prioritasnya. Yang disimpan hanya kata \
                     dan hitungannya di laptop ini, tidak pernah kalimat utuh.",
                )
                .size(12.0)
                .color(theme::TEXT_DIM),
            );
            let (counts, boosts) = {
                let s = self.shared.settings.lock().unwrap();
                (s.learned_counts.clone(), s.correction_boosts.clone())
            };
            // Satu daftar gabungan: kata + keterangan hitungan.
            let entries: Vec<(String, String)> = counts
                .iter()
                .map(|(w, n)| (w.clone(), format!("diketik {n}/5 kali")))
                .chain(
                    boosts
                        .iter()
                        .map(|(w, n)| (w.clone(), format!("prioritas koreksi +{n}"))),
                )
                .collect();
            if entries.is_empty() {
                ui.label(
                    egui::RichText::new("Belum ada data belajar.")
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                );
            } else {
                // Grid multi-kolom (3-4 saat lebar), kolom terkunci
                // selebar sama supaya tombol Lupakan sejajar.
                let cols = Self::cols_for(inner, 290.0, 4);
                let cell_w = (inner - Self::GAP * (cols - 1) as f32) / cols as f32;
                let list_h = outer_h.map(|h| (h - 182.0).max(120.0)).unwrap_or(460.0);
                egui::ScrollArea::vertical()
                    .id_salt("learn-scroll")
                    .max_height(list_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        egui::Grid::new("learn-grid")
                            .num_columns(cols)
                            .spacing([Self::GAP, 4.0])
                            .show(ui, |ui| {
                                for (i, (word, detail)) in entries.iter().enumerate() {
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(cell_w, 38.0),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.vertical(|ui| {
                                                ui.set_max_width(cell_w - 84.0);
                                                ui.add(egui::Label::new(word).truncate())
                                                    .on_hover_text(word);
                                                ui.label(
                                                    egui::RichText::new(detail)
                                                        .size(11.0)
                                                        .color(theme::TEXT_DIM),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui.small_button("Lupakan").clicked() {
                                                        self.shared
                                                            .settings
                                                            .lock()
                                                            .unwrap()
                                                            .forget_learned(word);
                                                        self.save_settings();
                                                    }
                                                },
                                            );
                                        },
                                    );
                                    if (i + 1) % cols == 0 {
                                        ui.end_row();
                                    }
                                }
                            });
                    });
            }
        });
    }

    fn apps_tab(&mut self, ui: &mut egui::Ui, avail_h: f32) {
        let avail = ui.available_width();
        let inner = avail - Self::CARD_MARGIN;
        // Kartu mengisi tinggi penuh jendela (3.1.1); daftar aturan
        // mengembang di dalamnya saat dibuka.
        Self::card(ui, avail, Some(avail_h.max(300.0)), |ui| {
            ui.label(egui::RichText::new("Aturan per aplikasi").strong());
            ui.label(
                egui::RichText::new(
                    "Centang berarti koreksi boleh jalan di aplikasi itu. Aplikasi yang \
                     tidak ada di daftar mengikuti default: aktif, kecuali daftar bawaan \
                     (game, terminal, kredensial, AutoCAD, Revit) yang mati.",
                )
                .size(12.0)
                .color(theme::TEXT_DIM),
            );
            ui.horizontal_wrapped(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_app)
                        .hint_text("nama berkas aplikasi, mis. discord.exe")
                        .desired_width((inner - 430.0).clamp(220.0, 460.0)),
                );
                if ui.button("Matikan di aplikasi ini").clicked() {
                    self.add_app_rule(false);
                }
                if ui.button("Aktifkan di aplikasi ini").clicked() {
                    self.add_app_rule(true);
                }
            });
            let rules = self.shared.settings.lock().unwrap().app_rules.clone();
            let mut expanded = self.shared.settings.lock().unwrap().apps_expanded;
            let header = format!("Daftar aturan ({})", rules.len());
            let resp = egui::CollapsingHeader::new(header)
                .open(Some(expanded))
                .show(ui, |ui| {
                    // Baris manual multi-kolom selebar penuh; tiap
                    // sel: nama exe (dipotong, hover = nama penuh) +
                    // centang + Reset, lebar sel terkunci.
                    let cols = Self::cols_for(inner, 400.0, 4);
                    let cell_w = (inner - Self::GAP * (cols - 1) as f32) / cols as f32;
                    let rules_vec: Vec<(&String, &bool)> = rules.iter().collect();
                    egui::ScrollArea::vertical()
                        .id_salt("apps-scroll")
                        .max_height((avail_h - 192.0).max(160.0))
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for chunk in rules_vec.chunks(cols) {
                                ui.horizontal_top(|ui| {
                                    ui.spacing_mut().item_spacing.x = Self::GAP;
                                    for (exe, allowed) in chunk {
                                        ui.allocate_ui_with_layout(
                                            egui::vec2(cell_w, 26.0),
                                            egui::Layout::left_to_right(egui::Align::Center),
                                            |ui| {
                                                ui.allocate_ui_with_layout(
                                                    egui::vec2((cell_w - 196.0).max(80.0), 26.0),
                                                    egui::Layout::left_to_right(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        ui.add(
                                                            egui::Label::new(exe.as_str())
                                                                .truncate(),
                                                        )
                                                        .on_hover_text(exe.as_str());
                                                    },
                                                );
                                                let mut value = **allowed;
                                                if ui
                                                    .checkbox(&mut value, "koreksi aktif")
                                                    .changed()
                                                {
                                                    self.shared
                                                        .settings
                                                        .lock()
                                                        .unwrap()
                                                        .app_rules
                                                        .insert((*exe).clone(), value);
                                                    self.save_settings();
                                                    self.shared.log(&format!(
                                                        "Aturan aplikasi: {exe} koreksi {}",
                                                        if value { "aktif" } else { "mati" }
                                                    ));
                                                }
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        if ui.small_button("Reset").clicked() {
                                                            // Reset = kembali ke default bawaan.
                                                            let mut s = self
                                                                .shared
                                                                .settings
                                                                .lock()
                                                                .unwrap();
                                                            if DEFAULT_OFF_APPS
                                                                .contains(&exe.as_str())
                                                            {
                                                                s.app_rules
                                                                    .insert((*exe).clone(), false);
                                                            } else {
                                                                s.app_rules.remove(*exe);
                                                            }
                                                            drop(s);
                                                            self.save_settings();
                                                        }
                                                    },
                                                );
                                            },
                                        );
                                    }
                                });
                                ui.add_space(4.0);
                            }
                        });
                });
            if resp.header_response.clicked() {
                expanded = !expanded;
                self.shared.settings.lock().unwrap().apps_expanded = expanded;
                self.save_settings();
            }
        });
    }

    fn add_app_rule(&mut self, allowed: bool) {
        let exe = self.new_app.trim().to_lowercase();
        if exe.is_empty() {
            return;
        }
        self.shared
            .settings
            .lock()
            .unwrap()
            .app_rules
            .insert(exe.clone(), allowed);
        self.save_settings();
        self.shared.log(&format!(
            "Aturan aplikasi: {exe} koreksi {}",
            if allowed { "aktif" } else { "mati" }
        ));
        self.new_app.clear();
    }

    fn log_tab(&mut self, ui: &mut egui::Ui, avail_h: f32) {
        let avail = ui.available_width();
        // Kartu + area log mengisi tinggi penuh jendela (3.1.1),
        // termasuk saat isi log dilipat: latar kartu tetap penuh,
        // header lipat di atas.
        let log_h = (avail_h - 142.0).max(200.0);
        Self::card(ui, avail, Some(avail_h.max(300.0)), |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Log diagnostik").strong());
                let mut log_enabled = self.shared.settings.lock().unwrap().log_enabled;
                if ui.checkbox(&mut log_enabled, "Aktif").changed() {
                    self.shared.settings.lock().unwrap().log_enabled = log_enabled;
                    self.save_settings();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Bersihkan").clicked() {
                        self.shared.clear_log();
                    }
                    if ui.button("Salin log").clicked() {
                        let text = self.shared.log_lines().join("\n");
                        #[cfg(windows)]
                        {
                            if !crate::win::copy_to_clipboard(&text) {
                                ui.ctx().copy_text(text);
                            }
                        }
                        #[cfg(not(windows))]
                        ui.ctx().copy_text(text);
                    }
                });
            });
            let lines = self.shared.log_lines();
            let mut expanded = self.shared.settings.lock().unwrap().log_expanded;
            let header = format!("Isi log ({} baris)", lines.len());
            let resp = egui::CollapsingHeader::new(header)
                .open(Some(expanded))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("main-log-scroll")
                        .max_height(log_h)
                        .stick_to_bottom(true)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            if lines.is_empty() {
                                ui.label(egui::RichText::new("Log kosong.").color(theme::TEXT_DIM));
                            }
                            for line in &lines {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(line)
                                            .monospace()
                                            .size(12.0)
                                            .color(theme::TEXT_DIM),
                                    )
                                    .selectable(true),
                                );
                            }
                        });
                });
            if resp.header_response.clicked() {
                expanded = !expanded;
                self.shared.settings.lock().unwrap().log_expanded = expanded;
                self.save_settings();
            }
        });
    }
}

impl eframe::App for YukiTypeApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_update_events();
        let ctx = ui.ctx().clone();
        // Log/status live tanpa membakar CPU.
        ctx.request_repaint_after(std::time::Duration::from_millis(500));
        #[cfg(windows)]
        if let Some(tray) = &self.tray {
            tray.sync(self.shared.is_enabled());
            crate::win::install_close_to_tray();
        }
        if ctx.input(|i| i.viewport().close_requested()) {
            if self.shared.quit.load(Ordering::Relaxed) {
                self.save_settings();
            } else {
                // Tombol X menyembunyikan ke tray, bukan keluar.
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
            }
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(16.0))
            .show(ui, |ui| {
                self.header(ui);
                ui.add_space(10.0);
                let tab = self.shared.settings.lock().unwrap().tab.min(3);
                // Tinggi area konten di bawah header+tab: tiap tab
                // membaginya supaya layout mengisi tinggi penuh
                // jendela (3.1.1); jendela pendek tetap scroll.
                let content_h = ui.available_height();
                egui::ScrollArea::vertical()
                    .id_salt("tab-scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| match tab {
                        0 => self.status_tab(ui, content_h),
                        1 => self.personal_tab(ui, content_h),
                        2 => self.apps_tab(ui, content_h),
                        _ => self.log_tab(ui, content_h),
                    });
            });
    }
}
