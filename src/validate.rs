//! Static SNES ROM validator (LoROM/HiROM headers, checksum, vectors, CGRAM) and
//! live headless Mesen 2.1.1 SNES `--testrunner` Lua verifier (Mode 1, HDMA, SPC700 audio,
//! 12-button controls, 0 lag, <=32 sprites/scanline, <=34 sprite tiles/scanline, cycle budgets).
use crate::engine::MapLayout;
use crate::hardware::check_crt_safety;
use crate::spec::GameSpec;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const MAX_NTSC_LOGIC_CYCLES: u32 = 305_000;
/// Upper bound for one explicit replay; seed sweeps retain their smaller budget.
pub const MAX_REPLAY_FRAMES: u32 = 14_400;
pub const MAX_NTSC_NMI_CYCLES: u32 = 51_832;
/// Allow for interrupt entry and RTI, outside the debug callback interval.
pub const NMI_EDGE_ALLOWANCE: u32 = 128;

#[derive(Serialize, Clone, Debug)]
pub struct CheckResult {
    pub name: String,
    pub status: String, // "pass" | "warn" | "fail"
    pub detail: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<ReplaySample>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub replay_metrics: Option<ReplayMetrics>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub assertion_results: Vec<AssertionResult>,
}

#[derive(Serialize, Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ReplaySample {
    pub frame: u32,
    pub state: u8,
    pub level: u8,
    pub room: u8,
    pub px: u16,
    pub py: u8,
    pub cam_x: u16,
    pub score: u16,
    pub hp: u8,
    pub keys: u8,
    pub spc_hb: u8,
    pub spc_kon: u8,
    pub stage_items: u8,
    pub stage_goal: u8,
    pub stage_visual: u8,
    pub cutscene_index: u8,
    pub enemy_hp: u8,
    pub first_enemy_kind: u8,
    pub first_enemy_x: u16,
    pub first_enemy_y: u8,
    #[serde(default)]
    pub first_enemy_hp: u8,
    #[serde(default)]
    pub first_enemy_action: u8,
    #[serde(default)]
    pub first_enemy_action_ticks: u8,
    #[serde(default)]
    pub player_invuln: u8,
    #[serde(default)]
    pub checkpoint_x: u16,
    #[serde(default)]
    pub camera_floor_tile: u16,
    #[serde(default)]
    pub vertical_camera: u16,
    #[serde(default)]
    pub vertical_row_uploads: u8,
    #[serde(default)]
    pub vertical_ring_tile: u16,
    #[serde(default)]
    pub coop: u8,
    #[serde(default)]
    pub p2_x: u8,
    #[serde(default)]
    pub p2_y: u8,
    #[serde(default)]
    pub p2_hp: u8,
    #[serde(default)]
    pub p2_lives: u8,
    #[serde(default)]
    pub p1_weapon: u8,
    #[serde(default)]
    pub p2_weapon: u8,
    #[serde(default)]
    pub p1_weapon_mask: u8,
    #[serde(default)]
    pub p2_weapon_mask: u8,
    #[serde(default)]
    pub p1_shots: u8,
    #[serde(default)]
    pub p2_shots: u8,
    #[serde(default)]
    pub p1_projectiles: u8,
    #[serde(default)]
    pub p2_projectiles: u8,
    #[serde(default)]
    pub run_gun_kills: u8,
    #[serde(default)]
    pub run_gun_gate_wait: u8,
    #[serde(default)]
    pub run_gun_veteran: u8,
    #[serde(default)]
    pub run_gun_flux: u8,
    #[serde(default)]
    pub p1_aim_x: u8,
    #[serde(default)]
    pub p1_aim_y: u8,
    #[serde(default)]
    pub p2_aim_x: u8,
    #[serde(default)]
    pub p2_aim_y: u8,
    #[serde(default)]
    pub jrpg_active: u8,
    #[serde(default)]
    pub jrpg_choice: u8,
    #[serde(default)]
    pub jrpg_actor: u8,
    #[serde(default)]
    pub jrpg_ally_hp: u8,
    #[serde(default)]
    pub jrpg_remaining: u8,
    #[serde(default)]
    pub jrpg_turns: u8,
    #[serde(default)]
    pub jrpg_enemy_turns: u8,
    #[serde(default)]
    pub jrpg_wins: u8,
    #[serde(default)]
    pub jrpg_guard_actions: u8,
    #[serde(default)]
    pub jrpg_mend_actions: u8,
    #[serde(default)]
    pub jrpg_ally_turns: u8,
    #[serde(default)]
    pub tactics_phase: u8,
    #[serde(default)]
    pub tactics_moves: u8,
    #[serde(default)]
    pub tactics_attacks: u8,
    #[serde(default)]
    pub tactics_remaining: u8,
    #[serde(default)]
    pub tactics_turns: u8,
    #[serde(default)]
    pub tactics_enemy_moves: u8,
    #[serde(default)]
    pub tactics_enemy_hits: u8,
    #[serde(default)]
    pub tactics_kills: u8,
    #[serde(default)]
    pub tactics_steps: u8,
    #[serde(default)]
    pub tactics_strikes: u8,
    #[serde(default)]
    pub arc_round_wins: u8,
    #[serde(default)]
    pub arc_round_losses: u8,
    #[serde(default)]
    pub arc_remaining: u8,
    #[serde(default)]
    pub arc_clock: u8,
    #[serde(default)]
    pub arc_flight: u8,
    #[serde(default)]
    pub arc_goals: u8,
    #[serde(default)]
    pub arc_misses: u8,
    #[serde(default)]
    pub arc_light: u8,
    #[serde(default)]
    pub arc_heavy: u8,
    #[serde(default)]
    pub arc_blocks: u8,
    #[serde(default)]
    pub arc_kills: u8,
    pub enemy_projectiles: u8,
    pub tile_patches_applied: u8,
    pub patch_vram_tile: u16,
    #[serde(default)]
    pub race_speed: u8,
    #[serde(default)]
    pub race_time: u16,
    #[serde(default)]
    pub race_offroad: u8,
    #[serde(default)]
    pub race_boosts: u8,
    #[serde(default)]
    pub race_map_tile: u8,
    #[serde(default)]
    pub boss_hp: u8,
    #[serde(default)]
    pub boss_phase: u8,
    #[serde(default)]
    pub boss_phase_hp: u8,
    #[serde(default)]
    pub boss_warning: u8,
    #[serde(default)]
    pub boss_attack_clock: u8,
    #[serde(default)]
    pub boss_attack_period: u8,
    #[serde(default)]
    pub boss_shots: u8,
    #[serde(default)]
    pub boss_attack_events: u8,
    #[serde(default)]
    pub boss_phase_mask: u8,
    #[serde(default)]
    pub enemy_diagonal_shots: u8,
    #[serde(default)]
    pub mp: u8,
    #[serde(default)]
    pub relics: u8,
    #[serde(default)]
    pub relic_goal: u8,
    #[serde(default)]
    pub switch_on: u8,
    #[serde(default)]
    pub sram_valid: u8,
    #[serde(default)]
    pub story_flags0: u8,
    #[serde(default)]
    pub shots_fired: u8,
    #[serde(default)]
    pub lives: u8,
    #[serde(default)]
    pub dialog_open: u8,
}

#[derive(Serialize, Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct ReplayMetrics {
    pub frames_run: u32,
    pub lag_total: u32,
    pub max_scanline_sprites: u8,
    pub max_scanline_tiles: u8,
    pub max_logic_cycles: u32,
    pub max_nmi_cycles: u32,
    pub spc_heartbeat: u8,
    /// Number of frame-to-frame changes in the wrapping SPC heartbeat byte.
    #[serde(default)]
    pub spc_heartbeat_changes: u32,
    pub spc_kon_count: u8,
    pub bg_mode: u8,
    pub hdma_seen: bool,
    pub reached_state: u8,
    pub final_level: u8,
    pub final_score: u16,
    #[serde(default)]
    pub boss_phase_mask: u8,
    #[serde(default)]
    pub boss_shots: u8,
    #[serde(default)]
    pub boss_attack_events: u8,
    /// One-based stage slots, counts of completed non-dialogue gameplay updates.
    pub stage_updates: Vec<u32>,
    /// Main-loop work on frames without an intentional forced-blank upload.
    pub max_rendered_logic_cycles: u32,
    pub rendered_updates: u32,
    pub rendered_peak_state: u8,
    pub rendered_peak_level: u8,
    pub forced_blank_updates: u32,
    pub timing_instrumented: bool,
}

#[derive(Serialize, Clone, Debug)]
pub struct AssertionResult {
    pub metric: String,
    pub passed: bool,
    pub detail: String,
}

#[derive(Serialize, Clone, Debug, Default)]
pub struct EmuMetrics {
    pub frames: u32,
    pub hit_main_loop: bool,
    pub state_play: Option<u8>,
    pub bg_mode: Option<u8>,
    pub hdma_seen: bool,
    pub spc_ready: u8,
    pub spc_heartbeat: u8,
    pub spc_kon_count: u8,
    pub x0: u16,
    pub x_right: u16,
    pub x_left: u16,
    pub y0: u8,
    pub y_min: u8,
    pub y_down: u8,
    pub cam_max: u16,
    pub shots_fired: u8,
    pub dash_cnt: u8,
    pub interact_cnt: u8,
    pub joy2_seen: u8,
    pub lag_total: u32,
    pub max_scanline_sprites: u8,
    pub max_scanline_tiles: u8,
    pub max_logic_cycles: u32,
    pub max_nmi_cycles: u32,
    pub title_colors: u32,
}

#[derive(Serialize, Clone, Debug)]
pub struct ValidationReport {
    pub passed: bool,
    pub checks: Vec<CheckResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metrics: Option<EmuMetrics>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ReplayInput {
    pub start: u32,
    pub end: u32,
    pub buttons: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ReplayAssertion {
    pub metric: String,
    #[serde(default)]
    pub min: Option<u32>,
    #[serde(default)]
    pub max: Option<u32>,
    #[serde(default)]
    pub eq: Option<u32>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ReplaySpec {
    pub frames: u32,
    #[serde(default)]
    pub inputs: Vec<ReplayInput>,
    #[serde(default)]
    pub inputs_p2: Vec<ReplayInput>,
    #[serde(default)]
    pub sample_every: u32,
    #[serde(default)]
    pub assertions: Vec<ReplayAssertion>,
}

pub fn check(name: &str, status: &str, detail: impl Into<String>) -> CheckResult {
    CheckResult {
        name: name.into(),
        status: status.into(),
        detail: detail.into(),
        samples: Vec::new(),
        replay_metrics: None,
        assertion_results: Vec::new(),
    }
}

/// Parse `ld65` `.dbg` symbols into a `name -> 24-bit address` map.
pub fn parse_dbg_symbols(dbg: &str) -> BTreeMap<String, u32> {
    let mut map = BTreeMap::new();
    for line in dbg.lines() {
        if !line.starts_with("sym\t") {
            continue;
        }
        let mut name = None;
        let mut val = None;
        for field in line[4..].split(',') {
            if let Some(rest) = field.strip_prefix("name=\"") {
                name = rest.strip_suffix('"');
            } else if let Some(rest) = field.strip_prefix("val=0x") {
                val = u32::from_str_radix(rest, 16).ok();
            }
        }
        if let (Some(n), Some(v)) = (name, val) {
            map.entry(n.to_string()).or_insert(v);
        }
    }
    map
}

/// Infer ROM mapper (`"lorom"` or `"hirom"`) from SNES internal header bytes.
pub fn detect_mapper(rom: &[u8]) -> Option<&'static str> {
    if rom.len() >= 0x10000 && (rom[0xFFD5] == 0x31 || rom[0xFFD5] == 0x21) && ((rom[0xFFDC] as u16 | ((rom[0xFFDD] as u16) << 8)) ^ (rom[0xFFDE] as u16 | ((rom[0xFFDF] as u16) << 8))) == 0xFFFF {
        return Some("hirom");
    }
    if rom.len() >= 0x8000 && (rom[0x7FD5] == 0x30 || rom[0x7FD5] == 0x20) {
        return Some("lorom");
    }
    None
}

/// Run static SNES cartridge checks (size, header, checksum, complement, vectors, CGRAM CRT safety).
pub fn validate_static(rom: &[u8], dbg: Option<&str>, spec: Option<&GameSpec>) -> Vec<CheckResult> {
    let mut checks = Vec::new();
    if rom.len() >= 262_144 && rom.len().is_power_of_two() && rom.len().is_multiple_of(512) {
        checks.push(check("rom_size", "pass", format!("{} bytes (headerless power-of-2)", rom.len())));
    } else {
        checks.push(check("rom_size", "fail", format!("invalid SNES ROM size {} bytes", rom.len())));
        return checks;
    }

    let mapper = detect_mapper(rom).unwrap_or("lorom");
    let hdr = if mapper == "hirom" { 0xFFC0 } else { 0x7FC0 };
    let mode = rom[hdr + 0x15];
    if mode == 0x30 || mode == 0x31 {
        checks.push(check("map_mode", "pass", format!("{mapper} FastROM (mode ${mode:02X})")));
    } else {
        checks.push(check("map_mode", "fail", format!("unexpected map mode ${mode:02X}")));
    }

    if let Some(sp) = spec {
        if sp.mapper != mapper {
            checks.push(check("mapper_match", "fail", format!("ROM mapper '{mapper}' != spec '{}'", sp.mapper)));
        } else {
            checks.push(check("mapper_match", "pass", format!("mapper '{mapper}' matches spec")));
        }
    }

    let comp = (rom[hdr + 0x1C] as u16) | ((rom[hdr + 0x1D] as u16) << 8);
    let csum = (rom[hdr + 0x1E] as u16) | ((rom[hdr + 0x1F] as u16) << 8);
    let mut recomputed = rom.to_vec();
    recomputed[hdr + 0x1C] = 0xFF;
    recomputed[hdr + 0x1D] = 0xFF;
    recomputed[hdr + 0x1E] = 0x00;
    recomputed[hdr + 0x1F] = 0x00;
    let actual_sum = (recomputed.iter().map(|&b| b as u32).sum::<u32>() & 0xFFFF) as u16;
    if (comp ^ csum) == 0xFFFF && csum == actual_sum {
        checks.push(check("checksum", "pass", format!("checksum ${csum:04X} / comp ${comp:04X} valid")));
    } else {
        checks.push(check("checksum", "fail", format!("checksum mismatch: got ${csum:04X}/${comp:04X}, expected ${actual_sum:04X}")));
    }

    let reset_vec = (rom[hdr + 0x3C] as u16) | ((rom[hdr + 0x3D] as u16) << 8);
    let nmi_vec = (rom[hdr + 0x2A] as u16) | ((rom[hdr + 0x2B] as u16) << 8);
    if reset_vec >= 0x8000 && nmi_vec >= 0x8000 {
        checks.push(check("vectors", "pass", format!("RESET=${reset_vec:04X}, NMI=${nmi_vec:04X}")));
    } else {
        checks.push(check("vectors", "fail", format!("invalid vectors RESET=${reset_vec:04X} NMI=${nmi_vec:04X}")));
    }

    // Validate embedded CGRAM_DATA CRT safety if symbol map is present.
    if let Some(dbg_txt) = dbg {
        let syms = parse_dbg_symbols(dbg_txt);
        if let Some(&cg_addr) = syms.get("CGRAM_DATA") {
            let off = cpu_to_file_offset(cg_addr, mapper);
            if off + 512 <= rom.len() {
                let mut entries = [0u16; 256];
                for i in 0..256 {
                    entries[i] = (rom[off + i * 2] as u16) | ((rom[off + i * 2 + 1] as u16) << 8);
                }
                checks.extend(check_crt_safety(&entries, 8, 8).checks);
            }
        }
    }
    checks
}

/// Convert a 24-bit LoROM or HiROM address into a headerless `.sfc` file offset.
pub fn cpu_to_file_offset(addr: u32, mapper: &str) -> usize {
    if mapper == "hirom" {
        (addr & 0x3FFFFF) as usize
    } else {
        let bank = ((addr >> 16) & 0x7F) as usize;
        let lo = (addr & 0x7FFF) as usize;
        bank * 0x8000 + lo
    }
}

pub fn find_mesen() -> Option<PathBuf> {
    if let Ok(p) = std::env::var("MESEN_BIN") {
        let pb = PathBuf::from(p);
        if pb.is_file() {
            return Some(pb);
        }
    }
    if let Ok(path_os) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_os) {
            for name in ["Mesen", "mesen"] {
                let cand = dir.join(name);
                if cand.is_file() {
                    return Some(cand);
                }
            }
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        let p = PathBuf::from(home).join("tools/mesen/Mesen");
        if p.is_file() {
            return Some(p);
        }
    }
    None
}

pub fn mesen_command(mesen: &Path, rom: &Path, lua: &Path, xdg: &Path, timeout_secs: u32) -> Command {
    let cfg_dir = xdg.join("Mesen2");
    let _ = fs::create_dir_all(&cfg_dir);
    let cfg_file = cfg_dir.join("settings.json");
    if !cfg_file.exists() {
        let _ = fs::write(&cfg_file, "{}\n");
    }
    let mut cmd = Command::new(mesen);
    cmd.args([
        "--testrunner",
        &format!("--timeout={timeout_secs}"),
        "--debug.scriptWindow.allowIoOsAccess=true",
        "--snes.port1.type=SnesController",
        "--snes.port2.type=SnesController",
    ])
    .arg(rom)
    .arg(lua)
    .env("XDG_CONFIG_HOME", xdg);
    let libstdcxx = Path::new("/lib/x86_64-linux-gnu/libstdc++.so.6");
    if std::env::var_os("LD_PRELOAD").is_none() && libstdcxx.is_file() {
        cmd.env("LD_PRELOAD", libstdcxx);
    }
    cmd
}

/// Generate the SNES Mesen 2.1.1 smoke-validation Lua script using empirically verified APIs.
fn generate_smoke_lua(syms: &BTreeMap<String, u32>, layout: MapLayout, out_file: &Path, shot: Option<&Path>) -> String {
    let st_a = syms.get("state").copied().unwrap_or(0x00);
    let px_a = syms.get("px_lo").copied().unwrap_or(0x10);
    let py_a = syms.get("py_lo").copied().unwrap_or(0x12);
    let cx_a = syms.get("cam_x_lo").copied().unwrap_or(0x18);
    let lag_a = syms.get("lag_count").copied().unwrap_or(0x04);
    let fr_a = syms.get("frame").copied().unwrap_or(0x03);
    let sh_a = syms.get("shots_fired").copied().unwrap_or(0x0B);
    let in_a = syms.get("interact_cnt").copied().unwrap_or(0x0C);
    let da_a = syms.get("dash_cnt").copied().unwrap_or(0x0D);
    let j2_a = syms.get("joy2_seen").copied().unwrap_or(0x82);
    let spcr_a = syms.get("spc_ready").copied().unwrap_or(0x39);
    let main_a = syms.get("main_loop").copied().unwrap_or(0);
    let logic_a = syms.get("frame_logic_start").copied().unwrap_or(main_a);
    let wait_a = syms.get("frame_wait_ready").copied().unwrap_or(0);
    let blank_a = syms.get("level_force_blank").or_else(|| syms.get("upload_active_room")).copied().unwrap_or(0);
    let nmi_a = syms.get("nmi_handler").copied().unwrap_or(0);
    let nret_a = syms.get("nmi_return").copied().unwrap_or(0);

    let mut lua = String::new();
    let _ = writeln!(lua, "local out_file = \"{}\"", crate::lua_escape(&out_file.to_string_lossy()));
    let _ = writeln!(lua, "local shot_file = {}", match shot { Some(p) => format!("\"{}\"", crate::lua_escape(&p.to_string_lossy())), None => "nil".into() });
    let _ = writeln!(lua, "local f, hit_main, hdma_seen, bg_mode = 0, false, false, 0");
    let _ = writeln!(lua, "local st_play, x0, x_r, x_l, y0, y_min, y_d, cam_max = -1, 0, 0, 65535, 0, 255, 0, 0");
    let _ = writeln!(lua, "local max_spr, max_tiles, lag_total, prev_lag = 0, 0, 0, 0");
    let _ = writeln!(lua, "local logic_peak, nmi_peak, logic_s, nmi_s = 0, 0, nil, nil");
    let _ = writeln!(lua, "local title_colors, blanked = 0, false");
    if main_a > 0 {
        let _ = writeln!(lua, "emu.addMemoryCallback(function() hit_main = true end, emu.callbackType.exec, 0x{main_a:06X})");
    }
    if blank_a > 0 {
        let _ = writeln!(lua, "emu.addMemoryCallback(function() if logic_s then blanked=true end end, emu.callbackType.exec, 0x{blank_a:06X})");
    }
    if logic_a > 0 {
        let _ = writeln!(lua, "emu.addMemoryCallback(function() blanked=false; logic_s = (emu.read({st_a}, emu.memType.snesWorkRam) == 1) and emu.getState().masterClock or nil end, emu.callbackType.exec, 0x{logic_a:06X})");
    }
    if wait_a > 0 {
        let _ = writeln!(lua, "emu.addMemoryCallback(function() if logic_s then local d = emu.getState().masterClock - logic_s; if not blanked and d > logic_peak then logic_peak = d end; logic_s = nil end end, emu.callbackType.exec, 0x{wait_a:06X})");
    }
    if nmi_a > 0 && nret_a > 0 {
        let nmi_vec = nmi_a & 0xFFFF;
        let _ = writeln!(lua, "emu.addMemoryCallback(function() nmi_s = emu.getState().masterClock end, emu.callbackType.exec, 0x{nmi_vec:06X})");
        let _ = writeln!(lua, "emu.addMemoryCallback(function() if nmi_s then local d = emu.getState().masterClock - nmi_s; if d > nmi_peak then nmi_peak = d end; nmi_s = nil end end, emu.callbackType.exec, 0x{nret_a:06X})");
    }

    let genre_inputs = match layout {
        MapLayout::Mode7Track => r#"  if f >= 22 and f <= 50 then inp.start = true end
  if f >= 54 and f <= 185 then inp.a = true end
  if f >= 65 and f <= 78 then inp.right = true end
  if f >= 85 and f <= 96 then inp.left = true end
  if f >= 100 and f <= 107 then inp.y = true end"#,
        MapLayout::VerticalRunGun => r#"  if f >= 22 and f <= 26 then inp.start = true end
  if f >= 45 and f <= 55 then inp.right = true end
  if f >= 60 and f <= 70 then inp.left = true end
  if f >= 80 and f <= 185 then inp.up = true; inp.a = true end"#,
        MapLayout::FightingArena | MapLayout::BrawlerBelt => r#"  if f >= 22 and f <= 26 then inp.start = true end
  if f >= 45 and f <= 185 then inp.right = true; if f % 16 == 0 then inp.x = true end end
"#,
        MapLayout::SportsArena => r#"  if f >= 22 and f <= 26 then inp.start = true end
  if f >= 45 and f <= 59 then inp.right = true; inp.up = true end
  if f >= 70 and f <= 185 and f % 32 == 0 then inp.a = true end
"#,
        MapLayout::TacticsGrid => r#"  if f >= 22 and f <= 26 then inp.start = true end
  if f >= 48 and f <= 185 then if f % 24 == 0 then inp.right = true elseif f % 24 == 6 then inp.a = true elseif f % 24 == 12 then inp.b = true end end
"#,
        MapLayout::TurnBasedRoom => r#"  if f >= 22 and f <= 26 then inp.start = true end
  if f >= 45 and f <= 185 then inp.right = true; if f % 8 == 0 then inp.a = true end end
"#,
        MapLayout::RoomGrid => r#"  if f >= 22 and f <= 26 then inp.start = true end
  if f >= 42 and f <= 46 then inp.a = true end
  if f >= 58 and f <= 80 then inp.right = true end
  if f >= 84 and f <= 105 then inp.down = true end
  if f >= 110 and f <= 125 then inp.left = true end
  if f >= 130 and f <= 138 then inp.b = true end
  if f >= 142 and f <= 148 then inp.x = true end
  if f >= 152 and f <= 158 then inp.l = true end
  if f >= 162 and f <= 172 then inp.up = true end
  if f >= 176 and f <= 180 then inp.y = true end"#,
        MapLayout::ShmupGrid => r#"  if f >= 22 and f <= 26 then inp.start = true end
  if f >= 42 and f <= 46 then inp.a = true end
  if f >= 58 and f <= 80 then inp.right = true; inp.a = true end
  if f >= 84 and f <= 105 then inp.up = true; inp.a = true end
  if f >= 110 and f <= 125 then inp.down = true; inp.a = true end
  if f >= 130 and f <= 182 then inp.left = true; inp.x = true end"#,
        MapLayout::PlatformerGrid => r#"  if f >= 22 and f <= 26 then inp.start = true end
  if f >= 42 and f <= 46 then inp.a = true end
  if f >= 58 and f <= 105 then inp.right = true; inp.y = true end
  if f >= 110 and f <= 122 then inp.b = true; inp.right = true end
  if f >= 126 and f <= 132 then inp.a = true end
  if f >= 138 and f <= 144 then inp.l = true; inp.right = true end
  if f >= 158 and f <= 182 then inp.left = true end"#,
    };

    let _ = write!(lua, r#"
emu.addEventCallback(function()
  local inp = {{ a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false }}
{genre_inputs}
  emu.setInput(inp, 0, 0)
  local inp2 = {{ a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false }}
  if f >= 70 and f <= 76 then inp2.a = true end
  emu.setInput(inp2, 0, 1)
end, emu.eventType.inputPolled)

emu.addEventCallback(function()
  -- Mesen can deliver another callback before emu.stop takes effect.
  -- Freeze evidence at the requested frame; never overwrite it.
  if f >= 200 then return end
  f = f + 1
  local st = emu.getState()
  if st["ppu.bgMode"] and st["ppu.bgMode"] > 0 then bg_mode = st["ppu.bgMode"] end
  if st["dmaController.hdmaChannels"] and st["dmaController.hdmaChannels"] ~= 0 then hdma_seen = true end
  local gstate = emu.read({st_a}, emu.memType.snesWorkRam)
  local px = emu.read({px_a}, emu.memType.snesWorkRam) + emu.read({px_a}+1, emu.memType.snesWorkRam)*256
  local py = emu.read({py_a}, emu.memType.snesWorkRam)
  local cx = emu.read({cx_a}, emu.memType.snesWorkRam) + emu.read({cx_a}+1, emu.memType.snesWorkRam)*256
  local lag = emu.read({lag_a}, emu.memType.snesWorkRam)
  if lag ~= prev_lag then lag_total = lag_total + ((lag - prev_lag) % 256); prev_lag = lag end
  if gstate == 1 then
    if st_play < 0 then st_play = 1; x0 = px; x_r = px; x_l = px; y0 = py; y_min = py; y_d = py end
    if px > x_r then x_r = px end
    if px < x_l then x_l = px end
    if py < y_min then y_min = py end
    if py > y_d then y_d = py end
    if cx > cam_max then cam_max = cx end
  end
  if f == 20 then
    local seen = {{}}
    for i = 0, 255 do local c = emu.read(i*2, emu.memType.snesCgRam) + emu.read(i*2+1, emu.memType.snesCgRam)*256; seen[c] = true end
    for _ in pairs(seen) do title_colors = title_colors + 1 end
  end
  if f == 120 and shot_file then
    local png = emu.takeScreenshot()
    local fh = io.open(shot_file, "wb")
    if fh then fh:write(png); fh:close() end
  end
  -- Check SNES scanline sprite & tile limits (32 sprites / 34 8x8 tiles per scanline) once game OAM DMA has run.
  if emu.read({fr_a}, emu.memType.snesWorkRam) >= 2 and not st["ppu.forcedBlank"] then
    local line_spr, line_tiles = {{}}, {{}}
    for s = 0, 127 do
      local y = emu.read(s*4+1, emu.memType.snesSpriteRam)
      -- OBSEL selects the 8x8/16x16 pair. Count the actual OAM size bit,
      -- including sprites wrapping from the bottom into the top scanlines.
      local high = emu.read(512 + math.floor(s/4), emu.memType.snesSpriteRam)
      local width_tiles = 1 + math.floor(high / (2^(2*(s%4)+1))) % 2
      for dy=0,width_tiles*8-1 do
        local sy = (y + dy) % 256
        if sy < 224 then
          line_spr[sy] = (line_spr[sy] or 0) + 1
          line_tiles[sy] = (line_tiles[sy] or 0) + width_tiles
          if line_spr[sy] > max_spr then max_spr = line_spr[sy] end
          if line_tiles[sy] > max_tiles then max_tiles = line_tiles[sy] end
        end
      end
    end
  end
  if f >= 200 then
    local spc_hb = emu.read(0x0010, emu.memType.spcRam)
    local spc_kon = emu.read(0x0013, emu.memType.spcRam)
    local fh = io.open(out_file, "w")
    fh:write(string.format(
      '{{"frames":%d,"hit_main_loop":%s,"state_play":%d,"bg_mode":%d,"hdma_seen":%s,"spc_ready":%d,"spc_heartbeat":%d,"spc_kon_count":%d,"x0":%d,"x_right":%d,"x_left":%d,"y0":%d,"y_min":%d,"y_down":%d,"cam_max":%d,"shots_fired":%d,"dash_cnt":%d,"interact_cnt":%d,"joy2_seen":%d,"lag_total":%d,"max_scanline_sprites":%d,"max_scanline_tiles":%d,"max_logic_cycles":%d,"max_nmi_cycles":%d,"title_colors":%d}}\n',
      f, tostring(hit_main), st_play, bg_mode, tostring(hdma_seen),
      emu.read({spcr_a}, emu.memType.snesWorkRam), spc_hb, spc_kon,
      x0, x_r, x_l, y0, y_min, y_d, cam_max,
      emu.read({sh_a}, emu.memType.snesWorkRam), emu.read({da_a}, emu.memType.snesWorkRam),
      emu.read({in_a}, emu.memType.snesWorkRam), emu.read({j2_a}, emu.memType.snesWorkRam),
      lag_total, max_spr, max_tiles, logic_peak, nmi_peak, title_colors
    ))
    fh:close()
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#);
    lua
}

pub(crate) fn btn_table_lua(buttons: &[String]) -> String {
    let mut parts = Vec::new();
    for b in buttons {
        let k = b.to_ascii_lowercase();
        if ["a", "b", "x", "y", "l", "r", "start", "select", "up", "down", "left", "right"].contains(&k.as_str()) {
            parts.push(format!("inp.{k} = true"));
        }
    }
    parts.join("; ")
}

/// Run a targeted or full-campaign controller replay in headless Mesen 2.1.1.
pub fn run_replay(
    rom: &Path,
    dbg: Option<&str>,
    replay: &ReplaySpec,
    screenshot: Option<&Path>,
) -> Result<(ReplayMetrics, Vec<ReplaySample>, Vec<AssertionResult>), String> {
    let run = replay_inner(rom, dbg, replay, screenshot, None)?;
    Ok((run.metrics, run.samples, run.assertions))
}

/// A recorded controller run. Ordinary replay verification never invokes the pilot.
pub struct RecordedRun {
    pub metrics: ReplayMetrics,
    pub samples: Vec<ReplaySample>,
    pub assertions: Vec<AssertionResult>,
    pub replay: ReplaySpec,
}

/// Run a bounded, read-only test player against a compiled action-RPG.
/// This is an authoring tool, not part of the cartridge.
pub fn run_rpg_autoplay(rom: &Path, dbg: &str, frames: u32) -> Result<RecordedRun, String> {
    run_autoplay(rom, dbg, frames, include_str!("../scripts/rpg_autoplay.lua"))
}

/// Drive a native Mode 7 time trial using the actual VRAM road and controller.
pub fn run_race_autoplay(rom: &Path, dbg: &str, frames: u32) -> Result<RecordedRun, String> {
    run_autoplay(rom, dbg, frames, include_str!("../scripts/race_autoplay.lua"))
}

/// Drive a native run-and-gun stage with actual controller input, retaining
/// the recorded input timeline for independent replay verification.
pub fn run_run_gun_autoplay(rom: &Path, dbg: &str, frames: u32) -> Result<RecordedRun, String> {
    run_autoplay(rom, dbg, frames, include_str!("../scripts/run_gun_autoplay.lua"))
}

/// Record independent controller timelines for both native run-and-gun players.
pub fn run_run_gun_autoplay_coop(rom: &Path, dbg: &str, frames: u32) -> Result<RecordedRun, String> {
    let pilot = concat!("local rg_auto_coop=true\n", include_str!("../scripts/run_gun_autoplay.lua"));
    run_autoplay(rom, dbg, frames, pilot)
}

/// Record a full Veteran run using only ordinary title and gameplay input.
pub fn run_run_gun_autoplay_veteran(rom: &Path, dbg: &str, frames: u32) -> Result<RecordedRun, String> {
    let pilot = concat!("local rg_auto_veteran=true\n", include_str!("../scripts/run_gun_autoplay.lua"));
    run_autoplay(rom, dbg, frames, pilot)
}

/// Record a complete Veteran co-op run with independent, ordinary controller input.
pub fn run_run_gun_autoplay_veteran_coop(rom: &Path, dbg: &str, frames: u32) -> Result<RecordedRun, String> {
    let pilot = concat!("local rg_auto_veteran=true\nlocal rg_auto_coop=true\n", include_str!("../scripts/run_gun_autoplay.lua"));
    run_autoplay(rom, dbg, frames, pilot)
}

fn run_autoplay(rom: &Path, dbg: &str, frames: u32, pilot: &str) -> Result<RecordedRun, String> {
    let replay = ReplaySpec { frames, inputs: vec![], inputs_p2: vec![], sample_every: 4, assertions: vec![] };
    replay_inner(rom, Some(dbg), &replay, None, Some(pilot))
}

fn replay_inner(
    rom: &Path, dbg: Option<&str>, replay: &ReplaySpec, screenshot: Option<&Path>, pilot: Option<&str>,
) -> Result<RecordedRun, String> {
    let auto = pilot.is_some();
    let mesen = find_mesen().ok_or("Mesen 2.1.1 not found (run ./scripts/setup.sh)")?;
    let syms = dbg.map(parse_dbg_symbols).unwrap_or_default();
    let st_a = syms.get("state").copied().unwrap_or(0x00);
    let lv_a = syms.get("cur_level").copied().unwrap_or(0x01);
    let rm_a = syms.get("cur_room").copied().unwrap_or(0x02);
    let px_a = syms.get("px_lo").copied().unwrap_or(0x10);
    let py_a = syms.get("py_lo").copied().unwrap_or(0x12);
    let cx_a = syms.get("cam_x_lo").copied().unwrap_or(0x18);
    let sc_a = syms.get("score_lo").copied().unwrap_or(0x28);
    let hp_a = syms.get("hp").copied().unwrap_or(0x07);
    let ky_a = syms.get("keys").copied().unwrap_or(0x09);
    let lag_a = syms.get("lag_count").copied().unwrap_or(0x04);
    let fr_a = syms.get("frame").copied().unwrap_or(0x03);
    let main_a = syms.get("main_loop").copied().unwrap_or(0);
    let logic_a = syms.get("frame_logic_start").copied().unwrap_or(main_a);
    let wait_a = syms.get("frame_wait_ready").copied().unwrap_or(0);
    let nmi_a = syms.get("nmi_handler").copied().unwrap_or(0);
    let nret_a = syms.get("nmi_return").copied().unwrap_or(0);
    let blank_a = syms.get("level_force_blank").or_else(|| syms.get("upload_active_room")).copied().unwrap_or(0);
    let timing_instrumented = syms.contains_key("frame_logic_start") && logic_a > 0 && wait_a > 0 && nmi_a > 0 && nret_a > 0 && blank_a > 0;

    let tmp = crate::make_private_temp_dir("makesnes_replay")?;
    let metrics_path = tmp.join("replay.json");
    let lua_path = tmp.join("replay.lua");

    let mut lua = String::new();
    let _ = writeln!(lua, "local out_file = \"{}\"", crate::lua_escape(&metrics_path.to_string_lossy()));
    let _ = writeln!(lua, "local shot_file = {}", match screenshot { Some(p) => format!("\"{}\"", crate::lua_escape(&p.to_string_lossy())), None => "nil".into() });
    let _ = writeln!(lua, "local f, max_spr, max_tiles, lag_total, prev_lag, bg_mode, hdma_seen = 0, 0, 0, 0, 0, 0, false");
    let _ = writeln!(lua, "local logic_peak, nmi_peak, logic_s, nmi_s = 0, 0, nil, nil");
    let _ = writeln!(lua, "local samples, stage_updates, logic_stage = {{}}, {{}}, nil");
    let _ = writeln!(lua, "local rendered_peak, rendered_updates, blank_updates, blanked, was_play = 0, 0, 0, false, false; local start_state,start_level,peak_state,peak_level=0,0,0,0");
    if blank_a > 0 {
        let _ = writeln!(lua, "emu.addMemoryCallback(function() if logic_s then blanked = true end end, emu.callbackType.exec, 0x{blank_a:06X})");
    }
    let _ = writeln!(lua, "for i=1,32 do stage_updates[i]=0 end");
    if logic_a > 0 && wait_a > 0 {
        let _ = writeln!(lua, "emu.addMemoryCallback(function() logic_s = emu.getState().masterClock; blanked=false; start_state=emu.read({st_a}, emu.memType.snesWorkRam); start_level=emu.read({lv_a}, emu.memType.snesWorkRam); was_play=start_state == 1; logic_stage = was_play and start_level+1 or nil; if emu.read(0x33, emu.memType.snesWorkRam) ~= 0 then logic_stage=nil end end, emu.callbackType.exec, 0x{logic_a:06X})");
        let _ = writeln!(lua, "emu.addMemoryCallback(function() if logic_s then local d = emu.getState().masterClock - logic_s; if was_play and d > logic_peak then logic_peak = d end; if blanked then blank_updates=blank_updates+1 else rendered_updates=rendered_updates+1; if d > rendered_peak then rendered_peak=d; peak_state=start_state; peak_level=start_level end end; logic_s = nil; if logic_stage and logic_stage <= 32 and emu.read({lv_a}, emu.memType.snesWorkRam)+1 == logic_stage and emu.read({st_a}, emu.memType.snesWorkRam) == 1 and emu.read(0x33, emu.memType.snesWorkRam) == 0 then stage_updates[logic_stage] = stage_updates[logic_stage]+1 end; logic_stage=nil end end, emu.callbackType.exec, 0x{wait_a:06X})");
    }
    if nmi_a > 0 && nret_a > 0 {
        let nmi_vec = nmi_a & 0xFFFF;
        let _ = writeln!(lua, "emu.addMemoryCallback(function() nmi_s = emu.getState().masterClock end, emu.callbackType.exec, 0x{nmi_vec:06X})");
        let _ = writeln!(lua, "emu.addMemoryCallback(function() if nmi_s then local d = emu.getState().masterClock - nmi_s; if d > nmi_peak then nmi_peak = d end; nmi_s = nil end end, emu.callbackType.exec, 0x{nret_a:06X})");
    }
    let _ = writeln!(lua, "local auto_records, auto_records2, auto_mode, terminal_f, finished = {{}}, {{}}, {auto}, nil, false");
    let _ = writeln!(lua, "local previous_heartbeat, heartbeat_changes = nil, 0");
    if let Some(pilot) = pilot {
        lua.push_str(pilot);
        lua.push('\n');
    }
    lua.push_str("emu.addEventCallback(function()\n  local inp = {a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false}\n");
    if auto { lua.push_str("  auto_apply(inp, f)\n"); }
    for ri in &replay.inputs {
        let _ = writeln!(lua, "  if f >= {} and f <= {} then {} end", ri.start, ri.end, btn_table_lua(&ri.buttons));
    }
    lua.push_str("  emu.setInput(inp, 0, 0)\n  local inp2 = {a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false}\n");
    if auto { lua.push_str("  if auto_apply2 then auto_apply2(inp2, f) end\n"); }
    for ri in &replay.inputs_p2 {
        let _ = writeln!(lua, "  if f >= {} and f <= {} then {} end", ri.start, ri.end, btn_table_lua(&ri.buttons).replace("inp.", "inp2."));
    }
    lua.push_str("  emu.setInput(inp2, 0, 1)\nend, emu.eventType.inputPolled)\n");

    let vertical = syms.contains_key("rg_nmi_row");
    let jrpg = syms.contains_key("jrpg_battle_tick");
    let tactics = syms.contains_key("tactics_tick");
    let arcade = syms.contains_key("arcade_tick");
    let target_f = replay.frames.clamp(1, MAX_REPLAY_FRAMES);
    let sample_ev = replay.sample_every;
    let shot_f = (target_f / 2).max(1);
    let _ = write!(lua, r#"
emu.addEventCallback(function()
  -- Stop is asynchronous: preserve the first exact-frame snapshot.
  if finished or f >= {target_f} then return end
  f = f + 1
  local s_now=emu.read({st_a}, emu.memType.snesWorkRam)
  if auto_mode and (s_now==3 or s_now==4) and not terminal_f then terminal_f=f end
  local heartbeat=emu.read(0x0010, emu.memType.spcRam)
  if previous_heartbeat~=nil and heartbeat~=previous_heartbeat then heartbeat_changes=heartbeat_changes+1 end
  previous_heartbeat=heartbeat
  -- The SPC byte wraps at 256. A pilot waits at least 20 neutral frames
  -- after the terminal state and, within the original frame cap, waits
  -- past a zero wrap. Frozen audio still fails the independent change check.
  local complete = f >= {target_f} or (terminal_f and f >= terminal_f+20 and heartbeat~=0)
  local st = emu.getState()
  if st["ppu.bgMode"] and st["ppu.bgMode"] > 0 then bg_mode = st["ppu.bgMode"] end
  if st["dmaController.hdmaChannels"] and st["dmaController.hdmaChannels"] ~= 0 then hdma_seen = true end
  local lag = emu.read({lag_a}, emu.memType.snesWorkRam)
  if lag ~= prev_lag then lag_total = lag_total + ((lag - prev_lag) % 256); prev_lag = lag end
  if {sample_ev} > 0 and (f % {sample_ev} == 0 or complete) then
    local enemy_shots, enemy_diagonal = 0, 0
    local p1_projectiles, p2_projectiles=0,0
    if {vertical} then
      for j=0,5 do
        if emu.read(0x0F00+j, emu.memType.snesWorkRam) ~= 0 then
          if j<2 then p1_projectiles=p1_projectiles+1
          elseif j<4 then p2_projectiles=p2_projectiles+1
          else
            enemy_shots=enemy_shots+1
            if emu.read(0x0F12+j, emu.memType.snesWorkRam) ~= 0 and emu.read(0x0F18+j, emu.memType.snesWorkRam) ~= 0 then enemy_diagonal=enemy_diagonal+1 end
          end
        end
      end
    else
      for j=0,3 do
        if emu.read(0x0DA0+j, emu.memType.snesWorkRam) ~= 0 and emu.read(0x0DBC+j, emu.memType.snesWorkRam) ~= 0 then
          enemy_shots=enemy_shots+1
          if emu.read(0x0DB0+j, emu.memType.snesWorkRam) ~= 0 and emu.read(0x0DB4+j, emu.memType.snesWorkRam) ~= 0 then enemy_diagonal=enemy_diagonal+1 end
        end
      end
    end
    local patches=emu.read(0x8F, emu.memType.snesWorkRam)
    local patch_vram_tile=0
    if patches > 0 then
      local va=2*(emu.read(0x89, emu.memType.snesWorkRam)+256*emu.read(0x8B, emu.memType.snesWorkRam))
      patch_vram_tile=emu.read(va, emu.memType.snesVideoRam)+256*emu.read(va+1, emu.memType.snesVideoRam)
    end
    local race_map_tile=0
    if bg_mode == 7 then
      local x=emu.read({px_a}, emu.memType.snesWorkRam)+256*emu.read({px_a}+1, emu.memType.snesWorkRam)
      local d=emu.read({cx_a}, emu.memType.snesWorkRam)+256*emu.read({cx_a}+1, emu.memType.snesWorkRam)
      if x < 1024 and d < 1024 then
        local va=2*((127-math.floor(d/8))*128+math.floor(x/8))
        race_map_tile=emu.read(va, emu.memType.snesVideoRam)
      end
    end
    local function boss_byte(a) return bg_mode == 1 and emu.read(a, emu.memType.snesWorkRam) or 0 end
    local function rg_byte(a) return {vertical} and emu.read(a, emu.memType.snesWorkRam) or 0 end
    local function jrpg_byte(a) return {jrpg} and emu.read(a, emu.memType.snesWorkRam) or 0 end
    local function tactics_byte(a) return {tactics} and emu.read(a, emu.memType.snesWorkRam) or 0 end
    local function arcade_byte(a) return {arcade} and emu.read(a, emu.memType.snesWorkRam) or 0 end
    local vertical_camera, vertical_row_uploads, vertical_ring_tile=0,0,0
    if {vertical} then
      vertical_camera=emu.read(0x1A, emu.memType.snesWorkRam)+256*emu.read(0x1B, emu.memType.snesWorkRam)
      vertical_row_uploads=emu.read(0xBF, emu.memType.snesWorkRam)
      local va=2*(0x4000+(math.floor(vertical_camera/16)%32)*64+16)
      vertical_ring_tile=emu.read(va, emu.memType.snesVideoRam)+256*emu.read(va+1, emu.memType.snesVideoRam)
    end
    local camera_floor_tile=0
    if bg_mode == 1 then
      -- BG1 64x32 tilemap: read the row-11 metatile TL word at the camera's left edge.
      local col=math.floor((emu.read({cx_a}, emu.memType.snesWorkRam)+256*emu.read({cx_a}+1, emu.memType.snesWorkRam))/16)%32
      local va=2*(0x4000+math.floor(col/16)*0x400+22*32+(col%16)*2)
      camera_floor_tile=emu.read(va, emu.memType.snesVideoRam)+256*emu.read(va+1, emu.memType.snesVideoRam)
    end
    table.insert(samples, string.format('{{"frame":%d,"state":%d,"level":%d,"room":%d,"px":%d,"py":%d,"cam_x":%d,"score":%d,"hp":%d,"keys":%d,"spc_hb":%d,"spc_kon":%d,"stage_items":%d,"stage_goal":%d,"stage_visual":%d,"cutscene_index":%d,"enemy_hp":%d,"first_enemy_kind":%d,"first_enemy_x":%d,"first_enemy_y":%d,"first_enemy_hp":%d,"first_enemy_action":%d,"first_enemy_action_ticks":%d,"player_invuln":%d,"checkpoint_x":%d,"camera_floor_tile":%d,"vertical_camera":%d,"vertical_row_uploads":%d,"vertical_ring_tile":%d,"coop":%d,"p2_x":%d,"p2_y":%d,"p2_hp":%d,"p2_lives":%d,"p1_weapon":%d,"p2_weapon":%d,"p1_weapon_mask":%d,"p2_weapon_mask":%d,"p1_shots":%d,"p2_shots":%d,"p1_projectiles":%d,"p2_projectiles":%d,"run_gun_kills":%d,"run_gun_gate_wait":%d,"enemy_projectiles":%d,"tile_patches_applied":%d,"patch_vram_tile":%d,"race_speed":%d,"race_time":%d,"race_offroad":%d,"race_boosts":%d,"race_map_tile":%d,"boss_hp":%d,"boss_phase":%d,"boss_phase_hp":%d,"boss_warning":%d,"boss_attack_clock":%d,"boss_attack_period":%d,"boss_shots":%d,"boss_attack_events":%d,"boss_phase_mask":%d,"enemy_diagonal_shots":%d,"mp":%d,"relics":%d,"relic_goal":%d,"switch_on":%d,"sram_valid":%d,"story_flags0":%d,"shots_fired":%d,"lives":%d,"dialog_open":%d,"run_gun_veteran":%d,"run_gun_flux":%d,"p1_aim_x":%d,"p1_aim_y":%d,"p2_aim_x":%d,"p2_aim_y":%d,"jrpg_active":%d,"jrpg_choice":%d,"jrpg_actor":%d,"jrpg_ally_hp":%d,"jrpg_remaining":%d,"jrpg_turns":%d,"jrpg_enemy_turns":%d,"jrpg_wins":%d,"jrpg_guard_actions":%d,"jrpg_mend_actions":%d,"jrpg_ally_turns":%d,"tactics_phase":%d,"tactics_moves":%d,"tactics_attacks":%d,"tactics_remaining":%d,"tactics_turns":%d,"tactics_enemy_moves":%d,"tactics_enemy_hits":%d,"tactics_kills":%d,"tactics_steps":%d,"tactics_strikes":%d,"arc_round_wins":%d,"arc_round_losses":%d,"arc_remaining":%d,"arc_clock":%d,"arc_flight":%d,"arc_goals":%d,"arc_misses":%d,"arc_light":%d,"arc_heavy":%d,"arc_blocks":%d,"arc_kills":%d}}',
      f, emu.read({st_a}, emu.memType.snesWorkRam), emu.read({lv_a}, emu.memType.snesWorkRam),
      emu.read({rm_a}, emu.memType.snesWorkRam),
      emu.read({px_a}, emu.memType.snesWorkRam) + emu.read({px_a}+1, emu.memType.snesWorkRam)*256,
      emu.read({py_a}, emu.memType.snesWorkRam),
      emu.read({cx_a}, emu.memType.snesWorkRam) + emu.read({cx_a}+1, emu.memType.snesWorkRam)*256,
      emu.read({sc_a}, emu.memType.snesWorkRam) + emu.read({sc_a}+1, emu.memType.snesWorkRam)*256,
      emu.read({hp_a}, emu.memType.snesWorkRam), emu.read({ky_a}, emu.memType.snesWorkRam),
      emu.read(0x0010, emu.memType.spcRam), emu.read(0x0013, emu.memType.spcRam),
      emu.read(0x83, emu.memType.snesWorkRam), emu.read(0x84, emu.memType.snesWorkRam),
      emu.read(0x87, emu.memType.snesWorkRam), emu.read(0x3B, emu.memType.snesWorkRam),
      emu.read(0x85, emu.memType.snesWorkRam), emu.read(0x0D00, emu.memType.snesWorkRam),
      emu.read(0x0D10, emu.memType.snesWorkRam) + emu.read(0x0D20, emu.memType.snesWorkRam)*256,
      emu.read(0x0D30, emu.memType.snesWorkRam), boss_byte(0x0D40), boss_byte(0x0E00), boss_byte(0x0E10), boss_byte(0x30), boss_byte(0x74)+256*boss_byte(0x99), camera_floor_tile, vertical_camera, vertical_row_uploads, vertical_ring_tile, rg_byte(0xCC), rg_byte(0xC0), rg_byte(0xC1), rg_byte(0xC2), rg_byte(0xC3), rg_byte(0xCA), rg_byte(0xC8), rg_byte(0xDA), rg_byte(0xDB), rg_byte(0xDC), rg_byte(0xC9), p1_projectiles, p2_projectiles, rg_byte(0xDD), rg_byte(0xDE), enemy_shots, patches, patch_vram_tile,
      emu.read(0x90, emu.memType.snesWorkRam),
      emu.read(0x91, emu.memType.snesWorkRam)+256*emu.read(0x92, emu.memType.snesWorkRam),
      emu.read(0x93, emu.memType.snesWorkRam), emu.read(0x0A, emu.memType.snesWorkRam), race_map_tile,
      boss_byte(0x0E), boss_byte(0x7A), boss_byte(0x90), boss_byte(0x91),
      boss_byte(0x7B), boss_byte(0x94), boss_byte(0x92), boss_byte(0x93), boss_byte(0x98), enemy_diagonal, boss_byte(0x08), boss_byte(0xA8), boss_byte(0xA9), boss_byte(0xAA), emu.read(0x34, emu.memType.snesWorkRam), boss_byte(0x60), boss_byte(0x0B), emu.read(0x06, emu.memType.snesWorkRam), boss_byte(0x33), rg_byte(0xE2), rg_byte(0xE4), rg_byte(0xB7), rg_byte(0xB8), rg_byte(0xC6), rg_byte(0xC7), jrpg_byte(0xB1), jrpg_byte(0xB3), jrpg_byte(0xB4), jrpg_byte(0xB6), jrpg_byte(0xB8), jrpg_byte(0xB9), jrpg_byte(0xBA), jrpg_byte(0xBB), jrpg_byte(0xBC), jrpg_byte(0xBD), jrpg_byte(0xBE), tactics_byte(0xB1), tactics_byte(0xB2), tactics_byte(0xB3), tactics_byte(0xB8), tactics_byte(0xB9), tactics_byte(0xBA), tactics_byte(0xBB), tactics_byte(0xBC), tactics_byte(0xBD), tactics_byte(0xBE), arcade_byte(0xB1), arcade_byte(0xB2), arcade_byte(0xB3), arcade_byte(0xB4), arcade_byte(0xB6), arcade_byte(0xB7), arcade_byte(0xB8), arcade_byte(0xB9), arcade_byte(0xBA), arcade_byte(0xBB), arcade_byte(0xBC)))
  end
  if f == {shot_f} and shot_file then
    local fh = io.open(shot_file, "wb")
    if fh then fh:write(emu.takeScreenshot()); fh:close() end
  end
  if emu.read({fr_a}, emu.memType.snesWorkRam) >= 2 and not st["ppu.forcedBlank"] then
    local line_spr, line_tiles = {{}}, {{}}
    for s = 0, 127 do
      local y = emu.read(s*4+1, emu.memType.snesSpriteRam)
      -- OBSEL selects the 8x8/16x16 pair. Count the actual OAM size bit,
      -- including sprites wrapping from the bottom into the top scanlines.
      local high = emu.read(512 + math.floor(s/4), emu.memType.snesSpriteRam)
      local width_tiles = 1 + math.floor(high / (2^(2*(s%4)+1))) % 2
      for dy=0,width_tiles*8-1 do
        local sy = (y + dy) % 256
        if sy < 224 then
          line_spr[sy] = (line_spr[sy] or 0) + 1
          line_tiles[sy] = (line_tiles[sy] or 0) + width_tiles
          if line_spr[sy] > max_spr then max_spr = line_spr[sy] end
          if line_tiles[sy] > max_tiles then max_tiles = line_tiles[sy] end
        end
      end
    end
  end
  if complete then
    finished=true
    local fh = io.open(out_file, "w")
    fh:write(string.format(
      '{{"metrics":{{"frames_run":%d,"lag_total":%d,"max_scanline_sprites":%d,"max_scanline_tiles":%d,"max_logic_cycles":%d,"max_nmi_cycles":%d,"spc_heartbeat":%d,"spc_heartbeat_changes":%d,"spc_kon_count":%d,"bg_mode":%d,"hdma_seen":%s,"reached_state":%d,"final_level":%d,"final_score":%d,"boss_phase_mask":%d,"boss_shots":%d,"boss_attack_events":%d,"stage_updates":[%s],"max_rendered_logic_cycles":%d,"rendered_updates":%d,"rendered_peak_state":%d,"rendered_peak_level":%d,"forced_blank_updates":%d,"timing_instrumented":%s}},"samples":[%s],"auto":[%s],"auto2":[%s]}}\n',
      f, lag_total, max_spr, max_tiles, logic_peak, nmi_peak,
      heartbeat, heartbeat_changes, emu.read(0x0013, emu.memType.spcRam),
      bg_mode, tostring(hdma_seen),
      emu.read({st_a}, emu.memType.snesWorkRam), emu.read({lv_a}, emu.memType.snesWorkRam),
      emu.read({sc_a}, emu.memType.snesWorkRam) + emu.read({sc_a}+1, emu.memType.snesWorkRam)*256,
      bg_mode == 1 and emu.read(0x98, emu.memType.snesWorkRam) or 0,
      bg_mode == 1 and emu.read(0x92, emu.memType.snesWorkRam) or 0,
      bg_mode == 1 and emu.read(0x93, emu.memType.snesWorkRam) or 0,
      table.concat(stage_updates, ","), rendered_peak, rendered_updates, peak_state, peak_level, blank_updates, "{timing_instrumented}", table.concat(samples, ","), table.concat(auto_records, ","), table.concat(auto_records2, ",")
    ))
    fh:close()
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#);

    fs::write(&lua_path, lua).map_err(crate::io_err)?;
    let out = mesen_command(&mesen, rom, &lua_path, &tmp.join("xdg"), 60 + target_f / 60).output().map_err(crate::io_err)?;
    let raw = fs::read_to_string(&metrics_path).map_err(|_| {
        format!("Mesen replay did not produce metrics (exit {:?}): {}", out.status.code(), String::from_utf8_lossy(&out.stderr))
    })?;
    let _ = fs::remove_dir_all(&tmp);

    let parsed: serde_json::Value = serde_json::from_str(&raw).map_err(crate::err_str)?;
    let metrics: ReplayMetrics = serde_json::from_value(parsed["metrics"].clone()).map_err(crate::err_str)?;
    let samples: Vec<ReplaySample> = serde_json::from_value(parsed["samples"].clone()).map_err(crate::err_str)?;

    let mut assertion_results = Vec::new();
    for a in &replay.assertions {
        let actual = match a.metric.as_str() {
            "reached_state" => Some(metrics.reached_state as u32),
            "final_level" => Some(metrics.final_level as u32),
            "final_score" => Some(metrics.final_score as u32),
            "boss_phase_mask" => Some(metrics.boss_phase_mask as u32),
            "boss_shots" => Some(metrics.boss_shots as u32),
            "boss_attack_events" => Some(metrics.boss_attack_events as u32),
            "spc_heartbeat" => Some(metrics.spc_heartbeat as u32),
            "spc_heartbeat_changes" => Some(metrics.spc_heartbeat_changes),
            "spc_kon_count" => Some(metrics.spc_kon_count as u32),
            "lag_total" => Some(metrics.lag_total),
            "bg_mode" => Some(metrics.bg_mode as u32),
            "max_scanline_sprites" => Some(metrics.max_scanline_sprites as u32),
            "max_logic_cycles" => Some(metrics.max_logic_cycles),
            "max_nmi_cycles" => Some(metrics.max_nmi_cycles),
            "max_rendered_logic_cycles" => Some(metrics.max_rendered_logic_cycles),
            "rendered_updates" => Some(metrics.rendered_updates),
            "forced_blank_updates" => Some(metrics.forced_blank_updates),
            "max_scanline_tiles" => Some(metrics.max_scanline_tiles as u32),
            // Count actual initialized gameplay snapshots, not controller
            // activity alone: a second input port does not prove co-op.
            "coop_active_samples" => Some(samples.iter().filter(|s| s.state == 1 && s.coop == 1).count() as u32),
            "coop_two_alive_samples" => Some(samples.iter().filter(|s| s.state == 1 && s.coop == 1 && s.lives > 0 && s.p2_lives > 0).count() as u32),
            "coop_dual_fire_samples" => Some(samples.iter().filter(|s| s.state == 1 && s.coop == 1 && s.p1_projectiles > 0 && s.p2_projectiles > 0).count() as u32),
            "jrpg_turns" => samples.iter().map(|s| s.jrpg_turns).max().map(u32::from),
            "jrpg_enemy_turns" => samples.iter().map(|s| s.jrpg_enemy_turns).max().map(u32::from),
            "jrpg_ally_turns" => samples.iter().map(|s| s.jrpg_ally_turns).max().map(u32::from),
            "jrpg_wins" => samples.iter().map(|s| s.jrpg_wins).max().map(u32::from),
            "jrpg_guard_actions" => samples.iter().map(|s| s.jrpg_guard_actions).max().map(u32::from),
            "jrpg_mend_actions" => samples.iter().map(|s| s.jrpg_mend_actions).max().map(u32::from),
            "tactics_turns" => samples.iter().map(|s| s.tactics_turns).max().map(u32::from),
            "tactics_enemy_moves" => samples.iter().map(|s| s.tactics_enemy_moves).max().map(u32::from),
            "tactics_enemy_hits" => samples.iter().map(|s| s.tactics_enemy_hits).max().map(u32::from),
            "tactics_kills" => samples.iter().map(|s| s.tactics_kills).max().map(u32::from),
            "tactics_steps" => samples.iter().map(|s| s.tactics_steps).max().map(u32::from),
            "tactics_strikes" => samples.iter().map(|s| s.tactics_strikes).max().map(u32::from),
            "arc_round_wins" => samples.iter().map(|s| s.arc_round_wins).max().map(u32::from),
            "arc_goals" => samples.iter().map(|s| s.arc_goals).max().map(u32::from),
            "arc_misses" => samples.iter().map(|s| s.arc_misses).max().map(u32::from),
            "arc_light" => samples.iter().map(|s| s.arc_light).max().map(u32::from),
            "arc_heavy" => samples.iter().map(|s| s.arc_heavy).max().map(u32::from),
            "arc_blocks" => samples.iter().map(|s| s.arc_blocks).max().map(u32::from),
            "arc_kills" => samples.iter().map(|s| s.arc_kills).max().map(u32::from),
            metric => metric.strip_prefix("stage_").and_then(|s| s.strip_suffix("_updates"))
                .and_then(|s| s.parse::<usize>().ok()).and_then(|n| n.checked_sub(1))
                .and_then(|n| metrics.stage_updates.get(n).copied()).filter(|&n| n > 0),
        };
        let Some(actual) = actual else {
            assertion_results.push(AssertionResult { metric: a.metric.clone(), passed: false, detail: "unknown metric or unavailable stage evidence".into() });
            continue;
        };
        let mut ok = true;
        if let Some(m) = a.min { ok &= actual >= m; }
        if let Some(m) = a.max { ok &= actual <= m; }
        if let Some(e) = a.eq { ok &= actual == e; }
        assertion_results.push(AssertionResult {
            metric: a.metric.clone(),
            passed: ok,
            detail: format!("actual={actual}"),
        });
    }
    let mut recorded = replay.clone();
    if auto {
        let keys: Vec<(u32, u16)> = serde_json::from_value(parsed["auto"].clone()).map_err(crate::err_str)?;
        recorded.frames = metrics.frames_run;
        recorded.inputs = compress_controller(&keys);
        let keys2: Vec<(u32, u16)> = serde_json::from_value(parsed["auto2"].clone()).map_err(crate::err_str)?;
        recorded.inputs_p2 = compress_controller(&keys2);
    }
    Ok(RecordedRun { metrics, samples, assertions: assertion_results, replay: recorded })
}

// Convert the pilot's frame-indexed button bitsets into the existing replay
// format. Never fill an unobserved input-poll gap with a held button.
pub fn compress_controller(keys: &[(u32, u16)]) -> Vec<ReplayInput> {
    let names = ["a","b","x","y","l","r","start","select","up","down","left","right"];
    let mut spans: Vec<ReplayInput> = Vec::new();
    for &(frame, mask) in keys {
        let buttons = names.iter().enumerate().filter(|(i,_)| mask & (1 << i) != 0)
            .map(|(_,n)| (*n).to_string()).collect::<Vec<_>>();
        if buttons.is_empty() { continue; }
        if let Some(last) = spans.last_mut().filter(|s| s.end.checked_add(1)==Some(frame) && s.buttons==buttons) {
            last.end=frame;
        } else {
            spans.push(ReplayInput { start: frame, end: frame, buttons });
        }
    }
    spans
}

/// Full static + live Mesen 2.1.1 validation pipeline.
#[allow(clippy::too_many_arguments)]
pub fn validate_rom(
    rom_path: &Path,
    dbg_text: Option<&str>,
    spec: Option<&GameSpec>,
    genre: &str,
    strict: bool,
    screenshot: Option<&Path>,
    replay: Option<&ReplaySpec>,
    commit: Option<String>,
) -> Result<ValidationReport, String> {
    let engine = crate::engine::require(genre)?;
    let rom = crate::read_bytes_bounded(rom_path, crate::MAX_ROM_FILE_BYTES)?;
    let mut checks = validate_static(&rom, dbg_text, spec);
    let mut metrics = None;

    if let Some(mesen) = find_mesen() {
        let syms = dbg_text.map(parse_dbg_symbols).unwrap_or_default();
        let tmp = crate::make_private_temp_dir("makesnes_val")?;
        let metrics_path = tmp.join("metrics.json");
        let tmp_shot = screenshot.map(|_| tmp.join("shot.png"));
        let lua_path = tmp.join("smoke.lua");
        let lua = generate_smoke_lua(&syms, engine.map_layout, &metrics_path, tmp_shot.as_deref());
        fs::write(&lua_path, lua).map_err(crate::io_err)?;
        let out = mesen_command(&mesen, rom_path, &lua_path, &tmp.join("xdg"), 45).output().map_err(crate::io_err)?;
        if let (Some(src), Some(dst)) = (tmp_shot.as_deref(), screenshot) {
            if src.is_file() {
                crate::ensure_parent(dst)?;
                fs::copy(src, dst).map_err(crate::io_err)?;
            }
        }
        if let Ok(raw) = fs::read_to_string(&metrics_path) {
            let v: serde_json::Value = serde_json::from_str(&raw).map_err(crate::err_str)?;
            let em = EmuMetrics {
                frames: v["frames"].as_u64().unwrap_or(0) as u32,
                hit_main_loop: v["hit_main_loop"].as_bool().unwrap_or(false),
                state_play: v["state_play"].as_i64().map(|n| n.max(0) as u8),
                bg_mode: v["bg_mode"].as_u64().map(|n| n as u8),
                hdma_seen: v["hdma_seen"].as_bool().unwrap_or(false),
                spc_ready: v["spc_ready"].as_u64().unwrap_or(0) as u8,
                spc_heartbeat: v["spc_heartbeat"].as_u64().unwrap_or(0) as u8,
                spc_kon_count: v["spc_kon_count"].as_u64().unwrap_or(0) as u8,
                x0: v["x0"].as_u64().unwrap_or(0) as u16,
                x_right: v["x_right"].as_u64().unwrap_or(0) as u16,
                x_left: v["x_left"].as_u64().unwrap_or(0) as u16,
                y0: v["y0"].as_u64().unwrap_or(0) as u8,
                y_min: v["y_min"].as_u64().unwrap_or(0) as u8,
                y_down: v["y_down"].as_u64().unwrap_or(0) as u8,
                cam_max: v["cam_max"].as_u64().unwrap_or(0) as u16,
                shots_fired: v["shots_fired"].as_u64().unwrap_or(0) as u8,
                dash_cnt: v["dash_cnt"].as_u64().unwrap_or(0) as u8,
                interact_cnt: v["interact_cnt"].as_u64().unwrap_or(0) as u8,
                joy2_seen: v["joy2_seen"].as_u64().unwrap_or(0) as u8,
                lag_total: v["lag_total"].as_u64().unwrap_or(0) as u32,
                max_scanline_sprites: v["max_scanline_sprites"].as_u64().unwrap_or(0) as u8,
                max_scanline_tiles: v["max_scanline_tiles"].as_u64().unwrap_or(0) as u8,
                max_logic_cycles: v["max_logic_cycles"].as_u64().unwrap_or(0) as u32,
                max_nmi_cycles: v["max_nmi_cycles"].as_u64().unwrap_or(0) as u32,
                title_colors: v["title_colors"].as_u64().unwrap_or(0) as u32,
            };
            checks.push(check("emu_boot", if em.hit_main_loop { "pass" } else { "fail" }, format!("frames={}, main_loop={}", em.frames, em.hit_main_loop)));
            let expected_mode = engine.ppu_mode;
            let mode_check = if expected_mode == 7 { "emu_mode7" } else { "emu_mode1" };
            checks.push(check(mode_check, if em.bg_mode == Some(expected_mode) { "pass" } else { "fail" }, format!("bgMode={:?}", em.bg_mode)));
            checks.push(check("emu_hdma", if em.hdma_seen { "pass" } else { "fail" }, format!("hdma_seen={}", em.hdma_seen)));
            checks.push(check("emu_spc_audio", if em.spc_heartbeat > 0 && em.spc_kon_count > 0 { "pass" } else { "fail" }, format!("ready={}, heartbeat={}, kon={}", em.spc_ready, em.spc_heartbeat, em.spc_kon_count)));
            checks.push(check("emu_move_x", if em.x_right > em.x0 { "pass" } else { "fail" }, format!("x0={}, x_right={}, x_left={}", em.x0, em.x_right, em.x_left)));
            checks.push(check("emu_action", if em.shots_fired > 0 || em.dash_cnt > 0 || em.interact_cnt > 0 { "pass" } else { "fail" }, format!("shots={}, dash={}, interact={}", em.shots_fired, em.dash_cnt, em.interact_cnt)));
            checks.push(check("emu_joy2", if em.joy2_seen > 0 { "pass" } else { "fail" }, format!("joy2_seen={}", em.joy2_seen)));
            checks.push(check("emu_lag", if em.lag_total == 0 { "pass" } else { "fail" }, format!("lag_total={}", em.lag_total)));
            checks.push(check("emu_sprite_limit", if em.max_scanline_sprites <= 32 && em.max_scanline_tiles <= 34 { "pass" } else { "fail" }, format!("sprites={}/32, tiles={}/34", em.max_scanline_sprites, em.max_scanline_tiles)));
            if syms.contains_key("nmi_handler") && syms.contains_key("frame_wait_ready") {
                let cyc_ok = em.max_logic_cycles > 0
                    && em.max_logic_cycles <= MAX_NTSC_LOGIC_CYCLES
                    && em.max_nmi_cycles > 0
                    && em.max_nmi_cycles <= MAX_NTSC_NMI_CYCLES;
                checks.push(check("emu_cycles", if cyc_ok { "pass" } else { "fail" }, format!("logic={}/{} master, nmi={}/{} master", em.max_logic_cycles, MAX_NTSC_LOGIC_CYCLES, em.max_nmi_cycles, MAX_NTSC_NMI_CYCLES)));
            }
            metrics = Some(em);
        } else {
            checks.push(check("emu_boot", "fail", format!("Mesen 2 produced no metrics (exit {:?}): {}", out.status.code(), String::from_utf8_lossy(&out.stderr))));
        }
        let _ = fs::remove_dir_all(&tmp);

        if let Some(rp) = replay {
            let (rm, samples, asserts) = run_replay(rom_path, dbg_text, rp, None)?;
            let all_ok = asserts.iter().all(|a| a.passed)
                && rm.frames_run == rp.frames.clamp(1, MAX_REPLAY_FRAMES)
                && rm.lag_total == 0
                && rm.max_scanline_sprites <= 32
                && rm.max_scanline_tiles <= 34
                && rm.spc_heartbeat > 0
                && rm.spc_kon_count > 0;
            let timing_ok = rm.timing_instrumented
                && rm.rendered_updates > 0
                && rm.max_rendered_logic_cycles > 0
                && rm.max_rendered_logic_cycles <= MAX_NTSC_LOGIC_CYCLES
                && rm.max_nmi_cycles > 0
                && rm.max_nmi_cycles.saturating_add(NMI_EDGE_ALLOWANCE) <= MAX_NTSC_NMI_CYCLES;
            checks.push(check("emu_replay_timing", if timing_ok { "pass" } else if strict { "fail" } else { "warn" },
                format!("rendered logic={}/{} master; NMI incl. allowance={}/{} master; {} rendered and {} forced-blank updates; peak state={}, level={}; instrumented={}",
                    rm.max_rendered_logic_cycles, MAX_NTSC_LOGIC_CYCLES, rm.max_nmi_cycles.saturating_add(NMI_EDGE_ALLOWANCE),
                    MAX_NTSC_NMI_CYCLES, rm.rendered_updates, rm.forced_blank_updates, rm.rendered_peak_state, rm.rendered_peak_level, rm.timing_instrumented)));
            let mut cr = check("emu_replay", if all_ok { "pass" } else { "fail" }, format!("frames={}, state={}, level={}, score={}, lag={}", rm.frames_run, rm.reached_state, rm.final_level, rm.final_score, rm.lag_total));
            cr.samples = samples;
            cr.replay_metrics = Some(rm);
            cr.assertion_results = asserts;
            checks.push(cr);
        }
    } else if strict {
        checks.push(check("emu_boot", "fail", "Mesen 2.1.1 not installed (required for --strict)"));
    } else {
        checks.push(check("emu_boot", "warn", "Mesen 2.1.1 not found; skipped runtime checks"));
    }

    let passed = if strict {
        checks.iter().all(|c| c.status == "pass")
    } else {
        checks.iter().all(|c| c.status != "fail")
    };
    Ok(ValidationReport {
        passed,
        checks,
        metrics,
        screenshot: screenshot.map(|p| p.to_string_lossy().to_string()),
        commit,
    })
}

/// Format a `ValidationReport` as Markdown.
pub fn format_report_md(report: &ValidationReport) -> String {
    let mut out = String::new();
    let _ = writeln!(out, "# makeSNES Validation Report\n");
    let _ = writeln!(out, "- **Passed**: `{}`", report.passed);
    if let Some(ref c) = report.commit {
        let _ = writeln!(out, "- **Commit**: `{c}`");
    }
    out.push_str("\n| Check | Status | Detail |\n| --- | --- | --- |\n");
    for c in &report.checks {
        let _ = writeln!(out, "| `{}` | `{}` | {} |", c.name, c.status, c.detail);
    }
    for c in &report.checks {
        if let Some(ref m) = c.replay_metrics {
            out.push_str("\n## Campaign evidence\n\n");
            let _ = writeln!(out, "- Replay timing: rendered logic peak {} master clocks, all gameplay logic peak {}, NMI peak {} (+{} edge allowance); {} rendered updates and {} intentional forced-blank updates.", m.max_rendered_logic_cycles, m.max_logic_cycles, m.max_nmi_cycles, NMI_EDGE_ALLOWANCE, m.rendered_updates, m.forced_blank_updates);
            let _ = writeln!(out, "- Completed stage gameplay updates: {:?}", m.stage_updates.iter().enumerate().filter(|(_, n)| **n > 0).map(|(i, n)| (i + 1, *n)).collect::<Vec<_>>());
            if m.boss_phase_mask != 0 {
                let _ = writeln!(out, "- Boss encounter: phase mask {:#05b}; {} successfully spawned boss projectiles in {} attacks.", m.boss_phase_mask, m.boss_shots, m.boss_attack_events);
            }
            out.push_str("\n| Assertion | Passed | Evidence |\n| --- | --- | --- |\n");
            for a in &c.assertion_results {
                let _ = writeln!(out, "| `{}` | `{}` | {} |", a.metric, a.passed, a.detail);
            }
        }
    }
    out
}
