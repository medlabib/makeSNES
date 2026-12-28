//! Bounded PNG decoder and SNES asset directory importer (4bpp sprites, bosses, tilesheets).
use crate::art_gen::{normalize_frame, quantize_4bpp};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

pub const MAX_PNG_DIM: u32 = 2048;

#[derive(Clone, Debug)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl RgbaImage {
    pub fn pixel(&self, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * self.width + x) * 4) as usize;
        [self.rgba[i], self.rgba[i + 1], self.rgba[i + 2], self.rgba[i + 3]]
    }
}

/// Optional PNG-imported 4bpp asset overrides loaded from `--assets <file|dir>`.
#[derive(Default, Clone)]
pub struct AssetOverrides {
    pub player: Vec<[u8; 256]>,
    pub player_palette: Option<[u16; 16]>,
    pub enemy: Vec<[u8; 256]>,
    pub flyer: Vec<[u8; 256]>,
    pub boss: Option<[u8; 1024]>,
    pub item: Option<[u8; 256]>,
    pub tiles: Vec<Option<[u8; 256]>>,
    pub parallax: Option<(Vec<u8>, Vec<u8>)>,
}

/// Decode a PNG safely with bounded dimensions (`<= 2048x2048`), expanding to 8-bit RGBA.
pub fn load_png(path: &Path) -> Result<RgbaImage, String> {
    let file = File::open(path).map_err(crate::io_err)?;
    let mut decoder = png::Decoder::new(BufReader::new(file));
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().map_err(crate::err_str)?;
    let info = reader.info();
    if info.width == 0 || info.height == 0 || info.width > MAX_PNG_DIM || info.height > MAX_PNG_DIM {
        return Err(format!(
            "PNG {} dimensions {}x{} out of bounds (1..={MAX_PNG_DIM})",
            path.display(),
            info.width,
            info.height
        ));
    }
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let out = reader.next_frame(&mut buf).map_err(crate::err_str)?;
    let data = &buf[..out.buffer_size()];
    let count = (out.width * out.height) as usize;
    let mut rgba = Vec::with_capacity(count * 4);
    match out.color_type {
        png::ColorType::Rgba => rgba.extend_from_slice(data),
        png::ColorType::Rgb => {
            for p in data.as_chunks::<3>().0 {
                rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
            }
        }
        png::ColorType::GrayscaleAlpha => {
            for p in data.as_chunks::<2>().0 {
                rgba.extend_from_slice(&[p[0], p[0], p[0], p[1]]);
            }
        }
        _ => {
            for &g in data {
                rgba.extend_from_slice(&[g, g, g, 255]);
            }
        }
    }
    Ok(RgbaImage { width: out.width, height: out.height, rgba })
}

fn slice_frames_16(img: &RgbaImage, max_frames: usize) -> (Vec<[u8; 256]>, [u16; 16]) {
    let (idx, pal) = quantize_4bpp(img, None, false);
    let fw = img.width.min(img.height).max(1);
    let n = (img.width / fw).max(1).min(max_frames as u32) as usize;
    let mut frames = Vec::with_capacity(n);
    for f in 0..n {
        let mut sub_rgba = vec![0u8; (fw * img.height * 4) as usize];
        for y in 0..img.height {
            for x in 0..fw {
                let sx = f as u32 * fw + x;
                let si = ((y * img.width + sx) * 4) as usize;
                let di = ((y * fw + x) * 4) as usize;
                sub_rgba[di..di + 4].copy_from_slice(&img.rgba[si..si + 4]);
            }
        }
        let sub = RgbaImage { width: fw, height: img.height, rgba: sub_rgba };
        let norm = normalize_frame(&sub, 16, 16, true);
        let (fidx, _) = quantize_4bpp(&norm, Some(&pal), false);
        let mut arr = [0u8; 256];
        arr.copy_from_slice(&fidx[..256]);
        frames.push(arr);
    }
    let _ = idx;
    (frames, pal)
}

/// Load asset overrides from a single player PNG file or a directory containing named PNGs.
pub fn load_overrides(path: &Path) -> Result<AssetOverrides, String> {
    let mut ov = AssetOverrides::default();
    if path.is_file() {
        let img = load_png(path)?;
        let (frames, pal) = slice_frames_16(&img, 3);
        ov.player = frames;
        ov.player_palette = Some(pal);
        return Ok(ov);
    }
    if !path.is_dir() {
        return Err(format!("assets path '{}' does not exist", path.display()));
    }
    let player_p = path.join("player.png");
    if player_p.is_file() {
        let img = load_png(&player_p)?;
        let (frames, pal) = slice_frames_16(&img, 3);
        ov.player = frames;
        ov.player_palette = Some(pal);
    }
    let enemy_p = path.join("enemy.png");
    if enemy_p.is_file() {
        let (frames, _) = slice_frames_16(&load_png(&enemy_p)?, 3);
        ov.enemy = frames;
    }
    let flyer_p = path.join("flyer.png");
    if flyer_p.is_file() {
        let (frames, _) = slice_frames_16(&load_png(&flyer_p)?, 3);
        ov.flyer = frames;
    }
    let item_p = path.join("item.png");
    if item_p.is_file() {
        let (frames, _) = slice_frames_16(&load_png(&item_p)?, 1);
        ov.item = frames.into_iter().next();
    }
    let boss_p = path.join("boss.png");
    if boss_p.is_file() {
        let norm = normalize_frame(&load_png(&boss_p)?, 32, 32, false);
        let (idx, _) = quantize_4bpp(&norm, None, false);
        let mut arr = [0u8; 1024];
        arr.copy_from_slice(&idx[..1024]);
        ov.boss = Some(arr);
    }
    let tiles_p = path.join("tiles.png");
    if tiles_p.is_file() {
        let img = load_png(&tiles_p)?;
        if img.height < 16 || img.width < 16 {
            return Err("tiles.png must be at least 16x16 pixels".into());
        }
        let cols = (img.width / 16) as usize;
        let (idx, _) = quantize_4bpp(&img, None, false);
        for c in 0..cols.min(crate::art::MT_COUNT) {
            let mut slot = [0u8; 256];
            let mut any = false;
            for y in 0..16usize {
                for x in 0..16usize {
                    let v = idx[y * img.width as usize + c * 16 + x];
                    if v != 0 {
                        any = true;
                    }
                    slot[y * 16 + x] = v;
                }
            }
            ov.tiles.push(if any { Some(slot) } else { None });
        }
    }
    Ok(ov)
}
