---
name: snes-game-qa
description: Validate SNES ROMs deterministically with static header/checksum checks, live Mesen 2.1.1 replays, SPC700 audio checks, and hardware budgets.
---
# SNES Game QA & Mesen 2.1.1 Verification

- **Strict smoke test**: `cargo run -q -- build --spec spec.json -o out.sfc --validate --strict --screenshot out.png --report report.md`
- **Campaign replay**: `cargo run -q -- validate out.sfc --genre <g> --strict --replay campaign.json`
- **Mesen 2.1.1 SNES API note**: `emu.setInput(table, 0, port)` takes `(buttons, 0, 0)` for Port 1 and `(buttons, 0, 1)` for Port 2.
- **Budgets**: `lag_total == 0`, `<= 32` sprites / `<= 34` tiles per scanline, logic `<= 305,000` & NMI `<= 51,832` NTSC master cycles, `spc_heartbeat > 0`, `spc_kon_count > 0`.

- **Campaign timing:** strict replay validation checks rendered main-loop work (including story and title rendering) against the logic budget and NMI against its budget including a conservative 128-master-clock entry/return allowance. Forced-blank upload updates are counted and reported separately; preserve the matching `.dbg` file for instrumentation.
- **Pacing evidence:** replay assertions reject unknown metrics. Use `stage_1_updates`, etc. for completed non-dialogue gameplay updates; measure a successful replay first, then establish meaningful bounds. Also check `max_rendered_logic_cycles`, `max_nmi_cycles`, `lag_total`, victory state, and objective progress through replay samples.
- **Browser:** run both `scripts/test_browser_core.mjs` and `scripts/test_browser_ui.mjs` against the built site. Test the native emulator and both mappers, real controller input, and mobile layout. Emulator proof is not physical hardware certification.

- **Boss replays:** verify all entered phases via `boss_phase_mask` and actual projectile/cadence evidence. Keep one guardian alive long enough to demonstrate each attack; a victorious fire-spam replay alone is insufficient.
