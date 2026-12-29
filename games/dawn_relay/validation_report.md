# makeSNES Validation Report

- **Passed**: `true`

| Check | Status | Detail |
| --- | --- | --- |
| `rom_size` | `pass` | 262144 bytes (headerless power-of-2) |
| `map_mode` | `pass` | lorom FastROM (mode $30) |
| `mapper_match` | `pass` | mapper 'lorom' matches spec |
| `checksum` | `pass` | checksum $1F98 / comp $E067 valid |
| `vectors` | `pass` | RESET=$80CC, NMI=$82CC |
| `crt_bgr555_range` | `pass` | all CGRAM entries valid 15-bit BGR555 (bit 15 cleared) |
| `crt_contrast` | `pass` | HUD/backdrop contrast ratio 7.30:1 |
| `crt_overscan` | `pass` | safe margins 8px H / 8px V |
| `emu_boot` | `pass` | frames=200, main_loop=true |
| `emu_mode7` | `pass` | bgMode=Some(7) |
| `emu_hdma` | `pass` | hdma_seen=true |
| `emu_spc_audio` | `pass` | ready=1, heartbeat=196, kon=29 |
| `emu_move_x` | `pass` | x0=516, x_right=544, x_left=516 |
| `emu_action` | `pass` | shots=0, dash=0, interact=15 |
| `emu_joy2` | `pass` | joy2_seen=1 |
| `emu_lag` | `pass` | lag_total=0 |
| `emu_sprite_limit` | `pass` | sprites=24/32, tiles=24/34 |
| `emu_cycles` | `pass` | logic=57574/305000 master, nmi=7168/51832 master |
| `emu_replay_timing` | `pass` | rendered logic=112724/305000 master; NMI incl. allowance=7296/51832 master; 878 rendered and 2 forced-blank updates; peak state=1, level=1; instrumented=true |
| `emu_replay` | `pass` | frames=900, state=3, level=1, score=360, lag=0 |

## Campaign evidence

- Replay timing: rendered logic peak 112724 master clocks, all gameplay logic peak 1091096, NMI peak 7168 (+128 edge allowance); 878 rendered updates and 2 intentional forced-blank updates.
- Completed stage gameplay updates: [(1, 124), (2, 160)]

| Assertion | Passed | Evidence |
| --- | --- | --- |
| `reached_state` | `true` | actual=3 |
| `bg_mode` | `true` | actual=7 |
| `lag_total` | `true` | actual=0 |
| `spc_heartbeat` | `true` | actual=157 |
| `spc_kon_count` | `true` | actual=145 |
| `final_score` | `true` | actual=360 |
| `stage_1_updates` | `true` | actual=124 |
| `stage_2_updates` | `true` | actual=160 |
| `max_rendered_logic_cycles` | `true` | actual=112724 |
| `max_nmi_cycles` | `true` | actual=7168 |
| `forced_blank_updates` | `true` | actual=2 |
