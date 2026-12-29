# MCP Server

`makesnes mcp --root <DIR>` runs a sandboxed JSON-RPC 2.0 stdio server (MCP protocol `2025-11-25`) implemented in [`src/mcp.rs`](../../src/mcp.rs).

Registry metadata lives in [`server.json`](../../server.json) (`io.github.medlabib/makesnes`) and [`glama.json`](../../glama.json).

## Tools (10)

| Tool | Required Args | Description |
| --- | --- | --- |
| `makesnes_plan` | `idea` | Draft a deterministic SNES `GameSpec` JSON (optional `seed`) |
| `makesnes_build` | `output` | Compile a `spec` or `idea` (plus optional `assets`, `levels`, `music`) into `.sfc` + `.dbg` |
| `makesnes_validate` | `rom` | Run static, CRT, and headless Mesen 2.1.1 validation (`genre`, `strict`) |
| `makesnes_preview` | `rom`, `output` | Capture PNG or GIF preview via Mesen 2.1.1 (`format`, `genre`, `frames`) |
| `makesnes_story` | `spec` or `wrap` | Lint story graph or emit `28×4` word-wrapped dialog bytes |
| `makesnes_level` | `genre` or `spec` | Generate deterministic 14-row ASCII campaign levels (`levels`, `screens`, `seed`) |
| `makesnes_audit` | `spec` | Audit VRAM tile budgets, SPC700 BRR/song sizes, and story graph issues |
| `makesnes_inspect` | `rom` | Inspect SNES header, checksum, mapper, SHA-256, and symbol counts |
| `makesnes_playtest` | `rom`, `replay` | Run a targeted controller replay with assertions in headless Mesen 2.1.1 |
| `makesnes_sweep` | `spec` | Rank 1–8 generated progression-RPG or Mode 7 racing seeds with independent native controller replay verification (`seeds`, `frames`) |

## Sandboxing & Bounds

- `resolve_in_root` canonicalizes and enforces every path stays inside `--root`.
- Rejects empty paths, NUL bytes, path traversals (`../`), and writes through symlinks.
- Caps JSON-RPC line length at `MAX_MCP_LINE_BYTES = 1 MiB` (returns `-32600`).
- Caps text reads at `4 MiB` and ROM reads at `8 MiB`.
