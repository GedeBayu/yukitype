//! Antarmuka YukiType: tema Yukino Glass, layout ringkas, empat tab
//! (Status, Kamus Pribadi, Aplikasi, Log). Tanpa nomor versi dan tanpa
//! sebutan teknologi di UI. Daftar/log panjang bisa dilipat, tertutup
//! secara default, dan state-nya diingat.

use crate::dict_fetch;
use crate::settings::{Settings, DEFAULT_OFF_APPS};
use crate::state::{DictStatus, PasswordState, Shared};
use crate::theme;
use eframe::egui;
use std::sync::atomic::Ordering;
use std::sync::Arc;

const TABS: [&str; 4] = ["Status", "Kamus Pribadi", "Aplikasi", "Log"];

pub struct YukiTypeApp {
    shared: Arc<Shared>,
    new_personal: String,
    new_app: String,
    #[cfg(windows)]
    tray: Option<crate::win::Tray>,
}

impl YukiTypeApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);
        let settings = Settings::load();
        let shared = Arc::new(Shared::new(settings));
        shared.log("YukiType dimulai");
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
        Self {
            shared,
            new_personal: String::new(),
            new_app: String::new(),
            #[cfg(windows)]
            tray,
        }
    }

    fn save_settings(&self) {
        self.shared.settings.lock().unwrap().save();
    }

    /// Kartu kaca dengan isi vertikal dan lebar terkunci supaya grid
    /// dua kolom tidak meluber keluar jendela.
    fn card(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
        theme::glass_card().show(ui, |ui| {
            ui.vertical(|ui| {
                ui.set_width(width);
                add(ui);
            });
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

    fn status_tab(&mut self, ui: &mut egui::Ui) {
        let on = self.shared.is_enabled();
        let dict = self.shared.dict_status.lock().unwrap().clone();
        let fg = self.shared.foreground.lock().unwrap().clone();
        let hook = self.shared.hook_status.lock().unwrap().clone();
        let count = self.shared.corrections_count.load(Ordering::Relaxed);
        let last = self.shared.last_correction.lock().unwrap().clone();

        let col_w = ((ui.available_width() - 8.0) / 2.0 - 34.0).max(230.0);
        egui::Grid::new("status-grid")
            .num_columns(2)
            .spacing([8.0, 8.0])
            .show(ui, |ui| {
                Self::card(ui, col_w, |ui| {
                    ui.label(egui::RichText::new("Status koreksi").strong());
                    ui.label(
                        egui::RichText::new(if on { "AKTIF" } else { "MATI" })
                            .size(26.0)
                            .strong()
                            .color(if on { theme::ACCENT } else { theme::WARN }),
                    );
                    ui.label(format!("Koreksi sesi ini: {count}"));
                    ui.label(format!(
                        "Terakhir: {}",
                        last.as_deref().unwrap_or("belum ada")
                    ));
                    ui.label(
                        egui::RichText::new(
                            "Backspace tepat setelah koreksi mengembalikan kata asli.",
                        )
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                    );
                });
                Self::card(ui, col_w, |ui| {
                    ui.label(egui::RichText::new("Kamus").strong());
                    ui.label(dict.describe());
                    if matches!(dict, DictStatus::Fallback { .. })
                        && ui.button("Coba unduh lagi").clicked()
                    {
                        dict_fetch::spawn_load(self.shared.clone(), true);
                    }
                    ui.label(
                        egui::RichText::new(
                            "Kamus lengkap diunduh sekali saat pertama jalan, lalu \
                             tersimpan di laptop ini beserta lisensinya. Koreksi \
                             sendiri selalu offline.",
                        )
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                    );
                });
                ui.end_row();
                Self::card(ui, col_w, |ui| {
                    ui.label(egui::RichText::new("Aplikasi depan").strong());
                    ui.label(if fg.exe.is_empty() {
                        "—".to_string()
                    } else {
                        fg.exe.clone()
                    });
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
                            PasswordState::Undetermined => {
                                "Status kolom password tidak bisa dipastikan"
                            }
                            PasswordState::Unknown => "Kolom password: belum diperiksa",
                        })
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                    );
                });
                Self::card(ui, col_w, |ui| {
                    ui.label(egui::RichText::new("Pemantauan").strong());
                    ui.label(hook);
                    let mut log_enabled = self.shared.settings.lock().unwrap().log_enabled;
                    if ui
                        .checkbox(&mut log_enabled, "Catat log diagnostik")
                        .changed()
                    {
                        self.shared.settings.lock().unwrap().log_enabled = log_enabled;
                        self.save_settings();
                    }
                    ui.label(
                        egui::RichText::new(
                            "Log hanya mencatat kata yang dikoreksi, tidak pernah \
                             isi ketikanmu secara utuh.",
                        )
                        .size(12.0)
                        .color(theme::TEXT_DIM),
                    );
                });
                ui.end_row();
            });
        ui.add_space(8.0);
        let full_w = (ui.available_width() - 34.0).max(300.0);
        Self::card(ui, full_w, |ui| {
            ui.label(egui::RichText::new("Batas kemampuan, apa adanya").strong());
            ui.label(
                "Koreksi hanya untuk typo yang sangat yakin (satu kandidat). Kata slang, \
                 nama, dan kata yang sudah valid tidak diubah. Koreksi mati default di \
                 Valorant, terminal, aplikasi kredensial, AutoCAD, dan Revit. Bila status \
                 kolom password tidak bisa dipastikan, koreksi tetap jalan kecuali di \
                 aplikasi kredensial. Aplikasi yang berjalan sebagai administrator tidak \
                 bisa dikoreksi kecuali YukiType juga dijalankan sebagai administrator.",
            );
        });
    }

    fn personal_tab(&mut self, ui: &mut egui::Ui) {
        theme::glass_card().show(ui, |ui| {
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
                        .desired_width(280.0),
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
                    }
                    egui::ScrollArea::vertical()
                        .max_height(320.0)
                        .show(ui, |ui| {
                            egui::Grid::new("personal-grid")
                                .num_columns(2)
                                .spacing([12.0, 4.0])
                                .show(ui, |ui| {
                                    for word in &words {
                                        ui.label(word);
                                        if ui.small_button("Hapus").clicked() {
                                            self.shared
                                                .settings
                                                .lock()
                                                .unwrap()
                                                .remove_personal(word);
                                            self.save_settings();
                                            self.shared
                                                .log(&format!("Kamus pribadi: \"{word}\" dihapus"));
                                        }
                                        ui.end_row();
                                    }
                                });
                        });
                });
            if resp.header_response.clicked() {
                expanded = !expanded;
                self.shared.settings.lock().unwrap().personal_expanded = expanded;
                self.save_settings();
            }
        });
    }

    fn apps_tab(&mut self, ui: &mut egui::Ui) {
        theme::glass_card().show(ui, |ui| {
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
            ui.horizontal(|ui| {
                ui.add(
                    egui::TextEdit::singleline(&mut self.new_app)
                        .hint_text("nama berkas aplikasi, mis. discord.exe")
                        .desired_width(280.0),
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
                    egui::ScrollArea::vertical()
                        .max_height(360.0)
                        .show(ui, |ui| {
                            egui::Grid::new("apps-grid")
                                .num_columns(3)
                                .spacing([12.0, 4.0])
                                .show(ui, |ui| {
                                    for (exe, allowed) in &rules {
                                        ui.label(exe);
                                        let mut value = *allowed;
                                        if ui.checkbox(&mut value, "koreksi aktif").changed() {
                                            self.shared
                                                .settings
                                                .lock()
                                                .unwrap()
                                                .app_rules
                                                .insert(exe.clone(), value);
                                            self.save_settings();
                                            self.shared.log(&format!(
                                                "Aturan aplikasi: {exe} koreksi {}",
                                                if value { "aktif" } else { "mati" }
                                            ));
                                        }
                                        if ui.small_button("Reset").clicked() {
                                            // Reset = kembali ke default bawaan.
                                            let mut s = self.shared.settings.lock().unwrap();
                                            if DEFAULT_OFF_APPS.contains(&exe.as_str()) {
                                                s.app_rules.insert(exe.clone(), false);
                                            } else {
                                                s.app_rules.remove(exe);
                                            }
                                            drop(s);
                                            self.save_settings();
                                        }
                                        ui.end_row();
                                    }
                                });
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

    fn log_tab(&mut self, ui: &mut egui::Ui) {
        theme::glass_card().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Log diagnostik").strong());
                let mut log_enabled = self.shared.settings.lock().unwrap().log_enabled;
                if ui.checkbox(&mut log_enabled, "Aktif").changed() {
                    self.shared.settings.lock().unwrap().log_enabled = log_enabled;
                    self.save_settings();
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
                if ui.button("Bersihkan").clicked() {
                    self.shared.clear_log();
                }
            });
            let lines = self.shared.log_lines();
            let mut expanded = self.shared.settings.lock().unwrap().log_expanded;
            let header = format!("Isi log ({} baris)", lines.len());
            let resp = egui::CollapsingHeader::new(header)
                .open(Some(expanded))
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .max_height(420.0)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if lines.is_empty() {
                                ui.label(egui::RichText::new("Log kosong.").color(theme::TEXT_DIM));
                            }
                            for line in &lines {
                                ui.label(
                                    egui::RichText::new(line)
                                        .monospace()
                                        .size(12.0)
                                        .color(theme::TEXT_DIM),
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
            .frame(egui::Frame::new().fill(theme::BG).inner_margin(12.0))
            .show(ui, |ui| {
                self.header(ui);
                ui.add_space(8.0);
                let tab = self.shared.settings.lock().unwrap().tab.min(3);
                egui::ScrollArea::vertical().show(ui, |ui| match tab {
                    0 => self.status_tab(ui),
                    1 => self.personal_tab(ui),
                    2 => self.apps_tab(ui),
                    _ => self.log_tab(ui),
                });
            });
    }
}
