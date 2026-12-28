---
name: snes-65816-physics
description: Engineer safe 65C816 FastROM gameplay physics, DMA/HDMA handlers, and bank-clean memory layouts in makeSNES.
---
# 65C816 FastROM Physics & Runtime

- **Register Convention**: Maintain `A = 8-bit, X/Y = 16-bit, DB = $80` at subroutine boundaries.
- **Hidden B Byte**: Always use `tax8` / `tay8` when transferring an 8-bit `A` into 16-bit `X`/`Y`. Use plain `tax` only inside `.a16` blocks.
- **Addressing**: 65C816 has `long, X` (`$BF`/`$9F`) and `abs, X` for `DEC`/`STZ` — never `long, Y` or `DEC abs, Y`.
- **Forced Blank**: Disable `NMITIMEN` and `HDMAEN` before bulk VRAM uploads (`INIDISP=$80`), clear `RDNMI`, set `frame_ready=1`, and re-enable `NMITIMEN=$81` to keep `lag_total == 0`.
- **Profiling**: Preserve `frame_wait_ready` as a debug-only label with zero ROM instrumentation.
