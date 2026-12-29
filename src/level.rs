//! SNES 16x16 metatile level representation (14 visible rows x up to 128 cols),
//! ASCII/JSON parsers, deterministic campaign generator, and static reachability linter.
use crate::art;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const LEVEL_HEIGHT: usize = 14;
pub const MAX_LEVEL_WIDTH: usize = 128;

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
                        art::MT_CHEST => if genre == "action-rpg" { 'C' } else { '?' },
                        art::MT_TREE => 'T',
                        art::MT_SWITCH => 'S',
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
        if !(16..=MAX_LEVEL_WIDTH).contains(&width) {
            return Err(format!("level {} width {width} must be 16..={MAX_LEVEL_WIDTH}", idx + 1));
        }
        let mut grid = vec![art::MT_EMPTY; width * LEVEL_HEIGHT];
        let mut start = (2u8, 10u8);
        let mut exit = ((width - 3) as u8, 10u8);
        let mut entities = Vec::new();
        let mut has_boss = false;
        let rpg = genre == "action-rpg";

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
                    '?' => art::MT_QBLOCK,
                    'U' => art::MT_USED,
                    'C' => if rpg { art::MT_CHEST } else { art::MT_CHECKPOINT },
                    '~' => art::MT_WATER,
                    'D' => art::MT_DOOR,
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
                        start = (x as u8, y as u8);
                        art::MT_EMPTY
                    }
                    'X' => {
                        exit = (x as u8, y as u8);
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
        if lj.height != LEVEL_HEIGHT || !(16..=MAX_LEVEL_WIDTH).contains(&lj.width) {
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
    if genre == "mode7-racer" {
        crate::race::generate(stage_idx, screens, seed)
    } else if genre == "action-rpg" {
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
                lvl.set(x0 + 15, 6, if r == 0 { art::MT_EMPTY } else { art::MT_DOOR });
                lvl.set(x0 + 15, 7, if r == 0 { art::MT_EMPTY } else { art::MT_DOOR });
                lvl.set(x0 + 15, 8, art::MT_EMPTY);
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
            if r == 0 {
                lvl.entities.push(EntitySpawn { kind: ENT_NPC, x: (x0 + 6) as u8, y: 4 });
                lvl.entities.push(EntitySpawn { kind: ENT_KEY, x: (x0 + 11) as u8, y: 5 });
                lvl.set(x0 + 9, 9, art::MT_ITEM);
                lvl.set(x0 + 5, 10, art::MT_CHEST);
                lvl.entities.push(EntitySpawn { kind: ENT_WALKER, x: (x0 + 10) as u8, y: 7 });
                if is_final && rcols == 1 {
                    lvl.entities.push(EntitySpawn { kind: ENT_BOSS, x: 11, y: 8 });
                }
            } else {
                lvl.set(x0 + 8, 5, art::MT_ITEM);
                lvl.set(x0 + 7, 10, art::MT_ITEM);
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
    } else if genre == "shmup" {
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
    } else {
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
        // Two-tile pits, progressively closer together; starts and exits stay solid.
        let spacing = 23 - stage_idx.min(3) * 2;
        let offset = (rng % 7) as usize;
        for x in 0..width {
            let pit = x > 14 && x < width - 14 && (x + offset) % spacing < 2;
            if !pit {
                lvl.set(x, 11, art::MT_GROUND_TOP);
                lvl.set(x, 12, art::MT_GROUND_FILL);
                lvl.set(x, 13, art::MT_GROUND_FILL);
            }
        }
        // Rich platforming structures: one-way ledges, ? blocks, bricks, springs, arches, checkpoints, gems.
        for x in (8..width - 10).step_by(12) {
            lvl.set(x, 8, art::MT_ONEWAY);
            lvl.set(x + 1, 8, art::MT_QBLOCK);
            lvl.set(x + 2, 8, art::MT_BRICK);
            lvl.set(x + 3, 8, art::MT_ONEWAY);
            lvl.set(x + 1, 6, art::MT_ITEM);
            lvl.set(x + 2, 6, art::MT_ITEM);
            if x % 24 == 8 {
                lvl.set(x + 5, 10, art::MT_DECOR_ARCH);
            } else {
                lvl.set(x + 5, 10, art::MT_DECOR_BUSH);
            }
            if x == width / 2 || (x + 12 >= width / 2 && x < width / 2) {
                lvl.set(x + 4, 10, art::MT_CHECKPOINT);
            }
            if (x / 12) % 3 == 1 && x + 6 < width - 12 {
                lvl.set(x + 6, 10, art::MT_SPRING);
                lvl.set(x + 8, 5, art::MT_ONEWAY);
                lvl.set(x + 9, 5, art::MT_ITEM);
            }
            if (x / 12) % 2 == 0 {
                lvl.entities.push(EntitySpawn { kind: ENT_WALKER, x: (x + 2) as u8, y: 10 });
            } else {
                lvl.entities.push(EntitySpawn { kind: ENT_FLYER, x: (x + 3) as u8, y: 6 });
            }
        }
        if is_final {
            lvl.entities.push(EntitySpawn { kind: ENT_BOSS, x: (width - 10) as u8, y: 9 });
        }
        lvl.set(lvl.exit.0 as usize, lvl.exit.1 as usize, art::MT_EXIT);
        lvl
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

/// Lint levels for required markers, bounds, entity counts, and action-rpg key/door reachability.
pub fn lint_levels(levels: &[Level], genre: &str) -> Vec<LevelIssue> {
    let mut issues = Vec::new();
    for (i, lvl) in levels.iter().enumerate() {
        let num = i + 1;
        if (lvl.start.0 as usize) >= lvl.width || (lvl.start.1 as usize) >= lvl.height {
            issues.push(LevelIssue { level: num, severity: "error".into(), message: "start marker out of bounds".into() });
        }
        if (lvl.exit.0 as usize) >= lvl.width || (lvl.exit.1 as usize) >= lvl.height {
            issues.push(LevelIssue { level: num, severity: "error".into(), message: "exit marker out of bounds".into() });
        }
        if lvl.entities.len() > 16 {
            issues.push(LevelIssue { level: num, severity: "error".into(), message: format!("{} entities exceeds active slot limit 16", lvl.entities.len()) });
        }
        if genre == "action-rpg" {
            let doors = lvl.grid.iter().filter(|&&t| t == art::MT_DOOR).count();
            let keys = lvl.entities.iter().filter(|e| e.kind == ENT_KEY).count();
            if doors > 0 && keys == 0 {
                issues.push(LevelIssue { level: num, severity: "warn".into(), message: "locked doors present without any key spawn".into() });
            }
            // Simple room-connectivity flood fill ignoring doors when keys exist.
            let mut visited = BTreeSet::new();
            let mut stack = vec![(lvl.start.0 as usize, lvl.start.1 as usize)];
            while let Some((x, y)) = stack.pop() {
                if !visited.insert((x, y)) {
                    continue;
                }
                for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
                    let nx = x as isize + dx;
                    let ny = y as isize + dy;
                    if nx >= 0 && ny >= 0 && (nx as usize) < lvl.width && (ny as usize) < lvl.height {
                        let t = lvl.get(nx as usize, ny as usize);
                        let solid = matches!(t, art::MT_GROUND_TOP | art::MT_GROUND_FILL | art::MT_TREE | art::MT_WATER);
                        if !solid {
                            stack.push((nx as usize, ny as usize));
                        }
                    }
                }
            }
            if !visited.contains(&(lvl.exit.0 as usize, lvl.exit.1 as usize)) {
                issues.push(LevelIssue { level: num, severity: "warn".into(), message: "exit portal may be unreachable from start".into() });
            }
        }
    }
    issues
}
