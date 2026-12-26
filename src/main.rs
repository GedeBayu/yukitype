// Tanpa jendela konsol di build release Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;

fn window_icon() -> Option<egui::IconData> {
    let img = image::load_from_memory(include_bytes!("../assets/yukitype.png"))
        .ok()?
        .resize(64, 64, image::imageops::FilterType::Lanczos3)
        .to_rgba8();
    Some(egui::IconData {
        rgba: img.clone().into_raw(),
        width: img.width(),
        height: img.height(),
    })
}

fn main() -> eframe::Result<()> {
    // Start dari autostart Windows (--minimized): langsung ke tray,
    // jendela tidak ditampilkan. Buka manual tetap menampilkan jendela.
    let minimized = yukitype::autostart::wants_minimized(std::env::args());
    let after_update = yukitype::single_instance::wants_after_update(std::env::args());
    // Satu instance saja: peluncuran kedua menampilkan jendela
    // instance yang berjalan (atau keluar diam dari autostart) dan
    // tidak memasang hook kedua. Penjaga dipegang sampai proses
    // keluar; instance hasil update menunggu proses lama keluar.
    let Some(_instance_guard) = yukitype::single_instance::acquire(minimized, after_update) else {
        return Ok(());
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("YukiType")
        .with_inner_size([860.0, 620.0])
        .with_min_inner_size([680.0, 480.0])
        .with_visible(!minimized);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "YukiType",
        options,
        Box::new(|cc| Ok(Box::new(yukitype::app::YukiTypeApp::new(cc)))),
    )
}
