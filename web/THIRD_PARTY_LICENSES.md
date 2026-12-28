# Third-Party Licenses (`web/`)

The prebuilt WebAssembly bundle (`web/snes-emulator.js` and `web/snes-emulator_bg.wasm`) is compiled from `web/emu/` and includes the following open-source libraries:

- **`snes-rs` 0.2.0** (plus workspace crates `spc700-dsp`, `superfx-gsu`, `sa1-chip`, and `m65c816`)
  - Upstream: https://github.com/harrowm/snes-rs
  - License: `MIT OR Apache-2.0`
- **`wasm-bindgen` 0.2.131**
  - Upstream: https://github.com/rustwasm/wasm-bindgen
  - License: `MIT OR Apache-2.0`

No proprietary Nintendo firmware, IPL ROM dump, or commercial game data is bundled in `web/`.
