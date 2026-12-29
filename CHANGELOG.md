# Changelog

Notable changes to makeSNES are listed here.

Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and versions follow [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

- Real native multi-phase boss HP, attack cadence, warning palette and HUD; bounded straight, aimed and spread projectile patterns. Orbit Lantern now has a three-phase guardian.

- Native `mode7-racer` engine and Dawn Relay, hardware affine road projection, validated track authoring, vehicle handling, configurable leg clocks and timed campaign.
- Scanline checks now count actual OAM 8×8/16×16 sizes and wrapped Y; smoke timing distinguishes intentional stage uploads.

- Native horizontal `shmup` engine with automatic column streaming, four-direction flight, held fire, enemy waves and a boss/collection completion gate.
- Original Orbit Lantern two-stage showcase, deterministic starfield, ship and drone sprites, planner, schema, and replay support.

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
