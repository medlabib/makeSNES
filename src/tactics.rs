//! Grid tactics authoring contract, sharing the bounded single-room topology.
use crate::{art, jrpg, level::Level, spec::GameSpec};

pub fn validate_spec(spec: &GameSpec) -> Result<(), String> {
    jrpg::validate_spec(spec).map_err(|e| e.replace("jrpg", "tactics"))?;
    if spec.rules.as_ref().is_some_and(|r| r.speed_preset.is_some()) {
        return Err("tactics uses discrete grid movement, not pixel speed presets".into());
    }
    Ok(())
}

pub fn validate_map(lvl: &Level, goal: u8) -> Result<(), String> {
    jrpg::validate_map(lvl,goal).map_err(|e| e.replace("jrpg", "tactics"))?;
    if lvl.entities.len() > 4 {
        return Err("tactics supports at most four opponents per stage".into());
    }
    Ok(())
}

/// Original tactical corridor, with a seeded side alcove. No real-time enemy
/// movement: the native opponent phase owns all movement and damage.
pub fn generate(stage: usize, seed: u64) -> Level {
    let mut map = jrpg::generate(stage,usize::MAX,seed);
    map.entities[0].x = 5;
    map.entities[1].x = 9;
    map.set(8,8,art::MT_GROUND_TOP);
    map
}
