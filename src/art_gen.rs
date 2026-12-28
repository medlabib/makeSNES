//! 16-bit SNES sprite normalization, Bayer 4x4 dithering, chroma stripping, and preview renderer.
use crate::palette::{bgr555_to_rgb, extract_palette_15, nearest_palette_index};
use crate::png_import::RgbaImage;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

const BAYER_4X4: [[i16; 4]; 4] = [
    [-8, 0, -6, 2],
    [4, -4, 6, -2],
    [-5, 3, -7, 1],
    [7, -1, 5, -3],
];

/// Audit metrics for a normalized sprite sheet.
#[derive(Debug, Clone)]
pub struct SpriteAudit {
    pub width: u32,
    pub height: u32,
    pub frames: usize,
    pub unique_colors: usize,
    pub transparent_pct: u8,
    pub warnings: Vec<String>,
}

/// Strip border-connected uniform background pixels to alpha = 0 when `enabled`.
pub fn strip_chroma_bg(img: &mut RgbaImage) {
    if img.width == 0 || img.height == 0 {
        return;
    }
    let bg = img.pixel(0, 0);
    let w = img.width as usize;
    let h = img.height as usize;
    let mut visited = vec![false; w * h];
    let mut stack = vec![(0usize, 0usize), (w - 1, 0), (0, h - 1), (w - 1, h - 1)];
    while let Some((x, y)) = stack.pop() {
        let i = y * w + x;
        if visited[i] {
            continue;
        }
        visited[i] = true;
        let p = &mut img.rgba[i * 4..i * 4 + 4];
        let dr = (p[0] as i16 - bg[0] as i16).abs();
        let dg = (p[1] as i16 - bg[1] as i16).abs();
        let db = (p[2] as i16 - bg[2] as i16).abs();
        if p[3] > 0 && dr <= 12 && dg <= 12 && db <= 12 {
            p[3] = 0;
            if x > 0 {
                stack.push((x - 1, y));
            }
            if x + 1 < w {
                stack.push((x + 1, y));
            }
            if y > 0 {
                stack.push((x, y - 1));
            }
            if y + 1 < h {
                stack.push((x, y + 1));
            }
        }
    }
}

/// Quantize an RGBA image to a 15-color 4bpp SNES palette with optional Bayer 4x4 dithering.
pub fn quantize_4bpp(img: &RgbaImage, palette_override: Option<&[u16]>, dither: bool) -> (Vec<u8>, [u16; 16]) {
    let mut opaque_rgb = Vec::new();
    for chunk in img.rgba.as_chunks::<4>().0 {
        if chunk[3] >= 128 {
            opaque_rgb.push([chunk[0], chunk[1], chunk[2]]);
        }
    }
    let pal = if let Some(ov) = palette_override {
        let mut p = [0u16; 16];
        for (i, &c) in ov.iter().take(16).enumerate() {
            p[i] = c & 0x7FFF;
        }
        p
    } else {
        extract_palette_15(&opaque_rgb)
    };

    let w = img.width as usize;
    let h = img.height as usize;
    let mut out = vec![0u8; w * h];
    for y in 0..h {
        for x in 0..w {
            let p = &img.rgba[(y * w + x) * 4..(y * w + x) * 4 + 4];
            if p[3] < 128 {
                out[y * w + x] = 0;
                continue;
            }
            let d = if dither { BAYER_4X4[y & 3][x & 3] * 2 } else { 0 };
            let r = (p[0] as i16 + d).clamp(0, 255) as u8;
            let g = (p[1] as i16 + d).clamp(0, 255) as u8;
            let b = (p[2] as i16 + d).clamp(0, 255) as u8;
            out[y * w + x] = nearest_palette_index([r, g, b], &pal);
        }
    }
    (out, pal)
}

/// Nearest-neighbor resize of an indexed pixel buffer into `tw x th` with anchor alignment.
pub fn normalize_frame(src: &RgbaImage, tw: u32, th: u32, anchor_bottom: bool) -> RgbaImage {
    let mut out = vec![0u8; (tw * th * 4) as usize];
    let sw = src.width.max(1);
    let sh = src.height.max(1);
    let scale_x = (tw as f64) / (sw as f64);
    let scale_y = (th as f64) / (sh as f64);
    let scale = scale_x.min(scale_y);
    let dw = ((sw as f64 * scale).round() as u32).clamp(1, tw);
    let dh = ((sh as f64 * scale).round() as u32).clamp(1, th);
    let ox = (tw - dw) / 2;
    let oy = if anchor_bottom { th - dh } else { (th - dh) / 2 };

    for y in 0..dh {
        let sy = ((y as u64 * sh as u64) / dh as u64) as u32;
        for x in 0..dw {
            let sx = ((x as u64 * sw as u64) / dw as u64) as u32;
            let sp = src.pixel(sx, sy);
            let di = (((oy + y) * tw + (ox + x)) * 4) as usize;
            out[di..di + 4].copy_from_slice(&sp);
        }
    }
    RgbaImage { width: tw, height: th, rgba: out }
}

/// Audit a sprite image against SNES 4bpp 15-color and frame limits.
pub fn audit_sprite(img: &RgbaImage, frames: usize) -> SpriteAudit {
    use std::collections::BTreeSet;
    let mut colors = BTreeSet::new();
    let mut trans = 0usize;
    let total = (img.width * img.height).max(1) as usize;
    for p in img.rgba.as_chunks::<4>().0 {
        if p[3] < 128 {
            trans += 1;
        } else {
            colors.insert((p[0] >> 3, p[1] >> 3, p[2] >> 3));
        }
    }
    let mut warnings = Vec::new();
    if colors.len() > 15 {
        warnings.push(format!("{} distinct RGB555 colors exceeds 15-color 4bpp palette", colors.len()));
    }
    if frames > 1 && !img.width.is_multiple_of(frames as u32) {
        warnings.push(format!("width {} is not divisible by {frames} frames", img.width));
    }
    SpriteAudit {
        width: img.width,
        height: img.height,
        frames,
        unique_colors: colors.len(),
        transparent_pct: ((trans * 100) / total) as u8,
        warnings,
    }
}

/// Write a scaled checkerboard preview PNG for an indexed 4bpp image.
pub fn write_preview_png(
    path: &Path,
    width: u32,
    height: u32,
    indexed: &[u8],
    palette: &[u16; 16],
    scale: u32,
) -> Result<(), String> {
    crate::ensure_parent(path)?;
    let s = scale.clamp(1, 16);
    let ow = width * s;
    let oh = height * s;
    let mut rgba = vec![0u8; (ow * oh * 4) as usize];
    for y in 0..oh {
        let sy = (y / s) as usize;
        for x in 0..ow {
            let sx = (x / s) as usize;
            let idx = indexed[sy * width as usize + sx];
            let di = ((y * ow + x) * 4) as usize;
            if idx == 0 {
                let c = if ((x / s) + (y / s)) & 1 == 0 { 200 } else { 160 };
                rgba[di..di + 4].copy_from_slice(&[c, c, c, 255]);
            } else {
                let [r, g, b] = bgr555_to_rgb(palette[idx as usize & 15]);
                rgba[di..di + 4].copy_from_slice(&[r, g, b, 255]);
            }
        }
    }
    let file = File::create(path).map_err(crate::io_err)?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), ow, oh);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(crate::err_str)?;
    writer.write_image_data(&rgba).map_err(crate::err_str)?;
    Ok(())
}
