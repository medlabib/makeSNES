---
name: snes-level-design
description: Author 14-row SNES 16x16 metatile campaigns in ASCII or JSON for platformer and action-rpg genres in makeSNES.
---
# SNES Level Design (14 Rows × 16–128 Cols)

- **Separator**: Multi-stage ASCII files separate levels with `\n---\n`.
- **Platformer Legend**: `#` ground, `B` brick, `=` one-way, `^` spikes, `S` spring, `?` question block, `C` checkpoint, `o` item, `E`/`F`/`J`/`T`/`G` enemies/boss, `P` start, `X` exit, `c` arch, `b` bush.
- **Action-RPG Legend**: `room_cols` × 16 wide (`16×14` per room), `#` wall, `~` water, `T` tree, `D` locked door, `K` key, `C` chest, `N` NPC, `o` gem, `E`/`F`/`G` enemies/boss, `P` start, `X` exit.
- **CLI**: `cargo run -q -- level --genre platformer --levels 3 --screens 4 -o levels.txt`
