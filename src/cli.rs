//! CLI parser and dispatcher for `makesnes` (`plan`, `build`, `validate`, `preview`, `flash`, `art`, `story`, `level`, `mcp`).
use crate::{art_gen, build, hardware, level, mcp, music, png_import, preview, spec, story, validate};
use clap::{Parser, Subcommand};
use std::ffi::OsString;
use std::fs;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "makesnes", version, about = "Deterministic SNES ROM compiler, 4bpp art pipeline, SPC700 audio driver & Mesen 2 validator")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Draft a deterministic SNES GameSpec JSON from a short idea
    Plan {
        #[arg(long)]
        idea: String,
        /// Explicit native engine (overrides keyword selection)
        #[arg(long)]
        genre: Option<String>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Build a playable headerless SNES (.sfc) ROM from an idea or GameSpec JSON
    Build {
        #[arg(long, conflicts_with = "spec")]
        idea: Option<String>,
        #[arg(long, conflicts_with = "idea")]
        spec: Option<PathBuf>,
        #[arg(long)]
        assets: Option<PathBuf>,
        #[arg(long)]
        levels: Option<PathBuf>,
        #[arg(long)]
        music: Option<PathBuf>,
        #[arg(long)]
        replay: Option<PathBuf>,
        #[arg(long, short, default_value = "out.sfc")]
        output: PathBuf,
        #[arg(long)]
        dbg: Option<PathBuf>,
        #[arg(long)]
        genre: Option<String>,
        #[arg(long)]
        mapper: Option<String>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        source: Option<PathBuf>,
        #[arg(long)]
        validate: bool,
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        screenshot: Option<PathBuf>,
        #[arg(long)]
        report: Option<PathBuf>,
        #[arg(long)]
        commit: Option<String>,
    },
    /// Validate an existing .sfc ROM (static, CRT, and headless Mesen 2.1.1 checks)
    Validate {
        rom: PathBuf,
        #[arg(long)]
        dbg: Option<PathBuf>,
        #[arg(long, default_value = "platformer")]
        genre: String,
        #[arg(long)]
        strict: bool,
        #[arg(long)]
        replay: Option<PathBuf>,
        #[arg(long)]
        screenshot: Option<PathBuf>,
        #[arg(long)]
        report: Option<PathBuf>,
        #[arg(long)]
        commit: Option<String>,
    },
    /// Capture a PNG screenshot or animated GIF from a .sfc ROM via Mesen 2.1.1
    Preview {
        rom: PathBuf,
        #[arg(long, short)]
        output: PathBuf,
        #[arg(long, default_value = "png")]
        format: String,
        #[arg(long, default_value = "platformer")]
        genre: String,
        #[arg(long)]
        replay: Option<PathBuf>,
        #[arg(long, default_value_t = 12)]
        frames: usize,
    },
    /// Print flash-cart instructions for real SNES hardware
    Flash {
        rom: PathBuf,
        #[arg(long, default_value = "fxpak_pro")]
        target: String,
        #[arg(long)]
        json: bool,
    },
    /// Audit or preview a 4bpp SNES sprite PNG
    Art {
        input: PathBuf,
        #[arg(long, default_value_t = 1)]
        frames: usize,
        #[arg(long)]
        strip_bg: bool,
        #[arg(long)]
        dither: bool,
        #[arg(long)]
        preview: Option<PathBuf>,
        #[arg(long, default_value_t = 6)]
        scale: u32,
        #[arg(long)]
        audit_only: bool,
    },
    /// Lint a GameSpec story graph or test 28x4 BG3 dialog wrapping
    Story {
        #[arg(long)]
        spec: Option<PathBuf>,
        #[arg(long)]
        wrap: Option<String>,
    },
    /// Generate multi-stage 14-row SNES ASCII/JSON campaign levels
    Level {
        #[arg(long, default_value = "platformer")]
        genre: String,
        #[arg(long, default_value_t = 3)]
        levels: usize,
        #[arg(long, default_value_t = 4)]
        screens: u8,
        #[arg(long, default_value_t = 1)]
        seed: u64,
        #[arg(long, default_value_t = 2)]
        room_cols: u8,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Export a resolved GameSpec and exact JSON maps from the campaign generator
    Campaign {
        #[arg(long, conflicts_with = "spec")]
        idea: Option<String>,
        #[arg(long, conflicts_with = "idea")]
        spec: Option<PathBuf>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        spec_out: PathBuf,
        #[arg(long)]
        levels_out: PathBuf,
    },
    /// Compare generated RPG or Mode 7 racing seeds with native controller replays
    Sweep {
        #[arg(long, conflicts_with = "spec")]
        idea: Option<String>,
        #[arg(long, conflicts_with = "idea")]
        spec: Option<PathBuf>,
        #[arg(long, default_value_t = 3)]
        seeds: u32,
        #[arg(long, default_value_t = 1800)]
        frames: u32,
        #[arg(long, short)]
        output: Option<PathBuf>,
    },
    /// Start the sandboxed stdio JSON-RPC 2.0 MCP server
    Mcp {
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
}

fn load_replay(path: &std::path::Path) -> Result<validate::ReplaySpec, String> {
    let txt = crate::read_text_bounded(path, crate::MAX_TEXT_FILE_BYTES)?;
    serde_json::from_str(&txt).map_err(crate::err_str)
}

fn execute(cli: Cli) -> Result<i32, String> {
    match cli.command {
        Commands::Plan { idea, genre, seed, output } => {
            let sp = if let Some(g) = genre {
                spec::plan_for_genre(&idea, seed, &g)?
            } else {
                spec::plan_from_idea(&idea, seed)
            };
            let txt = serde_json::to_string_pretty(&sp).unwrap() + "\n";
            if let Some(p) = output {
                crate::ensure_parent(&p)?;
                fs::write(p, txt).map_err(crate::io_err)?;
            } else {
                print!("{txt}");
            }
            Ok(0)
        }
        Commands::Build { idea, spec: spec_p, assets, levels: levels_p, music: music_p, replay: replay_p, output, dbg, genre, mapper, seed, source, validate: do_val, strict, screenshot, report, commit } => {
            let mut sp = if let Some(p) = spec_p {
                let txt = crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)?;
                serde_json::from_str(&txt).map_err(crate::err_str)?
            } else if let Some(i) = idea {
                if let Some(g) = genre.as_deref() {
                    spec::plan_for_genre(&i, seed, g)?
                } else {
                    spec::plan_from_idea(&i, seed)
                }
            } else {
                return Err("pass either --idea or --spec".into());
            };
            if let Some(g) = genre { sp.genre = g; }
            if let Some(m) = mapper { sp.mapper = m; }
            if let Some(s) = seed { sp.seed = s; }

            let assets_ov = match assets {
                Some(p) => Some(png_import::load_overrides(&p)?),
                None => None,
            };
            let levels_ov = match levels_p {
                Some(p) => {
                    let txt = crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)?;
                    Some(if p.extension().is_some_and(|e| e == "json") { level::parse_json_levels(&txt)? } else { level::parse_ascii_levels(&txt, &sp.genre)? })
                }
                None => None,
            };
            let music_ov: Option<music::MusicSpec> = match music_p {
                Some(p) => {
                    let txt = crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)?;
                    Some(serde_json::from_str(&txt).map_err(crate::err_str)?)
                }
                None => None,
            };
            let built = build::build_rom(&sp, levels_ov.as_deref(), music_ov.as_ref(), assets_ov.as_ref(), source.as_deref())?;
            for issue in &built.level_issues {
                eprintln!("level {} [{}]: {}", issue.level, issue.severity, issue.message);
            }
            crate::ensure_parent(&output)?;
            fs::write(&output, &built.rom).map_err(crate::io_err)?;
            let dp = dbg.or_else(|| crate::dbg_path_for(&output)).ok_or("invalid output path")?;
            crate::ensure_parent(&dp)?;
            fs::write(&dp, &built.dbg).map_err(crate::io_err)?;
            println!(
                "built {} ({} bytes, mapper={}, genre={}, checksum=${:04X}, sha256={})",
                output.display(),
                built.rom.len(),
                built.mapper,
                built.genre,
                built.checksum,
                built.sha256
            );

            if do_val || strict {
                let rp = replay_p.as_deref().map(load_replay).transpose()?;
                let rep = validate::validate_rom(&output, Some(&built.dbg), Some(&sp), &sp.genre, strict, screenshot.as_deref(), rp.as_ref(), commit)?;
                if let Some(rp_out) = report {
                    crate::ensure_parent(&rp_out)?;
                    fs::write(rp_out, validate::format_report_md(&rep)).map_err(crate::io_err)?;
                }
                return Ok(if rep.passed { 0 } else { 1 });
            }
            Ok(0)
        }
        Commands::Validate { rom, dbg, genre, strict, replay, screenshot, report, commit } => {
            let dbg_path = dbg.or_else(|| crate::dbg_path_for(&rom));
            let dbg_txt = dbg_path.filter(|p| p.is_file()).map(|p| crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)).transpose()?;
            let rp = replay.as_deref().map(load_replay).transpose()?;
            let rep = validate::validate_rom(&rom, dbg_txt.as_deref(), None, &genre, strict, screenshot.as_deref(), rp.as_ref(), commit)?;
            let md = validate::format_report_md(&rep);
            if let Some(rp_out) = report {
                crate::ensure_parent(&rp_out)?;
                fs::write(rp_out, &md).map_err(crate::io_err)?;
            } else {
                print!("{md}");
            }
            Ok(if rep.passed { 0 } else { 1 })
        }
        Commands::Preview { rom, output, format, genre, replay, frames } => {
            let rp = replay.as_deref().map(load_replay).transpose()?;
            preview::capture_preview(&rom, &output, &format, &genre, rp.as_ref(), frames)?;
            println!("captured {} ({format})", output.display());
            Ok(0)
        }
        Commands::Flash { rom, target, json } => {
            let bytes = crate::read_bytes_bounded(&rom, crate::MAX_ROM_FILE_BYTES)?;
            let mapper = validate::detect_mapper(&bytes).unwrap_or("lorom");
            let guide = hardware::flash_guide(&target, &bytes, mapper)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&guide).unwrap());
            } else {
                println!("Target: {} | Mapper: {} | Size: {} bytes", guide.target, guide.mapper, guide.rom_size_bytes);
                for (i, s) in guide.steps.iter().enumerate() {
                    println!("  {}. {s}", i + 1);
                }
            }
            Ok(0)
        }
        Commands::Art { input, frames, strip_bg, dither, preview: prev_p, scale, audit_only } => {
            let mut img = png_import::load_png(&input)?;
            if strip_bg {
                art_gen::strip_chroma_bg(&mut img);
            }
            let audit = art_gen::audit_sprite(&img, frames);
            println!("sprite {}x{} frames={} colors={} trans={}% warnings={:?}", audit.width, audit.height, audit.frames, audit.unique_colors, audit.transparent_pct, audit.warnings);
            if !audit_only {
                if let Some(pp) = prev_p {
                    let (idx, pal) = art_gen::quantize_4bpp(&img, None, dither);
                    art_gen::write_preview_png(&pp, img.width, img.height, &idx, &pal, scale)?;
                }
            }
            Ok(0)
        }
        Commands::Story { spec: sp_p, wrap } => {
            if let Some(w) = wrap {
                let enc = story::encode_wrapped_dialog(&w, story::DIALOG_BOX_WIDTH, story::DIALOG_BOX_LINES)?;
                println!("encoded {} bytes", enc.len());
                return Ok(0);
            }
            let p = sp_p.ok_or("pass --spec or --wrap")?;
            let txt = crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)?;
            let sp: spec::GameSpec = serde_json::from_str(&txt).map_err(crate::err_str)?;
            story::validate_story(&sp)?;
            let issues = story::analyze_story_graph(&sp);
            println!("{}", serde_json::to_string_pretty(&issues).unwrap());
            Ok(0)
        }
        Commands::Level { genre, levels: n, screens, seed, room_cols, output } => {
            let engine = crate::engine::require(&genre).map_err(|_| format!("unknown level genre '{genre}'"))?;
            let max_stages = usize::from(engine.stage_limit("lorom"));
            let n = n.clamp(1, max_stages);
            let screens = screens.clamp(2, engine.max_screens);
            let mut chunks = Vec::new();
            for i in 0..n {
                chunks.push(level::generate_campaign_level(&genre, i, n, screens, seed, room_cols).to_ascii(&genre));
            }
            let txt = chunks.join("---\n");
            if let Some(p) = output {
                crate::ensure_parent(&p)?;
                fs::write(p, txt).map_err(crate::io_err)?;
            } else {
                print!("{txt}");
            }
            Ok(0)
        }
        Commands::Campaign { idea, spec: spec_p, seed, spec_out, levels_out } => {
            if spec_out == levels_out {
                return Err("campaign spec and level outputs must be distinct".into());
            }
            let mut sp: spec::GameSpec = if let Some(p) = spec_p {
                serde_json::from_str(&crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)?).map_err(crate::err_str)?
            } else if let Some(i) = idea {
                spec::plan_from_idea(&i, seed)
            } else {
                return Err("pass either --idea or --spec".into());
            };
            if let Some(seed) = seed { sp.seed = seed; }
            let (effective, levels) = crate::campaign::generate(&sp)?;
            let maps = levels.iter().map(level::Level::to_json_value).collect::<Vec<_>>();
            crate::ensure_parent(&spec_out)?;
            crate::ensure_parent(&levels_out)?;
            fs::write(&spec_out, serde_json::to_string_pretty(&effective).unwrap() + "\n").map_err(crate::io_err)?;
            fs::write(&levels_out, serde_json::to_string_pretty(&maps).unwrap() + "\n").map_err(crate::io_err)?;
            println!("exported {} campaign stages", levels.len());
            Ok(0)
        }
        Commands::Sweep { idea, spec: spec_p, seeds, frames, output } => {
            let sp: spec::GameSpec = if let Some(p) = spec_p {
                serde_json::from_str(&crate::read_text_bounded(&p, crate::MAX_TEXT_FILE_BYTES)?).map_err(crate::err_str)?
            } else if let Some(i) = idea {
                spec::plan_from_idea(&i, None)
            } else {
                return Err("pass either --idea or --spec".into());
            };
            let report = crate::quality::sweep(&sp, seeds, frames)?;
            let txt = serde_json::to_string_pretty(&report).map_err(crate::err_str)? + "\n";
            if let Some(p) = output {
                crate::ensure_parent(&p)?;
                fs::write(p, txt).map_err(crate::io_err)?;
            } else {
                print!("{txt}");
            }
            Ok(i32::from(report.selected_seed.is_none()))
        }
        Commands::Mcp { root } => {
            mcp::serve_stdio(&root)?;
            Ok(0)
        }
    }
}

pub fn run(args: impl IntoIterator<Item = OsString>) -> i32 {
    let cli = match Cli::try_parse_from(args) {
        Ok(c) => c,
        Err(e) => {
            let _ = e.print();
            return if e.use_stderr() { 2 } else { 0 };
        }
    };
    match execute(cli) {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            1
        }
    }
}
