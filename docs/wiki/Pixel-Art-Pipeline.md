# Pixel-Art Pipeline

makeSNES targets **S-PPU Mode 1** with **32,768 15-bit BGR555 colors** (bit 15 always cleared).

## Layers & Budgets

- **BG1 (4bpp, 15 colors + transparent)**: playfield metatiles (`16×16`), up to **512** deduplicated `8×8` tiles with H/V-flip deduplication (`TileSet4bpp`).
- **BG2 (4bpp, 15 colors + transparent)**: seamless `64×32` split-nametable parallax mountains/clouds (`platformer`) or soft organic ground floor (`action-rpg`).
- **BG3 (2bpp, high priority)**: 95-glyph mixed-case shaded bitmap font, 16 HUD/border icons, and translucent color-math `28×4` dialog box.
- **OBJ (4bpp, canonical 16-tile-wide sheet)**: `16×16` actors (`T, T+1, T+$10, T+$11`) and `32×32` bosses, capped at **128** OAM slots total and **32 sprites / 34 tiles per scanline**.
- **HDMA Channel 7**: per-scanline BGR555 sky gradients driven by theme stops.

## Auditing & Quantizing PNGs

```bash
# Audit only (zero warnings for <=15 RGB555 colors)
cargo run -- art examples/knight_sprite.png --audit-only

# Strip chroma background, quantize with Bayer 4x4 dithering, and save 6x preview
cargo run -- art raw_strip.png --frames 3 --strip-bg --dither --preview preview_6x.png --scale 6
```

OKLab perceptual palette extraction (`src/palette.rs`) selects up to 15 colors balancing frequency and diversity, sorting by luminance.

## Asset Override Directory (`--assets`)

Pass a single PNG (overrides `player` + OBJ palette slot 0) or a directory containing any subset of:
- `player.png` (up to 3 frames, 16×16 normalized)
- `enemy.png` (up to 3 frames)
- `flyer.png` (up to 3 frames)
- `item.png` (1 frame)
- `boss.png` (32×32 normalized)
- `tiles.png` (16px-wide metatile columns up to `MT_COUNT = 21`)

All PNGs are bounded to `1..=2048` px per axis (`MAX_PNG_DIM = 2048`).
