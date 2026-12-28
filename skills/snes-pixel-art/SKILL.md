---
name: snes-pixel-art
description: Author crisp 15-color 4bpp SNES sprites, 32x32 bosses, BG1/BG2 tilesheets, and HDMA BGR555 sky gradients for makeSNES.
---
# SNES Pixel Art (4bpp / 2bpp / BGR555)

- **BGR555**: Bit 15 must always be `0` (`0..=0x7FFF`). Use `src/palette.rs` OKLab extraction for saliency-aware 15-color 4bpp palettes (slot 0 = transparent).
- **OBJ Sheet**: 16×16 hardware sprites live on a **16-tile-wide grid** (`T`, `T+1`, `T+$10`, `T+$11`). 32×32 bosses occupy a 4×4 block composed of four 16×16 sprites (`$28`, `$2A`, `$48`, `$4A`).
- **BG2 Layers**: Store 64×32 tilemaps as two side-by-side 32×32 nametables: `((x >> 5) * 1024) + (y * 32) + (x & 31)`.
- **CLI Audit**: `cargo run -q -- art assets/player.png --strip-bg --frames 3 --preview preview.png`
