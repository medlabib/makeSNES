//! SNES 4bpp and 2bpp planar tile encoding, H/V-flip deduplication, and VRAM layout constants.
use std::collections::BTreeMap;

// Canonical VRAM word addresses (64 KB total = 32,768 words, zero overlap).
pub const VRAM_BG1_CHR_WORD: u16 = 0x0000; // 16 KB (512 4bpp tiles)
pub const VRAM_BG2_CHR_WORD: u16 = 0x2000; // 8 KB (256 4bpp parallax tiles)
pub const VRAM_BG3_CHR_WORD: u16 = 0x3000; // 4 KB (256 2bpp HUD/font tiles)
pub const VRAM_BG3_MAP_WORD: u16 = 0x3800; // 2 KB (32x32 tilemap)
pub const VRAM_BG1_MAP_WORD: u16 = 0x4000; // 8 KB (64x32 or 64x64 tilemap)
pub const VRAM_BG2_MAP_WORD: u16 = 0x5000; // 4 KB (64x32 parallax tilemap)
pub const VRAM_OBJ_CHR_WORD: u16 = 0x6000; // 16 KB (512 4bpp sprite tiles)

// Corresponding PPU register values.
pub const REG_BG12NBA: u8 = 0x20; // BG1 @ $0000, BG2 @ $2000
pub const REG_BG34NBA: u8 = 0x03; // BG3 @ $3000
pub const REG_BG1SC_64X32: u8 = 0x41;
pub const REG_BG1SC_64X64: u8 = 0x43;
pub const REG_BG2SC_64X32: u8 = 0x51;
pub const REG_BG3SC_32X32: u8 = 0x38;
pub const REG_OBSEL_8_16: u8 = 0x03; // OBJ @ $6000, 8x8 & 16x16
pub const REG_OBSEL_16_32: u8 = 0x63; // OBJ @ $6000, 16x16 & 32x32

/// Pack a 16-bit SNES tilemap entry (`vhoopppcccccccc`).
pub const fn map_entry(tile: u16, pal: u8, priority: bool, hflip: bool, vflip: bool) -> u16 {
    (tile & 0x03FF)
        | (((pal & 0x07) as u16) << 10)
        | ((priority as u16) << 13)
        | ((hflip as u16) << 14)
        | ((vflip as u16) << 15)
}

/// Encode an 8x8 indexed tile (values `0..=15`) to SNES 4bpp planar format (32 bytes).
/// Bytes `0..16`: interleaved planes 0/1. Bytes `16..32`: interleaved planes 2/3. MSB = x=0.
pub fn encode_4bpp_tile(pixels: &[u8; 64]) -> [u8; 32] {
    let mut out = [0u8; 32];
    for y in 0..8 {
        let mut p0 = 0u8;
        let mut p1 = 0u8;
        let mut p2 = 0u8;
        let mut p3 = 0u8;
        for x in 0..8 {
            let v = pixels[y * 8 + x] & 0x0F;
            let bit = 1u8 << (7 - x);
            if (v & 1) != 0 {
                p0 |= bit;
            }
            if (v & 2) != 0 {
                p1 |= bit;
            }
            if (v & 4) != 0 {
                p2 |= bit;
            }
            if (v & 8) != 0 {
                p3 |= bit;
            }
        }
        out[y * 2] = p0;
        out[y * 2 + 1] = p1;
        out[16 + y * 2] = p2;
        out[16 + y * 2 + 1] = p3;
    }
    out
}

/// Encode an 8x8 indexed tile (values `0..=3`) to SNES 2bpp planar format (16 bytes).
pub fn encode_2bpp_tile(pixels: &[u8; 64]) -> [u8; 16] {
    let mut out = [0u8; 16];
    for y in 0..8 {
        let mut p0 = 0u8;
        let mut p1 = 0u8;
        for x in 0..8 {
            let v = pixels[y * 8 + x] & 0x03;
            let bit = 1u8 << (7 - x);
            if (v & 1) != 0 {
                p0 |= bit;
            }
            if (v & 2) != 0 {
                p1 |= bit;
            }
        }
        out[y * 2] = p0;
        out[y * 2 + 1] = p1;
    }
    out
}

/// Flip an 8x8 tile horizontally and/or vertically.
pub fn flip_tile(pixels: &[u8; 64], hflip: bool, vflip: bool) -> [u8; 64] {
    let mut out = [0u8; 64];
    for y in 0..8 {
        let sy = if vflip { 7 - y } else { y };
        for x in 0..8 {
            let sx = if hflip { 7 - x } else { x };
            out[y * 8 + x] = pixels[sy * 8 + sx];
        }
    }
    out
}

/// Deduplicated 4bpp SNES tileset supporting H/V flip matching.
pub struct TileSet4bpp {
    max_tiles: usize,
    pub tiles: Vec<[u8; 32]>,
    index: BTreeMap<[u8; 32], u16>,
}

impl TileSet4bpp {
    pub fn new(max_tiles: usize) -> Self {
        Self { max_tiles, tiles: Vec::new(), index: BTreeMap::new() }
    }

    /// Insert a tile unconditionally (used when fixed slots such as tile 0 = blank are required).
    pub fn push_raw(&mut self, pixels: &[u8; 64]) -> Result<u16, String> {
        if self.tiles.len() >= self.max_tiles {
            return Err(format!("4bpp tileset exceeded budget of {} tiles", self.max_tiles));
        }
        let enc = encode_4bpp_tile(pixels);
        let idx = self.tiles.len() as u16;
        self.tiles.push(enc);
        self.index.entry(enc).or_insert(idx);
        Ok(idx)
    }

    /// Insert a tile with H/V-flip deduplication, returning `(tile_index, hflip, vflip)`.
    pub fn insert_dedup(&mut self, pixels: &[u8; 64]) -> Result<(u16, bool, bool), String> {
        let variants = [
            (false, false, encode_4bpp_tile(pixels)),
            (true, false, encode_4bpp_tile(&flip_tile(pixels, true, false))),
            (false, true, encode_4bpp_tile(&flip_tile(pixels, false, true))),
            (true, true, encode_4bpp_tile(&flip_tile(pixels, true, true))),
        ];
        for &(hf, vf, ref enc) in &variants {
            if let Some(&idx) = self.index.get(enc) {
                return Ok((idx, hf, vf));
            }
        }
        if self.tiles.len() >= self.max_tiles {
            return Err(format!("4bpp tileset exceeded budget of {} tiles", self.max_tiles));
        }
        let idx = self.tiles.len() as u16;
        let enc = variants[0].2;
        self.tiles.push(enc);
        self.index.insert(enc, idx);
        Ok((idx, false, false))
    }

    /// Flatten all encoded 4bpp tiles into contiguous VRAM bytes.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.tiles.len() * 32);
        for t in &self.tiles {
            out.extend_from_slice(t);
        }
        out
    }

    /// Pad output to an exact byte count (e.g., 16 KB BG1 bank).
    pub fn to_padded_bytes(&self, size: usize) -> Vec<u8> {
        let mut out = self.to_bytes();
        out.resize(size, 0);
        out
    }
}

/// Deduplicated 2bpp SNES tileset (used for BG3 HUD, font, and dialog frame).
pub struct TileSet2bpp {
    max_tiles: usize,
    pub tiles: Vec<[u8; 16]>,
    index: BTreeMap<[u8; 16], u16>,
}

impl TileSet2bpp {
    pub fn new(max_tiles: usize) -> Self {
        Self { max_tiles, tiles: Vec::new(), index: BTreeMap::new() }
    }

    pub fn push_raw(&mut self, pixels: &[u8; 64]) -> Result<u16, String> {
        if self.tiles.len() >= self.max_tiles {
            return Err(format!("2bpp tileset exceeded budget of {} tiles", self.max_tiles));
        }
        let enc = encode_2bpp_tile(pixels);
        let idx = self.tiles.len() as u16;
        self.tiles.push(enc);
        self.index.entry(enc).or_insert(idx);
        Ok(idx)
    }

    pub fn to_padded_bytes(&self, size: usize) -> Vec<u8> {
        let mut out = Vec::with_capacity(size.max(self.tiles.len() * 16));
        for t in &self.tiles {
            out.extend_from_slice(t);
        }
        out.resize(size, 0);
        out
    }
}

/// Extract an 8x8 quadrant from a 16x16 pixel buffer (row-major, `0..256`).
pub fn subtile_8x8(buf: &[u8], buf_w: usize, x0: usize, y0: usize) -> [u8; 64] {
    let mut out = [0u8; 64];
    for y in 0..8 {
        for x in 0..8 {
            out[y * 8 + x] = buf[(y0 + y) * buf_w + (x0 + x)];
        }
    }
    out
}

/// Encode a 16x16 sprite into 4 consecutive 4bpp tiles ordered `[TL, TR, BL, BR]`.
pub fn encode_sprite_16x16_4bpp(pixels: &[u8; 256]) -> [[u8; 32]; 4] {
    [
        encode_4bpp_tile(&subtile_8x8(pixels, 16, 0, 0)),
        encode_4bpp_tile(&subtile_8x8(pixels, 16, 8, 0)),
        encode_4bpp_tile(&subtile_8x8(pixels, 16, 0, 8)),
        encode_4bpp_tile(&subtile_8x8(pixels, 16, 8, 8)),
    ]
}

/// Encode a 32x32 boss sprite into 16 4bpp tiles ordered row-major 4x4.
pub fn encode_sprite_32x32_4bpp(pixels: &[u8; 1024]) -> [[u8; 32]; 16] {
    let mut out = [[0u8; 32]; 16];
    for ty in 0..4 {
        for tx in 0..4 {
            out[ty * 4 + tx] = encode_4bpp_tile(&subtile_8x8(pixels, 32, tx * 8, ty * 8));
        }
    }
    out
}

/// Convert a tile-index list into little-endian 16-bit SNES tilemap bytes.
pub fn encode_tilemap(entries: &[u16]) -> Vec<u8> {
    let mut out = Vec::with_capacity(entries.len() * 2);
    for &e in entries {
        out.push((e & 0xFF) as u8);
        out.push((e >> 8) as u8);
    }
    out
}
