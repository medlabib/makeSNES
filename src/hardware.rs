//! SNES flash-cart guides (FXPAK Pro, Super EverDrive, RetroStage) and CRT RGB555 safety checks.
use crate::palette::{contrast_ratio, is_legal_bgr555};
use crate::validate::{check, CheckResult};
use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
pub struct HardwareReport {
    pub checks: Vec<CheckResult>,
}

#[derive(Serialize, Clone, Debug)]
pub struct FlashGuide {
    pub target: String,
    pub mapper: String,
    pub rom_size_bytes: usize,
    pub steps: Vec<String>,
    pub checks: Vec<CheckResult>,
}

/// Evaluate CRT safety on a 256-entry SNES BGR555 CGRAM palette and title-safe overscan margins.
pub fn check_crt_safety(cgram_bgr555: &[u16], margin_x: u8, margin_y: u8) -> HardwareReport {
    let mut checks = Vec::new();
    let bad_bit15: Vec<usize> = cgram_bgr555
        .iter()
        .enumerate()
        .filter(|(_, &c)| !is_legal_bgr555(c))
        .map(|(i, _)| i)
        .collect();
    if bad_bit15.is_empty() {
        checks.push(check("crt_bgr555_range", "pass", "all CGRAM entries valid 15-bit BGR555 (bit 15 cleared)"));
    } else {
        checks.push(check("crt_bgr555_range", "fail", format!("illegal CGRAM entries with bit 15 set: {bad_bit15:?}")));
    }

    // Check BG3 HUD white text (slot 3) contrast against backdrop (slot 0).
    if cgram_bgr555.len() >= 4 {
        let cr = contrast_ratio(cgram_bgr555[0], cgram_bgr555[3]);
        if cr >= 3.0 {
            checks.push(check("crt_contrast", "pass", format!("HUD/backdrop contrast ratio {cr:.2}:1")));
        } else {
            checks.push(check("crt_contrast", "warn", format!("low HUD/backdrop contrast ratio {cr:.2}:1")));
        }
    }

    if margin_x >= 8 && margin_y >= 8 {
        checks.push(check("crt_overscan", "pass", format!("safe margins {margin_x}px H / {margin_y}px V")));
    } else {
        checks.push(check("crt_overscan", "warn", format!("tight overscan margin {margin_x}px H / {margin_y}px V")));
    }

    HardwareReport { checks }
}

/// Generate hardware flash-cart instructions for a built SNES `.sfc` cartridge.
pub fn flash_guide(target: &str, rom: &[u8], mapper: &str) -> Result<FlashGuide, String> {
    let steps = match target {
        "fxpak_pro" => vec![
            "Format a FAT32 microSD card and copy the `.sfc` file into `/games/makeSNES/`.".into(),
            "Verify the ROM has no 512-byte SMC copier header (makeSNES outputs pure headerless `.sfc`).".into(),
            "Insert microSD into FXPAK Pro (SD2SNES Pro), boot SNES, select the ROM, and press A.".into(),
            "SRAM saves appear automatically under `/sd2snes/saves/<rom>.srm`.".into(),
        ],
        "super_everdrive" => vec![
            "Copy the headerless `.sfc` file to the SD card under `/SNES/`.".into(),
            "Both LoROM ($30) and HiROM ($31) FastROM builds are natively supported on Super EverDrive X5/X6.".into(),
            "Run a quick CRT overscan check on real hardware (NTSC 224p).".into(),
        ],
        "retrostage" => vec![
            "Connect the RetroStage Blaster programmer and select 'SNES LoROM/HiROM' cartridge type.".into(),
            "Verify ROM size (256 KB LoROM / 512 KB HiROM) matches the target PCB flash capacity.".into(),
            "Flash the headerless `.sfc` binary, verify checksum, and test on an unmodded SNES console.".into(),
        ],
        _ => {
            return Err(format!(
                "unknown flash target '{target}' (supported: fxpak_pro, super_everdrive, retrostage)"
            ))
        }
    };

    let size_ok = rom.len() >= 262_144 && rom.len().is_power_of_two();
    let checks = vec![
        if size_ok {
            check("flash_rom_size", "pass", format!("{} bytes (headerless power-of-2)", rom.len()))
        } else {
            check("flash_rom_size", "fail", format!("{} bytes is not a valid >=256KB power-of-2 SNES image", rom.len()))
        },
        check("flash_hardware_note", "warn", "emulator validation does not prove real SNES/SFC console compatibility"),
    ];

    Ok(FlashGuide {
        target: target.to_string(),
        mapper: mapper.to_string(),
        rom_size_bytes: rom.len(),
        steps,
        checks,
    })
}
