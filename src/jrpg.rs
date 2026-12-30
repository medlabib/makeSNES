//! Bounded turn-based party engine: short room campaigns with mandatory encounters.
use crate::{art, level::{self, EntitySpawn, Level}, spec::GameSpec};
use std::collections::{BTreeSet, VecDeque};

pub fn validate_spec(spec: &GameSpec) -> Result<(), String> {
    if spec.levels > 8 || spec.room_cols.is_some_and(|n| n != 1) {
        return Err("jrpg supports 1..=8 stages of one 16x14 room".into());
    }
    if spec.mechanics.is_some() || !spec.dialogues.is_empty()
        || spec.rules.as_ref().is_some_and(|r| r.win_score_thousands.is_some())
        || spec.stage_overrides.iter().any(|s| s.enemy_behavior.is_some())
    {
        return Err("jrpg requires native party turns, not action-RPG mechanics, NPCs, enemy behavior or score wins".into());
    }
    Ok(())
}

fn passable(tile: u8) -> bool {
    matches!(tile, art::MT_EMPTY | art::MT_ITEM | art::MT_EXIT | art::MT_DECOR_ARCH | art::MT_DECOR_BUSH)
}

/// Validate the exact exploration contract before assembling cartridges.
pub fn validate_map(lvl: &Level, goal: u8) -> Result<(), String> {
    if lvl.width != 16 || lvl.height != 14 || lvl.grid.len() != 224 {
        return Err("jrpg maps must be 16x14".into());
    }
    if lvl.grid.iter().any(|&t| !passable(t) && !matches!(t, art::MT_GROUND_TOP | art::MT_GROUND_FILL | art::MT_TREE | art::MT_WATER)) {
        return Err("jrpg map contains an unsupported tile".into());
    }
    let valid = |x: u8, y: u8| (1..=14).contains(&x) && (2..=12).contains(&y);
    let index = |x: u8, y: u8| usize::from(y) * 16 + usize::from(x);
    if !valid(lvl.start.0, lvl.start.1) || !valid(lvl.exit.0, lvl.exit.1)
        || lvl.start == lvl.exit || lvl.get(lvl.start.0.into(), lvl.start.1.into()) != art::MT_EMPTY
        || lvl.get(lvl.exit.0.into(), lvl.exit.1.into()) != art::MT_EXIT
        || lvl.grid.iter().filter(|&&t| t == art::MT_EXIT).count() != 1
    {
        return Err("jrpg requires distinct interior start and one exit".into());
    }
    let mut spawns = BTreeSet::new();
    if lvl.entities.is_empty() || lvl.entities.len() > 8 || lvl.entities.iter().any(|e|
        !matches!(e.kind, level::ENT_WALKER | level::ENT_BOSS) || !valid(e.x,e.y)
        || lvl.get(e.x.into(), e.y.into()) != art::MT_EMPTY || (e.x,e.y) == lvl.start
        || !spawns.insert((e.x,e.y)))
        || lvl.entities.iter().filter(|e| e.kind == level::ENT_BOSS).count() != usize::from(lvl.has_boss)
    {
        return Err("jrpg requires 1..=8 distinct interior E/G encounter spawns, with at most one boss".into());
    }
    // Flood the pixel-walkable interior. Every mandatory encounter and exit
    // must be reachable and the quota cannot rely on inaccessible pickups.
    let initial = index(lvl.start.0,lvl.start.1);
    let mut queue = VecDeque::from([initial]);
    let mut seen = [false; 224];
    seen[initial] = true;
    while let Some(i) = queue.pop_front() {
        let (x,y) = (i % 16,i / 16);
        for j in [if x > 1 { i-1 } else { i }, if x < 14 { i+1 } else { i },
            if y > 2 { i-16 } else { i }, if y < 12 { i+16 } else { i }] {
            if !seen[j] && passable(lvl.grid[j]) {
                seen[j] = true;
                queue.push_back(j);
            }
        }
    }
    if !seen[index(lvl.exit.0,lvl.exit.1)] || lvl.entities.iter().any(|e| !seen[index(e.x,e.y)])
        || lvl.grid.iter().zip(seen).filter(|(t,reached)| **t == art::MT_ITEM && *reached).count() < usize::from(goal)
    {
        return Err("jrpg exit, mandatory encounters or pickup quota unreachable".into());
    }
    Ok(())
}

/// A seeded route through the Starwell. A straight central route keeps the
/// first encounter teachable; side alcoves and scenery differ by seed/stage.
pub fn generate(stage: usize, total: usize, seed: u64) -> Level {
    let mut lvl = Level { width: 16, height: 14, grid: vec![art::MT_EMPTY; 224],
        start: (3,7), exit: (13,7), entities: vec![
            EntitySpawn { kind: level::ENT_WALKER, x: 5, y: 7 },
            EntitySpawn { kind: if stage+1 == total { level::ENT_BOSS } else { level::ENT_WALKER }, x: 10, y: 7 },
        ], has_boss: stage+1 == total };
    for y in 0..14 {
        for x in 0..16 {
            if x == 0 || x == 15 || y < 2 || y == 13 {
                lvl.set(x,y,art::MT_GROUND_TOP);
            }
        }
    }
    for x in 3..13 {
        let y = 3 + (seed.wrapping_add(stage as u64).wrapping_add(x as u64) % 3) as usize;
        lvl.set(x,y,art::MT_TREE);
    }
    lvl.set(7,7,art::MT_ITEM);
    lvl.set(13,7,art::MT_EXIT);
    lvl
}
