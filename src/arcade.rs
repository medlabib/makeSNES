//! Arcade genre contracts. They share Mode 1 rendering, not gameplay rules.
use crate::{art, engine::MapLayout, level::{self, EntitySpawn, Level}, spec::GameSpec};

pub fn validate_spec(spec: &GameSpec) -> Result<(), String> {
    if spec.levels > 8 || spec.mechanics.is_some() || !spec.dialogues.is_empty()
        || spec.rules.as_ref().is_some_and(|r| r.win_score_thousands.is_some())
        || spec.stage_overrides.iter().any(|s| s.enemy_behavior.is_some())
    {
        return Err("arcade supports 1..=8 stages with native mechanics, without enemy behavior, NPCs or score-only wins".into());
    }
    if spec.genre != "beat-em-up" && spec.stage_overrides.iter().any(|s| s.pickup_goal.unwrap_or(0) > 0) {
        return Err("pickup goals require the beat-em-up belt".into());
    }
    if spec.genre == "sports" && (spec.rules.as_ref().is_some_and(|r| r.player_hp.is_some()) || spec.stage_overrides.iter().any(|s| s.enemy_hp.is_some())) {
        return Err("sports uses goal and clock rules, not combat health".into());
    }
    Ok(())
}

pub fn validate_map(layout: MapLayout, lvl: &Level, goal: u8) -> Result<(), String> {
    let belt = layout == MapLayout::BrawlerBelt;
    let width_ok = if belt { (32..=128).contains(&lvl.width) } else { lvl.width == 16 };
    if lvl.height != 14 || !width_ok || lvl.grid.len() != lvl.width * lvl.height
    {
        return Err("arcade arenas are 16x14; belts are 32..=128x14".into());
    }
    let inside = |x: u8,y: u8| x >= 1 && usize::from(x) + 1 < lvl.width && (4..=10).contains(&y);
    if !inside(lvl.start.0,lvl.start.1) || !inside(lvl.exit.0,lvl.exit.1) || lvl.start == lvl.exit
        || lvl.get(lvl.start.0.into(),lvl.start.1.into()) != art::MT_EMPTY
        || lvl.get(lvl.exit.0.into(),lvl.exit.1.into()) != art::MT_EXIT
        || lvl.grid.iter().filter(|&&t| t == art::MT_EXIT).count() != 1 {
        return Err("arcade requires distinct playable lane start/exit".into());
    }
    let max_opponents = if belt { 8 } else { 1 };
    let mut spawns = std::collections::BTreeSet::new();
    if lvl.has_boss || lvl.entities.is_empty() || lvl.entities.len() > max_opponents
        || lvl.entities.iter().any(|e| e.kind != level::ENT_WALKER || !inside(e.x,e.y)
            || (e.x,e.y) == lvl.start || lvl.get(e.x.into(),e.y.into()) != art::MT_EMPTY || !spawns.insert((e.x,e.y)))
    {
        return Err("arcade requires 1..=8 distinct walker opponents (one for arenas)".into());
    }
    if layout == MapLayout::FightingArena && (lvl.start.1 != lvl.entities[0].y || lvl.start.0 >= lvl.entities[0].x) {
        return Err("fighting opponents must start facing each other on the same lane".into());
    }
    if layout == MapLayout::SportsArena && (lvl.exit != (14,7) || lvl.entities[0].x != 13 || lvl.entities[0].y != 7 || lvl.start.0 > 7) {
        return Err("sports arena requires E at (13,7), X at (14,7), P in left half".into());
    }
    let mut items = 0usize;
    for (i,&tile) in lvl.grid.iter().enumerate() {
        let row = i/lvl.width;
        if tile == art::MT_ITEM && belt && (4..=10).contains(&row) { items += 1; }
        else if !(matches!(tile, art::MT_EMPTY | art::MT_EXIT | art::MT_DECOR_ARCH | art::MT_DECOR_BUSH)
            || matches!(tile, art::MT_GROUND_TOP | art::MT_GROUND_FILL) && !(4..=10).contains(&row))
        {
            return Err("arcade playable lanes cannot contain solid or unsupported tiles".into());
        }
    }
    if usize::from(goal) > items { return Err("arcade pickup quota exceeds playable pickups".into()); }
    Ok(())
}

pub fn generate(layout: MapLayout, stage: usize, screens: u8, seed: u64) -> Level {
    let belt = layout == MapLayout::BrawlerBelt;
    let width = if belt { usize::from(screens.clamp(2,8))*16 } else {16};
    let exit = ((width-2) as u8,7);
    let mut lvl = Level {width,height:14,grid:vec![art::MT_EMPTY;width*14],start:(3,7),exit,entities:vec![],has_boss:false};
    for x in 0..width {
        for y in [0,1,2,11,12,13] { lvl.set(x,y,art::MT_GROUND_TOP); }
    }
    if belt {
        for x in (7..width-2).step_by(12).take(8) {
            lvl.entities.push(EntitySpawn {kind:level::ENT_WALKER,x:x as u8,y:7});
            if x+2 < width-2 { lvl.set(x+2,7,art::MT_ITEM); }
        }
    } else {
        lvl.entities.push(EntitySpawn {kind:level::ENT_WALKER,x:if layout == MapLayout::SportsArena {13} else {8},y:7});
    }
    for x in 2..width-1 {
        if seed.wrapping_add(stage as u64).wrapping_add(x as u64).is_multiple_of(5) { lvl.set(x,3,art::MT_DECOR_ARCH); }
    }
    lvl.set(exit.0.into(),exit.1.into(),art::MT_EXIT);
    lvl
}
