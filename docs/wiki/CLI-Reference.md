# CLI Reference

The `makesnes` binary exposes nine subcommands parsed by `clap` ([`src/cli.rs`](../../src/cli.rs)).

## `plan`

Draft a deterministic `GameSpec` JSON from a short natural-language idea using an FNV-1a seed.

```bash
makesnes plan --idea <TEXT> [--seed <U64>] [-o|--output <PATH>]
```

## `build`

Compile a headerless `.sfc` ROM and sibling `.dbg` symbol map from `--idea` or `--spec`.

```bash
makesnes build (--idea <TEXT> | --spec <PATH>) \
  [--assets <FILE_OR_DIR>] [--levels <PATH>] [--music <PATH>] [--replay <PATH>] \
  [-o|--output <PATH>] [--dbg <PATH>] [--genre <GENRE>] [--mapper <lorom|hirom>] \
  [--seed <U64>] [--source <DIR>] [--validate] [--strict] \
  [--screenshot <PATH>] [--report <PATH>] [--commit <SHA>]
```

- `--output` defaults to `out.sfc`.
- `--levels` accepts ASCII `.txt` or `.json` level files.
- `--source <DIR>` writes generated `game.s`, `.inc` files, and `linker.cfg` for inspection.
- `--validate` runs static, CRT, and Mesen 2.1.1 checks (warns if Mesen is missing); `--strict` fails any warning or missing runtime check.

## `validate`

Run static header/checksum/vector/CRT checks and (when Mesen 2.1.1 is installed) live runtime verification on an existing `.sfc` ROM.

```bash
makesnes validate <ROM> [--dbg <PATH>] [--genre <native-genre>] \
  [--strict] [--replay <PATH>] [--screenshot <PATH>] [--report <PATH>] [--commit <SHA>]
```

## `preview`

Capture a PNG screenshot or animated GIF via headless Mesen 2.1.1.

```bash
makesnes preview <ROM> -o|--output <PATH> \
  [--format <png|gif>] [--genre <native-genre>] \
  [--replay <PATH>] [--frames <1..24>]
```

## `flash`

Print flash-cart deployment instructions and header/size checks (`fxpak_pro`, `super_everdrive`, `retrostage`).

```bash
makesnes flash <ROM> [--target <fxpak_pro|super_everdrive|retrostage>] [--json]
```

## `art`

Audit a sprite PNG against SNES 4bpp 15-color and frame limits, and optionally render an upscaled quantized preview PNG.

```bash
makesnes art <INPUT.png> [--frames <N>] [--strip-bg] [--dither] \
  [--preview <OUT.png>] [--scale <N>] [--audit-only]
```

## `story`

Lint a `GameSpec` story graph or test `28×4` BG3 dialog word-wrapping.

```bash
makesnes story (--spec <PATH> | --wrap <TEXT>)
```

## `level`

Generate deterministic 14-row SNES ASCII campaign levels separated by `---`.

```bash
makesnes level [--genre <native-genre>] [--levels <1..16>] \
  [--screens <2..8>] [--seed <U64>] [-o|--output <PATH>]
```

## `mcp`

Start the sandboxed JSON-RPC 2.0 stdio MCP server rooted at `--root`.

```bash
makesnes mcp [--root <DIR>]
```

### Stage pacing evidence

Replay metrics include 32 one-based `stage_updates` slots (zero means no
completed non-dialogue update measured). For example
`{"metric":"stage_2_updates","min":90,"max":300}` checks a measured stage pacing
window. Unknown metrics and absent stage evidence fail assertions rather than
passing as zero. Per-frame samples include the stage pickup counter, goal,
theme index, selected cutscene index and ordinary enemy health configuration.
Pacing is measured from native debug execution labels, not elapsed wall time.


Strict campaign validation additionally fails if instrumented main-loop work on
rendered frames exceeds 305,000 master clocks, or NMI work plus a conservative
128-clock interrupt-entry/return allowance exceeds 51,832. Intentional
forced-blank upload frames are counted separately and remain visible in the
report; the raw gameplay peak and lag counter are retained. Replay assertions
can target `max_rendered_logic_cycles`, `rendered_updates`, and
`forced_blank_updates`. Timing requires the matching generated debug file.
This is emulator timing evidence, not verification on physical hardware.

Use `makesnes_capabilities` (MCP) or `makesnes plan --idea ... --genre ...` to discover and select the native profiles; see [GameSpec Reference](GameSpec-Reference.md).
