//! Agent-facing iteration helpers: asset/music/budget audit, ROM inspection, and replay playtest.
use crate::{build, music, spec, spc, validate};
use serde_json::{json, Value};
use std::path::Path;

/// Audit a `GameSpec` against SNES VRAM, CGRAM, SPC700 BRR, and level/story budgets.
pub fn audit_spec(sp: &spec::GameSpec) -> Result<Value, String> {
    sp.validate()?;
    let def_music = music::default_music_spec(&sp.genre);
    let m = sp.music.as_ref().unwrap_or(&def_music);
    let cm = music::compile_music(m, Some(sp.audio.echo_reverb))?;
    let compiled_spc = spc::compile_spc_with_pan(&cm, cm.echo, cm.echo_feedback, sp.audio.stereo_pan)?;
    let packed = crate::art::pack_assets_for_genre(
        crate::stage::resolve_stage_theme(sp, 0),
        &sp.genre,
        &sp.player.sprite,
        &sp.enemies,
        sp.collectibles.first().map(String::as_str).unwrap_or("gem"),
        None,
        None,
    )?;
    if packed.bg1_tiles_used > sp.tile_budget as usize {
        return Err(format!("BG1 tile count {} exceeds tile_budget {}", packed.bg1_tiles_used, sp.tile_budget));
    }
    let story_issues = crate::story::analyze_story_graph(sp);
    Ok(json!({
        "title": sp.title,
        "genre": sp.genre,
        "mapper": sp.mapper,
        "vram": {
            "bg1_tiles_used": packed.bg1_tiles_used,
            "bg1_tiles_budget": sp.tile_budget,
            "obj_tiles_used": packed.obj_tiles_used,
            "obj_tiles_budget": 512,
            "sprite_budget": sp.sprite_budget,
        },
        "spc700": {
            "driver_bytes": compiled_spc.driver_bytes,
            "song_bytes": compiled_spc.song_bytes,
            "brr_bytes": compiled_spc.brr_bytes,
            "echo_enabled": cm.echo,
            "stereo_pan": sp.audio.stereo_pan,
        },
        "story_issues": story_issues,
    }))
}

/// Inspect a built `.sfc` ROM's header, checksum, mapper, SHA-256, and optional `.dbg` symbols.
pub fn inspect_rom(rom_path: &Path, dbg_path: Option<&Path>) -> Result<Value, String> {
    let rom = crate::read_bytes_bounded(rom_path, crate::MAX_ROM_FILE_BYTES)?;
    let mapper = validate::detect_mapper(&rom).unwrap_or("unknown");
    let hdr = if mapper == "hirom" { 0xFFC0 } else { 0x7FC0 };
    let (title, checksum, complement, mode) = if rom.len() >= hdr + 0x20 {
        let t = String::from_utf8_lossy(&rom[hdr..hdr + 21]).trim_end().to_string();
        let comp = (rom[hdr + 0x1C] as u16) | ((rom[hdr + 0x1D] as u16) << 8);
        let csum = (rom[hdr + 0x1E] as u16) | ((rom[hdr + 0x1F] as u16) << 8);
        (t, csum, comp, rom[hdr + 0x15])
    } else {
        (String::new(), 0, 0, 0)
    };
    let symbols = match dbg_path {
        Some(p) if p.is_file() => {
            let txt = crate::read_text_bounded(p, crate::MAX_TEXT_FILE_BYTES)?;
            validate::parse_dbg_symbols(&txt)
        }
        _ => Default::default(),
    };
    Ok(json!({
        "path": rom_path.display().to_string(),
        "bytes": rom.len(),
        "sha256": build::sha256_hex(&rom),
        "mapper": mapper,
        "map_mode": format!("${mode:02X}"),
        "title": title,
        "checksum": format!("${checksum:04X}"),
        "complement": format!("${complement:04X}"),
        "symbol_count": symbols.len(),
    }))
}
