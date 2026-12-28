# makeSNES Wiki

makeSNES compiles a `GameSpec` JSON, 14-row levels, 4bpp pixel art, and SPC700 music into a native **16-bit Super Nintendo (SNES / Super Famicom)** `.sfc` cartridge ROM. The Rust CLI (`makesnes`) drafts specs, enforces hardware limits, and runs strict validation in headless **Mesen 2.1.1**. Physical console testing is separate.

## Pages

- [Getting Started](Getting-Started.md): install dependencies, build your first SNES ROM, and package reproducible showcases
- [CLI Reference](CLI-Reference.md): all 9 subcommands (`plan`, `build`, `validate`, `preview`, `flash`, `art`, `story`, `level`, `mcp`)
- [GameSpec Reference](GameSpec-Reference.md): JSON schemas, video/audio options, rules, mechanics, stage overrides, story, and music
- [Level Format](Level-Format.md): 14-row ASCII `.txt` and `.json` formats and linting for `platformer` and `action-rpg`
- [Pixel-Art Pipeline](Pixel-Art-Pipeline.md): 15-bit BGR555, OKLab quantization, 4bpp tiles, HDMA sky gradients, `makesnes art`, and PNG overrides
- [Engine Architecture](Engine-Architecture.md): 65C816 memory maps, LoROM/HiROM banking, VRAM layout, and SPC700 RAM layout
- [Hardware and Flash Carts](Hardware-and-Flash-Carts.md): FXPAK Pro, Super EverDrive, RetroStage, CRT safety, and emulator vs. console evidence
- [MCP Server](MCP-Server.md): sandboxed JSON-RPC 2.0 stdio server (`makesnes mcp`) and registry metadata
- [AI Agents](AI-Agents.md): setup for Claude, Codex, Grok, Gemini, plugin manifests, and 6 SNES skills
- [Genre and Story Roadmap](Genre-and-Story-Roadmap.md): completed Phase 1 milestones and P4–P7 roadmap

## Showcase Games

- [Chrono Blade](../../games/chrono_blade/spec.json): 3-stage LoROM `$30` platformer with twilight HDMA sky, parallax clouds/mountains, air-dash, Sentinel boss, and 6-channel SPC700 OST with stereo echo ([validation report](../../games/chrono_blade/validation_report.md))
- [Aether Crown](../../games/aether_crown/spec.json): 3-realm LoROM `$30` action-RPG with mixed-case 28×4 dialog, story flags, keys/doors/chests, sword + magic bolt + dash, and Sovereign boss ([validation report](../../games/aether_crown/validation_report.md))

Play both games in the [browser WASM player](https://medlabib.github.io/makeSNES/) or browse the [showcase gallery](https://medlabib.github.io/makeSNES/showcase.html).
