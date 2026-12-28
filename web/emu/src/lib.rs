use snes_rs::cart::{Cartridge, Layout};
use snes_rs::machine::{Console, joypad::button};
use snes_rs::ui::Resampler;
use wasm_bindgen::prelude::*;

const DEFAULT_WIDTH: usize = 256;
const DEFAULT_HEIGHT: usize = 224;
const DEFAULT_SAMPLE_RATE: u32 = 44_100;

/// Minimal WebAssembly wrapper around `snes-rs::machine::Console`.
///
/// Supports headerless `.sfc` and copier-headered `.smc` cartridges across
/// LoROM, HiROM, and ExHiROM (FastROM and SlowROM), with 32 kHz SPC700/S-DSP
/// audio resampled to interleaved stereo `f32`.
#[wasm_bindgen]
pub struct SnesEmulator {
    console: Option<Console>,
    rom_bytes: Vec<u8>,
    frame: Vec<u8>,
    width: usize,
    height: usize,
    resampler: Resampler,
    audio_out: Vec<f32>,
}

fn sanitize_rate(sample_rate: f32) -> u32 {
    if sample_rate.is_finite() && sample_rate >= 8_000.0 && sample_rate <= 192_000.0 {
        sample_rate.round() as u32
    } else {
        DEFAULT_SAMPLE_RATE
    }
}

fn layout_label(layout: Layout, fast: bool) -> String {
    let base = match layout {
        Layout::LoRom => "LoROM",
        Layout::HiRom => "HiROM",
        Layout::ExHiRom => "ExHiROM",
    };
    if fast { format!("{base} FastROM") } else { base.to_string() }
}

#[wasm_bindgen]
impl SnesEmulator {
    #[wasm_bindgen(constructor)]
    pub fn new(sample_rate: f32) -> Self {
        Self {
            console: None,
            rom_bytes: Vec::new(),
            frame: vec![0u8; DEFAULT_WIDTH * DEFAULT_HEIGHT * 4],
            width: DEFAULT_WIDTH,
            height: DEFAULT_HEIGHT,
            resampler: Resampler::new(sanitize_rate(sample_rate)),
            audio_out: Vec::new(),
        }
    }

    /// Load a `.sfc` or `.smc` ROM image and return `"<TITLE>|<LAYOUT>"`.
    pub fn load_rom(&mut self, bytes: &[u8]) -> Result<String, JsValue> {
        let cart = Cartridge::from_image(bytes)
            .map_err(|e| JsValue::from_str(&format!("Invalid SNES ROM: {e:?}")))?;
        let label = format!(
            "{}|{}",
            cart.header.title,
            layout_label(cart.header.layout, cart.header.fast_rom)
        );
        self.console = Some(Console::new(cart));
        self.rom_bytes = bytes.to_vec();
        self.audio_out.clear();
        self.frame.fill(0);
        self.width = DEFAULT_WIDTH;
        self.height = DEFAULT_HEIGHT;
        Ok(label)
    }

    /// Advance the console by one NTSC frame and resample SPC700 audio.
    pub fn step_frame(&mut self) -> Result<(), JsValue> {
        let console = self
            .console
            .as_mut()
            .ok_or_else(|| JsValue::from_str("No ROM loaded"))?;
        console.run_frame();
        let f = console.snes.ppu.frame();
        let needed = f.width * f.height * 4;
        if self.frame.len() != needed {
            self.frame.resize(needed, 0);
        }
        self.width = f.width;
        self.height = f.height;
        for (dst, &px) in self.frame.chunks_exact_mut(4).zip(f.pixels.iter()) {
            dst[0] = ((px >> 16) & 0xFF) as u8;
            dst[1] = ((px >> 8) & 0xFF) as u8;
            dst[2] = (px & 0xFF) as u8;
            dst[3] = 0xFF;
        }
        let samples = std::mem::take(&mut console.snes.apu.io.samples);
        self.resampler.process(&samples, &mut self.audio_out);
        Ok(())
    }

    pub fn frame_ptr(&self) -> *const u8 {
        self.frame.as_ptr()
    }

    pub fn frame_len(&self) -> usize {
        self.frame.len()
    }

    pub fn frame_width(&self) -> usize {
        self.width
    }

    pub fn frame_height(&self) -> usize {
        self.height
    }

    /// Drain interleaved stereo `f32` audio samples (`L, R, L, R, ...`).
    pub fn drain_audio(&mut self) -> Vec<f32> {
        std::mem::take(&mut self.audio_out)
    }

    pub fn set_sample_rate(&mut self, sample_rate: f32) {
        self.resampler = Resampler::new(sanitize_rate(sample_rate));
    }

    /// Button indices:
    /// 0=B, 1=Y, 2=Select, 3=Start, 4=Up, 5=Down, 6=Left, 7=Right, 8=A, 9=X, 10=L, 11=R.
    pub fn set_button(&mut self, player: u8, button_id: u8, pressed: bool) {
        let Some(console) = self.console.as_mut() else {
            return;
        };
        if player > 1 {
            return;
        }
        let bit = match button_id {
            0 => button::B,
            1 => button::Y,
            2 => button::SELECT,
            3 => button::START,
            4 => button::UP,
            5 => button::DOWN,
            6 => button::LEFT,
            7 => button::RIGHT,
            8 => button::A,
            9 => button::X,
            10 => button::L,
            11 => button::R,
            _ => return,
        };
        let slot = &mut console.snes.joypads.pads[player as usize];
        if pressed {
            *slot |= bit;
        } else {
            *slot &= !bit;
        }
    }

    pub fn clear_buttons(&mut self) {
        if let Some(console) = self.console.as_mut() {
            console.snes.joypads.pads = [0; 4];
        }
    }

    pub fn reset(&mut self) {
        if !self.rom_bytes.is_empty()
            && let Ok(cart) = Cartridge::from_image(&self.rom_bytes)
        {
            self.console = Some(Console::new(cart));
            self.audio_out.clear();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn boots_renders_and_plays_audio_from_env_rom() {
        let Ok(paths) = std::env::var("MAKESNES_TEST_ROMS") else {
            return;
        };
        for raw in paths.split(':') {
            let bytes = std::fs::read(raw).unwrap();
            let mut emu = SnesEmulator::new(44_100.0);
            let label = emu.load_rom(&bytes).unwrap();
            let mut max_amp = 0.0f32;
            let mut colors = HashSet::new();
            for f in 0..150u32 {
                emu.set_button(0, 3, (22..=26).contains(&f)); // Start
                emu.set_button(0, 7, (60..=110).contains(&f)); // Right
                emu.step_frame().unwrap();
                let audio = emu.drain_audio();
                for &s in &audio {
                    max_amp = max_amp.max(s.abs());
                }
            }
            for px in emu.frame.chunks_exact(4) {
                colors.insert((px[0], px[1], px[2]));
            }
            assert_eq!(emu.frame_width(), 256, "{label}: width");
            assert_eq!(emu.frame_height(), 224, "{label}: height");
            assert!(colors.len() >= 8, "{label}: expected varied colors, got {}", colors.len());
            assert!(max_amp > 0.001, "{label}: expected non-silent SPC700 audio, got max_amp={max_amp}");
            println!("VERIFIED {label}: {}x{}, {} unique colors, peak_audio={max_amp:.4}", emu.frame_width(), emu.frame_height(), colors.len());
        }
    }
}
