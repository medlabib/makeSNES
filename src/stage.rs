//! Per-stage creative direction overrides (theme, soundtrack cue, enemy behavior, HDMA sky).
use crate::{art, level};
use crate::mechanics::{EnemyBehavior, Objective};
use std::collections::BTreeSet;
use crate::spec::GameSpec;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Relic {
    Rune,
    Blade,
    Ward,
}

impl Relic {
    pub fn tile(self) -> u8 {
        match self {
            Self::Rune => art::MT_RUNE,
            Self::Blade => art::MT_BLADE,
            Self::Ward => art::MT_WARD,
        }
    }

    pub fn bit(self) -> u8 {
        match self {
            Self::Rune => 1,
            Self::Blade => 2,
            Self::Ward => 4,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StageOverride {
    /// 1-based stage index (`1..=spec.levels`).
    pub stage: u8,
    /// Optional native run-and-gun HUD caption (printable ASCII, up to 20 chars).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// Soundtrack slot (`0` = main, `1` = alt, `2` = boss).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub song: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enemy_behavior: Option<EnemyBehavior>,
    /// Required stage-local pickups; zero explicitly disables a global collect objective.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pickup_goal: Option<u8>,
    /// Ordinary enemy hit points; bosses and noncombat entities are unaffected.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enemy_hp: Option<u8>,
    /// Opt-in Down-through traversal on one-way platforms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drop_through: Option<bool>,
    /// Mode 7 time limit in 60 Hz gameplay updates.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub race_time_limit: Option<u16>,
    /// Required RPG inventory relics for this stage's exit.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub required_relics: Vec<Relic>,
}

pub fn validate_stage_overrides(spec: &GameSpec) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for ov in &spec.stage_overrides {
        if ov.stage == 0 || ov.stage > spec.levels {
            return Err(format!("stage_override stage {} out of range 1..={}", ov.stage, spec.levels));
        }
        if !seen.insert(ov.stage) {
            return Err(format!("duplicate stage_override for stage {}", ov.stage));
        }
        if ov.name.as_ref().is_some_and(|name| spec.genre != "run-and-gun" || name.is_empty() || name.len() > 20 || !name.bytes().all(|b| (32..=126).contains(&b))) {
            return Err("stage name requires run-and-gun and 1..=20 printable ASCII characters".into());
        }
        if ov.pickup_goal.is_some_and(|goal| goal > 99) {
            return Err(format!("stage {} pickup_goal must be 0..=99", ov.stage));
        }
        if ov.enemy_hp.is_some_and(|hp| !(1..=8).contains(&hp)) {
            return Err(format!("stage {} enemy_hp must be 1..=8", ov.stage));
        }
        if ov.drop_through == Some(true) && spec.genre != "platformer" {
            return Err("drop_through requires platformer".into());
        }
        if ov.race_time_limit.is_some_and(|limit| spec.genre != "mode7-racer" || !(180..=1800).contains(&limit)) {
            return Err("race_time_limit requires mode7-racer and 180..=1800 updates".into());
        }
        if !ov.required_relics.is_empty() {
            if spec.genre != "action-rpg" || !spec.mechanics.as_ref().is_some_and(|m| m.progression == Some(true)) {
                return Err("required_relics needs action-rpg mechanics.progression".into());
            }
            let mut mask = 0;
            for relic in &ov.required_relics {
                if mask & relic.bit() != 0 {
                    return Err(format!("stage {} has duplicate required relic", ov.stage));
                }
                mask |= relic.bit();
            }
        }
        if let Some(ref th) = ov.theme {
            if !art::THEMES.iter().any(|t| t.name == th) {
                return Err(format!("stage {} unknown theme '{th}'", ov.stage));
            }
        }
        if let Some(song) = ov.song {
            if song > 2 {
                return Err(format!("stage {} song must be 0..=2, got {song}", ov.stage));
            }
        }
        if let Some(eb) = ov.enemy_behavior {
            let ok = if spec.genre == "action-rpg" {
                matches!(eb, EnemyBehavior::Patrol | EnemyBehavior::Wisp | EnemyBehavior::Guard)
            } else {
                matches!(eb, EnemyBehavior::Walker | EnemyBehavior::Flyer | EnemyBehavior::Jumper | EnemyBehavior::Turret)
            };
            if !ok {
                return Err(format!("stage {} enemy_behavior '{eb:?}' incompatible with genre '{}'", ov.stage, spec.genre));
            }
        }
    }
    Ok(())
}

/// Resolve the active soundtrack cue (`0..=2`) for 0-based stage index.
pub fn resolve_stage_song(spec: &GameSpec, stage_idx: usize) -> u8 {
    let one_based = (stage_idx + 1) as u8;
    spec.stage_overrides
        .iter()
        .find(|o| o.stage == one_based)
        .and_then(|o| o.song)
        .unwrap_or(if stage_idx + 1 == spec.levels as usize { 2 } else if stage_idx % 2 == 1 { 1 } else { 0 })
}

/// Resolve the active theme name for 0-based stage index.
pub fn resolve_stage_theme(spec: &GameSpec, stage_idx: usize) -> &str {
    let one_based = (stage_idx + 1) as u8;
    if let Some(th) = spec.stage_overrides.iter().find(|o| o.stage == one_based).and_then(|o| o.theme.as_deref()) {
        return th;
    }
    if let Some(th) = spec.level_themes.get(stage_idx) {
        return th.as_str();
    }
    spec.theme.as_str()
}

/// Resolve native stage rules from authored overrides, retaining the old default campaign.
pub fn resolve_stage_goal(spec: &GameSpec, stage_idx: usize) -> u8 {
    spec.stage_overrides.iter().find(|o| o.stage as usize == stage_idx + 1)
        .and_then(|o| o.pickup_goal)
        .unwrap_or(match spec.mechanics.as_ref().and_then(|m| m.objective) {
            Some(Objective::Collect(n)) => n,
            _ => 0,
        })
}

pub fn resolve_enemy_hp(spec: &GameSpec, stage_idx: usize) -> u8 {
    spec.stage_overrides.iter().find(|o| o.stage as usize == stage_idx + 1)
        .and_then(|o| o.enemy_hp).unwrap_or(1)
}

pub fn resolve_drop_through(spec: &GameSpec, stage_idx: usize) -> bool {
    spec.stage_overrides.iter().find(|o| o.stage as usize == stage_idx + 1)
        .and_then(|o| o.drop_through).unwrap_or(false)
}

/// Resolve generic E markers. Explicit F/J/T and special entities stay authored.
pub fn resolve_enemy_kind(spec: &GameSpec, stage_idx: usize) -> u8 {
    let behavior = spec.stage_overrides.iter().find(|o| o.stage as usize == stage_idx + 1)
        .and_then(|o| o.enemy_behavior)
        .or_else(|| spec.mechanics.as_ref().and_then(|m| m.enemy_behavior));
    match behavior {
        Some(EnemyBehavior::Flyer | EnemyBehavior::Wisp) => level::ENT_FLYER,
        Some(EnemyBehavior::Jumper | EnemyBehavior::Guard) => level::ENT_JUMPER,
        Some(EnemyBehavior::Turret) => level::ENT_TURRET,
        _ => level::ENT_WALKER,
    }
}

/// Resolve the native inventory gate for a stage.
pub fn resolve_relic_goal(spec: &GameSpec, stage_idx: usize) -> u8 {
    spec.stage_overrides.iter().find(|o| o.stage as usize == stage_idx + 1)
        .map_or(0, |o| o.required_relics.iter().fold(0, |mask, r| mask | r.bit()))
}

/// Check that a required relic is either offered locally or guaranteed by a
/// previous exit. An optional relic left behind must never softlock a later stage.
pub fn validate_progression_levels(spec: &GameSpec, levels: &[level::Level]) -> Result<(), String> {
    let enabled = spec.genre == "action-rpg" && spec.mechanics.as_ref().is_some_and(|m| m.progression == Some(true));
    let mut guaranteed = 0u8;
    for (i, lvl) in levels.iter().enumerate() {
        if !enabled {
            if lvl.grid.iter().any(|&t| t >= art::MT_RUNE) {
                return Err(format!("stage {} progression tiles require action-rpg mechanics.progression", i + 1));
            }
            continue;
        }
        let switches = lvl.grid.iter().filter(|&&t| t == art::MT_SWITCH).count();
        let seals = lvl.grid.contains(&art::MT_SEAL);
        if switches > 1 || (switches == 1) != seals || lvl.grid.contains(&art::MT_SWITCH_ON) {
            return Err(format!("stage {} requires one S switch paired with its L seals (no preactivated switches)", i + 1));
        }
        let mut local = 0;
        for (tile, relic) in [(art::MT_RUNE, Relic::Rune), (art::MT_BLADE, Relic::Blade), (art::MT_WARD, Relic::Ward)] {
            if lvl.grid.contains(&tile) { local |= relic.bit(); }
        }
        let required = resolve_relic_goal(spec, i);
        if required & !(guaranteed | local) != 0 {
            return Err(format!("stage {} required relic must be offered locally or guaranteed by an earlier exit", i + 1));
        }
        guaranteed |= required;
    }
    Ok(())
}
