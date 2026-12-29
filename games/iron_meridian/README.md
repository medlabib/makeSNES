# Iron Meridian

An original eight-zone, northbound arcade run-and-gun for the SNES, compiled entirely by makeSNES.

## Play

Start on P1 for solo, or Start on P2 for simultaneous co-op. Both players move and aim with the D-pad, fire with A/X and cycle weapons with Y (Pulse, Twin, Lance, then Flux when unlocked). Hold either shoulder button (L/R) to keep the last aim while strafing. P2 has independent lives, health and weapons. Collect each zone's relay cores, defeat its guardian if present, and enter the extraction pad together. A lone survivor can continue. B on the title resumes from the saved stage checkpoint.

The browser supports two gamepads, P1 keyboard plus P2 numeric keypad (8/4/2/6 movement, 3 fire, 7 cycle, keypad Enter Start), or two separate touch controllers. Enable **2P** and press START on the P2 pad.

## Difficulty

Select on either controller at the title toggles Standard and Veteran. Standard retains the five-life, eight-HP arcade rules; Veteran starts each courier with four lives and six HP, gives enemies one additional HP and guardians four, improves pursuer movement along both axes, and increases sentry and guardian attack cadence. The second guardian phase starts at eight HP in Veteran. The selected mode applies to new games or the stage-entry checkpoint resumed with B. From Basalt Array onward, Veteran interceptors move laterally while firing; their Standard counterparts remain stationary.

## Weapons

| Weapon | Behavior |
| --- | --- |
| Pulse (P) | Single, quick bolt |
| Twin (T) | Two diverging bolts |
| Lance (L) | Fast, two-damage bolt |
| Flux (F) | Slow three-damage bolt; unlocked by the first relay core or entry into zone 2 |

The team's Flux license is shared, while weapon selection, fire cooldown and projectile slots are independent.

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

CI also records a native Veteran solo run and replays its input on the other mapper; targeted runs exercise independent aiming while strafing, difficulty selection from either port, enemy pursuit, and timing limits. The co-op assertion set verifies actual simultaneous gameplay samples, including
both couriers alive and both friendly projectile pools active. See the
[verified release collection](https://github.com/medlabib/makeSNES/actions/workflows/release.yml)
for build artifacts and reports.
