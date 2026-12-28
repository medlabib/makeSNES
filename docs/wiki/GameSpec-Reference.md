# GameSpec Reference

All schemas live under [`docs/`](../../) (`game-spec.schema.json`, `rules.schema.json`, `mechanics.schema.json`, `level.schema.json`, `music.schema.json`, `replay.schema.json`). Unknown JSON fields are rejected (`deny_unknown_fields`).

## Top-Level Fields

| Field | Type / Range | Default | Notes |
| --- | --- | --- | --- |
| `title` | printable ASCII, 1–28 chars | `"CHRONO BLADE"` | Uppercased & padded to 21 bytes in SNES internal header |
| `genre` | `"platformer"` \| `"action-rpg"` | `"platformer"` | Phase 1 engines |
| `theme` | 1 of 8 themes | `"emerald"` | `emerald`, `glacier`, `cavern`, `volcano`, `starfield`, `twilight`, `citadel`, `sanctuary` |
| `player` | `{ sprite, abilities }` | `knight` | Sprites: `knight`, `cat`, `mage`, `ranger`, `mech` |
| `enemies` | 1–4 enemy names | `["slime", "wisp"]` | Built-in enemy sprites |
| `collectibles` | >= 1 item name | `["gem"]` | First entry sets stage item sprite |
| `levels` | `1..=16` (LoROM) / `1..=32` (HiROM) | `3` | Campaign stage count |
| `screens` | `2..=8` | `4` | Width per stage in 256px screens |
| `mapper` | `"lorom"` \| `"hirom"` | `"lorom"` | FastROM `$30` (256 KB) or `$31` (512 KB) |
| `sram` | bool | `true` | Enables 8 KB checksummed battery SRAM |
| `seed` | u64 | `1` | Deterministic level generator seed |
| `tile_budget` | `1..=512` | `512` | BG1 4bpp tile ceiling |
| `sprite_budget` | `1..=128` | `128` | Hardware OAM slot ceiling |
| `video` | `{ hdma_gradient, parallax, color_math, mosaic_transitions }` | all `true` | S-PPU Mode 1 feature flags |
| `audio` | `{ echo_reverb, stereo_pan }` | all `true` | SPC700 stereo echo & pan flags |
| `level_themes` | `string[]` | `[]` | Optional per-stage theme list |
| `stage_overrides` | `StageOverride[]` | `[]` | Per-stage `theme`, `song` (`0..=2`), and `enemy_behavior` |
| `room_cols` | `1..=4` | `None` | Multi-room dungeon columns (`action-rpg`) |
| `rules` | `GameRules` | `None` | `difficulty`, `lives`, `player_hp`, `player_mp`, `win_score_thousands`, `gravity`, `jump_power`, `coyote_frames`, `jump_buffer_frames`, `dash_speed`, `speed_preset`, `magic_cost` |
| `mechanics` | `Mechanics` | `None` | Genre-checked `ability`, `enemy_behavior`, `interaction`, `objective`, `animation`, `boss_phases` |
| `music` | `MusicSpec` | `None` | 8/16/32/64-step 6-channel SPC700 songs (`main`, `alt`, `boss`) + `echo` / `echo_feedback` |
| `dialogues` | `DialogueEntry[]` | `[]` | Up to 16 entries with `room`, `flag_req`, `flag_set`, `speaker`, `text` |
| `cutscenes` | `CutsceneBeat[]` | `[]` | Up to 16 inter-stage beats with `after_level`, `speaker`, `song`, `flag_set`, `text` |
| `endings` | `EndingVariant[]` | `[]` | Up to 8 conditional endings gated by `min_score_thousands` and `flag_req` |

> **Keyword note**: `spec::plan_from_idea` matches substrings deterministically (for example, `"knight"` contains `"night"`, selecting the `"twilight"` palette theme unless overridden explicitly in JSON).
