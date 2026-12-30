//! Validated `GameSpec.rules` tuning schema emitted as compile-time 65C816 constants in `config.inc`.
use crate::spec::GameSpec;
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct GameRules {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub difficulty: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lives: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_hp: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub player_mp: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub win_score_thousands: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gravity: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump_power: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub coyote_frames: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jump_buffer_frames: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dash_speed: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub speed_preset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub magic_cost: Option<u8>,
}

fn check_range(val: Option<u8>, lo: u8, hi: u8, name: &str) -> Result<(), String> {
    if let Some(v) = val {
        if !(lo..=hi).contains(&v) {
            return Err(format!("rules.{name} must be {lo}..={hi}, got {v}"));
        }
    }
    Ok(())
}

fn check_enum(val: Option<&str>, allowed: &[&str], name: &str) -> Result<(), String> {
    if let Some(s) = val {
        if !allowed.contains(&s) {
            return Err(format!("rules.{name} '{s}' invalid (expected: {})", allowed.join(", ")));
        }
    }
    Ok(())
}

pub fn validate_rules(spec: &GameSpec) -> Result<(), String> {
    let Some(ref r) = spec.rules else {
        return Ok(());
    };
    check_enum(r.difficulty.as_deref(), &["easy", "normal", "hard"], "difficulty")?;
    check_range(r.lives, 1, 9, "lives")?;
    check_range(r.player_hp, 1, 8, "player_hp")?;
    check_range(r.player_mp, 0, 12, "player_mp")?;
    check_range(r.win_score_thousands, 1, 9, "win_score_thousands")?;
    check_range(r.gravity, 0x28, 0x78, "gravity")?;
    check_enum(r.jump_power.as_deref(), &["low", "normal", "high", "moon"], "jump_power")?;
    check_range(r.coyote_frames, 0, 12, "coyote_frames")?;
    check_range(r.jump_buffer_frames, 0, 12, "jump_buffer_frames")?;
    check_range(r.dash_speed, 2, 6, "dash_speed")?;
    check_enum(r.speed_preset.as_deref(), &["slow", "normal", "fast"], "speed_preset")?;
    check_range(r.magic_cost, 1, 4, "magic_cost")?;
    if r.jump_power.as_deref() == Some("low") && r.gravity.unwrap_or(0x48) > 0x68 {
        return Err("rules.jump_power 'low' with high gravity makes gaps unjumpable".into());
    }
    if (r.player_mp.is_some() || r.magic_cost.is_some()) && !matches!(spec.genre.as_str(), "action-rpg" | "jrpg") {
        return Err("rules.player_mp and rules.magic_cost require action-rpg or jrpg".into());
    }
    if (r.gravity.is_some() || r.jump_power.is_some() || r.coyote_frames.is_some() || r.jump_buffer_frames.is_some())
        && spec.genre != "platformer"
    {
        return Err("platformer jump/gravity rules require genre 'platformer'".into());
    }
    if r.dash_speed.is_some() && !matches!(spec.genre.as_str(), "platformer" | "action-rpg") {
        return Err("rules.dash_speed requires platformer or action-rpg".into());
    }
    Ok(())
}

/// Emit `config.inc` numeric constants consumed by the 65C816 engines.
pub fn emit_rules_inc(out: &mut String, spec: &GameSpec) {
    let d = GameRules::default();
    let r = spec.rules.as_ref().unwrap_or(&d);
    let (diff, invuln) = match r.difficulty.as_deref() {
        Some("easy") => (0u8, 72u8),
        Some("hard") => (2u8, 28u8),
        _ => (1u8, 48u8),
    };
    let jump_vy: u16 = match r.jump_power.as_deref() {
        Some("low") => 0x0380,
        Some("high") => 0x04A0,
        Some("moon") => 0x03F0,
        _ => 0x0420,
    };
    let grav: u8 = match (r.gravity, r.jump_power.as_deref()) {
        (Some(g), _) => g,
        (None, Some("moon")) => 0x2C,
        _ => 0x48,
    };
    let move_px: u8 = match r.speed_preset.as_deref() {
        Some("slow") => 1,
        Some("fast") => 3,
        _ => 2,
    };
    let _ = writeln!(out, "RULE_DIFFICULTY = {diff}");
    let _ = writeln!(out, "RULE_INVULN = {invuln}");
    let _ = writeln!(out, "RULE_LIVES = {}", r.lives.unwrap_or(3));
    let _ = writeln!(out, "RULE_PLAYER_HP = {}", r.player_hp.unwrap_or(5));
    let _ = writeln!(out, "RULE_PLAYER_MP = {}", r.player_mp.unwrap_or(6));
    let _ = writeln!(out, "RULE_WIN_THOUS = {}", r.win_score_thousands.unwrap_or(0));
    let _ = writeln!(out, "RULE_GRAVITY = ${grav:02X}");
    let _ = writeln!(out, "RULE_JUMP_VY = ${jump_vy:04X}");
    let _ = writeln!(out, "RULE_COYOTE = {}", r.coyote_frames.unwrap_or(6));
    let _ = writeln!(out, "RULE_JUMP_BUF = {}", r.jump_buffer_frames.unwrap_or(6));
    let _ = writeln!(out, "RULE_DASH_SPEED = {}", r.dash_speed.unwrap_or(4));
    let _ = writeln!(out, "RULE_MOVE_SPEED = {move_px}");
    let _ = writeln!(out, "RULE_MAGIC_COST = {}", r.magic_cost.unwrap_or(1));
}
