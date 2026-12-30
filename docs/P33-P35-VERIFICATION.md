# P33–P35 acceptance record

The native implementations, editable genre contracts, original showcase maps and
controller replays were verified together at commit
[`240d06a`](https://github.com/medlabib/makeSNES/commit/240d06ac112529d33d736dad480613d62bb5041a).
This is the acceptance record for the five new engines, not a claim of
arbitrary game generation or physical SNES compatibility.

| Phase | Original example | Native gameplay |
| --- | --- | --- |
| P33 | Starwell Travelers | Two party members, Strike/Guard/Mend, enemy turns, encounter-gated exit |
| P34 | Ember Watch | Two legal grid moves, directed strike, explicit end turn, opponent phase |
| P35 | Copper Ring | Light/heavy attacks, blocking and CPU best-of-three rounds |
| P35 | Harbor Belt | Horizontal BG1 hardware scrolling, lane movement, melee, opponent clear and exit |
| P35 | Star Goals | Aimed shots, native ball flight, moving keeper, save and goal counters |

All five have authoring constraints, native replay assertions, example specs and
LoROM/HiROM builds. The existing five titles and their ten golden cartridge hashes
remain intact. The ten-title gallery contains twenty cartridges.

## Acceptance gates

- [CI 52794363539](https://github.com/medlabib/makeSNES/actions/runs/52794363539):
  complete success; Clippy, 63 Rust tests, existing cartridge hash regression,
  browser core and Chromium checks passed. Rust LLVM coverage: **6,345/6,345 lines
  (100%), 570/570 functions (100%), 12,753/13,005 regions (98.06%)**.
  This is not a 100% branch-coverage claim.
- [Strict release 52794363529](https://github.com/medlabib/makeSNES/actions/runs/52794363529):
  complete success; all twenty cartridges built reproducibly, and Mesen 2.1.1
  controller-driven campaign, timing, video, audio and hardware-budget validation
  passed. Intentional forced-blank stage uploads are reported separately.
  [Workflow artifact](https://github.com/medlabib/makeSNES/actions/runs/52794363529/artifacts/18261000887)
  contains the verified release bundle; this was a verification run, not publication
  of a tagged GitHub Release.
- [Pages 52794363614](https://github.com/medlabib/makeSNES/actions/runs/52794363614):
  complete success; all twenty WebAssembly cartridges passed video/audio checks,
  screenshots and desktop/mobile Chromium tests; the
  [gallery](https://medlabib.github.io/makeSNES/showcase.html) deployed.
  The Pages manifest continues to identify its own builds as `build_only`.

## Scope

The five engines are intentionally bounded native vertical slices. The JRPG
checkpoints at stage entry, not mid-battle; tactics uses one controllable unit;
fighting is player versus CPU; sports is goalkeeper time attack rather than
team sports. Unsupported mechanics require a native extension, not a new
descriptive field or arbitrary executable code via MCP. Validation was performed
in emulators; real hardware and flash-cart testing remain separate work.

The candidate-status removal following the above verified revision changes only
the MCP metadata and documentation, not the compiler's ROM generation,
assembly runtime, assets, authored maps, replay inputs, or browser code.
