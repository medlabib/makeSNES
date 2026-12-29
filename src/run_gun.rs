//! Vertical run-and-gun maps: authored columns advance north, rows are lanes.
use crate::{art::*, level::{EntitySpawn, Level, ENT_TURRET, ENT_WALKER}, spec::GameSpec};
use std::collections::VecDeque;

pub fn validate_spec(spec: &GameSpec) -> Result<(), String> {
    if spec.levels > 8 || spec.sprite_budget < 17 || spec.enemies.len() != 2
        || !spec.collectibles.is_empty() || spec.mechanics.is_some()
        || !spec.dialogues.is_empty() || !spec.cutscenes.is_empty() || !spec.endings.is_empty()
        || spec.rules.as_ref().is_some_and(|r| r.win_score_thousands.is_some())
        || spec.stage_overrides.iter().any(|o| o.enemy_behavior.is_some() || o.pickup_goal.is_some())
    {
        return Err("run-and-gun requires 1..=8 stages, two enemy sprites, at least 17 OBJ slots, and no pickup, scripted story, or foreign mechanics".into());
    }
    Ok(())
}

fn solid(tile: u8) -> bool {
    matches!(tile, MT_GROUND_TOP | MT_GROUND_FILL | MT_BRICK | MT_TREE | MT_WATER)
}

/// Generate a clear through-route with seeded flanking terrain and opposing sentries.
pub fn generate(stage: usize, screens: u8, seed: u64) -> Level {
    let width = usize::from(screens.clamp(2, 8)) * 16;
    let mut lvl = Level { width, height: 14, grid: vec![MT_EMPTY; width * 14],
        start: (2, 7), exit: ((width - 2) as u8, 7), entities: vec![], has_boss: false };
    lvl.set(width - 2, 7, MT_EXIT);
    for x in (4..width - 3).step_by(5) {
        let n = seed.wrapping_add((x as u64).wrapping_mul(0x9E3779B97F4A7C15)).rotate_left((stage % 64) as u32);
        let lane = if n & 1 == 0 { 2 } else { 11 };
        lvl.set(x, lane, [MT_TREE, MT_BRICK, MT_WATER][(n % 3) as usize]);
        lvl.set(x + 1, lane, MT_DECOR_BUSH);
    }
    for (i, x) in (8..width - 3).step_by(10).take(12).enumerate() {
        let (kind, y) = if i.is_multiple_of(2) { (ENT_TURRET, 7) } else { (ENT_WALKER, 9) };
        lvl.entities.push(EntitySpawn { kind, x: x as u8, y });
    }
    lvl
}

/// Validate and transpose to sixteen metatiles per world row, north to south.
pub fn compile_map(lvl: &Level) -> Result<Vec<u8>, String> {
    let w = lvl.width;
    if !(32..=128).contains(&w) || lvl.height != 14 || lvl.grid.len() != w * 14
        || !(1..=12).contains(&lvl.start.0) || lvl.start.1 >= 14
        || usize::from(lvl.exit.0) != w - 2 || lvl.exit.1 >= 14
        || lvl.has_boss || lvl.entities.len() > 12
    {
        return Err("run-and-gun map: 32..=128 longitudinal cells, 14 lanes, start in first 12 cells, exit in penultimate cell, up to 12 enemies".into());
    }
    if lvl.grid.iter().any(|&t| !matches!(t, MT_EMPTY | MT_GROUND_TOP | MT_GROUND_FILL | MT_BRICK | MT_TREE | MT_WATER | MT_DECOR_ARCH | MT_DECOR_BUSH | MT_EXIT))
        || lvl.grid.iter().filter(|&&t| t == MT_EXIT).count() != 1
        || lvl.get(lvl.exit.0 as usize, lvl.exit.1 as usize) != MT_EXIT
        || solid(lvl.get(lvl.start.0 as usize, lvl.start.1 as usize))
        || lvl.entities.iter().any(|e| !matches!(e.kind, ENT_WALKER | ENT_TURRET) || e.x as usize >= w || e.y >= 14 || solid(lvl.get(e.x as usize, e.y as usize)))
    {
        return Err("run-and-gun map has an unsupported tile/entity, blocked spawn, or invalid extraction marker".into());
    }
    let start = usize::from(lvl.start.1) * w + usize::from(lvl.start.0);
    let exit = usize::from(lvl.exit.1) * w + usize::from(lvl.exit.0);
    let mut seen = vec![false; lvl.grid.len()];
    let mut q = VecDeque::from([start]);
    seen[start] = true;
    while let Some(p) = q.pop_front() {
        if p == exit { break; }
        let (x, y) = (p % w, p / w);
        for (nx, ny) in [(x.wrapping_sub(1), y), (x+1, y), (x, y.wrapping_sub(1)), (x, y+1)] {
            if nx < w && ny < 14 {
                let next = ny*w+nx;
                if !seen[next] && !solid(lvl.grid[next]) {
                    seen[next] = true;
                    q.push_back(next);
                }
            }
        }
    }
    if !seen[exit] { return Err("run-and-gun extraction is unreachable".into()); }
    let mut map = Vec::with_capacity(w*16);
    for x in (0..w).rev() {
        map.push(MT_GROUND_TOP);
        for y in 0..14 { map.push(lvl.get(x,y)); }
        map.push(MT_GROUND_TOP);
    }
    Ok(map)
}
