//! Per-stage creative direction overrides (theme, soundtrack cue, enemy behavior, HDMA sky).
use crate::art;
use crate::mechanics::EnemyBehavior;
use crate::spec::GameSpec;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct StageOverride {
    /// 1-based stage index (`1..=spec.levels`).
    pub stage: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<String>,
    /// Soundtrack slot (`0` = main, `1` = alt, `2` = boss).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub song: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub enemy_behavior: Option<EnemyBehavior>,
}

pub fn validate_stage_overrides(spec: &GameSpec) -> Result<(), String> {
    for ov in &spec.stage_overrides {
        if ov.stage == 0 || ov.stage > spec.levels {
            return Err(format!("stage_override stage {} out of range 1..={}", ov.stage, spec.levels));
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
