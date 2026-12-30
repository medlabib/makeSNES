# makeSNES Browser Player

Static WebAssembly SNES player deployed to GitHub Pages via [`.github/workflows/pages.yml`](../.github/workflows/pages.yml), powered by [`snes-rs`](https://github.com/harrowm/snes-rs) 0.2.0 (`MIT OR Apache-2.0`; see [`THIRD_PARTY_LICENSES.md`](THIRD_PARTY_LICENSES.md)).

## Features

- Direct ROM launching via `?rom=<url>`, file picker, drag-and-drop (`.sfc` / `.smc`), or one-click searchable cartridge library (`roms/manifest.json`).
- Native `256×224` pixel-art rendering (`image-rendering: pixelated`), fixed-timestep 60.0988 Hz pacing, and stereo WebAudio `AudioWorklet` playback (32 kHz SPC700 resampled to host rate).
- Full 12-button SNES controls: keyboard (`Arrows`/`WASD`, `Z`/`J`=B, `X`/`K`=A, `U`=Y, `I`=X, `Q`=L, `E`=R, `Shift`/`Space`=Select, `Enter`=Start, `P`=Pause), two independent Gamepad API ports, P2 numeric keypad, and two independent multi-touch SNES controllers. Player 2 can start native co-op on touchscreens; D-pad drags support diagonals.
- SHA-256 verification for hosted cartridges in secure contexts (`https:` or `localhost`), Download ROM, native-resolution PNG screenshot, Pause, Mute, Reset, volume, Scanlines toggle, and Fullscreen (in-page focus mode fallback when native fullscreen is unavailable). The emulation loop does not advance while the page is hidden. Iron Meridian also has native Start-button pause (independent of the browser Pause button), including either active co-op controller.

The player prioritizes the native framebuffer. Desktop places the cartridge library alongside the screen; smaller touch devices show controls immediately below the display. The library shows authentic emulator screenshots, searches game names/genres, and filters LoROM/HiROM without duplicating the default game list. Iron Meridian is preloaded when available, but audio/gameplay starts only on user activation.

## Showcase Gallery & Gemini Launcher

- [`showcase.html`](showcase.html): static companion gallery rendered from `roms/manifest.json` by `scripts/build_showcase_page.py`.
- [`gemini.html`](gemini.html): Gemini starter-prompt launcher supporting `?genre=`, `?q=`, and `?prompt=` query overrides.

## Local Preview

```bash
cargo build --locked --release
mkdir -p _site/roms _site/showcase
cp web/index.html web/showcase.html web/gemini.html web/favicon.svg web/snes-emulator.js web/snes-emulator_bg.wasm _site/
for screenshot in games/*/screenshot.png; do
  [ -f "$screenshot" ] && cp "$screenshot" "_site/showcase/$(basename "$(dirname "$screenshot")").png"
done
python3 scripts/build_showcases.py --output _site/roms
node scripts/test_browser_core.mjs _site
python3 scripts/build_showcase_page.py --site _site
python3 -m http.server 8000 --directory _site
# Open http://localhost:8000/ (or ?rom=roms/chrono_blade.sfc)
```

## Regression tests

After building the local site, run `node scripts/test_browser_core.mjs _site` to check each packaged ROM's manifest hash, video and audio using the exact production JavaScript/WASM pair. CI also runs `scripts/test_browser_ui.mjs` in Chromium (narrow mobile and wide desktop layouts, search and mapper filters, keyboard and dual touch gameplay input, independent gamepad ports, downloaded PNG capture, volume/fullscreen, direct links, pause/reset, invalid URLs/files and hash mismatch). Pages cartridge URLs are content-addressed by SHA-256 so a cached old ROM cannot conflict with a newly deployed manifest.

A black screen during initial SPC700/VRAM setup may be normal for a short time. The player shows a booting status until non-black video arrives. Reset restarts the cartridge; browser RAM is not a substitute for a physical battery-backed SRAM checkpoint.

## Rebuilding the WASM Core

The standalone `wasm-bindgen` wrapper lives in `web/emu/`:

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.131 --locked
cargo build --locked --manifest-path web/emu/Cargo.toml --target wasm32-unknown-unknown --release
wasm-bindgen --target web --no-typescript --out-dir web --out-name snes-emulator \
  web/emu/target/wasm32-unknown-unknown/release/makesnes_web_emu.wasm
```

Pages builds are labeled `build_only`; [`.github/workflows/release.yml`](../.github/workflows/release.yml) publishes separate campaign-verified collections. Neither establishes physical SNES/Super Famicom console compatibility.
