//! Compile-time catalog of implemented native 65C816 engines.
//! Adding an entry is only valid after its native runtime and acceptance tests exist.
use crate::spec::GameSpec;
use serde::Serialize;

/// Map/validation profile. Exhaustive dispatch prevents new formats silently
/// falling through to the platformer or emitting the wrong stage data.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum MapLayout {
    PlatformerGrid,
    RoomGrid,
    TurnBasedRoom,
    TacticsGrid,
    FightingArena,
    BrawlerBelt,
    SportsArena,
    ShmupGrid,
    Mode7Track,
    VerticalRunGun,
}

#[derive(Serialize)]
pub struct NativeEngine {
    pub genre: &'static str,
    pub native_features: &'static [&'static str],
    pub max_screens: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub max_stages: Option<u8>,
    pub map_layout: MapLayout,
    pub ppu_mode: u8,
    pub runtime_entry: &'static str,
    #[serde(skip)]
    pub(crate) runtime_source: &'static str,
}

pub const RUN_GUN_STAGE_LIMIT: u8 = 8;
const STANDARD_SCREENS: u8 = (crate::level::MAX_LEVEL_WIDTH / 16) as u8;
const RUN_GUN_SCREENS: u8 = (crate::level::MAX_RUN_GUN_WIDTH / 16) as u8;

/// Compile-time engines with native source; new candidates require strict CI acceptance.
/// This is not a runtime plugin loader.
pub static NATIVE_ENGINES: [NativeEngine; 10] = [
    NativeEngine {
        genre: "platformer",
        native_features: &["run/jump", "air or wall jump", "air dash", "charge shot", "one-way platforms", "boss phases", "story"],
        max_screens: STANDARD_SCREENS, max_stages: None,
        map_layout: MapLayout::PlatformerGrid, ppu_mode: 1,
        runtime_entry: "asm/platformer.s",
        runtime_source: include_str!("../asm/platformer.s"),
    },
    NativeEngine {
        genre: "action-rpg",
        native_features: &["eight-way movement", "melee/magic", "relic progression", "switch/key/door puzzles", "boss phases", "story"],
        max_screens: STANDARD_SCREENS, max_stages: None,
        map_layout: MapLayout::RoomGrid, ppu_mode: 1,
        runtime_entry: "asm/action_rpg.s",
        runtime_source: include_str!("../asm/action_rpg.s"),
    },
    NativeEngine {
        genre: "jrpg",
        native_features: &["room exploration", "two-member party", "menu-command turns", "strike/guard/mend", "encounter-gated exits"],
        max_screens: 2, max_stages: Some(8),
        map_layout: MapLayout::TurnBasedRoom, ppu_mode: 1,
        runtime_entry: "asm/action_rpg.s",
        runtime_source: include_str!("../asm/action_rpg.s"),
    },
    NativeEngine {
        genre: "tactics",
        native_features: &["grid movement", "movement/attack action points", "explicit end turn", "deterministic opponent turns", "encounter-gated objectives"],
        max_screens: 2, max_stages: Some(8),
        map_layout: MapLayout::TacticsGrid, ppu_mode: 1,
        runtime_entry: "asm/action_rpg.s",
        runtime_source: include_str!("../asm/action_rpg.s"),
    },
    NativeEngine {
        genre: "fighting",
        native_features: &["one-on-one CPU duels", "light/heavy melee", "block", "timed best-of-three rounds"],
        max_screens: 2, max_stages: Some(8),
        map_layout: MapLayout::FightingArena, ppu_mode: 1,
        runtime_entry: "asm/platformer.s",
        runtime_source: include_str!("../asm/platformer.s"),
    },
    NativeEngine {
        genre: "beat-em-up",
        native_features: &["horizontal hardware scrolling", "depth-lane movement", "light/heavy melee", "approaching opponents", "clear-and-exit stages"],
        max_screens: STANDARD_SCREENS, max_stages: Some(8),
        map_layout: MapLayout::BrawlerBelt, ppu_mode: 1,
        runtime_entry: "asm/platformer.s",
        runtime_source: include_str!("../asm/platformer.s"),
    },
    NativeEngine {
        genre: "sports",
        native_features: &["goal-scoring time attack", "free aiming", "native ball flight", "CPU goalkeeper", "goal/miss counters"],
        max_screens: 2, max_stages: Some(8),
        map_layout: MapLayout::SportsArena, ppu_mode: 1,
        runtime_entry: "asm/platformer.s",
        runtime_source: include_str!("../asm/platformer.s"),
    },
    NativeEngine {
        genre: "shmup",
        native_features: &["horizontal autoscroll", "flight/fire", "enemy waves", "pickup/guardian gates", "boss phases"],
        max_screens: STANDARD_SCREENS, max_stages: None,
        map_layout: MapLayout::ShmupGrid, ppu_mode: 1,
        runtime_entry: "asm/platformer.s",
        runtime_source: include_str!("../asm/platformer.s"),
    },
    NativeEngine {
        genre: "mode7-racer",
        native_features: &["Mode 7 time attack", "steering/throttle/brake", "boost strips", "stage clocks"],
        max_screens: STANDARD_SCREENS, max_stages: None,
        map_layout: MapLayout::Mode7Track, ppu_mode: 7,
        runtime_entry: "asm/mode7_racer.s",
        runtime_source: include_str!("../asm/mode7_racer.s"),
    },
    NativeEngine {
        genre: "run-and-gun",
        native_features: &["vertical scrolling", "two-player co-op", "four native weapons", "relay objectives", "guarded extraction", "pause"],
        max_screens: RUN_GUN_SCREENS, max_stages: Some(RUN_GUN_STAGE_LIMIT),
        map_layout: MapLayout::VerticalRunGun, ppu_mode: 1,
        runtime_entry: "asm/run_gun.s",
        runtime_source: include_str!("../asm/run_gun.s"),
    },
];

pub fn find(genre: &str) -> Option<&'static NativeEngine> {
    NATIVE_ENGINES.iter().find(|engine| engine.genre == genre)
}

pub fn require(genre: &str) -> Result<&'static NativeEngine, String> {
    find(genre).ok_or_else(|| {
        let supported = NATIVE_ENGINES.iter().map(|engine| engine.genre).collect::<Vec<_>>().join(", ");
        format!("unknown genre '{genre}' (supported: {supported})")
    })
}

/// Mapper limits are applied independently of the engine's native ceiling.
/// Call after validating the mapper name (legacy generators use LoROM).
pub fn mapper_stage_limit(mapper: &str) -> u8 {
    if mapper == "hirom" { 32 } else { 16 }
}

impl NativeEngine {
    pub fn max_width(&self) -> usize {
        usize::from(self.max_screens) * 16
    }

    pub fn stage_limit(&self, mapper: &str) -> u8 {
        let limit = mapper_stage_limit(mapper);
        self.max_stages.unwrap_or(limit).min(limit)
    }

    pub(crate) fn validate_specific(&self, spec: &GameSpec) -> Result<(), String> {
        match self.map_layout {
            MapLayout::FightingArena | MapLayout::BrawlerBelt | MapLayout::SportsArena => crate::arcade::validate_spec(spec),
            MapLayout::TacticsGrid => crate::tactics::validate_spec(spec),
            MapLayout::TurnBasedRoom => crate::jrpg::validate_spec(spec),
            MapLayout::Mode7Track => crate::race::validate_spec(spec),
            MapLayout::VerticalRunGun => crate::run_gun::validate_spec(spec),
            MapLayout::PlatformerGrid | MapLayout::RoomGrid | MapLayout::ShmupGrid => Ok(()),
        }
    }
}
