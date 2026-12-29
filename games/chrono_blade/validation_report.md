# makeSNES Validation Report

- **Passed**: `true`

| Check | Status | Detail |
| --- | --- | --- |
| `rom_size` | `pass` | 262144 bytes (headerless power-of-2) |
| `map_mode` | `pass` | lorom FastROM (mode $30) |
| `mapper_match` | `pass` | mapper 'lorom' matches spec |
| `checksum` | `pass` | checksum $31BE / comp $CE41 valid |
| `vectors` | `pass` | RESET=$80CC, NMI=$82CC |
| `crt_bgr555_range` | `pass` | all CGRAM entries valid 15-bit BGR555 (bit 15 cleared) |
| `crt_contrast` | `pass` | HUD/backdrop contrast ratio 15.86:1 |
| `crt_overscan` | `pass` | safe margins 8px H / 8px V |
| `emu_boot` | `pass` | frames=200, main_loop=true |
| `emu_mode1` | `pass` | bgMode=Some(1) |
| `emu_hdma` | `pass` | hdma_seen=true |
| `emu_spc_audio` | `pass` | ready=1, heartbeat=196, kon=31 |
| `emu_move_x` | `pass` | x0=32, x_right=244, x_left=32 |
| `emu_action` | `pass` | shots=1, dash=1, interact=0 |
| `emu_joy2` | `pass` | joy2_seen=1 |
| `emu_lag` | `pass` | lag_total=0 |
| `emu_sprite_limit` | `pass` | sprites=4/32, tiles=8/34 |
| `emu_cycles` | `pass` | logic=104060/305000 master, nmi=23504/51832 master |
| `emu_replay_timing` | `pass` | rendered logic=220304/305000 master; NMI incl. allowance=23632/51832 master; 924 rendered and 3 forced-blank updates; peak state=1, level=2; instrumented=true |
| `emu_replay` | `pass` | frames=950, state=3, level=0, score=90, lag=0 |

## Campaign evidence

- Replay timing: rendered logic peak 220304 master clocks, all gameplay logic peak 1317166, NMI peak 23504 (+128 edge allowance); 924 rendered updates and 3 intentional forced-blank updates.
- Completed stage gameplay updates: [(1, 149), (2, 176), (3, 284)]
- Boss encounter: phase mask 0b011; 2 successfully spawned boss projectiles in 2 attacks.

| Assertion | Passed | Evidence |
| --- | --- | --- |
| `reached_state` | `true` | actual=3 |
| `boss_phase_mask` | `true` | actual=3 |
| `boss_shots` | `true` | actual=2 |
| `lag_total` | `true` | actual=0 |
| `spc_heartbeat` | `true` | actual=209 |
| `spc_kon_count` | `true` | actual=159 |
| `stage_1_updates` | `true` | actual=149 |
| `stage_2_updates` | `true` | actual=176 |
| `stage_3_updates` | `true` | actual=284 |
| `max_rendered_logic_cycles` | `true` | actual=220304 |
| `max_nmi_cycles` | `true` | actual=23504 |
| `forced_blank_updates` | `true` | actual=3 |
