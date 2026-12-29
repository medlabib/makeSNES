# Level Format

Levels are 14-row tile grids (`LEVEL_HEIGHT = 14`, width 16–128, or 16–192 for run-and-gun; its engine requires at least 32) stored as ASCII `.txt` (multiple stages separated by `---`) or `.json` (single object or array). ASCII stages require exactly one `P` and one `X`; missing or duplicate markers are errors. See [`docs/level.schema.json`](../level.schema.json). JSON has a shared 192-column ceiling; builds enforce the genre-specific limit. For run-and-gun maps, see [the vertical map contract](../RUN-AND-GUN.md#map-contract).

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
- Missing exit metatile at the JSON exit coordinate, malformed grid and out-of-bounds entities.
- Unusually wide bottomless gaps on platformer routes: verify them with the selected jump and dash rules.
- RPG doors with no local key or chest, inaccessible keys/bosses and unreachable treasure.
- RPG exit reachability and attainable pickup quotas on a single route, using a bounded search over opened door sets. Each door tile consumes one key; each reachable key entity or unopened chest supplies one. Chest pickups count toward the quota.

RPG topology checks assume zero keys at stage entry, approximate movement on the
metatile grid (not pixel-level movement or combat), and explore up to 512
distinct door states per stage. If that bound is reached the tool reports an
inconclusive search, not a pass or an unreachable verdict. These are advisory
warnings; confirm custom layouts with actual controller replays. Builds return
issues through MCP and print them to CLI stderr.

## Generated campaigns

The platformer generator creates deterministic teaching routes with ground-level
collectibles, optional ledges, spring rewards and question blocks. Early stages
use single-tile pits and walkers; later stages combine two-tile pits with jumpers,
turrets and flyers. Checkpoints precede hazards, and the final arena has solid
ground. A checkpoint records the full world position, including beyond the first
256 pixels; large camera rewinds rebuild the BG1 ring from the mutated level grid.

RPG stages introduce open room crossings, then require one key per sealed east
passage. Keys are placed in near-side upper/lower detours, while optional chests
supply additional keys and collection rewards. The final room retains its boss
arena. Generated rooms are one to four 16-column chambers:

```sh
cargo run -q -- level --genre action-rpg --levels 4 --room-cols 4 --seed 17 -o dungeon.txt
```

The MCP `makesnes_level` tool also accepts `room_cols` (1–4) and returns
`level_issues` with the generated ASCII. Identical inputs remain deterministic;
the new generator deliberately produces different layouts than older versions.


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

### Progression dungeon markers

Enable `mechanics.progression` in an action-RPG before using these markers:

| Marker | Native behavior |
| --- | --- |
| `R` | Rune, unlocks castable magic |
| `A` | Blade, doubles ordinary-enemy sword damage |
| `V` | Ward, extends post-hit invulnerability |
| `H` | One-use HP/MP shrine (Y) |
| `S` | One switch per stage (Y) |
| `L` | Solid seal, opened by the stage switch |

Use exactly one switch if the stage contains seals; do not author the
runtime-only activated switch marker `s`. The reachability linter models
switch activation and warns about unreachable relics. Relics are separate
from the ordinary pickup quota and persist into subsequent stages.

For a fully resolved generated RPG campaign, use `makesnes campaign --idea
"relic dungeon RPG" --spec-out quest.json --levels-out quest-levels.json`.
The exact JSON maps preserve native tile IDs and spawn order; ASCII is useful
for visual editing but may normalize tile IDs and reorder entities. Keep the
resolved GameSpec alongside edited maps so the exit's native relic and pickup
requirements stay synchronized.
