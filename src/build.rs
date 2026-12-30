//! Deterministic SNES LoROM/HiROM builder invoking ca65 --cpu 65816 + ld65 and patching header checksums.
use crate::art;
use crate::engine::{MapLayout, NativeEngine};
use crate::level::{self, Level};
use crate::mechanics::Mechanics;
use crate::music;
use crate::png_import::AssetOverrides;
use crate::rules;
use crate::spc;
use crate::spec::GameSpec;
use crate::stage;
use crate::story;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

const SNES_REGS_INC: &str = include_str!("../asm/snes_registers.inc");
const SNES_RUNTIME_INC: &str = include_str!("../asm/snes_runtime.inc");
const SPC_BOOT_INC: &str = include_str!("../asm/spc_boot.inc");
const STORY_RUNTIME_INC: &str = include_str!("../asm/story_runtime.inc");
const SHMUP_INC: &str = include_str!("../asm/shmup.inc");
const ENEMY_RUNTIME_INC: &str = include_str!("../asm/enemy_runtime.inc");
const BOSS_RUNTIME_INC: &str = include_str!("../asm/boss_runtime.inc");
const ARCADE_RUNTIME_INC: &str = include_str!("../asm/arcade_runtime.inc");
const TACTICS_RUNTIME_INC: &str = include_str!("../asm/tactics_runtime.inc");
const JRPG_RUNTIME_INC: &str = include_str!("../asm/jrpg_runtime.inc");
const MECHANICS_INC: &str = include_str!("../asm/mechanics.inc");

pub struct BuildOutput {
    pub rom: Vec<u8>,
    pub dbg: String,
    pub sha256: String,
    pub bg1_tiles: usize,
    pub obj_tiles: usize,
    pub levels: usize,
    pub mapper: String,
    pub genre: String,
    pub spc_bytes: usize,
    pub level_issues: Vec<level::LevelIssue>,
    pub story_issues: Vec<story::StoryIssue>,
    pub level_widths: Vec<usize>,
    pub checksum: u16,
}

fn format_bytes(out: &mut String, label: &str, data: &[u8]) {
    let _ = writeln!(out, "{label}:");
    for chunk in data.chunks(16) {
        out.push_str("    .byte ");
        for (i, b) in chunk.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "${b:02X}");
        }
        out.push('\n');
    }
}

/// Generate an `ld65` linker configuration for LoROM (`$30`, 256 KB) or HiROM (`$31`, 512 KB).
pub fn make_linker_cfg(mapper: &str) -> String {
    if mapper == "hirom" {
        // HiROM: $C0:8000..$C0:FFFF mirrors $80:8000..$80:FFFF and $00:8000..$00:FFFF!
        r#"MEMORY {
    HILO0: start = $C00000, size = $008000, fill = yes, fillval = $00;
    ROM0:  start = $808000, size = $008000, fill = yes, fillval = $00;
    ROM1:  start = $C10000, size = $010000, fill = yes, fillval = $00;
    ROM2:  start = $C20000, size = $010000, fill = yes, fillval = $00;
    ROM3:  start = $C30000, size = $010000, fill = yes, fillval = $00;
    ROM4:  start = $C40000, size = $040000, fill = yes, fillval = $00;
}
SEGMENTS {
    CODE:    load = ROM0, type = ro;
    RODATA:  load = ROM0, type = ro;
    STORY:   load = ROM0, type = ro;
    HEADER:  load = ROM0, start = $80FFC0, type = ro;
    VECTORS: load = ROM0, start = $80FFE4, type = ro;
    CHR1:    load = ROM1, type = ro;
    CHR2:    load = ROM2, type = ro;
    SPC:     load = ROM3, type = ro;
    LEVELS:  load = ROM4, type = ro;
}
"#.to_string()
    } else {
        // LoROM FastROM: 8 x 32 KB banks = 256 KB ($80..$87).
        r#"MEMORY {
    ROM0: start = $808000, size = $008000, fill = yes, fillval = $00;
    ROM1: start = $818000, size = $008000, fill = yes, fillval = $00;
    ROM2: start = $828000, size = $008000, fill = yes, fillval = $00;
    ROM3: start = $838000, size = $008000, fill = yes, fillval = $00;
    ROM4: start = $848000, size = $008000, fill = yes, fillval = $00;
    ROM5: start = $858000, size = $018000, fill = yes, fillval = $00;
}
SEGMENTS {
    CODE:    load = ROM0, type = ro;
    RODATA:  load = ROM0, type = ro;
    STORY:   load = ROM0, type = ro;
    HEADER:  load = ROM0, start = $80FFC0, type = ro;
    VECTORS: load = ROM0, start = $80FFE4, type = ro;
    CHR1:    load = ROM1, type = ro;
    CHR2:    load = ROM2, type = ro;
    SPC:     load = ROM3, type = ro;
    LEVELS:  load = ROM4, type = ro;
}
"#.to_string()
    }
}

/// Patch the SNES internal header checksum and complement (`checksum ^ comp == $FFFF`) in-place.
pub fn patch_snes_checksum(rom: &mut [u8], mapper: &str) -> u16 {
    let hdr_off = if mapper == "hirom" { 0xFFDC } else { 0x7FDC };
    rom[hdr_off] = 0xFF;
    rom[hdr_off + 1] = 0xFF;
    rom[hdr_off + 2] = 0x00;
    rom[hdr_off + 3] = 0x00;
    let sum: u32 = rom.iter().map(|&b| b as u32).sum();
    let checksum = (sum & 0xFFFF) as u16;
    let complement = checksum ^ 0xFFFF;
    rom[hdr_off] = (complement & 0xFF) as u8;
    rom[hdr_off + 1] = (complement >> 8) as u8;
    rom[hdr_off + 2] = (checksum & 0xFF) as u8;
    rom[hdr_off + 3] = (checksum >> 8) as u8;
    checksum
}

/// Pure-Rust SHA-256 hex digest (zero external crypto dependencies, matching makeNES).
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64) * 8;
    let mut msg = data.to_vec();
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes(chunk[i * 4..i * 4 + 4].try_into().unwrap());
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut s = String::with_capacity(64);
    for word in h {
        let _ = write!(s, "{word:08x}");
    }
    s
}

/// Native stage encodings are mutually exclusive. No missing/foreign map
/// representation can fall through to a generic grid when a format is added.
enum PreparedMaps {
    RowMajor,
    Mode7(Vec<crate::race::Track>),
    Vertical(Vec<Vec<u8>>),
}

impl PreparedMaps {
    fn stage_grid<'a>(&'a self, level: &'a Level, index: usize) -> &'a [u8] {
        match self {
            Self::RowMajor => &level.grid,
            Self::Mode7(_) => &[0],
            Self::Vertical(maps) => &maps[index],
        }
    }
}

/// Compiler-validated campaign data, shared with the MCP static preflight.
pub(crate) struct PreparedCampaign {
    pub spec: GameSpec,
    pub levels: Vec<Level>,
    engine: &'static NativeEngine,
    maps: PreparedMaps,
    pub level_issues: Vec<level::LevelIssue>,
    pub story_issues: Vec<story::StoryIssue>,
}

/// Resolve generated or authored levels and enforce the same native map rules as a build.
pub(crate) fn prepare_campaign(
    spec: &GameSpec,
    levels_override: Option<&[Level]>,
) -> Result<PreparedCampaign, String> {
    let (effective, levels) = if let Some(lvls) = levels_override {
        spec.validate()?;
        (spec.clone(), lvls.to_vec())
    } else {
        crate::campaign::generate(spec)?
    };
    let spec = &effective;
    let engine = crate::engine::require(&spec.genre)?;
    // Overrides determine the campaign length, but must still fit the mapper and WRAM layout.
    let max_levels = usize::from(crate::engine::mapper_stage_limit(&spec.mapper));
    if levels.is_empty() || levels.len() > max_levels {
        return Err(format!("level count must be 1..={max_levels} for mapper '{}'", spec.mapper));
    }
    for (i, lvl) in levels.iter().enumerate() {
        if !(16..=engine.max_width()).contains(&lvl.width)
            || lvl.height != level::LEVEL_HEIGHT
            || lvl.grid.len() != lvl.width * lvl.height
            || lvl.grid.iter().any(|&tile| tile as usize >= art::MT_COUNT)
            || lvl.start.0 as usize >= lvl.width || lvl.start.1 as usize >= lvl.height
            || lvl.exit.0 as usize >= lvl.width || lvl.exit.1 as usize >= lvl.height
            || lvl.entities.iter().any(|e| e.x as usize >= lvl.width || e.y as usize >= lvl.height
                || !(level::ENT_WALKER..=level::ENT_MOVING).contains(&e.kind))
            || (engine.map_layout == MapLayout::RoomGrid && !lvl.width.is_multiple_of(16))
        {
            return Err(format!("level {} has invalid dimensions, tile IDs, or spawn coordinates", i + 1));
        }
        if lvl.entities.iter().filter(|e| e.kind == level::ENT_BOSS).count() != usize::from(lvl.has_boss)
            || lvl.entities.iter().skip(16).any(|e| e.kind == level::ENT_BOSS) {
            return Err(format!("level {} requires exactly one in-pool boss when has_boss is set", i + 1));
        }
        if lvl.entities.len() > 16 {
            return Err(format!("level {} has {} entities; the native active slot limit is 16", i + 1, lvl.entities.len()));
        }
    }
    for (i, lvl) in levels.iter().enumerate().filter(|_| engine.map_layout == MapLayout::ShmupGrid) {
        level::validate_shmup_level(lvl, stage::resolve_stage_goal(spec, i)).map_err(|e| format!("stage {}: {e}", i + 1))?;
    }
    for ov in &spec.stage_overrides {
        if ov.stage as usize > levels.len() {
            return Err(format!("stage_override {} exceeds built campaign length {}", ov.stage, levels.len()));
        }
    }
    for (i, lvl) in levels.iter().enumerate() {
        let goal = stage::resolve_stage_goal(spec, i);
        let available = lvl.grid.iter().filter(|&&t| t == art::MT_ITEM || (engine.map_layout == MapLayout::RoomGrid && t == art::MT_CHEST)).count();
        if goal as usize > available {
            return Err(format!("stage {} pickup_goal {goal} exceeds {available} authored pickups", i + 1));
        }
    }
    stage::validate_progression_levels(spec, &levels)?;
    let maps = match engine.map_layout {
        MapLayout::Mode7Track => PreparedMaps::Mode7(
            levels.iter().enumerate().map(|(i, lvl)| crate::race::compile_track(lvl)
                .map_err(|e| format!("stage {}: {e}", i + 1))).collect::<Result<Vec<_>, _>>()?
        ),
        MapLayout::VerticalRunGun => {
            if levels.len() > usize::from(engine.stage_limit(&spec.mapper)) { return Err("run-and-gun supports at most eight stages".into()); }
            PreparedMaps::Vertical(levels.iter().enumerate().map(|(i,lvl)| crate::run_gun::compile_map_with_goal(lvl, stage::resolve_stage_goal(spec,i))
                .map_err(|e| format!("stage {}: {e}",i+1))).collect::<Result<Vec<_>, _>>()?)
        }
        MapLayout::FightingArena | MapLayout::BrawlerBelt | MapLayout::SportsArena => {
            if levels.len() > usize::from(engine.stage_limit(&spec.mapper)) { return Err("arcade engines support at most eight stages".into()); }
            for (i, lvl) in levels.iter().enumerate() {
                crate::arcade::validate_map(engine.map_layout,lvl,stage::resolve_stage_goal(spec,i)).map_err(|e| format!("stage {}: {e}", i+1))?;
            }
            PreparedMaps::RowMajor
        }
        MapLayout::TacticsGrid => {
            if levels.len() > usize::from(engine.stage_limit(&spec.mapper)) { return Err("tactics supports at most eight stages".into()); }
            for (i, lvl) in levels.iter().enumerate() {
                crate::tactics::validate_map(lvl, stage::resolve_stage_goal(spec,i)).map_err(|e| format!("stage {}: {e}", i+1))?;
            }
            PreparedMaps::RowMajor
        }
        MapLayout::TurnBasedRoom => {
            if levels.len() > usize::from(engine.stage_limit(&spec.mapper)) { return Err("jrpg supports at most eight stages".into()); }
            for (i, lvl) in levels.iter().enumerate() {
                crate::jrpg::validate_map(lvl, stage::resolve_stage_goal(spec,i)).map_err(|e| format!("stage {}: {e}", i+1))?;
            }
            PreparedMaps::RowMajor
        }
        MapLayout::PlatformerGrid | MapLayout::RoomGrid | MapLayout::ShmupGrid => PreparedMaps::RowMajor,
    };
    let goals: Vec<_> = (0..levels.len()).map(|i| stage::resolve_stage_goal(spec, i)).collect();
    let level_issues = level::lint_levels_with_goals(&levels, &spec.genre, &goals);
    let story_issues = story::analyze_story_graph(spec);
    Ok(PreparedCampaign { spec: effective, levels, engine, maps, level_issues, story_issues })
}

/// Build a complete deterministic SNES `.sfc` ROM + `.dbg` symbol map from a validated `GameSpec`.
pub fn build_rom(
    spec: &GameSpec,
    levels_override: Option<&[Level]>,
    music_override: Option<&music::MusicSpec>,
    assets_override: Option<&AssetOverrides>,
    keep_source: Option<&Path>,
) -> Result<BuildOutput, String> {
    let PreparedCampaign { spec: effective, levels, engine, maps, level_issues, story_issues } =
        prepare_campaign(spec, levels_override)?;
    let spec = &effective;
    let level_widths: Vec<usize> = levels.iter().map(|l| l.width).collect();

    let item = spec.collectibles.first().map(String::as_str).unwrap_or("gem");
    let packed = art::pack_assets_for_genre(stage::resolve_stage_theme(spec, 0), &spec.genre, &spec.player.sprite, &spec.enemies, item, assets_override, None)?;
    if packed.bg1_tiles_used > spec.tile_budget as usize {
        return Err(format!("BG1 tile count {} exceeds tile_budget {}", packed.bg1_tiles_used, spec.tile_budget));
    }

    let def_music = music::default_music_spec(&spec.genre);
    let music_spec = music_override.or(spec.music.as_ref()).unwrap_or(&def_music);
    let compiled_music = music::compile_music(music_spec, Some(spec.audio.echo_reverb))?;
    let compiled_spc = spc::compile_spc_with_pan(&compiled_music, compiled_music.echo, compiled_music.echo_feedback, spec.audio.stereo_pan)?;

    // Build config.inc (pure numeric constants).
    let mut cfg_inc = String::new();
    let _ = writeln!(cfg_inc, "LEVEL_COUNT = {}", levels.len());
    let _ = writeln!(cfg_inc, "DIALOG_COUNT = {}", spec.dialogues.len());
    let _ = writeln!(cfg_inc, "CUTSCENE_COUNT = {}", spec.cutscenes.len());
    let _ = writeln!(cfg_inc, "ENDING_COUNT = {}", spec.endings.len());
    let _ = writeln!(cfg_inc, "CFG_HDMA_GRADIENT = {}", spec.video.hdma_gradient as u8);
    let _ = writeln!(cfg_inc, "CFG_PARALLAX = {}", spec.video.parallax as u8);
    let _ = writeln!(cfg_inc, "CFG_COLOR_MATH = {}", spec.video.color_math as u8);
    let _ = writeln!(cfg_inc, "CFG_MOSAIC = {}", spec.video.mosaic_transitions as u8);
    let _ = writeln!(cfg_inc, "CFG_SPRITE_BUDGET = {}", spec.sprite_budget);
    let _ = writeln!(cfg_inc, "CFG_FIGHTING = {}", (engine.map_layout == MapLayout::FightingArena) as u8);
    let _ = writeln!(cfg_inc, "CFG_BRAWLER = {}", (engine.map_layout == MapLayout::BrawlerBelt) as u8);
    let _ = writeln!(cfg_inc, "CFG_SPORTS = {}", (engine.map_layout == MapLayout::SportsArena) as u8);
    let _ = writeln!(cfg_inc, "CFG_TACTICS = {}", (engine.map_layout == MapLayout::TacticsGrid) as u8);
    let _ = writeln!(cfg_inc, "CFG_JRPG = {}", (engine.map_layout == MapLayout::TurnBasedRoom) as u8);
    let _ = writeln!(cfg_inc, "CFG_RUN_GUN = {}", (engine.map_layout == MapLayout::VerticalRunGun) as u8);
    let _ = writeln!(cfg_inc, "CFG_RACER = {}", (engine.map_layout == MapLayout::Mode7Track) as u8);
    let _ = writeln!(cfg_inc, "CFG_SHMUP = {}", (engine.map_layout == MapLayout::ShmupGrid) as u8);
    let _ = writeln!(cfg_inc, "CFG_SRAM = {}", spec.sram as u8);
    let _ = writeln!(cfg_inc, "SPC_CHUNK_COUNT = {}", compiled_spc.chunks.len());
    let _ = writeln!(cfg_inc, "SPC_ENTRY_LO = ${:02X}", compiled_spc.entry_pc & 0xFF);
    let _ = writeln!(cfg_inc, "SPC_ENTRY_HI = ${:02X}", compiled_spc.entry_pc >> 8);
    rules::emit_rules_inc(&mut cfg_inc, spec);
    Mechanics::emit_inc(&mut cfg_inc, spec.mechanics.as_ref());

    // Build data.inc (safe hex bytes only, zero injection risk).
    let mut data_inc = String::new();
    data_inc.push_str(".segment \"STORY\"\n");
    story::emit_story_asm(&mut data_inc, spec)?;

    // Metatile tilemap table (8 bytes per metatile: TL, TR, BL, BR u16 LE).
    let mut mt_bytes = Vec::with_capacity(packed.mt_tiles.len() * 8);
    for quad in &packed.mt_tiles {
        for &entry in quad {
            mt_bytes.push((entry & 0xFF) as u8);
            mt_bytes.push((entry >> 8) as u8);
        }
    }
    data_inc.push_str(".segment \"CHR1\"\n");
    format_bytes(&mut data_inc, "BG1_CHR_DATA", &packed.bg1_chr);
    format_bytes(&mut data_inc, "BG2_CHR_DATA", &packed.bg2_chr);
    format_bytes(&mut data_inc, "BG2_MAP_DATA", &packed.bg2_map);
    format_bytes(&mut data_inc, "BG3_CHR_DATA", &packed.bg3_chr);

    data_inc.push_str(".segment \"CHR2\"\n");
    format_bytes(&mut data_inc, "OBJ_CHR_DATA", &packed.obj_chr);
    format_bytes(&mut data_inc, "CGRAM_DATA", &packed.cgram);
    format_bytes(&mut data_inc, "HDMA_SKY_DATA", &packed.hdma_sky);
    format_bytes(&mut data_inc, "MT_TILES", &mt_bytes);

    // Palette and HDMA tables share the CHR2 bank. Deduplicate themes; tile layouts
    // and imported OBJ palettes are stable across stage boundaries.
    let mut themes = Vec::new();
    let mut visual_indices = Vec::new();
    for i in 0..levels.len() {
        let theme = stage::resolve_stage_theme(spec, i);
        let idx = if let Some(idx) = themes.iter().position(|&t| t == theme) {
            idx
        } else {
            themes.push(theme);
            themes.len() - 1
        };
        visual_indices.push(idx as u8);
    }
    for (i, name) in themes.iter().enumerate().skip(1) {
        let theme = art::find_theme(name);
        let mut colors = art::build_cgram_palette(theme);
        if engine.map_layout == MapLayout::Mode7Track { crate::race::apply_palette(theme, &mut colors); }
        if let Some(player_palette) = assets_override.and_then(|ov| ov.player_palette) {
            colors[128..144].copy_from_slice(&player_palette);
        }
        format_bytes(&mut data_inc, &format!("CGRAM_STAGE_{i}"), &crate::palette::encode_cgram(&colors));
        format_bytes(&mut data_inc, &format!("HDMA_STAGE_{i}"), &crate::palette::build_hdma_sky_gradient(theme.sky_stops));
    }
    data_inc.push_str("STAGE_CGRAM_PTR: .addr CGRAM_DATA");
    for i in 1..themes.len() { let _ = write!(data_inc, ", CGRAM_STAGE_{i}"); }
    data_inc.push('\n');
    data_inc.push_str("STAGE_HDMA_PTR: .addr HDMA_SKY_DATA");
    for i in 1..themes.len() { let _ = write!(data_inc, ", HDMA_STAGE_{i}"); }
    data_inc.push('\n');

    // SPC700 chunk descriptor table in Bank $83 / $C3.
    let mut spc_blob = Vec::new();
    for ch in &compiled_spc.chunks {
        let len = ch.data.len() as u16;
        spc_blob.push((ch.addr & 0xFF) as u8);
        spc_blob.push((ch.addr >> 8) as u8);
        spc_blob.push((len & 0xFF) as u8);
        spc_blob.push((len >> 8) as u8);
        spc_blob.extend_from_slice(&ch.data);
    }
    data_inc.push_str(".segment \"SPC\"\n");
    format_bytes(&mut data_inc, "SPC_CHUNK_TABLE", &spc_blob);

    // Level data in Bank $84 / $C4.
    data_inc.push_str(".segment \"LEVELS\"\n");
    let widths: Vec<u8> = levels.iter().map(|l| l.width as u8).collect();
    let sx: Vec<u8> = levels.iter().map(|l| l.start.0).collect();
    let sy: Vec<u8> = levels.iter().map(|l| l.start.1).collect();
    let hb: Vec<u8> = levels.iter().map(|l| l.has_boss as u8).collect();
    let ec: Vec<u8> = levels.iter().map(|l| l.entities.len().min(16) as u8).collect();
    let songs: Vec<u8> = (0..levels.len()).map(|i| stage::resolve_stage_song(spec, i)).collect();
    format_bytes(&mut data_inc, "STAGE_WIDTH", &widths);
    format_bytes(&mut data_inc, "STAGE_START_X", &sx);
    format_bytes(&mut data_inc, "STAGE_START_Y", &sy);
    format_bytes(&mut data_inc, "STAGE_HAS_BOSS", &hb);
    format_bytes(&mut data_inc, "STAGE_ENT_CNT", &ec);
    format_bytes(&mut data_inc, "STAGE_SONG", &songs);
    format_bytes(&mut data_inc, "STAGE_VISUAL", &visual_indices);
    let goals: Vec<u8> = (0..levels.len()).map(|i| stage::resolve_stage_goal(spec, i)).collect();
    let enemy_hp: Vec<u8> = (0..levels.len()).map(|i| stage::resolve_enemy_hp(spec, i)).collect();
    let drop_through: Vec<u8> = (0..levels.len()).map(|i| stage::resolve_drop_through(spec, i) as u8).collect();
    format_bytes(&mut data_inc, "STAGE_GOAL", &goals);
    format_bytes(&mut data_inc, "STAGE_ENEMY_HP", &enemy_hp);
    format_bytes(&mut data_inc, "STAGE_DROP", &drop_through);
    let relic_goals: Vec<u8> = (0..levels.len()).map(|i| stage::resolve_relic_goal(spec, i)).collect();
    format_bytes(&mut data_inc, "STAGE_RELIC_GOAL", &relic_goals);
    if engine.map_layout == MapLayout::VerticalRunGun {
        for i in 0..levels.len() {
            let default = format!("ZONE {}", i+1);
            let name = spec.stage_overrides.iter().find(|ov| ov.stage as usize == i+1)
                .and_then(|ov| ov.name.as_deref()).unwrap_or(&default);
            let mut bytes = name.to_ascii_uppercase().into_bytes();
            bytes.push(0);
            format_bytes(&mut data_inc, &format!("RG_STAGE_NAME_{i}"), &bytes);
        }
        let names = (0..levels.len()).map(|i| format!("RG_STAGE_NAME_{i}")).collect::<Vec<_>>().join(", ");
        let _ = writeln!(data_inc, "RG_STAGE_NAME_PTR: .addr {names}");
    }
    for (i, lvl) in levels.iter().enumerate() {
        format_bytes(&mut data_inc, &format!("STAGE_GRID_{i}"), maps.stage_grid(lvl, i));
        let mut eb = Vec::new();
        for e in lvl.entities.iter().take(16) {
            eb.push(if e.kind == level::ENT_WALKER { stage::resolve_enemy_kind(spec, i) } else { e.kind });
            eb.push(e.x);
            eb.push(e.y);
        }
        if eb.is_empty() {
            eb.push(0);
        }
        format_bytes(&mut data_inc, &format!("STAGE_ENT_{i}"), &eb);
    }
    let _ = write!(data_inc, "STAGE_GRID_PTR: .addr ");
    for i in 0..levels.len() {
        if i > 0 { data_inc.push_str(", "); }
        let _ = write!(data_inc, "STAGE_GRID_{i}");
    }
    data_inc.push('\n');
    let _ = write!(data_inc, "STAGE_ENT_PTR: .addr ");
    for i in 0..levels.len() {
        if i > 0 { data_inc.push_str(", "); }
        let _ = write!(data_inc, "STAGE_ENT_{i}");
    }
    data_inc.push('\n');

    if let PreparedMaps::Mode7(tracks) = &maps {
        let limits: Vec<u8> = levels.iter().enumerate().flat_map(|(i, l)| crate::race::time_limit(spec, i, l.width).to_le_bytes()).collect();
        format_bytes(&mut data_inc, "RACE_LIMIT", &limits);
        format_bytes(&mut data_inc, "RACE_TILE_PIXELS", &crate::race::road_tiles());
        format_bytes(&mut data_inc, "RACE_PERSPECTIVE", &crate::race::perspective());
        // Direct HDMA channel 4: display OBJ over sky, then BG1+OBJ below horizon.
        format_bytes(&mut data_inc, "RACE_HORIZON", &[56, 0x10, 127, 0x11, 41, 0x11, 0]);
        for (i, track) in tracks.iter().enumerate() {
            format_bytes(&mut data_inc, &format!("RACE_CENTER_{i}"), &track.centers);
            format_bytes(&mut data_inc, &format!("RACE_FLAGS_{i}"), &track.flags);
        }
        for (label, prefix) in [("RACE_CENTER_PTR", "RACE_CENTER"), ("RACE_FLAGS_PTR", "RACE_FLAGS")] {
            let _ = writeln!(data_inc, "{label}: .addr {}", (0..tracks.len()).map(|i| format!("{prefix}_{i}")).collect::<Vec<_>>().join(", "));
        }
    }

    // SNES 21-byte space-padded internal header title.
    let mut hdr_title = [b' '; 21];
    for (dst, &b) in hdr_title.iter_mut().zip(spec.title.as_bytes().iter()) {
        *dst = b;
    }
    let map_mode: u8 = if spec.mapper == "hirom" { 0x31 } else { 0x30 }; // FastROM LoROM / HiROM
    let cart_type: u8 = if spec.sram { 0x02 } else { 0x00 }; // ROM + RAM + Battery
    let rom_size_code: u8 = if spec.mapper == "hirom" { 0x09 } else { 0x08 }; // 512 KB / 256 KB
    let sram_size_code: u8 = if spec.sram { 0x03 } else { 0x00 }; // 8 KB SRAM

    data_inc.push_str(".segment \"HEADER\"\n");
    format_bytes(&mut data_inc, "SNES_HDR_TITLE", &hdr_title);
    let _ = writeln!(
        data_inc,
        "    .byte ${map_mode:02X}, ${cart_type:02X}, ${rom_size_code:02X}, ${sram_size_code:02X}, $01, $00, $00"
    );
    data_inc.push_str("    .word $FFFF, $0000\n");
    data_inc.push_str(".segment \"VECTORS\"\n");
    data_inc.push_str("    .word $0000, $0000\n");
    data_inc.push_str("    .word .loword(irq_handler)\n");
    data_inc.push_str("    .word .loword(nmi_handler)\n");
    data_inc.push_str("    .word $0000\n");
    data_inc.push_str("    .word .loword(irq_handler)\n");
    data_inc.push_str("    .word $0000, $0000\n");
    data_inc.push_str("    .word $0000, $0000\n");
    data_inc.push_str("    .word .loword(irq_handler)\n");
    data_inc.push_str("    .word $0000\n");
    data_inc.push_str("    .word .loword(reset_handler)\n");
    data_inc.push_str("    .word .loword(irq_handler)\n");

    let dir = crate::make_private_temp_dir("makesnes")?;
    let engine_src = engine.runtime_source;
    let cfg_txt = make_linker_cfg(&spec.mapper);

    fs::write(dir.join("game.s"), engine_src).map_err(crate::io_err)?;
    fs::write(dir.join("snes_registers.inc"), SNES_REGS_INC).map_err(crate::io_err)?;
    fs::write(dir.join("snes_runtime.inc"), SNES_RUNTIME_INC).map_err(crate::io_err)?;
    fs::write(dir.join("spc_boot.inc"), SPC_BOOT_INC).map_err(crate::io_err)?;
    fs::write(dir.join("story_runtime.inc"), STORY_RUNTIME_INC).map_err(crate::io_err)?;
    fs::write(dir.join("shmup.inc"), SHMUP_INC).map_err(crate::io_err)?;
    fs::write(dir.join("enemy_runtime.inc"), ENEMY_RUNTIME_INC).map_err(crate::io_err)?;
    fs::write(dir.join("boss_runtime.inc"), BOSS_RUNTIME_INC).map_err(crate::io_err)?;
    fs::write(dir.join("arcade_runtime.inc"), ARCADE_RUNTIME_INC).map_err(crate::io_err)?;
    fs::write(dir.join("tactics_runtime.inc"), TACTICS_RUNTIME_INC).map_err(crate::io_err)?;
    fs::write(dir.join("jrpg_runtime.inc"), JRPG_RUNTIME_INC).map_err(crate::io_err)?;
    fs::write(dir.join("mechanics.inc"), MECHANICS_INC).map_err(crate::io_err)?;
    fs::write(dir.join("config.inc"), &cfg_inc).map_err(crate::io_err)?;
    fs::write(dir.join("data.inc"), &data_inc).map_err(crate::io_err)?;
    fs::write(dir.join("linker.cfg"), &cfg_txt).map_err(crate::io_err)?;

    let mut ca = Command::new("ca65");
    ca.args(["--cpu", "65816", "-g"]);
    if spec.mapper == "hirom" {
        ca.args(["-D", "HIROM=1"]);
    }
    let ca_out = ca.arg(dir.join("game.s")).arg("-o").arg(dir.join("game.o")).output().map_err(crate::io_err)?;
    if !ca_out.status.success() {
        let err = String::from_utf8_lossy(&ca_out.stderr).to_string();
        let _ = fs::remove_dir_all(&dir);
        return Err(format!("ca65 failed:\n{err}"));
    }

    let ld_out = Command::new("ld65").arg("-C").arg(dir.join("linker.cfg")).arg("--dbgfile").arg(dir.join("game.dbg")).arg(dir.join("game.o")).arg("-o").arg(dir.join("game.sfc")).output().map_err(crate::io_err)?;
    if !ld_out.status.success() {
        let err = String::from_utf8_lossy(&ld_out.stderr).to_string();
        let _ = fs::remove_dir_all(&dir);
        return Err(format!("ld65 failed:\n{err}"));
    }

    let mut rom = fs::read(dir.join("game.sfc")).map_err(crate::io_err)?;
    let dbg = fs::read_to_string(dir.join("game.dbg")).map_err(crate::io_err)?;
    if let Some(src_dir) = keep_source {
        fs::create_dir_all(src_dir).map_err(crate::io_err)?;
        for name in ["game.s", "config.inc", "data.inc", "linker.cfg", "snes_registers.inc", "snes_runtime.inc", "spc_boot.inc", "story_runtime.inc", "mechanics.inc", "shmup.inc", "boss_runtime.inc", "enemy_runtime.inc", "jrpg_runtime.inc", "tactics_runtime.inc", "arcade_runtime.inc"] {
            let _ = fs::copy(dir.join(name), src_dir.join(name));
        }
    }
    let _ = fs::remove_dir_all(&dir);

    let checksum = patch_snes_checksum(&mut rom, &spec.mapper);
    let sha256 = sha256_hex(&rom);
    Ok(BuildOutput {
        rom,
        dbg,
        sha256,
        bg1_tiles: packed.bg1_tiles_used,
        obj_tiles: packed.obj_tiles_used,
        levels: levels.len(),
        mapper: spec.mapper.clone(),
        genre: spec.genre.clone(),
        spc_bytes: spc_blob.len(),
        level_issues,
        story_issues,
        level_widths,
        checksum,
    })
}
