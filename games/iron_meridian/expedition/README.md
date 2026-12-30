# Iron Meridian — Expedition route candidate (P29)

This is an original extended layout for the existing eight-zone game, not a new
genre or emulation layer. The live cartridge continues to use the parent
directory's proven maps and controller timelines until the candidate passes all
four native play modes and independent mapper playback.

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
makesnes build --spec games/iron_meridian/expedition/spec.json --levels games/iron_meridian/expedition/levels.txt -o expedition.sfc
cargo test --locked --test integration iron_p29_expedition_record_and_replay -- --exact --nocapture
```

CI records Standard and Veteran, solo and co-op, from native controller input
on LoROM. Each recording must win on HiROM using only those inputs, collect
every required core, defeat all guardians and stay inside the existing hardware
budgets. The release step also exports the measured candidate replay timelines.
