//! Pure-Rust Sony SPC700 assembler, BRR sample synthesizer/encoder, and 8-voice S-DSP driver builder.
use crate::music::CompiledMusic;
use std::collections::BTreeMap;

// Canonical SPC700 RAM map (zero overlap; avoids $00F0..$00FF hardware registers).
pub const SPC_HEARTBEAT_ADDR: u16 = 0x0010;
pub const SPC_SONG_ID_ADDR: u16 = 0x0011;
pub const SPC_STEP_ADDR: u16 = 0x0012;
pub const SPC_KON_COUNT_ADDR: u16 = 0x0013;
pub const SPC_SFX_COUNT_ADDR: u16 = 0x0014;
pub const SPC_TICK_ADDR: u16 = 0x0015;
pub const SPC_ECHO_FLAG_ADDR: u16 = 0x0016;
pub const SPC_TEMPO_ADDR: u16 = 0x0017;
pub const SPC_LAST_CMD0_ADDR: u16 = 0x0018;
pub const SPC_LAST_CMD1_ADDR: u16 = 0x0019;
pub const SPC_KON_MASK_ADDR: u16 = 0x001A;
pub const SPC_CHAN_ADDR: u16 = 0x001B;
pub const SPC_PTR_LO: u8 = 0x20;
pub const SPC_PTR_HI: u8 = 0x21;
pub const SPC_NOTE_ADDR: u8 = 0x22;
pub const SPC_VBASE_ADDR: u8 = 0x23;
pub const SPC_TMP_ADDR: u8 = 0x24;
pub const SPC_SONG_BASE_LO: u8 = 0x26;
pub const SPC_SONG_BASE_HI: u8 = 0x27;

pub const SPC_CODE_ADDR: u16 = 0x0200;
pub const SPC_DIR_PAGE: u8 = 0x05;
pub const SPC_DIR_ADDR: u16 = 0x0500;
pub const SPC_SONG_DATA_ADDR: u16 = 0x0600;
pub const SPC_BRR_ADDR: u16 = 0x2000;
pub const SPC_ECHO_PAGE: u8 = 0xE0;

// Sample IDs (indices into BRR directory at $0400).
pub const SMP_LEAD: u8 = 0;
pub const SMP_HARM: u8 = 1;
pub const SMP_PAD: u8 = 2;
pub const SMP_BASS: u8 = 3;
pub const SMP_ARP: u8 = 4;
pub const SMP_KICK: u8 = 5;
pub const SMP_SNARE: u8 = 6;
pub const SMP_HIHAT: u8 = 7;
pub const SMP_SFX_JUMP: u8 = 8;
pub const SMP_SFX_COIN: u8 = 9;
pub const SMP_SFX_SLASH: u8 = 10;
pub const SMP_SFX_HIT: u8 = 11;
pub const SMP_SFX_POWER: u8 = 12;

/// Encode signed 16-bit PCM samples into SNES 9-byte BRR blocks (16 samples/block).
/// Picks optimal shift (0..=12) and filter 0 per block to guarantee deterministic low error.
pub fn encode_brr(pcm: &[i16], looping: bool) -> Vec<u8> {
    let n_blocks = pcm.len().div_ceil(16).max(1);
    let mut out = Vec::with_capacity(n_blocks * 9);
    for b in 0..n_blocks {
        let start = b * 16;
        let mut block = [0i16; 16];
        for (i, dst) in block.iter_mut().enumerate() {
            *dst = pcm.get(start + i).copied().unwrap_or(0);
        }
        let max_abs = block.iter().map(|s| (*s as i32).abs()).max().unwrap_or(0);
        let mut shift = 1u8;
        while shift < 12 && ((max_abs << 1) >> shift) > 7 {
            shift += 1;
        }
        let mut hdr = shift << 4;
        if b == n_blocks - 1 {
            hdr |= 0x01; // end bit
            if looping {
                hdr |= 0x02; // loop bit
            }
        }
        out.push(hdr);
        let step = 1i32 << (shift - 1);
        for pair in block.as_chunks::<2>().0 {
            let q0 = ((pair[0] as i32 + (step >> 1)).div_euclid(step)).clamp(-8, 7) as i8;
            let q1 = ((pair[1] as i32 + (step >> 1)).div_euclid(step)).clamp(-8, 7) as i8;
            out.push((((q0 & 0x0F) as u8) << 4) | ((q1 & 0x0F) as u8));
        }
    }
    out
}

/// Deterministic LFSR noise generator for snare, hi-hat, and slash SFX.
fn next_noise(state: &mut u32) -> f64 {
    let bit = (*state ^ (*state >> 1)) & 1;
    *state = (*state >> 1) | (bit << 14);
    if (*state & 1) == 0 { 1.0 } else { -1.0 }
}

/// Build one 32-sample looping waveform cycle (at DSP pitch $1000 = 1000 Hz base; scaled for C4=261.6 Hz).
/// Actually a 64-sample cycle at 32000 Hz gives 500 Hz; our pitch table tunes relative to 16-sample-friendly C4.
/// Using 128 samples per cycle at pitch $1000 (32000 Hz) = 250 Hz, close to C4 (261.63 Hz)!
fn synth_instrument_pcm(id: u8) -> (Vec<i16>, bool) {
    let mut noise = 0x5A3Cu32;
    let tau = std::f64::consts::TAU;
    match id {
        SMP_LEAD => {
            let v = (0..128)
                .map(|i| {
                    let p = (i as f64) / 128.0;
                    let sq = if p < 0.30 { 0.8 } else { -0.6 };
                    let s2 = (p * tau * 2.0).sin() * 0.2;
                    ((sq + s2) * 18000.0) as i16
                })
                .collect();
            (v, true)
        }
        SMP_HARM => {
            let v = (0..128)
                .map(|i| {
                    let p = (i as f64) / 128.0;
                    let tri = if p < 0.5 { p * 4.0 - 1.0 } else { 3.0 - p * 4.0 };
                    let s = (p * tau).sin() * 0.4 + tri * 0.6;
                    (s * 17000.0) as i16
                })
                .collect();
            (v, true)
        }
        SMP_PAD => {
            let v = (0..128)
                .map(|i| {
                    let p = (i as f64) / 128.0;
                    let s = (p * tau).sin() * 0.55 + (p * tau * 2.0).sin() * 0.30 + (p * tau * 3.0).sin() * 0.15;
                    (s * 15000.0) as i16
                })
                .collect();
            (v, true)
        }
        SMP_BASS => {
            let v = (0..128)
                .map(|i| {
                    let p = (i as f64) / 128.0;
                    let saw = p * 2.0 - 1.0;
                    let s = saw * 0.55 + (p * tau).sin() * 0.45;
                    (s * 20000.0) as i16
                })
                .collect();
            (v, true)
        }
        SMP_ARP => {
            let v = (0..128)
                .map(|i| {
                    let p = (i as f64) / 128.0;
                    let sq = if p < 0.25 { 0.85 } else { -0.3 };
                    (sq * 16000.0) as i16
                })
                .collect();
            (v, true)
        }
        SMP_KICK => {
            let v = (0..512)
                .map(|i| {
                    let t = (i as f64) / 512.0;
                    let env = (1.0 - t).powf(2.2);
                    let phase = tau * (10.0 * t - 6.0 * t * t);
                    (phase.sin() * env * 24000.0) as i16
                })
                .collect();
            (v, false)
        }
        SMP_SNARE => {
            let v = (0..512)
                .map(|i| {
                    let t = (i as f64) / 512.0;
                    let env = (1.0 - t).powf(1.9);
                    let n = next_noise(&mut noise);
                    let tone = (t * tau * 14.0).sin() * 0.35;
                    ((n * 0.65 + tone) * env * 20000.0) as i16
                })
                .collect();
            (v, false)
        }
        SMP_HIHAT => {
            let v = (0..256)
                .map(|i| {
                    let t = (i as f64) / 256.0;
                    let env = (1.0 - t).powf(3.0);
                    (next_noise(&mut noise) * env * 14000.0) as i16
                })
                .collect();
            (v, false)
        }
        SMP_SFX_JUMP => {
            let v = (0..512)
                .map(|i| {
                    let t = (i as f64) / 512.0;
                    let env = 1.0 - t * 0.8;
                    let ph = tau * (8.0 * t + 18.0 * t * t);
                    (ph.sin() * env * 20000.0) as i16
                })
                .collect();
            (v, false)
        }
        SMP_SFX_COIN => {
            let v = (0..512)
                .map(|i| {
                    let t = (i as f64) / 512.0;
                    let freq = if i < 192 { 16.0 } else { 24.0 };
                    let env = (1.0 - t).powf(1.2);
                    ((t * tau * freq).sin() * env * 20000.0) as i16
                })
                .collect();
            (v, false)
        }
        SMP_SFX_SLASH => {
            let v = (0..384)
                .map(|i| {
                    let t = (i as f64) / 384.0;
                    let env = (1.0 - t).powf(1.6);
                    (next_noise(&mut noise) * env * 22000.0) as i16
                })
                .collect();
            (v, false)
        }
        SMP_SFX_HIT => {
            let v = (0..512)
                .map(|i| {
                    let t = (i as f64) / 512.0;
                    let env = (1.0 - t).powf(1.8);
                    let ph = tau * (12.0 * t - 5.0 * t * t);
                    ((ph.sin() * 0.5 + next_noise(&mut noise) * 0.5) * env * 22000.0) as i16
                })
                .collect();
            (v, false)
        }
        _ => {
            // SMP_SFX_POWER
            let v = (0..768)
                .map(|i| {
                    let t = (i as f64) / 768.0;
                    let freq = if i < 256 { 12.0 } else if i < 512 { 16.0 } else { 24.0 };
                    let env = 1.0 - t * 0.5;
                    ((t * tau * freq).sin() * env * 20000.0) as i16
                })
                .collect();
            (v, false)
        }
    }
}

/// Minimal, exact Sony SPC700 assembler supporting the exact opcodes emitted by our sound driver.
pub struct SpcAsm {
    pub origin: u16,
    pub bytes: Vec<u8>,
    labels: BTreeMap<String, u16>,
    fixups: Vec<(usize, String, bool)>, // (offset, label, is_rel8)
}

impl SpcAsm {
    pub fn new(origin: u16) -> Self {
        Self { origin, bytes: Vec::new(), labels: BTreeMap::new(), fixups: Vec::new() }
    }

    pub fn pc(&self) -> u16 {
        self.origin + self.bytes.len() as u16
    }

    pub fn label(&mut self, name: &str) {
        self.labels.insert(name.to_string(), self.pc());
    }

    pub fn emit(&mut self, b: u8) {
        self.bytes.push(b);
    }

    pub fn emit_u16(&mut self, w: u16) {
        self.bytes.push((w & 0xFF) as u8);
        self.bytes.push((w >> 8) as u8);
    }

    pub fn mov_a_imm(&mut self, v: u8) { self.emit(0xE8); self.emit(v); }
    pub fn mov_x_imm(&mut self, v: u8) { self.emit(0xCD); self.emit(v); }
    pub fn mov_y_imm(&mut self, v: u8) { self.emit(0x8D); self.emit(v); }
    pub fn mov_a_dp(&mut self, dp: u8) { self.emit(0xE4); self.emit(dp); }
    pub fn mov_x_dp(&mut self, dp: u8) { self.emit(0xF8); self.emit(dp); }
    pub fn mov_y_dp(&mut self, dp: u8) { self.emit(0xEB); self.emit(dp); }
    pub fn mov_dp_a(&mut self, dp: u8) { self.emit(0xC4); self.emit(dp); }
    pub fn mov_dp_x(&mut self, dp: u8) { self.emit(0xD8); self.emit(dp); }
    pub fn mov_dp_imm(&mut self, dp: u8, imm: u8) { self.emit(0x8F); self.emit(imm); self.emit(dp); }
    pub fn mov_a_abs_x(&mut self, addr: u16) { self.emit(0xF5); self.emit_u16(addr); }
    pub fn mov_a_abs_y(&mut self, addr: u16) { self.emit(0xF6); self.emit_u16(addr); }
    pub fn mov_a_dp_x(&mut self, dp: u8) { self.emit(0xF4); self.emit(dp); }
    pub fn mov_a_ind_y(&mut self, dp: u8) { self.emit(0xF7); self.emit(dp); }
    pub fn mov_sp_x(&mut self) { self.emit(0xBD); }
    pub fn mov_a_x(&mut self) { self.emit(0x7D); }
    pub fn mov_x_a(&mut self) { self.emit(0x5D); }
    pub fn mov_a_y(&mut self) { self.emit(0xDD); }
    pub fn mov_y_a(&mut self) { self.emit(0xFD); }
    pub fn clrp(&mut self) { self.emit(0x20); }
    pub fn clrc(&mut self) { self.emit(0x60); }
    pub fn inc_dp(&mut self, dp: u8) { self.emit(0xAB); self.emit(dp); }
    pub fn inc_a(&mut self) { self.emit(0xBC); }
    pub fn inc_x(&mut self) { self.emit(0x3D); }
    pub fn dec_dp(&mut self, dp: u8) { self.emit(0x8B); self.emit(dp); }
    pub fn cmp_a_imm(&mut self, v: u8) { self.emit(0x68); self.emit(v); }
    pub fn cmp_a_dp(&mut self, dp: u8) { self.emit(0x64); self.emit(dp); }
    pub fn cmp_x_imm(&mut self, v: u8) { self.emit(0xC8); self.emit(v); }
    pub fn adc_a_imm(&mut self, v: u8) { self.emit(0x88); self.emit(v); }
    pub fn adc_a_dp(&mut self, dp: u8) { self.emit(0x84); self.emit(dp); }
    pub fn and_a_imm(&mut self, v: u8) { self.emit(0x28); self.emit(v); }
    pub fn or_a_dp(&mut self, dp: u8) { self.emit(0x04); self.emit(dp); }
    pub fn asl_a(&mut self) { self.emit(0x1C); }
    pub fn mul_ya(&mut self) { self.emit(0xCF); }
    pub fn nop(&mut self) { self.emit(0x00); }
    pub fn ret(&mut self) { self.emit(0x6F); }

    fn branch(&mut self, op: u8, target: &str) {
        self.emit(op);
        let pos = self.bytes.len();
        self.emit(0);
        self.fixups.push((pos, target.to_string(), true));
    }

    pub fn bra(&mut self, t: &str) { self.branch(0x2F, t); }
    pub fn beq(&mut self, t: &str) { self.branch(0xF0, t); }
    pub fn bne(&mut self, t: &str) { self.branch(0xD0, t); }
    pub fn bcs(&mut self, t: &str) { self.branch(0xB0, t); }
    pub fn bcc(&mut self, t: &str) { self.branch(0x90, t); }

    pub fn call(&mut self, t: &str) {
        self.emit(0x3F);
        let pos = self.bytes.len();
        self.emit_u16(0);
        self.fixups.push((pos, t.to_string(), false));
    }

    pub fn jmp(&mut self, t: &str) {
        self.emit(0x5F);
        let pos = self.bytes.len();
        self.emit_u16(0);
        self.fixups.push((pos, t.to_string(), false));
    }

    /// Write an immediate value to an S-DSP register (`$F2` = reg, `$F3` = val).
    pub fn dsp_set_imm(&mut self, reg: u8, val: u8) {
        self.mov_dp_imm(0xF2, reg);
        self.mov_dp_imm(0xF3, val);
    }

    /// Resolve all branch and absolute label fixups.
    pub fn finish(mut self) -> Result<Vec<u8>, String> {
        for (pos, name, is_rel) in self.fixups {
            let target = *self
                .labels
                .get(&name)
                .ok_or_else(|| format!("undefined SPC700 label '{name}'"))?;
            if is_rel {
                let next_pc = self.origin + (pos as u16) + 1;
                let diff = (target as i32) - (next_pc as i32);
                if !(-128..=127).contains(&diff) {
                    return Err(format!("SPC700 branch '{name}' out of range ({diff})"));
                }
                self.bytes[pos] = (diff as i8) as u8;
            } else {
                self.bytes[pos] = (target & 0xFF) as u8;
                self.bytes[pos + 1] = (target >> 8) as u8;
            }
        }
        Ok(self.bytes)
    }
}

/// Complete uploadable SPC700 image chunk `[load_addr, len, payload...]`.
pub struct SpcChunk {
    pub addr: u16,
    pub data: Vec<u8>,
}

/// Full compiled SPC700 bundle (driver code + BRR dir + song tables + BRR sample pack).
pub struct CompiledSpc {
    pub entry_pc: u16,
    pub chunks: Vec<SpcChunk>,
    pub brr_bytes: usize,
    pub song_bytes: usize,
    pub driver_bytes: usize,
}

// Per-channel constants: 6 music voices (0..=5).
// Note pitch table base addresses emitted right inside song data region ($0500).
// Layout inside $0500..:
//   +$0000 (128B): PITCH_LO[64] (idx 0 = rest, 1..=60 = C2..B6)
//   +$0040 (128B): PITCH_HI[64]
//   +$0080 (6B):   CHAN_SRCN[6]
//   +$0086 (6B):   CHAN_VOLL[6]
//   +$008C (6B):   CHAN_VOLR[6]
//   +$0092 (6B):   CHAN_ADSR1[6]
//   +$0098 (6B):   CHAN_ADSR2[6]
//   +$009E (6B):   DRUM_SRCN[4]  (0, KICK, SNARE, HIHAT)
//   +$00A2 (6B):   SFX_SRCN[6]   (0, JUMP, COIN, SLASH, HIT, POWER)
//   +$00A8 (6B):   SFX_PL[6]
//   +$00AE (6B):   SFX_PH[6]
//   +$00B4 (3B):   SONG_TEMPO[3]
//   +$0100 (1152B): Songs 0..2, each 384 bytes = 6 channels x 64 steps!
const TBL_PITCH_LO: u16 = SPC_SONG_DATA_ADDR;
const TBL_PITCH_HI: u16 = SPC_SONG_DATA_ADDR + 0x0040;
const TBL_CHAN_SRCN: u16 = SPC_SONG_DATA_ADDR + 0x0080;
const TBL_CHAN_VOLL: u16 = SPC_SONG_DATA_ADDR + 0x0086;
const TBL_CHAN_VOLR: u16 = SPC_SONG_DATA_ADDR + 0x008C;
const TBL_CHAN_ADSR1: u16 = SPC_SONG_DATA_ADDR + 0x0092;
const TBL_CHAN_ADSR2: u16 = SPC_SONG_DATA_ADDR + 0x0098;
const TBL_DRUM_SRCN: u16 = SPC_SONG_DATA_ADDR + 0x009E;
const TBL_SFX_SRCN: u16 = SPC_SONG_DATA_ADDR + 0x00A2;
const TBL_SFX_PL: u16 = SPC_SONG_DATA_ADDR + 0x00A8;
const TBL_SFX_PH: u16 = SPC_SONG_DATA_ADDR + 0x00AE;
const TBL_SONG_TEMPO: u16 = SPC_SONG_DATA_ADDR + 0x00B4;
const TBL_SONGS_START: u16 = SPC_SONG_DATA_ADDR + 0x0100;

/// Compute S-DSP 14-bit pitch value for a 1..=60 note index (`C2..B6`) on a 128-sample cycle (base 250 Hz).
pub fn note_to_dsp_pitch(note_idx: u8) -> u16 {
    if note_idx == 0 {
        return 0;
    }
    let midi = 35.0 + (note_idx as f64); // 1 -> MIDI 36 (C2)
    let freq = 440.0 * 2.0f64.powf((midi - 69.0) / 12.0);
    // 128-sample cycle @ 32000 Hz => pitch $1000 yields 250 Hz.
    let p = (freq * 4096.0 / 250.0).round();
    p.clamp(16.0, 16383.0) as u16
}

fn assemble_driver(echo_on: bool, echo_fb: u8) -> Result<Vec<u8>, String> {
    let mut a = SpcAsm::new(SPC_CODE_ADDR);
    a.clrp();
    a.mov_x_imm(0xEF);
    a.mov_sp_x();
    // Disable IPL ROM, stop timers temporarily, clear CPUIO ports 0..3.
    a.mov_dp_imm(0xF1, 0x30);

    // Zero driver state DP $10..$2F.
    a.mov_x_imm(0x10);
    a.mov_a_imm(0x00);
    a.label("clr_dp");
    a.emit(0xC6); // MOV (X), A
    a.inc_x();
    a.cmp_x_imm(0x30);
    a.bne("clr_dp");

    // Initialize S-DSP global registers.
    a.dsp_set_imm(0x6C, 0x60); // FLG: mute + ECEN (disable echo writes while clearing)
    a.dsp_set_imm(0x0C, 0x5A); // MVOLL
    a.dsp_set_imm(0x1C, 0x5A); // MVOLR
    a.dsp_set_imm(0x2C, if echo_on { 0x22 } else { 0x00 }); // EVOLL
    a.dsp_set_imm(0x3C, if echo_on { 0x22 } else { 0x00 }); // EVOLR
    a.dsp_set_imm(0x4C, 0x00); // KON = 0
    a.dsp_set_imm(0x5C, 0x00); // KOF = 0
    a.dsp_set_imm(0x2D, 0x00); // PMON = 0
    a.dsp_set_imm(0x3D, 0x00); // NON = 0
    a.dsp_set_imm(0x4D, if echo_on { 0x1F } else { 0x00 }); // EON: echo on melodic voices 0..4
    a.dsp_set_imm(0x5D, SPC_DIR_PAGE); // DIR = $0400
    a.dsp_set_imm(0x6D, SPC_ECHO_PAGE); // ESA = $E000
    a.dsp_set_imm(0x7D, 0x02); // EDL = 2 (4 KB echo buffer)
    a.dsp_set_imm(0x0D, if echo_on { echo_fb.min(0x50) } else { 0x00 }); // EFB

    // Warm 8-tap FIR filter (sum = 126 < 128, stable & lush).
    let fir: [u8; 8] = [0x48, 0x20, 0x10, 0x06, 0x00, 0x00, 0x00, 0x00];
    for (i, &coef) in fir.iter().enumerate() {
        a.dsp_set_imm(0x0F + (i as u8) * 0x10, coef);
    }
    // Enable unmuted DSP output (+ echo if requested).
    a.dsp_set_imm(0x6C, if echo_on { 0x00 } else { 0x20 });
    a.mov_dp_imm(SPC_ECHO_FLAG_ADDR as u8, if echo_on { 1 } else { 0 });

    // Start Timer 0 at 8 kHz / 128 = 62.5 Hz (~16 ms tick).
    a.mov_dp_imm(0xFA, 0x80);
    a.mov_dp_imm(0xF1, 0x01);

    // Load default song 0 tempo and auto-start main music immediately.
    a.mov_x_imm(0x00);
    a.mov_a_abs_x(TBL_SONG_TEMPO);
    a.mov_dp_a(SPC_TEMPO_ADDR as u8);
    a.mov_dp_imm(SPC_TICK_ADDR as u8, 0x01); // trigger first note immediately!
    a.mov_dp_imm(SPC_SONG_BASE_LO, (TBL_SONGS_START & 0xFF) as u8);
    a.mov_dp_imm(SPC_SONG_BASE_HI, (TBL_SONGS_START >> 8) as u8);

    // Signal "SN" ready handshake to 65C816 ($F4 = 'S', $F5 = 'N').
    a.mov_dp_imm(0xF4, 0x53);
    a.mov_dp_imm(0xF5, 0x4E);

    // Main SPC700 polling loop.
    a.label("main_loop");
    a.call("poll_ports");
    a.mov_a_dp(0xFD); // Read Timer 0 output (auto-clears on read).
    a.beq("main_loop");

    // Timer expired: advance heartbeat & sequencer.
    a.inc_dp(SPC_HEARTBEAT_ADDR as u8);
    a.dec_dp(SPC_TICK_ADDR as u8);
    a.bne("main_loop");

    // Reload tick counter from current song tempo.
    a.mov_a_dp(SPC_TEMPO_ADDR as u8);
    a.mov_dp_a(SPC_TICK_ADDR as u8);

    // Step all 6 music voices (0..=5).
    a.mov_dp_imm(SPC_KON_MASK_ADDR as u8, 0x00);
    a.mov_dp_imm(SPC_CHAN_ADDR as u8, 0x00);
    a.label("chan_loop");
    a.call("step_channel");
    a.inc_dp(SPC_CHAN_ADDR as u8);
    a.mov_a_dp(SPC_CHAN_ADDR as u8);
    a.cmp_a_imm(0x06);
    a.bne("chan_loop");

    // Trigger KON for all voices keyed on this step.
    a.mov_a_dp(SPC_KON_MASK_ADDR as u8);
    a.beq("skip_kon");
    a.mov_dp_imm(0xF2, 0x4C);
    a.mov_dp_a(0xF3);
    a.inc_dp(SPC_KON_COUNT_ADDR as u8);
    a.mov_x_imm(0x20);
    a.label("kon_wait");
    a.emit(0x1D); // DEC X
    a.bne("kon_wait");
    a.dsp_set_imm(0x4C, 0x00);
    a.label("skip_kon");

    // Advance step 0..=63 and wrap.
    a.inc_dp(SPC_STEP_ADDR as u8);
    a.mov_a_dp(SPC_STEP_ADDR as u8);
    a.and_a_imm(0x3F);
    a.mov_dp_a(SPC_STEP_ADDR as u8);
    a.jmp("main_loop");

    // --- Subroutine: poll_ports ($F4 = song cmd when high bit set, $F5 = sfx cmd when != 0) ---
    a.label("poll_ports");
    a.mov_a_dp(0xF4);
    a.cmp_a_dp(SPC_LAST_CMD0_ADDR as u8);
    a.beq("chk_sfx");
    a.mov_dp_a(SPC_LAST_CMD0_ADDR as u8);
    a.cmp_a_imm(0x80);
    a.bcc("chk_sfx");
    a.and_a_imm(0x03);
    a.cmp_a_imm(0x03);
    a.bcc("song_ok");
    a.mov_a_imm(0x00);
    a.label("song_ok");
    a.mov_dp_a(SPC_SONG_ID_ADDR as u8);
    a.mov_x_a();
    a.mov_a_abs_x(TBL_SONG_TEMPO);
    a.mov_dp_a(SPC_TEMPO_ADDR as u8);
    a.mov_dp_imm(SPC_STEP_ADDR as u8, 0x00);
    a.mov_dp_imm(SPC_TICK_ADDR as u8, 0x01);
    // SONG_BASE = TBL_SONGS_START + song_id * 384 (hi += song_id + song_id>>1; simpler: use A=song_id)
    a.mov_dp_imm(SPC_SONG_BASE_LO, (TBL_SONGS_START & 0xFF) as u8);
    a.mov_dp_imm(SPC_SONG_BASE_HI, (TBL_SONGS_START >> 8) as u8);
    a.mov_a_dp(SPC_SONG_ID_ADDR as u8);
    a.beq("chk_sfx");
    a.mov_x_a();
    a.label("song_mul");
    a.clrc();
    a.mov_a_dp(SPC_SONG_BASE_LO);
    a.adc_a_imm(0x80);
    a.mov_dp_a(SPC_SONG_BASE_LO);
    a.mov_a_dp(SPC_SONG_BASE_HI);
    a.adc_a_imm(0x01);
    a.mov_dp_a(SPC_SONG_BASE_HI);
    a.emit(0x1D); // DEC X
    a.bne("song_mul");

    a.label("chk_sfx");
    a.mov_a_dp(0xF5);
    a.cmp_a_dp(SPC_LAST_CMD1_ADDR as u8);
    a.beq("poll_done");
    a.mov_dp_a(SPC_LAST_CMD1_ADDR as u8);
    a.cmp_a_imm(0x00);
    a.beq("poll_done");
    a.and_a_imm(0x07);
    a.beq("poll_done");
    a.cmp_a_imm(0x06);
    a.bcc("sfx_ok");
    a.mov_a_imm(0x01);
    a.label("sfx_ok");
    a.mov_x_a();
    // Play SFX on Voice 6 ($60..$67).
    a.dsp_set_imm(0x60, 0x58); // VOLL
    a.dsp_set_imm(0x61, 0x58); // VOLR
    a.mov_a_abs_x(TBL_SFX_PL);
    a.mov_dp_imm(0xF2, 0x62);
    a.mov_dp_a(0xF3);
    a.mov_a_abs_x(TBL_SFX_PH);
    a.mov_dp_imm(0xF2, 0x63);
    a.mov_dp_a(0xF3);
    a.mov_a_abs_x(TBL_SFX_SRCN);
    a.mov_dp_imm(0xF2, 0x64);
    a.mov_dp_a(0xF3);
    a.dsp_set_imm(0x65, 0xFF); // ADSR1 snappy
    a.dsp_set_imm(0x66, 0xE0); // ADSR2
    a.dsp_set_imm(0x4C, 0x40); // KON voice 6
    a.inc_dp(SPC_SFX_COUNT_ADDR as u8);
    a.inc_dp(SPC_KON_COUNT_ADDR as u8);
    a.mov_x_imm(0x18);
    a.label("sfx_wait");
    a.emit(0x1D);
    a.bne("sfx_wait");
    a.dsp_set_imm(0x4C, 0x00);
    a.label("poll_done");
    a.ret();

    // --- Subroutine: step_channel (SPC_CHAN_ADDR = 0..5) ---
    a.label("step_channel");
    // ptr = song_base + chan * 64
    a.mov_a_dp(SPC_CHAN_ADDR as u8);
    a.mov_y_imm(64);
    a.mul_ya(); // YA = chan * 64
    a.clrc();
    a.adc_a_dp(SPC_SONG_BASE_LO);
    a.mov_dp_a(SPC_PTR_LO);
    a.mov_a_y();
    a.adc_a_dp(SPC_SONG_BASE_HI);
    a.mov_dp_a(SPC_PTR_HI);

    // Read note = [ptr + step]
    a.mov_a_dp(SPC_STEP_ADDR as u8);
    a.mov_y_a();
    a.mov_a_ind_y(SPC_PTR_LO);
    a.bne("has_note");
    a.ret();

    a.label("has_note");
    a.mov_dp_a(SPC_NOTE_ADDR);
    // Compute voice register base = chan << 4
    a.mov_a_dp(SPC_CHAN_ADDR as u8);
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.asl_a();
    a.mov_dp_a(SPC_VBASE_ADDR);
    a.mov_a_dp(SPC_CHAN_ADDR as u8);
    a.mov_x_a();

    // VOLL & VOLR
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.mov_dp_a(0xF2);
    a.mov_a_abs_x(TBL_CHAN_VOLL);
    a.mov_dp_a(0xF3);
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.inc_a();
    a.mov_dp_a(0xF2);
    a.mov_a_abs_x(TBL_CHAN_VOLR);
    a.mov_dp_a(0xF3);

    // ADSR1 & ADSR2
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.clrc();
    a.adc_a_imm(5);
    a.mov_dp_a(0xF2);
    a.mov_a_abs_x(TBL_CHAN_ADSR1);
    a.mov_dp_a(0xF3);
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.clrc();
    a.adc_a_imm(6);
    a.mov_dp_a(0xF2);
    a.mov_a_abs_x(TBL_CHAN_ADSR2);
    a.mov_dp_a(0xF3);

    // Branch for drum channel (chan == 5)
    a.cmp_x_imm(5);
    a.beq("drum_chan");

    // Melodic channel: pitch lookup + instrument SRCN
    a.mov_a_dp(SPC_NOTE_ADDR);
    a.mov_x_a();
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.clrc();
    a.adc_a_imm(2);
    a.mov_dp_a(0xF2);
    a.mov_a_abs_x(TBL_PITCH_LO);
    a.mov_dp_a(0xF3);
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.clrc();
    a.adc_a_imm(3);
    a.mov_dp_a(0xF2);
    a.mov_a_abs_x(TBL_PITCH_HI);
    a.mov_dp_a(0xF3);

    a.mov_a_dp(SPC_CHAN_ADDR as u8);
    a.mov_x_a();
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.clrc();
    a.adc_a_imm(4);
    a.mov_dp_a(0xF2);
    a.mov_a_abs_x(TBL_CHAN_SRCN);
    a.mov_dp_a(0xF3);
    a.bra("set_kon_bit");

    a.label("drum_chan");
    a.mov_a_dp(SPC_NOTE_ADDR);
    a.and_a_imm(0x03);
    a.mov_x_a();
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.clrc();
    a.adc_a_imm(2);
    a.mov_dp_a(0xF2);
    a.mov_dp_imm(0xF3, 0x00);
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.clrc();
    a.adc_a_imm(3);
    a.mov_dp_a(0xF2);
    a.mov_dp_imm(0xF3, 0x10); // pitch $1000 for 1:1 BRR playback
    a.mov_a_dp(SPC_VBASE_ADDR);
    a.clrc();
    a.adc_a_imm(4);
    a.mov_dp_a(0xF2);
    a.mov_a_abs_x(TBL_DRUM_SRCN);
    a.mov_dp_a(0xF3);

    a.label("set_kon_bit");
    a.mov_a_dp(SPC_CHAN_ADDR as u8);
    a.mov_x_a();
    a.mov_a_abs_x(bit_table_addr(&a));
    a.or_a_dp(SPC_KON_MASK_ADDR as u8);
    a.mov_dp_a(SPC_KON_MASK_ADDR as u8);
    a.ret();

    // Small bitmask table [1, 2, 4, 8, 16, 32] emitted right after code.
    a.label("bit_table");
    let bt_addr = a.pc();
    for b in [0x01u8, 0x02, 0x04, 0x08, 0x10, 0x20] {
        a.emit(b);
    }

    let mut code = a.finish()?;
    // Patch placeholder bit_table lookup address.
    let needle = 0xDEADu16.to_le_bytes();
    let repl = bt_addr.to_le_bytes();
    for i in 0..code.len() - 1 {
        if code[i] == needle[0] && code[i + 1] == needle[1] {
            code[i] = repl[0];
            code[i + 1] = repl[1];
        }
    }
    Ok(code)
}

fn bit_table_addr(_a: &SpcAsm) -> u16 {
    0xDEAD
}

/// Compile BRR samples, directory, song tables, and SPC700 driver into uploadable RAM chunks.
pub fn compile_spc(music: &CompiledMusic, echo_on: bool, echo_fb: u8) -> Result<CompiledSpc, String> {
    compile_spc_with_pan(music, echo_on, echo_fb, true)
}

/// Compile SPC700 driver and song tables with configurable stereo panning (`false` = mono center).
pub fn compile_spc_with_pan(music: &CompiledMusic, echo_on: bool, echo_fb: u8, stereo_pan: bool) -> Result<CompiledSpc, String> {
    let mut dir = Vec::with_capacity(16 * 4);
    let mut brr = Vec::new();
    for id in 0..13u8 {
        let addr = SPC_BRR_ADDR + brr.len() as u16;
        let (pcm, looping) = synth_instrument_pcm(id);
        let enc = encode_brr(&pcm, looping);
        brr.extend_from_slice(&enc);
        dir.push((addr & 0xFF) as u8);
        dir.push((addr >> 8) as u8);
        dir.push((addr & 0xFF) as u8); // loop points back to sample start for clean 128-sample waveforms
        dir.push((addr >> 8) as u8);
    }
    while dir.len() < 64 {
        dir.push(0);
    }

    let mut song_data = vec![0u8; 0x0100 + 3 * 384];
    // Pitch tables (index 0 = rest, 1..=60 = C2..B6).
    for n in 1..=60u8 {
        let p = note_to_dsp_pitch(n);
        song_data[n as usize] = (p & 0xFF) as u8;
        song_data[0x40 + n as usize] = (p >> 8) as u8;
    }
    let chan_srcn = [SMP_LEAD, SMP_HARM, SMP_PAD, SMP_BASS, SMP_ARP, SMP_KICK];
    let (chan_voll, chan_volr) = if stereo_pan {
        ([0x48u8, 0x26, 0x22, 0x4A, 0x1E, 0x42], [0x34u8, 0x3C, 0x2E, 0x4A, 0x30, 0x42])
    } else {
        ([0x3Eu8, 0x31, 0x28, 0x4A, 0x27, 0x42], [0x3Eu8, 0x31, 0x28, 0x4A, 0x27, 0x42])
    };
    let chan_adsr1 = [0xE6u8, 0xE6, 0xC8, 0xEE, 0xFF, 0xFF];
    let chan_adsr2 = [0x88u8, 0x8A, 0xE2, 0x6A, 0x8E, 0xE0];
    song_data[0x80..0x86].copy_from_slice(&chan_srcn);
    song_data[0x86..0x8C].copy_from_slice(&chan_voll);
    song_data[0x8C..0x92].copy_from_slice(&chan_volr);
    song_data[0x92..0x98].copy_from_slice(&chan_adsr1);
    song_data[0x98..0x9E].copy_from_slice(&chan_adsr2);
    song_data[0x9E..0xA2].copy_from_slice(&[SMP_KICK, SMP_KICK, SMP_SNARE, SMP_HIHAT]);
    song_data[0xA2..0xA8].copy_from_slice(&[SMP_SFX_JUMP, SMP_SFX_JUMP, SMP_SFX_COIN, SMP_SFX_SLASH, SMP_SFX_HIT, SMP_SFX_POWER]);
    for i in 0..6 {
        song_data[0xA8 + i] = 0x00;
        song_data[0xAE + i] = 0x10;
    }
    for (si, song) in music.songs.iter().enumerate() {
        song_data[0xB4 + si] = song.tempo.max(2);
        let base = 0x0100 + si * 384;
        song_data[base..base + 64].copy_from_slice(&song.lead);
        song_data[base + 64..base + 128].copy_from_slice(&song.harm);
        song_data[base + 128..base + 192].copy_from_slice(&song.pad);
        song_data[base + 192..base + 256].copy_from_slice(&song.bass);
        song_data[base + 256..base + 320].copy_from_slice(&song.arp);
        song_data[base + 320..base + 384].copy_from_slice(&song.drum);
    }

    let driver = assemble_driver(echo_on, echo_fb)?;
    let brr_bytes = brr.len();
    let song_bytes = song_data.len();
    let driver_bytes = driver.len();
    Ok(CompiledSpc {
        entry_pc: SPC_CODE_ADDR,
        chunks: vec![
            SpcChunk { addr: SPC_CODE_ADDR, data: driver },
            SpcChunk { addr: SPC_DIR_ADDR, data: dir },
            SpcChunk { addr: SPC_SONG_DATA_ADDR, data: song_data },
            SpcChunk { addr: SPC_BRR_ADDR, data: brr },
        ],
        brr_bytes,
        song_bytes,
        driver_bytes,
    })
}
