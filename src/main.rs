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
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("YukiType")
        .with_inner_size([860.0, 620.0])
        .with_min_inner_size([680.0, 480.0]);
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
