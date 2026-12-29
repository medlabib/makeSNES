# Iron Meridian

An original eight-zone, northbound arcade run-and-gun for the SNES, compiled entirely by makeSNES.

## Play

Start on P1 for solo, or Start on P2 for simultaneous co-op. Both players move and aim with the D-pad, fire with A/X and cycle weapons with Y (Pulse, Twin, Lance). P2 has independent lives, health and weapons. Collect each zone's relay cores, defeat its guardian if present, and enter the extraction pad together. A lone survivor can continue. B on the title resumes from the saved stage checkpoint.

The browser supports two gamepads, P1 keyboard plus P2 numeric keypad (8/4/2/6 movement, 3 fire, 7 cycle, keypad Enter Start), or two separate touch controllers. Enable **Player 2** and press START on the P2 pad.

## Campaign

| Zone | Cores | Guardian |
| --- | ---: | --- |
| Relaywood | 2 | — |
| Tidal Conduit | 3 | — |
| Basalt Array | 3 | — |
| Garnet Bastion | 3 | Yes |
| Ash Switchyard | 4 | — |
| Frost Meridian | 4 | — |
| Nightglass Bridge | 4 | Yes |
| The High Relay | 5 | Yes |

All art, level routes and SPC music are original procedural/authored assets. The source is `spec.json` and `levels.txt`; no ROM or emulator binary is required to edit the campaign.

## Build

```sh
makesnes build --spec games/iron_meridian/spec.json --levels games/iron_meridian/levels.txt -o iron_meridian.sfc
makesnes build --spec games/iron_meridian/spec.json --levels games/iron_meridian/levels.txt --mapper hirom -o iron_meridian_hirom.sfc
```

See [the native run-and-gun authoring guide](../../docs/RUN-AND-GUN.md). Mesen and browser verification do not establish compatibility with a physical console.

## Verify

The two JSON timelines were recorded by a read-only Mesen test pilot using
ordinary controller input, then replayed independently. They contain no
memory writes or emulator cheats. The release pipeline requires both replays
on each mapper.

```sh
makesnes validate iron_meridian.sfc --genre run-and-gun --strict --replay games/iron_meridian/campaign.json
makesnes validate iron_meridian.sfc --genre run-and-gun --strict --replay games/iron_meridian/coop.json
```

The co-op assertion set verifies actual simultaneous gameplay samples, including
both couriers alive and both friendly projectile pools active. See the
[verified release collection](https://github.com/medlabib/makeSNES/actions/workflows/release.yml)
for build artifacts and reports.
