# GameSpec Reference

All schemas live under [`docs/`](../../) (`game-spec.schema.json`, `rules.schema.json`, `mechanics.schema.json`, `level.schema.json`, `music.schema.json`, `replay.schema.json`). Unknown JSON fields are rejected (`deny_unknown_fields`).

## Top-Level Fields

| Field | Type / Range | Default | Notes |
| --- | --- | --- | --- |
| `title` | printable ASCII, 1–28 chars | `"CHRONO BLADE"` | Uppercased & padded to 21 bytes in SNES internal header |
| `genre` | `"platformer"` \| `"action-rpg"` \| `"shmup"` \| `"mode7-racer"` \| `"run-and-gun"` \| `"jrpg"` \| `"tactics"` \| `"fighting"` \| `"beat-em-up"` \| `"sports"` | `"platformer"` | Native gameplay engines |
| `theme` | 1 of 8 themes | `"emerald"` | `emerald`, `glacier`, `cavern`, `volcano`, `starfield`, `twilight`, `citadel`, `sanctuary` |
| `player` | `{ sprite, abilities }` | `knight` | Sprites: `knight`, `cat`, `mage`, `ranger`, `mech`, `ship`, `car`, `relay_courier` |
| `enemies` | 1–4 enemy names | `["slime", "wisp"]` | Built-in enemy sprites |
| `collectibles` | >= 1 item name (empty for `mode7-racer`) | `["gem"]` | All entries validated against built-in items; first entry sets stage item sprite |
| `levels` | `1..=16` (LoROM) / `1..=32` (HiROM) | `3` | Campaign stage count |
| `screens` | `2..=8` (run-and-gun: `2..=12`) | `4` | Stage extent in 16-metatile screens; longitudinal for run-and-gun |
| `mapper` | `"lorom"` \| `"hirom"` | `"lorom"` | FastROM `$30` (256 KB) or `$31` (512 KB) |
| `sram` | bool | `true` | Enables 8 KB battery SRAM (25-byte CRC-16 `"S2"` stage-entry checkpoint; legacy `"SN"` readable) |
| `seed` | u64 | `1` | Deterministic level generator seed |
| `tile_budget` | `1..=512` | `512` | Enforced BG1 4bpp tile ceiling in build & audit |
| `sprite_budget` | `1..=128` | `128` | Enforced hardware OAM slot ceiling (`CFG_SPRITE_BUDGET`) |
| `video` | `{ hdma_gradient, parallax, color_math, mosaic_transitions }` | all `true` | S-PPU Mode 1 feature flags (`mosaic_transitions` fades BG1+BG2 on stage entry) |
| `audio` | `{ echo_reverb, stereo_pan }` | all `true` | SPC700 echo reverb & stereo panning (`false` = mono centered voices) |
| `level_themes` | `string[]` | `[]` | Optional per-stage theme list |
| `stage_overrides` | `StageOverride[]` | `[]` | Per-stage `theme`, `song` (`0..=2`), `pickup_goal`, `enemy_hp`, platformer `drop_through`, native `enemy_behavior` (generic E markers), RPG `required_relics`, racer `race_time_limit`, and run-and-gun `name` (1–20 printable ASCII chars) |
| `room_cols` | `1..=4` | `None` | Multi-room dungeon columns (`action-rpg` only) |
| `rules` | `GameRules` | `None` | `difficulty` (invuln frames & racer grace), `lives`, `player_hp`, `player_mp`/`magic_cost` (`action-rpg` or `jrpg`), `win_score_thousands`, `gravity`/`jump_power`/`coyote_frames`/`jump_buffer_frames` (`platformer` only), `dash_speed` (`platformer`/`action-rpg`), `speed_preset` |
| `mechanics` | `Mechanics` | `None` | Genre-checked `ability` (all 7 wired), `enemy_behavior`, `interaction` (`heal_on_pickup` & `drop_on_kill` in all Mode 1 engines), `objective`, `animation` (`player_ticks`/`enemy_ticks`), `enemy_combat`, `boss_phases`, `progression` |
| `music` | `MusicSpec` | `None` | 8/16/32/64-step 6-channel SPC700 songs (`main`, `alt`, `boss`) + `echo` / `echo_feedback` |
| `dialogues` | `DialogueEntry[]` | `[]` | Up to 16 entries with `room`, `flag_req`, `flag_set`, `speaker`, `text` (rejected in `shmup` and `mode7-racer`) |
| `cutscenes` | `CutsceneBeat[]` | `[]` | Up to 16 inter-stage beats with `after_level`, optional `flag_req`, `speaker`, `song`, `flag_set`, `text` |
| `endings` | `EndingVariant[]` | `[]` | Up to 8 conditional endings gated by `min_score_thousands` (`0..=65`) and `flag_req` |

> **Keyword note**: `spec::plan_from_idea` matches substrings deterministically (for example, `"knight"` contains `"night"`, selecting the `"twilight"` palette theme unless overridden explicitly in JSON).

### Native stage goals, creative direction and difficulty

Stage overrides use one-based stage numbers. A stage theme uploads its own
CGRAM palette and HDMA sky at the stage boundary, retaining identical tile
indices and imported player colors. Soundtrack cues retain their existing
three-slot policy. `pickup_goal` (0–99) gates the exit until enough stage-local
items have been collected; an action-RPG chest also counts, keys do not. The
HUD shows progress only for a nonzero quota. An explicit zero overrides a
global `mechanics.objective.collect`; boss gates still apply. The compiler
rejects quotas exceeding the authored pickups, but this is not proof of
reachability. `enemy_hp` (1–8) sets ordinary enemy health without changing the
boss health table; `drop_through: true` enables holding Down to descend
through one-way platforms (platformer only).

Multiple cutscene beats may share `after_level`. The engine selects the first
entry whose optional `flag_req` is already set; put unconditional fallbacks
last. The story linter reports missing earlier flag sources and shadowed
variants. This selection does not execute arbitrary scripts.


### Enemy behavior and authored markers

`mechanics.enemy_behavior` selects the runtime kind for generic `E` spawns.
A stage override takes precedence; explicit `F`, `J`, `T`, and boss/NPC/key
markers are never replaced. Platformers support walking patrols, flying bobbing
enemies, anchored hopping jumpers, and stationary turrets shooting bounded
horizontal projectiles. RPG patrols and wisps respect room tiles; guards pursue
the player on a free horizontal or vertical axis without opening locked doors
or crossing room boundaries. This is local pursuit, not full pathfinding.


### Horizontal scrolling shooter

Use `genre: "shmup"`, `player.sprite: "ship"`, and the `drone` / `skimmer`
enemy sprites. The ship flies with the D-pad and fires continuously with A/X.
The camera advances one pixel per gameplay update and stops at the final screen.
Drones approach, skimmers weave, and turrets shoot. The boss is anchored inside
the final arena. Clearing a stage requires reaching that arena, satisfying the
pickup quota, and defeating its boss if present. Platformer gravity, jumping,
and dash options do not drive flight physics. Boss phase HP contributes to
total boss health; multiple attack patterns are not implemented yet.

See [Orbit Lantern](../../games/orbit_lantern/) and the [level format](Level-Format.md).


### Mode 7 time attack

Use `genre: "mode7-racer"`, `player.sprite: "car"`, and empty
`enemies` / `collectibles`. Tracks use the same 14-row ASCII/JSON transport,
but their columns are 8-pixel longitudinal slices and the row is the centreline.
See [Dawn Relay](../../games/dawn_relay/) and [Level Format](Level-Format.md).
A/B accelerate, Y brakes, Left/Right steer. Cyan strips boost, shoulders cap
speed, and each leg must be completed before its timer expires. Stage themes
and song cues, `rules.difficulty`, SRAM checkpoints, title/story/ending text,
and custom player art/audio are supported. An optional per-stage
`race_time_limit` sets 180–1800 gameplay updates (3–30 nominal NTSC seconds);
otherwise the engine uses track width and difficulty. Combat mechanics, scripted dialog
and RPG/physics rules are explicitly rejected. This is a point-to-point
time trial, not a free-roaming circuit or opponent AI simulation.


### Native boss phases (Mode 1)

Place one `G` boss in a combat stage. An authored `mechanics.boss_phases`
array gives each successive phase its own HP (1–32) and attack interval
(16–180 active gameplay updates). A three-phase fight can have up to 96 HP:
the exit stays locked until every phase is defeated. Phase one fires a
straight bolt, phase two aims a bolt (diagonal when off-axis), and phase three fires a
three-way spread when projectile slots permit. The final 12 updates of an
attack clock change the boss palette and add an exclamation mark to the HUD.
The clock advances only while the boss is visible in the arena or in the
active RPG room. Default (unauthored) bosses retain their original behavior.

Strict replay assertions support `boss_phase_mask` (bits 1, 2, 4 are entered
phases), `boss_shots` and `boss_attack_events` for the final active stage.
Replay samples expose phase HP, countdown, period, warning and diagonal
projectile evidence.


### Readable ordinary-enemy combat (platformer and action-RPG)

An optional `mechanics.enemy_combat` turns on interruptible enemy attacks:

```json
"enemy_combat": {
  "windup_ticks": 24,
  "recovery_ticks": 48,
  "stagger_ticks": 12
}
```

Windup must be 8–60 updates, recovery 12–120, and stagger 4–30. Platformer
turrets telegraph horizontal bolts when a player is within range and near their
height. RPG guards pursue until within melee reach, stop to telegraph a strike,
and only damage the player if still within reach when the strike resolves.
Amber indicates windup, cool colors indicate recovery, and gold indicates
stagger. Hit an ordinary foe with more than one HP to interrupt its attack;
it cannot move, attack, or deal contact damage while staggered. Turrets and
guards with this profile no longer deal passive contact damage. Boss patterns
are independent. Enemy clocks advance only on active gameplay updates (RPG
enemies in inactive rooms are frozen). Omit the profile to retain legacy attack
behavior. Existing per-stage enemy archetype and HP overrides still apply. A level may
contain at most 16 entities, including bosses, NPCs and keys: builds reject
excess spawns rather than silently dropping them.

Replay samples expose slot-zero enemy HP, action (0 idle, 1 windup,
2 recovery, 3 stagger), countdown, and player invulnerability. These are
WRAM snapshots, not simulated combat outside the ROM.

### Native RPG progression (opt-in)

Set `"mechanics": {"progression": true}` for an action-RPG with collectible
relics and limited magic. Existing games without the profile retain unlimited
magic. Walk over `R` (Rune: unlock A/X bolts), `A` (Blade: two sword damage
against ordinary enemies; boss phases still require separate hits), and
`V` (Ward: 72 instead of 48 invulnerability updates after damage).
Magic bolts deduct `rules.magic_cost` MP only when actually spawned; the
sword never costs MP. A shrine (`H`) restores HP and MP on Y, once per stage
visit; MP also refills at stage entry and on losing a life. Activate the
single stage switch (`S`) with Y to open every linked seal (`L`), even in
another room. Ordinary key doors are independent.

A stage override can declare `"required_relics": ["rune", "blade"]`.
The exit also requires the inventory mask, alongside any pickup and boss
goals. A relic must appear locally or have been required at an earlier exit.
The HUD shows MP, held relics, missing requirements and switch activation.
Use the topology linter and actual controller replays to verify puzzles.

Battery SRAM saves a **stage-entry checkpoint**, not a mid-stage snapshot:
stage, score, story flags, relic inventory and carried keys, protected by a
versioned CRC-16 record. Legacy SN checksummed stage/score saves remain
readable. Start begins a new campaign; B on the title restores a valid
checkpoint, skipping the introduction. On progression RPGs, Start+Select
returns to the title to abandon unsaved stage changes. Continue resets
health, lives, MP and stage-local tiles/entities, including seals and shrines.
Completing a Mode 1 campaign invalidates its checkpoint.

### Procedural progression campaigns

For a generated action-RPG, `mechanics.progression: true` now selects a
deterministic campaign generator, not just a runtime switch. The idea planner
enables it for RPG concepts mentioning a dungeon, relic, puzzle or progression.
Examples:

```sh
makesnes build --idea "emerald relic dungeon RPG" --seed 77 -o quest.sfc
makesnes campaign --idea "emerald relic dungeon RPG" --seed 77 \
  --spec-out quest.json --levels-out quest-levels.json
makesnes build --spec quest.json --levels quest-levels.json -o quest.sfc
```

The exported GameSpec contains the actual per-stage native rules and story
cues. Its JSON map array retains exact tile IDs and entity ordering; recompiling
both files reproduces the direct generated ROM. The MCP `makesnes_level` tool
accepts a `spec` object and returns the resolved spec, exact JSON maps, human
readable ASCII and topology issues. The older genre-only level generator is
unchanged.

The opening teaches Rune-based magic and a reachable shard goal; the next
vault teaches Y-operated seals and grants the Blade; the later vaults combine
seals, independent room keys and the Ward. Short campaigns compress the relic
arc into the final vault. Required relics remain across exits. Seeded switches
vary above/below the corridor; chests can unlock optional treasure nooks, and
shrines provide recoveries. Later stages raise normal enemy HP to three and
vary native patrols, guards, wisps, visuals and music. The planner includes
telegraphed enemy combat and two native guardian phases.

Explicit authored stage rules, level themes, global enemy behavior, collection
objectives and cutscenes take precedence over generated defaults. Supplied
level maps bypass procedural generation entirely. Before compiling a generated
progression map, the bounded topology search requires **one exit-reaching
state** with all locally required relics and the pickup quota. It rejects
unproven routes, including search exhaustion, rather than treating mere item
presence as playability. This is a tile-level proof, not a claim that every
seed has been controller-playtested or that relics unlock new traversal
physics.

### Gameplay QA and seed selection

`makesnes sweep --spec game.json --seeds 3 --frames 1800 -o sweep.json`
(or `--idea "emerald relic dungeon RPG"`) tests consecutive seeds starting at
the input seed, without changing the design's authored rules. It supports
generated action-RPGs with `mechanics.progression: true` and `mode7-racer`;
no custom level or asset paths are read. Bounds are 1–8 seeds and 120–7200 emulator frames each.

The RPG pilot reads the native WRAM map, keys, relics, health and enemy positions,
then presses normal controller buttons in Mesen 2.1.1. It cannot write game
memory, teleport, or skip stages. It is map-aware, not a human simulator.
Each candidate contains its ROM SHA-256, real controller replay, observed
victory frame, native timing/OAM/audio metrics and per-stage evidence (tiles,
active updates, HP/MP minima, observed damage/life loss and longest stationary
interval without objective progress). Four-frame sampling can miss events.

An RPG candidate must win, show real gameplay in every stage, meet the existing
hardware limits, score at least 60/100, and have no observed stall over 240
frames. The heuristic deducts bounded penalties for damage, life loss, long
stalls and stages with over 900 active updates. Accepted candidates must also
reproduce the same native metrics and samples using the ordinary controller
replay, without the pilot. Ranking is score descending, observed victory
frame ascending, then seed ascending. The command writes its report even if
there is no winner, and returns exit status 1 in that case. Generation
rejections have a reason but no ROM or replay.

Set the input spec's seed to `selected_seed`, build it normally, and extract the
selected candidate's `replay` JSON object into a separate file to use with
`makesnes validate --strict --genre action-rpg --replay replay.json game.sfc`.
The wrapping SPC heartbeat byte must be nonzero at the end and change during
the replay. The pilot records at least 20 neutral frames after the terminal
state and, within the original budget, waits past a zero wrap. A frozen
heartbeat or a zero reading at the frame cap still fails; the independent
controller-only replay must match the full evidence.

The report is evidence of one controller route, not a guarantee of every route,
subjective enjoyment, or physical-console behavior.

#### Mode 7 race sweeps

`makesnes sweep --idea "twilight Mode 7 time trial" --seeds 3 -o race-sweep.json`
uses the same bounded seed selection and independent controller replay.
The driver locates the native road in the actual uploaded Mode 7 VRAM map,
anticipates bends, stays near boost strips and can brake to recover from wide
turns. It only sends ordinary A, Y, Left, Right and Start controller inputs.

Per-leg `race` evidence includes farthest longitudinal distance, sampled
remaining clock, peak speed, boost activations, road and off-road sample counts,
and off-road proportion in per mille. The last observed clock is exact on the
retained final victory screen; intermediate legs are sampled, not exact finish
clocks. Acceptance requires the real final win, every leg's road and movement
evidence, native Mode 7/HDMA and the existing hardware limits, no observed
stationary interval exceeding 120 frames, at most 25% off-road samples, a
diagnostic score of at least 60, and identical independent replay evidence.
The score penalizes stationary intervals over 30 frames, off-road samples,
missed boosts and small observed timer margins.

Generated paired seeds mirror courses, while higher seed bits vary curve
rhythm, initial approach and boost spacing. Seed 0/1 retain the original
profile; other previously generated tracks may change. Authored maps and
existing showcase cartridges are not regenerated from these seed rules.

### Vertical run-and-gun

Use `genre: "run-and-gun"`, two enemy sprites and 1–8 stages. The built-in
`relay_courier`, `relay_pursuer` and `relay_sentry` sprites are purpose-built
for an overhead view. Optional stage `name` appears in the native HUD. The
controller selects Pulse, Twin or Lance with Y; Start on P2 selects co-op.
Both players use independent health, lives and aiming. Maps use the 14-row
longitudinal format, with `o` relay core and `G` guardian markers. The
compiler proves a northbound route collecting every required core. See the
[authoring guide](../RUN-AND-GUN.md) and [Iron Meridian](../../games/iron_meridian/).

## P33–P35 native vertical slices

See [JRPG](../JRPG.md), [Grid Tactics](../TACTICS.md), and [Arcade](../ARCADE.md) for supported map tiles, controls, cross-field rules, and native replay assertions. Use `makesnes_capabilities.genre_contracts` for machine-readable limits.
