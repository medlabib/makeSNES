# makeSNES Validation Report

- **Passed**: `true`

| Check | Status | Detail |
| --- | --- | --- |
| `rom_size` | `pass` | 262144 bytes (headerless power-of-2) |
| `map_mode` | `pass` | lorom FastROM (mode $30) |
| `mapper_match` | `pass` | mapper 'lorom' matches spec |
| `checksum` | `pass` | checksum $1068 / comp $EF97 valid |
| `vectors` | `pass` | RESET=$80CC, NMI=$82CC |
| `crt_bgr555_range` | `pass` | all CGRAM entries valid 15-bit BGR555 (bit 15 cleared) |
| `crt_contrast` | `pass` | HUD/backdrop contrast ratio 7.30:1 |
| `crt_overscan` | `pass` | safe margins 8px H / 8px V |
| `emu_boot` | `pass` | frames=200, main_loop=true |
| `emu_mode1` | `pass` | bgMode=Some(1) |
| `emu_hdma` | `pass` | hdma_seen=true |
| `emu_spc_audio` | `pass` | ready=1, heartbeat=196, kon=24 |
| `emu_move_x` | `pass` | x0=48, x_right=117, x_left=48 |
| `emu_action` | `pass` | shots=0, dash=1, interact=2 |
| `emu_joy2` | `pass` | joy2_seen=1 |
| `emu_lag` | `pass` | lag_total=0 |
| `emu_sprite_limit` | `pass` | sprites=2/32, tiles=4/34 |
| `emu_cycles` | `pass` | logic=75966/305000 master, nmi=22124/51832 master |
| `emu_replay_timing` | `pass` | rendered logic=205986/305000 master; NMI incl. allowance=22272/51832 master; 968 rendered and 9 forced-blank updates; peak state=1, level=2; instrumented=true |
| `emu_replay` | `pass` | frames=1000, state=3, level=0, score=75, lag=0 |

## Campaign evidence

- Replay timing: rendered logic peak 205986 master clocks, all gameplay logic peak 756728, NMI peak 22144 (+128 edge allowance); 968 rendered updates and 9 intentional forced-blank updates.
- Completed stage gameplay updates: [(1, 136), (2, 143), (3, 273)]
- Boss encounter: phase mask 0b011; 2 successfully spawned boss projectiles in 2 attacks.

| Assertion | Passed | Evidence |
| --- | --- | --- |
| `reached_state` | `true` | actual=3 |
| `boss_phase_mask` | `true` | actual=3 |
| `boss_shots` | `true` | actual=2 |
| `lag_total` | `true` | actual=0 |
| `spc_heartbeat` | `true` | actual=5 |
| `spc_kon_count` | `true` | actual=152 |
| `stage_1_updates` | `true` | actual=136 |
| `stage_2_updates` | `true` | actual=143 |
| `stage_3_updates` | `true` | actual=273 |
| `max_rendered_logic_cycles` | `true` | actual=205986 |
| `max_nmi_cycles` | `true` | actual=22144 |
| `forced_blank_updates` | `true` | actual=9 |
