<div align="center">

<img src="docs/assets/logo.png" alt="makeSNES logo" width="640" />

### Deterministic 16-bit SNES compiler, SPC700 audio driver & Mesen 2.1.1 validator for AI agents

[![CI](https://github.com/medlabib/makeSNES/actions/workflows/ci.yml/badge.svg)](https://github.com/medlabib/makeSNES/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-purple.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/Rust-2021-orange.svg)](Cargo.toml)
[![Coverage](https://img.shields.io/badge/Rust%20Coverage-100%25%20lines%20%26%20fns-brightgreen.svg)](.github/workflows/ci.yml)
[![Mappers](https://img.shields.io/badge/Mappers-LoROM%20%2430%20%7C%20HiROM%20%2431-blue.svg)](docs/HARDWARE.md)
[![Play in Browser](https://img.shields.io/badge/Play%20in%20Browser-WASM-3dff9a?labelColor=0b0c12)](https://medlabib.github.io/makeSNES/)

<p>
  <a href="https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%2016-bit%20SNES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeSNES%20%28Rust%20CLI%3A%20makesnes%2C%20sandboxed%20MCP%20server%2C%2065C816%20FastROM%20engines%20discovered%20with%20makesnes_capabilities%2C%20and%20pure-Rust%20SPC700%2FBRR%20audio%20with%20stereo%20echo%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%2014-row%20ASCII%20levels%2C%20music.json%2C%20and%204bpp%20sprite%20assets.%20Both%20LoROM%20%28%2430%29%20and%20HiROM%20%28%2431%29%20with%208%20KB%20battery%20SRAM%20are%20supported%2C%20playable%20directly%20in%20https%3A%2F%2Fmedlabib.github.io%2FmakeSNES%2F.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Claude-D97757?style=for-the-badge&logo=claude&logoColor=white" alt="Try it on Claude" />
  </a>
  <a href="https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%2016-bit%20SNES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeSNES%20%28Rust%20CLI%3A%20makesnes%2C%20sandboxed%20MCP%20server%2C%2065C816%20FastROM%20engines%20discovered%20with%20makesnes_capabilities%2C%20and%20pure-Rust%20SPC700%2FBRR%20audio%20with%20stereo%20echo%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%2014-row%20ASCII%20levels%2C%20music.json%2C%20and%204bpp%20sprite%20assets.%20Both%20LoROM%20%28%2430%29%20and%20HiROM%20%28%2431%29%20with%208%20KB%20battery%20SRAM%20are%20supported%2C%20playable%20directly%20in%20https%3A%2F%2Fmedlabib.github.io%2FmakeSNES%2F.">
    <img src="docs/assets/badge-codex.svg" alt="Try it on Codex" />
  </a>
  <a href="https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%2016-bit%20SNES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeSNES%20%28Rust%20CLI%3A%20makesnes%2C%20sandboxed%20MCP%20server%2C%2065C816%20FastROM%20engines%20discovered%20with%20makesnes_capabilities%2C%20and%20pure-Rust%20SPC700%2FBRR%20audio%20with%20stereo%20echo%29.%20Ask%20me%20for%20a%20genre%2C%20theme%2C%20and%20hero%20idea%2C%20then%20generate%20the%20GameSpec%20JSON%2C%2014-row%20ASCII%20levels%2C%20music.json%2C%20and%204bpp%20sprite%20assets.%20Both%20LoROM%20%28%2430%29%20and%20HiROM%20%28%2431%29%20with%208%20KB%20battery%20SRAM%20are%20supported%2C%20playable%20directly%20in%20https%3A%2F%2Fmedlabib.github.io%2FmakeSNES%2F.">
    <img src="https://img.shields.io/badge/Try%20it%20on-Grok-000000?style=for-the-badge&logo=x&logoColor=white" alt="Try it on Grok" />
  </a>
  <a href="https://medlabib.github.io/makeSNES/gemini.html">
    <img src="https://img.shields.io/badge/Try%20it%20on-Gemini-4285F4?style=for-the-badge&logo=googlegemini&logoColor=white" alt="Try it on Gemini" />
  </a>
</p>

[Play Online](https://medlabib.github.io/makeSNES/) · [Showcase](https://medlabib.github.io/makeSNES/showcase.html) · [Releases](https://github.com/medlabib/makeSNES/releases/latest) · [Wiki](docs/wiki/Home.md) · [Getting Started](docs/wiki/Getting-Started.md) · [AI Agents](docs/wiki/AI-Agents.md) · [CLI Reference](docs/wiki/CLI-Reference.md) · [Pixel-Art Pipeline](docs/wiki/Pixel-Art-Pipeline.md) · [Hardware Guide](docs/HARDWARE.md) · [Contributing](CONTRIBUTING.md)

</div>

---

makeSNES is the 16-bit sister project to [`medlabib/makeNES`](https://github.com/medlabib/makeNES) — keeping the same deterministic compiler, hardware-accurate validation, sandboxed MCP server, agent-skill workflow, and 100.00% Rust coverage gate while targeting **Super Nintendo (SNES / Super Famicom)** hardware.

The agent drafts a `GameSpec` JSON, authors 14-row levels, prepares 4bpp pixel art, and composes 6-channel SPC700 music. The Rust CLI (`makesnes`) compiles those inputs into a headerless **65C816 FastROM** `.sfc` cartridge with valid checksum/complement, embedded pure-Rust SPC700/BRR audio, and S-PPU Mode 1 + HDMA Ch 7 rendering — byte-identical on every build.

## NES and SNES hardware compared

| Capability | makeNES (8-bit NES) | makeSNES (16-bit SNES) |
| --- | --- | --- |
| CPU | 6502 @ 1.79 MHz | **65C816 FastROM @ 3.58 MHz** |
| Cartridge mappers | NROM, UxROM, UNROM 512, MMC3 | **LoROM (`$30`, 256 KB) & HiROM (`$31`, 512 KB) + 8 KB battery SRAM (25-byte CRC-16 `"S2"` checkpoints)** |
| Colors / palettes | 54 master colors, 4 BG + 4 SPR (3 colors) | **32,768 BGR555 colors, 8 BG + 8 OBJ (15 colors per 4bpp slot)** |
| Layers & raster FX | 1 BG plane + scroll | **S-PPU Mode 1 (BG1/BG2/BG3 + color math + mosaic) & Mode 7 (128×128 affine road + HDMA perspective/horizon split) + HDMA Ch 7 sky gradients** |
| Audio | 2A03 (5 ch) + DMC | **Pure-Rust Sony SPC700 assembler + BRR sample encoder + 6 music voices + 2 SFX voices + 4 KB stereo echo/FIR reverb** |
| Font & dialog | 43-glyph uppercase `26×3` | **95-glyph mixed-case shaded 2bpp `28×4` translucent dialog box + 128 story flags** |
| Controllers | 8 buttons × 2 | **Full 12 buttons (`A,B,X,Y,L,R,Select,Start,D-pad`) × 2** |
| Sprite limits | 64 total, 8/scanline | **128 total (16×16 & 32×32 bosses), 32 sprites & 34 tiles/scanline** |

## Use With Your Coding Agent

| Agent | Launcher | Instructions | Config | Quick Setup |
| --- | --- | --- | --- | --- |
| Claude | [Try it on Claude](https://claude.ai/new?q=Help%20me%20design%20and%20build%20a%20playable%2016-bit%20SNES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeSNES.) | [`CLAUDE.md`](CLAUDE.md) | [`.mcp.json`](.mcp.json), [`.claude-plugin/plugin.json`](.claude-plugin/plugin.json) | `claude` (reads `CLAUDE.md` & `.mcp.json`) |
| Codex | [Try it on Codex](https://chatgpt.com/?q=Help%20me%20design%20and%20build%20a%20playable%2016-bit%20SNES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeSNES.) | [`AGENTS.md`](AGENTS.md) | [`.codex/config.toml`](.codex/config.toml), [`.mcp.json`](.mcp.json) | `codex` (reads `AGENTS.md` & MCP config) |
| Grok | [Try it on Grok](https://grok.com/?q=Help%20me%20design%20and%20build%20a%20playable%2016-bit%20SNES%20game%20using%20https%3A%2F%2Fgithub.com%2Fmedlabib%2FmakeSNES.) | [`AGENTS.md`](AGENTS.md) | [`.grok/config.toml`](.grok/config.toml), [`.mcp.json`](.mcp.json) | `grok` (reads `AGENTS.md` & MCP config) |
| Gemini | [Try it on Gemini](https://medlabib.github.io/makeSNES/gemini.html) | [`GEMINI.md`](GEMINI.md) | [`.gemini/settings.json`](.gemini/settings.json), [`gemini-extension.json`](gemini-extension.json) | `gemini extensions install https://github.com/medlabib/makeSNES` |

```text
Help me design and build a playable 16-bit SNES game using https://github.com/medlabib/makeSNES (Rust CLI: makesnes, sandboxed MCP server, 65C816 FastROM engines discovered with makesnes_capabilities, and pure-Rust SPC700/BRR audio with stereo echo). Ask me for a genre, theme, and hero idea, then generate the GameSpec JSON, 14-row ASCII levels, music.json, and 4bpp sprite assets. Both LoROM ($30) and HiROM ($31) with 8 KB battery SRAM are supported, playable directly in https://medlabib.github.io/makeSNES/.
```

## Quick Start

```bash
./scripts/setup.sh

# Draft a starter GameSpec
cargo run -q -- plan --idea "emerald knight platformer" --seed 7 -o game.json

# Build + strictly validate in headless Mesen 2.1.1 + capture live screenshot
cargo run -q -- build --spec game.json -o out.sfc \
  --validate --strict --screenshot out.png --report report.md

# Build a HiROM 512 KB Action-RPG
cargo run -q -- build --idea "aether crown dungeon rpg" --mapper hirom -o rpg.sfc \
  --validate --strict --screenshot rpg.png --report rpg_report.md

# Export the exact generated dungeon maps and native campaign rules for editing
cargo run -q -- campaign --idea "emerald relic dungeon RPG" --seed 77 \
  --spec-out quest.json --levels-out quest-levels.json
cargo run -q -- build --spec quest.json --levels quest-levels.json -o quest.sfc

# Compare candidate quest or racing seeds using real controller inputs in Mesen
cargo run -q -- sweep --idea "emerald relic dungeon RPG" --seeds 3 --frames 1800 -o sweep.json
cargo run -q -- sweep --idea "twilight Mode 7 time trial" --seeds 3 -o race-sweep.json

# Audit a 4bpp sprite PNG
cargo run -q -- art examples/knight_sprite.png --audit-only

# Capture an animated gameplay GIF
cargo run -q -- preview out.sfc -o preview.gif --format gif --frames 12

# Flash-cart hardware guide
cargo run -q -- flash out.sfc --target fxpak_pro

# Start the sandboxed MCP server (12 tools)
cargo run -q -- mcp --root .
```

The sweep is an opt-in authoring check for generated progression RPGs and
Mode 7 racers. It reports sampled exploration and ranks quest seeds by damage, stalls and
pace, and race seeds by road contact, boosts, clock margin and stalls. Winning
controller recordings are independently replayed. Its JSON includes each ROM hash, observed
stage metrics, a reusable replay and any rejection reason. A failed pilot run is
not proof that a human cannot beat the game; the score is a diagnostic, not a
measure of fun. See [Gameplay QA](docs/wiki/GameSpec-Reference.md#gameplay-qa-and-seed-selection).

## Author original games with MCP

Agents can call `makesnes_capabilities` to discover ten native engines and six
schemas, including runtime entry, map format, PPU mode and limits. The keyword
planner provides a starting GameSpec. Agents can then write their own objectives,
stage rules and maps and use `makesnes_check` for compiler-aligned static
preflight. `makesnes_build` accepts those maps directly as inline ASCII or
JSON (`level_data`), as well as existing sandboxed file paths.

A preflight pass does not establish playability: build the cartridge, validate
it strictly, and record native controller replays. Completely new mechanics
still require native engine development, not invented metadata or browser-only
simulation. Select a native engine explicitly using `plan --genre` or
`makesnes_plan.genre`, and follow the [native extension contract](docs/NATIVE-ENGINE-CONTRACT.md)
when adding actual 65C816 gameplay. See the [agent authoring workflow](docs/wiki/AI-Agents.md) and
[MCP tool reference](docs/wiki/MCP-Server.md).

## Showcase Games

Ten original games are available in both LoROM and HiROM. The new examples are
[Starwell Travelers](https://medlabib.github.io/makeSNES/?rom=roms/starwell.sfc)
(turn-based JRPG), [Ember Watch](https://medlabib.github.io/makeSNES/?rom=roms/ember_watch.sfc)
(grid tactics), [Copper Ring](https://medlabib.github.io/makeSNES/?rom=roms/copper_ring.sfc)
(CPU fighting), [Harbor Belt](https://medlabib.github.io/makeSNES/?rom=roms/harbor_belt.sfc)
(scrolling brawler) and [Star Goals](https://medlabib.github.io/makeSNES/?rom=roms/star_goals.sfc)
(goalkeeper time attack). Each has a repeatable native controller replay and
mapper-specific ROMs. See [the acceptance record](docs/P33-P35-VERIFICATION.md).

Play the current cartridges (including HiROM variants) in the [browser WASM player](https://medlabib.github.io/makeSNES/), browse the [showcase gallery](https://medlabib.github.io/makeSNES/showcase.html), or download verified releases with SHA-256 checksums from [GitHub Releases](https://github.com/medlabib/makeSNES/releases/latest). The retro player keeps the screen, D-pad, face buttons and console controls within one viewport; on smaller screens, Games opens the cartridge drawer and Options opens settings without advancing gameplay. Toggle Pads for a larger screen or 2P for a second on-screen controller. Pages builds are labeled `build_only`; [Release CI](.github/workflows/release.yml) builds every cartridge twice and checks full controller campaigns in Mesen 2.1.1.

<table>
  <tr>
    <td align="center" width="50%">
      <img src="games/chrono_blade/preview.gif" alt="Chrono Blade animated preview" width="256" />
      <br />
      <strong>Chrono Blade</strong> (<a href="https://medlabib.github.io/makeSNES/?rom=roms/chrono_blade.sfc">play</a> · <a href="games/chrono_blade/validation_report.md">report</a>)
      <br />
      <sub><code>platformer</code> · LoROM <code>$30</code> &amp; HiROM <code>$31</code> + SRAM · 3 parallax stages, twilight HDMA sky, air-dash, Sentinel boss, 6-ch SPC700 OST + echo</sub>
    </td>
    <td align="center" width="50%">
      <img src="games/aether_crown/preview.gif" alt="Aether Crown animated preview" width="256" />
      <br />
      <strong>Aether Crown</strong> (<a href="https://medlabib.github.io/makeSNES/?rom=roms/aether_crown.sfc">play</a> · <a href="games/aether_crown/validation_report.md">report</a>)
      <br />
      <sub><code>action-rpg</code> · LoROM <code>$30</code> &amp; HiROM <code>$31</code> + SRAM · 3 realms, mixed-case 28×4 NPC dialog, story flags, relics/switches/keys/doors/chests, sword + magic bolt + dash, Sovereign boss</sub>
    </td>
  </tr>
  <tr>
    <td align="center" width="50%">
      <img src="games/orbit_lantern/preview.gif" alt="Orbit Lantern animated preview" width="256" />
      <br />
      <strong>Orbit Lantern</strong> (<a href="https://medlabib.github.io/makeSNES/?rom=roms/orbit_lantern.sfc">play</a> · <a href="games/orbit_lantern/validation_report.md">report</a> · <a href="games/orbit_lantern/">source</a>)
      <br />
      <sub><code>shmup</code> · LoROM <code>$30</code> &amp; HiROM <code>$31</code> + SRAM · 2 auto-scrolling stages, 4-direction flight, skimmers, gun turrets, crystal rescue, three-phase guardian duel</sub>
    </td>
    <td align="center" width="50%">
      <img src="games/dawn_relay/preview.gif" alt="Dawn Relay animated preview" width="256" />
      <br />
      <strong>Dawn Relay</strong> (<a href="https://medlabib.github.io/makeSNES/?rom=roms/dawn_relay.sfc">play</a> · <a href="games/dawn_relay/validation_report.md">report</a> · <a href="games/dawn_relay/">source</a>)
      <br />
      <sub><code>mode7-racer</code> · LoROM <code>$30</code> &amp; HiROM <code>$31</code> + SRAM · 2 Mode 7 affine courses, HDMA perspective &amp; horizon split, boost strips, off-road slowdown, leg clocks</sub>
    </td>
  </tr>
</table>

### Iron Meridian — eight-zone arcade co-op

[Play in the browser](https://medlabib.github.io/makeSNES/?rom=roms/iron_meridian.sfc) ·
[HiROM variant](https://medlabib.github.io/makeSNES/?rom=roms/iron_meridian_hirom.sfc) ·
[Source and controls](games/iron_meridian/)

An original vertical run-and-gun: 72 screen-lengths across eight zones, 36 relay cores, three guardian encounters,
Pulse/Twin/Lance weapons plus a relay-unlocked heavy Flux bolt, and simultaneous two-player local co-op. Press
Start on P2 to deploy together (two gamepads, P1 keyboard + numeric keypad, or two browser touch controllers). Select at the title toggles Veteran difficulty; mobile interceptors join the later zones in Veteran. Hold L/R to strafe without changing aim.
The visual assets and six-channel SPC score are generated by the native toolchain.

### Campaign Replays

| Campaign replay | What it checks |
| --- | --- |
| Iron Meridian: [Standard solo](games/iron_meridian/campaign.json) / [co-op](games/iron_meridian/coop.json) · [Veteran solo](games/iron_meridian/veteran.json) / [co-op](games/iron_meridian/veteran_coop.json) | All eight extended zones, relay objectives, guardian battles and extraction, independent two-player controls on both mappers |
| [Dawn Relay](games/dawn_relay/campaign.json) | Mode 7 PPU, real steering/throttle, boost, timer, two themed legs and final victory |
| [Chrono Blade](games/chrono_blade/campaign.json) | 3 parallax stages, collection gates, stage-specific enemies/health/themes, telegraphed turret attacks, two-phase Sentinel boss defeat, victory ending (`ST_WIN`), 0 lag, SPC700 audio proof |
| [Orbit Lantern](games/orbit_lantern/campaign.json) | Automatic scrolling, four-direction flight, crystal quota, enemy shots, three-phase final-arena boss and victory |
| [Aether Crown](games/aether_crown/campaign.json) | 3 multi-room realms, shard gates, wall-aware guards with dodgeable windups and interruptible attacks, conditional NPC/story flags, two-phase Sovereign boss defeat, victory ending (`ST_WIN`), 0 lag, SPC700 audio proof |

## What Validation Means

- **Zero Clippy warnings**: `cargo clippy --locked --all-targets -- -D warnings`.
- **100.00% Rust coverage**: line & function coverage across `src/` gated by `llvm-cov` in [CI](.github/workflows/ci.yml).
- **Deterministic SHA-256**: identical inputs produce byte-identical headerless `.sfc` ROMs with valid internal checksum + complement (`checksum ^ comp == $FFFF`).
- **Live Mesen 2.1.1 `--strict` checks**: proves boot (`main_loop`), Mode 1 (`bgMode=1`) or Mode 7 (`bgMode=7`) depending on genre, HDMA Ch 7 active, **SPC700 audio** (`spc_heartbeat > 0` and `spc_kon_count > 0` in `spcRam`), 12-button controls (Port 1 + Port 2), `lag_total == 0`, `<= 32` sprites / `<= 34` tiles per scanline, NTSC logic/NMI master-cycle budgets across rendered campaign updates (intentional forced-blank uploads reported separately), stage pacing bounds, and full campaign replays reaching `ST_WIN`.
- **Hardware distinction**: emulator validation does not prove real SNES/Super Famicom console or flash-cart compatibility; record physical console tests using [`docs/hardware-run-template.json`](docs/hardware-run-template.json) and see [`docs/HARDWARE.md`](docs/HARDWARE.md).

## Roadmap

The project supports `platformer`, `action-rpg`, `shmup`, `mode7-racer`, `run-and-gun`, and the new native vertical slices `jrpg`, `tactics`, `fighting`, `beat-em-up`, and `sports` on LoROM/HiROM. See [run-and-gun](docs/RUN-AND-GUN.md), [JRPG](docs/JRPG.md), [tactics](docs/TACTICS.md), and [arcade](docs/ARCADE.md) for each genre's native limits and controls. The last five are verified native vertical slices, not unlimited game generators. All 20 showcase cartridges passed strict release CI, while the browser manifest remains `build_only` because Pages itself does not perform strict release verification. See [P33–P35 acceptance evidence](docs/P33-P35-VERIFICATION.md). [Roadmap](docs/ROADMAP.md).

## License

MIT © 2026 [medlabib](https://github.com/medlabib). Browser player powered by [`snes-rs`](https://github.com/harrowm/snes-rs) 0.2.0 (`MIT OR Apache-2.0`; see [`web/THIRD_PARTY_LICENSES.md`](web/THIRD_PARTY_LICENSES.md)).
