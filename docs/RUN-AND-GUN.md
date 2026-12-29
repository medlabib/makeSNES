# Native vertical run-and-gun (P22)

Build an original two-stage cartridge using the deterministic planner:

```sh
makesnes plan --idea "Iron Meridian run-and-gun" -o iron.json
makesnes build --spec iron.json -o iron.sfc --validate --strict
makesnes level --genre run-and-gun --levels 2 --screens 3 -o levels.txt
makesnes preview iron.sfc --genre run-and-gun -o iron.png
```

D-pad moves and sets eight-direction aim; A or X fires the pulse weapon.
Start begins a new game; B continues a saved stage-entry checkpoint from the title.
Destroy sentries for points and step onto the extraction marker to advance. The
camera follows northward progress, never autoscrolls, and does not scroll backward.
A lost health bar costs one life; all lives lost ends the run.

## Map contract

ASCII maps retain the shared 14-row format: **columns are distance from the
southern entry; rows are lanes from left to right**. The compiler reverses columns
and transposes into PPU rows with solid side rails. Maps have 32–128 columns,
a start in cells 1–12 (zero-based), one exit in the penultimate column, and up to
12 enemies. Use `.` for open terrain, `#` or `B` for walls, `t` for trees,
`~` for water, `c` and `b` for decoration, `P` for entry, `X` for extraction,
`E` for lateral-moving pursuer and `T` for stationary sentry. The compiler rejects
unsupported entities, pickups, routes that require retreat behind the camera, and missing markers.

Native rules: lives, health, movement speed and difficulty-dependent invulnerability;
stage overrides: theme, song, enemy HP. Up to eight stages fit in the LoROM level
bank. P22 has a fixed player weapon, three player-projectile slots and one reserved
enemy-projectile slot. It has no co-op, pickups, bosses, or scripted intermissions yet.
The 12-enemy cap plus four projectiles and one player bounds worst-case OBJ usage
to 17 16×16 sprites (34 tiles) on a single scanline.

The compiler and ROM use the same original art, music and hardware runtime as the
other genres, and the controller-driven regression checks actual ring uploads,
combat, stage transitions, both mappers, audio and hardware budgets.
