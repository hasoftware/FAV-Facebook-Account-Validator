#![windows_subsystem = "windows"]

mod api;
mod app;
mod config;
mod http;
mod i18n;
mod models;
mod theme;
mod utils;
mod worker;

use eframe::egui;

use app::IavApp;

/// Load the embedded ICO icon, scale to fit, and pad to a square.
fn load_app_icon() -> Option<egui::IconData> {
    let ico_bytes = include_bytes!("img/hasoftware.ico");
    let img = image::load_from_memory(ico_bytes).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();

    let target: u32 = 64;
    let scale = target as f32 / w as f32;
    let new_w = target;
    let new_h = (h as f32 * scale) as u32;
    let resized = image::imageops::resize(&rgba, new_w, new_h, image::imageops::FilterType::Lanczos3);

    let mut square = image::RgbaImage::new(target, target);
    let oy = (target.saturating_sub(new_h)) / 2;
    for y in 0..new_h {
        for x in 0..new_w {
            square.put_pixel(x, y + oy, *resized.get_pixel(x, y));
        }
    }

    Some(egui::IconData {
        rgba: square.into_raw(),
        width: target,
        height: target,
    })
}

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([850.0, 720.0])
        .with_min_inner_size([720.0, 540.0])
        .with_resizable(false)
        .with_title(format!("IAV - Instagram Account Validator v{}", env!("CARGO_PKG_VERSION")))
        .with_decorations(false)
        .with_transparent(true); // Custom title bar

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "IAV - Instagram Account Validator v1.0",
        options,
        Box::new(|cc| Ok(Box::new(IavApp::new(cc)))),
    )
}
