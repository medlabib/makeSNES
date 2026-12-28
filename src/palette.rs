//! SNES 15-bit BGR555 palette math, OKLab perceptual quantization, and HDMA sky gradient builder.

/// Convert 8-bit RGB888 to SNES 15-bit BGR555 (`0BBBBBGG GGGRRRRR`, bit 15 always 0).
pub const fn rgb_to_bgr555(r: u8, g: u8, b: u8) -> u16 {
    let r5 = (r >> 3) as u16;
    let g5 = (g >> 3) as u16;
    let b5 = (b >> 3) as u16;
    (b5 << 10) | (g5 << 5) | r5
}

/// Convert SNES 15-bit BGR555 to RGB888 with full-range 5-to-8 bit expansion.
pub const fn bgr555_to_rgb(c: u16) -> [u8; 3] {
    let r5 = (c & 0x1F) as u8;
    let g5 = ((c >> 5) & 0x1F) as u8;
    let b5 = ((c >> 10) & 0x1F) as u8;
    [(r5 << 3) | (r5 >> 2), (g5 << 3) | (g5 >> 2), (b5 << 3) | (b5 >> 2)]
}

/// Check whether a 16-bit CGRAM entry is valid (bit 15 cleared).
pub const fn is_legal_bgr555(c: u16) -> bool {
    (c & 0x8000) == 0
}

/// Linearize an 8-bit sRGB channel in `0..=255` to `[0.0, 1.0]`.
fn srgb_to_linear(v: u8) -> f64 {
    let s = (v as f64) / 255.0;
    if s <= 0.04045 {
        s / 12.92
    } else {
        ((s + 0.055) / 1.055).powf(2.4)
    }
}

/// Convert an sRGB triplet to perceptual OKLab `(L, a, b)`.
pub fn rgb_to_oklab(rgb: [u8; 3]) -> [f64; 3] {
    let r = srgb_to_linear(rgb[0]);
    let g = srgb_to_linear(rgb[1]);
    let b = srgb_to_linear(rgb[2]);

    let l = 0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b;
    let m = 0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b;
    let s = 0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b;

    let l_ = l.cbrt();
    let m_ = m.cbrt();
    let s_ = s.cbrt();

    [
        0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
        1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
        0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
    ]
}

/// Squared perceptual distance in OKLab space.
pub fn oklab_dist2(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dl = a[0] - b[0];
    let da = a[1] - b[1];
    let db = a[2] - b[2];
    dl * dl + da * da + db * db
}

/// Perceptual relative luminance (0.0..=1.0) of a BGR555 color.
pub fn bgr555_luma(c: u16) -> f64 {
    let [r, g, b] = bgr555_to_rgb(c);
    0.2126 * srgb_to_linear(r) + 0.7152 * srgb_to_linear(g) + 0.0722 * srgb_to_linear(b)
}

/// WCAG contrast ratio between two BGR555 colors.
pub fn contrast_ratio(c1: u16, c2: u16) -> f64 {
    let l1 = bgr555_luma(c1);
    let l2 = bgr555_luma(c2);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

/// Find the closest palette index (1..=len-1, skipping transparent slot 0) in OKLab space.
pub fn nearest_palette_index(rgb: [u8; 3], palette: &[u16]) -> u8 {
    let target = rgb_to_oklab(rgb);
    let mut best_idx = 1usize;
    let mut best_dist = f64::INFINITY;
    for (i, &c) in palette.iter().enumerate().skip(1) {
        let d = oklab_dist2(target, rgb_to_oklab(bgr555_to_rgb(c)));
        if d < best_dist {
            best_dist = d;
            best_idx = i;
        }
    }
    best_idx as u8
}

/// Extract up to `n` quantized BGR555 colors using deterministic frequency + OKLab farthest-point
/// saliency selection, returning a `[0u16, c1, c2, ...]` palette (slot 0 = transparent).
pub fn extract_palette(pixels_rgb: &[[u8; 3]], max_colors: usize) -> Vec<u16> {
    use std::collections::BTreeMap;
    let mut counts: BTreeMap<u16, usize> = BTreeMap::new();
    for &[r, g, b] in pixels_rgb {
        let c = rgb_to_bgr555(r, g, b);
        *counts.entry(c).or_insert(0) += 1;
    }
    let mut out = vec![0x0000u16];
    if counts.is_empty() || max_colors == 0 {
        while out.len() <= max_colors {
            out.push(0x0000);
        }
        return out;
    }
    let mut candidates: Vec<(u16, usize, [f64; 3])> = counts
        .into_iter()
        .map(|(c, n)| (c, n, rgb_to_oklab(bgr555_to_rgb(c))))
        .collect();
    candidates.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let mut chosen: Vec<(u16, [f64; 3])> = Vec::with_capacity(max_colors);
    let first = candidates.remove(0);
    chosen.push((first.0, first.2));

    while chosen.len() < max_colors && !candidates.is_empty() {
        let mut best_pos = 0usize;
        let mut best_score = -1.0f64;
        for (idx, &(_, count, lab)) in candidates.iter().enumerate() {
            let min_d = chosen
                .iter()
                .map(|&(_, clab)| oklab_dist2(lab, clab))
                .fold(f64::INFINITY, f64::min);
            // Balance frequency with perceptual diversity for crisp 16-bit sprites.
            let score = min_d * (count as f64).sqrt();
            if score > best_score {
                best_score = score;
                best_pos = idx;
            }
        }
        let pick = candidates.remove(best_pos);
        chosen.push((pick.0, pick.2));
    }

    chosen.sort_by(|a, b| bgr555_luma(a.0).total_cmp(&bgr555_luma(b.0)).then(a.0.cmp(&b.0)));
    for (c, _) in chosen {
        out.push(c);
    }
    while out.len() <= max_colors {
        out.push(out.last().copied().unwrap_or(0x0000));
    }
    out
}

/// Extract a 15-color 4bpp SNES palette (`[0, c1..c15]`).
pub fn extract_palette_15(pixels_rgb: &[[u8; 3]]) -> [u16; 16] {
    let v = extract_palette(pixels_rgb, 15);
    let mut out = [0u16; 16];
    out.copy_from_slice(&v[..16]);
    out
}

/// Extract a 3-color 2bpp BG3 HUD palette (`[0, c1..c3]`).
pub fn extract_palette_3(pixels_rgb: &[[u8; 3]]) -> [u16; 4] {
    let v = extract_palette(pixels_rgb, 3);
    let mut out = [0u16; 4];
    out.copy_from_slice(&v[..4]);
    out
}

/// Linearly interpolate two BGR555 colors by `t` in `0.0..=1.0`.
pub fn lerp_bgr555(a: u16, b: u16, t: f64) -> u16 {
    let t = t.clamp(0.0, 1.0);
    let ar = (a & 0x1F) as f64;
    let ag = ((a >> 5) & 0x1F) as f64;
    let ab = ((a >> 10) & 0x1F) as f64;
    let br = (b & 0x1F) as f64;
    let bg = ((b >> 5) & 0x1F) as f64;
    let bb = ((b >> 10) & 0x1F) as f64;
    let r = (ar + (br - ar) * t).round().clamp(0.0, 31.0) as u16;
    let g = (ag + (bg - ag) * t).round().clamp(0.0, 31.0) as u16;
    let bl = (ab + (bb - ab) * t).round().clamp(0.0, 31.0) as u16;
    (bl << 10) | (g << 5) | r
}

/// Build an HDMA Channel 7 mode `$03` (`$2121`/`$2122` double-write) table covering 224 scanlines.
/// Each stop is `(scanline_y, bgr555_color)`. Consecutive identical colors are run-length merged.
pub fn build_hdma_sky_gradient(stops: &[(u8, u16)]) -> Vec<u8> {
    let mut colors = [0x0000u16; 224];
    if !stops.is_empty() {
        let mut sorted = stops.to_vec();
        sorted.sort_by_key(|&(y, _)| y);
        for (y, slot) in colors.iter_mut().enumerate() {
            let yf = y as u8;
            if yf <= sorted[0].0 {
                *slot = sorted[0].1 & 0x7FFF;
            } else if yf >= sorted[sorted.len() - 1].0 {
                *slot = sorted[sorted.len() - 1].1 & 0x7FFF;
            } else {
                let mut prev = sorted[0];
                let mut next = sorted[sorted.len() - 1];
                for pair in sorted.windows(2) {
                    if yf >= pair[0].0 && yf <= pair[1].0 {
                        prev = pair[0];
                        next = pair[1];
                        break;
                    }
                }
                let span = (next.0 - prev.0).max(1) as f64;
                let t = ((yf - prev.0) as f64) / span;
                *slot = lerp_bgr555(prev.1, next.1, t) & 0x7FFF;
            }
        }
    }

    // Mode $03: write [CGADD, CGADD, CGDATA_lo, CGDATA_hi] to $2121,$2121,$2122,$2122.
    let mut table = Vec::new();
    let mut y = 0usize;
    while y < 224 {
        let c = colors[y];
        let mut run = 1usize;
        while y + run < 224 && run < 127 && colors[y + run] == c {
            run += 1;
        }
        table.push(run as u8);
        table.push(0x00);
        table.push(0x00);
        table.push((c & 0xFF) as u8);
        table.push((c >> 8) as u8);
        y += run;
    }
    table.push(0x00);
    table
}

/// Convert a 16-entry palette slice to little-endian CGRAM bytes.
pub fn encode_cgram(colors: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(colors.len() * 2);
    for &c in colors {
        let v = c & 0x7FFF;
        out.push((v & 0xFF) as u8);
        out.push((v >> 8) as u8);
    }
    out
}

/// Parse a `#RRGGBB` hex string into `[r, g, b]`.
pub fn parse_hex_rgb(s: &str) -> Result<[u8; 3], String> {
    let t = s.trim().strip_prefix('#').unwrap_or(s.trim());
    if t.len() != 6 || !t.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(format!("invalid RGB hex color '{s}' (expected #RRGGBB)"));
    }
    let r = u8::from_str_radix(&t[0..2], 16).unwrap();
    let g = u8::from_str_radix(&t[2..4], 16).unwrap();
    let b = u8::from_str_radix(&t[4..6], 16).unwrap();
    Ok([r, g, b])
}

/// Parse a comma-separated palette list of `#RRGGBB` colors into a 16-entry BGR555 palette.
pub fn parse_palette_csv(csv: &str) -> Result<Vec<u16>, String> {
    let mut out = vec![0x0000u16];
    for tok in csv.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let [r, g, b] = parse_hex_rgb(tok)?;
        out.push(rgb_to_bgr555(r, g, b));
    }
    if out.len() < 2 {
        return Err("palette must contain at least one color".into());
    }
    if out.len() > 16 {
        return Err(format!("SNES 4bpp palette allows at most 15 colors, got {}", out.len() - 1));
    }
    Ok(out)
}
