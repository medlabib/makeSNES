# Changelog

Notable changes to makeSNES are listed here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.3.0] - 2026-12-30

- P33–P35: native two-member JRPG, discrete grid tactics, CPU fighting, belt-scrolling beat-em-up and goalkeeper sports; explicit genre discovery, inline map preflight, five original examples, native replay counters and both-mapper acceptance tests. Complete CI, strict release verification and browser deployment passed; see [acceptance evidence](docs/P33-P35-VERIFICATION.md).
- P32: central native engine catalog for compiler runtime/map selection, GameSpec validation, CLI/MCP, and emulator smoke/preview profiles. Explicit native genre planning and CLI idea build selection; unsupported genres fail instead of falling back. Reusable native engine acceptance contract, registry/schema tests, and both-mapper runtime/flag/determinism checks. Existing native gameplay is unchanged.

- P31: agent-facing native capability discovery with six schemas, compiler-aligned static GameSpec/map preflight, and inline authored ASCII/JSON level input in MCP builds. Existing path-based builds remain compatible; no new native genre is claimed.

- P30: native run-and-gun Start pause/resume for solo and simultaneous co-op, with a title hint, pause caption, frozen gameplay cadence and continued SPC music. Real Mesen controller and production WASM framebuffer regression gates.

- P29 Expedition adds eight original extended routes (48 to 72 screen-lengths), eight extra required relay cores, guarded courtyards, and four-mode native replay certification. The verified expanded maps and four measured input-only timelines become the canonical showcase; release archives contain separate hashed reports for all four modes.
- Explicit replay validation supports up to 14,400 frames. Seed sweeps retain their 7,200-frame bound. Permit only a one-edge asynchronous SPC heartbeat polling difference when all recorded samples and other replay metrics agree; both runs must show live audio.

- P28b extends native run-and-gun maps from eight to twelve screens, distributes generated encounter positions across long routes, synchronizes CLI/MCP/schema limits, and adds extended-route and Veteran co-op campaign replay gates.

- P28a native combat progression: the first core (or second zone) unlocks Flux, a slow three-damage fourth weapon shared by the team but independently selectable. Authored interceptors are stationary sentries in Standard and moving ranged threats in Veteran, with a distinct palette and native replay tests.

- Retro player refinement: original molded-plastic console shell, connected directional cross, colored 16-bit face buttons, viewport-fitted game and controls, mobile cartridge drawer, pausing options dialog, and Chromium viewport gates before Pages deployment.
- P27 browser console: larger native game display, searchable screenshot-based cartridge library, mapper filter, mobile-first dual touch controllers with diagonal D-pad sliding, independent player ports, volume and fullscreen fallback, and broader Chromium regression checks.
- P27 native run-and-gun: Select toggles Standard/Veteran, shoulder-button aim lock, tougher enemies, collision-checked pursuit and faster staggered attacks, with additional controller-replay evidence.

## [0.2.0] - 2026-12-29

### Added

- **Multi-phase boss encounters (P15)**: native `boss_runtime.inc` supporting up to 3 authored phases with independent HP and attack clocks, warning palette/HUD indicator, straight/aimed/3-way spread projectiles, and strict replay assertions (`boss_phase_mask`, `boss_shots`, `boss_attack_events`). Orbit Lantern now features a three-phase guardian duel.
- **Interruptible ordinary-enemy combat (P16)**: opt-in `mechanics.enemy_combat` (`enemy_runtime.inc`) with windup/recovery/stagger states, telegraph palettes, dodgeable attacks, and full 16-bit world-X patrol boundaries.
- **Deterministic checkpoints & encounter reachability (P17)**: key-budget reachability linting, platformer world-X checkpoints with full visible BG1 ring reload on teleport, and preserved brick round-trip regressions.
- **Native RPG progression & procedural campaigns (P18–P20)**: opt-in `mechanics.progression` with relics (`rune`/`blade`/`ward`), switch-operated seals, shrines, MP economy, 25-byte CRC-16 `"S2"` stage-entry battery SRAM checkpoints (legacy `"SN"` readable), `Start+Select` title return, deterministic `campaign` export CLI + MCP `makesnes_level` spec mode (10 MCP tools), and `sweep` seed ranking with independently verified controller playtests.
- **Native `mode7-racer` engine (`asm/mode7_racer.s`, `src/race.rs`) & Dawn Relay**: interleaved 128×128 Mode 7 VRAM map, HDMA perspective scale, horizon split, boost strips, off-road slowdown, and configurable leg clocks.
- **Native horizontal `shmup` engine (`asm/shmup.inc`) & Orbit Lantern**: automatic column streaming, 4-direction flight, continuous fire, enemy waves, weaving skimmers, turrets, and final-arena crystal/boss gates.
- **Showcase artifacts & CI gallery check**: refreshed `screenshot.png`, `preview.gif`, and strict `validation_report.md` for all 4 flagship showcases (`chrono_blade`, `aether_crown`, `orbit_lantern`, `dawn_relay`), plus automated CI verification of `showcase.html` and concurrency control on `release.yml`.

### Fixed

- **Mode 7 hardware safety**: removed mid-frame `jsr race_nmi` from forced-blank `race_setup` so `HDMAEN` and `INIDISP` activate strictly inside VBlank `nmi_fast`; set `M7SEL = $C0` and mirrored grass into Tile `0` to eliminate horizon wrapping onto the start-line checkerboard.
- **32×32 `ENT_BOSS` hurtboxes & contact checks**: extended boss incoming hitboxes across `platformer.s`, `action_rpg.s` (sword and projectiles), and boss contact boxes in `platformer.s`/`shmup.inc`, while preserving single-hit phase integrity (`AB_CHARGE_SHOT` and `AB_SPIN_SLASH` bonus damage apply only to ordinary enemies).
- **Compiler & runtime contract honesty**: wired `END_MIN_SC`, `RULE_WIN_THOUS`, `RULE_MOVE_SPEED`, `RULE_INVULN` (`difficulty`), `MECH_HEAL_PICKUP` in RPG, `MECH_DROP_KILL`, `MECH_ANIM_P`/`MECH_ANIM_E`, all 7 `MECH_ABILITY` variants, `CFG_MOSAIC` BG1+BG2 stage fade, `audio.stereo_pan` (`compile_spc_with_pan`), `tile_budget` and `CFG_SPRITE_BUDGET` enforcement, full `collectibles[]` validation, genre-specific `rules`/`room_cols`/`shmup` dialogue/`mode7-racer` enemy checks, `endings[].min_score_thousands <= 65`, and `audit_spec` using `pack_assets_for_genre`.
- **Scanline & timing accuracy**: counted actual OAM 8×8/16×16 sizes and wrapped Y; separated intentional forced-blank stage uploads from rendered gameplay frame budgets.

## [0.1.0] - 2026-12-28

### Added

- **65C816 FastROM compiler (`src/build.rs`, `src/cli.rs`)**: deterministic `ca65 --cpu 65816` + `ld65` builds producing headerless **LoROM (`$30`, 256 KB)** and **HiROM (`$31`, 512 KB)** `.sfc` cartridges with 8 KB battery SRAM, exact internal checksum/complement (`checksum ^ comp == $FFFF`), and SHA-256 verification.
- **S-PPU Mode 1 graphics pipeline (`src/palette.rs`, `src/tile.rs`, `src/art.rs`, `src/art_gen.rs`, `src/png_import.rs`)**: 15-bit BGR555 + OKLab palette extraction, HDMA Ch 7 sky gradients, 4bpp H/V-flip tile deduplication for BG1 playfield & BG2 parallax/floor, 2bpp 95-glyph shaded font & color-math translucent BG3 dialog overlay, canonical 16-tile-wide OBJ sheets (16×16 actors + 32×32 bosses), and bounded PNG asset importer.
- **Pure-Rust Sony SPC700 audio (`src/spc.rs`, `src/music.rs`)**: embedded SPC700 assembler (`SpcAsm`), S-DSP BRR encoder, 6-music + 2-SFX voice driver with ADSR, stereo panning, and 4 KB stereo echo/FIR reverb (`$E000–$EFFF`).
- **Two flagship Phase 1 engines (`asm/platformer.s`, `asm/action_rpg.s`)**: 12-button × 2 SNES controller support, coyote time / jump buffering / air dash, sword / magic bolt / dash, moving platforms, keys/doors/chests, multi-stage overrides, cutscenes, endings, and 128 story flags.
- **Validation, CLI & MCP (`src/validate.rs`, `src/preview.rs`, `src/hardware.rs`, `src/mcp.rs`)**: static/CRT BGR555 safety checks, headless Mesen 2.1.1 smoke and full-campaign replay validator (proving Mode 1, HDMA, SPC700 `heartbeat > 0` / `kon > 0`, 0 lag, scanline sprite/tile limits, NTSC master-cycle budgets), PNG/GIF preview capture, FXPAK Pro / Super EverDrive / RetroStage guides, 9 CLI subcommands, and sandboxed 9-tool JSON-RPC 2.0 stdio MCP server.
- **Showcase games (`games/chrono_blade/`, `games/aether_crown/`)**: two authored 3-stage campaigns with custom levels, music, full controller replays reaching `ST_WIN`, animated previews, screenshots, and validation reports.
- **WASM browser player & gallery (`web/`, `web/emu/`, `scripts/build_showcases.py`, `scripts/build_showcase_page.py`)**: standalone WebAssembly SNES player powered by `snes-rs 0.2.0` (`MIT OR Apache-2.0`) with stereo WebAudio `AudioWorklet`, 12-button touch/keyboard/gamepad controls, Cartridge Shelf with SHA-256 verification, static showcase gallery, and Gemini prompt launcher.
- **Documentation, schemas & CI**: JSON Schemas under `docs/`, 12-page wiki under `docs/wiki/`, 6 SNES agent skills under `skills/`, governance/registry files (`glama.json`, `server.json`, `SECURITY.md`, `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`), GitHub Actions CI (0 Clippy warnings + 100.00% `llvm-cov` line & function gate), GitHub Pages deploy, and verified release workflows.
