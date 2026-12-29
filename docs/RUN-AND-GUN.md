# Native vertical run-and-gun (P22–P24)

Build an original two-stage cartridge using the deterministic planner:

```sh
makesnes plan --idea "Iron Meridian run-and-gun" -o iron.json
makesnes build --spec iron.json -o iron.sfc --validate --strict
makesnes level --genre run-and-gun --levels 2 --screens 3 -o levels.txt
makesnes preview iron.sfc --genre run-and-gun -o iron.png
```

Each controller uses D-pad for eight-direction movement/aim, A or X to fire,
and Y to cycle Pulse, Twin, and Lance (P/T/L in the HUD). Press Start on
controller 1 for solo or on controller 2 for simultaneous co-op. B on
either controller resumes the saved stage-entry checkpoint in that mode.
Players have separate lives, HP, weapons, aim, and cooldowns; score and stage
progress are shared. The camera waits for the trailing player, and extraction
requires every living teammate within 24 pixels (a fallen teammate cannot
block the survivor).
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
unsupported entities and tiles, routes that require retreat behind the camera, and missing markers.

Native rules: lives, health, movement speed and difficulty-dependent invulnerability;
stage overrides: theme, song, enemy HP, required relay cores. Up to eight stages fit in the LoROM level
bank. P23 reserves two projectile slots per player and two for hostile shots.
Pulse fires a single bolt; Twin fires two divergent bolts; Lance is faster and
deals two damage. Scripted intermissions remain a later presentation phase.
The 12-enemy cap plus two players (14 large sprites) and six 8×8
projectiles bounds worst-case OBJ usage to 34 tiles on any scanline.
The minimum declared sprite budget is 20.

The compiler and ROM use the same original art, music and hardware runtime as the
other genres, and the controller-driven regression checks actual ring uploads,
combat, stage transitions, both mappers, audio and hardware budgets.

## Eight-zone Iron Meridian campaign (P24)

```sh
makesnes build --spec examples/iron-meridian/campaign-spec.json --levels examples/iron-meridian/campaign-levels.txt -o iron-meridian.sfc --validate --strict
```

The authored campaign has eight original routes (Relaywood, Tidal Conduit,
Basalt Array, Garnet Bastion, Ash Switchyard, Frost Meridian, Nightglass Bridge,
The High Relay), increasing enemy health and 2–5 relay cores per stage.
`o` marks an actual collected core: shared score +100 and one HP recovered by
the collecting player. The compiler proves a northbound route with every
required core, and the camera stops before an uncollected core can scroll out
of reach. `G` is a two-phase guardian placed near extraction. Killing it is
mandatory; it uses four large sprites, so guardian stages permit eight other
enemies. The scanline bound remains 34 tiles including both players and six
small projectiles. Weapon shots remain unlimited by design.
