---
name: snes-spc700-music
description: Compose 6-channel Sony SPC700 / S-DSP BRR soundtracks with stereo panning, ADSR envelopes, and hardware echo reverb for makeSNES.
---
# SNES SPC700 / S-DSP Music

- **6 Music Voices + 2 SFX Voices**: `lead`, `harm`, `pad`, `bass`, `arp`, `drum` (each 8, 16, 32, or 64 steps; `pad` and `arp` optional).
- **Note Range**: Chromatic `C2..B6` (sharps/flats supported), rest `-`. Drums: `K` (kick), `S` (snare), `H` (hi-hat).
- **Echo/FIR**: Enable `"echo": true` and `"echo_feedback": 54` (`0..=80`). The 4 KB echo ring buffer sits cleanly at `$E000–$EFFF`.
- **Verification**: Mesen 2.1.1 checks `spc_heartbeat > 0` (`$0010`) and `spc_kon_count > 0` (`$0013`) in `spcRam`.
