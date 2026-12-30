# Engine Architecture

## Native engine catalog (P32)

[`src/engine.rs`](../../src/engine.rs) is the native compiler's registration
contract, including embedded runtime source, map layout, PPU mode, stage and
screen limits. The five supported engines use explicit map and verification
profiles; the shmup shares the platformer assembler entry with its own
compile-time flag. See [native engine extension contract](../NATIVE-ENGINE-CONTRACT.md)
for the steps and acceptance checks for a new native genre.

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

## Mode 7 VRAM & HDMA Layout (`mode7-racer`)

| Resource | Address / Channel | Purpose |
| --- | --- | --- |
| Interleaved map & pixels | `$0000–$3FFF` | 128×128 Mode 7 tilemap (low bytes) + 8bpp road/shoulder tiles 0–7 (high bytes; tile `0` mirrors tile `1` grass for `M7SEL = $C0` horizon fill) |
| OBJ & 95-glyph 4bpp font | `$4000–$7FFF` | 16×16 car sprite + 8×8 HUD/story font at tiles `128..223` (`OBSEL = $02`, 224 OBJ tiles total) |
| Horizon layer split | HDMA Ch 4 -> `TM` (`$212C`) | OBJ over sky (`$10`) for lines `0..55`, BG1 + OBJ (`$11`) below horizon |
| Perspective scale | HDMA Ch 5/6 -> `M7A`/`M7D` | Mode-2 direct reciprocal scale `max(128, 32768 / (y - 32))`, activated strictly in VBlank NMI |
| Sky gradient | HDMA Ch 7 -> `CGADD`/`CGDATA` | Per-scanline BGR555 sky stops (reloaded per stage theme during forced blank) |

## Battery SRAM Layout (25 bytes at `$70:0000` LoROM / `$20:6000` HiROM)

| Offset | Size | Field |
| --- | --- | --- |
| `+0..+1` | 2 B | Magic `"S2"` (`$53`, `$32`; committed last; legacy 6-byte `"SN"` saves remain readable) |
| `+2` | 1 B | `cur_level` (`< LEVEL_COUNT`) |
| `+3..+4` | 2 B | `score_lo`, `score_hi` (16-bit LE) |
| `+5..+20` | 16 B | `story_flags[0..15]` (128 story flags) |
| `+21` | 1 B | `relics` (3-bit RPG relic mask) |
| `+22` | 1 B | `keys` (carried keys) |
| `+23..+24` | 2 B | `CRC-16/CCITT-FALSE` (poly `$1021`, init `$FFFF` over `+2..+22`) |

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
