# AGENTS.md: makeSNES Agent Guide

makeSNES (`makesnes`) compiles a one-line idea or `GameSpec` JSON into a deterministic, headerless **16-bit Super Nintendo (SNES / Super Famicom)** ROM (`.sfc`) via `ca65 --cpu 65816` / `ld65`, pure-Rust 4bpp/2bpp tile encoding, pure-Rust SPC700/BRR 8-voice audio, and live headless **Mesen 2.1.1** validation.

- **Native Genres (`asm/*.s`)**: `platformer`, `action-rpg`, `shmup`, `mode7-racer`, `run-and-gun`, `jrpg`, `tactics`, `fighting`, `beat-em-up`, `sports`
- **Mappers**: `lorom` (`$30` FastROM, 256 KB, up to 16 levels, 8 KB SRAM), `hirom` (`$31` FastROM, 512 KB, up to 32 levels, 8 KB SRAM)
- **Video**: S-PPU Mode 7 affine/HDMA perspective racing and Mode 1 (`BG1` 4bpp playfield, `BG2` 4bpp scrolling parallax, `BG3` 2bpp high-priority HUD & translucent color-math dialog), HDMA Channel 7 per-scanline BGR555 sky gradients, hardware MOSAIC & INIDISP fades.
- **Audio**: Pure-Rust Sony SPC700 assembler + BRR encoder + 6-channel S-DSP music (`lead`, `harm`, `pad`, `bass`, `arp`, `drum`) + 2 SFX voices + stereo echo/FIR reverb.
- **MCP**: `cargo run -q -- mcp --root .` (`makesnes_capabilities`, `makesnes_check`, `makesnes_plan`, `makesnes_build`, `makesnes_validate`, `makesnes_preview`, `makesnes_story`, `makesnes_level`, `makesnes_audit`, `makesnes_inspect`, `makesnes_playtest`, `makesnes_sweep`)
- **Skills (`skills/`)**: `snes-pixel-art`, `snes-spc700-music`, `snes-65816-physics`, `snes-level-design`, `snes-storytelling`, `snes-game-qa`

## Commands

```bash
cargo run -q -- plan --idea "emerald knight platformer" -o game.json
cargo run -q -- build --idea "emerald knight platformer" -o out.sfc --validate --strict --screenshot out.png --report report.md
cargo run -q -- validate out.sfc --genre platformer --strict --replay replay.json
cargo run -q -- sweep --idea "emerald relic dungeon RPG" --seeds 3 -o sweep.json
cargo run -q -- sweep --idea "twilight Mode 7 time trial" --seeds 3 -o race-sweep.json
cargo run -q -- preview out.sfc -o preview.gif --format gif --frames 12
cargo run -q -- flash out.sfc --target fxpak_pro
cargo clippy --locked --all-targets -- -D warnings
cargo test -q --locked
```

## Hard Engineering Rules

- **Coverage**: Maintain 100.00% Rust line and function coverage across `src/` via `llvm-cov`.
- **Clippy**: `cargo clippy --locked --all-targets -- -D warnings` must report 0 warnings.
- **Determinism**: Identical inputs must produce identical `.sfc` SHA-256 outputs with exact SNES checksum + complement (`checksum ^ comp == $FFFF`).
- **Hardware/CRT**: Never emit CGRAM bit 15 (`> $7FFF`), keep `lag_total == 0`, `<= 32` sprites/scanline, `<= 34` sprite tiles/scanline, logic `<= 305,000` and NMI `<= 51,832` NTSC master cycles. Verify SPC700 audio (`spc_heartbeat > 0` and `spc_kon_count > 0`).
- **65C816 (`asm/*.s`)**: Keep `A=8, X/Y=16, DB=$80` at subroutine boundaries, pack OBJ 16x16 sprites into the 16-tile-wide grid (`T, T+1, T+$10, T+$11`), preserve `frame_wait_ready` as a debug-only label with zero ROM instrumentation.
- **Binaries**: Never commit `*.sfc`, `*.smc`, `*.dbg`, `*.profraw`, or `*.profdata`.
- **Security**: Preserve `resolve_in_root` sandboxing and bounded file/PNG/line limits in `src/mcp.rs` and `src/lib.rs`.

## Campaign design contract

- Write original games with readable goals, difficulty progression, and distinct stages. Prefer native stage rules over unsupported metadata. See `docs/wiki/GameSpec-Reference.md`.
- Test pickup gates, enemy movement, conditional intermissions, and final victory using actual controller inputs. Derive stage pacing windows from measured successful campaigns.
- Keep full-campaign rendered logic and NMI deadlines enforced; do not lower budgets or hide transition work to obtain a green result. Intentional forced-blank frames are reported separately.

## Agent-authored games (P31)

- Discover native support with `makesnes_capabilities`; do not treat the keyword planner as a game design limit.
- Write explicit GameSpecs and bespoke maps; preflight using `makesnes_check`, then build its resolved spec and exact JSON maps using inline `level_data` (or existing sandboxed paths).
- Do not claim unsupported modes via descriptive metadata. New mechanics require a native runtime, schema/compiler integration and real controller regression evidence.

## Native engine extensions (P32)

- Use the compile-time catalog in `src/engine.rs`; no arbitrary runtime code loading through MCP.
- Implement exhaustive typed map/compiler/preview/smoke dispatch for new formats. Update schema and native feature descriptions only after real gameplay verification.
- Use explicit `plan --genre <genre>` or `makesnes_plan.genre` to avoid ambiguous idea keywords.
- Follow [the native engine extension contract](docs/NATIVE-ENGINE-CONTRACT.md) for WRAM/VRAM ownership, controller input, timing, mapper and replay acceptance.

## Native P33–P35 vertical slices

- Discover the exact controls, authored map constraints and replay metrics in `makesnes_capabilities.genre_contracts`. Consult `docs/JRPG.md`, `docs/TACTICS.md` and `docs/ARCADE.md` before authoring.
- Single-room party battles, grid tactics, CPU duels, scrolling brawlers and keeper goal scoring are bounded native gameplay. Team sports, arbitrary uploaded mechanics and online multiplayer are not supported.
- P33–P35 passed the emulator timing, coverage, previous-ROM hash and browser acceptance gates ([evidence](docs/P33-P35-VERIFICATION.md)). For future engines, retain candidate flags until those gates pass; do not claim physical-console compatibility without real hardware evidence.
