//! GameSpec (planner output) and deterministic FNV-1a keyword/rule planner for SNES games.
use crate::art;
use crate::engine::{MapLayout, NativeEngine};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct Player {
    pub sprite: String,
    pub abilities: Vec<String>,
}

impl Default for Player {
    fn default() -> Self {
        Player {
            sprite: "knight".into(),
            abilities: vec!["run".into(), "jump".into(), "air_dash".into(), "slash".into()],
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct VideoOptions {
    pub hdma_gradient: bool,
    pub parallax: bool,
    pub color_math: bool,
    pub mosaic_transitions: bool,
}

impl Default for VideoOptions {
    fn default() -> Self {
        Self { hdma_gradient: true, parallax: true, color_math: true, mosaic_transitions: true }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default, deny_unknown_fields)]
pub struct AudioOptions {
    pub echo_reverb: bool,
    pub stereo_pan: bool,
}

impl Default for AudioOptions {
    fn default() -> Self {
        Self { echo_reverb: true, stereo_pan: true }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
#[serde(default, deny_unknown_fields)]
pub struct GameSpec {
    pub title: String,
    pub genre: String,
    pub theme: String,
    pub player: Player,
    pub enemies: Vec<String>,
    pub collectibles: Vec<String>,
    pub levels: u8,
    pub screens: u8,
    pub mapper: String,
    pub sram: bool,
    pub seed: u64,
    pub tile_budget: u16,
    pub sprite_budget: u8,
    pub video: VideoOptions,
    pub audio: AudioOptions,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub level_themes: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub stage_overrides: Vec<crate::stage::StageOverride>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub music: Option<crate::music::MusicSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub npc_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story_line: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ending_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room_cols: Option<u8>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub dialogues: Vec<crate::story::DialogueEntry>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cutscenes: Vec<crate::story::CutsceneBeat>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub endings: Vec<crate::story::EndingVariant>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<crate::rules::GameRules>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mechanics: Option<crate::mechanics::Mechanics>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

impl Default for GameSpec {
    fn default() -> Self {
        Self {
            title: "CHRONO BLADE".into(),
            genre: "platformer".into(),
            theme: "emerald".into(),
            player: Player::default(),
            enemies: vec!["slime".into(), "wisp".into()],
            collectibles: vec!["gem".into()],
            levels: 3,
            screens: 4,
            mapper: "lorom".into(),
            sram: true,
            seed: 1,
            tile_budget: 512,
            sprite_budget: 128,
            video: VideoOptions::default(),
            audio: AudioOptions::default(),
            level_themes: vec![],
            stage_overrides: vec![],
            music: None,
            npc_text: None,
            story_line: None,
            ending_text: None,
            room_cols: None,
            dialogues: vec![],
            cutscenes: vec![],
            endings: vec![],
            rules: None,
            mechanics: None,
            notes: vec![],
        }
    }
}

pub fn validate_ascii_text(text: &str, field: &str, max_len: usize) -> Result<(), String> {
    if text.is_empty() || text.chars().count() > max_len {
        return Err(format!("{field} must be 1..={max_len} characters"));
    }
    if !text.bytes().all(|b| (0x20..=0x7E).contains(&b)) {
        return Err(format!("{field} contains non-printable ASCII characters"));
    }
    Ok(())
}

impl GameSpec {
    pub fn validate(&self) -> Result<(), String> {
        validate_ascii_text(&self.title, "title", 28)?;
        let engine = crate::engine::require(&self.genre)?;
        if !["lorom", "hirom"].contains(&self.mapper.as_str()) {
            return Err(format!("unknown mapper '{}' (supported: lorom, hirom)", self.mapper));
        }
        let max_levels = crate::engine::mapper_stage_limit(&self.mapper);
        if !(1..=max_levels).contains(&self.levels) {
            return Err(format!("levels must be 1..={max_levels} for mapper '{}'", self.mapper));
        }
        let max_screens = engine.max_screens;
        if !(2..=max_screens).contains(&self.screens) {
            return Err(format!("screens must be 2..={max_screens}"));
        }
        if !(1..=512).contains(&self.tile_budget) {
            return Err("tile_budget must be 1..=512".into());
        }
        if !(1..=128).contains(&self.sprite_budget) {
            return Err("sprite_budget must be 1..=128".into());
        }
        if !art::PLAYERS.contains(&self.player.sprite.as_str()) {
            return Err(format!("unknown player sprite '{}' (have: {})", self.player.sprite, art::PLAYERS.join(", ")));
        }
        if (self.enemies.is_empty() && self.genre != "mode7-racer") || self.enemies.len() > 4 {
            return Err("enemies must contain 1..=4 entries".into());
        }
        for e in &self.enemies {
            if !art::ENEMIES.contains(&e.as_str()) {
                return Err(format!("unknown enemy '{}' (have: {})", e, art::ENEMIES.join(", ")));
            }
        }
        if self.collectibles.is_empty() && !matches!(self.genre.as_str(), "mode7-racer" | "run-and-gun") {
            return Err("collectibles must contain at least one item".into());
        }
        for item in &self.collectibles {
            if !art::ITEMS.contains(&item.as_str()) {
                return Err(format!("unknown collectible '{}' (have: {})", item, art::ITEMS.join(", ")));
            }
        }
        if !art::THEMES.iter().any(|t| t.name == self.theme) {
            return Err(format!("unknown theme '{}'", self.theme));
        }
        for lt in &self.level_themes {
            if !art::THEMES.iter().any(|t| t.name == lt) {
                return Err(format!("unknown level_theme '{lt}'"));
            }
        }
        if let Some(rc) = self.room_cols {
            if !matches!(self.genre.as_str(), "action-rpg" | "jrpg" | "tactics") {
                return Err("room_cols requires genre 'action-rpg', 'jrpg' or 'tactics'".into());
            }
            if !(1..=4).contains(&rc) {
                return Err("room_cols must be 1..=4".into());
            }
        }
        if self.genre == "shmup" && !self.dialogues.is_empty() {
            return Err("shmup does not support NPC dialogues".into());
        }
        if let Some(ref s) = self.story_line {
            validate_ascii_text(s, "story_line", 64)?;
        }
        if let Some(ref s) = self.npc_text {
            validate_ascii_text(s, "npc_text", 200)?;
        }
        if let Some(ref s) = self.ending_text {
            validate_ascii_text(s, "ending_text", 200)?;
        }
        if let Some(ref m) = self.music {
            crate::music::compile_music(m, Some(self.audio.echo_reverb))?;
        }
        crate::rules::validate_rules(self)?;
        engine.validate_specific(self)?;
        if let Some(ref mech) = self.mechanics {
            let early_win = self.rules.as_ref().and_then(|r| r.win_score_thousands).is_some();
            mech.validate(&self.genre, early_win)?;
        }
        crate::stage::validate_stage_overrides(self)?;
        crate::story::validate_story(self)?;
        Ok(())
    }
}

/// Deterministic FNV-1a 64-bit hash used to seed the starter planner from an idea string.
pub fn fnv1a_64(text: &str) -> u64 {
    let mut h = 0xcbf29ce484222325u64;
    for b in text.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

/// Draft a deterministic `GameSpec` from a short natural-language idea using keyword rules.
pub fn plan_from_idea(idea: &str, seed_opt: Option<u64>) -> GameSpec {
    let lower = idea.to_ascii_lowercase();
    let genre = if ["mode7", "mode 7", "racer", "racing", "time trial", "time attack"].iter().any(|k| lower.contains(k)) {
        "mode7-racer"
    } else if ["run-and-gun", "run and gun", "top-down shooter", "top down shooter"].iter().any(|k| lower.contains(k)) {
        "run-and-gun"
    } else if ["shmup", "shoot-em-up", "shoot 'em up", "shoot 'em-up", "space shooter", "scrolling shooter", "starfighter"]
        .iter().any(|k| lower.contains(k))
    {
        "shmup"
    } else if ["beat-em-up", "beat em up", "belt brawler"].iter().any(|k| lower.contains(k)) {
        "beat-em-up"
    } else if ["fighting", "duel arena"].iter().any(|k| lower.contains(k)) {
        "fighting"
    } else if ["sports", "goalkeeping", "goal-scoring"].iter().any(|k| lower.contains(k)) {
        "sports"
    } else if ["grid tactics", "tactics", "tactical rpg"].iter().any(|k| lower.contains(k)) {
        "tactics"
    } else if ["jrpg", "turn-based rpg", "turn based rpg"].iter().any(|k| lower.contains(k)) {
        "jrpg"
    } else if ["rpg", "zelda", "dungeon", "relic", "quest", "crown", "sword", "temple", "castle", "realm", "adventure"]
        .iter()
        .any(|k| lower.contains(k))
    {
        "action-rpg"
    } else {
        "platformer"
    };

    plan_native(idea, &lower, seed_opt, crate::engine::require(genre).expect("registered keyword engine"))
}

/// Draft a starter for an explicitly selected native engine, overriding keywords.
pub fn plan_for_genre(idea: &str, seed_opt: Option<u64>, genre: &str) -> Result<GameSpec, String> {
    let engine = crate::engine::require(genre)?;
    Ok(plan_native(idea, &idea.to_ascii_lowercase(), seed_opt, engine))
}

fn plan_native(idea: &str, lower: &str, seed_opt: Option<u64>, engine: &NativeEngine) -> GameSpec {
    let genre = engine.genre;
    let seed = seed_opt.unwrap_or_else(|| fnv1a_64(lower));
    let theme = if lower.contains("ice") || lower.contains("snow") || lower.contains("frost") || lower.contains("glacier") {
        "glacier"
    } else if lower.contains("cave") || lower.contains("crypt") || lower.contains("cavern") || lower.contains("mine") {
        "cavern"
    } else if lower.contains("lava") || lower.contains("fire") || lower.contains("volcano") || lower.contains("ember") {
        "volcano"
    } else if lower.contains("space") || lower.contains("star") || lower.contains("cosmic") || lower.contains("neon") {
        "starfield"
    } else if lower.contains("dusk") || lower.contains("night") || lower.contains("twilight") {
        "twilight"
    } else if lower.contains("citadel") || lower.contains("fortress") || lower.contains("tower") {
        "citadel"
    } else if lower.contains("temple") || lower.contains("shrine") || lower.contains("sanctuary") {
        "sanctuary"
    } else if genre == "shmup" {
        "starfield"
    } else {
        "emerald"
    };

    let player_sprite = if genre == "mode7-racer" {
        "car"
    } else if genre == "run-and-gun" {
        "relay_courier"
    } else if genre == "shmup" {
        "ship"
    } else if lower.contains("cat") || lower.contains("fox") {
        "cat"
    } else if lower.contains("mage") || lower.contains("wizard") {
        "mage"
    } else if lower.contains("ranger") || lower.contains("archer") {
        "ranger"
    } else if lower.contains("mech") || lower.contains("robot") {
        "mech"
    } else {
        "knight"
    };

    let title_words: Vec<String> = idea
        .split_whitespace()
        .filter(|w| !w.is_empty())
        .take(4)
        .map(|w| w.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_uppercase())
        .filter(|w| !w.is_empty())
        .collect();
    let mut title = if title_words.is_empty() { "SNES QUEST".into() } else { title_words.join(" ") };
    if title.len() > 28 {
        title.truncate(28);
    }

    let (enemies, collectible, room_cols) = match engine.map_layout {
        MapLayout::Mode7Track => (vec![], "crystal", None),
        MapLayout::VerticalRunGun => (vec!["relay_pursuer".into(), "relay_sentry".into()], "crystal", None),
        MapLayout::FightingArena | MapLayout::BrawlerBelt | MapLayout::SportsArena => (vec!["guard".into(), "slime".into()], "gem", None),
        MapLayout::TacticsGrid => (vec!["slime".into(), "guard".into()], "gem", Some(1)),
        MapLayout::TurnBasedRoom => (vec!["slime".into(), "guard".into()], "gem", Some(1)),
        MapLayout::RoomGrid => (vec!["slime".into(), "wisp".into(), "guard".into()], "gem", Some(2)),
        MapLayout::ShmupGrid => (vec!["drone".into(), "skimmer".into()], "crystal", None),
        MapLayout::PlatformerGrid => (vec!["slime".into(), "drake".into()], "coin", None),
    };

    let procedural = genre == "action-rpg" && ["dungeon", "relic", "puzzle", "progression"].iter().any(|k| lower.contains(k));
    let mut story = crate::story::template_story(genre, 3);
    if genre == "run-and-gun" {
        story.story_line = "Restore the relay network".into();
        story.npc_text = "D-pad moves. A/X fires. Y selects weapons. P2 Start deploys together.".into();
        story.ending_text = "The relay is secure.".into();
        story.dialogues.clear();
        story.cutscenes.clear();
        story.endings.clear();
    }
    if matches!(genre, "fighting" | "beat-em-up" | "sports") {
        let (line, hint, end) = match engine.map_layout {
            MapLayout::FightingArena => ("Win the Copper Ring", "Left/Right moves. A light, X heavy, B block. Win two rounds.", "The ring is yours."),
            MapLayout::BrawlerBelt => ("Clear the Harbor Belt", "D-pad moves. A light, X heavy, B block. Clear foes and reach X.", "The harbor is safe."),
            _ => ("Score three Star Goals", "D-pad aims. A shoots. Beat the keeper three times before time expires.", "Three goals secured."),
        };
        story.story_line = line.into(); story.npc_text = hint.into(); story.ending_text = end.into();
        story.dialogues.clear(); story.cutscenes.clear(); story.endings.clear();
    }
    if genre == "tactics" {
        story.story_line = "Retake the Ember Watch".into();
        story.npc_text = "D-pad steps one tile (two moves each turn). A strikes facing enemy. B ends turn.".into();
        story.ending_text = "The watch is safe.".into();
        story.dialogues.clear();
        story.cutscenes.clear();
        story.endings.clear();
    }
    if genre == "jrpg" {
        story.story_line = "Restore the Starwell together".into();
        story.npc_text = "Approach foes. Up/Down selects Strike, Guard, or Mend. A confirms. Defeat all foes to leave.".into();
        story.ending_text = "Together you restored the Starwell.".into();
        story.dialogues.clear();
        story.cutscenes.clear();
        story.endings.clear();
    }
    if procedural {
        story.story_line = "Recover the vault relics".into();
        story.npc_text = "Y uses switches, chests and shrines. B strikes. With the Rune, A casts magic.".into();
        story.ending_text = "The vaults are quiet. The relics return to the light.".into();
        story.dialogues.clear();
        story.cutscenes.clear();
        story.endings.clear();
    }
    GameSpec {
        title,
        genre: genre.into(),
        theme: theme.into(),
        player: Player {
            sprite: player_sprite.into(),
            abilities: match engine.map_layout {
                MapLayout::Mode7Track => vec!["accelerate".into(), "brake".into(), "steer".into()],
                MapLayout::VerticalRunGun => vec!["move_8way".into(), "shoot".into(), "weapon_cycle".into(), "coop".into()],
                MapLayout::FightingArena => vec!["move_horizontal".into(), "light".into(), "heavy".into(), "block".into()],
                MapLayout::BrawlerBelt => vec!["move_8way".into(), "light".into(), "heavy".into(), "block".into()],
                MapLayout::SportsArena => vec!["aim".into(), "shoot_ball".into()],
                MapLayout::TacticsGrid => vec!["grid_move".into(), "adjacent_strike".into(), "end_turn".into()],
                MapLayout::TurnBasedRoom => vec!["move_8way".into(), "party_turns".into(), "strike".into(), "guard".into(), "mend".into()],
                MapLayout::RoomGrid => vec!["move_8way".into(), "sword".into(), "magic_bolt".into(), "dash".into()],
                MapLayout::ShmupGrid => vec!["flight".into(), "shoot".into()],
                MapLayout::PlatformerGrid => vec!["run".into(), "jump".into(), "air_jump".into(), "air_dash".into(), "shoot".into()],
            },
        },
        enemies,
        collectibles: if matches!(genre, "mode7-racer" | "run-and-gun") { vec![] } else { vec![collectible.into()] },
        levels: if matches!(genre, "jrpg" | "tactics" | "run-and-gun" | "fighting" | "beat-em-up" | "sports") { 2 } else { 3 },
        screens: if matches!(genre, "jrpg" | "tactics" | "run-and-gun" | "fighting" | "sports") { 2 } else { 4 },
        mapper: "lorom".into(),
        sram: true,
        seed,
        tile_budget: 512,
        sprite_budget: 128,
        video: VideoOptions::default(),
        audio: AudioOptions::default(),
        level_themes: vec![],
        stage_overrides: if genre == "jrpg" {
            vec![crate::stage::StageOverride { stage: 1, enemy_hp: Some(3), ..Default::default() },
                 crate::stage::StageOverride { stage: 2, enemy_hp: Some(4), ..Default::default() }]
        } else if matches!(genre, "fighting" | "beat-em-up") {
            vec![crate::stage::StageOverride { stage: 1, enemy_hp: Some(4), ..Default::default() },
                 crate::stage::StageOverride { stage: 2, enemy_hp: Some(5), ..Default::default() }]
        } else { vec![] },
        music: None,
        npc_text: Some(story.npc_text),
        story_line: Some(story.story_line),
        ending_text: Some(story.ending_text),
        room_cols,
        dialogues: story.dialogues,
        cutscenes: story.cutscenes,
        endings: story.endings,
        rules: Some(if matches!(genre, "tactics" | "fighting" | "beat-em-up") { crate::rules::GameRules { player_hp: Some(8), ..Default::default() } } else { crate::rules::GameRules::default() }),
        mechanics: procedural.then(|| crate::mechanics::Mechanics {
            progression: Some(true),
            enemy_combat: Some(crate::mechanics::EnemyCombat { windup_ticks: 24, recovery_ticks: 48, stagger_ticks: 12 }),
            boss_phases: vec![
                crate::mechanics::BossPhase { hp: 2, attack_ticks: 40 },
                crate::mechanics::BossPhase { hp: 2, attack_ticks: 28 },
            ],
            ..Default::default()
        }),
        notes: vec!["Generated by deterministic starter planner; edit freely.".into()],
    }
}
