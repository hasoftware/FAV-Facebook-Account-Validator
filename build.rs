use std::env;
use std::fs;
use std::path::Path;
use std::io::Cursor;

fn main() {
    // Only embed icon on Windows
    if env::var("CARGO_CFG_TARGET_OS").unwrap_or_default() != "windows" {
        return;
    }

    let out_dir = env::var("OUT_DIR").unwrap();
    let ico_path = Path::new(&out_dir).join("app_icon.ico");

    // Load favicon.jpeg and convert to ICO with rounded corners
    let jpeg_bytes = include_bytes!("src/img/favicon.jpeg");
    let img = image::load_from_memory(jpeg_bytes).expect("Failed to load favicon.jpeg");
    let img = img.to_rgba8();

    // Create multiple icon sizes
    let sizes: &[u32] = &[256, 64, 48, 32, 16];
    let mut ico_entries: Vec<(u32, Vec<u8>)> = Vec::new();

    for &size in sizes {
        let resized = image::imageops::resize(&img, size, size, image::imageops::FilterType::Lanczos3);
        let mut rounded = resized.clone();

        // Apply rounded corners (radius = 20% of size)
        let radius = (size as f32 * 0.20) as f32;
        for y in 0..size {
            for x in 0..size {
                let px = rounded.get_pixel_mut(x, y);

                // Check if pixel is in a corner region that should be transparent
                let corners = [
                    (0.0_f32, 0.0_f32),          // top-left
                    (size as f32, 0.0),           // top-right  
                    (0.0, size as f32),           // bottom-left
                    (size as f32, size as f32),   // bottom-right
                ];

                let fx = x as f32 + 0.5;
                let fy = y as f32 + 0.5;

                for &(cx, cy) in &corners {
                    let dx = (fx - cx).abs();
                    let dy = (fy - cy).abs();

                    // Only process pixels in the corner square region
                    if dx < radius && dy < radius {
                        // Distance from the rounded corner center
                        let corner_cx = if cx == 0.0 { radius } else { size as f32 - radius };
                        let corner_cy = if cy == 0.0 { radius } else { size as f32 - radius };

                        let dist = ((fx - corner_cx).powi(2) + (fy - corner_cy).powi(2)).sqrt();

                        if dist > radius {
                            // Outside the rounded corner — make transparent
                            px[3] = 0;
                        } else if dist > radius - 1.5 {
                            // Anti-alias edge
                            let alpha = ((radius - dist) / 1.5 * 255.0).min(255.0).max(0.0) as u8;
                            px[3] = alpha.min(px[3]);
                        }
                    }
                }
            }
        }

        // Encode as PNG
        let mut png_bytes: Vec<u8> = Vec::new();
        {
            let mut cursor = Cursor::new(&mut png_bytes);
            rounded.write_to(&mut cursor, image::ImageFormat::Png).expect("Failed to encode PNG");
        }

        ico_entries.push((size, png_bytes));
    }

    // Write ICO file manually (ICO format with PNG entries)
    let num_images = ico_entries.len() as u16;
    let mut ico_data: Vec<u8> = Vec::new();

    // ICO Header (6 bytes)
    ico_data.extend_from_slice(&0u16.to_le_bytes());  // Reserved
    ico_data.extend_from_slice(&1u16.to_le_bytes());  // Type: 1 = ICO
    ico_data.extend_from_slice(&num_images.to_le_bytes()); // Number of images

    // Calculate data offset (header=6 + entries=16*N)
    let data_start = 6 + 16 * ico_entries.len();
    let mut current_offset = data_start;

    // Directory entries (16 bytes each)
    for (size, png_data) in &ico_entries {
        let w = if *size >= 256 { 0u8 } else { *size as u8 };
        let h = w;
        ico_data.push(w);           // Width (0 = 256)
        ico_data.push(h);           // Height (0 = 256)
        ico_data.push(0);           // Color palette
        ico_data.push(0);           // Reserved
        ico_data.extend_from_slice(&1u16.to_le_bytes());  // Color planes
        ico_data.extend_from_slice(&32u16.to_le_bytes()); // Bits per pixel
        ico_data.extend_from_slice(&(png_data.len() as u32).to_le_bytes()); // Size
        ico_data.extend_from_slice(&(current_offset as u32).to_le_bytes()); // Offset
        current_offset += png_data.len();
    }

    // Image data
    for (_, png_data) in &ico_entries {
        ico_data.extend_from_slice(png_data);
    }

    fs::write(&ico_path, &ico_data).expect("Failed to write ICO file");

    // Use winresource to embed the icon into the .exe
    let mut res = winresource::WindowsResource::new();
    res.set_icon(ico_path.to_str().unwrap());
    res.compile().expect("Failed to compile Windows resources");

    // Also copy ICO to src/img for the window icon
    let app_ico = Path::new("src/img/app_icon.ico");
    fs::copy(&ico_path, app_ico).ok();
}
