//! Headless Mesen 2.1.1 SNES screenshot, animated GIF, and contact-sheet strip exporter.
use crate::engine::MapLayout;
use crate::validate::{find_mesen, mesen_command, ReplaySpec};
use std::fs;
use std::path::Path;

/// Capture `count` evenly spaced gameplay PNG frames via Mesen 2.1.1 and encode to PNG, GIF, or strip.
pub fn capture_preview(
    rom_path: &Path,
    output: &Path,
    format: &str,
    genre: &str,
    replay: Option<&ReplaySpec>,
    frames: usize,
) -> Result<(), String> {
    let engine = crate::engine::require(genre)?;
    let mesen = find_mesen().ok_or("Mesen 2.1.1 not found (run ./scripts/setup.sh)")?;
    crate::ensure_parent(output)?;
    let n = frames.clamp(1, 24);
    let tmp = crate::make_private_temp_dir("makesnes_prev")?;
    let lua_path = tmp.join("capture.lua");
    let total_f = if format == "png" { 120u32 } else { 210u32 };
    let step = (total_f.saturating_sub(60) / (n as u32).max(1)).max(1);

    let inputs_lua = if let Some(rp) = replay {
        let mut s = String::new();
        for ri in &rp.inputs {
            let btns = crate::validate::btn_table_lua(&ri.buttons);
            s.push_str(&format!("  if f >= {} and f <= {} then {btns} end\n", ri.start, ri.end));
        }
        s
    } else {
        match engine.map_layout {
            MapLayout::VerticalRunGun => "  if f >= 22 and f <= 26 then inp.start = true end\n  if f >= 35 and f <= 210 then inp.up = true; inp.a = true end\n".into(),
            MapLayout::FightingArena | MapLayout::BrawlerBelt => "  if f >= 22 and f <= 26 then inp.start = true end\n  if f >= 45 and f <= 210 then inp.right = true; if f % 16 == 0 then inp.x = true end end\n".into(),
            MapLayout::SportsArena => "  if f >= 22 and f <= 26 then inp.start = true end\n  if f >= 45 and f <= 59 then inp.right = true; inp.up = true end\n  if f >= 70 and f <= 210 and f % 32 == 0 then inp.a = true end\n".into(),
            MapLayout::TacticsGrid => "  if f >= 22 and f <= 26 then inp.start = true end\n  if f >= 48 and f <= 210 then if f % 24 == 0 then inp.right = true elseif f % 24 == 6 then inp.a = true elseif f % 24 == 12 then inp.b = true end end\n".into(),
            MapLayout::TurnBasedRoom => "  if f >= 22 and f <= 26 then inp.start = true end\n  if f >= 45 and f <= 210 then inp.right = true; if f % 8 == 0 then inp.a = true end end\n".into(),
            MapLayout::RoomGrid => "  if f >= 22 and f <= 26 then inp.start = true end\n  if f >= 42 and f <= 46 then inp.a = true end\n  if f >= 58 and f <= 95 then inp.right = true end\n  if f >= 100 and f <= 135 then inp.down = true end\n  if f >= 140 and f <= 165 then inp.a = true end\n  if f >= 170 and f <= 200 then inp.left = true end\n".into(),
            MapLayout::Mode7Track => "  if f >= 22 and f <= 50 then inp.start = true end\n  if f >= 54 and f <= 210 then inp.a = true end\n  if f >= 65 and f <= 80 then inp.right = true end\n  if f >= 100 and f <= 112 then inp.left = true end\n".into(),
            MapLayout::ShmupGrid => "  if f >= 22 and f <= 26 then inp.start = true end\n  if f >= 42 and f <= 46 then inp.a = true end\n  if f >= 58 and f <= 210 then inp.a = true end\n  if f >= 65 and f <= 80 then inp.up = true end\n  if f >= 110 and f <= 125 then inp.down = true end\n".into(),
            MapLayout::PlatformerGrid => "  if f >= 22 and f <= 26 then inp.start = true end\n  if f >= 42 and f <= 46 then inp.a = true end\n  if f >= 58 and f <= 115 then inp.right = true; inp.y = true end\n  if f >= 120 and f <= 140 then inp.b = true; inp.right = true end\n  if f >= 145 and f <= 175 then inp.a = true; inp.right = true end\n".into(),
        }
    };

    let dir_esc = crate::lua_escape(&tmp.to_string_lossy());
    let lua = format!(r#"
local f = 0
local saved = 0
emu.addEventCallback(function()
  local inp = {{a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false}}
{inputs_lua}
  emu.setInput(inp, 0, 0)
end, emu.eventType.inputPolled)
emu.addEventCallback(function()
  f = f + 1
  if ({format_png}) then
    if f == {total_f} then
      local fh = io.open("{dir_esc}/f0.png", "wb")
      if fh then fh:write(emu.takeScreenshot()); fh:close() end
      emu.stop(0)
    end
  else
    if f >= 60 and saved < {n} and ((f - 60) % {step} == 0) then
      local fh = io.open(string.format("{dir_esc}/f%d.png", saved), "wb")
      if fh then fh:write(emu.takeScreenshot()); fh:close() end
      saved = saved + 1
    end
    if saved >= {n} or f >= {total_f} then emu.stop(0) end
  end
end, emu.eventType.endFrame)
"#, format_png = if format == "png" { "true" } else { "false" });

    fs::write(&lua_path, lua).map_err(crate::io_err)?;
    let _ = mesen_command(&mesen, rom_path, &lua_path, &tmp.join("xdg"), 45).output().map_err(crate::io_err)?;

    let res = match format {
        "png" => {
            fs::copy(tmp.join("f0.png"), output).map(|_| ()).map_err(crate::io_err)
        }
        "gif" => encode_gif_from_dir(&tmp, n, output),
        _ => Err(format!("unsupported preview format '{format}' (expected png, gif)")),
    };
    let _ = fs::remove_dir_all(&tmp);
    res
}

fn encode_gif_from_dir(dir: &Path, count: usize, out_path: &Path) -> Result<(), String> {
    let frames_img: Vec<_> = (0..count).map(|i| dir.join(format!("f{i}.png"))).filter(|p| p.is_file()).map(|p| crate::png_import::load_png(&p)).collect::<Result<Vec<_>, _>>()?;
    let first = frames_img.first().ok_or("no captured frames produced for GIF")?;
    let w = first.width as u16;
    let h = first.height as u16;
    let file = fs::File::create(out_path).map_err(crate::io_err)?;
    let mut encoder = gif::Encoder::new(file, w, h, &[]).map_err(crate::err_str)?;
    encoder.set_repeat(gif::Repeat::Infinite).map_err(crate::err_str)?;
    for img in &frames_img {
        let mut rgba = img.rgba.clone();
        let mut frame = gif::Frame::from_rgba_speed(w, h, &mut rgba, 10);
        frame.delay = 8; // 80ms per frame (~12.5 fps)
        encoder.write_frame(&frame).map_err(crate::err_str)?;
    }
    Ok(())
}
