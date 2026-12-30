# makeSNES Roadmap

- **P0 — Foundation & Toolchain** *(Done)*: `cc65` (`ca65 --cpu 65816`), Mesen 2.1.1 SHA-256 pinned setup, live SNES Lua API verification.
- **P1 — Core Pipeline & SPC700 Audio** *(Done)*: 15-bit BGR555 + OKLab quantizer, HDMA Ch 7 sky gradients, 4bpp/2bpp planar H/V-flip tile encoder, 95-glyph shaded 2bpp font, 8 themes, pure-Rust SPC700 assembler, BRR encoder, 8-voice S-DSP driver with stereo echo.
- **P2 — Dual Flagship Engines & Mappers** *(Done)*: Mode 1 triple-layer `platformer` and multi-room `action-rpg` on both LoROM (`$30`) and HiROM (`$31`) with battery SRAM, 12-button controls, 32×32 bosses, cutscenes, and 128 story flags.
- **P3 — Validation, MCP & Showcases** *(Done)*: Static/CRT checks, Mesen 2.1.1 smoke + full-campaign replay verifier (SPC700 proof, 0 lag, OAM scanline & tile limits, cycle budgets), 9-tool sandboxed MCP server, 6 SNES skills, `Chrono Blade` and `Aether Crown`.
- **P4 — Mode 7 Racer & Shmup**: S-PPU **Mode 7** affine road projection (`mode7-racer`) with HDMA perspective scanline matrices + parallax horizontal `shmup` with rotating/scaling boss formations.
- **P5 — Classic 16-bit JRPG & Tactics**: Turn-based party combat, overworld Mode 7 map, shop/equipment state in SRAM, and isometric grid tactics (`jrpg`, `tactics`).
- **P6 — Arcade Action & Sports**: `fighting` (1v1 with large 32×48 metasprites & frame data), `beatemup` (2.5D belt scroller), `football`, and `basketball` (2P + CPU AI).
- **P7 — Browser WASM Player & Release Automation**: Static WebAssembly SNES player (`web/`) powered by a pure-Rust/MIT SNES WASM core, cartridge gallery, and automated release collections with SHA-256 manifests.

## Native gameplay and authoring improvements (P8)

- Stage-local pickup goals, HUD progress, stage-specific ordinary enemy HP,
  opt-in one-way platform drop-through, and actual per-stage CGRAM/HDMA theme
  uploads. No change to the native LoROM/HiROM or SPC700 pipeline.
- Flag-dependent intermission variants reuse the 128 story flags.
- Controller replay measurements record stage-local gameplay update counts
  and reject unknown/unavailable metric assertions. Both original showcase
  campaigns use stage-specific objectives and conditional intermissions.

Further native genre expansion and physical-hardware verification remain separate work.


### P9 — Native enemies and deterministic level diversity

- Stage/global enemy defaults now drive generic enemy markers; authored special entities retain their type.
- Platformer jumpers hop, turrets fire real enemy projectiles, and player shots use full world coordinates and stop at the first target.
- RPG guards pursue without entering walls, water, or closed doors; ordinary patrols respect room collision.
- Seeded RPG layouts and progressive safe platformer pit spacing; one-room RPGs include a final boss.
- Mesen records native first-enemy coordinates and enemy shots, plus campaign update and timing evidence in validation reports.


### P10 — Whole-campaign timing and replay pacing

- Rendered-loop cycle deadlines and NMI budget are checked for the entire strict campaign, including non-gameplay rendering. Intentional forced-blank uploads are explicitly measured separately.
- Both showcases use native stage enemy progression; regression windows are based on measured stage completion updates instead of boot-only checks.
- Detailed timing and assertion evidence is printed in release logs and preserved in per-cartridge verification reports.


### P11 — Browser playability and capture

- Independent controller ports for two gamepads with stable assignment and disconnect release; keyboard/touch remain on port 1.
- Native framebuffer PNG capture, and suspend emulation while the page is hidden.
- Chromium regression checks the real production WASM wrapper receives both controller ports, release events, and a valid downloaded PNG.


### P12 — Correct live tile mutations

- Platformer collection and question-block changes now patch actual BG1 VRAM during VBlank, independently of normal scrolling column DMA.
- A heal-on-pickup at full health no longer falls through into spike collision; native Mesen regression validates the resulting VRAM tile word and preserved HP.

### P13 — Native horizontal shmup

- Auto-scrolling Mode 1 flight, bounded viewport control, held fire, active enemy waves and final-screen boss/collection gates.
- Original Orbit Lantern campaign, ship/skimmer/drone art and a parallax starfield, deterministic planner, schema and CLI/MCP compatibility.

### P14 — Native Mode 7 time attack

- Hardware 8bpp affine tilemap and per-scanline HDMA perspective, OBJ HUD, real throttle/brake/steering, boost strips, rough shoulders, timed legs and SRAM checkpoints.
- Original Dawn Relay, compact validated authored tracks, two stages with stage-specific timers, and both mappers.
- The measured replay completes 124 and 160 gameplay updates; pacing gates are 110–145 and 145–185.
- Strict replay samples verify the Mode 7 map tile under the vehicle and actual road/shoulder contact.



### P15 — Native multi-phase bosses

- Shared Mode 1 boss runtime consumes each authored HP pool and attack clock,
  with a visible phase/health HUD, 12-update warning and straight/aimed/spread
  patterns. One guardian per stage; bounded enemy projectile slots.
- RPG enemy bolts have room ownership and cannot damage their own side; player
  magic bolts stop at the first target.
- Orbit Lantern demonstrates three native phases; Chrono Blade and Aether Crown each demonstrate two. Strict campaign replays assert that every phase was entered and a boss projectile actually spawned. An isolated RPG replay compares a stationary player taking damage with a player dodging the same volley.
- Next: deeper combat (enemy windups, hit reactions and arena design), then native JRPG/tactics.

### P20 — Native gameplay evidence and seed selection

- Bounded map-aware test player emits actual controller inputs for procedural
  progression RPGs; independent ordinary replays must match winning runs.
- Seed sweep ranks accepted campaigns by observed damage, life loss, stalls and
  pacing rather than theoretical reachability alone. CLI/MCP return reproducible
  candidates and explicit rejection reasons; no authored rule is changed.
- Next: broader genre pilots, authored difficulty curves and human playtesting.

### P21 — Native Mode 7 driving QA and seeded course variety

- The generated racer now varies bend approach/rhythm and boost spacing by seed
  instead of using mirror direction alone; existing authored tracks stay intact.
- A read-only VRAM-aware driver performs real throttle, steering and braking,
  and compares independent controller-only replays on both mappers.
- Seed selection measures real road contact, boost triggers, distance, observed
  clock margin and stalls, in addition to the existing native hardware bounds.
- Next: broader pilots for platformers and shmups, authored difficulty curves,
  and human playtesting.

## Iron Meridian — original vertical run-and-gun showcase

- **P22:** native Mode 1 run-and-gun foundation, two-stage vertical slice, controller-driven combat and extraction. 32×64 BG1 ring scrolls through up to 128 metatile rows; one row is queued for VBlank at a time.
- **P23:** independent player-two movement, Pulse/Twin/Lance weapons, independent health/lives, team camera and extraction. Unlimited weapon shots; relay pickups restore health.
- **P24:** eight distinct authored stages, real relay-core objectives and guarded extraction, three two-phase guardians, and rising enemy health.
- **P25:** original showcase art, sound, HUD and campaign presentation.
- **P26:** complete controller replays, timing and mapper gates, browser showcase packaging.

The P22 vertical slice remains a minimal authoring example; the eight-zone campaign is separate. P25 adds genre-specific assets and the authored native SPC score. P26 records real controller inputs, verifies both modes and mappers, and publishes the browser showcase.

### P27 — Browser console and native combat depth

- Large game-first display, searchable cartridge library, actual screenshots,
  LoROM/HiROM filter, independent on-screen co-op ports, diagonal drag movement,
  volume and fullscreen/focus mode.
- Standard/Veteran difficulty, native shoulder-button aim lock, tougher enemies
  and collision-aware pursuit, plus replay evidence for both ports and mappers.
- Further campaign expansion should add authored encounters and objectives,
  not artificially inflate movement time; human playtesting remains necessary.

### P28a — Native weapon progression and encounter variety

- Four actual native weapons: relay/zone unlock of the heavy Flux bolt,
  independent selection and bounded projectile pools, readable HUD status.
- Authored interceptors advance and fire in Veteran, while Standard uses
  the existing sentry behavior; six advanced campaign zones introduce them.
- Next: purposeful longer encounters and stage objectives, full Veteran
  co-op campaign replay, and human duration tuning; preserve the strict
  Standard playback, mapper and hardware gates.

### P28b — Extended native run-and-gun routes

- Run-and-gun-specific twelve-screen map capacity, CLI/MCP generation and
  format validation; eight maximum-size stages fit the existing LoROM layout.
- Extended-route native replay and complete Veteran co-op recording with
  independent HiROM playback are release regression gates.
- Next: author longer, varied Iron Meridian routes, record new Standard
  and Veteran solo/co-op timelines, and measure human playtime.

### P29 — Iron Meridian expedition

- Eight original expanded routes, 48 → 72 screen-lengths and one additional
  required relay core per zone, preserving the three guardian chambers and
  original combat rules.
- Explicit native replay window increased to 14,400 frames; seed sweep limits
  stay at 7,200.
- Candidate gate: Standard/Veteran solo and co-op native recordings and
  independent HiROM controller-only playback, including every objective,
  guardian and hardware budget. The verified timelines become committed goldens
  with separate reports for all four configurations.

### P30 — Native arcade pause

- Start edge freezes/resumes a native run from either participating controller;
  game simulation stays frozen while NMI, input polling and SPC music continue.
- Native centered pause caption and regression checking identical gameplay
  samples on both mappers, including held/simultaneous Start and unused-port
  behavior; WASM framebuffer pause/resume check in browser deployment.

### P31 — Agent-authored campaigns beyond starter presets

- Machine-readable native capabilities and six compiler-shipped schemas.
- Inline authored ASCII/JSON maps, shared compiler map preflight, exact
  resolved campaign data, and default asset/music budget diagnostics.
- Existing sandboxed path-based builds and deterministic cartridges remain
  compatible. Native replay remains the proof of actual gameplay.

### P32 — Native extension contract

- Single compile-time native engine catalog advertises runtime entry, map
  format, PPU mode, limits and native capabilities. Compiler, generator,
  GameSpec validation, CLI/MCP and smoke/preview dispatch use the catalog.
- Explicit `plan --genre` / MCP `makesnes_plan.genre` overrides keyword
  inference. CLI idea builds select compatible starter art and rules.
- Typed mutually exclusive prepared map encodings eliminate accidental
  generic-grid fallback. Both-mapper tests check the actual assembler entry,
  engine flags and byte-identical repeated builds.
- See [native engine extension contract](NATIVE-ENGINE-CONTRACT.md) for
  the reusable acceptance checklist; no new genre is claimed in P32.

### P33 — Turn-based JRPG (done)

- Original Starwell quest: one-room exploration, two party members, menu-driven
  Strike/Guard/Mend, deterministic enemy turns and encounter-gated exits.
- Compiler rejects unsupported action mechanics and unreachable mandatory
  encounters. Both-mapper controller replays assert native turn state, guard,
  healing, victory and the unchanged timing limits.
- Both mapper replays, strict CI and the P31 hash gate passed.

### P34 — Grid tactics (done)

- Ember Watch: two moves and one directed attack per player turn, explicit end turn,
  paced opponent movement/attack phase, grid collision, HP/lives and gated exit.
- Reuse bounded room topology and native rendering, but no real-time combat or
  pixel movement. Both-mapper replay records turn, move, strike, damage and victory.

### P35 — Arcade families (done)

- Copper Ring: best-of-three CPU fighting with light/heavy melee and blocking.
- Harbor Belt: hardware BG1 horizontal scrolling, lane freedom, approaching foes and melee gated exits.
- Star Goals: actual ball flight, aiming, saving and three-goal time attack.
- Separate native map constraints, compiler flags and replay verification; both mappers.

P33–P35 passed the native emulator, coverage, pre-existing ROM hash and browser
acceptance gates together. See the [verification record](P33-P35-VERIFICATION.md)
for the tested commit, workflow evidence and remaining physical-hardware distinction.

New engines must meet the same acceptance gates before leaving candidate status.
