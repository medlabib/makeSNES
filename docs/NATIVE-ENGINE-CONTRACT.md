# Native engine extension contract (P32)

makeSNES compiles original games into real SNES cartridges, not a browser
simulation. A native engine is source-controlled 65C816 code, selected
through the Rust compiler and assembled with ca65. The MCP server is a
sandboxed authoring interface; it does not load arbitrary executable plugins.

## 1. Start with a small original playable slice

Choose the actual gameplay loop before the theme: input, state changes,
movement or turns, collision/rules, one objective, loss/retry, and victory.
Write an original map and a native controller replay that completes it.
A genre name, sprite change, or descriptive `player.abilities` entry cannot
create new runtime mechanics.

## 2. Register the native runtime

[`src/engine.rs`](../src/engine.rs) is the compile-time catalog shared by
GameSpec validation, CLI/MCP, native map generation/encoding and emulator
verification. Each entry declares a unique genre, native features,
assembler entry and embedded source, map layout, PPU mode and limits.
Runtime source is embedded at compile time; it is not exposed or accepted
as an MCP argument.

- Choose an existing map layout only if its actual semantics and constraints
  apply. Otherwise add a typed `MapLayout` variant with exhaustive planner,
  generator, compiler, preview and smoke dispatch. Do not use a default
  platformer branch to hide missing gameplay.
- Update the GameSpec JSON schema and typed rules/mechanics. Validate bounds,
  reject incompatible fields and keep existing specs and generated output
  compatible.
- Keep all compiler contributions deterministic and declarative. Generate
  numeric constants and bounded data, never interpolate arbitrary assembly
  from the caller. Preserve existing root/path/size checks.
- Advertise only implemented features; register a new genre only after
  its own native evidence passes the acceptance checks below.

## 3. Hardware runtime contract

Use `A=8, X/Y=16, DB=$80` at shared subroutine boundaries. The engine must
supply reset, NMI and IRQ handlers used by the compiler's SNES vector table.
Preserve the `frame_wait_ready` label exactly as debug-only instrumentation
and the `nmi_handler`/return labels used for cycle measurements.
Use shared routines where their contracts fit; do not create alternate
JavaScript implementations of gameplay.

Document ownership of zero/direct-page state, WRAM, stack, VRAM, CGRAM,
OAM, DMA/HDMA channels and SPC communication before adding state.
Use the existing mapper/linker layout unless a tested change is required.
See [Engine Architecture](wiki/Engine-Architecture.md) for the current
bank, VRAM, SRAM and SPC maps. Keep SRAM format compatible or explicitly
version it with integrity checking.

Implement the 12-button controller interface, including correct input
release/edge semantics. Advertise two simultaneous ports only when native
game state actually supports them. Perform PPU uploads in VBlank or
intentional measured forced blank; never hide rendered-loop overruns.

## 4. Map and verification integration

| Layer | Required implementation |
| --- | --- |
| GameSpec | Typed mechanics, range/compatibility validation, matching JSON schema |
| Campaign | Deterministic seed generation, optional original authored maps, meaningful objective |
| Compiler | Native source selection, explicit map encoding, mapper-safe stage data and art/audio budgets |
| Emulator | PPU mode, genre-specific controller smoke, framebuffer preview, native replay symbols |
| MCP | Discover registered capability, explicit genre selection, static preflight, build, strict replay |
| Browser | Load the actual generated cartridge in the existing WASM player; verify inputs and rendering |

The preflight and build share the compiler's campaign validation and prepared
map type. A new map encoding must be consumed explicitly by the compiler.
Do not treat a booting ROM, static diagnostics or emulator screenshot alone
as a playable game.

## 5. Acceptance checklist for every new registered engine

- [ ] Original authored vertical slice with real start, play, fail/retry
  and win states. An input-only replay proves the objective and final state.
- [ ] Register schema and compiler profile; explicit planner selects compatible
  default assets/rules and unsupported genre names are rejected.
- [ ] Both LoROM and HiROM produce headerless cartridges. Build twice per mapper;
  identical input yields identical ROM bytes, SHA-256 and SNES checksum.
- [ ] Authored inline JSON/ASCII maps preflight and compile where the format
  applies; malformed and unsupported maps fail before assembly.
- [ ] Strict Mesen 2.1.1 boot, PPU mode, HDMA, live SPC700, actual input and
  full-campaign replay checks pass; replay independently from recorded input.
- [ ] Zero lag; no more than 32 sprites or 34 OBJ tiles per scanline.
  Rendered logic <= 305,000 and NMI <= 51,832 NTSC master cycles.
- [ ] Clippy with `-D warnings`, existing five-engine cartridge regressions,
  and the 100.00% line/function coverage gate.
- [ ] Update MCP capability/docs and publish an original sample only after
  native tests pass. Physical console verification is separate.

P32 changes the dispatch contract, not the supported genre set. Its regression
gate compares all ten showcase ROM hashes with
[`p32-showcase-baseline.sha256`](p32-showcase-baseline.sha256), captured from
the successful [P31 release CI](https://github.com/medlabib/makeSNES/actions/runs/52783628560).
An intentional future change to a showcase must update these hashes only
with fresh strict campaign evidence, rather than weakening or skipping the test.

P33 is the
first planned consumer: a native turn-based JRPG slice. Keep it bounded;
implement real turn selection, enemy turns, victory and retry before adding
party equipment, shops, branching narrative or large overworlds.
