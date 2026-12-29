//! Deterministic campaign direction. The native RPG progression profile shares
//! one resolved GameSpec and map set between the compiler and authoring tools.
use crate::{art, level, mechanics, spec::GameSpec, stage::{self, Relic}, story};
use level::{EntitySpawn, Level};

const RELICS: [Relic; 3] = [Relic::Rune, Relic::Blade, Relic::Ward];

/// Materialize a generated campaign without mutating the caller's design.
/// Authored maps bypass this function in build_rom.
pub fn generate(spec: &GameSpec) -> Result<(GameSpec, Vec<Level>), String> {
    spec.validate()?;
    let mut resolved = spec.clone();
    let mut levels = (0..spec.levels as usize).map(|i| {
        level::generate_campaign_level(&spec.genre, i, spec.levels as usize,
            spec.screens, spec.seed, spec.room_cols.unwrap_or(2))
    }).collect::<Vec<_>>();
    if spec.genre == "run-and-gun" {
        for (i,lvl) in levels.iter_mut().enumerate() {
            let goal = stage::resolve_stage_goal(spec,i);
            crate::run_gun::add_generated_cores(lvl,goal)?;
        }
    }
    if !spec.mechanics.as_ref().is_some_and(|m| m.progression == Some(true)) {
        return Ok((resolved, levels));
    }
    let mut guaranteed = 0;
    let mut beats = Vec::new();
    let count = levels.len();
    for (i, lvl) in levels.iter_mut().enumerate() {
        let final_stage = i + 1 == count;
        let stage_number = (i + 1) as u8;
        let default_mask = if final_stage || i >= 2 { 7 } else if i == 1 { 3 } else { 1 };
        let existing = resolved.stage_overrides.iter().position(|o| o.stage == stage_number);
        let ov = if let Some(index) = existing {
            &mut resolved.stage_overrides[index]
        } else {
            resolved.stage_overrides.push(stage::StageOverride { stage: stage_number, ..Default::default() });
            resolved.stage_overrides.last_mut().unwrap()
        };
        // Explicit choices win; only missing fields get procedural defaults.
        if ov.required_relics.is_empty() {
            ov.required_relics = RELICS.iter().copied().filter(|r| default_mask & r.bit() != 0).collect();
        }
        if ov.pickup_goal.is_none() && !matches!(spec.mechanics.as_ref().and_then(|m| m.objective), Some(mechanics::Objective::Collect(_))) {
            ov.pickup_goal = Some(if i == 0 { 1 } else { 2 });
        }
        ov.enemy_hp.get_or_insert(1 + i.min(2) as u8);
        if ov.enemy_behavior.is_none() && spec.mechanics.as_ref().and_then(|m| m.enemy_behavior).is_none() {
            ov.enemy_behavior = Some(if i == 0 { mechanics::EnemyBehavior::Patrol }
                else if i.is_multiple_of(2) { mechanics::EnemyBehavior::Wisp }
                else { mechanics::EnemyBehavior::Guard });
        }
        if ov.theme.is_none() && spec.level_themes.get(i).is_none() {
            ov.theme = Some(if i == 0 { spec.theme.as_str() }
                else if final_stage { if spec.theme == "citadel" { "sanctuary" } else { "citadel" } }
                else { ["cavern", "glacier", "sanctuary", "twilight", "volcano"][i % 5] }.into());
        }
        let required = stage::resolve_relic_goal(&resolved, i);
        let local = required & !guaranteed;
        // Provide a Rune in the opening even if the designer makes it optional.
        let offered = local | if i == 0 { Relic::Rune.bit() } else { 0 };
        let sealed = i > 0 || final_stage;
        furnish(lvl, offered, sealed, i, spec.seed);
        let goal = stage::resolve_stage_goal(&resolved, i);
        if !level::rpg_exit_route(lvl, local, goal) {
            return Err(format!("generated stage {stage_number} has no proven route to exit with its {goal} pickups and required relics"));
        }
        if i < 3 || final_stage {
            let hint = if sealed { "Y opens the switch and chests." } else { "B strikes. Rune unlocks A magic." };
            let names = RELICS.iter().filter(|r| local & r.bit() != 0)
                .map(|r| match r { Relic::Rune => "Rune", Relic::Blade => "Blade", Relic::Ward => "Ward" })
                .collect::<Vec<_>>().join(", ");
            let need = if names.is_empty() { "Keep your relics.".to_string() } else { format!("Find {names}.") };
            beats.push(story::CutsceneBeat {
                after_level: i as u8, flag_req: None, flag_set: None, speaker: Some("Keeper".into()),
                song: Some(stage::resolve_stage_song(&resolved, i)),
                text: format!("Vault {stage_number}. {hint} {need} Collect {goal} shards."),
            });
        }
        guaranteed |= required;
    }
    // Keep supplied writing intact; generate concise in-game instructions only
    // for a campaign without authored cutscenes.
    if resolved.cutscenes.is_empty() { resolved.cutscenes = beats; }
    resolved.story_line.get_or_insert_with(|| "Recover the vault relics".into());
    resolved.npc_text.get_or_insert_with(|| "Y uses switches, chests and shrines. B strikes. With the Rune, A casts magic.".into());
    resolved.ending_text.get_or_insert_with(|| "The vaults are quiet. The relics return to the light.".into());
    resolved.stage_overrides.sort_by_key(|o| o.stage);
    resolved.validate()?;
    stage::validate_progression_levels(&resolved, &levels)?;
    Ok((resolved, levels))
}

/// The first room introduces objectives, then a single seeded switch opens a
/// genuine choke point. Later rooms retain their independent key gates.
fn furnish(lvl: &mut Level, offered: u8, sealed: bool, stage_idx: usize, seed: u64) {
    let single = lvl.width == 16;
    let far = if single { 9 } else { 20 };
    // Guaranteed ground-route shards; secret cache rewards are never mandatory
    // under the default quota.
    lvl.set(7, 7, art::MT_ITEM);
    if stage_idx > 0 { lvl.set(4, 7, art::MT_ITEM); }
    // Optional treasure nook: one entrance, with the original chest in the
    // first room serving as a key source. No treasure behind its own key.
    for (x,y) in [(2,4), (4,4), (3,3)] { lvl.set(x, y, art::MT_GROUND_TOP); }
    lvl.set(3, 4, art::MT_ITEM);
    lvl.set(3, 5, art::MT_DOOR);
    if sealed {
        let gate = if single { 8 } else { 15 };
        if single {
            for y in 2..13 { lvl.set(gate, y, art::MT_GROUND_TOP); }
        } else {
            lvl.set(gate, 6, art::MT_GROUND_TOP);
            lvl.set(gate, 8, art::MT_GROUND_TOP);
            // The replaced first-room key is no longer necessary. Preserve
            // the independent key supply for subsequent rooms.
            lvl.entities.retain(|e| e.kind != level::ENT_KEY || e.x >= 16);
        }
        lvl.set(gate, 7, art::MT_SEAL);
        let sy = if seed.wrapping_add(stage_idx as u64).is_multiple_of(2) { 5 } else { 9 };
        lvl.set(6, sy, art::MT_SWITCH);
        lvl.set(far + 1, 10, art::MT_SHRINE);
    } else {
        lvl.set(6, 10, art::MT_SHRINE);
    }
    // Rune before the first choke point; Blade and Ward behind it. Every
    // offered relic has a reserved, traversable tile, never an enemy spawn.
    let positions = [(5, 7), (if sealed { far } else { 6 }, 7), (if sealed { far+1 } else { 8 }, 7)];
    for (relic, (x, y)) in RELICS.into_iter().zip(positions) {
        if offered & relic.bit() != 0 { lvl.set(x, y, relic.tile()); }
    }
    // Move the original first walker clear of the relic and switch route.
    // Preserve the boss and every other room's authored spawn.
    for e in lvl.entities.iter_mut().filter(|e| e.kind == level::ENT_WALKER && e.x < 16) {
        *e = EntitySpawn { kind: level::ENT_WALKER, x: 10, y: if sealed { 5 } else { 9 } };
    }
}
