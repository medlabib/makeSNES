//! Validated native SNES gameplay mechanics (abilities, enemy behaviors, interactions, objectives, boss phases).
use serde::{Deserialize, Serialize};
use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ability {
    AirJump,
    WallJump,
    AirDash,
    ChargeShot,
    SpinSlash,
    MagicBolt,
    DashRoll,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EnemyBehavior {
    Walker,
    Flyer,
    Jumper,
    Turret,
    Patrol,
    Wisp,
    Guard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Interaction {
    HealOnPickup,
    DropOnKill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Objective {
    Collect(u8),
    DefeatBoss,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    pub player_ticks: u8,
    pub enemy_ticks: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BossPhase {
    pub hp: u8,
    pub attack_ticks: u8,
}

/// Optional ordinary-enemy telegraphs and interruptible attacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EnemyCombat {
    pub windup_ticks: u8,
    pub recovery_ticks: u8,
    pub stagger_ticks: u8,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Mechanics {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ability: Option<Ability>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_behavior: Option<EnemyBehavior>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub interaction: Option<Interaction>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub objective: Option<Objective>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub boss_phases: Vec<BossPhase>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub enemy_combat: Option<EnemyCombat>,
    /// Native action-RPG relics, magic economy and switch puzzles.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progression: Option<bool>,
}

impl Mechanics {
    pub fn validate(&self, genre: &str, early_win: bool) -> Result<(), String> {
        use Ability::*;
        use EnemyBehavior::*;
        if let Some(a) = self.ability {
            let expected = match a {
                AirJump | WallJump | AirDash | ChargeShot => "platformer",
                SpinSlash | MagicBolt | DashRoll => "action-rpg",
            };
            if genre != expected {
                return Err(format!("mechanics.ability '{a:?}' is incompatible with genre '{genre}'"));
            }
        }
        if let Some(e) = self.enemy_behavior {
            let expected = match e {
                Walker | Flyer | Jumper | Turret => "platformer",
                Patrol | Wisp | Guard => "action-rpg",
            };
            if genre != expected && !(genre == "shmup" && expected == "platformer") {
                return Err(format!("mechanics.enemy_behavior '{e:?}' is incompatible with genre '{genre}'"));
            }
        }
        if let Some(Objective::Collect(n)) = self.objective {
            if !(1..=99).contains(&n) {
                return Err(format!("mechanics.objective.collect must be 1..=99, got {n}"));
            }
            if early_win {
                return Err("cannot combine mechanics.objective.collect with rules.win_score_thousands".into());
            }
        }
        if let Some(anim) = self.animation {
            if !(2..=30).contains(&anim.player_ticks) || !(2..=30).contains(&anim.enemy_ticks) {
                return Err("mechanics.animation ticks must be 2..=30".into());
            }
        }
        if let Some(c) = self.enemy_combat {
            if !matches!(genre, "platformer" | "action-rpg") {
                return Err("mechanics.enemy_combat requires platformer or action-rpg".into());
            }
            if !(8..=60).contains(&c.windup_ticks) || !(12..=120).contains(&c.recovery_ticks) || !(4..=30).contains(&c.stagger_ticks) {
                return Err("enemy_combat requires windup_ticks 8..=60, recovery_ticks 12..=120, stagger_ticks 4..=30".into());
            }
        }
        if self.progression == Some(true) && genre != "action-rpg" {
            return Err("mechanics.progression requires action-rpg".into());
        }
        if self.boss_phases.len() > 3 {
            return Err("mechanics.boss_phases allows at most 3 phases".into());
        }
        for bp in &self.boss_phases {
            if !(1..=32).contains(&bp.hp) || !(16..=180).contains(&bp.attack_ticks) {
                return Err("boss phase requires hp 1..=32 and attack_ticks 16..=180".into());
            }
        }
        Ok(())
    }

    pub fn emit_inc(out: &mut String, mech: Option<&Mechanics>) {
        let m = mech.cloned().unwrap_or_default();
        let ab = match m.ability {
            Some(Ability::AirJump) => 1,
            Some(Ability::WallJump) => 2,
            Some(Ability::AirDash) => 3,
            Some(Ability::ChargeShot) => 4,
            Some(Ability::SpinSlash) => 5,
            Some(Ability::MagicBolt) => 6,
            Some(Ability::DashRoll) => 7,
            None => 0,
        };
        let eb = match m.enemy_behavior {
            Some(EnemyBehavior::Flyer) => 2,
            Some(EnemyBehavior::Jumper) => 3,
            Some(EnemyBehavior::Turret) => 4,
            Some(EnemyBehavior::Wisp) => 2,
            Some(EnemyBehavior::Guard) => 3,
            _ => 1,
        };
        let (heal_pickup, drop_kill) = match m.interaction {
            Some(Interaction::HealOnPickup) => (1, 0),
            Some(Interaction::DropOnKill) => (0, 1),
            None => (0, 0),
        };
        let (obj_kind, obj_count) = match m.objective {
            Some(Objective::Collect(n)) => (1, n),
            Some(Objective::DefeatBoss) => (2, 1),
            None => (0, 0),
        };
        let anim = m.animation.unwrap_or(Animation { player_ticks: 8, enemy_ticks: 12 });
        let combat = m.enemy_combat.unwrap_or(EnemyCombat { windup_ticks: 24, recovery_ticks: 48, stagger_ticks: 12 });
        let _ = writeln!(out, "MECH_ENEMY_COMBAT = {}", m.enemy_combat.is_some() as u8);
        let _ = writeln!(out, "MECH_ENEMY_WINDUP = {}", combat.windup_ticks);
        let _ = writeln!(out, "MECH_ENEMY_RECOVERY = {}", combat.recovery_ticks);
        let _ = writeln!(out, "MECH_ENEMY_STAGGER = {}", combat.stagger_ticks);
        let _ = writeln!(out, "MECH_PROGRESSION = {}", m.progression.unwrap_or(false) as u8);
        let authored_boss = !m.boss_phases.is_empty();
        let mut phase_hp = [8, 0, 0];
        let mut phase_ticks = [64, 64, 64];
        for (i, p) in m.boss_phases.iter().take(3).enumerate() {
            phase_hp[i] = p.hp;
            phase_ticks[i] = p.attack_ticks;
        }
        let boss_hp: u8 = phase_hp.iter().sum();
        let _ = writeln!(out, "MECH_ABILITY = {ab}");
        let _ = writeln!(out, "MECH_ENEMY_DEFAULT = {eb}");
        let _ = writeln!(out, "MECH_HEAL_PICKUP = {heal_pickup}");
        let _ = writeln!(out, "MECH_DROP_KILL = {drop_kill}");
        let _ = writeln!(out, "MECH_OBJ_KIND = {obj_kind}");
        let _ = writeln!(out, "MECH_OBJ_COUNT = {obj_count}");
        let _ = writeln!(out, "MECH_ANIM_P = {}", anim.player_ticks);
        let _ = writeln!(out, "MECH_ANIM_E = {}", anim.enemy_ticks);
        let _ = writeln!(out, "MECH_BOSS_HP = {boss_hp}");
        let _ = writeln!(out, "MECH_BOSS_AUTHORED = {}", authored_boss as u8);
        for i in 0..3 {
            let _ = writeln!(out, "MECH_BOSS_HP{} = {}", i + 1, phase_hp[i]);
            let _ = writeln!(out, "MECH_BOSS_T{} = {}", i + 1, phase_ticks[i]);
        }
    }
}
