//! Sandboxed JSON-RPC 2.0 stdio MCP server exposing 12 makeSNES authoring/verification tools.
use crate::{build, iteration, level, music, png_import, preview, spec, story, validate};
use serde_json::{json, Value};
use std::fs;
use std::io::{BufRead, Read, Write};
use std::path::{Path, PathBuf};

pub const MAX_MCP_LINE_BYTES: usize = 1024 * 1024;
pub const MCP_VERSION: &str = "2025-11-25";

/// Resolve a tool path inside `root`, rejecting escapes, NUL bytes, and write symlinks.
pub fn resolve_in_root(root: &Path, raw: &str, must_exist: bool) -> Result<PathBuf, String> {
    if raw.is_empty() || raw.contains('\0') {
        return Err("path must be non-empty and contain no NUL bytes".into());
    }
    let canon_root = fs::canonicalize(root).map_err(crate::io_err)?;
    let p = Path::new(raw);
    let candidate = if p.is_absolute() { p.to_path_buf() } else { canon_root.join(p) };
    let resolved = if must_exist {
        fs::canonicalize(&candidate).map_err(crate::io_err)?
    } else {
        let mut cur = candidate.as_path();
        let mut tail = Vec::new();
        loop {
            if fs::symlink_metadata(cur).is_ok_and(|m| m.file_type().is_symlink()) {
                return Err(format!("refusing to write through symlink '{raw}'"));
            }
            if cur.exists() {
                break;
            }
            let name = cur.file_name().ok_or("invalid output path")?;
            tail.push(name.to_os_string());
            cur = cur.parent().unwrap();
        }
        let mut base = fs::canonicalize(cur).map_err(crate::io_err)?;
        base.extend(tail.into_iter().rev());
        base
    };
    if !resolved.starts_with(&canon_root) {
        return Err(format!("path '{raw}' escapes sandbox root {}", canon_root.display()));
    }
    Ok(resolved)
}

/// Sidecar symbol maps are separate filesystem paths and require the same sandbox checks.
fn read_dbg_path(root: &Path, rom: &Path) -> Result<Option<PathBuf>, String> {
    crate::dbg_path_for(rom)
        .filter(|p| p.is_file())
        .map(|p| resolve_in_root(root, &p.to_string_lossy(), true))
        .transpose()
}

pub fn tool_definitions() -> Value {
    json!({
        "tools": [
            { "name": "makesnes_capabilities", "description": "Discover native engines, supported authoring features, schema documents, and limits before designing a game. Unsupported mechanics need native engine development.", "inputSchema": { "type": "object", "properties": {} } },
            { "name": "makesnes_check", "description": "Preflight an authored GameSpec and optional inline level_data against the compiler's map rules and default-asset/music budgets; returns exact resolved maps and diagnostics, not a gameplay verification.", "inputSchema": { "type": "object", "properties": { "spec": { "type": "object" }, "level_data": { "description": "Inline ASCII campaign (14 rows per stage, separated by ---) or level JSON object/array (exactly spec.levels stages).", "type": ["string", "object", "array"] } }, "required": ["spec"] } },
            { "name": "makesnes_plan", "description": "Draft a starter GameSpec with explicit native genre or keyword selection; use makesnes_capabilities and makesnes_check to author original gameplay within native engine limits.", "inputSchema": { "type": "object", "properties": { "idea": { "type": "string" }, "seed": { "type": "integer" }, "genre": { "type": "string", "description": "Explicit native engine; overrides keyword selection." } }, "required": ["idea"] } },
            { "name": "makesnes_build", "description": "Compile an authored GameSpec or starter idea into a deterministic LoROM/HiROM .sfc ROM + .dbg map. Accepts inline level_data or a sandboxed levels path.", "inputSchema": { "type": "object", "properties": { "idea": { "type": "string" }, "spec": { "type": "object" }, "assets": { "type": "string" }, "levels": { "type": "string" }, "level_data": { "description": "Inline ASCII campaign or level JSON object/array; mutually exclusive with levels path.", "type": ["string", "object", "array"] }, "music": { "type": "string" }, "output": { "type": "string" } }, "required": ["output"] } },
            { "name": "makesnes_validate", "description": "Validate a .sfc ROM statically and with headless Mesen 2.1.1 (Mode 1, HDMA, SPC700 audio, OAM, cycles).", "inputSchema": { "type": "object", "properties": { "rom": { "type": "string" }, "genre": { "type": "string" }, "strict": { "type": "boolean" } }, "required": ["rom"] } },
            { "name": "makesnes_preview", "description": "Capture a PNG screenshot or animated GIF from a .sfc ROM via Mesen 2.1.1.", "inputSchema": { "type": "object", "properties": { "rom": { "type": "string" }, "output": { "type": "string" }, "format": { "type": "string" }, "genre": { "type": "string" }, "frames": { "type": "integer" } }, "required": ["rom", "output"] } },
            { "name": "makesnes_story", "description": "Lint story graph or emit 28x4 word-wrapped dialog pages.", "inputSchema": { "type": "object", "properties": { "spec": { "type": "object" }, "wrap": { "type": "string" } } } },
            { "name": "makesnes_level", "description": "Generate deterministic 14-row levels (run-and-gun: up to 8 stages and 12 screens); pass a GameSpec to export exact maps and resolved native campaign rules.", "inputSchema": { "type": "object", "properties": { "spec": { "type": "object" }, "genre": { "type": "string" }, "levels": { "type": "integer" }, "screens": { "type": "integer" }, "seed": { "type": "integer" }, "room_cols": { "type": "integer", "minimum": 1, "maximum": 4 } }, "anyOf": [{"required": ["spec"]}, {"required": ["genre"]}] } },
            { "name": "makesnes_audit", "description": "Audit VRAM tile budgets, SPC700 BRR/song sizes, and story graph issues for a GameSpec.", "inputSchema": { "type": "object", "properties": { "spec": { "type": "object" } }, "required": ["spec"] } },
            { "name": "makesnes_inspect", "description": "Inspect SNES internal header, checksum, mapper, SHA-256, and symbol counts.", "inputSchema": { "type": "object", "properties": { "rom": { "type": "string" } }, "required": ["rom"] } },
            { "name": "makesnes_playtest", "description": "Run a targeted controller replay with assertions in headless Mesen 2.1.1.", "inputSchema": { "type": "object", "properties": { "rom": { "type": "string" }, "replay": { "type": "object" } }, "required": ["rom", "replay"] } },
            { "name": "makesnes_sweep", "description": "Compare up to eight generated progression-RPG or Mode 7 racing seeds through bounded native controller playtests and independently verify winning replays.", "inputSchema": { "type": "object", "properties": { "spec": { "type": "object" }, "seeds": { "type": "integer", "minimum": 1, "maximum": 8 }, "frames": { "type": "integer", "minimum": 120, "maximum": 7200 } }, "required": ["spec"] } }
        ]
    })
}

fn sweep_bound(args: &Value, name: &str, default: u32, min: u32, max: u32) -> Result<u32, String> {
    if let Some(v) = args.get(name) {
        v.as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| (min..=max).contains(n))
            .ok_or_else(|| format!("{name} must be an integer in {min}..={max}"))
    } else {
        Ok(default)
    }
}

/// Inline level authoring uses the existing parsers and never writes temporary files.
fn inline_levels(args: &Value, spec: &spec::GameSpec) -> Result<Option<Vec<level::Level>>, String> {
    let Some(data) = args.get("level_data") else { return Ok(None); };
    if args.get("levels").is_some() {
        return Err("provide either inline level_data or a levels path, not both".into());
    }
    let levels = if let Some(ascii) = data.as_str() {
        level::parse_ascii_levels(ascii, &spec.genre)?
    } else {
        level::parse_json_levels(&data.to_string())?
    };
    if levels.len() != usize::from(spec.levels) {
        return Err(format!("level_data contains {} stages; spec.levels is {}", levels.len(), spec.levels));
    }
    Ok(Some(levels))
}

/// Agent-readable native authoring contract. The source schemas ship with the compiler.
fn capabilities() -> Value {
    json!({
        "native_genres": &crate::engine::NATIVE_ENGINES,
        "mapper_limits":{"lorom":{"bytes":262144,"max_stages":crate::engine::mapper_stage_limit("lorom")},"hirom":{"bytes":524288,"max_stages":crate::engine::mapper_stage_limit("hirom")}},
        "level_rows": level::LEVEL_HEIGHT,
        "max_entities_per_stage":16,
        "limits_note":"Genre-specific map, sprite, control and stage restrictions may be tighter. GameSpec and compiler validation are authoritative.",
        "authoring": {
            "starter":"makesnes_plan is a keyword planner, not an arbitrary game generator.",
            "gameplay":"Edit rules, mechanics and stage_overrides; player.abilities and notes are descriptive and do not create new executable mechanics.",
            "maps":"makesnes_level exports starter maps; makesnes_check and makesnes_build accept inline level_data (ASCII or JSON). Use exact JSON to preserve all tile and entity data.",
            "assets":"Use supported sprite/theme IDs or sandboxed PNG overrides; music and story can be authored in GameSpec.",
            "verification":"Static preflight is not proof of playability; build, run strict validate, and test controller replays."
        },
        "genre_contracts":{"jrpg":{"controls":{"d-pad":"walk; Up/Down chooses battle command","a":"confirm Strike, Guard, Mend"},"map":"16x14, room_cols=1, screens=2; P/X, E/G enemies, optional o pickups; up to 8 interior encounters, all required","assertions":["jrpg_turns","jrpg_ally_turns","jrpg_enemy_turns","jrpg_wins","jrpg_guard_actions","jrpg_mend_actions"],"example":"examples/starwell"},"tactics":{"controls":{"d-pad":"face and step one tile, two steps per turn","a":"strike facing neighbor once","b":"end turn"},"map":"16x14, room_cols=1, screens=2; up to 4 opponents, all required","assertions":["tactics_turns","tactics_enemy_moves","tactics_enemy_hits","tactics_kills","tactics_steps","tactics_strikes"],"example":"examples/ember-watch"},"fighting":{"controls":{"left/right":"move","a":"light strike","x":"heavy strike","b":"block"},"map":"16x14, one E on player's lane to the right; screens=2; win two rounds","assertions":["arc_round_wins","arc_light","arc_heavy","arc_blocks","arc_kills"],"example":"examples/copper-ring"},"beat-em-up":{"controls":{"d-pad":"move along scrollable belt or change lane","a":"light strike","x":"heavy strike","b":"block"},"map":"32..128x14, clear rows 4..10, max 8 E opponents, mandatory clear/optional o quota, X exit","assertions":["arc_light","arc_heavy","arc_blocks","arc_kills"],"example":"examples/harbor-belt"},"sports":{"controls":{"d-pad":"move in left half and aim","a":"shoot ball"},"map":"16x14; screens=2; E at (13,7), X at (14,7), P in left half; score 3 before time expires","assertions":["arc_goals","arc_misses"],"example":"examples/star-goals"}},
        "candidate_genres":["jrpg","tactics","fighting","beat-em-up","sports"],
        "not_native":["team sports","online fighting","arbitrary game mechanics"],
        "extension":"New gameplay outside the contract requires a native 65C816 engine or validated mechanics extension in the repository; this MCP does not execute arbitrary code.",
        "schemas": {
            "game-spec.schema.json": serde_json::from_str::<Value>(include_str!("../docs/game-spec.schema.json")).unwrap(),
            "level.schema.json": serde_json::from_str::<Value>(include_str!("../docs/level.schema.json")).unwrap(),
            "rules.schema.json": serde_json::from_str::<Value>(include_str!("../docs/rules.schema.json")).unwrap(),
            "mechanics.schema.json": serde_json::from_str::<Value>(include_str!("../docs/mechanics.schema.json")).unwrap(),
            "music.schema.json": serde_json::from_str::<Value>(include_str!("../docs/music.schema.json")).unwrap(),
            "replay.schema.json": serde_json::from_str::<Value>(include_str!("../docs/replay.schema.json")).unwrap()
        }
    })
}

fn call_tool(root: &Path, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "makesnes_capabilities" => Ok(capabilities()),
        "makesnes_check" => {
            if args.get("levels").is_some() {
                return Err("makesnes_check accepts inline level_data, not a levels path".into());
            }
            let sp: spec::GameSpec = serde_json::from_value(args["spec"].clone()).map_err(crate::err_str)?;
            let authored = inline_levels(args, &sp)?;
            let campaign = build::prepare_campaign(&sp, authored.as_deref())?;
            let audit = iteration::audit_spec(&campaign.spec)?;
            Ok(json!({
                "verification": "static-only",
                "spec": campaign.spec,
                "levels": campaign.levels.iter().map(level::Level::to_json_value).collect::<Vec<_>>(),
                "level_issues": campaign.level_issues,
                "story_issues": campaign.story_issues,
                "audit": audit,
            }))
        }
        "makesnes_plan" => {
            let idea = args["idea"].as_str().ok_or("missing 'idea'")?;
            let seed = args["seed"].as_u64();
            let sp = if let Some(genre) = args.get("genre") {
                spec::plan_for_genre(idea, seed, genre.as_str().ok_or("genre must be a string")?)?
            } else {
                spec::plan_from_idea(idea, seed)
            };
            Ok(serde_json::to_value(sp).unwrap())
        }
        "makesnes_build" => {
            let sp: spec::GameSpec = if let Some(sv) = args.get("spec") {
                serde_json::from_value(sv.clone()).map_err(crate::err_str)?
            } else if let Some(idea) = args["idea"].as_str() {
                spec::plan_from_idea(idea, None)
            } else {
                return Err("provide either 'spec' or 'idea'".into());
            };
            let out_rel = args["output"].as_str().ok_or("missing 'output'")?;
            let out_path = resolve_in_root(root, out_rel, false)?;
            let dbg_p = crate::dbg_path_for(&out_path).ok_or("invalid output path")?;
            let dbg_p = resolve_in_root(root, &dbg_p.to_string_lossy(), false)?;
            if out_path == dbg_p {
                return Err("ROM output must not be its own debug sidecar".into());
            }
            let assets_ov = match args["assets"].as_str() {
                Some(p) => {
                    let assets = resolve_in_root(root, p, true)?;
                    if assets.is_dir() {
                        for name in ["player.png", "enemy.png", "flyer.png", "item.png", "boss.png", "tiles.png"] {
                            let path = assets.join(name);
                            if path.is_file() {
                                resolve_in_root(root, &path.to_string_lossy(), true)?;
                            }
                        }
                    }
                    Some(png_import::load_overrides(&assets)?)
                },
                None => None,
            };
            let inline = inline_levels(args, &sp)?;
            let levels_ov = if inline.is_some() {
                inline
            } else {
                match args["levels"].as_str() {
                    Some(p) => {
                        let txt = crate::read_text_bounded(&resolve_in_root(root, p, true)?, crate::MAX_TEXT_FILE_BYTES)?;
                        Some(if p.ends_with(".json") { level::parse_json_levels(&txt)? } else { level::parse_ascii_levels(&txt, &sp.genre)? })
                    }
                    None => None,
                }
            };
            let music_ov: Option<music::MusicSpec> = match args["music"].as_str() {
                Some(p) => {
                    let txt = crate::read_text_bounded(&resolve_in_root(root, p, true)?, crate::MAX_TEXT_FILE_BYTES)?;
                    Some(serde_json::from_str(&txt).map_err(crate::err_str)?)
                }
                None => None,
            };
            let built = build::build_rom(&sp, levels_ov.as_deref(), music_ov.as_ref(), assets_ov.as_ref(), None)?;
            crate::ensure_parent(&out_path)?;
            fs::write(&out_path, &built.rom).map_err(crate::io_err)?;
            fs::write(&dbg_p, &built.dbg).map_err(crate::io_err)?;
            Ok(json!({
                "output": out_rel,
                "bytes": built.rom.len(),
                "sha256": built.sha256,
                "checksum": format!("${:04X}", built.checksum),
                "mapper": built.mapper,
                "genre": built.genre,
                "levels": built.levels,
                "bg1_tiles": built.bg1_tiles,
                "obj_tiles": built.obj_tiles,
                "spc_bytes": built.spc_bytes,
                "level_issues": built.level_issues,
                "story_issues": built.story_issues,
            }))
        }
        "makesnes_validate" => {
            let rom_p = resolve_in_root(root, args["rom"].as_str().ok_or("missing 'rom'")?, true)?;
            let dbg_txt = read_dbg_path(root, &rom_p)?.map(|p| crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)).transpose()?;
            let genre = args["genre"].as_str().unwrap_or("platformer");
            let strict = args["strict"].as_bool().unwrap_or(false);
            let rep = validate::validate_rom(&rom_p, dbg_txt.as_deref(), None, genre, strict, None, None, None)?;
            Ok(serde_json::to_value(rep).unwrap())
        }
        "makesnes_preview" => {
            let rom_p = resolve_in_root(root, args["rom"].as_str().ok_or("missing 'rom'")?, true)?;
            let out_p = resolve_in_root(root, args["output"].as_str().ok_or("missing 'output'")?, false)?;
            let fmt = args["format"].as_str().unwrap_or("png");
            let genre = args["genre"].as_str().unwrap_or("platformer");
            let frames = args["frames"].as_u64().unwrap_or(10) as usize;
            preview::capture_preview(&rom_p, &out_p, fmt, genre, None, frames)?;
            Ok(json!({ "output": out_p.display().to_string(), "format": fmt }))
        }
        "makesnes_story" => {
            if let Some(txt) = args["wrap"].as_str() {
                let enc = story::encode_wrapped_dialog(txt, story::DIALOG_BOX_WIDTH, story::DIALOG_BOX_LINES)?;
                return Ok(json!({ "bytes": enc.len(), "encoded": enc }));
            }
            let sp: spec::GameSpec = serde_json::from_value(args["spec"].clone()).map_err(crate::err_str)?;
            story::validate_story(&sp)?;
            Ok(json!({ "issues": story::analyze_story_graph(&sp) }))
        }
        "makesnes_level" => {
            if let Some(value) = args.get("spec") {
                let sp: spec::GameSpec = serde_json::from_value(value.clone()).map_err(crate::err_str)?;
                let (effective, levels) = crate::campaign::generate(&sp)?;
                let ascii = levels.iter().map(|l| l.to_ascii(&effective.genre)).collect::<Vec<_>>().join("---\n");
                let goals = (0..levels.len()).map(|i| crate::stage::resolve_stage_goal(&effective, i)).collect::<Vec<_>>();
                let issues = level::lint_levels_with_goals(&levels, &effective.genre, &goals);
                return Ok(json!({ "spec": effective, "ascii": ascii, "levels": levels.iter().map(level::Level::to_json_value).collect::<Vec<_>>(), "level_issues": issues }));
            }
            let genre = args["genre"].as_str().ok_or("missing 'genre'")?;
            let engine = crate::engine::require(genre).map_err(|_| format!("unknown level genre '{genre}'"))?;
            let max_stages = u64::from(engine.stage_limit("lorom"));
            let n = args["levels"].as_u64().unwrap_or(3).clamp(1, max_stages) as usize;
            let max_screens = u64::from(engine.max_screens);
            let sc = args["screens"].as_u64().unwrap_or(4).clamp(2, max_screens) as u8;
            let seed = args["seed"].as_u64().unwrap_or(1);
            let room_cols = args["room_cols"].as_u64().unwrap_or(2).clamp(1, 4) as u8;
            let levels: Vec<_> = (0..n).map(|i| level::generate_campaign_level(genre, i, n, sc, seed, room_cols)).collect();
            let out: Vec<_> = levels.iter().map(|l| l.to_ascii(genre)).collect();
            Ok(json!({ "ascii": out.join("---\n"), "level_issues": level::lint_levels(&levels, genre) }))
        }
        "makesnes_audit" => {
            let sp: spec::GameSpec = serde_json::from_value(args["spec"].clone()).map_err(crate::err_str)?;
            iteration::audit_spec(&sp)
        }
        "makesnes_inspect" => {
            let rom_p = resolve_in_root(root, args["rom"].as_str().ok_or("missing 'rom'")?, true)?;
            let dbg_p = read_dbg_path(root, &rom_p)?;
            iteration::inspect_rom(&rom_p, dbg_p.as_deref())
        }
        "makesnes_playtest" => {
            let rom_p = resolve_in_root(root, args["rom"].as_str().ok_or("missing 'rom'")?, true)?;
            let rp: validate::ReplaySpec = serde_json::from_value(args["replay"].clone()).map_err(crate::err_str)?;
            let dbg_txt = read_dbg_path(root, &rom_p)?.map(|p| crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)).transpose()?;
            let (m, s, a) = validate::run_replay(&rom_p, dbg_txt.as_deref(), &rp, None)?;
            Ok(json!({ "metrics": m, "samples": s, "assertions": a }))
        }
        "makesnes_sweep" => {
            let sp: spec::GameSpec = serde_json::from_value(args["spec"].clone()).map_err(crate::err_str)?;
            let seeds = sweep_bound(args, "seeds", 3, 1, 8)?;
            let frames = sweep_bound(args, "frames", 1800, 120, 7200)?;
            serde_json::to_value(crate::quality::sweep(&sp, seeds, frames)?).map_err(crate::err_str)
        }
        _ => Err(format!("unknown MCP tool '{name}'")),
    }
}

/// Process a single JSON-RPC 2.0 request string and return an optional JSON response string.
pub fn handle_message(root: &Path, line: &str) -> Option<String> {
    let req: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": e.to_string() } }).to_string()),
    };
    let id = req.get("id").cloned();
    let method = req["method"].as_str().unwrap_or("");
    let resp = match method {
        "initialize" => json!({
            "protocolVersion": MCP_VERSION,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "makesnes", "version": env!("CARGO_PKG_VERSION") },
        }),
        "notifications/initialized" => return None,
        "tools/list" => tool_definitions(),
        "tools/call" => {
            let name = req["params"]["name"].as_str().unwrap_or("");
            let args = req["params"].get("arguments").unwrap_or(&Value::Null);
            match call_tool(root, name, args) {
                Ok(val) => json!({ "content": [{ "type": "text", "text": val.to_string() }] }),
                Err(msg) => json!({ "isError": true, "content": [{ "type": "text", "text": msg }] }),
            }
        }
        _ => {
            return id.map(|i| {
                json!({ "jsonrpc": "2.0", "id": i, "error": { "code": -32601, "message": format!("unknown method '{method}'") } }).to_string()
            });
        }
    };
    id.map(|i| json!({ "jsonrpc": "2.0", "id": i, "result": resp }).to_string())
}

/// Run the stdio JSON-RPC 2.0 loop until EOF.
pub fn serve_stdio(root: &Path) -> Result<(), String> {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut reader = stdin.lock();
    let mut writer = stdout.lock();
    let mut buf = Vec::new();
    loop {
        buf.clear();
        let n = (&mut reader).take((MAX_MCP_LINE_BYTES + 1) as u64).read_until(b'\n', &mut buf).map_err(crate::io_err)?;
        if n == 0 {
            break;
        }
        if buf.len() > MAX_MCP_LINE_BYTES {
            if !buf.ends_with(b"\n") {
                reader.skip_until(b'\n').map_err(crate::io_err)?;
            }
            let err = json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32600, "message": "line too long" } });
            writeln!(writer, "{err}").map_err(crate::io_err)?;
            writer.flush().map_err(crate::io_err)?;
            continue;
        }
        if let Some(reply) = handle_message(root, String::from_utf8_lossy(&buf).trim()) {
            writeln!(writer, "{reply}").map_err(crate::io_err)?;
            writer.flush().map_err(crate::io_err)?;
        }
    }
    Ok(())
}
