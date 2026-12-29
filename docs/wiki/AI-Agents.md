# AI Agents

makeSNES ships ready-to-use configs, instructions, and six domain skills for coding agents.

## Supported Agents

| Agent | Instructions | MCP / Extension Config |
| --- | --- | --- |
| Claude Code | [`CLAUDE.md`](../../CLAUDE.md) | [`.mcp.json`](../../.mcp.json), [`.claude-plugin/plugin.json`](../../.claude-plugin/plugin.json) |
| Codex CLI | [`AGENTS.md`](../../AGENTS.md) | [`.codex/config.toml`](../../.codex/config.toml), [`.mcp.json`](../../.mcp.json) |
| Grok | [`AGENTS.md`](../../AGENTS.md) | [`.grok/config.toml`](../../.grok/config.toml), [`.mcp.json`](../../.mcp.json) |
| Gemini CLI | [`GEMINI.md`](../../GEMINI.md) | [`.gemini/settings.json`](../../.gemini/settings.json), [`gemini-extension.json`](../../gemini-extension.json) |

Gemini web users can also use the [Gemini prompt launcher](https://medlabib.github.io/makeSNES/gemini.html) (`web/gemini.html`) to copy a tailored starter prompt or open Google AI Studio pre-filled.

## Installing the Gemini Extension

```bash
gemini extensions install https://github.com/medlabib/makeSNES
```

## Included SNES Skills (`skills/`)

- `snes-65816-physics` — FastROM `A=8, X/Y=16, DB=$80` contracts, `tax8`/`tay8`, coyote time, jump buffering, dash physics
- `snes-pixel-art` — 15-bit BGR555, OKLab extraction, 4bpp 15-color tiles, canonical 16-tile OBJ sheets, HDMA Ch 7 sky gradients
- `snes-spc700-music` — SPC700 RAM map, BRR encoding, 6+2 S-DSP voices, ADSR, stereo echo/FIR
- `snes-level-design` — 14-row ASCII/JSON grids, 16-entity caps, dungeon key/door reachability
- `snes-storytelling` — 95-glyph mixed-case `28×4` translucent BG3 dialog, 128 story flags, cutscenes, endings
- `snes-game-qa` — strict Mesen 2.1.1 smoke + full-campaign replay verification, scanline/cycle budgets

## Authoring a complete campaign

Start with the original, editable `games/chrono_blade` and `games/aether_crown` examples: stage rules and palettes, actual pickup gates and native enemy behaviors, conditional story beats, and controller-based regression scripts. Build your own stages rather than only reskinning a generic template. Use the [GameSpec reference](GameSpec-Reference.md) to author overrides, and the [CLI reference](CLI-Reference.md) to collect pacing and timing evidence. A ROM that boots is not necessarily a completable game.
