# Orbit Lantern

An original two-stage horizontal scrolling shooter. Fly a courier through the
dark orbit lanes and bring the last light home.

- D-pad: fly in four directions (diagonal combinations allowed).
- Hold A or X: repeat blaster fire.
- Stage 1: gather at least one crystal. Sentries and skimmers defend the lane.
- Stage 2: destroy the relay guardian. The camera stops scrolling in the final arena.
- The HUD displays lives, crystal progress, boss health and phase. The guardian
  changes from straight bolts to aimed diagonal bolts to three-way spreads;
  an amber flash and HUD exclamation mark warn before each attack.
- Start: begin a new flight. B: resume a saved stage from the title screen.

The ship, drones, starfield, stage layouts and story are authored for makeSNES.
Both LoROM and HiROM are built from the same source. The default original
makeSNES SPC700 score is reused. Campaign replay inputs and assertions are
in `campaign.json`.

```sh
cargo run -q -- build --spec games/orbit_lantern/spec.json --levels games/orbit_lantern/levels.txt -o orbit.sfc --strict --replay games/orbit_lantern/campaign.json
```
