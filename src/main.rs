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

use app::FavApp;

/// Load the embedded favicon, scale to fit, apply rounded corners, and pad to a square.
fn load_app_icon() -> Option<egui::IconData> {
    let img_bytes = include_bytes!("img/favicon.jpeg");
    let img = image::load_from_memory(img_bytes).ok()?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();

    let target: u32 = 64;
    let scale = target as f32 / w.max(h) as f32;
    let new_w = (w as f32 * scale) as u32;
    let new_h = (h as f32 * scale) as u32;
    let resized = image::imageops::resize(&rgba, new_w, new_h, image::imageops::FilterType::Lanczos3);

    let mut square = image::RgbaImage::new(target, target);
    let ox = (target.saturating_sub(new_w)) / 2;
    let oy = (target.saturating_sub(new_h)) / 2;
    for y in 0..new_h {
        for x in 0..new_w {
            square.put_pixel(x + ox, y + oy, *resized.get_pixel(x, y));
        }
    }

    // Apply rounded corners
    let radius = target as f32 * 0.20;
    for y in 0..target {
        for x in 0..target {
            let px = square.get_pixel_mut(x, y);
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;
            let corners = [
                (0.0_f32, 0.0_f32), (target as f32, 0.0),
                (0.0, target as f32), (target as f32, target as f32),
            ];
            for &(cx, cy) in &corners {
                let dx = (fx - cx).abs();
                let dy = (fy - cy).abs();
                if dx < radius && dy < radius {
                    let ccx = if cx == 0.0 { radius } else { target as f32 - radius };
                    let ccy = if cy == 0.0 { radius } else { target as f32 - radius };
                    let dist = ((fx - ccx).powi(2) + (fy - ccy).powi(2)).sqrt();
                    if dist > radius {
                        px[3] = 0;
                    } else if dist > radius - 1.5 {
                        let alpha = ((radius - dist) / 1.5 * 255.0).min(255.0).max(0.0) as u8;
                        px[3] = alpha.min(px[3]);
                    }
                }
            }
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
        .with_inner_size([950.0, 720.0])
        .with_min_inner_size([800.0, 540.0])
        .with_resizable(false)
        .with_title(format!("FAV - Facebook Account Validator v{}", env!("CARGO_PKG_VERSION")))
        .with_decorations(false)
        .with_transparent(true);

    if let Some(icon) = load_app_icon() {
        viewport = viewport.with_icon(std::sync::Arc::new(icon));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "FAV - Facebook Account Validator v1.0",
        options,
        Box::new(|cc| Ok(Box::new(FavApp::new(cc)))),
    )
}
