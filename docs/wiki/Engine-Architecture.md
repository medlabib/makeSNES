# Engine Architecture

## Memory & Bank Layout

- **LoROM (`$30`, 256 KB)** and **HiROM (`$31`, 512 KB)** share the same 65C816 bank `$80` engine convention (`A=8, X/Y=16, DB=$80`).
  - `ROM0` (`$80:8000–$80:FFFF`): `CODE`, `RODATA`, `STORY`, `HEADER` (`$80FFC0`), `VECTORS` (`$80FFE4`).
  - `CHR1` (`$81:8000` / `$C1:0000`): 4bpp `BG1` (16 KB), 4bpp `BG2` (8 KB), `BG2` 64×32 split-nametable map (4 KB), 2bpp `BG3` font/HUD (4 KB).
  - `CHR2` (`$82:8000` / `$C2:0000`): 4bpp `OBJ` 16-tile-wide sheet (16 KB), 512-byte CGRAM, HDMA Ch 7 sky table, `MT_TILES`.
  - `SPC` (`$83:8000` / `$C3:0000`): Chunked SPC700 image (driver code, BRR dir, song tables, BRR samples).
  - `LEVELS` (`$84:8000` / `$C4:0000`): Stage grids, entity lists, pointers, music cues.

## VRAM Layout (64 KB = 32,768 words)

| Word Range | Bytes | Purpose | Register |
| --- | --- | --- | --- |
| `$0000–$1FFF` | 16 KB | BG1 4bpp CHR (512 tiles) | `BG12NBA = $20` |
| `$2000–$2FFF` | 8 KB | BG2 4bpp parallax/floor CHR | `BG12NBA = $20` |
| `$3000–$37FF` | 4 KB | BG3 2bpp 95-glyph font & HUD | `BG34NBA = $03` |
| `$3800–$3BFF` | 2 KB | BG3 32×32 tilemap | `BG3SC = $38` |
| `$4000–$4FFF` | 8 KB | BG1 64×32 split tilemap | `BG1SC = $41` |
| `$5000–$57FF` | 4 KB | BG2 64×32 split tilemap | `BG2SC = $51` |
| `$6000–$7FFF` | 16 KB | OBJ 4bpp 16-tile-wide sheet | `OBSEL = $03` |

## SPC700 RAM Layout

| Address | Purpose |
| --- | --- |
| `$0010–$002F` | Driver DP state (`$0010` heartbeat, `$0013` KON count, `$0014` SFX count) |
| `$0100–$01FF` | SPC700 stack |
| `$0200–$04FF` | Driver executable code (~588 bytes) |
| `$0500–$05FF` | BRR sample directory (`DIR = $05`) |
| `$0600–$0CFF` | Pitch/volume/ADSR tables & 3×6×64 song data |
| `$2000–$7FFF` | Packed BRR waveforms & SFX |
| `$E000–$EFFF` | 4 KB stereo Echo ring buffer (`ESA = $E0`, `EDL = 2`) |
