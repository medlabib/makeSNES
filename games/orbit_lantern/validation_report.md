# makeSNES Validation Report

- **Passed**: `true`

| Check | Status | Detail |
| --- | --- | --- |
| `rom_size` | `pass` | 262144 bytes (headerless power-of-2) |
| `map_mode` | `pass` | lorom FastROM (mode $30) |
| `mapper_match` | `pass` | mapper 'lorom' matches spec |
| `checksum` | `pass` | checksum $DE28 / comp $21D7 valid |
| `vectors` | `pass` | RESET=$80CC, NMI=$82CC |
| `crt_bgr555_range` | `pass` | all CGRAM entries valid 15-bit BGR555 (bit 15 cleared) |
| `crt_contrast` | `pass` | HUD/backdrop contrast ratio 19.68:1 |
| `crt_overscan` | `pass` | safe margins 8px H / 8px V |
| `emu_boot` | `pass` | frames=200, main_loop=true |
| `emu_mode1` | `pass` | bgMode=Some(1) |
| `emu_hdma` | `pass` | hdma_seen=true |
| `emu_spc_audio` | `pass` | ready=1, heartbeat=196, kon=29 |
| `emu_move_x` | `pass` | x0=32, x_right=162, x_left=32 |
| `emu_action` | `pass` | shots=10, dash=0, interact=0 |
| `emu_joy2` | `pass` | joy2_seen=1 |
| `emu_lag` | `pass` | lag_total=0 |
| `emu_sprite_limit` | `pass` | sprites=5/32, tiles=10/34 |
| `emu_cycles` | `pass` | logic=108722/305000 master, nmi=23504/51832 master |
| `emu_replay_timing` | `pass` | rendered logic=221408/305000 master; NMI incl. allowance=23632/51832 master; 828 rendered and 2 forced-blank updates; peak state=1, level=1; instrumented=true |
| `emu_replay` | `pass` | frames=850, state=3, level=0, score=60, lag=0 |

## Campaign evidence

- Replay timing: rendered logic peak 221408 master clocks, all gameplay logic peak 1328666, NMI peak 23504 (+128 edge allowance); 828 rendered updates and 2 intentional forced-blank updates.
- Completed stage gameplay updates: [(1, 255), (2, 265)]
- Boss encounter: phase mask 0b111; 1 successfully spawned boss projectiles in 1 attacks.

| Assertion | Passed | Evidence |
| --- | --- | --- |
| `reached_state` | `true` | actual=3 |
| `lag_total` | `true` | actual=0 |
| `spc_heartbeat` | `true` | actual=105 |
| `spc_kon_count` | `true` | actual=145 |
| `final_score` | `true` | actual=60 |
| `stage_1_updates` | `true` | actual=255 |
| `stage_2_updates` | `true` | actual=265 |
| `max_rendered_logic_cycles` | `true` | actual=221408 |
| `max_nmi_cycles` | `true` | actual=23504 |
| `forced_blank_updates` | `true` | actual=2 |
| `boss_phase_mask` | `true` | actual=7 |
| `boss_shots` | `true` | actual=1 |
