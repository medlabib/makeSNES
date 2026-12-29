---
name: snes-level-design
description: Author 14-row SNES 16x16 metatile campaigns in ASCII or JSON for platformer, action-rpg and shmup genres in makeSNES.
---
# SNES Level Design (14 Rows × 16–128 Cols)

- **Separator**: Multi-stage ASCII files separate levels with `\n---\n`.
- **Platformer Legend**: `#` ground, `B` brick, `=` one-way, `^` spikes, `S` spring, `?` question block, `C` checkpoint, `o` item, `E`/`F`/`J`/`T`/`G` enemies/boss, `P` start, `X` exit, `c` arch, `b` bush.
- **Action-RPG Legend**: `room_cols` × 16 wide (`16×14` per room), `#` wall, `~` water, `T` tree, `D` locked door, `K` key, `C` chest, `N` NPC, `o` gem, `E`/`F`/`G` enemies/boss, `P` start, `X` exit.
- **CLI**: `cargo run -q -- level --genre platformer --levels 3 --screens 4 -o levels.txt`

- **Native stage rules:** stage overrides are one-based. Use `pickup_goal` (0..99; zero disables the global collect objective), `enemy_hp` (1..8), genre-compatible `enemy_behavior`, `theme`, `song` (0..2), and platformer-only `drop_through`. The compiler rejects goals greater than the available authored pickups (RPG chests count).
- **Enemy markers:** generic `E` inherits the stage default, then the global mechanics default; explicit `F`/`J`/`T` remain authored (RPG `T` is a tree). Platformer jumpers hop and turrets shoot. RPG guards pursue around a free axis without opening doors; they do not perform full pathfinding.
- **Design progression:** teach a mechanic in stage 1, combine it with a new hazard or enemy in stage 2, and test mastery in the final boss stage. Keep starts, exits, pickups and room crossings reachable. Generated RPGs support one to four rooms; generated platformer pits remain at most two tiles wide.
- **Regression:** author a controller replay that actually collects the required goals and clears every stage. See the two original campaigns in `games/`.

- **Shmup**: 32–128 columns; D-pad flight, automatic horizontal camera. Use open space, `E/F/J/T/G`, crystals `o`, hazards `^`, and `P/X`. Boss and quota pickups must be reachable in the final screen. See Orbit Lantern.

- **Mode 7 racer:** 14 rows × 32–128 columns. Each column is one course slice: one `c` centre or `o` boost. `P` first, `X` last, rows 2–11, at most one row centreline change per column. See Dawn Relay.


- **P17 generation:** teach with ground rewards and one-tile gaps, then combine optional ledges/springs, two-tile gaps and distinct enemy types. For RPGs, seal a passage with a single door and place its key or chest on the near side; do not leave an adjacent bypass. Use `--room-cols 1..4` or MCP `room_cols`.
- **Topology QA:** exactly one P/X per ASCII stage; bounded key/door search considers spent keys, chests and reachable quota on the same exit route. Warnings are not pixel-level proofs. Replays should establish the locked route fails without a key and succeeds after collecting it.

- **Procedural RPG progression:** for a dungeon/relic idea, use `makesnes campaign --idea "relic dungeon RPG" --spec-out quest.json --levels-out quest-levels.json`, then build with both outputs. The exact JSON preserves spawn order. Rune, Blade and Ward are native inventory gates; the seeded switch opens all linked seals. The generator proves a single resource-aware route with the required local relics and pickup quota. Keep manual designs authoritative and controller-test the final encounter.
