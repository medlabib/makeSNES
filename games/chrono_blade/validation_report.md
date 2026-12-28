# makeSNES Validation Report

- **Passed**: `true`

| Check | Status | Detail |
| --- | --- | --- |
| `rom_size` | `pass` | 262144 bytes (headerless power-of-2) |
| `map_mode` | `pass` | lorom FastROM (mode $30) |
| `mapper_match` | `pass` | mapper 'lorom' matches spec |
| `checksum` | `pass` | checksum $D2E3 / comp $2D1C valid |
| `vectors` | `pass` | RESET=$80CC, NMI=$825A |
| `crt_bgr555_range` | `pass` | all CGRAM entries valid 15-bit BGR555 (bit 15 cleared) |
| `crt_contrast` | `pass` | HUD/backdrop contrast ratio 15.86:1 |
| `crt_overscan` | `pass` | safe margins 8px H / 8px V |
| `emu_boot` | `pass` | frames=200, main_loop=true |
| `emu_mode1` | `pass` | bgMode=Some(1) |
| `emu_hdma` | `pass` | hdma_seen=true |
| `emu_spc_audio` | `pass` | ready=1, heartbeat=196, kon=30 |
| `emu_move_x` | `pass` | x0=32, x_right=244, x_left=32 |
| `emu_action` | `pass` | shots=1, dash=1, interact=0 |
| `emu_joy2` | `pass` | joy2_seen=1 |
| `emu_lag` | `pass` | lag_total=0 |
| `emu_sprite_limit` | `pass` | sprites=3/32, tiles=6/34 |
| `emu_cycles` | `pass` | logic=96298/305000 master, nmi=23488/51832 master |
| `emu_replay` | `pass` | frames=950, state=3, level=0, score=90, lag=0 |
