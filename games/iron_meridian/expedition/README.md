# Iron Meridian — Expedition route design (P29)

This is an original extended layout for the existing eight-zone game, not a new
genre or emulation layer. The expanded route passed all four native play modes and independent mapper
playback. Its canonical maps and replay files now live in the parent directory.

| Zone | Original screens | Expedition screens | Required cores | Guardian |
| --- | ---: | ---: | ---: | --- |
| Relaywood | 4 | 6 | 3 | — |
| Tidal Conduit | 5 | 7 | 4 | — |
| Basalt Array | 5 | 8 | 4 | — |
| Garnet Bastion | 6 | 9 | 4 | Yes |
| Ash Switchyard | 6 | 9 | 5 | — |
| Frost Meridian | 7 | 10 | 5 | — |
| Nightglass Bridge | 7 | 11 | 5 | Yes |
| The High Relay | 8 | 12 | 6 | Yes |
| **Total** | **48** | **72** | **36** | **3** |

New courtyards use zone-specific materials, wide staggered apertures, guarded
cores and relocated or additional enemies. The original route landmarks and
guardian chambers stay intact. Movement speed, lives, weapon progression, boss
rules, mapper size and sound retain the existing cartridge contract. Actual
completion time depends on difficulty and player skill.

```sh
makesnes build --spec games/iron_meridian/spec.json --levels games/iron_meridian/levels.txt -o expedition.sfc
cargo test --locked --test integration iron_p29_expedition_record_and_replay -- --exact --nocapture
```

The candidate release validation recorded Standard and Veteran, solo and co-op,
from native controller input on LoROM and independently won on HiROM. The new
canonical recordings contain:

| Mode | Frames | Final score |
| --- | ---: | ---: |
| Standard solo | 7,097 | 4,300 |
| Standard co-op | 6,669 | 4,650 |
| Veteran solo | 7,238 | 4,275 |
| Veteran co-op | 6,737 | 4,650 |

Normal CI and releases replay the committed timelines on each mapper, with
per-stage pacing, core collection, guardian and hardware checks. Run the
test with `IRON_EXPORT_REPLAYS=1` to intentionally re-record after a map or
engine change; normal CI never rewrites goldens. These native pilot times
do not substitute for human playtesting.
