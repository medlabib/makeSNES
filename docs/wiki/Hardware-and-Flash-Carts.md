# Hardware and Flash Carts

See also [`docs/HARDWARE.md`](../HARDWARE.md) and [`docs/hardware-run-template.json`](../hardware-run-template.json).

## Cartridge Formats

- **LoROM FastROM (`$30`)**: 256 KB headerless `.sfc`, optional 8 KB battery SRAM (`cart_type = $02`, `sram_size = $03`).
- **HiROM FastROM (`$31`)**: 512 KB headerless `.sfc`, optional 8 KB battery SRAM.
- Internal header checksum + complement satisfy `(checksum ^ comp) == $FFFF`. Never add a 512-byte SMC copier header.

## Flash-Cart Deployment

```bash
makesnes flash out.sfc --target fxpak_pro       # FXPAK Pro / SD2SNES Pro
makesnes flash out.sfc --target super_everdrive # Super EverDrive X5 / X6
makesnes flash out.sfc --target retrostage      # RetroStage blaster / repro
```

Add `--json` for structured output including size checks and the hardware-verification warning.

## CRT Safety & Scanline Limits

- Every CGRAM entry must be legal 15-bit **BGR555** (`entry & $8000 == 0`).
- HUD white vs. backdrop contrast ratio target `>= 3.0:1`.
- Keep interactive HUD and text inside NTSC 224p overscan safe margins (`>= 8px` horizontal & vertical).
- Keep visible OAM sprites `<= 32` and sprite slivers `<= 34` tiles per scanline.

## Emulator vs. Physical Hardware

Headless **Mesen 2.1.1** validation (`--strict`, full campaign replays, SPC700 proof, zero lag, master-cycle budgets) provides strong software confidence, **not** physical SNES/Super Famicom proof. Record real-console runs (cold boot, reset, 12-button pad, SPC700 echo audio, HDMA/Mode 1 palette, stage transitions, ending, SRAM power cycle) using [`docs/hardware-run-template.json`](../hardware-run-template.json).
