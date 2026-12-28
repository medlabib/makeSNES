---
name: snes-game-qa
description: Validate SNES ROMs deterministically with static header/checksum checks, live Mesen 2.1.1 replays, SPC700 audio checks, and hardware budgets.
---
# SNES Game QA & Mesen 2.1.1 Verification

- **Strict smoke test**: `cargo run -q -- build --spec spec.json -o out.sfc --validate --strict --screenshot out.png --report report.md`
- **Campaign replay**: `cargo run -q -- validate out.sfc --genre <g> --strict --replay campaign.json`
- **Mesen 2.1.1 SNES API note**: `emu.setInput(table, 0, port)` takes `(buttons, 0, 0)` for Port 1 and `(buttons, 0, 1)` for Port 2.
- **Budgets**: `lag_total == 0`, `<= 32` sprites / `<= 34` tiles per scanline, logic `<= 305,000` & NMI `<= 51,832` NTSC master cycles, `spc_heartbeat > 0`, `spc_kon_count > 0`.
