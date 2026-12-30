# Native arcade families (P35)

The original Copper Ring, Harbor Belt and Star Goals examples share the
existing native Mode 1 infrastructure. Their game logic is separate:

| Genre | Gameplay | Controller |
| --- | --- | --- |
| `fighting` | Single-lane CPU fight, light/strong hits, timed best-of-three rounds | Left/right, A light, X heavy, B block |
| `beat-em-up` | World-space horizontal BG1 scrolling, free lane movement, melee, bounded opponent activation, clear-and-exit | D-pad, A light, X heavy, B block |
| `sports` | Goal time attack; ball follows player, shoots in real cartridge memory, goalkeeper moves and saves, three successful goals | D-pad aims and moves, A shoot |

Each is an intentionally small native vertical slice, not a complete genre
framework or a recreation of a commercial game. The `sports` arena has one
keeper, not teams; `fighting` is single-player versus CPU. All use original
project art and sound, SRAM stage checkpoints, and the existing LoROM/HiROM
layout. Eight stages maximum each; 16x14 arenas or 32..128x14 brawler belts.
In authored maps keep the playable rows 4..10 clear of solid tiles; place
P and X on those lanes and E markers at distinct interior positions.
Fighting requires one E on P's lane to the right. Sports requires E at
(13,7), X at (14,7), P in the left half. Brawler uses up to eight foes.
The goal mouth is vertically between pixels 80 and 144.

MCP replay assertions: `arc_round_wins`, `arc_goals`, `arc_misses`,
`arc_light`, `arc_heavy`, `arc_blocks`, `arc_kills`. Strict CI confirmed native controller replays, emulator timing, previous
cartridge hashes, coverage and browser checks; see
[acceptance evidence](P33-P35-VERIFICATION.md).
