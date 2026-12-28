# Genre and Story Roadmap

Mirroring [`docs/ROADMAP.md`](../ROADMAP.md):

## Completed (Phase 1 — `v0.1.0`)

- **P0 — Foundation & Toolchain**: `cc65` (`ca65 --cpu 65816`), SHA-256-pinned Mesen 2.1.1 setup, verified SNES Lua API.
- **P1 — Core Pipeline & SPC700 Audio**: BGR555 + OKLab quantizer, HDMA Ch 7 sky gradients, 4bpp/2bpp H/V-flip tile encoder, 95-glyph shaded font, 8 themes, pure-Rust SPC700 assembler + BRR encoder + 8-voice S-DSP driver with 4 KB stereo echo.
- **P2 — Dual Flagship Engines & Mappers**: Mode 1 triple-layer `platformer` and multi-room `action-rpg` on both LoROM (`$30`) and HiROM (`$31`) with battery SRAM, 12-button × 2 controls, 32×32 bosses, cutscenes, and 128 story flags.
- **P3 — Validation, MCP & Showcases**: static/CRT/Mesen 2.1.1 validator, 9-tool sandboxed MCP server, 6 SNES skills, `Chrono Blade` and `Aether Crown`, pure-Rust WASM browser player (`web/`), showcase packager, GitHub Pages, and verified release automation.

## Upcoming

- **P4 — Mode 7 Racer & Shmup**: S-PPU Mode 7 affine road projection (`mode7-racer`) with HDMA perspective scanline matrices + horizontal parallax `shmup`.
- **P5 — Classic 16-bit JRPG & Tactics**: turn-based party combat, Mode 7 overworld map, shop/equipment SRAM, isometric grid tactics (`jrpg`, `tactics`).
- **P6 — Arcade Action & Sports**: `fighting` (32×48 metasprites & frame data), `beatemup`, `football`, and `basketball` (2P + CPU AI).
- **P7 — Physical Hardware Verification**: recorded flash-cart console runs using [`docs/hardware-run-template.json`](../hardware-run-template.json).
