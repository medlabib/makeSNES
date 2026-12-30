//! Vertical run-and-gun maps: authored columns advance north, rows are lanes.
use crate::{art::*, level::{EntitySpawn, Level, ENT_BOSS, ENT_FLYER, ENT_TURRET, ENT_WALKER, MAX_RUN_GUN_WIDTH}, spec::GameSpec};

pub fn validate_spec(spec: &GameSpec) -> Result<(), String> {
    if spec.levels > crate::engine::RUN_GUN_STAGE_LIMIT || spec.sprite_budget < 20 || spec.enemies.len() != 2
        || spec.collectibles.len() > 1 || spec.mechanics.is_some()
        || !spec.dialogues.is_empty() || !spec.cutscenes.is_empty() || !spec.endings.is_empty()
        || spec.rules.as_ref().is_some_and(|r| r.win_score_thousands.is_some())
        || spec.stage_overrides.iter().any(|o| o.enemy_behavior.is_some() || o.pickup_goal.is_some_and(|n| n > 8))
    {
        return Err("run-and-gun requires 1..=8 stages, two enemy sprites, at least 20 OBJ slots, at most one core asset, up to eight cores per stage, and no scripted story or foreign mechanics".into());
    }
    Ok(())
}

fn solid(tile: u8) -> bool {
    matches!(tile, MT_GROUND_TOP | MT_GROUND_FILL | MT_BRICK | MT_TREE | MT_WATER)
}

/// Generate a clear through-route with seeded flanking terrain and opposing sentries.
pub fn generate(stage: usize, screens: u8, seed: u64) -> Level {
    let width = usize::from(screens.clamp(2, (MAX_RUN_GUN_WIDTH / 16) as u8)) * 16;
    let mut lvl = Level { width, height: 14, grid: vec![MT_EMPTY; width * 14],
        start: (2, 7), exit: ((width - 2) as u8, 7), entities: vec![], has_boss: false };
    lvl.set(width - 2, 7, MT_EXIT);
    for x in (4..width - 3).step_by(5) {
        let n = seed.wrapping_add((x as u64).wrapping_mul(0x9E3779B97F4A7C15)).rotate_left((stage % 64) as u32);
        let lane = if n & 1 == 0 { 2 } else { 11 };
        lvl.set(x, lane, [MT_TREE, MT_BRICK, MT_WATER][(n % 3) as usize]);
        lvl.set(x + 1, lane, MT_DECOR_BUSH);
    }
    // Preserve existing short-map seeds, but spread the bounded active slots
    // across long maps rather than leaving the northern third empty.
    let spacing = ((width - 12) / 12).max(10);
    for (i, x) in (8..width - 3).step_by(spacing).take(12).enumerate() {
        let (kind, y) = if stage >= 2 && i % 4 == 2 { (ENT_FLYER, 7) }
            else if i.is_multiple_of(2) { (ENT_TURRET, 7) } else { (ENT_WALKER, 9) };
        lvl.entities.push(EntitySpawn { kind, x: x as u8, y });
    }
    lvl
}

/// Furnish generated open routes with the same native objective contract.
pub fn add_generated_cores(lvl: &mut Level, goal: u8) -> Result<(), String> {
    if goal > 8 { return Err("at most eight generated relay cores".into()); }
    let candidates = (3..lvl.width-2).filter(|&x| lvl.get(x, 7) == MT_EMPTY
        && !lvl.entities.iter().any(|e| e.x as usize == x && e.y == 7)).collect::<Vec<_>>();
    if usize::from(goal) > candidates.len() { return Err("generated stage has too few free core cells".into()); }
    for i in 0..usize::from(goal) {
        lvl.set(candidates[(i+1)*candidates.len()/(usize::from(goal)+1)],7,MT_ITEM);
    }
    Ok(())
}

/// Validate and transpose to sixteen metatiles per world row, north to south.
pub fn compile_map(lvl: &Level) -> Result<Vec<u8>, String> {
    compile_map_with_goal(lvl, 0)
}

pub fn compile_map_with_goal(lvl: &Level, goal: u8) -> Result<Vec<u8>, String> {
    let w = lvl.width;
    if !(32..=MAX_RUN_GUN_WIDTH).contains(&w) || lvl.height != 14 || lvl.grid.len() != w * 14
        || !(1..=12).contains(&lvl.start.0) || lvl.start.1 >= 14
        || usize::from(lvl.exit.0) != w - 2 || lvl.exit.1 >= 14
        || lvl.entities.len() > if lvl.has_boss { 9 } else { 12 }
        || lvl.entities.iter().filter(|e| e.kind == ENT_BOSS).count() != usize::from(lvl.has_boss)
    {
        return Err("run-and-gun map: 32..=192 longitudinal cells, 14 lanes, start in first 12 cells, exit in penultimate cell, up to 12 enemies or eight plus a guardian".into());
    }
    if lvl.grid.iter().any(|&t| !matches!(t, MT_EMPTY | MT_GROUND_TOP | MT_GROUND_FILL | MT_BRICK | MT_TREE | MT_WATER | MT_DECOR_ARCH | MT_DECOR_BUSH | MT_EXIT | MT_ITEM))
        || lvl.grid.iter().filter(|&&t| t == MT_EXIT).count() != 1
        || lvl.get(lvl.exit.0 as usize, lvl.exit.1 as usize) != MT_EXIT
        || solid(lvl.get(lvl.start.0 as usize, lvl.start.1 as usize))
        || lvl.entities.iter().any(|e| !matches!(e.kind, ENT_WALKER | ENT_FLYER | ENT_TURRET | ENT_BOSS) || e.x as usize >= w || e.y >= 14 || solid(lvl.get(e.x as usize, e.y as usize)) || (e.kind == ENT_BOSS && (e.x as usize + 10 < w || e.y > 12)))
    {
        return Err("run-and-gun map has an unsupported tile/entity, blocked spawn, or invalid extraction marker".into());
    }
    let cores = lvl.grid.iter().filter(|&&t| t == MT_ITEM).count();
    if cores > 8 || (goal != 0 && usize::from(goal) != cores) {
        return Err("run-and-gun gate must require every authored core (up to eight), or zero for an optional bonus".into());
    }
    // Northbound route proof. A column's open lane intervals permit all
    // lateral movement before advancing. Carry the maximum collectible count
    // into each interval; a core cannot be counted twice without backtracking.
    let mut reached = [None; 14];
    reached[usize::from(lvl.start.1)] = Some(0u8);
    for x in usize::from(lvl.start.0)..=usize::from(lvl.exit.0) {
        let mut next = [None; 14];
        let mut y = 0;
        while y < 14 {
            if solid(lvl.get(x,y)) { y += 1; continue; }
            let start = y;
            let mut count = 0;
            while y < 14 && !solid(lvl.get(x,y)) {
                count += u8::from(lvl.get(x,y) == MT_ITEM);
                y += 1;
            }
            if let Some(prior) = reached[start..y].iter().flatten().copied().max() {
                next[start..y].fill(Some(prior + count));
            }
        }
        reached = next;
    }
    if reached[usize::from(lvl.exit.1)].is_none_or(|n| n < goal) {
        return Err("run-and-gun extraction has no northbound route collecting the required cores".into());
    }
    let mut map = Vec::with_capacity(w*16);
    for x in (0..w).rev() {
        map.push(MT_GROUND_TOP);
        for y in 0..14 { map.push(lvl.get(x,y)); }
        map.push(MT_GROUND_TOP);
    }
    Ok(map)
}
