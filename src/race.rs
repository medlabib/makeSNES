//! Compact authored Mode 7 point-to-point tracks. The 14-row grid is transposed:
//! columns are 8-pixel longitudinal slices, rows are lateral centrelines.
use crate::{art, level::{Level, LEVEL_HEIGHT, MAX_LEVEL_WIDTH}, spec::GameSpec};
use crate::palette::rgb_to_bgr555;

/// Each course uses the same 128x128 Mode 7 map. The runtime expands one
/// centre/flag pair per row during the intentional forced-blank stage upload.
pub struct Track {
    pub centers: [u8; 128],
    pub flags: [u8; 128],
}

pub fn generate(stage: usize, screens: u8, seed: u64) -> Level {
    let width = (screens as usize * 16).clamp(32, MAX_LEVEL_WIDTH);
    let mut l = Level { width, height: LEVEL_HEIGHT, grid: vec![art::MT_EMPTY; width * LEVEL_HEIGHT],
        start: (0, 7), exit: ((width - 1) as u8, 7), entities: vec![], has_boss: false };
    let amplitude = (2 + stage.min(2)) as i32;
    // Paired seeds mirror the same track; higher bits change bend rhythm,
    // the first bend's approach, and boost spacing. Seed 0/1 keep the
    // original profile, and authored tracks never pass through this function.
    let variant = seed >> 1;
    let period = (12 - stage.min(3) * 2) as i32 + (variant % 3) as i32;
    let phase = ((variant / 3) % period as u64) as i32;
    let boost_interval = 17 + (variant / 9 % 4) as usize;
    let boost_offset = 9 + (variant / 36 % 4) as usize;
    let direction = if (seed.wrapping_add(stage as u64) & 1) == 0 { 1 } else { -1 };
    for x in 1..width {
        // Gradual changes: no adjacent centreline jumps greater than one tile.
        let t = ((x as i32 + phase) / period) % (amplitude * 4);
        let wave = if t <= amplitude { t } else if t <= amplitude * 3 { amplitude * 2 - t } else { t - amplitude * 4 };
        let row = (7 + wave * direction) as usize;
        if x == width - 1 {
            l.exit = (x as u8, row as u8);
            l.set(x, row, art::MT_EXIT);
        } else {
            l.set(x, row, if x % boost_interval == boost_offset { art::MT_ITEM } else { art::MT_DECOR_ARCH });
        }
    }
    l
}

pub fn compile_track(lvl: &Level) -> Result<Track, String> {
    if !(32..=MAX_LEVEL_WIDTH).contains(&lvl.width) || lvl.height != LEVEL_HEIGHT
        || lvl.grid.len() != lvl.width * lvl.height || lvl.start.0 != 0
        || lvl.exit.0 as usize != lvl.width - 1 || lvl.has_boss || !lvl.entities.is_empty() {
        return Err("racer requires 32..128 columns, P in column 0, X in the last column, and no combat entities".into());
    }
    let mut centers = [64; 128];
    let mut flags = [0; 128];
    for x in 0..lvl.width {
        let mut lane = None;
        for y in 0..LEVEL_HEIGHT {
            let tile = lvl.get(x, y);
            let start = (x as u8, y as u8) == lvl.start;
            let finish = (x as u8, y as u8) == lvl.exit;
            if start || finish || matches!(tile, art::MT_DECOR_ARCH | art::MT_ITEM) {
                if lane.is_some() || !(2..=11).contains(&y)
                    || (start && tile != art::MT_EMPTY) || (finish && tile != art::MT_EXIT) {
                    return Err(format!("racer column {x} must contain exactly one centre in rows 2..11"));
                }
                lane = Some(y);
                flags[x] = if start || finish { 2 } else if tile == art::MT_ITEM { 1 } else { 0 };
            } else if tile != art::MT_EMPTY {
                return Err(format!("racer column {x} has unsupported terrain; use ., c, o, P, X"));
            }
        }
        let y = lane.ok_or_else(|| format!("racer column {x} has no centre marker"))?;
        centers[x] = (57 + y) as u8;
        if x > 0 && centers[x].abs_diff(centers[x - 1]) > 1 {
            return Err(format!("racer column {x} changes centre by more than one tile"));
        }
    }
    let last = centers[lvl.width - 1];
    centers[lvl.width..].fill(last);
    Ok(Track { centers, flags })
}

/// Avoid advertising unsupported combat or dialogue scripting in race specs.
pub fn validate_spec(spec: &GameSpec) -> Result<(), String> {
    if !spec.enemies.is_empty() || !spec.collectibles.is_empty()
        || spec.mechanics.is_some() || spec.room_cols.is_some() || !spec.dialogues.is_empty()
        || !spec.cutscenes.is_empty() || !spec.endings.is_empty()
        || spec.stage_overrides.iter().any(|o| o.enemy_behavior.is_some() || o.enemy_hp.is_some()
            || o.pickup_goal.is_some() || o.drop_through.is_some()) {
        return Err("mode7-racer supports theme/song/race_time_limit stage overrides, title and ending text, not combat mechanics, enemies/collectibles, or scripted dialogs".into());
    }
    if let Some(r) = &spec.rules {
        if r.lives.is_some() || r.player_hp.is_some() || r.player_mp.is_some()
            || r.win_score_thousands.is_some() || r.gravity.is_some() || r.jump_power.is_some()
            || r.coyote_frames.is_some() || r.jump_buffer_frames.is_some() || r.dash_speed.is_some()
            || r.speed_preset.is_some() || r.magic_cost.is_some() {
            return Err("mode7-racer rules currently support difficulty only".into());
        }
    }
    Ok(())
}

/// Explicit stage clocks take precedence over the track-length/difficulty default.
pub fn time_limit(spec: &GameSpec, stage: usize, width: usize) -> u16 {
    let grace = match spec.rules.as_ref().and_then(|r| r.difficulty.as_deref()) {
        Some("easy") => 192,
        Some("hard") => 64,
        _ => 128,
    };
    spec.stage_overrides.iter().find(|o| o.stage as usize == stage + 1)
        .and_then(|o| o.race_time_limit).unwrap_or(width as u16 * 4 + grace)
}

/// 8bpp Mode 7 pixel bytes, not planar 4bpp. Tile IDs match mode7_racer.s.
/// Tile 0 mirrors tile 1 grass so M7SEL=$C0 fills beyond-map horizon lines seamlessly.
pub fn road_tiles() -> Vec<u8> {
    let mut tiles = vec![0; 8 * 64];
    for y in 0..8 {
        for x in 0..8 {
            let i = y * 8 + x;
            let grass = if (x + y * 3) % 7 == 0 { 34 } else { 33 };
            tiles[i] = grass;
            tiles[64 + i] = grass;
            tiles[128 + i] = if (x * 3 + y) % 11 == 0 { 36 } else { 35 };
            tiles[192 + i] = if x < 2 { 33 } else if x < 5 { if y < 4 { 37 } else { 38 } } else { 35 };
            tiles[256 + i] = if x > 5 { 33 } else if x > 2 { if y < 4 { 37 } else { 38 } } else { 35 };
            tiles[320 + i] = if x == 3 || x == 4 { 37 } else { 35 };
            tiles[384 + i] = if (x / 4 + y / 4) % 2 == 0 { 37 } else { 39 };
            tiles[448 + i] = if (x + y) % 4 < 2 { 40 } else { 41 };
        }
    }
    tiles
}

/// Reserve a stable opaque road palette, with shoulders following the stage theme.
pub fn apply_palette(theme: &art::Theme, colors: &mut [u16; 256]) {
    let c = rgb_to_bgr555;
    colors[33] = theme.bg1_ground[4];
    colors[34] = theme.bg1_ground[7];
    colors[35..42].copy_from_slice(&[c(48, 52, 68), c(64, 68, 84), c(248, 244, 232),
        c(224, 64, 76), c(20, 24, 36), c(40, 216, 224), c(16, 104, 136)]);
}

/// Direct HDMA mode-2 table: two writes to the same M7A/M7D register.
/// Top 56 scanlines are sky; ground uses a monotonic reciprocal scale.
pub fn perspective() -> Vec<u8> {
    let mut table = vec![56, 0, 1];
    for (start, count) in [(56, 100), (156, 68)] {
        table.push(0x80 | count as u8);
        for y in start..start + count {
            let scale = (32768u16 / (y as u16 - 32)).max(128);
            table.extend_from_slice(&scale.to_le_bytes());
        }
    }
    table.push(0);
    table
}
