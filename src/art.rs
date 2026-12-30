//! Built-in 16-bit SNES 4bpp sprite/metatile/parallax library, 95-glyph shaded 2bpp font,
//! 8 coordinated themes with HDMA sky gradients, and full VRAM/CGRAM bank packer.
use crate::palette::{build_hdma_sky_gradient, encode_cgram, rgb_to_bgr555};
use crate::png_import::AssetOverrides;
use crate::tile::{
    encode_sprite_16x16_4bpp, encode_sprite_32x32_4bpp, encode_tilemap, map_entry, subtile_8x8,
    TileSet2bpp, TileSet4bpp,
};

pub const PLAYERS: &[&str] = &["knight", "cat", "ranger", "mage", "mech", "ship", "car", "relay_courier"];
pub const ENEMIES: &[&str] = &["slime", "golem", "wisp", "drake", "turret", "guard", "drone", "skimmer", "relay_pursuer", "relay_sentry"];
pub const BOSSES: &[&str] = &["sentinel", "sovereign", "wyrm", "relay_guardian"];
pub const ITEMS: &[&str] = &["gem", "coin", "heart", "crystal", "key", "orb"];

// Metatile indices (16x16 BG1 playfield). Shared core slots keep asm tables clean.
pub const MT_EMPTY: u8 = 0;
pub const MT_GROUND_TOP: u8 = 1;
pub const MT_GROUND_FILL: u8 = 2;
pub const MT_BRICK: u8 = 3;
pub const MT_ONEWAY: u8 = 4;
pub const MT_SPIKE: u8 = 5;
pub const MT_SPRING: u8 = 6;
pub const MT_QBLOCK: u8 = 7;
pub const MT_USED: u8 = 8;
pub const MT_CHECKPOINT: u8 = 9;
pub const MT_EXIT: u8 = 10;
pub const MT_DECOR_ARCH: u8 = 11;
pub const MT_DECOR_BUSH: u8 = 12;
pub const MT_WATER: u8 = 13;
pub const MT_DOOR: u8 = 14;
pub const MT_CHEST: u8 = 15;
pub const MT_CHEST_OPEN: u8 = 16;
pub const MT_TREE: u8 = 17;
pub const MT_SWITCH: u8 = 18;
pub const MT_ITEM: u8 = 19;
pub const MT_MOVING: u8 = 20;
pub const MT_RUNE: u8 = 21;
pub const MT_BLADE: u8 = 22;
pub const MT_WARD: u8 = 23;
pub const MT_SHRINE: u8 = 24;
pub const MT_SEAL: u8 = 25;
pub const MT_SWITCH_ON: u8 = 26;
pub const MT_COUNT: usize = 27;

/// Full 16-bit SNES theme definition.
pub struct Theme {
    pub name: &'static str,
    pub backdrop: u16,
    pub bg1_ground: [u16; 16], // BG Pal 2
    pub bg1_foliage: [u16; 16], // BG Pal 3
    pub bg1_accent: [u16; 16], // BG Pal 4
    pub bg2_far: [u16; 16],    // BG Pal 5
    pub bg2_mid: [u16; 16],    // BG Pal 6
    pub banner: [u16; 16],     // BG Pal 7
    pub sky_stops: &'static [(u8, u16)],
}

const fn c(r: u8, g: u8, b: u8) -> u16 {
    rgb_to_bgr555(r, g, b)
}

const PAL_EARTH: [u16; 16] = [
    0,
    c(24, 24, 32), c(48, 36, 28), c(72, 52, 36), c(104, 72, 48), c(136, 96, 64),
    c(168, 128, 88), c(200, 160, 112), c(24, 64, 32), c(40, 104, 48), c(64, 144, 56),
    c(96, 184, 72), c(144, 216, 104), c(192, 240, 144), c(224, 232, 224), c(248, 248, 240),
];
const PAL_FOLIAGE: [u16; 16] = [
    0,
    c(16, 32, 24), c(24, 56, 40), c(40, 88, 56), c(56, 120, 64), c(80, 152, 80),
    c(112, 184, 96), c(160, 216, 128), c(72, 48, 32), c(104, 68, 44), c(144, 96, 60),
    c(184, 136, 84), c(64, 128, 200), c(104, 176, 232), c(160, 216, 248), c(240, 248, 248),
];
const PAL_ACCENT: [u16; 16] = [
    0,
    c(28, 20, 28), c(64, 40, 32), c(112, 64, 40), c(160, 88, 48), c(200, 120, 56),
    c(232, 168, 64), c(248, 216, 104), c(248, 244, 184), c(168, 32, 48), c(224, 56, 64),
    c(248, 120, 96), c(72, 88, 112), c(120, 144, 176), c(184, 200, 224), c(248, 248, 248),
];
const PAL_PARALLAX_DAY: [u16; 16] = [
    0,
    c(40, 56, 96), c(64, 88, 136), c(88, 120, 168), c(120, 152, 192), c(152, 184, 216),
    c(184, 208, 232), c(216, 232, 248), c(248, 248, 248), c(48, 96, 88), c(64, 128, 104),
    c(88, 160, 120), c(120, 192, 144), c(168, 216, 176), c(96, 112, 144), c(144, 160, 192),
];
const PAL_PARALLAX_DUSK: [u16; 16] = [
    0,
    c(32, 24, 56), c(56, 36, 80), c(88, 52, 104), c(120, 68, 120), c(152, 88, 128),
    c(184, 112, 136), c(216, 144, 144), c(248, 192, 152), c(24, 32, 64), c(40, 48, 88),
    c(64, 72, 120), c(96, 104, 152), c(136, 144, 184), c(248, 224, 168), c(248, 248, 232),
];
const PAL_STONE_DARK: [u16; 16] = [
    0,
    c(16, 16, 24), c(32, 32, 48), c(48, 52, 72), c(72, 76, 104), c(96, 104, 136),
    c(128, 136, 168), c(160, 168, 200), c(192, 200, 224), c(40, 64, 96), c(64, 104, 144),
    c(96, 144, 192), c(144, 192, 224), c(128, 80, 48), c(184, 128, 72), c(240, 240, 248),
];
const PAL_ICE: [u16; 16] = [
    0,
    c(24, 36, 64), c(40, 64, 104), c(64, 96, 144), c(96, 136, 184), c(128, 176, 216),
    c(168, 208, 240), c(208, 232, 248), c(248, 248, 248), c(56, 128, 160), c(88, 168, 192),
    c(128, 208, 224), c(184, 240, 248), c(72, 88, 120), c(120, 136, 168), c(224, 240, 248),
];
const PAL_VOLCANO: [u16; 16] = [
    0,
    c(24, 12, 16), c(48, 20, 24), c(72, 32, 32), c(104, 48, 40), c(136, 64, 48),
    c(168, 80, 48), c(208, 104, 40), c(240, 144, 48), c(248, 192, 64), c(248, 232, 128),
    c(248, 248, 200), c(88, 72, 72), c(128, 104, 104), c(176, 144, 136), c(248, 232, 224),
];
const PAL_BANNER: [u16; 16] = [
    0,
    c(24, 16, 40), c(56, 40, 88), c(96, 64, 144), c(144, 96, 192), c(48, 96, 176),
    c(88, 152, 224), c(144, 208, 248), c(168, 96, 24), c(216, 144, 40), c(248, 192, 64),
    c(248, 232, 128), c(200, 48, 64), c(248, 96, 96), c(224, 232, 248), c(248, 248, 248),
];

pub const THEMES: &[Theme] = &[
    Theme {
        name: "emerald",
        backdrop: c(32, 80, 168),
        bg1_ground: PAL_EARTH,
        bg1_foliage: PAL_FOLIAGE,
        bg1_accent: PAL_ACCENT,
        bg2_far: PAL_PARALLAX_DAY,
        bg2_mid: PAL_FOLIAGE,
        banner: PAL_BANNER,
        sky_stops: &[
            (0, c(24, 56, 144)),
            (64, c(48, 112, 200)),
            (136, c(104, 176, 232)),
            (192, c(168, 216, 240)),
            (223, c(200, 232, 216)),
        ],
    },
    Theme {
        name: "cavern",
        backdrop: c(16, 20, 40),
        bg1_ground: PAL_STONE_DARK,
        bg1_foliage: PAL_FOLIAGE,
        bg1_accent: PAL_ACCENT,
        bg2_far: PAL_STONE_DARK,
        bg2_mid: PAL_PARALLAX_DUSK,
        banner: PAL_BANNER,
        sky_stops: &[
            (0, c(12, 14, 32)),
            (96, c(24, 32, 64)),
            (176, c(36, 56, 88)),
            (223, c(20, 28, 48)),
        ],
    },
    Theme {
        name: "glacier",
        backdrop: c(40, 88, 152),
        bg1_ground: PAL_ICE,
        bg1_foliage: PAL_ICE,
        bg1_accent: PAL_ACCENT,
        bg2_far: PAL_PARALLAX_DAY,
        bg2_mid: PAL_ICE,
        banner: PAL_BANNER,
        sky_stops: &[
            (0, c(28, 64, 136)),
            (88, c(72, 136, 200)),
            (168, c(144, 200, 240)),
            (223, c(216, 240, 248)),
        ],
    },
    Theme {
        name: "twilight",
        backdrop: c(40, 24, 72),
        bg1_ground: PAL_STONE_DARK,
        bg1_foliage: PAL_PARALLAX_DUSK,
        bg1_accent: PAL_ACCENT,
        bg2_far: PAL_PARALLAX_DUSK,
        bg2_mid: PAL_STONE_DARK,
        banner: PAL_BANNER,
        sky_stops: &[
            (0, c(24, 16, 56)),
            (80, c(72, 36, 96)),
            (152, c(160, 76, 104)),
            (204, c(232, 136, 88)),
            (223, c(248, 192, 120)),
        ],
    },
    Theme {
        name: "starfield",
        backdrop: c(8, 12, 32),
        bg1_ground: PAL_STONE_DARK,
        bg1_foliage: PAL_ICE,
        bg1_accent: PAL_ACCENT,
        bg2_far: PAL_PARALLAX_DUSK,
        bg2_mid: PAL_STONE_DARK,
        banner: PAL_BANNER,
        sky_stops: &[
            (0, c(6, 8, 24)),
            (112, c(16, 20, 56)),
            (223, c(32, 24, 72)),
        ],
    },
    Theme {
        name: "citadel",
        backdrop: c(32, 28, 56),
        bg1_ground: PAL_STONE_DARK,
        bg1_foliage: PAL_BANNER,
        bg1_accent: PAL_ACCENT,
        bg2_far: PAL_PARALLAX_DUSK,
        bg2_mid: PAL_STONE_DARK,
        banner: PAL_BANNER,
        sky_stops: &[
            (0, c(20, 20, 48)),
            (100, c(48, 40, 88)),
            (180, c(96, 64, 104)),
            (223, c(128, 88, 96)),
        ],
    },
    Theme {
        name: "volcano",
        backdrop: c(48, 16, 24),
        bg1_ground: PAL_VOLCANO,
        bg1_foliage: PAL_VOLCANO,
        bg1_accent: PAL_ACCENT,
        bg2_far: PAL_VOLCANO,
        bg2_mid: PAL_PARALLAX_DUSK,
        banner: PAL_BANNER,
        sky_stops: &[
            (0, c(32, 12, 20)),
            (88, c(88, 24, 24)),
            (168, c(168, 56, 32)),
            (223, c(232, 120, 40)),
        ],
    },
    Theme {
        name: "sanctuary",
        backdrop: c(32, 72, 128),
        bg1_ground: PAL_FOLIAGE,
        bg1_foliage: PAL_EARTH,
        bg1_accent: PAL_ACCENT,
        bg2_far: PAL_PARALLAX_DAY,
        bg2_mid: PAL_FOLIAGE,
        banner: PAL_BANNER,
        sky_stops: &[
            (0, c(28, 60, 120)),
            (96, c(64, 128, 184)),
            (176, c(136, 200, 216)),
            (223, c(192, 232, 208)),
        ],
    },
];

pub fn find_theme(name: &str) -> &'static Theme {
    THEMES.iter().find(|t| t.name == name).unwrap_or(&THEMES[0])
}

/// Compact 5x7 bitmap font covering printable ASCII `0x20..=0x7E` (95 glyphs) with shaded 2bpp output.
pub fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch {
        'A' | 'a' if ch == 'A' => [0x0E, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'B' => [0x1E, 0x11, 0x11, 0x1E, 0x11, 0x11, 0x1E],
        'C' => [0x0E, 0x11, 0x10, 0x10, 0x10, 0x11, 0x0E],
        'D' => [0x1C, 0x12, 0x11, 0x11, 0x11, 0x12, 0x1C],
        'E' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x1F],
        'F' => [0x1F, 0x10, 0x10, 0x1E, 0x10, 0x10, 0x10],
        'G' => [0x0E, 0x11, 0x10, 0x17, 0x11, 0x11, 0x0F],
        'H' => [0x11, 0x11, 0x11, 0x1F, 0x11, 0x11, 0x11],
        'I' => [0x0E, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'J' => [0x07, 0x02, 0x02, 0x02, 0x12, 0x12, 0x0C],
        'K' => [0x11, 0x12, 0x14, 0x18, 0x14, 0x12, 0x11],
        'L' => [0x10, 0x10, 0x10, 0x10, 0x10, 0x10, 0x1F],
        'M' => [0x11, 0x1B, 0x15, 0x15, 0x11, 0x11, 0x11],
        'N' => [0x11, 0x19, 0x15, 0x13, 0x11, 0x11, 0x11],
        'O' => [0x0E, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'P' => [0x1E, 0x11, 0x11, 0x1E, 0x10, 0x10, 0x10],
        'Q' => [0x0E, 0x11, 0x11, 0x11, 0x15, 0x12, 0x0D],
        'R' => [0x1E, 0x11, 0x11, 0x1E, 0x14, 0x12, 0x11],
        'S' => [0x0F, 0x10, 0x10, 0x0E, 0x01, 0x01, 0x1E],
        'T' => [0x1F, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        'U' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x11, 0x0E],
        'V' => [0x11, 0x11, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'W' => [0x11, 0x11, 0x11, 0x15, 0x15, 0x1B, 0x11],
        'X' => [0x11, 0x11, 0x0A, 0x04, 0x0A, 0x11, 0x11],
        'Y' => [0x11, 0x11, 0x0A, 0x04, 0x04, 0x04, 0x04],
        'Z' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x10, 0x1F],
        'a' => [0x00, 0x00, 0x0E, 0x01, 0x0F, 0x11, 0x0F],
        'b' => [0x10, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x1E],
        'c' => [0x00, 0x00, 0x0E, 0x10, 0x10, 0x11, 0x0E],
        'd' => [0x01, 0x01, 0x0F, 0x11, 0x11, 0x11, 0x0F],
        'e' => [0x00, 0x00, 0x0E, 0x11, 0x1F, 0x10, 0x0E],
        'f' => [0x06, 0x09, 0x08, 0x1C, 0x08, 0x08, 0x08],
        'g' => [0x00, 0x0F, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        'h' => [0x10, 0x10, 0x1E, 0x11, 0x11, 0x11, 0x11],
        'i' => [0x04, 0x00, 0x0C, 0x04, 0x04, 0x04, 0x0E],
        'j' => [0x02, 0x00, 0x06, 0x02, 0x02, 0x12, 0x0C],
        'k' => [0x10, 0x10, 0x12, 0x14, 0x18, 0x14, 0x12],
        'l' => [0x0C, 0x04, 0x04, 0x04, 0x04, 0x04, 0x0E],
        'm' => [0x00, 0x00, 0x1A, 0x15, 0x15, 0x11, 0x11],
        'n' => [0x00, 0x00, 0x1E, 0x11, 0x11, 0x11, 0x11],
        'o' => [0x00, 0x00, 0x0E, 0x11, 0x11, 0x11, 0x0E],
        'p' => [0x00, 0x00, 0x1E, 0x11, 0x1E, 0x10, 0x10],
        'q' => [0x00, 0x00, 0x0F, 0x11, 0x0F, 0x01, 0x01],
        'r' => [0x00, 0x00, 0x16, 0x19, 0x10, 0x10, 0x10],
        's' => [0x00, 0x00, 0x0F, 0x10, 0x0E, 0x01, 0x1E],
        't' => [0x08, 0x08, 0x1C, 0x08, 0x08, 0x09, 0x06],
        'u' => [0x00, 0x00, 0x11, 0x11, 0x11, 0x13, 0x0D],
        'v' => [0x00, 0x00, 0x11, 0x11, 0x11, 0x0A, 0x04],
        'w' => [0x00, 0x00, 0x11, 0x11, 0x15, 0x15, 0x0A],
        'x' => [0x00, 0x00, 0x11, 0x0A, 0x04, 0x0A, 0x11],
        'y' => [0x00, 0x00, 0x11, 0x11, 0x0F, 0x01, 0x0E],
        'z' => [0x00, 0x00, 0x1F, 0x02, 0x04, 0x08, 0x1F],
        '0' => [0x0E, 0x13, 0x15, 0x15, 0x19, 0x11, 0x0E],
        '1' => [0x04, 0x0C, 0x04, 0x04, 0x04, 0x04, 0x0E],
        '2' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x08, 0x1F],
        '3' => [0x1F, 0x02, 0x04, 0x02, 0x01, 0x11, 0x0E],
        '4' => [0x02, 0x06, 0x0A, 0x12, 0x1F, 0x02, 0x02],
        '5' => [0x1F, 0x10, 0x1E, 0x01, 0x01, 0x11, 0x0E],
        '6' => [0x06, 0x08, 0x10, 0x1E, 0x11, 0x11, 0x0E],
        '7' => [0x1F, 0x01, 0x02, 0x04, 0x08, 0x08, 0x08],
        '8' => [0x0E, 0x11, 0x11, 0x0E, 0x11, 0x11, 0x0E],
        '9' => [0x0E, 0x11, 0x11, 0x0F, 0x01, 0x02, 0x0C],
        '!' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x00, 0x04],
        '"' => [0x0A, 0x0A, 0x00, 0x00, 0x00, 0x00, 0x00],
        '#' => [0x0A, 0x0A, 0x1F, 0x0A, 0x1F, 0x0A, 0x0A],
        '$' => [0x04, 0x0F, 0x14, 0x0E, 0x05, 0x1E, 0x04],
        '%' => [0x19, 0x19, 0x02, 0x04, 0x08, 0x13, 0x13],
        '&' => [0x0C, 0x12, 0x14, 0x08, 0x15, 0x12, 0x0D],
        '\'' => [0x04, 0x04, 0x08, 0x00, 0x00, 0x00, 0x00],
        '(' => [0x02, 0x04, 0x08, 0x08, 0x08, 0x04, 0x02],
        ')' => [0x08, 0x04, 0x02, 0x02, 0x02, 0x04, 0x08],
        '*' => [0x00, 0x04, 0x15, 0x0E, 0x15, 0x04, 0x00],
        '+' => [0x00, 0x04, 0x04, 0x1F, 0x04, 0x04, 0x00],
        ',' => [0x00, 0x00, 0x00, 0x00, 0x04, 0x04, 0x08],
        '-' => [0x00, 0x00, 0x00, 0x1F, 0x00, 0x00, 0x00],
        '.' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x0C, 0x0C],
        '/' => [0x00, 0x01, 0x02, 0x04, 0x08, 0x10, 0x00],
        ':' => [0x00, 0x0C, 0x0C, 0x00, 0x0C, 0x0C, 0x00],
        ';' => [0x00, 0x04, 0x04, 0x00, 0x04, 0x04, 0x08],
        '<' => [0x02, 0x04, 0x08, 0x10, 0x08, 0x04, 0x02],
        '=' => [0x00, 0x00, 0x1F, 0x00, 0x1F, 0x00, 0x00],
        '>' => [0x08, 0x04, 0x02, 0x01, 0x02, 0x04, 0x08],
        '?' => [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04],
        '@' => [0x0E, 0x11, 0x17, 0x15, 0x17, 0x10, 0x0E],
        '[' => [0x0E, 0x08, 0x08, 0x08, 0x08, 0x08, 0x0E],
        '\\' => [0x00, 0x10, 0x08, 0x04, 0x02, 0x01, 0x00],
        ']' => [0x0E, 0x02, 0x02, 0x02, 0x02, 0x02, 0x0E],
        '^' => [0x04, 0x0A, 0x11, 0x00, 0x00, 0x00, 0x00],
        '_' => [0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x1F],
        '`' => [0x08, 0x04, 0x02, 0x00, 0x00, 0x00, 0x00],
        '{' => [0x02, 0x04, 0x04, 0x08, 0x04, 0x04, 0x02],
        '|' => [0x04, 0x04, 0x04, 0x04, 0x04, 0x04, 0x04],
        '}' => [0x08, 0x04, 0x04, 0x02, 0x04, 0x04, 0x08],
        '~' => [0x00, 0x00, 0x08, 0x15, 0x02, 0x00, 0x00],
        _ => [0x00; 7],
    }
}

/// Convert a 5x7 glyph bitmap to a shaded 8x8 2bpp tile (color 3 body, color 1 drop shadow).
fn glyph_to_2bpp(rows: [u8; 7]) -> [u8; 64] {
    let mut px = [0u8; 64];
    for (y, &bits) in rows.iter().enumerate() {
        for x in 0..5 {
            if (bits & (1 << (4 - x))) != 0 {
                px[y * 8 + x + 1] = 3;
                px[(y + 1) * 8 + x + 2] = 1;
            }
        }
    }
    px
}

fn hud_icon(kind: u8) -> [u8; 64] {
    let rows: [&str; 8] = match kind {
        0 => [".11.11..", "1231231.", "1222221.", "1222221.", ".12221..", "..121...", "...1....", "........"], // heart full
        1 => [".11.11..", "1..1..1.", "1.....1.", "1.....1.", ".1...1..", "..1.1...", "...1....", "........"], // heart empty
        2 => ["...11...", "..1231..", ".122231.", "1222221.", ".12221..", "..121...", "...1....", "........"], // mana gem
        3 => ["..111...", ".13321..", ".12221..", "..111...", "...21...", "...231..", "...21...", "...11..."], // key
        4 => ["..1111..", ".133221.", "1322221.", "1223221.", "1222221.", ".12221..", "..111...", "........"], // coin
        5 => ["11111111", "13333331", "13222222", "132.....", "132.....", "132.....", "132.....", "132....."], // box TL
        6 => ["11111111", "13333331", "22222231", ".....231", ".....231", ".....231", ".....231", ".....231"], // box TR
        7 => ["132.....", "132.....", "132.....", "132.....", "132.....", "13222222", "13333331", "11111111"], // box BL
        8 => [".....231", ".....231", ".....231", ".....231", ".....231", "22222231", "13333331", "11111111"], // box BR
        9 => ["11111111", "33333333", "22222222", "........", "........", "........", "........", "........"], // box H top
        10 => ["........", "........", "........", "........", "........", "22222222", "33333333", "11111111"], // box H bot
        11 => ["132.....", "132.....", "132.....", "132.....", "132.....", "132.....", "132.....", "132....."], // box V left
        12 => [".....231", ".....231", ".....231", ".....231", ".....231", ".....231", ".....231", ".....231"], // box V right
        13 => ["11111111", "11111111", "11111111", "11111111", "11111111", "11111111", "11111111", "11111111"], // solid dialog fill
        14 => ["11111111", "23333332", "22222222", "22222222", "22222222", "22222222", "21111112", "11111111"], // boss bar full
        _ => ["11111111", "1......1", "1......1", "1......1", "1......1", "1......1", "1......1", "11111111"], // boss bar empty
    };
    let mut px = [0u8; 64];
    for (y, r) in rows.iter().enumerate() {
        for (x, ch) in r.bytes().enumerate() {
            px[y * 8 + x] = match ch {
                b'1' => 1,
                b'2' => 2,
                b'3' => 3,
                _ => 0,
            };
        }
    }
    px
}

/// Build the 4 KB BG3 2bpp tileset:
/// - Tile 0: blank
/// - Tiles 1..=94: printable ASCII `0x21..=0x7E` (ASCII - 0x20)
/// - Tiles 96..=111: HUD icons & dialog box border pieces
pub fn build_bg3_2bpp() -> Vec<u8> {
    let mut ts = TileSet2bpp::new(256);
    let _ = ts.push_raw(&[0u8; 64]); // 0 = space
    for code in 0x21u8..=0x7Eu8 {
        let _ = ts.push_raw(&glyph_to_2bpp(glyph_5x7(code as char)));
    }
    let _ = ts.push_raw(&[0u8; 64]); // 95 pad
    for k in 0..16u8 {
        let _ = ts.push_raw(&hud_icon(k));
    }
    ts.to_padded_bytes(4096)
}

fn fill_rect(buf: &mut [u8], w: usize, x0: usize, y0: usize, rw: usize, rh: usize, col: u8) {
    for y in y0..y0 + rh {
        for x in x0..x0 + rw {
            buf[y * w + x] = col;
        }
    }
}

fn outline_nonzero(buf: &mut [u8], w: usize, h: usize, edge: u8) {
    let src = buf.to_vec();
    for y in 0..h {
        for x in 0..w {
            if src[y * w + x] != 0 {
                continue;
            }
            let touch = (x > 0 && src[y * w + x - 1] != 0)
                || (x + 1 < w && src[y * w + x + 1] != 0)
                || (y > 0 && src[(y - 1) * w + x] != 0)
                || (y + 1 < h && src[(y + 1) * w + x] != 0);
            if touch {
                buf[y * w + x] = edge;
            }
        }
    }
}

/// Generate a shaded 16x16 4bpp metatile for BG1.
pub fn builtin_metatile(mt: u8) -> ([u8; 256], u8) {
    let mut p = [0u8; 256];
    let pal = match mt {
        MT_EMPTY => return (p, 2),
        MT_GROUND_TOP => {
            fill_rect(&mut p, 16, 0, 4, 16, 12, 4);
            for y in 4..16 {
                for x in 0..16 {
                    let h = ((x * 7 + y * 13) ^ (x + y * 3)) & 7;
                    p[y * 16 + x] = if h == 0 { 2 } else if h < 3 { 3 } else if h < 6 { 4 } else { 5 };
                }
            }
            fill_rect(&mut p, 16, 0, 0, 16, 4, 11);
            for x in 0..16 {
                p[x] = 13;
                p[16 + x] = if x % 3 == 0 { 12 } else { 11 };
                p[32 + x] = if x % 4 == 0 { 9 } else { 10 };
                p[48 + x] = if x % 2 == 0 { 8 } else { 9 };
                if x % 4 == 1 {
                    p[64 + x] = 9;
                }
            }
            2
        }
        MT_GROUND_FILL => {
            for y in 0..16 {
                for x in 0..16 {
                    let brick = (y % 8 == 0) || ((x + (y / 8) * 4) % 8 == 0);
                    let shade = ((x * 5 + y * 11) ^ (x * 3)) & 3;
                    p[y * 16 + x] = if brick { 2 } else { 3 + (shade as u8) };
                }
            }
            2
        }
        MT_BRICK => {
            fill_rect(&mut p, 16, 0, 0, 16, 16, 4);
            for y in 0..16 {
                for x in 0..16 {
                    let mortar = y == 0 || y == 8 || (y < 8 && (x == 0 || x == 8)) || (y >= 8 && (x == 4 || x == 12));
                    let hi = y == 1 || y == 9;
                    let lo = y == 7 || y == 15;
                    p[y * 16 + x] = if mortar { 1 } else if hi { 6 } else if lo { 2 } else { 4 };
                }
            }
            4
        }
        MT_ONEWAY => {
            fill_rect(&mut p, 16, 0, 0, 16, 6, 10);
            fill_rect(&mut p, 16, 0, 0, 16, 2, 11);
            for x in 0..16 {
                p[x] = 15;
                p[5 * 16 + x] = 8;
                if x % 4 == 0 {
                    p[6 * 16 + x] = 8;
                    p[7 * 16 + x] = 9;
                }
            }
            3
        }
        MT_SPIKE => {
            for i in 0..2 {
                let bx = i * 8;
                for y in 2..16 {
                    let half = ((y - 2) * 3) / 13;
                    for x in (3 - half)..=(4 + half) {
                        p[y * 16 + bx + x] = if x == 3 - half { 15 } else if x == 4 + half { 12 } else { 14 };
                    }
                }
            }
            4
        }
        MT_SPRING => {
            fill_rect(&mut p, 16, 2, 2, 12, 4, 10);
            fill_rect(&mut p, 16, 2, 2, 12, 1, 11);
            fill_rect(&mut p, 16, 1, 13, 14, 3, 12);
            for y in 6..13 {
                let sx = if (y & 1) == 0 { 4 } else { 6 };
                fill_rect(&mut p, 16, sx, y, 6, 1, 14);
            }
            4
        }
        MT_QBLOCK => {
            fill_rect(&mut p, 16, 0, 0, 16, 16, 6);
            fill_rect(&mut p, 16, 1, 1, 14, 14, 7);
            fill_rect(&mut p, 16, 2, 2, 12, 12, 6);
            for i in 0..16 {
                p[i] = 8;
                p[15 * 16 + i] = 2;
                p[i * 16] = 8;
                p[i * 16 + 15] = 2;
            }
            let q = [0x0E, 0x11, 0x01, 0x02, 0x04, 0x00, 0x04];
            for (dy, &bits) in q.iter().enumerate() {
                for dx in 0..5 {
                    if (bits & (1 << (4 - dx))) != 0 {
                        p[(4 + dy) * 16 + 5 + dx] = 8;
                        p[(5 + dy) * 16 + 6 + dx] = 2;
                    }
                }
            }
            4
        }
        MT_USED => {
            fill_rect(&mut p, 16, 0, 0, 16, 16, 12);
            fill_rect(&mut p, 16, 1, 1, 14, 14, 13);
            fill_rect(&mut p, 16, 2, 2, 12, 12, 12);
            p[2 * 16 + 2] = 1;
            p[2 * 16 + 13] = 1;
            p[13 * 16 + 2] = 1;
            p[13 * 16 + 13] = 1;
            4
        }
        MT_CHECKPOINT => {
            fill_rect(&mut p, 16, 2, 2, 2, 14, 14);
            fill_rect(&mut p, 16, 4, 2, 10, 6, 10);
            fill_rect(&mut p, 16, 5, 3, 8, 4, 11);
            fill_rect(&mut p, 16, 0, 14, 8, 2, 13);
            4
        }
        MT_EXIT => {
            for y in 0..16 {
                for x in 0..16 {
                    let dx = x as i32 - 8;
                    let dy = y as i32 - 8;
                    let d2 = dx * dx + dy * dy;
                    if d2 <= 49 {
                        p[y * 16 + x] = if d2 < 9 { 15 } else if d2 < 20 { 14 } else if d2 < 36 { 13 } else { 12 };
                    }
                }
            }
            3
        }
        MT_DECOR_ARCH => {
            fill_rect(&mut p, 16, 2, 4, 3, 12, 5);
            fill_rect(&mut p, 16, 11, 4, 3, 12, 5);
            fill_rect(&mut p, 16, 2, 2, 12, 3, 6);
            fill_rect(&mut p, 16, 4, 1, 8, 1, 7);
            2
        }
        MT_DECOR_BUSH => {
            for y in 6..16 {
                for x in 0..16 {
                    let dx = x as i32 - 8;
                    let dy = y as i32 - 12;
                    if dx * dx + dy * dy * 2 <= 48 {
                        p[y * 16 + x] = if y < 9 { 7 } else if y < 12 { 5 } else { 3 };
                    }
                }
            }
            3
        }
        MT_WATER => {
            for y in 0..16 {
                for x in 0..16 {
                    let wave = ((x + y * 2) % 8 == 0) || (y % 4 == 1 && (x + y) % 5 == 0);
                    p[y * 16 + x] = if wave { 14 } else if y < 4 { 13 } else { 12 };
                }
            }
            3
        }
        MT_DOOR => {
            fill_rect(&mut p, 16, 0, 0, 16, 16, 3);
            fill_rect(&mut p, 16, 2, 1, 12, 15, 5);
            fill_rect(&mut p, 16, 7, 7, 2, 4, 1);
            fill_rect(&mut p, 16, 6, 5, 4, 3, 7);
            4
        }
        MT_CHEST => {
            fill_rect(&mut p, 16, 2, 4, 12, 10, 4);
            fill_rect(&mut p, 16, 2, 3, 12, 4, 6);
            fill_rect(&mut p, 16, 2, 7, 12, 2, 7);
            fill_rect(&mut p, 16, 7, 7, 2, 3, 8);
            outline_nonzero(&mut p, 16, 16, 1);
            4
        }
        MT_CHEST_OPEN => {
            fill_rect(&mut p, 16, 2, 7, 12, 7, 3);
            fill_rect(&mut p, 16, 3, 3, 10, 4, 2);
            fill_rect(&mut p, 16, 3, 7, 10, 2, 1);
            outline_nonzero(&mut p, 16, 16, 1);
            4
        }
        MT_TREE => {
            fill_rect(&mut p, 16, 6, 10, 4, 6, 9);
            fill_rect(&mut p, 16, 7, 10, 2, 6, 10);
            for y in 0..11 {
                for x in 1..15 {
                    let dx = x as i32 - 8;
                    let dy = y as i32 - 5;
                    if dx * dx + dy * dy <= 34 {
                        p[y * 16 + x] = if y < 3 { 7 } else if y < 6 { 5 } else if y < 9 { 3 } else { 2 };
                    }
                }
            }
            3
        }
        MT_SWITCH => {
            fill_rect(&mut p, 16, 2, 11, 12, 4, 13);
            fill_rect(&mut p, 16, 4, 6, 8, 5, 10);
            fill_rect(&mut p, 16, 5, 5, 6, 2, 11);
            outline_nonzero(&mut p, 16, 16, 1);
            4
        }
        MT_ITEM => {
            for y in 3..13 {
                for x in 4..12 {
                    let d = (x as i32 - 8).abs() + (y as i32 - 8).abs();
                    if d <= 4 {
                        p[y * 16 + x] = if d == 0 { 8 } else if y < 8 { 7 } else { 6 };
                    }
                }
            }
            outline_nonzero(&mut p, 16, 16, 1);
            4
        }
        MT_RUNE => {
            // Cyan crystal with a bright cut in the center.
            for y in 2..14 {
                for x in 3..13 {
                    let d = (x as i32 - 8).abs() + (y as i32 - 8).abs();
                    if d <= 6 { p[y * 16 + x] = if d < 3 { 15 } else { 13 }; }
                }
            }
            fill_rect(&mut p, 16, 7, 4, 2, 8, 11);
            outline_nonzero(&mut p, 16, 16, 1);
            3
        }
        MT_BLADE => {
            fill_rect(&mut p, 16, 7, 2, 3, 9, 14);
            fill_rect(&mut p, 16, 4, 10, 9, 2, 8);
            fill_rect(&mut p, 16, 7, 12, 3, 3, 6);
            outline_nonzero(&mut p, 16, 16, 1);
            4
        }
        MT_WARD => {
            fill_rect(&mut p, 16, 3, 3, 10, 8, 10);
            fill_rect(&mut p, 16, 5, 11, 6, 2, 11);
            fill_rect(&mut p, 16, 7, 13, 2, 1, 11);
            fill_rect(&mut p, 16, 7, 4, 2, 7, 15);
            outline_nonzero(&mut p, 16, 16, 1);
            4
        }
        MT_SHRINE => {
            fill_rect(&mut p, 16, 3, 11, 10, 4, 12);
            fill_rect(&mut p, 16, 6, 3, 4, 8, 14);
            fill_rect(&mut p, 16, 3, 6, 10, 3, 15);
            outline_nonzero(&mut p, 16, 16, 1);
            3
        }
        MT_SEAL => {
            fill_rect(&mut p, 16, 0, 0, 16, 16, 3);
            for x in [2, 7, 12] { fill_rect(&mut p, 16, x, 1, 2, 14, 13); }
            fill_rect(&mut p, 16, 0, 7, 16, 2, 14);
            4
        }
        MT_SWITCH_ON => {
            fill_rect(&mut p, 16, 2, 11, 12, 4, 13);
            fill_rect(&mut p, 16, 4, 9, 8, 2, 11);
            fill_rect(&mut p, 16, 6, 8, 4, 2, 15);
            outline_nonzero(&mut p, 16, 16, 1);
            4
        }
        _ => {
            // MT_MOVING
            fill_rect(&mut p, 16, 0, 2, 16, 6, 13);
            fill_rect(&mut p, 16, 1, 2, 14, 2, 14);
            fill_rect(&mut p, 16, 2, 3, 12, 1, 15);
            outline_nonzero(&mut p, 16, 16, 1);
            4
        }
    };
    (p, pal)
}

/// Generate a shaded 16x16 4bpp actor frame (3 frames per actor: 0=idle, 1=walk, 2=action).
pub fn builtin_sprite_16(kind: &str, frame: usize) -> [u8; 256] {
    let mut p = [0u8; 256];
    let bob = if frame == 1 { 1usize } else { 0usize };
    match kind {
        "relay_courier" => {
            // Overhead insulated courier: visor, power pack, boots and emitter.
            fill_rect(&mut p, 16, 4, 5, 8, 7, 6);
            fill_rect(&mut p, 16, 5, 6, 6, 5, 10);
            fill_rect(&mut p, 16, 5, 2, 6, 5, 13);
            fill_rect(&mut p, 16, 6, 3, 4, 2, 15);
            fill_rect(&mut p, 16, 2, 6, 3, 5, 5);
            fill_rect(&mut p, 16, 11, 6, 3, 5, 5);
            fill_rect(&mut p, 16, 7, 9, 2, 3, 15);
            fill_rect(&mut p, 16, 4, 11, 3, 4-bob, 3);
            fill_rect(&mut p, 16, 9, 11, 3, 3+bob, 3);
            fill_rect(&mut p, 16, 12, if frame == 2 { 1 } else { 5 }, 3, 5, 14);
            if frame == 2 { p[13] = 15; }
        }
        "relay_pursuer" => {
            // Low, four-legged relay patrol with a bright sensor bar.
            fill_rect(&mut p, 16, 3, 4, 10, 8, 12);
            fill_rect(&mut p, 16, 5, 5, 6, 5, 13);
            fill_rect(&mut p, 16, 4, 7, 8, 2, 1);
            fill_rect(&mut p, 16, 6, 7, 4, 1, 15);
            for x in [1, 12] {
                fill_rect(&mut p, 16, x, 2+bob, 3, 4, 4);
                fill_rect(&mut p, 16, x, 10-bob, 3, 4, 4);
            }
        }
        "relay_sentry" => {
            // Anchored rotating lens, side vents and a twin emitter.
            fill_rect(&mut p, 16, 2, 4, 12, 10, 4);
            fill_rect(&mut p, 16, 4, 2, 8, 10, 12);
            fill_rect(&mut p, 16, 5, 4, 6, 5, 1);
            fill_rect(&mut p, 16, 6, 5, 4, 3, if frame == 1 { 15 } else { 11 });
            fill_rect(&mut p, 16, 4, 10, 2, 5, 14);
            fill_rect(&mut p, 16, 10, 10, 2, 5, 14);
        }
        "car" => {
            // Rear view of an original rally courier, with animated brake lights.
            fill_rect(&mut p, 16, 4, 2, 8, 5, 6);
            fill_rect(&mut p, 16, 5, 3, 6, 3, 13);
            fill_rect(&mut p, 16, 2, 6, 12, 7, 5);
            fill_rect(&mut p, 16, 3, 7, 10, 2, 7);
            fill_rect(&mut p, 16, 1, 8, 3, 7, 2);
            fill_rect(&mut p, 16, 12, 8, 3, 7, 2);
            fill_rect(&mut p, 16, 4, 10, 2, 2, if frame == 2 { 15 } else { 12 });
            fill_rect(&mut p, 16, 10, 10, 2, 2, if frame == 2 { 15 } else { 12 });
            fill_rect(&mut p, 16, 6, 11, 4, 2, 14);
        }
        "ship" => {
            // Original swept-wing courier: nose right, bright canopy, animated thruster.
            fill_rect(&mut p, 16, 3, 5, 10, 6, 5);
            fill_rect(&mut p, 16, 6, 3, 5, 10, 6);
            fill_rect(&mut p, 16, 11, 7, 4, 2, 7);
            fill_rect(&mut p, 16, 4, 2, 3, 12, 13);
            fill_rect(&mut p, 16, 8, 6, 4, 3, 15);
            fill_rect(&mut p, 16, 1, 6, 3 + bob, 4, 11);
            fill_rect(&mut p, 16, 1, 7, 2, 2, 15);
        }
        "drone" | "skimmer" => {
            let wing = if kind == "drone" { 4 } else { 10 };
            fill_rect(&mut p, 16, 3, 5, 10, 6, wing);
            fill_rect(&mut p, 16, 5, 2 + bob, 7, 4, 13);
            fill_rect(&mut p, 16, 5, 10 - bob, 7, 4, 13);
            fill_rect(&mut p, 16, 1, 7, 5, 2, 12);
            fill_rect(&mut p, 16, 6, 6, 4, 4, 15);
            fill_rect(&mut p, 16, 12, 7, 3, 2, 11);
        }
        "knight" | "ranger" | "mage" | "mech" | "cat" => {
            // Distinct silhouettes and 15-color shading per hero.
            let body = if kind == "mage" { 6 } else if kind == "ranger" { 10 } else if kind == "mech" { 13 } else if kind == "cat" { 9 } else { 5 };
            let hi = body + 1;
            let cape = if kind == "knight" { 11 } else if kind == "cat" { 12 } else { 7 };
            // Head / helmet
            fill_rect(&mut p, 16, 4, 2 + bob, 8, 5, hi);
            fill_rect(&mut p, 16, 5, 3 + bob, 6, 3, 14); // visor/face
            p[(4 + bob) * 16 + 7] = 1; // eye
            p[(4 + bob) * 16 + 9] = 1;
            if kind == "cat" {
                p[(1 + bob) * 16 + 4] = hi;
                p[(1 + bob) * 16 + 11] = hi;
            }
            if kind == "knight" {
                fill_rect(&mut p, 16, 6, bob, 4, 2, cape); // plume
            }
            // Torso + cape/shoulder
            fill_rect(&mut p, 16, 4, 7 + bob, 8, 5, body);
            fill_rect(&mut p, 16, 2, 7 + bob, 2, if frame == 2 { 3 } else { 5 }, cape);
            fill_rect(&mut p, 16, 6, 8 + bob, 4, 2, hi);
            // Weapon arm on action frame
            if frame == 2 {
                fill_rect(&mut p, 16, 12, 7, 4, 2, 15);
            } else {
                fill_rect(&mut p, 16, 12, 8 + bob, 2, 3, 14);
            }
            // Legs
            let lo = if frame == 1 { 1 } else { 0 };
            fill_rect(&mut p, 16, 4 + lo, 12, 3, 3, 3);
            fill_rect(&mut p, 16, 9 - lo, 12, 3, 3, 3);
        }
        "slime" => {
            let squash = if frame == 1 { 2 } else { 0 };
            for y in (5 + squash)..15 {
                for x in 2..14 {
                    let dx = x as i32 - 8;
                    let dy = y as i32 - 11;
                    if dx * dx + dy * dy * 2 <= 36 {
                        p[y * 16 + x] = if y < 8 + squash { 11 } else if y < 12 { 9 } else { 8 };
                    }
                }
            }
            p[(9 + squash) * 16 + 5] = 15;
            p[(9 + squash) * 16 + 10] = 15;
            p[(10 + squash) * 16 + 5] = 1;
            p[(10 + squash) * 16 + 10] = 1;
        }
        "wisp" => {
            for y in 2..14 {
                for x in 3..13 {
                    let dx = x as i32 - 8;
                    let dy = y as i32 - 7;
                    if dx * dx + dy * dy <= 24 {
                        p[y * 16 + x] = if dx * dx + dy * dy < 8 { 15 } else if dy < 0 { 13 } else { 11 };
                    }
                }
            }
            p[7 * 16 + 6] = 1;
            p[7 * 16 + 9] = 1;
        }
        "drake" | "turret" | "guard" | "golem" => {
            fill_rect(&mut p, 16, 3, 3 + bob, 10, 9, if kind == "drake" { 10 } else if kind == "guard" { 12 } else { 4 });
            fill_rect(&mut p, 16, 5, 5 + bob, 6, 4, 14);
            p[(6 + bob) * 16 + 6] = 1;
            p[(6 + bob) * 16 + 9] = 1;
            if frame == 2 || kind == "drake" {
                fill_rect(&mut p, 16, 1, 2 + bob, 2, 5, 11);
                fill_rect(&mut p, 16, 13, 2 + bob, 2, 5, 11);
            }
            fill_rect(&mut p, 16, 4, 12, 3, 3, 2);
            fill_rect(&mut p, 16, 9, 12, 3, 3, 2);
        }
        "gem" | "crystal" | "orb" | "coin" | "heart" | "key" => {
            for y in 3..13 {
                for x in 4..12 {
                    let d = (x as i32 - 8).abs() + (y as i32 - 8).abs();
                    if d <= 4 {
                        p[y * 16 + x] = if d <= 1 { 15 } else if y < 8 { 11 } else { 10 };
                    }
                }
            }
        }
        _ => {
            // Projectile / spark / slash
            for y in 4..12 {
                for x in 4..12 {
                    let d = (x as i32 - 8).abs() + (y as i32 - 8).abs();
                    if d <= 3 {
                        p[y * 16 + x] = if d == 0 { 15 } else { 11 };
                    }
                }
            }
        }
    }
    outline_nonzero(&mut p, 16, 16, 1);
    p
}

/// Generate a dramatic 32x32 4bpp boss sprite.
pub fn builtin_boss_32(kind: &str) -> [u8; 1024] {
    let mut p = [0u8; 1024];
    if kind == "relay_guardian" {
        // Original four-track industrial guardian: armored shell and lens.
        for x in [2, 24] {
            fill_rect(&mut p, 32, x, 3, 6, 26, 3);
            for y in (5..28).step_by(4) { fill_rect(&mut p, 32, x+1, y, 4, 2, 13); }
        }
        fill_rect(&mut p, 32, 7, 5, 18, 22, 12);
        fill_rect(&mut p, 32, 9, 7, 14, 18, 13);
        fill_rect(&mut p, 32, 11, 10, 10, 10, 1);
        fill_rect(&mut p, 32, 13, 12, 6, 6, 11);
        fill_rect(&mut p, 32, 15, 14, 2, 2, 15);
        fill_rect(&mut p, 32, 9, 23, 4, 8, 14);
        fill_rect(&mut p, 32, 19, 23, 4, 8, 14);
        outline_nonzero(&mut p, 32, 32, 1);
        return p;
    }
    let armor = if kind == "wyrm" { 10 } else if kind == "sovereign" { 5 } else { 13 };
    let trim = if kind == "sovereign" { 10 } else { 7 };
    fill_rect(&mut p, 32, 6, 4, 20, 18, armor);
    fill_rect(&mut p, 32, 8, 6, 16, 10, armor + 1);
    fill_rect(&mut p, 32, 10, 2, 12, 4, trim); // crown/crest
    fill_rect(&mut p, 32, 9, 9, 14, 4, 1); // visor slit
    fill_rect(&mut p, 32, 10, 10, 4, 2, 11); // glowing eye L
    fill_rect(&mut p, 32, 18, 10, 4, 2, 11); // glowing eye R
    fill_rect(&mut p, 32, 2, 8, 4, 12, trim); // pauldron L
    fill_rect(&mut p, 32, 26, 8, 4, 12, trim); // pauldron R
    fill_rect(&mut p, 32, 12, 16, 8, 6, trim); // core
    fill_rect(&mut p, 32, 14, 18, 4, 2, 15);
    fill_rect(&mut p, 32, 8, 22, 6, 8, 3);
    fill_rect(&mut p, 32, 18, 22, 6, 8, 3);
    outline_nonzero(&mut p, 32, 32, 1);
    p
}

/// Build the 8 KB BG2 4bpp parallax tileset + 64x32 parallax tilemap (distant mountains, clouds, canopy).
pub fn build_bg2_parallax() -> (Vec<u8>, Vec<u8>) {
    let mut ts = TileSet4bpp::new(256);
    let _ = ts.push_raw(&[0u8; 64]); // tile 0 = transparent sky

    // Mountain silhouette tiles (4 rows high x 32 cols repeating across 64x32).
    let mut map = vec![0u16; 64 * 32];
    for y in 0..32usize {
        for x in 0..64usize {
            let py_base = (y * 8) as i32;
            let px_base = (x * 8) as i32;
            let mut tile = [0u8; 64];
            let mut any = false;
            for ly in 0..8usize {
                let sy = py_base + ly as i32;
                for lx in 0..8usize {
                    let sx = (px_base + lx as i32) & 255;
                    // Layered smooth far mountains (Pal 5) and rolling mid hills (Pal 6)
                    let fx = (sx % 128) - 64;
                    let m_far = 148 - (64 - fx.abs()) / 2 - ((sx * 5) & 7) / 2;
                    let mx = ((sx + 32) % 96) - 48;
                    let m_mid = 178 - (48 - mx.abs()) / 2;
                    // Fluffy multi-puff SNES clouds
                    let cx = sx % 128;
                    let c1 = (cx - 32) * (cx - 32) / 4 + (sy - 46) * (sy - 46) <= 100;
                    let c2 = (cx - 46) * (cx - 46) / 4 + (sy - 38) * (sy - 38) <= 121;
                    let c3 = (cx - 60) * (cx - 60) / 4 + (sy - 46) * (sy - 46) <= 90;
                    let c4 = (cx - 98) * (cx - 98) / 4 + (sy - 68) * (sy - 68) <= 81;
                    let cloud_band = c1 || c2 || c3 || c4;
                    if sy >= m_mid {
                        tile[ly * 8 + lx] = if sy - m_mid < 3 { 6 } else if sy - m_mid < 14 { 4 } else { 2 };
                        any = true;
                    } else if sy >= m_far {
                        tile[ly * 8 + lx] = if sy - m_far < 4 { 7 } else if sy - m_far < 18 { 4 } else { 2 };
                        any = true;
                    } else if cloud_band {
                        tile[ly * 8 + lx] = if sy < 44 || (sy < 66 && sy > 52) { 8 } else { 6 };
                        any = true;
                    }
                }
            }
            if any {
                let pal = if py_base >= 140 { 6 } else { 5 };
                let (idx, hf, vf) = ts.insert_dedup(&tile).expect("bg2 parallax fits");
                // SNES 64x32 tilemap stores two 32x32 nametables side-by-side: [0..1024) and [1024..2048).
                let mi = ((x >> 5) * 1024) + (y * 32) + (x & 31);
                map[mi] = map_entry(idx, pal, false, hf, vf);
            }
        }
    }
    (ts.to_padded_bytes(8192), encode_tilemap(&map))
}

/// Complete packed SNES graphical asset bundle ready for Bank $81.
pub struct PackedSnesAssets {
    pub bg1_chr: Vec<u8>,      // 16 KB
    pub bg2_chr: Vec<u8>,      // 8 KB
    pub bg2_map: Vec<u8>,      // 4 KB
    pub bg3_chr: Vec<u8>,      // 4 KB
    pub obj_chr: Vec<u8>,      // 16 KB
    pub cgram: Vec<u8>,        // 512 bytes
    pub hdma_sky: Vec<u8>,     // HDMA Ch 7 table
    pub mt_tiles: Vec<[u16; 4]>, // 4 16-bit tilemap entries per metatile
    pub bg1_tiles_used: usize,
    pub obj_tiles_used: usize,
    pub palettes_bgr555: [u16; 256],
}

fn make_obj_palette(base_rgb: (u8, u8, u8), accent_rgb: (u8, u8, u8)) -> [u16; 16] {
    let (br, bg, bb) = base_rgb;
    let (ar, ag, ab) = accent_rgb;
    [
        0,
        c(16, 16, 24),
        c(br / 3, bg / 3, bb / 3),
        c(br / 2, bg / 2, bb / 2),
        c((br as u16 * 2 / 3) as u8, (bg as u16 * 2 / 3) as u8, (bb as u16 * 2 / 3) as u8),
        c(br, bg, bb),
        c(br.saturating_add(40), bg.saturating_add(40), bb.saturating_add(40)),
        c(br.saturating_add(72), bg.saturating_add(72), bb.saturating_add(72)),
        c(ar / 2, ag / 2, ab / 2),
        c(ar, ag, ab),
        c(ar.saturating_add(48), ag.saturating_add(48), ab.saturating_add(48)),
        c(248, 216, 96),
        c(184, 48, 64),
        c(136, 152, 184),
        c(240, 200, 160),
        c(248, 248, 248),
    ]
}

/// Build the full 256-color CGRAM palette array for a given theme.
pub fn build_cgram_palette(theme: &Theme) -> [u16; 256] {
    let mut pal = [0u16; 256];
    // BG Pal 0 ($00..$0F): Backdrop + BG3 2bpp UI palettes 0..3.
    pal[0] = theme.backdrop;
    pal[1] = c(16, 16, 32);
    pal[2] = c(200, 208, 232);
    pal[3] = c(248, 248, 248); // White HUD text
    pal[5] = c(48, 8, 16);
    pal[6] = c(216, 48, 64);
    pal[7] = c(248, 144, 136); // Crimson heart
    pal[9] = c(16, 32, 72);
    pal[10] = c(64, 160, 240);
    pal[11] = c(184, 232, 248); // Cyan MP / dialog border
    pal[13] = c(16, 40, 24);
    pal[14] = c(64, 192, 96);
    pal[15] = c(192, 248, 168); // Emerald

    // BG Pal 1 ($10..$1F): BG3 extra UI palettes 4..7.
    pal[17] = c(24, 16, 40);
    pal[18] = c(216, 168, 48);
    pal[19] = c(248, 240, 160); // Gold title/speaker
    pal[21] = c(16, 20, 44);
    pal[22] = c(32, 44, 88);
    pal[23] = c(248, 248, 248); // Dialog panel bg
    pal[25] = c(40, 12, 24);
    pal[26] = c(192, 32, 56);
    pal[27] = c(248, 112, 88); // Boss HP bar
    pal[29] = c(24, 24, 40);
    pal[30] = c(128, 136, 168);
    pal[31] = c(200, 208, 224);

    // BG Pal 2..7: Full 15-color 4bpp BG1/BG2 palettes.
    pal[32..48].copy_from_slice(&theme.bg1_ground);
    pal[48..64].copy_from_slice(&theme.bg1_foliage);
    pal[64..80].copy_from_slice(&theme.bg1_accent);
    pal[80..96].copy_from_slice(&theme.bg2_far);
    pal[96..112].copy_from_slice(&theme.bg2_mid);
    pal[112..128].copy_from_slice(&theme.banner);

    // OBJ Pal 0..7: Full 15-color 4bpp sprite palettes.
    pal[128..144].copy_from_slice(&make_obj_palette((64, 128, 224), (240, 192, 56))); // Player
    pal[144..160].copy_from_slice(&make_obj_palette((64, 184, 96), (224, 80, 64)));   // Enemy A
    pal[160..176].copy_from_slice(&make_obj_palette((168, 72, 208), (96, 224, 240))); // Enemy B / Wisp
    pal[176..192].copy_from_slice(&make_obj_palette((192, 56, 72), (248, 192, 64)));  // Boss
    pal[192..208].copy_from_slice(&make_obj_palette((240, 192, 48), (248, 248, 184))); // Collectibles
    pal[208..224].copy_from_slice(&make_obj_palette((96, 208, 248), (248, 248, 248))); // Projectiles / VFX
    pal[224..240].copy_from_slice(&make_obj_palette((216, 120, 48), (248, 232, 128))); // NPC / P2
    pal[240..256].copy_from_slice(&make_obj_palette((240, 240, 248), (248, 184, 64))); // Flash / Powerup
    pal
}

/// Pack all SNES graphical assets into VRAM-ready binary blobs for Bank $81.
pub fn pack_assets(
    theme_name: &str,
    player: &str,
    enemies: &[String],
    item: &str,
    overrides: Option<&AssetOverrides>,
    hdma_stops_override: Option<&[(u8, u16)]>,
) -> Result<PackedSnesAssets, String> {
    pack_assets_for_genre(theme_name, "platformer", player, enemies, item, overrides, hdma_stops_override)
}

/// Build a lush seamless 16-bit meadow/stone floor on BG2 for `action-rpg` (so BG1 transparent tiles blend seamlessly!).
pub fn build_bg2_rpg_floor() -> (Vec<u8>, Vec<u8>) {
    let mut ts = TileSet4bpp::new(256);
    let mut tile = [0u8; 64];
    for y in 0..8usize {
        for x in 0..8usize {
            let h = ((x * 5 + y * 11) ^ (x * 3 + y)) & 31;
            tile[y * 8 + x] = if h == 0 || (x == 2 && y == 5) { 11 } else if h < 4 { 9 } else { 10 };
        }
    }
    let _ = ts.push_raw(&tile);
    let mut map = vec![0u16; 64 * 32];
    for y in 0..32usize {
        for x in 0..64usize {
            let mi = ((x >> 5) * 1024) + (y * 32) + (x & 31);
            map[mi] = map_entry(0, 2, false, false, false);
        }
    }
    (ts.to_padded_bytes(8192), encode_tilemap(&map))
}

/// Overhead relay terrain: silhouettes and illuminated objects remain legible
/// on every stage palette. Only run-and-gun uses these metatiles.
fn run_gun_metatile(mt: u8) -> Option<([u8; 256], u8)> {
    let mut p = [0; 256];
    let palette = match mt {
        MT_GROUND_TOP | MT_GROUND_FILL => {
            p.fill(4);
            fill_rect(&mut p, 16, 1, 1, 14, 14, 6);
            fill_rect(&mut p, 16, 2, 2, 12, 2, 7);
            fill_rect(&mut p, 16, 2, 12, 12, 2, 3);
            for y in [5, 10] { fill_rect(&mut p, 16, 2, y, 12, 1, 5); }
            2
        }
        MT_BRICK => {
            p.fill(12);
            fill_rect(&mut p, 16, 1, 1, 14, 14, 13);
            fill_rect(&mut p, 16, 2, 2, 12, 12, 14);
            for x in [3, 11] {
                fill_rect(&mut p, 16, x, 3, 2, 10, 12);
            }
            4
        }
        MT_WATER => {
            p.fill(12);
            for y in [3, 8, 13] {
                for x in (0..16).step_by(6) {
                    fill_rect(&mut p, 16, x, y, 3, 1, 14);
                }
            }
            3
        }
        MT_TREE | MT_DECOR_BUSH => {
            for y in 1..15 {
                for x in 1..15 {
                    let d = (x as i32-8).pow(2)+(y as i32-8).pow(2);
                    if d < 49 { p[y*16+x] = if d < 14 { 6 } else if x+y < 14 { 5 } else { 3 }; }
                }
            }
            3
        }
        MT_DECOR_ARCH => {
            fill_rect(&mut p, 16, 1, 3, 14, 3, 14);
            fill_rect(&mut p, 16, 2, 6, 2, 5, 12);
            fill_rect(&mut p, 16, 12, 6, 2, 5, 12);
            4
        }
        MT_EXIT => {
            fill_rect(&mut p, 16, 1, 1, 14, 14, 12);
            fill_rect(&mut p, 16, 2, 2, 12, 12, 13);
            fill_rect(&mut p, 16, 3, 3, 10, 10, 5);
            fill_rect(&mut p, 16, 7, 4, 2, 8, 15);
            fill_rect(&mut p, 16, 5, 6, 6, 2, 15);
            4
        }
        MT_ITEM => {
            fill_rect(&mut p, 16, 4, 2, 8, 12, 12);
            fill_rect(&mut p, 16, 5, 3, 6, 10, 14);
            fill_rect(&mut p, 16, 6, 4, 4, 8, 6);
            fill_rect(&mut p, 16, 7, 5, 2, 6, 15);
            4
        }
        _ => return None,
    };
    Some((p, palette))
}

/// A world-locked utility floor, with subtle seams and sparse floor markings.
fn build_bg2_run_gun_floor() -> (Vec<u8>, Vec<u8>) {
    let mut ts = TileSet4bpp::new(256);
    for variant in 0..4 {
        let mut tile = [3u8; 64];
        for y in 0..8 {
            for x in 0..8 {
                if x == 0 || y == 0 { tile[y*8+x] = 2; }
                else if (x*3+y*5+variant)%19 == 0 { tile[y*8+x] = 4; }
                else if variant == 3 && (x == 3 || x == 4) && y > 2 { tile[y*8+x] = 5; }
            }
        }
        ts.push_raw(&tile).expect("floor tiles fit");
    }
    let mut map = vec![0u16; 64*32];
    for y in 0..32 {
        for x in 0..64 {
            let variant = if x%16 == 7 && y%4 == 1 { 3 } else { (x*7+y*3)%3 };
            map[(x>>5)*1024+y*32+(x&31)] = map_entry(variant as u16, 5, false, false, false);
        }
    }
    (ts.to_padded_bytes(8192), encode_tilemap(&map))
}

/// A sparse looping parallax starfield, transparent over the HDMA sky.
pub fn build_bg2_starfield() -> (Vec<u8>, Vec<u8>) {
    let mut ts = TileSet4bpp::new(256);
    ts.push_raw(&[0; 64]).expect("blank tile fits");
    for pos in 0..4 {
        let mut star = [0u8; 64];
        star[(pos * 13 + 9) % 64] = 15;
        star[(pos * 13 + 10) % 64] = 7;
        ts.push_raw(&star).expect("star tiles fit");
    }
    let mut map = vec![0u16; 64 * 32];
    for y in 0..32usize {
        for x in 0..64usize {
            let h = (x * 17 + y * 31) ^ (x * y * 3);
            let index = if h % 11 < 3 { (h % 4 + 1) as u16 } else { 0 };
            let mi = ((x >> 5) * 1024) + (y * 32) + (x & 31);
            map[mi] = map_entry(index, 5, false, false, false);
        }
    }
    (ts.to_padded_bytes(8192), encode_tilemap(&map))
}

/// Pack SNES assets with genre-specific BG1/BG2 backdrop (`action-rpg` renders seamless BG2 meadow floor).
pub fn pack_assets_for_genre(
    theme_name: &str,
    genre: &str,
    player: &str,
    enemies: &[String],
    item: &str,
    overrides: Option<&AssetOverrides>,
    hdma_stops_override: Option<&[(u8, u16)]>,
) -> Result<PackedSnesAssets, String> {
    let theme = find_theme(theme_name);
    let mut bg1 = TileSet4bpp::new(512);
    let _ = bg1.push_raw(&[0u8; 64])?; // 0 = empty

    let mut mt_tiles = Vec::with_capacity(MT_COUNT);
    for mt in 0..MT_COUNT as u8 {
        if mt == MT_EMPTY {
            mt_tiles.push([0u16; 4]);
            continue;
        }
        let (buf, pal) = overrides
            .and_then(|o| o.tiles.get(mt as usize).and_then(|x| *x))
            .map(|b| (b, 2u8))
            .unwrap_or_else(|| if genre == "run-and-gun" { run_gun_metatile(mt).unwrap_or_else(|| builtin_metatile(mt)) } else { builtin_metatile(mt) });
        let mut quad = [0u16; 4];
        for (q, slot) in quad.iter_mut().enumerate() {
            let sx = (q & 1) * 8;
            let sy = (q >> 1) * 8;
            let sub = subtile_8x8(&buf, 16, sx, sy);
            let (idx, hf, vf) = bg1.insert_dedup(&sub)?;
            *slot = map_entry(idx, pal, false, hf, vf);
        }
        mt_tiles.push(quad);
    }

    let (bg2_chr, bg2_map) = overrides
        .and_then(|o| o.parallax.clone())
        .unwrap_or_else(|| if genre == "run-and-gun" { build_bg2_run_gun_floor() } else if matches!(genre, "action-rpg" | "jrpg" | "tactics" | "fighting" | "beat-em-up" | "sports") { build_bg2_rpg_floor() } else if genre == "shmup" { build_bg2_starfield() } else { build_bg2_parallax() });
    let bg3_chr = build_bg3_2bpp();

    // Pack OBJ 4bpp sprites into the canonical 16-tile-wide SNES hardware OAM sheet:
    // Each 16x16 sprite at tile T occupies T, T+1 (top) and T+$10, T+$11 (bottom).
    // Row 0-1: Player ($00,$02,$04), Enemy A ($06,$08,$0A), Item ($0C), Proj ($0E)
    // Row 2-3: Enemy B/Flyer ($20,$22,$24), Spark ($26), Boss top ($28,$2A)
    // Row 4-5: Boss bottom ($48,$4A)
    let mut obj_tiles: Vec<[u8; 32]> = vec![[0u8; 32]; 96];
    let place_16 = |grid: &mut Vec<[u8; 32]>, base: usize, spr: &[u8; 256]| {
        let q = encode_sprite_16x16_4bpp(spr);
        grid[base] = q[0];
        grid[base + 1] = q[1];
        grid[base + 16] = q[2];
        grid[base + 17] = q[3];
    };
    let e0 = enemies.first().map(String::as_str).unwrap_or("slime");
    let e1 = enemies.get(1).map(String::as_str).unwrap_or("wisp");
    for f in 0..3 {
        let spr = overrides
            .and_then(|o| o.player.get(f).copied())
            .unwrap_or_else(|| builtin_sprite_16(player, f));
        place_16(&mut obj_tiles, f * 2, &spr);
    }
    for f in 0..3 {
        let spr = overrides
            .and_then(|o| o.enemy.get(f).copied())
            .unwrap_or_else(|| builtin_sprite_16(e0, f));
        place_16(&mut obj_tiles, 0x06 + f * 2, &spr);
    }
    for f in 0..3 {
        let spr = overrides
            .and_then(|o| o.flyer.get(f).copied())
            .unwrap_or_else(|| builtin_sprite_16(e1, f));
        place_16(&mut obj_tiles, 0x20 + f * 2, &spr);
    }
    let item_spr = overrides
        .and_then(|o| o.item)
        .unwrap_or_else(|| builtin_sprite_16(item, 0));
    place_16(&mut obj_tiles, 0x0C, &item_spr);
    place_16(&mut obj_tiles, 0x0E, &builtin_sprite_16("proj", 0));
    place_16(&mut obj_tiles, 0x26, &builtin_sprite_16("spark", 2));
    let boss_spr = overrides
        .and_then(|o| o.boss)
        .unwrap_or_else(|| builtin_boss_32(if genre == "run-and-gun" { "relay_guardian" } else { "sentinel" }));
    let bq = encode_sprite_32x32_4bpp(&boss_spr);
    for ty in 0..4usize {
        for tx in 0..4usize {
            obj_tiles[(2 + ty) * 16 + 8 + tx] = bq[ty * 4 + tx];
        }
    }

    if genre == "run-and-gun" {
        // Five purpose-built 8x8 projectile tiles. Single tile projectiles
        // leave the 16x16 team/enemy sprite budget intact.
        obj_tiles.resize(101, [0; 32]);
        for (i, mask) in [
            ["........","........","...##...","..#++#..","..#++#..","...##...","........","........"],
            ["........","..#..#..","..#..#..","..+..+..","..+..+..","..#..#..","..#..#..","........"],
            ["...##...","...++...","...++...","...++...","...++...","...++...","...##...","........"],
            ["........","...##...","..#++#..",".#++++#.",".#++++#.","..#++#..","...##...","........"],
            ["..####..",".#++++#.","##+##+##","#+#++#+#","#+#++#+#","##+##+##",".#++++#.","..####.."],
        ].iter().enumerate() {
            let mut px = [0; 64];
            for (y,row) in mask.iter().enumerate() {
                for (x,b) in row.bytes().enumerate() {
                    px[y*8+x] = match b { b'#' => 8, b'+' => 15, _ => 0 };
                }
            }
            obj_tiles[96+i] = crate::tile::encode_4bpp_tile(&px);
        }
    }
    if genre == "mode7-racer" {
        obj_tiles.resize(224, [0; 32]);
        for code in 32u8..=126 {
            let mut glyph = glyph_to_2bpp(glyph_5x7(code as char));
            for px in &mut glyph { if *px == 3 { *px = 15; } }
            obj_tiles[128 + code as usize - 32] = crate::tile::encode_4bpp_tile(&glyph);
        }
    }
    let obj_tiles_used = obj_tiles.len();
    let mut obj_chr = Vec::with_capacity(16384);
    for t in &obj_tiles {
        obj_chr.extend_from_slice(t);
    }
    obj_chr.resize(16384, 0);

    let mut palettes_bgr555 = build_cgram_palette(theme);
    if genre == "mode7-racer" { crate::race::apply_palette(theme, &mut palettes_bgr555); }
    if let Some(ov) = overrides {
        if let Some(p0) = ov.player_palette {
            palettes_bgr555[128..144].copy_from_slice(&p0);
        }
    }
    let cgram = encode_cgram(&palettes_bgr555);
    let hdma_sky = build_hdma_sky_gradient(hdma_stops_override.unwrap_or(theme.sky_stops));

    Ok(PackedSnesAssets {
        bg1_tiles_used: bg1.tiles.len(),
        obj_tiles_used,
        bg1_chr: bg1.to_padded_bytes(16384),
        bg2_chr,
        bg2_map,
        bg3_chr,
        obj_chr,
        cgram,
        hdma_sky,
        mt_tiles,
        palettes_bgr555,
    })
}
