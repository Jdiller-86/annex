//! One original mark for the window, desktop app bundles and HUD.
use std::{fs, io, path::Path};

pub const STROKES: [(f32, f32, f32, f32); 3] =
    [(0., 24., 11., 0.), (11., 0., 22., 24.), (9., 17., 22., 17.)];

pub fn rgba(n: u32) -> Vec<u8> {
    let mut image = Vec::with_capacity((n * n * 4) as usize);
    let step = 40. / n as f32;
    let coverage = |d: f32| (0.5 - d / step).clamp(0., 1.);
    for j in 0..n {
        for i in 0..n {
            let x = (i as f32 + 0.5) * step - 20.;
            let y = (j as f32 + 0.5) * step - 20.;
            let mask = (x.abs() - 11.).max(0.).hypot((y.abs() - 11.).max(0.)) - 8.5;
            let mut distance = 100_f32;
            for (a, b, c, d) in STROKES {
                let (u, v) = (c - a, d - b);
                let (px, py) = (x + 11. - a, y + 12. - b);
                let t = ((px * u + py * v) / (u * u + v * v)).clamp(0., 1.);
                distance = distance.min((px - t * u).hypot(py - t * v));
            }
            let ink = coverage(distance - 1.88);
            for (base, accent) in [(15., 106.), (28., 229.), (39., 189.)] {
                image.push((base + (accent - base) * ink).round() as u8);
            }
            image.push((coverage(mask) * 255.).round() as u8);
        }
    }
    image
}

fn encoded(size: u32) -> io::Result<Vec<u8>> {
    let mut image = Vec::new();
    let mut png = png::Encoder::new(&mut image, size, size);
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()?.write_image_data(&rgba(size))?;
    Ok(image)
}

/// Each platform container carries only lossless, native-resolution samples.
pub fn export(folder: &Path) -> io::Result<()> {
    fs::create_dir_all(folder)?;
    let mut entries = Vec::new();
    for size in [16u32, 32, 48, 64, 128, 256] {
        entries.push((size, encoded(size)?));
    }
    let mut ico = vec![0, 0, 1, 0, entries.len() as u8, 0];
    let mut offset = 6 + 16 * entries.len() as u32;
    for (size, bytes) in &entries {
        let side = *size as u8;
        ico.extend([side, side, 0, 0, 1, 0, 32, 0]);
        ico.extend((bytes.len() as u32).to_le_bytes());
        ico.extend(offset.to_le_bytes());
        offset += bytes.len() as u32;
    }
    for (_, bytes) in entries {
        ico.extend(bytes);
    }
    fs::write(folder.join("Annex.ico"), ico)?;
    let mut mac = b"icns\0\0\0\0".to_vec();
    for (key, size) in [
        (b"icp4", 16),
        (b"icp5", 32),
        (b"icp6", 64),
        (b"ic07", 128),
        (b"ic08", 256),
        (b"ic09", 512),
        (b"ic10", 1024),
    ] {
        let bytes = encoded(size)?;
        if size == 512 {
            fs::write(folder.join("Annex.png"), &bytes)?;
        }
        mac.extend(key);
        mac.extend((bytes.len() as u32 + 8).to_be_bytes());
        mac.extend(bytes);
    }
    let len = mac.len() as u32;
    mac[4..8].copy_from_slice(&len.to_be_bytes());
    fs::write(folder.join("Annex.icns"), mac)
}
