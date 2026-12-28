# makeSNES Product Requirements (Phase 1)

## Goal

Preserve the deterministic compiler, validator, MCP server, and agent-skill workflow of `makeNES` while targeting **16-bit Super Nintendo (SNES / Super Famicom)** hardware:

- **CPU**: 65C816 native FastROM (`3.58 MHz`), `ca65 --cpu 65816` + `ld65`.
- **Cartridges**: Headerless power-of-2 `.sfc` — **LoROM (`$30`, 256 KB)** and **HiROM (`$31`, 512 KB)** with checksummed 8 KB battery SRAM.
- **PPU**: Mode 1 (`BG1` 4bpp playfield, `BG2` 4bpp parallax/floor, `BG3` 2bpp HUD & translucent color-math dialog), HDMA Ch 7 per-scanline BGR555 sky gradients.
- **Audio**: Pure-Rust Sony SPC700 driver + BRR sample compressor + 6 music voices (`lead`, `harm`, `pad`, `bass`, `arp`, `drum`) + 2 SFX voices + stereo echo FIR filter.
- **Engines**: `platformer` and `action-rpg` with full 12-button SNES controls × 2 players.
- **Quality gates**: 0 Clippy warnings, 100.00% Rust line & function coverage, deterministic SHA-256 ROMs, live Mesen 2.1.1 `--strict` verification + full campaign victory replays.
