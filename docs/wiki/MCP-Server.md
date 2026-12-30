# MCP Server

`makesnes mcp --root <DIR>` runs a sandboxed JSON-RPC 2.0 stdio server (MCP protocol `2025-11-25`) implemented in [`src/mcp.rs`](../../src/mcp.rs).

Registry metadata lives in [`server.json`](../../server.json) (`io.github.medlabib/makesnes`) and [`glama.json`](../../glama.json).

## Tools (12)

| Tool | Required Args | Description |
| --- | --- | --- |
| `makesnes_capabilities` | none | Discover native engines, authoring restrictions, and six machine-readable schemas |
| `makesnes_check` | `spec` | Preflight authored or generated campaign maps and default asset/music budgets; returns exact resolved spec/maps |
| `makesnes_plan` | `idea` | Draft a deterministic SNES `GameSpec` JSON (optional `seed` and explicit native `genre`) |
| `makesnes_build` | `output` | Compile a `spec` or `idea` (plus optional `assets`, `levels` or inline `level_data`, `music`) into `.sfc` + `.dbg` |
| `makesnes_validate` | `rom` | Run static, CRT, and headless Mesen 2.1.1 validation (`genre`, `strict`) |
| `makesnes_preview` | `rom`, `output` | Capture PNG or GIF preview via Mesen 2.1.1 (`format`, `genre`, `frames`) |
| `makesnes_story` | `spec` or `wrap` | Lint story graph or emit `28×4` word-wrapped dialog bytes |
| `makesnes_level` | `genre` or `spec` | Generate deterministic 14-row ASCII campaign levels (`levels`, `screens`, `seed`) |
| `makesnes_audit` | `spec` | Audit VRAM tile budgets, SPC700 BRR/song sizes, and story graph issues |
| `makesnes_inspect` | `rom` | Inspect SNES header, checksum, mapper, SHA-256, and symbol counts |
| `makesnes_playtest` | `rom`, `replay` | Run a targeted controller replay with assertions in headless Mesen 2.1.1 |
| `makesnes_sweep` | `spec` | Rank 1–8 generated progression-RPG or Mode 7 racing seeds with independent native controller replay verification (`seeds`, `frames`) |

## Agent-authored levels without file access

1. Call `makesnes_capabilities` and select a native engine by its actual
   gameplay, not a theme keyword. Inspect `genre_contracts` for controls, map geometry, original examples and native replay assertions, then inspect the returned schema documents;
   cross-field rules are enforced by the compiler.
2. Create an original GameSpec. Optionally start from `makesnes_plan` with
   an explicit `genre` from the catalog (otherwise legacy keyword inference
   applies), then
   edit `rules`, `mechanics`, `stage_overrides`, story and art choices.
3. Write the layouts. `makesnes_level({spec})` returns exact level JSON
   and an ASCII view as a starting point. Replace or edit them freely.
4. Call `makesnes_check({spec, level_data})`. The inline data is either a
   14-row ASCII campaign (stages separated by `---`) or a JSON level object
   or array (one stage per object). The stage count must equal `spec.levels`.
   Omit `level_data` to check the generated campaign instead.
5. Call `makesnes_build({spec: checked.spec, level_data: checked.levels, output:
   "original.sfc"})`. Use the exact JSON from the preflight result to avoid a
   lossy ASCII round-trip. The legacy `levels` path and `level_data` are
   mutually exclusive.
6. Run `makesnes_validate` with the actual genre and `strict: true`, then
   `makesnes_playtest` with goal-specific controller sequences and native
   assertions. Use `makesnes_preview` to inspect the framebuffer.

Preflight shares the compiler's campaign/map validation and reports topology
and story warnings plus built-in asset and GameSpec music budgets. It neither
assembles a ROM nor reads external asset/music overrides, and cannot certify
hardware timings, collision feel, completion, or fun. All existing path and
request-size limits remain in effect.

New native engines and mechanics are development tasks. The server neither
executes uploaded scripts nor interprets fake genre names as new gameplay.
The catalog reports native runtime entry, map layout and PPU mode; unknown
genre names fail planning, building, validation and preview. See the
[native extension contract](../NATIVE-ENGINE-CONTRACT.md).

## Sandboxing & Bounds

- `resolve_in_root` canonicalizes and enforces every path stays inside `--root`.
- Rejects empty paths, NUL bytes, path traversals (`../`), and writes through symlinks.
- Caps JSON-RPC line length at `MAX_MCP_LINE_BYTES = 1 MiB` (returns `-32600`).
- Caps text reads at `4 MiB` and ROM reads at `8 MiB`.
