---
name: snes-storytelling
description: Author mixed-case 28x4 BG3 translucent dialogues, 128-bit story flags, intro/intermission cutscenes, and conditional endings for makeSNES.
---
# SNES Storytelling (95-Glyph Mixed-Case + 128 Flags)

- **Encoding**: Full printable ASCII `0x20..=0x7E` word-wrapped into `28×4` BG3 pages (`$FE` newline, `$FD` page break, `$00` end).
- **Flags**: 128 bits (`0..=127`) stored in runtime WRAM `story_flags[16]`. Set flags via `dialogues[].flag_set` or `cutscenes[].flag_set`.
- **Cutscenes**: `after_level: 0` plays as an opening intro before Stage 1; `1..=levels` plays after clearing a stage.
- **Lint**: `cargo run -q -- story --spec game.json` flags unreachable `flag_req` references.

- **Conditional intermissions:** put beats with `flag_req` before an unconditional fallback at the same `after_level`. The engine plays the first eligible authored beat. Provide an earlier flag source; an unconditional beat shadows later alternatives.
- **Original narratives:** tie a short intermission to a real objective, new environment, or gameplay mechanic. Test both eligible and fallback branches with controller replays; do not claim a branch based solely on compiler output.
