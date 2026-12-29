# Level Format

Levels are 14-row tile grids (`LEVEL_HEIGHT = 14`, width `16..=MAX_LEVEL_WIDTH`) stored as ASCII `.txt` (multiple stages separated by `---`) or `.json` (single object or array). See [`docs/level.schema.json`](../level.schema.json).

## ASCII Tile Legend

| Char | `platformer` | `action-rpg` |
| --- | --- | --- |
| `.` | empty | empty |
| `#` | ground (`MT_GROUND_TOP` / `MT_GROUND_FILL`) | wall (`MT_GROUND_TOP`) |
| `B` | brick | brick |
| `=` | one-way platform | one-way |
| `^` | spike | spike |
| `S` | spring | switch |
| `?` | question block | question block |
| `U` | used block | used block |
| `C` | checkpoint | chest |
| `~` | water | water |
| `D` | door | locked door |
| `T` | turret enemy (`ENT_TURRET`) | tree (`MT_TREE`) |
| `c` | decorative arch | decorative arch |
| `b` | decorative bush | decorative bush |
| `o` | collectible item | collectible item |
| `P` | player start | player start |
| `X` | exit portal | exit portal |
| `E` | walker enemy | walker enemy |
| `F` | flyer enemy | flyer enemy |
| `J` | jumper enemy | jumper enemy |
| `G` | boss (`ENT_BOSS`, 32×32) | boss (`ENT_BOSS`, 32×32) |
| `N` | NPC | NPC |
| `K` | key | key |
| `M` | moving platform | moving platform |

## JSON Level Format

```json
{
  "width": 32,
  "height": 14,
  "grid": [0, ...],
  "start": [3, 11],
  "exit": [28, 11],
  "entities": [{ "kind": 1, "x": 14, "y": 11 }],
  "has_boss": false
}
```

See [`examples/level1.json`](../../examples/level1.json), [`examples/platformer_level.txt`](../../examples/platformer_level.txt), and [`examples/rpg_dungeon.txt`](../../examples/rpg_dungeon.txt).

## Lint Checks

`level::lint_levels` flags:
- Out-of-bounds `start` or `exit` coordinates.
- More than 16 entity spawns per stage (runtime entity table limit).
- `action-rpg` doors with no key spawn.
- `action-rpg` exit portals unreachable from `start` via bounded flood fill.


## Horizontal scrolling shooter (`shmup`)

Use the same 14 rows with 32–128 columns. `P` must be in the first screen;
ship/enemy lanes are rows 2–12 (zero-based). Use `.`, `o` (crystal),
`^` (hazard), `c` / `b` (decoration), `P`, `X` (visual exit marker),
`E` (drone), `F` (weaving skimmer) / `J` (faster weaving skimmer), `T` (turret), and `G` (boss).
The compiler rejects platformer terrain and non-combat NPC/key entities.
At most 16 enemies and one boss are supported; the boss must fit within the
final viewport (rows 2–11). The scene scrolls automatically; stage completion
does not require touching X. Required crystals must also be obtainable in the
last screen so a missed earlier pickup cannot make the campaign impossible.


## Mode 7 racing (`mode7-racer`)

The 14-row grid is transposed into a compact track. Each column is an 8-pixel
longitudinal slice of the 1024×1024 hardware Mode 7 map. Place one centre
marker per column: `P` in the first, `X` in the last, `c` in an ordinary
slice, or `o` for a cyan boost strip. Other cells must be `.`.
Widths are 32–128 columns; centre rows 2–11; adjacent centres can move by
at most one row. No enemy, wall or NPC markers are valid. The compiler
rejects malformed tracks rather than silently substituting a default.
The native engine expands a nine-tile-wide curved road around these centres;
its collision sampler uses exactly the same track table as the renderer.
