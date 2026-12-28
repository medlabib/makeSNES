# Hardware & Flash-Cart Guide

makeSNES outputs **pure headerless `.sfc` ROM images** (no 512-byte SMC copier header), padded to exact powers of two (`256 KB` LoROM `$30`, `512 KB` HiROM `$31`) with valid internal checksums and complements.

## Supported Flash Carts

Run `makesnes flash <rom.sfc> --target <target>` for step-by-step instructions:
- `fxpak_pro` (FXPAK Pro / SD2SNES Pro)
- `super_everdrive` (Super EverDrive X5/X6)
- `retrostage` (RetroStage Blaster programmer)

## CRT Safety

- All CGRAM entries are masked to valid 15-bit BGR555 (`bit 15 == 0`).
- HUD text lives inside `>= 8px` horizontal/vertical title-safe margins with checked contrast against the backdrop.
- Scanline sprite budgets respect NTSC S-PPU limits (`<= 32` sprites and `<= 34` 8×8 sprite tiles per scanline).

> **Note:** Mesen 2.1.1 emulator validation confirms software and timing behavior in the emulator only; it does not establish physical SNES/Super Famicom console compatibility. Always test on real hardware before manufacturing cartridges.
