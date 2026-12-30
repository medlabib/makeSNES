//! SNES 16x16 metatile level representation (14 visible rows x up to 128 columns (192 for run-and-gun)),
//! ASCII/JSON parsers, deterministic campaign generator, and static reachability linter.
use crate::art;
use crate::engine::MapLayout;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, VecDeque};

pub const LEVEL_HEIGHT: usize = 14;
pub const MAX_LEVEL_WIDTH: usize = 128;
/// Run-and-gun alone uses a 16-column vertical metatile grid in its own WRAM range.
pub const MAX_RUN_GUN_WIDTH: usize = 192;

pub fn max_width_for_genre(genre: &str) -> usize {
    crate::engine::find(genre).map_or(MAX_LEVEL_WIDTH, crate::engine::NativeEngine::max_width)
}

// Entity spawn types shared with 65C816 engines.
pub const ENT_WALKER: u8 = 1;
pub const ENT_FLYER: u8 = 2;
pub const ENT_JUMPER: u8 = 3;
pub const ENT_TURRET: u8 = 4;
pub const ENT_BOSS: u8 = 5;
pub const ENT_NPC: u8 = 6;
pub const ENT_KEY: u8 = 7;
pub const ENT_ITEM: u8 = 8;
pub const ENT_MOVING: u8 = 9;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct EntitySpawn {
    pub kind: u8,
    pub x: u8, // metatile col
    pub y: u8, // metatile row
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Level {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<u8>, // width * height, row-major metatile IDs
    pub start: (u8, u8),
    pub exit: (u8, u8),
    pub entities: Vec<EntitySpawn>,
    pub has_boss: bool,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct LevelIssue {
    pub level: usize,
    pub severity: String,
    pub message: String,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
struct LevelJson {
    width: usize,
    height: usize,
    grid: Vec<u8>,
    start: [u8; 2],
    exit: [u8; 2],
    #[serde(default)]
    entities: Vec<EntitySpawn>,
}

impl Level {
    pub fn get(&self, x: usize, y: usize) -> u8 {
        if x < self.width && y < self.height {
            self.grid[y * self.width + x]
        } else {
            art::MT_EMPTY
        }
    }

    pub fn set(&mut self, x: usize, y: usize, mt: u8) {
        if x < self.width && y < self.height {
            self.grid[y * self.width + x] = mt;
        }
    }

    pub fn to_ascii(&self, genre: &str) -> String {
        let mut out = String::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let ch = if (x as u8, y as u8) == self.start {
                    'P'
                } else if (x as u8, y as u8) == self.exit {
                    'X'
                } else if let Some(ent) = self.entities.iter().find(|e| e.x as usize == x && e.y as usize == y) {
                    match ent.kind {
                        ENT_WALKER => 'E',
                        ENT_FLYER => 'F',
                        ENT_JUMPER => 'J',
                        ENT_TURRET => 'T',
                        ENT_BOSS => 'G',
                        ENT_NPC => 'N',
                        ENT_KEY => 'K',
                        ENT_MOVING => 'M',
                        _ => 'o',
                    }
                } else {
                    match self.get(x, y) {
                        art::MT_GROUND_TOP | art::MT_GROUND_FILL => '#',
                        art::MT_BRICK => 'B',
                        art::MT_ONEWAY => '=',
                        art::MT_SPIKE => '^',
                        art::MT_SPRING => 'S',
                        art::MT_QBLOCK => '?',
                        art::MT_USED => 'U',
                        art::MT_CHECKPOINT => 'C',
                        art::MT_DECOR_ARCH => 'c',
                        art::MT_DECOR_BUSH => 'b',
                        art::MT_WATER => '~',
                        art::MT_DOOR => 'D',
                        art::MT_CHEST => if matches!(genre, "action-rpg" | "jrpg" | "tactics") { 'C' } else { '?' },
                        art::MT_TREE => if genre == "run-and-gun" { 't' } else { 'T' },
                        art::MT_SWITCH => 'S',
                        art::MT_RUNE => 'R',
                        art::MT_BLADE => 'A',
                        art::MT_WARD => 'V',
                        art::MT_SHRINE => 'H',
                        art::MT_SEAL => 'L',
                        art::MT_SWITCH_ON => 's',
                        art::MT_ITEM => 'o',
                        _ => '.',
                    }
                };
                out.push(ch);
            }
            out.push('\n');
        }
        out
    }

    pub fn to_json_value(&self) -> serde_json::Value {
        serde_json::to_value(LevelJson {
            width: self.width,
            height: self.height,
            grid: self.grid.clone(),
            start: [self.start.0, self.start.1],
            exit: [self.exit.0, self.exit.1],
            entities: self.entities.clone(),
        })
        .unwrap()
    }
}

/// Parse one or more ASCII levels separated by `---`.
pub fn parse_ascii_levels(text: &str, genre: &str) -> Result<Vec<Level>, String> {
    let mut levels = Vec::new();
    for (idx, chunk) in text.split("\n---").enumerate() {
        let lines: Vec<&str> = chunk
            .lines()
            .map(str::trim_end)
            .filter(|l| !l.is_empty() && !l.starts_with("---") && !l.starts_with(';'))
            .collect();
        if lines.is_empty() {
            continue;
        }
        if lines.len() != LEVEL_HEIGHT {
            return Err(format!("level {} has {} rows, expected {LEVEL_HEIGHT}", idx + 1, lines.len()));
        }
        let width = lines[0].len();
        let max_width = max_width_for_genre(genre);
        if !(16..=max_width).contains(&width) {
            return Err(format!("level {} width {width} must be 16..={max_width}", idx + 1));
        }
        let mut grid = vec![art::MT_EMPTY; width * LEVEL_HEIGHT];
        let mut start = None;
        let mut exit = None;
        let mut entities = Vec::new();
        let mut has_boss = false;
        let rpg = matches!(genre, "action-rpg" | "jrpg" | "tactics");

        for (y, line) in lines.iter().enumerate() {
            if line.len() != width {
                return Err(format!("level {} row {y} length {} != {width}", idx + 1, line.len()));
            }
            for (x, ch) in line.chars().enumerate() {
                let mt = match ch {
                    '.' => art::MT_EMPTY,
                    '#' => {
                        if !rpg && y > 0 && lines[y - 1].as_bytes()[x] == b'#' {
                            art::MT_GROUND_FILL
                        } else {
                            art::MT_GROUND_TOP
                        }
                    }
                    'B' => art::MT_BRICK,
                    '=' => art::MT_ONEWAY,
                    '^' => art::MT_SPIKE,
                    'S' => if rpg { art::MT_SWITCH } else { art::MT_SPRING },
                    'R' if rpg => art::MT_RUNE,
                    'A' if rpg => art::MT_BLADE,
                    'V' if rpg => art::MT_WARD,
                    'H' if rpg => art::MT_SHRINE,
                    'L' if rpg => art::MT_SEAL,
                    's' if rpg => art::MT_SWITCH_ON,
                    '?' => art::MT_QBLOCK,
                    'U' => art::MT_USED,
                    'C' => if rpg { art::MT_CHEST } else { art::MT_CHECKPOINT },
                    '~' => art::MT_WATER,
                    'D' => art::MT_DOOR,
                    't' if genre == "run-and-gun" => art::MT_TREE,
                    'T' => {
                        if rpg {
                            art::MT_TREE
                        } else {
                            entities.push(EntitySpawn { kind: ENT_TURRET, x: x as u8, y: y as u8 });
                            art::MT_EMPTY
                        }
                    }
                    'c' => art::MT_DECOR_ARCH,
                    'b' => art::MT_DECOR_BUSH,
                    'o' => art::MT_ITEM,
                    'P' => {
                        if start.replace((x as u8, y as u8)).is_some() {
                            return Err(format!("level {} has multiple P start markers", idx + 1));
                        }
                        art::MT_EMPTY
                    }
                    'X' => {
                        if exit.replace((x as u8, y as u8)).is_some() {
                            return Err(format!("level {} has multiple X exit markers", idx + 1));
                        }
                        art::MT_EXIT
                    }
                    'E' => {
                        entities.push(EntitySpawn { kind: ENT_WALKER, x: x as u8, y: y as u8 });
                        art::MT_EMPTY
                    }
                    'F' => {
                        entities.push(EntitySpawn { kind: ENT_FLYER, x: x as u8, y: y as u8 });
                        art::MT_EMPTY
                    }
                    'J' => {
                        entities.push(EntitySpawn { kind: ENT_JUMPER, x: x as u8, y: y as u8 });
                        art::MT_EMPTY
                    }
                    'G' => {
                        has_boss = true;
                        entities.push(EntitySpawn { kind: ENT_BOSS, x: x as u8, y: y as u8 });
                        art::MT_EMPTY
                    }
                    'N' => {
                        entities.push(EntitySpawn { kind: ENT_NPC, x: x as u8, y: y as u8 });
                        art::MT_EMPTY
                    }
                    'K' => {
                        entities.push(EntitySpawn { kind: ENT_KEY, x: x as u8, y: y as u8 });
                        art::MT_EMPTY
                    }
                    'M' => {
                        entities.push(EntitySpawn { kind: ENT_MOVING, x: x as u8, y: y as u8 });
                        art::MT_EMPTY
                    }
                    _ => return Err(format!("level {} unknown tile char '{ch}' at ({x},{y})", idx + 1)),
                };
                grid[y * width + x] = mt;
            }
        }
        let start = start.ok_or_else(|| format!("level {} missing P start marker", idx + 1))?;
        let exit = exit.ok_or_else(|| format!("level {} missing X exit marker", idx + 1))?;
        levels.push(Level { width, height: LEVEL_HEIGHT, grid, start, exit, entities, has_boss });
    }
    if levels.is_empty() {
        return Err("no levels found in input".into());
    }
    Ok(levels)
}

/// Parse levels from JSON (either single object or array of objects).
pub fn parse_json_levels(text: &str) -> Result<Vec<Level>, String> {
    let raw: Vec<LevelJson> = if text.trim_start().starts_with('[') {
        serde_json::from_str(text).map_err(crate::err_str)?
    } else {
        vec![serde_json::from_str(text).map_err(crate::err_str)?]
    };
    let mut out = Vec::with_capacity(raw.len());
    for (i, lj) in raw.into_iter().enumerate() {
        if lj.height != LEVEL_HEIGHT || !(16..=MAX_RUN_GUN_WIDTH).contains(&lj.width) {
            return Err(format!("json level {} dimensions {}x{} invalid", i + 1, lj.width, lj.height));
        }
        if lj.grid.len() != lj.width * lj.height {
            return Err(format!("json level {} grid length mismatch", i + 1));
        }
        let has_boss = lj.entities.iter().any(|e| e.kind == ENT_BOSS);
        out.push(Level {
            width: lj.width,
            height: lj.height,
            grid: lj.grid,
            start: (lj.start[0], lj.start[1]),
            exit: (lj.exit[0], lj.exit[1]),
            entities: lj.entities,
            has_boss,
        });
    }
    Ok(out)
}

/// Generate a rich, playable deterministic campaign level for `platformer`, `action-rpg`, or `shmup`.
pub fn generate_campaign_level(genre: &str, stage_idx: usize, total_stages: usize, screens: u8, seed: u64, room_cols: u8) -> Level {
    let is_final = stage_idx + 1 == total_stages;
    let rng = seed.wrapping_add((stage_idx as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15));
    // Low-level legacy callers without a validated GameSpec retain the old
    // default; CLI/MCP and the compiler reject unsupported genres before here.
    let layout = crate::engine::find(genre).map_or(MapLayout::PlatformerGrid, |engine| engine.map_layout);
    match layout {
        MapLayout::Mode7Track => crate::race::generate(stage_idx, screens, seed),
        MapLayout::VerticalRunGun => crate::run_gun::generate(stage_idx, screens, seed),
        MapLayout::FightingArena | MapLayout::BrawlerBelt | MapLayout::SportsArena => crate::arcade::generate(layout, stage_idx, screens, seed),
        MapLayout::TacticsGrid => crate::tactics::generate(stage_idx, seed),
        MapLayout::TurnBasedRoom => crate::jrpg::generate(stage_idx, total_stages, seed),
        MapLayout::RoomGrid => {
            // One to four horizontally connected 16x14 rooms.
            let rcols = room_cols.clamp(1, 4) as usize;
            let width = rcols * 16;
            let mut lvl = Level {
                width,
                height: LEVEL_HEIGHT,
                grid: vec![art::MT_EMPTY; width * LEVEL_HEIGHT],
                start: (3, 7),
                exit: ((width - 4) as u8, 7),
                entities: Vec::new(),
                has_boss: is_final,
            };
            for r in 0..rcols {
                let x0 = r * 16;
                for x in x0..x0 + 16 {
                    lvl.set(x, 0, art::MT_GROUND_FILL);
                    lvl.set(x, 1, art::MT_GROUND_TOP);
                    lvl.set(x, LEVEL_HEIGHT - 1, art::MT_GROUND_TOP);
                }
                for y in 0..LEVEL_HEIGHT {
                    lvl.set(x0, y, art::MT_GROUND_TOP);
                    lvl.set(x0 + 15, y, art::MT_GROUND_TOP);
                }
                // Open horizontal passageways between adjacent rooms.
                if r > 0 {
                    lvl.set(x0, 6, art::MT_EMPTY);
                    lvl.set(x0, 7, art::MT_EMPTY);
                    lvl.set(x0, 8, art::MT_EMPTY);
                }
                if r + 1 < rcols {
                    // Stage one teaches free crossings. Later stages block every
                    // east passage with exactly one door and an earlier key.
                    if stage_idx == 0 {
                        for y in 6..=8 { lvl.set(x0 + 15, y, art::MT_EMPTY); }
                    } else {
                        lvl.set(x0 + 15, 7, art::MT_DOOR);
                    }
                }
                // Decor, trees, chests, water pond.
                lvl.set(x0 + 3, 3, art::MT_TREE);
                lvl.set(x0 + 12, 3, art::MT_TREE);
                lvl.set(x0 + 4, 11, art::MT_DECOR_BUSH);
                lvl.set(x0 + 11, 11, art::MT_WATER);
                lvl.set(x0 + 12, 11, art::MT_WATER);
                // Bounded seeded layouts leave the central three-row corridor, spawns,
                // and all pickups clear; variety is meaningful without random softlocks.
                match rng.wrapping_add(r as u64) % 3 {
                    0 => {
                        for x in 5..9 { lvl.set(x0 + x, 3, art::MT_TREE); }
                    }
                    1 => {
                        for x in 7..10 { lvl.set(x0 + x, 12, art::MT_WATER); }
                    }
                    _ => {
                        for y in 2..5 { lvl.set(x0 + 13, y, art::MT_GROUND_TOP); }
                    }
                }
                if r + 1 < rcols && stage_idx > 0 {
                    // The key is in a visible detour on the near side of its gate.
                    // Vary upper/lower approach while keeping the middle clear.
                    let key_y = if (rng.wrapping_add(r as u64) & 1) == 0 { 4 } else { 10 };
                    lvl.entities.push(EntitySpawn { kind: ENT_KEY, x: (x0 + 11) as u8, y: key_y });
                }
                if r == 0 {
                    lvl.entities.push(EntitySpawn { kind: ENT_NPC, x: (x0 + 6) as u8, y: 4 });
                    lvl.set(x0 + 9, 9, art::MT_ITEM);
                    lvl.set(x0 + 5, 10, art::MT_CHEST);
                    lvl.entities.push(EntitySpawn { kind: ENT_WALKER, x: (x0 + 10) as u8, y: 7 });
                    if is_final && rcols == 1 {
                        lvl.entities.push(EntitySpawn { kind: ENT_BOSS, x: 11, y: 8 });
                    }
                } else {
                    lvl.set(x0 + 8, 5, art::MT_ITEM);
                    lvl.set(x0 + 7, 10, art::MT_ITEM);
                    if stage_idx > 0 {
                        // Chest is a usable extra key and collectible, off the main route.
                        lvl.set(x0 + 4, 5, art::MT_CHEST);
                    }
                    lvl.entities.push(EntitySpawn { kind: ENT_FLYER, x: (x0 + 6) as u8, y: 6 });
                    if is_final && r + 1 == rcols {
                        lvl.entities.push(EntitySpawn { kind: ENT_BOSS, x: (x0 + 9) as u8, y: 6 });
                    } else {
                        lvl.entities.push(EntitySpawn { kind: ENT_WALKER, x: (x0 + 9) as u8, y: 8 });
                    }
                }
            }
            lvl.set(lvl.exit.0 as usize, lvl.exit.1 as usize, art::MT_EXIT);
            lvl
        }
        MapLayout::ShmupGrid => {
            let width = (screens as usize * 16).clamp(32, MAX_LEVEL_WIDTH);
            let mut lvl = Level {
                width, height: LEVEL_HEIGHT,
                grid: vec![art::MT_EMPTY; width * LEVEL_HEIGHT],
                start: (2, 7), exit: ((width - 4) as u8, 7),
                entities: Vec::new(), has_boss: is_final,
            };
            for (wave, x) in (10..width - 12).step_by(8).enumerate() {
                let lane = 3 + ((rng.wrapping_add(wave as u64 * 7) % 8) as u8);
                let kind = if (wave + stage_idx).is_multiple_of(3) { ENT_TURRET }
                    else if (wave + stage_idx).is_multiple_of(2) { ENT_FLYER }
                    else { ENT_WALKER };
                lvl.entities.push(EntitySpawn { kind, x: x as u8, y: lane });
                lvl.set(x + 1, 7, art::MT_ITEM);
            }
            // The final screen is a safe collection/duel arena.
            lvl.set(width - 10, 7, art::MT_ITEM);
            lvl.set(width - 6, 5, art::MT_ITEM);
            if is_final {
                lvl.entities.push(EntitySpawn { kind: ENT_BOSS, x: (width - 5) as u8, y: 7 });
            }
            lvl.set(width - 4, 7, art::MT_EXIT);
            lvl
        }
        MapLayout::PlatformerGrid => {
            // Horizontal scrolling platformer (16 cols per screen, min 32, max 128).
            let width = ((screens as usize) * 16).clamp(32, MAX_LEVEL_WIDTH);
            let mut lvl = Level {
                width,
                height: LEVEL_HEIGHT,
                grid: vec![art::MT_EMPTY; width * LEVEL_HEIGHT],
                start: (2, 10),
                exit: ((width - 4) as u8, 10),
                entities: Vec::new(),
                has_boss: is_final,
            };
            // Ground route plus optional airborne rewards. Each encounter cell
            // reserves a clear entry and landing; the final arena never has pits.
            for x in 0..width {
                lvl.set(x, 11, art::MT_GROUND_TOP);
                lvl.set(x, 12, art::MT_GROUND_FILL);
                lvl.set(x, 13, art::MT_GROUND_FILL);
            }
            for (cell, x) in (8..width - 12).step_by(12).enumerate() {
                let motif = (rng.wrapping_add(cell as u64 * 5) % 3 + stage_idx as u64) % 3;
                // An easy ground-level reward makes collection objectives readable.
                lvl.set(x, 10, art::MT_ITEM);
                match motif {
                    0 => {
                        // Low ledge: an optional elevated route with two pickups.
                        for dx in 1..=3 { lvl.set(x + dx, 9, art::MT_ONEWAY); }
                        lvl.set(x + 2, 8, art::MT_ITEM);
                    }
                    1 => {
                        // Bump a question block or take the simple route below.
                        lvl.set(x + 2, 8, art::MT_QBLOCK);
                        lvl.set(x + 3, 9, art::MT_ONEWAY);
                        lvl.set(x + 3, 8, art::MT_ITEM);
                    }
                    _ => {
                        // Spring replaces the ground surface; an optional high reward.
                        lvl.set(x + 2, 11, art::MT_SPRING);
                        lvl.set(x + 2, 12, art::MT_GROUND_TOP);
                        lvl.set(x + 2, 7, art::MT_ITEM);
                        lvl.set(x + 4, 9, art::MT_ONEWAY);
                    }
                }
                // Spawn only on supported, unobstructed ground or in open air.
                if stage_idx == 0 {
                    lvl.entities.push(EntitySpawn { kind: ENT_WALKER, x: (x + 5) as u8, y: 10 });
                } else {
                    let (kind, y) = match (cell + stage_idx) % 3 {
                        0 => (ENT_JUMPER, 10),
                        1 => (ENT_TURRET, 10),
                        _ => (ENT_FLYER, 6),
                    };
                    lvl.entities.push(EntitySpawn { kind, x: (x + 5) as u8, y });
                }
                // A checkpoint precedes the challenge; no spawns on the pit lip.
                if cell.is_multiple_of(2) { lvl.set(x + 7, 10, art::MT_CHECKPOINT); }
                if x + 10 < width - 12 && (stage_idx > 0 || cell.is_multiple_of(2)) {
                    let gap = if stage_idx == 0 { 1 } else { 2 };
                    for dx in 0..gap {
                        for y in 11..14 { lvl.set(x + 9 + dx, y, art::MT_EMPTY); }
                    }
                }
            }
            // A reward on the safe final approach, reachable without an air jump.
            lvl.set(width - 6, 10, art::MT_ITEM);
            if is_final {
                lvl.entities.push(EntitySpawn { kind: ENT_BOSS, x: (width - 10) as u8, y: 9 });
            }
            lvl.set(lvl.exit.0 as usize, lvl.exit.1 as usize, art::MT_EXIT);
            lvl
        }
    }
}

/// Enforce flight-lane bounds and prevent unfinishable scrolling objectives.
/// Earlier pickups are optional; required quotas must remain obtainable after scrolling stops.
pub fn validate_shmup_level(lvl: &Level, goal: u8) -> Result<(), String> {
    if lvl.width < 32 || lvl.start.0 > 15 || !(2..=12).contains(&lvl.start.1) {
        return Err("shmup requires width >= 32 and start in the first screen, rows 2..12".into());
    }
    if lvl.entities.len() > 16 || lvl.entities.iter().any(|e| !(ENT_WALKER..=ENT_BOSS).contains(&e.kind) || !(2..=12).contains(&e.y)) {
        return Err("shmup supports at most 16 combat entities in rows 2..12".into());
    }
    let bosses: Vec<_> = lvl.entities.iter().filter(|e| e.kind == ENT_BOSS).collect();
    if bosses.len() != usize::from(lvl.has_boss) || bosses.iter().any(|e| (e.x as usize) < lvl.width - 16 || e.x as usize >= lvl.width - 1 || e.y > 11) {
        return Err("shmup requires at most one boss, fully inside the final viewport".into());
    }
    if lvl.grid.iter().any(|&t| !matches!(t, art::MT_EMPTY | art::MT_ITEM | art::MT_EXIT | art::MT_SPIKE | art::MT_DECOR_ARCH | art::MT_DECOR_BUSH)) {
        return Err("shmup tiles must be empty, pickups, exit, spikes or decoration".into());
    }
    let reachable = lvl.grid.chunks_exact(lvl.width).skip(2).take(11)
        .flat_map(|row| &row[lvl.width - 16..]).filter(|&&t| t == art::MT_ITEM).count();
    if reachable < goal as usize {
        return Err(format!("shmup pickup_goal {goal} exceeds {reachable} reachable final-screen pickups"));
    }
    Ok(())
}

// Resource-aware tile topology (not a pixel-perfect emulator simulation).
// The budget limits adversarial maps with combinatorial optional doors.
const RPG_SEARCH_STATES: usize = 512;

struct RpgReachability {
    any_reachable: Vec<bool>,
    exit_pickups: Option<usize>,
    truncated: bool,
}

fn rpg_solid(tile: u8) -> bool {
    matches!(tile, art::MT_GROUND_TOP | art::MT_GROUND_FILL | art::MT_TREE | art::MT_WATER)
}

fn rpg_reachability(lvl: &Level, required_relics: u8) -> RpgReachability {
    let start = lvl.start.1 as usize * lvl.width + lvl.start.0 as usize;
    let exit = lvl.exit.1 as usize * lvl.width + lvl.exit.0 as usize;
    let mut result = RpgReachability { any_reachable: vec![false; lvl.grid.len()], exit_pickups: None, truncated: false };
    // A state is the sorted set of doors opened from this stage's start.
    // Keys and chests in the connected area can be gathered once each.
    let mut pending = VecDeque::from([Vec::<usize>::new()]);
    let mut seen = BTreeSet::from([Vec::<usize>::new()]);
    while let Some(opened) = pending.pop_front() {
        let mut visited = vec![false; lvl.grid.len()];
        let mut frontier = BTreeSet::new();
        let mut stack = vec![start];
        let mut switch_on = false;
        let mut seals = Vec::new();
        while let Some(pos) = stack.pop() {
            if visited[pos] || rpg_solid(lvl.grid[pos]) { continue; }
            if lvl.grid[pos] == art::MT_DOOR && opened.binary_search(&pos).is_err() {
                frontier.insert(pos);
                continue;
            }
            if lvl.grid[pos] == art::MT_SEAL && !switch_on {
                seals.push(pos);
                continue;
            }
            visited[pos] = true;
            result.any_reachable[pos] = true;
            if lvl.grid[pos] == art::MT_SWITCH && !switch_on {
                switch_on = true;
                stack.append(&mut seals);
            }
            let x = pos % lvl.width;
            let y = pos / lvl.width;
            if x > 0 { stack.push(pos - 1); }
            if x + 1 < lvl.width { stack.push(pos + 1); }
            if y > 0 { stack.push(pos - lvl.width); }
            if y + 1 < lvl.height { stack.push(pos + lvl.width); }
        }
        let chests = lvl.grid.iter().zip(&visited).filter(|(t, v)| **v && **t == art::MT_CHEST).count();
        let keys = lvl.entities.iter().filter(|e| e.kind == ENT_KEY && visited[e.y as usize * lvl.width + e.x as usize]).count() + chests;
        let pickups = lvl.grid.iter().zip(&visited).filter(|(t, v)| **v && **t == art::MT_ITEM).count() + chests;
        let inventory = [crate::stage::Relic::Rune, crate::stage::Relic::Blade, crate::stage::Relic::Ward]
            .iter().filter(|r| lvl.grid.iter().zip(&visited).any(|(&t, &v)| v && t == r.tile()))
            .fold(0, |mask, r| mask | r.bit());
        if visited[exit] && required_relics & !inventory == 0 {
            result.exit_pickups = Some(result.exit_pickups.unwrap_or(0).max(pickups));
        }
        if keys <= opened.len() { continue; }
        for door in frontier {
            let mut next = opened.clone();
            let pos = next.partition_point(|&d| d < door);
            next.insert(pos, door);
            if seen.contains(&next) { continue; }
            if seen.len() >= RPG_SEARCH_STATES {
                result.truncated = true;
                continue;
            }
            seen.insert(next.clone());
            pending.push_back(next);
        }
    }
    result
}

/// Prove a route with all required local relics AND its pickup quota in
/// the same key-spending state. Exhausting the bounded search is not a proof.
pub fn rpg_exit_route(lvl: &Level, required_relics: u8, goal: u8) -> bool {
    let result = rpg_reachability(lvl, required_relics);
    !result.truncated && result.exit_pickups.is_some_and(|n| n >= goal as usize)
}

/// Lint stages without a specified collection quota.
pub fn lint_levels(levels: &[Level], genre: &str) -> Vec<LevelIssue> {
    lint_levels_with_goals(levels, genre, &[])
}

/// Include the stage-local pickup quota in topology diagnostics. Warnings are
/// intentionally advisory: pixel collision, combat, and carried keys require replay.
pub fn lint_levels_with_goals(levels: &[Level], genre: &str, goals: &[u8]) -> Vec<LevelIssue> {
    let mut issues = Vec::new();
    for (i, lvl) in levels.iter().enumerate() {
        let num = i + 1;
        if matches!(genre, "fighting" | "beat-em-up" | "sports") {
            if let Err(message) = crate::arcade::validate_map(crate::engine::require(genre).expect("arcade engine").map_layout,lvl,goals.get(i).copied().unwrap_or(0)) {
                issues.push(LevelIssue { level: num, severity: "error".into(), message });
            }
            continue;
        }
        if genre == "tactics" {
            if let Err(message) = crate::tactics::validate_map(lvl, goals.get(i).copied().unwrap_or(0)) {
                issues.push(LevelIssue { level: num, severity: "error".into(), message });
            }
            continue;
        }
        if genre == "jrpg" {
            if let Err(message) = crate::jrpg::validate_map(lvl, goals.get(i).copied().unwrap_or(0)) {
                issues.push(LevelIssue { level: num, severity: "error".into(), message });
            }
            continue;
        }
        if genre == "run-and-gun" {
            if let Err(message) = crate::run_gun::compile_map_with_goal(lvl, goals.get(i).copied().unwrap_or(0)) {
                issues.push(LevelIssue { level: num, severity: "error".into(), message });
            }
            continue;
        }
        let start_ok = (lvl.start.0 as usize) < lvl.width && (lvl.start.1 as usize) < lvl.height;
        let exit_ok = (lvl.exit.0 as usize) < lvl.width && (lvl.exit.1 as usize) < lvl.height;
        if !start_ok {
            issues.push(LevelIssue { level: num, severity: "error".into(), message: "start marker out of bounds".into() });
        }
        if !exit_ok {
            issues.push(LevelIssue { level: num, severity: "error".into(), message: "exit marker out of bounds".into() });
        }
        if lvl.entities.len() > 16 {
            issues.push(LevelIssue { level: num, severity: "error".into(), message: format!("{} entities exceeds active slot limit 16", lvl.entities.len()) });
        }
        if !(16..=MAX_LEVEL_WIDTH).contains(&lvl.width) || lvl.height != LEVEL_HEIGHT
            || lvl.grid.len() != lvl.width * lvl.height
            || lvl.entities.iter().any(|e| e.x as usize >= lvl.width || e.y as usize >= lvl.height)
        {
            issues.push(LevelIssue { level: num, severity: "error".into(), message: "invalid grid dimensions or entity coordinates".into() });
            continue;
        }
        if !start_ok || !exit_ok { continue; }
        let mut warn = |message: String| issues.push(LevelIssue { level: num, severity: "warn".into(), message });
        if lvl.get(lvl.exit.0 as usize, lvl.exit.1 as usize) != art::MT_EXIT {
            warn("exit coordinate has no exit metatile".into());
        }
        if genre == "action-rpg" {
            let has_doors = lvl.grid.contains(&art::MT_DOOR);
            let has_keys = lvl.entities.iter().any(|e| e.kind == ENT_KEY) || lvl.grid.contains(&art::MT_CHEST);
            if has_doors && !has_keys {
                warn("locked doors present without a local key or chest".into());
            }
            let route = rpg_reachability(lvl, 0);
            if route.truncated {
                warn(format!("key/door topology search reached {RPG_SEARCH_STATES} states; reachability inconclusive"));
                continue;
            }
            let goal = goals.get(i).copied().unwrap_or(0) as usize;
            match route.exit_pickups {
                None => warn("exit portal may be unreachable with available local keys".into()),
                Some(n) if n < goal => warn(format!("pickup_goal {goal} may be unreachable: at most {n} pickups reachable on a route to the exit")),
                _ => {}
            }
            let unreachable = lvl.grid.iter().zip(&route.any_reachable)
                .filter(|(tile, seen)| !**seen && matches!(**tile, art::MT_ITEM | art::MT_CHEST)).count();
            if unreachable > 0 {
                warn(format!("{unreachable} pickups/chests may be unreachable from start"));
            }
            if lvl.grid.iter().zip(&route.any_reachable).any(|(t, seen)| !*seen && matches!(*t, art::MT_RUNE | art::MT_BLADE | art::MT_WARD)) {
                warn("a relic may be unreachable from start".into());
            }
            if lvl.entities.iter().any(|e| matches!(e.kind, ENT_BOSS | ENT_KEY) && !route.any_reachable[e.y as usize * lvl.width + e.x as usize]) {
                warn("a key or boss spawn may be unreachable from start".into());
            }
        } else if genre == "platformer" {
            // Flag unusually wide bottomless gaps without assuming a specific
            // jump ability or custom gravity. This is not a physics solver.
            let mut gap = 0;
            let mut longest = 0;
            for x in lvl.start.0.min(lvl.exit.0) as usize..=lvl.start.0.max(lvl.exit.0) as usize {
                let has_floor = (0..lvl.height).any(|y| matches!(lvl.get(x, y),
                    art::MT_GROUND_TOP | art::MT_GROUND_FILL | art::MT_BRICK | art::MT_ONEWAY | art::MT_SPRING | art::MT_QBLOCK | art::MT_USED));
                gap = if has_floor { 0 } else { gap + 1 };
                longest = longest.max(gap);
            }
            if longest > 2 { warn(format!("bottomless gap spans {longest} columns; verify jump/dash reach with a controller replay")); }
        }
    }
    issues
}
