use makesnes::{build, level, mcp, music, spec};
use std::fs;
use std::path::Path;
use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_makesnes"))
}

#[test]
fn deterministic_double_build_and_both_mappers() {
    for genre in ["platformer", "action-rpg", "jrpg", "tactics", "fighting", "beat-em-up", "sports", "shmup", "mode7-racer", "run-and-gun"] {
        for mapper in ["lorom", "hirom"] {
            let idea = format!("test {genre}");
            let mut sp = spec::plan_for_genre(&idea, Some(99), genre).unwrap();
            assert_eq!(serde_json::to_value(&sp).unwrap(), serde_json::to_value(spec::plan_from_idea(&idea, Some(99))).unwrap());
            sp.mapper = mapper.into();
            let engine = makesnes::engine::require(genre).unwrap();
            let source = makesnes::make_private_temp_dir("ms_engine_source").unwrap();
            let b1 = build::build_rom(&sp, None, None, None, Some(&source)).unwrap();
            let expected_source = Path::new(env!("CARGO_MANIFEST_DIR")).join(engine.runtime_entry);
            assert_eq!(fs::read(source.join("game.s")).unwrap(), fs::read(expected_source).unwrap());
            let cfg = fs::read_to_string(source.join("config.inc")).unwrap();
            for (flag, enabled) in [("CFG_FIGHTING", genre == "fighting"), ("CFG_BRAWLER", genre == "beat-em-up"), ("CFG_SPORTS", genre == "sports"), ("CFG_TACTICS", genre == "tactics"), ("CFG_JRPG", genre == "jrpg"), ("CFG_RUN_GUN", genre == "run-and-gun"), ("CFG_RACER", genre == "mode7-racer"), ("CFG_SHMUP", genre == "shmup")] {
                let expected = format!("{flag} = {}", u8::from(enabled));
                assert!(cfg.lines().any(|line| line == expected));
            }
            fs::remove_dir_all(source).unwrap();
            let b2 = build::build_rom(&sp, None, None, None, None).unwrap();
            assert_eq!(b1.sha256, b2.sha256, "{genre}/{mapper} must be deterministic");
            assert_eq!(b1.rom, b2.rom);
            let expected_size = if mapper == "hirom" { 524_288 } else { 262_144 };
            assert_eq!(b1.rom.len(), expected_size);
        }
    }
}

#[test]
fn cli_end_to_end_subcommands() {
    let dir = makesnes::make_private_temp_dir("ms_cli_it").unwrap();
    let spec_p = dir.join("game.json");
    let rom_p = dir.join("game.sfc");
    let rep_p = dir.join("report.md");
    let lvl_p = dir.join("levels.txt");
    let shot_p = dir.join("shot.png");
    let gif_p = dir.join("anim.gif");
    let src_d = dir.join("src");

    assert!(bin().args(["plan", "--idea", "emerald knight platformer", "--seed", "7", "-o"]).arg(&spec_p).status().unwrap().success());
    assert!(bin().args(["plan", "--idea", "cat quest"]).status().unwrap().success());
    assert!(bin().args(["level", "--genre", "platformer", "--levels", "2", "--screens", "2", "-o"]).arg(&lvl_p).status().unwrap().success());
    assert!(bin().args(["level", "--genre", "action-rpg", "--levels", "1", "--room-cols", "4"]).status().unwrap().success());
    assert!(!bin().args(["level", "--genre", "invalid"]).status().unwrap().success());
    assert!(bin().args(["story", "--wrap", "Hello brave hero of the sky"]).status().unwrap().success());
    assert!(bin().args(["story", "--spec"]).arg(&spec_p).status().unwrap().success());

    let status = bin()
        .args(["build", "--spec"])
        .arg(&spec_p)
        .args(["--levels"])
        .arg(&lvl_p)
        .args(["--source"])
        .arg(&src_d)
        .args(["-o"])
        .arg(&rom_p)
        .args(["--validate", "--strict", "--screenshot"])
        .arg(&shot_p)
        .args(["--report"])
        .arg(&rep_p)
        .args(["--commit", "deadbeef"])
        .status()
        .unwrap();
    assert!(status.success(), "strict build+validate failed");
    assert!(shot_p.is_file());
    assert!(src_d.join("game.s").is_file());
    let mut missing_exit = level::generate_campaign_level("platformer", 0, 2, 2, 7, 2);
    missing_exit.set(missing_exit.exit.0 as usize, missing_exit.exit.1 as usize, makesnes::art::MT_EMPTY);
    let lint_path = dir.join("lint.json");
    fs::write(&lint_path, missing_exit.to_json_value().to_string()).unwrap();
    let lint = bin().args(["build", "--idea", "platformer", "--levels"]).arg(&lint_path).arg("-o").arg(dir.join("lint.sfc")).output().unwrap();
    assert!(lint.status.success());
    assert!(String::from_utf8_lossy(&lint.stderr).contains("exit coordinate has no exit metatile"));

    let rep_md = fs::read_to_string(&rep_p).unwrap();
    assert!(rep_md.contains("- **Passed**: `true`"));

    assert!(bin().args(["validate"]).arg(&rom_p).args(["--genre", "platformer", "--strict"]).status().unwrap().success());
    assert!(bin().args(["validate"]).arg(&rom_p).args(["--genre", "platformer", "--report"]).arg(&rep_p).status().unwrap().success());
    assert!(bin().args(["preview"]).arg(&rom_p).args(["-o"]).arg(&shot_p).args(["--format", "png"]).status().unwrap().success());
    assert!(bin().args(["preview"]).arg(&rom_p).args(["-o"]).arg(&gif_p).args(["--format", "gif", "--frames", "4"]).status().unwrap().success());
    assert!(bin().args(["flash"]).arg(&rom_p).args(["--target", "fxpak_pro"]).status().unwrap().success());
    assert!(bin().args(["flash"]).arg(&rom_p).args(["--target", "super_everdrive", "--json"]).status().unwrap().success());
    assert!(bin().args(["art"]).arg(&shot_p).args(["--strip-bg", "--dither", "--frames", "1", "--preview"]).arg(dir.join("art_prev.png")).status().unwrap().success());
    assert!(bin().args(["art"]).arg(&shot_p).args(["--audit-only"]).status().unwrap().success());

    // Error paths return non-zero cleanly.
    assert!(!bin().args(["build"]).status().unwrap().success());
    assert!(!bin().args(["--bad-flag"]).status().unwrap().success());
    assert!(bin().args(["--help"]).status().unwrap().success());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn mcp_jsonrpc_and_sandbox() {
    let root = makesnes::make_private_temp_dir("ms_mcp_it").unwrap();
    let init = mcp::handle_message(&root, r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#).unwrap();
    assert!(init.contains("makesnes"));
    assert!(mcp::handle_message(&root, r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).is_none());
    let tools = mcp::handle_message(&root, r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
    for name in [
        "makesnes_capabilities", "makesnes_check",
        "makesnes_plan", "makesnes_build", "makesnes_validate", "makesnes_preview",
        "makesnes_story", "makesnes_level", "makesnes_audit", "makesnes_inspect", "makesnes_playtest", "makesnes_sweep",
    ] {
        assert!(tools.contains(name), "missing MCP tool {name}");
    }
    // Sandbox escape rejection.
    let esc = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"makesnes_build","arguments":{"idea":"cat","output":"../escape.sfc"}}}"#,
    )
    .unwrap();
    assert!(esc.contains("\"isError\":true"));

    // Plan, level, story, build, inspect, audit, validate, preview, playtest happy paths.
    let plan_r = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"makesnes_plan","arguments":{"idea":"ice mage platformer","seed":5}}}"#,
    )
    .unwrap();
    assert!(!plan_r.contains("isError"));

    let b_r = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":5,"method":"tools/call","params":{"name":"makesnes_build","arguments":{"idea":"cat platformer","output":"out.sfc"}}}"#,
    )
    .unwrap();
    assert!(!b_r.contains("isError"), "{b_r}");
    assert!(root.join("out.sfc").is_file());

    let ins_r = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":6,"method":"tools/call","params":{"name":"makesnes_inspect","arguments":{"rom":"out.sfc"}}}"#,
    )
    .unwrap();
    assert!(ins_r.contains("lorom"));

    let sp = spec::plan_from_idea("cat platformer", Some(1));
    let sp_val = serde_json::to_value(&sp).unwrap();
    let aud_r = mcp::handle_message(
        &root,
        &serde_json::json!({"jsonrpc":"2.0","id":7,"method":"tools/call","params":{"name":"makesnes_audit","arguments":{"spec":sp_val}}}).to_string(),
    )
    .unwrap();
    assert!(aud_r.contains("spc700"));

    let st_wrap = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":8,"method":"tools/call","params":{"name":"makesnes_story","arguments":{"wrap":"Brave hero rises"}}}"#,
    )
    .unwrap();
    assert!(st_wrap.contains("encoded"));

    let st_lint = mcp::handle_message(
        &root,
        &serde_json::json!({"jsonrpc":"2.0","id":9,"method":"tools/call","params":{"name":"makesnes_story","arguments":{"spec":sp_val}}}).to_string(),
    )
    .unwrap();
    assert!(st_lint.contains("issues"));

    let lvl_r = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":10,"method":"tools/call","params":{"name":"makesnes_level","arguments":{"genre":"platformer","levels":2,"screens":2,"seed":3}}}"#,
    )
    .unwrap();
    assert!(lvl_r.contains("ascii") && lvl_r.contains("level_issues"));
    let bad_genre = mcp::handle_message(&root, r#"{"jsonrpc":"2.0","id":14,"method":"tools/call","params":{"name":"makesnes_level","arguments":{"genre":"invalid"}}}"#).unwrap();
    assert!(bad_genre.contains("isError"));

    let val_r = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":11,"method":"tools/call","params":{"name":"makesnes_validate","arguments":{"rom":"out.sfc","genre":"platformer","strict":true}}}"#,
    )
    .unwrap();
    assert!(val_r.contains("\\\"passed\\\":true"), "{val_r}");

    let pt_r = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"makesnes_playtest","arguments":{"rom":"out.sfc","replay":{"frames":60,"inputs":[{"start":22,"end":26,"buttons":["start"]}],"sample_every":20,"assertions":[{"metric":"lag_total","eq":0}]}}}}"#,
    )
    .unwrap();
    assert!(pt_r.contains("samples"));

    let pr_r = mcp::handle_message(
        &root,
        r#"{"jsonrpc":"2.0","id":13,"method":"tools/call","params":{"name":"makesnes_preview","arguments":{"rom":"out.sfc","output":"prev.png","format":"png","frames":1}}}"#,
    )
    .unwrap();
    assert!(root.join("prev.png").is_file(), "{pr_r}");

    let _ = fs::remove_dir_all(&root);
}

#[test]
fn showcase_games_build_and_campaign_regression() {
    let tmp = makesnes::make_private_temp_dir("ms_showcase").unwrap();
    for (dir, genre) in [("games/chrono_blade", "platformer"), ("games/aether_crown", "action-rpg")] {
        let base = Path::new(dir);
        let sp: spec::GameSpec = serde_json::from_str(&fs::read_to_string(base.join("spec.json")).unwrap()).unwrap();
        let lvls = level::parse_ascii_levels(&fs::read_to_string(base.join("levels.txt")).unwrap(), genre).unwrap();
        let mus: music::MusicSpec = serde_json::from_str(&fs::read_to_string(base.join("music.json")).unwrap()).unwrap();
        let built = build::build_rom(&sp, Some(&lvls), Some(&mus), None, None).unwrap();
        let rom_p = tmp.join(format!("{genre}.sfc"));
        fs::write(&rom_p, &built.rom).unwrap();
        let camp: makesnes::validate::ReplaySpec =
            serde_json::from_str(&fs::read_to_string(base.join("campaign.json")).unwrap()).unwrap();
        let rep = makesnes::validate::validate_rom(&rom_p, Some(&built.dbg), Some(&sp), genre, true, None, Some(&camp), None).unwrap();
        assert!(rep.passed, "{dir} failed campaign validation: {:?}", rep.checks);
        assert!(rep.checks.iter().any(|c| c.name == "emu_replay_timing" && c.status == "pass"));
        let replay = rep.checks.iter().find(|c| c.name == "emu_replay").unwrap();
        assert!(replay.samples.iter().any(|s| s.stage_goal == 1 && s.stage_items >= 1), "{dir}: no collected goal observed");
        assert!(replay.samples.iter().any(|s| s.level == 1 && s.stage_visual == 1), "{dir}: second-stage theme never loaded");
        let metrics = replay.replay_metrics.as_ref().unwrap();
        assert_eq!(metrics.boss_phase_mask, 3, "{dir}: boss phase gate was bypassed");
        assert!(metrics.stage_updates[..3].iter().all(|&n| n > 0));
        let md = makesnes::validate::format_report_md(&rep);
        assert!(md.contains("Completed stage gameplay updates:") && md.contains("stage_1_updates") && md.contains("Boss encounter:"));
        println!("{dir} pacing: {:?}", &replay.replay_metrics.as_ref().unwrap().stage_updates[..3]);
    }
    let _ = fs::remove_dir_all(&tmp);
}

#[test]
fn shmup_native_campaign() {
    let tmp = makesnes::make_private_temp_dir("ms_shmup").unwrap();
    let base = Path::new("games/orbit_lantern");
    let sp: spec::GameSpec = serde_json::from_str(&fs::read_to_string(base.join("spec.json")).unwrap()).unwrap();
    let lvls = level::parse_ascii_levels(&fs::read_to_string(base.join("levels.txt")).unwrap(), "shmup").unwrap();
    let camp: makesnes::validate::ReplaySpec = serde_json::from_str(&fs::read_to_string(base.join("campaign.json")).unwrap()).unwrap();
    let built = build::build_rom(&sp, Some(&lvls), None, None, None).unwrap();
    let rom = tmp.join("orbit.sfc");
    fs::write(&rom, &built.rom).unwrap();
    let rep = makesnes::validate::validate_rom(&rom, Some(&built.dbg), Some(&sp), "shmup", true, None, Some(&camp), None).unwrap();
    assert!(rep.passed, "shmup campaign: {:?}", rep.checks);
    let replay = rep.checks.iter().find(|c| c.name == "emu_replay").unwrap();
    assert!(replay.samples.iter().any(|s| s.state == 1 && s.level == 0 && s.cam_x > 100 && s.px.checked_sub(s.cam_x) == Some(32)));
    assert!(replay.samples.iter().any(|s| s.state == 1 && s.level == 0 && s.py < 100), "ship did not fly up");
    assert!(replay.samples.iter().any(|s| s.stage_goal == 1 && s.stage_items >= 1));
    assert!(replay.samples.iter().any(|s| s.enemy_projectiles > 0), "no enemy fire");
    let metrics = replay.replay_metrics.as_ref().unwrap();
    assert_eq!(metrics.frames_run, camp.frames);
    assert_eq!(metrics.boss_phase_mask, 7, "guardian phases were skipped");
    for (phase, clock) in [(1, 64), (2, 32), (3, 16)] {
        assert!(replay.samples.iter().any(|s| s.level == 1 && s.boss_phase == phase && s.boss_attack_period == clock && s.boss_phase_hp == 1), "phase {phase} was not active");
    }
    println!("Orbit Lantern pacing: {:?}", &metrics.stage_updates[..2]);
    // Removing all gameplay fire must not bypass the guardian gate.
    let mut no_fire = camp.clone();
    no_fire.frames = 740;
    no_fire.assertions.clear();
    no_fire.assertions.extend([
        makesnes::validate::ReplayAssertion { metric: "boss_shots".into(), min: Some(1), max: None, eq: None },
        makesnes::validate::ReplayAssertion { metric: "boss_attack_events".into(), min: Some(1), max: None, eq: None },
    ]);
    no_fire.inputs.retain(|i| i.start < 60);
    let (blocked, samples, assertions) = makesnes::validate::run_replay(&rom, Some(&built.dbg), &no_fire, None).unwrap();
    assert!(assertions.iter().all(|a| a.passed));
    assert_eq!((blocked.reached_state, blocked.final_level), (1, 1), "boss gate bypassed without fire");
    assert!(samples.iter().any(|s| s.state == 1 && s.level == 1 && s.cam_x == 256));
    assert!(samples.iter().any(|s| s.boss_phase == 1 && s.boss_warning == 1 && s.boss_attack_clock <= 12));
    assert!(blocked.boss_shots > 0 && blocked.boss_attack_events > 0, "boss clock did not fire a real attack");
    // Deliberately leave each phase alive long enough to perform its authored
    // attack, instead of holding fire and skipping straight through the fight.
    let mut phases = no_fire.clone();
    phases.frames = 1000;
    phases.inputs.extend([
        makesnes::validate::ReplayInput { start: 620, end: 620, buttons: vec!["a".into()] },
        makesnes::validate::ReplayInput { start: 625, end: 640, buttons: vec!["up".into()] },
        makesnes::validate::ReplayInput { start: 701, end: 716, buttons: vec!["down".into()] },
        makesnes::validate::ReplayInput { start: 730, end: 730, buttons: vec!["a".into()] },
    ]);
    let (slow, trace, _) = makesnes::validate::run_replay(&rom, Some(&built.dbg), &phases, None).unwrap();
    assert_eq!(slow.reached_state, 1, "a partially defeated guardian must still guard the exit");
    assert_eq!(slow.boss_phase_mask, 7, "controlled hits did not reach the last phase");
    for phase in [2, 3] {
        let start = trace.iter().find(|s| s.boss_phase == phase).expect("phase entry");
        assert!(trace.iter().any(|s| s.boss_phase == phase && s.boss_attack_events > start.boss_attack_events && s.enemy_diagonal_shots > 0),
            "phase {phase} did not launch its actual diagonal attack: {:?}", trace.iter().filter(|s| s.level == 1 && s.boss_phase == phase).map(|s| (s.frame, s.boss_hp, s.boss_attack_clock, s.boss_shots, s.boss_attack_events, s.enemy_diagonal_shots)).collect::<Vec<_>>());
    }
    // A missed crystal is not a softlock: the final arena remains open.
    let mut missed = no_fire;
    missed.assertions.clear();
    missed.frames = 470;
    missed.inputs.extend([
        makesnes::validate::ReplayInput { start: 60, end: 158, buttons: vec!["up".into()] },
        makesnes::validate::ReplayInput { start: 350, end: 389, buttons: vec!["down".into()] },
        makesnes::validate::ReplayInput { start: 350, end: 357, buttons: vec!["left".into()] },
    ]);
    let (recovered, samples, _) = makesnes::validate::run_replay(&rom, Some(&built.dbg), &missed, None).unwrap();
    assert!(samples.iter().any(|s| s.state == 1 && s.level == 0 && s.cam_x == 256 && s.stage_items == 0));
    assert_eq!(recovered.final_level, 1, "final-screen crystal was not recoverable");
    assert!(makesnes::preview::capture_preview(&rom, &tmp.join("orbit.png"), "png", "shmup", None, 1).is_ok());
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn rpg_guardian_projectiles_are_dodgeable() {
    use makesnes::{art, mechanics, rules, validate};
    let tmp = makesnes::make_private_temp_dir("ms_guardian_aim").unwrap();
    let mut sp = spec::plan_from_idea("action-rpg guardian arena", Some(17));
    sp.levels = 1;
    sp.room_cols = Some(1);
    sp.cutscenes.clear();
    sp.dialogues.clear();
    sp.endings.clear();
    sp.stage_overrides.clear();
    sp.rules = Some(rules::GameRules { player_hp: Some(5), lives: Some(5), ..Default::default() });
    sp.mechanics = Some(mechanics::Mechanics {
        boss_phases: vec![
            mechanics::BossPhase { hp: 2, attack_ticks: 32 },
            mechanics::BossPhase { hp: 1, attack_ticks: 24 },
        ],
        ..Default::default()
    });
    let mut lv = level::Level {
        width: 16, height: 14, grid: vec![art::MT_EMPTY; 16 * 14],
        start: (3, 7), exit: (14, 7),
        entities: vec![level::EntitySpawn { kind: level::ENT_BOSS, x: 12, y: 7 }],
        has_boss: true,
    };
    lv.set(14, 7, art::MT_EXIT);
    let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
    let rom = tmp.join("guardian.sfc");
    fs::write(&rom, &built.rom).unwrap();
    let stationary: validate::ReplaySpec = serde_json::from_value(serde_json::json!({
        "frames": 200, "sample_every": 2,
        "inputs": [{"start": 22, "end": 26, "buttons": ["start"]}],
        "assertions": [{"metric":"boss_phase_mask","eq":1},{"metric":"boss_shots","min":1},{"metric":"lag_total","eq":0}]
    })).unwrap();
    let (m, danger, checks) = validate::run_replay(&rom, Some(&built.dbg), &stationary, None).unwrap();
    assert!(checks.iter().all(|c| c.passed), "{checks:?}");
    assert_eq!(m.reached_state, 1);
    assert!(danger.iter().any(|s| s.state == 1 && s.boss_warning == 1 && s.boss_attack_clock <= 12));
    assert!(danger.iter().any(|s| s.state == 1 && s.px == 48 && s.boss_hp == 3 && s.enemy_projectiles > 0));
    assert!(danger.iter().any(|s| s.state == 1 && s.px == 48 && s.boss_hp == 3 && s.hp < 5),
        "stationary player was not hurt by a boss projectile");
    // Move perpendicular to the first-phase straight bolt before it fires;
    // only the boss is present, so damage cannot be attributed to another foe.
    let mut dodge = stationary;
    dodge.inputs.push(validate::ReplayInput { start: 34, end: 55, buttons: vec!["down".into()] });
    let (m, safe, checks) = validate::run_replay(&rom, Some(&built.dbg), &dodge, None).unwrap();
    assert!(checks.iter().all(|c| c.passed), "{checks:?}");
    assert_eq!(m.reached_state, 1);
    assert!(safe.iter().any(|s| s.state == 1 && s.py >= 150 && s.enemy_projectiles > 0));
    assert!(safe.iter().filter(|s| s.state == 1).all(|s| s.hp == 5 && s.boss_hp == 3),
        "correctly dodged bolts inflicted damage or hurt the guardian");
    fs::remove_dir_all(&tmp).unwrap();
}

#[test]
fn mode7_native_race_campaign() {
    let tmp = makesnes::make_private_temp_dir("ms_race").unwrap();
    let base = Path::new("games/dawn_relay");
    let sp: spec::GameSpec = serde_json::from_str(&fs::read_to_string(base.join("spec.json")).unwrap()).unwrap();
    let lvls = level::parse_ascii_levels(&fs::read_to_string(base.join("levels.txt")).unwrap(), "mode7-racer").unwrap();
    let camp: makesnes::validate::ReplaySpec = serde_json::from_str(&fs::read_to_string(base.join("campaign.json")).unwrap()).unwrap();
    let built = build::build_rom(&sp, Some(&lvls), None, None, None).unwrap();
    let rom = tmp.join("dawn.sfc");
    fs::write(&rom, &built.rom).unwrap();
    let rep = makesnes::validate::validate_rom(&rom, Some(&built.dbg), Some(&sp), "mode7-racer", true, None, Some(&camp), None).unwrap();
    assert!(rep.passed, "Mode 7 campaign: {:?}", rep.checks);
    let replay = rep.checks.iter().find(|c| c.name == "emu_replay").unwrap();
    let m = replay.replay_metrics.as_ref().unwrap();
    assert_eq!(m.bg_mode, 7);
    assert!(replay.samples.iter().any(|s| s.state == 1 && s.race_speed >= 5 && s.cam_x > 20 && (2..=7).contains(&s.race_map_tile)));
    assert!(replay.samples.iter().any(|s| s.state == 1 && s.race_boosts > 0 && s.race_speed == 8));
    assert!(replay.samples.iter().any(|s| s.level == 1 && s.stage_visual == 1));
    let leg2 = replay.samples.iter().find(|s| s.state == 1 && s.level == 1).unwrap();
    assert!((256..=260).contains(&leg2.race_time), "authored stage clock: {}", leg2.race_time);
    println!("Dawn Relay pacing: {:?}", &m.stage_updates[..2]);
    // Without throttle the timer must expire, never auto-win a race.
    let mut idle = camp.clone();
    idle.frames = 540;
    idle.assertions.clear();
    idle.inputs.retain(|i| i.buttons == ["start"]);
    let (blocked, samples, _) = makesnes::validate::run_replay(&rom, Some(&built.dbg), &idle, None).unwrap();
    assert_eq!(blocked.reached_state, 4);
    assert!(samples.iter().all(|s| s.cam_x == 0));
    // Steering onto the shoulder reduces speed. Braking then stops progress.
    let mut rough = idle;
    rough.frames = 180;
    rough.inputs.extend([
        makesnes::validate::ReplayInput { start: 54, end: 178, buttons: vec!["a".into()] },
        makesnes::validate::ReplayInput { start: 65, end: 104, buttons: vec!["right".into()] },
        makesnes::validate::ReplayInput { start: 120, end: 136, buttons: vec!["y".into()] },
    ]);
    let (_, samples, _) = makesnes::validate::run_replay(&rom, Some(&built.dbg), &rough, None).unwrap();
    assert!(samples.iter().any(|s| s.state == 1 && s.race_offroad == 1 && s.race_speed <= 2 && s.race_map_tile == 1));
    assert!(samples.iter().any(|s| (125..=136).contains(&s.frame) && s.race_speed == 0));
    assert!(makesnes::preview::capture_preview(&rom, &tmp.join("dawn.png"), "png", "mode7-racer", None, 1).is_ok());
    fs::remove_dir_all(&tmp).unwrap();
}

fn write_test_png(path: &Path, w: u32, h: u32) {
    let f = fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(f, w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    writer.write_image_data(&vec![200u8; (w * h * 4) as usize]).unwrap();
}

#[cfg(unix)]
fn write_exec_script(path: &Path, body: &str) {
    use std::os::unix::fs::PermissionsExt;
    fs::write(path, body).unwrap();
    let mut perm = fs::metadata(path).unwrap().permissions();
    perm.set_mode(0o755);
    fs::set_permissions(path, perm).unwrap();
}

#[test]
fn cli_mcp_stdio_and_error_branch_coverage() {
    use std::io::Write;
    use std::process::Stdio;

    let dir = makesnes::make_private_temp_dir("ms_cov_it").unwrap();
    let png_p = dir.join("sprite.png");
    write_test_png(&png_p, 16, 16);
    let music_p = dir.join("music.json");
    fs::write(&music_p, serde_json::to_string(&music::default_music_spec("platformer")).unwrap()).unwrap();
    let rom_p = dir.join("idea.sfc");
    let shot_p = dir.join("prev_arpg.png");
    let gif_p = dir.join("prev_rp.gif");
    let replay_p = dir.join("replay.json");

    let replay_json = serde_json::json!({
        "frames": 50,
        "inputs": [{"start": 20, "end": 26, "buttons": ["start", "bogus"]}],
        "inputs_p2": [{"start": 20, "end": 30, "buttons": ["a"]}],
        "sample_every": 25,
        "assertions": [
            {"metric": "final_level", "eq": 0},
            {"metric": "final_score", "eq": 0},
            {"metric": "bg_mode", "min": 1},
            {"metric": "max_scanline_sprites", "max": 32},
            {"metric": "max_scanline_tiles", "max": 34}
        ]
    });
    fs::write(&replay_p, replay_json.to_string()).unwrap();

    // Build via --idea, --assets, --music without --validate (covers cli.rs L169,178,186,190-191,222).
    assert!(bin()
        .args(["build", "--idea", "cat platformer", "--assets"])
        .arg(&png_p)
        .args(["--music"])
        .arg(&music_p)
        .args(["-o"])
        .arg(&rom_p)
        .status()
        .unwrap()
        .success());

    // Build via --idea with --validate --replay (without --report, covers cli.rs L217, load_replay, L221).
    let rom_v = dir.join("idea_val.sfc");
    assert!(bin()
        .args(["build", "--idea", "cat platformer", "-o"])
        .arg(&rom_v)
        .args(["--validate", "--replay"])
        .arg(&replay_p)
        .status()
        .unwrap()
        .success());

    // Validate ROM without sibling .dbg file + replay exercising inputs_p2, bogus button, and all metric arms.
    // Without .dbg, main_loop address is unknown so emu_boot fails (exit != 0) while emu_replay still runs.
    let nodbg_dir = dir.join("nodbg");
    fs::create_dir_all(&nodbg_dir).unwrap();
    let nodbg_rom = nodbg_dir.join("game.sfc");
    fs::copy(&rom_p, &nodbg_rom).unwrap();
    assert!(!bin()
        .args(["validate"])
        .arg(&nodbg_rom)
        .args(["--replay"])
        .arg(&replay_p)
        .status()
        .unwrap()
        .success());

    // Preview remaining branches: action-rpg default inputs and replay-driven GIF.
    assert!(bin()
        .args(["preview"])
        .arg(&rom_p)
        .args(["--genre", "action-rpg", "--format", "png", "-o"])
        .arg(&shot_p)
        .status()
        .unwrap()
        .success());
    let short_rp = dir.join("short_rp.json");
    fs::write(&short_rp, r#"{"frames":60,"inputs":[{"start":22,"end":26,"buttons":["start"]}]}"#).unwrap();
    assert!(bin()
        .args(["preview"])
        .arg(&rom_p)
        .args(["--replay"])
        .arg(&short_rp)
        .args(["--format", "gif", "--frames", "2", "-o"])
        .arg(&gif_p)
        .status()
        .unwrap()
        .success());

    // Art without --audit-only and without --preview (covers cli.rs L272 false branch).
    assert!(bin().args(["art"]).arg(&png_p).status().unwrap().success());

    // MCP stdio server (covers cli.rs L305-306 and mcp::serve_stdio including >1MB line).
    let mut child = bin()
        .args(["mcp", "--root"])
        .arg(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    {
        let stdin = child.stdin.as_mut().unwrap();
        stdin.write_all(br#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}"#).unwrap();
        stdin.write_all(b"\n").unwrap();
        stdin.write_all(br#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
        stdin.write_all(b"\n").unwrap();
        // Exercise both oversized-line paths: a newline exactly at the bounded
        // read limit, and a discarded tail longer than that limit.
        let boundary = "a".repeat(makesnes::mcp::MAX_MCP_LINE_BYTES);
        stdin.write_all(boundary.as_bytes()).unwrap();
        stdin.write_all(b"\n").unwrap();
        let big = "a".repeat(1_048_600);
        stdin.write_all(big.as_bytes()).unwrap();
        stdin.write_all(b"\n").unwrap();
        stdin.write_all(br#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#).unwrap();
        stdin.write_all(b"\n").unwrap();
    }
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("makesnes"), "{stdout}");
    assert_eq!(stdout.matches("line too long").count(), 2, "{stdout}");
    assert!(stdout.lines().filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .any(|response| response["id"] == 2 && response["result"]["tools"].is_array()), "{stdout}");

    #[cfg(unix)]
    {
        // Fake failing Mesen via MESEN_BIN: hits find_mesen MESEN_BIN, missing shot, smoke no-metrics, replay no-metrics.
        let fake_mesen = dir.join("fake_mesen");
        write_exec_script(&fake_mesen, "#!/bin/sh\nexit 1\n");
        let missing_shot = dir.join("never_written.png");
        let st_fail = bin()
            .env("MESEN_BIN", &fake_mesen)
            .args(["validate"])
            .arg(&rom_p)
            .args(["--screenshot"])
            .arg(&missing_shot)
            .args(["--replay"])
            .arg(&replay_p)
            .status()
            .unwrap();
        assert!(!st_fail.success());

        // Missing Mesen everywhere: --strict fails, non-strict warns and passes (also covers unset PATH/HOME).
        let empty_bin = dir.join("empty_bin");
        let empty_home = dir.join("empty_home");
        fs::create_dir_all(&empty_bin).unwrap();
        fs::create_dir_all(&empty_home).unwrap();
        let st_missing_strict = bin()
            .env("MESEN_BIN", "/nonexistent/mesen")
            .env("PATH", &empty_bin)
            .env("HOME", &empty_home)
            .args(["validate"])
            .arg(&rom_p)
            .arg("--strict")
            .status()
            .unwrap();
        assert!(!st_missing_strict.success());
        let st_missing_warn = bin()
            .env("MESEN_BIN", "/nonexistent/mesen")
            .env_remove("PATH")
            .env_remove("HOME")
            .args(["validate"])
            .arg(&rom_p)
            .status()
            .unwrap();
        assert!(st_missing_warn.success());

        // Find Mesen via PATH + LD_PRELOAD already set.
        if let Some(real_mesen) = makesnes::validate::find_mesen() {
            let path_bin = dir.join("path_bin");
            fs::create_dir_all(&path_bin).unwrap();
            std::os::unix::fs::symlink(&real_mesen, path_bin.join("Mesen")).unwrap();
            let st_path = bin()
                .env("MESEN_BIN", "/nonexistent/mesen")
                .env("PATH", &path_bin)
                .env("HOME", &empty_home)
                .env("LD_PRELOAD", "/lib/x86_64-linux-gnu/libstdc++.so.6")
                .args(["validate"])
                .arg(&rom_p)
                .status()
                .unwrap();
            assert!(st_path.success());
        }

        // Fake failing ca65 and fake failing ld65 on PATH (covers build.rs L385-387 and L401-403).
        let ca_fail_dir = dir.join("ca_fail");
        fs::create_dir_all(&ca_fail_dir).unwrap();
        write_exec_script(&ca_fail_dir.join("ca65"), "#!/bin/sh\necho bad_ca65 >&2\nexit 1\n");
        let st_ca = bin()
            .env("PATH", &ca_fail_dir)
            .args(["build", "--idea", "cat", "-o"])
            .arg(dir.join("fail1.sfc"))
            .status()
            .unwrap();
        assert!(!st_ca.success());

        let ld_fail_dir = dir.join("ld_fail");
        fs::create_dir_all(&ld_fail_dir).unwrap();
        std::os::unix::fs::symlink("/usr/bin/ca65", ld_fail_dir.join("ca65")).unwrap();
        write_exec_script(&ld_fail_dir.join("ld65"), "#!/bin/sh\necho bad_ld65 >&2\nexit 1\n");
        let st_ld = bin()
            .env("PATH", &ld_fail_dir)
            .args(["build", "--idea", "cat", "-o"])
            .arg(dir.join("fail2.sfc"))
            .status()
            .unwrap();
        assert!(!st_ld.success());
    }

    let _ = fs::remove_dir_all(&dir);
}


#[test]
fn stage_pickup_gates_and_conditional_cutscenes_are_native() {
    use makesnes::{art, stage, validate};
    let tmp = makesnes::make_private_temp_dir("ms_stage_goal").unwrap();
    for genre in ["platformer", "action-rpg"] {
        let rpg = genre == "action-rpg";
        let mut sp = spec::plan_from_idea(genre, Some(44));
        sp.genre = genre.into();
        sp.levels = 1;
        sp.mechanics = if rpg { None } else {
            Some(makesnes::mechanics::Mechanics { interaction: Some(makesnes::mechanics::Interaction::HealOnPickup), ..Default::default() })
        };
        sp.rules = None;
        sp.dialogues.clear();
        sp.endings.clear();
        sp.stage_overrides = vec![stage::StageOverride { stage: 1, pickup_goal: Some(1), enemy_hp: Some(3), ..Default::default() }];
        sp.cutscenes = serde_json::from_value(serde_json::json!([
            {"after_level":0,"flag_set":4,"text":"Gather the shard."},
            {"after_level":1,"flag_req":4,"text":"The gate remembers."},
            {"after_level":1,"text":"The gate opens."}
        ])).unwrap();
        let y = if rpg { 7 } else { 10 };
        let mut lv = level::Level {
            width: 32, height: 14, grid: vec![art::MT_EMPTY; 32*14],
            start: (3, y), exit: (10, y), entities: vec![], has_boss: false,
        };
        if !rpg {
            for x in 0..32 {
                lv.set(x, 11, art::MT_GROUND_TOP);
                lv.set(x, 12, art::MT_GROUND_FILL);
                lv.set(x, 13, art::MT_GROUND_FILL);
            }
        }
        lv.set(2, y as usize, art::MT_ITEM);
        lv.set(10, y as usize, art::MT_EXIT);
        let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
        let rom = tmp.join(format!("{genre}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        for collect in [false, true] {
            let mut inputs = vec![
                serde_json::json!({"start":22,"end":26,"buttons":["start"]}),
                serde_json::json!({"start":42,"end":46,"buttons":["a"]}),
            ];
            if collect {
                inputs.push(serde_json::json!({"start":55,"end":67,"buttons":["left"]}));
            }
            inputs.push(serde_json::json!({"start":75,"end":170,"buttons":["right"]}));
            let rp: validate::ReplaySpec = serde_json::from_value(serde_json::json!({
                "frames":180, "sample_every":5, "inputs":inputs,
                "assertions":[{"metric":"stage_1_updates","min":1},{"metric":"stage_2_updates","eq":0},{"metric":"typo","eq":0},
                    {"metric":"max_logic_cycles","min":1},{"metric":"max_nmi_cycles","min":1},{"metric":"max_rendered_logic_cycles","min":1},
                    {"metric":"rendered_updates","min":1},{"metric":"forced_blank_updates","min":1}]
            })).unwrap();
            let (m, samples, checks) = validate::run_replay(&rom, Some(&built.dbg), &rp, None).unwrap();
            assert!(checks[0].passed && !checks[1].passed && !checks[2].passed && checks[3].passed && checks[4].passed && checks[5].passed && checks[6].passed && checks[7].passed);
            assert_eq!(m.final_level, u8::from(collect), "{genre}: collect={collect}: {m:?}");
            assert!(samples.iter().any(|s| s.stage_goal == 1 && s.enemy_hp == 3));
            if collect {
                assert!(samples.iter().any(|s| s.stage_items == 1));
                if !rpg {
                    let sym = validate::parse_dbg_symbols(&built.dbg);
                    let off = validate::cpu_to_file_offset(sym["MT_TILES"], "lorom");
                    let empty_word = u16::from_le_bytes([built.rom[off], built.rom[off+1]]);
                    assert!(samples.iter().any(|s| s.stage_items == 1 && s.tile_patches_applied > 0 && s.patch_vram_tile == empty_word),
                        "pickup did not disappear from actual BG1 VRAM");
                    assert!(samples.iter().filter(|s| s.state == 1 && s.stage_items == 1).all(|s| s.hp == 5),
                        "a healing pickup at full HP inflicted damage");
                }
                assert!(samples.iter().any(|s| s.state == 2 && s.cutscene_index == 1), "{genre}: conditional ending beat not selected");
            } else {
                assert_eq!(m.reached_state, 1);
                assert!(samples.iter().all(|s| s.stage_items == 0));
            }
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn native_enemy_behavior_and_collision() {
    use makesnes::{art, mechanics::EnemyBehavior, stage, validate};
    let tmp = makesnes::make_private_temp_dir("ms_native_enemies").unwrap();
    for genre in ["action-rpg", "platformer"] {
        let rpg = genre == "action-rpg";
        let mut sp = spec::plan_from_idea(genre, Some(7));
        sp.genre = genre.into();
        sp.levels = 1;
        sp.cutscenes.clear();
        sp.stage_overrides = vec![stage::StageOverride { stage: 1,
            enemy_behavior: Some(if rpg { EnemyBehavior::Guard } else { EnemyBehavior::Jumper }),
            ..Default::default() }];
        let y = if rpg { 7 } else { 10 };
        let mut lv = level::Level {
            width: 32, height: 14, grid: vec![art::MT_EMPTY; 32*14],
            start: (3, y), exit: (28, y),
            entities: vec![level::EntitySpawn { kind: level::ENT_WALKER, x: 9, y }],
            has_boss: false,
        };
        if rpg {
            for row in 1..13 { lv.set(6, row, art::MT_TREE); }
        } else {
            for x in 0..32 { lv.set(x, 11, art::MT_GROUND_TOP); }
            lv.entities.push(level::EntitySpawn { kind: level::ENT_TURRET, x: 11, y });
        }
        lv.set(28, y as usize, art::MT_EXIT);
        let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
        let rom = tmp.join(format!("{genre}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let replay: validate::ReplaySpec = serde_json::from_value(serde_json::json!({
            "frames":260, "sample_every":2, "inputs":[{"start":22,"end":26,"buttons":["start"]}]})).unwrap();
        let (m, samples, _) = validate::run_replay(&rom, Some(&built.dbg), &replay, None).unwrap();
        assert_eq!(m.lag_total, 0);
        if !rpg {
            // A missing forced-blank boundary must never be reported as measured timing.
            let uninstrumented = built.dbg.lines().filter(|line| !line.contains("name=\"level_force_blank\"")).collect::<Vec<_>>().join("\n");
            for strict in [false, true] {
                let rep = validate::validate_rom(&rom, Some(&uninstrumented), Some(&sp), genre, strict, None, Some(&replay), None).unwrap();
                let timing = rep.checks.iter().find(|c| c.name == "emu_replay_timing").unwrap();
                assert_eq!(timing.status, if strict { "fail" } else { "warn" });
                assert!(timing.detail.contains("instrumented=false"));
                if strict { assert!(!rep.passed); }
            }
        }
        let play: Vec<_> = samples.iter().filter(|s| s.state == 1).collect();
        assert!(!play.is_empty());
        assert!(play.iter().all(|s| s.first_enemy_kind == level::ENT_JUMPER));
        if rpg {
            let min_x = play.iter().map(|s| s.first_enemy_x).min().unwrap();
            assert!((104..=110).contains(&min_x), "guard should approach but not pass wall: {min_x}");
            assert!(play.iter().all(|s| s.first_enemy_y == 112));
        } else {
            assert!(play.iter().any(|s| s.first_enemy_y < 154), "jumper never hopped");
            assert!(play.iter().all(|s| s.first_enemy_x == 144 && s.first_enemy_y <= 160));
            assert!(play.iter().any(|s| s.enemy_projectiles > 0), "turret never fired");
            assert!(play.iter().any(|s| s.hp < play[0].hp), "enemy projectile never hit player");
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn native_enemy_telegraphs_dodges_and_stagger() {
    use makesnes::{art, mechanics, rules, stage, validate};
    let tmp = makesnes::make_private_temp_dir("ms_enemy_combat").unwrap();
    for mapper in ["lorom", "hirom"] {
        for genre in ["action-rpg", "platformer"] {
            let rpg = genre == "action-rpg";
            let mut sp = spec::plan_from_idea(genre, Some(17));
            sp.mapper = mapper.into();
            sp.levels = 1;
            sp.room_cols = rpg.then_some(1);
            sp.cutscenes.clear();
            sp.dialogues.clear();
            sp.endings.clear();
            sp.rules = Some(rules::GameRules { player_hp: Some(5), lives: Some(5), ..Default::default() });
            sp.stage_overrides = vec![stage::StageOverride { stage: 1, enemy_hp: Some(2), ..Default::default() }];
            sp.mechanics = Some(mechanics::Mechanics {
                enemy_combat: Some(mechanics::EnemyCombat { windup_ticks: 24, recovery_ticks: 48, stagger_ticks: 12 }),
                ..Default::default()
            });
            let y = if rpg { 7 } else { 10 };
            let width = if rpg { 16 } else { 32 };
            let mut lv = level::Level {
                width, height: 14, grid: vec![art::MT_EMPTY; width*14],
                start: (3, y), exit: (14, y), has_boss: false,
                entities: vec![level::EntitySpawn {
                    kind: if rpg { level::ENT_JUMPER } else { level::ENT_TURRET },
                    x: if rpg { 4 } else { 9 }, y,
                }],
            };
            if !rpg {
                for x in 0..width { lv.set(x, 11, art::MT_GROUND_TOP); }
            }
            lv.set(14, y as usize, art::MT_EXIT);
            let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
            let rom = tmp.join(format!("{genre}-{mapper}.sfc"));
            fs::write(&rom, &built.rom).unwrap();
            let stationary: validate::ReplaySpec = serde_json::from_value(serde_json::json!({
                "frames":160, "sample_every":1, "inputs":[{"start":22,"end":26,"buttons":["start"]}]
            })).unwrap();
            let (m, trace, _) = validate::run_replay(&rom, Some(&built.dbg), &stationary, None).unwrap();
            assert_eq!(m.lag_total, 0);
            assert!(m.max_rendered_logic_cycles > 0 && m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
            assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
            let warning = trace.iter().find(|s| s.state == 1 && s.first_enemy_action == 1).expect("windup");
            let recovery = trace.iter().find(|s| s.frame > warning.frame && s.first_enemy_action == 2).expect("recovery");
            assert_eq!(warning.first_enemy_action_ticks, 24);
            assert_eq!(recovery.frame - warning.frame, 24);
            assert_eq!(recovery.first_enemy_action_ticks, 48);
            assert!(trace.iter().filter(|s| s.frame >= warning.frame && s.frame < recovery.frame).all(|s| s.hp == 5 && s.enemy_projectiles == 0));
            assert!(trace.iter().any(|s| s.state == 1 && s.hp < 5 && s.player_invuln > 0), "{genre} {mapper}: no damage after warning");
            if rpg {
                assert_eq!(recovery.hp, 4, "guard's committed strike must resolve once");
                assert!(trace.iter().filter(|s| s.frame >= recovery.frame && s.frame < recovery.frame + 48).all(|s| s.hp == 4));
                let mut dodge = stationary.clone();
                dodge.inputs.push(validate::ReplayInput {
                    start: warning.frame + 2, end: warning.frame + 18, buttons: vec!["down".into()],
                });
                let (_, safe, _) = validate::run_replay(&rom, Some(&built.dbg), &dodge, None).unwrap();
                assert!(safe.iter().any(|s| s.first_enemy_action == 2 && s.frame == recovery.frame && s.hp == 5),
                    "moving out of range did not dodge the first strike");
                let mut interrupt = stationary;
                interrupt.inputs.push(validate::ReplayInput {
                    start: warning.frame + 3, end: warning.frame + 4, buttons: vec!["b".into()],
                });
                let (_, stopped, _) = validate::run_replay(&rom, Some(&built.dbg), &interrupt, None).unwrap();
                assert!(stopped.iter().any(|s| s.first_enemy_action == 3 && s.first_enemy_hp == 1 && s.first_enemy_action_ticks > 0),
                    "surviving hit did not interrupt guard windup");
                assert!(stopped.iter().filter(|s| s.frame >= warning.frame && s.frame <= recovery.frame).all(|s| s.hp == 5 && s.first_enemy_action != 2),
                    "interrupted attack still resolved");
            } else {
                assert!(recovery.enemy_projectiles > 0, "turret recovery began without launching its bolt");
                assert!(trace.iter().any(|s| s.first_enemy_action == 1 && s.frame >= recovery.frame + 48),
                    "turret failed to rearm after recovery");
            }
            println!("{genre} {mapper}: warning {}, strike {}, recovery {}", warning.frame, recovery.frame, recovery.first_enemy_action_ticks);
        }
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn platformer_walkers_cross_world_pages_without_wrapping() {
    use makesnes::{art, stage, validate};
    let tmp = makesnes::make_private_temp_dir("ms_walker_pages").unwrap();
    let mut sp = spec::plan_from_idea("platformer", Some(7));
    sp.levels = 1;
    sp.cutscenes.clear();
    sp.stage_overrides = vec![stage::StageOverride {
        stage: 1, enemy_behavior: Some(makesnes::mechanics::EnemyBehavior::Walker), ..Default::default()
    }];
    let mut lv = level::Level {
        width: 32, height: 14, grid: vec![art::MT_EMPTY; 32*14],
        start: (3, 10), exit: (30, 10), has_boss: false,
        entities: vec![level::EntitySpawn { kind: level::ENT_WALKER, x: 15, y: 10 }],
    };
    for x in 0..32 { lv.set(x, 11, art::MT_GROUND_TOP); }
    lv.set(30, 10, art::MT_EXIT);
    let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
    let rom = tmp.join("walker.sfc");
    fs::write(&rom, &built.rom).unwrap();
    let replay = serde_json::from_value(serde_json::json!({
        "frames":180,"sample_every":1,"inputs":[{"start":22,"end":26,"buttons":["start"]}]
    })).unwrap();
    let (m, trace, _) = validate::run_replay(&rom, Some(&built.dbg), &replay, None).unwrap();
    assert_eq!(m.lag_total, 0);
    let xs: Vec<_> = trace.iter().filter(|s| s.state == 1).map(|s| s.first_enemy_x).collect();
    assert!(xs.contains(&255) && xs.contains(&256) && xs.contains(&272), "walker never crossed page: {xs:?}");
    assert!(xs.windows(2).all(|w| w[0].abs_diff(w[1]) <= 1), "walker teleported at page boundary: {xs:?}");
    assert!(xs.iter().all(|&x| (240..=272).contains(&x)));
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn generated_rpg_gate_requires_and_consumes_key() {
    use makesnes::{rules, validate};
    let tmp = makesnes::make_private_temp_dir("ms_rpg_generated_gate").unwrap();
    let lv = level::generate_campaign_level("action-rpg", 1, 3, 2, 17, 2);
    let key = lv.entities.iter().find(|e| e.kind == level::ENT_KEY).unwrap();
    let key_y = key.y;
    assert_eq!(key.x, 11);
    for mapper in ["lorom", "hirom"] {
        let mut sp = spec::plan_from_idea("action-rpg", Some(17));
        sp.mapper = mapper.into();
        sp.levels = 1;
        sp.cutscenes.clear();
        sp.dialogues.clear();
        sp.endings.clear();
        sp.rules = Some(rules::GameRules { player_hp: Some(8), lives: Some(8), speed_preset: Some("normal".into()), ..Default::default() });
        let built = build::build_rom(&sp, Some(std::slice::from_ref(&lv)), None, None, None).unwrap();
        assert!(built.level_issues.is_empty());
        let rom = tmp.join(format!("gate-{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let blocked: validate::ReplaySpec = serde_json::from_value(serde_json::json!({
            "frames":220,"sample_every":1,
            "inputs":[{"start":22,"end":26,"buttons":["start"]},{"start":30,"end":205,"buttons":["right"]}]
        })).unwrap();
        let (m, trace, _) = validate::run_replay(&rom, Some(&built.dbg), &blocked, None).unwrap();
        assert_eq!(m.lag_total, 0);
        assert_eq!(m.reached_state, 1);
        assert!(trace.iter().any(|s| s.state == 1 && s.room == 0 && s.px >= 225));
        assert!(trace.iter().filter(|s| s.state == 1).all(|s| s.room == 0 && s.keys == 0 && s.px <= 231));
        let detour = if key_y < 7 { "up" } else { "down" };
        let back = if key_y < 7 { "down" } else { "up" };
        let unlocked = serde_json::from_value(serde_json::json!({
            "frames":360,"sample_every":1,
            "inputs":[{"start":22,"end":26,"buttons":["start"]},
                {"start":30,"end":92,"buttons":["right"]},
                {"start":93,"end":116,"buttons":[detour]},
                {"start":117,"end":140,"buttons":[back]},
                {"start":141,"end":345,"buttons":["right"]}]
        })).unwrap();
        let (m, trace, _) = validate::run_replay(&rom, Some(&built.dbg), &unlocked, None).unwrap();
        assert_eq!(m.lag_total, 0);
        assert!(trace.iter().any(|s| s.state == 1 && s.keys == 1), "key not collected");
        assert!(trace.iter().any(|s| s.state == 1 && s.room == 1 && s.keys == 0), "door not unlocked/consumed");
        assert_eq!(m.reached_state, 3, "{mapper}: generated gate route did not finish");
        assert!(m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn platformer_late_checkpoint_restores_world_and_vram() {
    use makesnes::{art, rules, validate};
    let tmp = makesnes::make_private_temp_dir("ms_late_checkpoint").unwrap();
    let mut sp = spec::plan_from_idea("platformer", Some(7));
    sp.levels = 1;
    sp.cutscenes.clear();
    sp.rules = Some(rules::GameRules { player_hp: Some(8), lives: Some(8), ..Default::default() });
    let mut lv = level::Level {
        width: 96, height: 14, grid: vec![art::MT_EMPTY; 96*14],
        start: (17, 10), exit: (91, 10), entities: vec![], has_boss: false,
    };
    for x in 0..96 {
        if !(54..61).contains(&x) {
            lv.set(x, 11, art::MT_GROUND_TOP);
            lv.set(x, 12, art::MT_GROUND_FILL);
            lv.set(x, 13, art::MT_GROUND_FILL);
        }
    }
    lv.set(20, 10, art::MT_CHECKPOINT);
    lv.set(45, 11, art::MT_BRICK); // same ring slot as col 13, distinct VRAM word
    lv.set(91, 10, art::MT_EXIT);
    let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
    let rom = tmp.join("checkpoint.sfc");
    fs::write(&rom, &built.rom).unwrap();
    let replay = serde_json::from_value(serde_json::json!({
        "frames":430,"sample_every":1,
        "inputs":[{"start":22,"end":26,"buttons":["start"]},{"start":35,"end":400,"buttons":["right"]}]
    })).unwrap();
    let (m, trace, _) = validate::run_replay(&rom, Some(&built.dbg), &replay, None).unwrap();
    assert_eq!(m.lag_total, 0);
    assert!(trace.iter().any(|s| s.state == 1 && s.px == 272 && s.checkpoint_x == 272 && s.cam_x == 160));
    assert!(trace.iter().any(|s| s.state == 1 && s.checkpoint_x == 320));
    let sym = validate::parse_dbg_symbols(&built.dbg);
    let off = validate::cpu_to_file_offset(sym["MT_TILES"], "lorom");
    let tile = |id: u8| u16::from_le_bytes([built.rom[off+id as usize*8], built.rom[off+id as usize*8+1]]);
    assert_ne!(tile(art::MT_GROUND_TOP), tile(art::MT_BRICK));
    assert!(trace.iter().any(|s| s.cam_x / 16 == 45 && s.camera_floor_tile == tile(art::MT_BRICK)));
    assert!(trace.iter().any(|s| s.state == 1 && s.hp < 8 && s.px == 320 && s.cam_x == 208 && s.camera_floor_tile == tile(art::MT_GROUND_TOP)),
        "late checkpoint or actual BG1 VRAM ring was not restored");
    assert!(m.forced_blank_updates >= 2 && m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn native_rpg_relic_switch_and_checkpoint_roundtrip() {
    use makesnes::{art, mechanics, rules, stage, validate};
    let dir = makesnes::make_private_temp_dir("ms_progression").unwrap();
    let mut sp = spec::plan_from_idea("action-rpg", Some(77));
    sp.levels = 2;
    sp.room_cols = Some(1);
    sp.sram = true;
    sp.mechanics = Some(mechanics::Mechanics { progression: Some(true), ..Default::default() });
    sp.rules = Some(rules::GameRules { player_hp: Some(5), player_mp: Some(4), magic_cost: Some(2), speed_preset: Some("normal".into()), ..Default::default() });
    sp.dialogues.clear();
    sp.endings.clear();
    sp.cutscenes = serde_json::from_value(serde_json::json!([
        {"after_level":0,"flag_set":3,"text":"Find the relics."}
    ])).unwrap();
    sp.stage_overrides = vec![
        stage::StageOverride { stage: 1, required_relics: vec![stage::Relic::Rune, stage::Relic::Blade, stage::Relic::Ward], ..Default::default() },
        stage::StageOverride { stage: 2, required_relics: vec![stage::Relic::Rune], ..Default::default() },
    ];
    let mut first = level::Level {
        width: 16, height: 14, grid: vec![art::MT_GROUND_TOP; 16 * 14],
        start: (3, 7), exit: (13, 7), entities: vec![], has_boss: false,
    };
    for x in 1..15 { first.set(x, 7, art::MT_EMPTY); }
    first.set(4, 7, art::MT_RUNE);
    first.set(5, 7, art::MT_BLADE);
    first.set(6, 7, art::MT_WARD);
    first.set(7, 7, art::MT_SWITCH);
    first.set(9, 7, art::MT_SEAL);
    first.set(10, 7, art::MT_ITEM);
    first.set(13, 7, art::MT_EXIT);
    let mut second = first.clone();
    for x in 4..=10 { second.set(x, 7, art::MT_EMPTY); }
    second.set(3, 7, art::MT_SHRINE);
    for mapper in ["lorom", "hirom"] {
        sp.mapper = mapper.into();
        let built = build::build_rom(&sp, Some(&[first.clone(), second.clone()]), None, None, None).unwrap();
        assert!(built.level_issues.is_empty(), "{:?}", built.level_issues);
        let rom = dir.join(format!("relic-{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let input = |start, end, buttons: &[&str]| serde_json::json!({"start":start,"end":end,"buttons":buttons});
        let run = |frames, inputs: &[serde_json::Value]| {
            let replay = serde_json::from_value(serde_json::json!({"frames":frames,"sample_every":1,"inputs":inputs})).unwrap();
            validate::run_replay(&rom, Some(&built.dbg), &replay, None).unwrap()
        };
        let initial = vec![input(22, 26, &["start"]), input(42, 46, &["a"]), input(51, 54, &["a"])];
        let mut walk = initial.clone();
        walk.push(input(60, 155, &["right"]));
        let (metrics, blocked, _) = run(165, &walk);
        assert_eq!(metrics.lag_total, 0);
        assert_eq!(metrics.final_level, 0);
        assert!(blocked.iter().any(|s| s.state == 1 && s.relics == 0 && s.mp == 4));
        assert!(blocked.iter().filter(|s| s.state == 1 && s.relics == 0).all(|s| s.shots_fired == 0));
        assert!(blocked.iter().any(|s| s.state == 1 && s.relics == 7 && s.relic_goal == 7 && s.px == 135 && s.switch_on == 0));
        let at_switch = blocked.iter().find(|s| s.state == 1 && s.relics == 7 && (108..=112).contains(&s.px)).expect("walk never reached switch").frame;
        let mut solved = initial.clone();
        solved.push(input(60, at_switch, &["right"]));
        solved.push(input(at_switch+8, at_switch+12, &["y"]));
        solved.push(input(at_switch+17, at_switch+20, &["a"]));
        solved.push(input(at_switch+26, at_switch+90, &["right"]));
        let (m, trace, _) = run(at_switch+110, &solved);
        assert_eq!(m.lag_total, 0);
        assert!(trace.iter().any(|s| s.switch_on == 1 && s.relics == 7), "switch never activated");
        assert!(trace.iter().any(|s| s.level == 0 && s.shots_fired == 1 && s.mp == 2), "successful cast did not charge MP");
        let checkpoint = trace.iter().find(|s| s.state == 1 && s.level == 1).expect("exit remained blocked");
        assert_eq!(checkpoint.relics, 7);
        assert_eq!(checkpoint.mp, 4);
        assert_ne!(checkpoint.story_flags0 & 8, 0);
        assert!(checkpoint.score > 0);
        // Replay the same controller route, then abandon and resume from SRAM.
        // Truncate the long right input so the player remains near stage 2 entry.
        solved.pop();
        solved.push(input(at_switch+26, checkpoint.frame, &["right"]));
        let saved_score = checkpoint.score;
        let t = checkpoint.frame + 12;
        solved.push(input(t, t+3, &["start","select"]));
        solved.push(input(t+14, t+17, &["b"]));
        solved.push(input(t+30, t+33, &["a"]));
        solved.push(input(t+50, t+53, &["a"]));
        solved.push(input(t+70, t+73, &["a"]));
        solved.push(input(t+85, t+88, &["y"]));
        let (m, trace, _) = run(t+105, &solved);
        assert!(trace.iter().any(|s| s.frame >= t && s.state == 0 && s.relics == 0 && s.story_flags0 == 0 && s.sram_valid == 1));
        assert!(trace.iter().any(|s| s.frame >= t+18 && s.state == 1 && s.level == 1 && s.relics == 7 && s.story_flags0 & 8 != 0 && s.score == saved_score));
        assert!(trace.iter().any(|s| s.frame >= t+74 && s.frame < t+85 && s.mp == 0 && s.shots_fired == 2), "empty MP did not stop a third cast");
        assert!(trace.iter().any(|s| s.frame >= t+89 && s.mp == 4 && s.shots_fired == 2), "shrine did not refill magic");
        assert_eq!(m.lag_total, 0);
        assert!(m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
        println!("progression {mapper}: rendered {}, NMI {}, forced blank {}", m.max_rendered_logic_cycles, m.max_nmi_cycles, m.forced_blank_updates);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn procedural_campaign_exports_and_native_quest() {
    use makesnes::{campaign, mechanics, rules, validate};
    let dir = makesnes::make_private_temp_dir("ms_procedural_quest").unwrap();
    let mut sp = spec::plan_from_idea("emerald relic dungeon rpg", Some(1));
    assert!(sp.mechanics.as_ref().unwrap().progression == Some(true));
    sp.levels = 2;
    sp.room_cols = Some(1);
    sp.rules = Some(rules::GameRules { player_hp: Some(8), lives: Some(8), player_mp: Some(8), speed_preset: Some("normal".into()), ..Default::default() });
    sp.mechanics.as_mut().unwrap().boss_phases = vec![
        mechanics::BossPhase { hp: 1, attack_ticks: 40 },
        mechanics::BossPhase { hp: 1, attack_ticks: 28 },
    ];
    let input_spec = dir.join("input.json");
    let out_spec = dir.join("resolved.json");
    let out_levels = dir.join("levels.json");
    fs::write(&input_spec, serde_json::to_vec(&sp).unwrap()).unwrap();
    assert!(bin().args(["campaign", "--spec"]).arg(&input_spec).args(["--spec-out"]).arg(&out_spec).args(["--levels-out"]).arg(&out_levels).status().unwrap().success());
    let effective: spec::GameSpec = serde_json::from_str(&fs::read_to_string(&out_spec).unwrap()).unwrap();
    let maps = level::parse_json_levels(&fs::read_to_string(&out_levels).unwrap()).unwrap();
    let (expected, expected_maps) = campaign::generate(&sp).unwrap();
    assert_eq!(maps, expected_maps);
    assert_eq!(serde_json::to_value(&effective).unwrap(), serde_json::to_value(&expected).unwrap());
    assert!(bin().args(["campaign", "--idea", "relic dungeon", "--seed", "1", "--spec-out"]).arg(dir.join("idea.json")).args(["--levels-out"]).arg(dir.join("idea-maps.json")).status().unwrap().success());
    assert!(!bin().args(["campaign", "--spec-out"]).arg(&out_spec).args(["--levels-out"]).arg(&out_levels).status().unwrap().success());
    assert!(!bin().args(["campaign", "--idea", "dungeon", "--spec-out"]).arg(&out_spec).args(["--levels-out"]).arg(&out_spec).status().unwrap().success());

    let req = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makesnes_level","arguments":{"spec":sp}}});
    let response: serde_json::Value = serde_json::from_str(&mcp::handle_message(&dir, &req.to_string()).unwrap()).unwrap();
    let payload: serde_json::Value = serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(payload["spec"], serde_json::to_value(&effective).unwrap());
    assert_eq!(level::parse_json_levels(&payload["levels"].to_string()).unwrap(), maps);
    assert_eq!(payload["level_issues"].as_array().unwrap().len(), 0);

    for mapper in ["lorom", "hirom"] {
        sp.mapper = mapper.into();
        let mut explicit = effective.clone();
        explicit.mapper = mapper.into();
        let built = build::build_rom(&sp, None, None, None, None).unwrap();
        let exported = build::build_rom(&explicit, Some(&maps), None, None, None).unwrap();
        assert_eq!(built.sha256, exported.sha256, "exported maps and rules must reproduce generated ROM");
        assert!(built.level_issues.is_empty(), "{:?}", built.level_issues);
        let rom = dir.join(format!("{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let input = |start, end, buttons: &[&str]| serde_json::json!({"start":start,"end":end,"buttons":buttons});
        let run = |frames, inputs: &[serde_json::Value]| {
            let replay = serde_json::from_value(serde_json::json!({"frames":frames,"sample_every":1,"inputs":inputs})).unwrap();
            validate::run_replay(&rom, Some(&built.dbg), &replay, None).unwrap()
        };
        let initial = vec![input(22,26,&["start"]), input(42,46,&["a"]), input(60,155,&["right"]), input(175,179,&["a"])];
        let mut blocked = initial.clone();
        blocked.push(input(200,280,&["right"]));
        let (m, trace, _) = run(295, &blocked);
        assert_eq!(m.lag_total, 0);
        assert!(trace.iter().any(|s| s.level == 0 && s.relics == 1 && s.stage_items >= 1));
        assert!(trace.iter().any(|s| s.state == 1 && s.level == 1 && s.relics == 1 && s.px == 119 && s.switch_on == 0), "generated barrier was not enforced: {m:?}");
        let x = trace.iter().find(|s| s.level == 1 && s.state == 1 && (92..=96).contains(&s.px)).expect("failed to reach switch column").frame;
        let mut solved = initial;
        solved.extend([
            input(200,x,&["right"]), input(x+6,x+21,&["up"]), input(x+26,x+29,&["y"]),
            input(x+36,x+51,&["down"]), input(x+58,x+122,&["right"]),
        ]);
        // Alternate sword and magic while moving and then hold the exit area.
        for offset in (60..=220).step_by(16) {
            solved.push(input(x+offset, x+offset+2, &["a","b"]));
        }
        let (mut m, mut trace, _) = run(x+250, &solved);
        assert!(trace.iter().any(|s| s.level == 1 && s.switch_on == 1), "generated switch detour failed");
        assert!(trace.iter().any(|s| s.level == 1 && s.relics == 7 && s.relic_goal == 7 && s.stage_items >= 2), "generated relic route did not satisfy gates");
        if m.reached_state != 3 {
            // The portal checks victory on overlap. If combat outlasts the
            // approach, repeat the route and stop on the portal, not the wall.
            let portal = trace.iter().find(|s| s.state == 1 && s.level == 1 && s.relics == 7 && (185..=191).contains(&s.px)).expect("portal never reached").frame;
            let walk = solved.iter_mut().find(|v| v["start"].as_u64() == Some(u64::from(x+58))).unwrap();
            walk["end"] = serde_json::json!(portal);
            (m, trace, _) = run(x+250, &solved);
        }
        assert_eq!(m.reached_state, 3, "generated boss finale not completed: {m:?}, last sample {:?}", trace.last());
        assert_eq!(m.boss_phase_mask, 3);
        assert_eq!(m.lag_total, 0);
        assert!(m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_generated_seed_sweep_records_and_replays() {
    use makesnes::{quality, rules};
    let dir = makesnes::make_private_temp_dir("ms_native_sweep").unwrap();
    let mut sp = spec::plan_from_idea("emerald relic dungeon RPG", Some(1));
    sp.levels = 2;
    sp.room_cols = Some(3);
    sp.rules = Some(rules::GameRules {
        player_hp: Some(8), player_mp: Some(8), lives: Some(8),
        speed_preset: Some("normal".into()), ..Default::default()
    });
    let report = quality::sweep(&sp, 2, 1800).unwrap();
    println!("LoROM sweep: {:?}", report.candidates.iter().map(|c| (&c.seed, &c.quality, c.replay_verified)).collect::<Vec<_>>());
    assert!(report.selected_seed.is_some(), "no verified LoROM seed");
    for c in &report.candidates {
        assert!(c.replay_verified, "seed {}: {:?}", c.seed, c.quality);
        let q = c.quality.as_ref().unwrap();
        assert!(q.completed && q.hardware_ok && q.accepted);
        assert_eq!(q.stages.len(), 2);
        assert!(q.stages.iter().all(|s| s.unique_tiles >= 20));
        assert!(!c.replay.as_ref().unwrap().inputs.is_empty());
    }
    // Exercise the CLI's ordinary file and stdout reports and both mappers.
    sp.mapper = "hirom".into();
    let path = dir.join("game.json");
    let report_path = dir.join("sweep.json");
    fs::write(&path, serde_json::to_vec(&sp).unwrap()).unwrap();
    let result = bin().args(["sweep", "--spec"]).arg(&path).args(["--seeds","1","--frames","1800","-o"]).arg(&report_path).output().unwrap();
    assert!(result.status.success(), "status: {}; stdout: {}; stderr: {}", result.status, String::from_utf8_lossy(&result.stdout), String::from_utf8_lossy(&result.stderr));
    let value: serde_json::Value = serde_json::from_slice(&fs::read(&report_path).unwrap()).unwrap();
    assert_eq!(value["selected_seed"], 1);
    assert_eq!(value["candidates"][0]["replay_verified"], true);
    let partial = bin().args(["sweep", "--spec"]).arg(&path).args(["--seeds","1","--frames","120"]).output().unwrap();
    assert_eq!(partial.status.code(), Some(1));
    let rejected: serde_json::Value = serde_json::from_slice(&partial.stdout).unwrap();
    assert!(rejected["selected_seed"].is_null());
    assert_eq!(rejected["candidates"][0]["quality"]["completed"], false);
    assert_eq!(rejected["candidates"][0]["replay_verified"], false);
    assert!(!bin().args(["sweep"]).status().unwrap().success());
    assert!(!bin().args(["sweep", "--idea","relic dungeon RPG","--seeds","0"]).status().unwrap().success());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn v020_hardware_and_contract_regressions() {
    use makesnes::{art, mechanics, rules, stage, story, validate};
    let mesen = validate::find_mesen().expect("Mesen 2.1.1 required");
    let tmp = makesnes::make_private_temp_dir("ms_v020_reg").unwrap();

    // 1. 4-screen (width=64) platformer: backtrack left after crossing col 32 and verify BG1 VRAM ring restored.
    {
        let mut sp = spec::plan_from_idea("platformer", Some(1));
        sp.levels = 1;
        sp.screens = 4;
        sp.cutscenes.clear();
        sp.rules = Some(rules::GameRules { speed_preset: Some("fast".into()), ..Default::default() });
        let mut lv = level::Level {
            width: 64, height: 14, grid: vec![art::MT_EMPTY; 64 * 14],
            start: (1, 10), exit: (62, 10), entities: vec![], has_boss: false,
        };
        for x in 0..64 { lv.set(x, 11, art::MT_GROUND_TOP); }
        lv.set(0, 10, art::MT_BRICK); // col 0 row 10 has brick; col 32 row 10 is empty!
        let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
        let rom = tmp.join("backtrack.sfc");
        fs::write(&rom, &built.rom).unwrap();
        let syms = validate::parse_dbg_symbols(&built.dbg);
        let mt_off = validate::cpu_to_file_offset(syms["MT_TILES"], "lorom");
        let brick_tl = u16::from_le_bytes([built.rom[mt_off + art::MT_BRICK as usize * 8], built.rom[mt_off + art::MT_BRICK as usize * 8 + 1]]);
        let out_p = tmp.join("backtrack.json");
        let lua_p = tmp.join("backtrack.lua");
        let lua = format!(r#"
local f, cam_max, vram_tl, lag = 0, 0, 0, 0
emu.addEventCallback(function()
  local inp = {{a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false}}
  if f >= 20 and f <= 26 then inp.start = true end
  if f >= 40 and f <= 210 then inp.right = true; inp.y = true end
  if f >= 220 and f <= 410 then inp.left = true; inp.y = true end
  emu.setInput(inp, 0, 0)
end, emu.eventType.inputPolled)
emu.addEventCallback(function()
  f = f + 1
  local cx = emu.read({cx}, emu.memType.snesWorkRam) + 256 * emu.read({cx}+1, emu.memType.snesWorkRam)
  if cx > cam_max then cam_max = cx end
  if f == 420 then
    lag = emu.read({lag}, emu.memType.snesWorkRam)
    local va = 2 * (0x4000 + 20 * 32)
    vram_tl = emu.read(va, emu.memType.snesVideoRam) + 256 * emu.read(va + 1, emu.memType.snesVideoRam)
    local fh = io.open("{out}", "w")
    fh:write(string.format('{{"cam_max":%d,"cam_end":%d,"vram_tl":%d,"lag":%d}}\n', cam_max, cx, vram_tl, lag))
    fh:close()
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#, cx = syms["cam_x_lo"], lag = syms["lag_count"], out = makesnes::lua_escape(&out_p.to_string_lossy()));
        fs::write(&lua_p, lua).unwrap();
        let st = validate::mesen_command(&mesen, &rom, &lua_p, &tmp.join("xdg_bt"), 30).output().unwrap();
        assert!(st.status.success(), "backtrack mesen failed");
        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&out_p).unwrap()).unwrap();
        assert!(v["cam_max"].as_u64().unwrap() >= 272, "did not scroll past col 32: {v}");
        assert_eq!(v["cam_end"].as_u64().unwrap(), 0, "did not backtrack to col 0: {v}");
        assert_eq!(v["vram_tl"].as_u64().unwrap(), brick_tl as u64, "BG1 VRAM col 0 brick not restored: {v} expected {brick_tl}");
        assert_eq!(v["lag"].as_u64().unwrap(), 0, "lag during backtracking: {v}");
    }

    // 2. SRAM persists story_flags[16] & score across reset and restores cleanly on B: CONTINUE.
    {
        let mut sp = spec::plan_from_idea("platformer", Some(2));
        sp.levels = 2;
        sp.cutscenes = vec![story::CutsceneBeat { after_level: 0, flag_req: None, speaker: None, song: None, flag_set: Some(5), text: "Flag five.".into() }];
        sp.endings = vec![
            story::EndingVariant { min_score_thousands: 1, flag_req: Some(5), text: "High score.".into() },
            story::EndingVariant { min_score_thousands: 0, flag_req: Some(5), text: "Flag restored.".into() },
            story::EndingVariant { min_score_thousands: 0, flag_req: None, text: "Fallback.".into() },
        ];
        let mut l1 = level::Level { width: 32, height: 14, grid: vec![art::MT_EMPTY; 32 * 14], start: (2, 10), exit: (6, 10), entities: vec![], has_boss: false };
        for x in 0..32 { l1.set(x, 11, art::MT_GROUND_TOP); }
        l1.set(4, 10, art::MT_ITEM);
        l1.set(6, 10, art::MT_EXIT);
        let mut l2 = l1.clone();
        l2.set(4, 10, art::MT_EMPTY);
        l2.set(6, 10, art::MT_EMPTY);
        l2.exit = (16, 10);
        l2.set(16, 10, art::MT_EXIT);
        let built = build::build_rom(&sp, Some(&[l1, l2]), None, None, None).unwrap();
        let rom = tmp.join("sram_flags.sfc");
        fs::write(&rom, &built.rom).unwrap();
        let syms = validate::parse_dbg_symbols(&built.dbg);
        let out_p = tmp.join("sram.json");
        let lua_p = tmp.join("sram.lua");
        let lua = format!(r#"
local f, phase, lvl, sc, sf0 = 0, 0, 0, 0, 0
local ptr_lo = {ptr}
local end1 = {end1}
emu.addEventCallback(function()
  local inp = {{a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false}}
  if phase == 0 then
    if f >= 20 and f <= 26 then inp.start = true end
    if f >= 44 and f <= 48 then inp.a = true end
    if f >= 55 and f <= 130 then inp.right = true end
  else
    if f >= 20 and f <= 26 then inp.b = true end
    if f >= 45 and f <= 185 then inp.right = true end
  end
  emu.setInput(inp, 0, 0)
end, emu.eventType.inputPolled)
emu.addEventCallback(function()
  f = f + 1
  if phase == 0 and f == 105 then
    phase = 1
    f = 0
    emu.reset()
    return
  end
  if phase == 1 and f == 40 then
    lvl = emu.read({lv}, emu.memType.snesWorkRam)
    sc = emu.read({sc}, emu.memType.snesWorkRam) + 256 * emu.read({sc}+1, emu.memType.snesWorkRam)
    sf0 = emu.read({sf}, emu.memType.snesWorkRam)
  end
  if phase == 1 and f == 200 then
    local ptr = emu.read(ptr_lo, emu.memType.snesWorkRam) + 256 * emu.read(ptr_lo+1, emu.memType.snesWorkRam)
    local st = emu.read({st}, emu.memType.snesWorkRam)
    local fh = io.open("{out}", "w")
    fh:write(string.format('{{"lvl":%d,"sc":%d,"sf0":%d,"st":%d,"ptr":%d,"end1":%d}}\n', lvl, sc, sf0, st, ptr, end1))
    fh:close()
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#, lv = syms["cur_level"], sc = syms["score_lo"], sf = syms["story_flags"], st = syms["state"], ptr = syms["ptr_lo"], end1 = syms["END_TEXT_1"] & 0xFFFF, out = makesnes::lua_escape(&out_p.to_string_lossy()));
        fs::write(&lua_p, lua).unwrap();
        let st = validate::mesen_command(&mesen, &rom, &lua_p, &tmp.join("xdg_sram"), 30).output().unwrap();
        assert!(st.status.success(), "sram mesen failed");
        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&out_p).unwrap()).unwrap();
        assert_eq!(v["lvl"].as_u64().unwrap(), 1, "stage 2 not resumed: {v}");
        assert_eq!(v["sc"].as_u64().unwrap(), 10, "score not restored: {v}");
        assert_eq!(v["sf0"].as_u64().unwrap(), 32, "story_flags bit 5 not restored: {v}");
        assert_eq!(v["st"].as_u64().unwrap(), 3, "did not reach ST_WIN: {v}");
        assert_eq!(v["ptr"].as_u64().unwrap(), v["end1"].as_u64().unwrap(), "END_MIN_SC skipped/flag ending mismatch: {v}");
    }

    // 3. 32x32 shmup boss lower-half projectile hit + RULE_MAGIC_COST MP depletion in progression action-rpg.
    {
        let mut sp = spec::plan_from_idea("shmup", Some(3));
        sp.levels = 1;
        sp.cutscenes.clear();
        sp.mechanics = Some(mechanics::Mechanics { boss_phases: vec![mechanics::BossPhase { hp: 4, attack_ticks: 64 }], ..Default::default() });
        let mut lv = level::Level {
            width: 32, height: 14, grid: vec![art::MT_EMPTY; 32 * 14],
            start: (2, 7), exit: (28, 7),
            entities: vec![level::EntitySpawn { kind: level::ENT_BOSS, x: 24, y: 6 }],
            has_boss: true,
        };
        lv.set(28, 7, art::MT_EXIT);
        let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
        let rom = tmp.join("boss_box.sfc");
        fs::write(&rom, &built.rom).unwrap();
        let syms = validate::parse_dbg_symbols(&built.dbg);
        let out_p = tmp.join("boss_box.json");
        let lua_p = tmp.join("boss_box.lua");
        // Ship starts at y=112 (row 7), while boss is at y=96 (row 6) spanning [96, 128).
        // Old 16x16 hitbox missed |96 - 112| = 16 >= 12; new 32x32 hitbox hits!
        let lua = format!(r#"
local f, hp_end = 0, 99
emu.addEventCallback(function()
  local inp = {{a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false}}
  if f >= 20 and f <= 26 then inp.start = true end
  if f >= 300 and f <= 400 then inp.a = true end
  emu.setInput(inp, 0, 0)
end, emu.eventType.inputPolled)
emu.addEventCallback(function()
  f = f + 1
  if f == 420 then
    hp_end = emu.read({bhp}, emu.memType.snesWorkRam)
    local fh = io.open("{out}", "w")
    fh:write(string.format('{{"boss_hp":%d}}\n', hp_end))
    fh:close()
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#, bhp = syms["boss_hp"], out = makesnes::lua_escape(&out_p.to_string_lossy()));
        fs::write(&lua_p, lua).unwrap();
        let _ = validate::mesen_command(&mesen, &rom, &lua_p, &tmp.join("xdg_bb"), 30).output().unwrap();
        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&out_p).unwrap()).unwrap();
        assert!(v["boss_hp"].as_u64().unwrap() < 4, "lower-half boss shots did not hit: {v}");
    }

    {
        let mut sp = spec::plan_from_idea("rpg", Some(4));
        sp.levels = 1;
        sp.room_cols = Some(1);
        sp.cutscenes.clear();
        sp.dialogues.clear();
        sp.mechanics = Some(mechanics::Mechanics { progression: Some(true), ..Default::default() });
        sp.rules = Some(rules::GameRules { player_mp: Some(2), magic_cost: Some(2), ..Default::default() });
        let mut lv = level::generate_campaign_level("action-rpg", 0, 1, 2, 4, 1);
        lv.set(lv.start.0 as usize, lv.start.1 as usize, art::MT_RUNE);
        let built = build::build_rom(&sp, Some(&[lv]), None, None, None).unwrap();
        let rom = tmp.join("mp_gate.sfc");
        fs::write(&rom, &built.rom).unwrap();
        let syms = validate::parse_dbg_symbols(&built.dbg);
        let out_p = tmp.join("mp.json");
        let lua_p = tmp.join("mp.lua");
        let lua = format!(r#"
local f = 0
emu.addEventCallback(function()
  local inp = {{a=false,b=false,x=false,y=false,l=false,r=false,start=false,select=false,up=false,down=false,left=false,right=false}}
  if f >= 20 and f <= 26 then inp.start = true end
  if (f >= 40 and f <= 43) or (f >= 70 and f <= 73) then inp.a = true end
  emu.setInput(inp, 0, 0)
end, emu.eventType.inputPolled)
emu.addEventCallback(function()
  f = f + 1
  if f == 95 then
    local fh = io.open("{out}", "w")
    fh:write(string.format('{{"shots":%d,"mp":%d}}\n', emu.read({sh}, emu.memType.snesWorkRam), emu.read({mp}, emu.memType.snesWorkRam)))
    fh:close()
    emu.stop(0)
  end
end, emu.eventType.endFrame)
"#, sh = syms["shots_fired"], mp = syms["mp"], out = makesnes::lua_escape(&out_p.to_string_lossy()));
        fs::write(&lua_p, lua).unwrap();
        let _ = validate::mesen_command(&mesen, &rom, &lua_p, &tmp.join("xdg_mp"), 30).output().unwrap();
        let v: serde_json::Value = serde_json::from_str(&fs::read_to_string(&out_p).unwrap()).unwrap();
        assert_eq!((v["shots"].as_u64().unwrap(), v["mp"].as_u64().unwrap()), (1, 0), "RULE_MAGIC_COST not enforced: {v}");
    }

    // 4. Smoke-build check for RULE_WIN_THOUS early-victory + remaining ability/interaction branches.
    {
        let mut sp = spec::plan_from_idea("platformer", Some(5));
        sp.levels = 1;
        sp.cutscenes.clear();
        sp.rules = Some(rules::GameRules { win_score_thousands: Some(1), ..Default::default() });
        sp.mechanics = Some(mechanics::Mechanics {
            ability: Some(mechanics::Ability::ChargeShot),
            interaction: Some(mechanics::Interaction::DropOnKill),
            ..Default::default()
        });
        build::build_rom(&sp, None, None, None, None).unwrap();
        sp.mechanics = Some(mechanics::Mechanics { ability: Some(mechanics::Ability::WallJump), ..Default::default() });
        build::build_rom(&sp, None, None, None, None).unwrap();
        sp.mechanics = Some(mechanics::Mechanics { ability: Some(mechanics::Ability::AirDash), ..Default::default() });
        build::build_rom(&sp, None, None, None, None).unwrap();
        let mut rpg = spec::plan_from_idea("rpg", Some(6));
        rpg.levels = 1;
        rpg.rules = Some(rules::GameRules { win_score_thousands: Some(1), ..Default::default() });
        for ab in [mechanics::Ability::SpinSlash, mechanics::Ability::MagicBolt, mechanics::Ability::DashRoll] {
            rpg.mechanics = Some(mechanics::Mechanics {
                ability: Some(ab),
                interaction: Some(if ab == mechanics::Ability::SpinSlash { mechanics::Interaction::DropOnKill } else { mechanics::Interaction::HealOnPickup }),
                ..Default::default()
            });
            build::build_rom(&rpg, None, None, None, None).unwrap();
        }
        // Verify stage_overrides with explicit early_win + zeroed drop_through compiles cleanly.
        assert!(stage::resolve_stage_goal(&sp, 0) == 0);
    }

    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn native_race_seed_sweep_drives_both_mappers() {
    use makesnes::quality;
    let mut sp = spec::plan_from_idea("twilight mode7 time trial", Some(0));
    let dir = makesnes::make_private_temp_dir("ms_race_sweep").unwrap();
    // Three generated legs exercise real steering, stripe contact and rising
    // bend frequency. Paired and non-mirrored seed variants are tested.
    let report = quality::sweep(&sp, 3, 1200).unwrap();
    println!("Mode 7 sweep: {:?}", report.candidates.iter().map(|c| (&c.seed, &c.quality, c.replay_verified)).collect::<Vec<_>>());
    assert!(report.selected_seed.is_some());
    for c in &report.candidates {
        let q = c.quality.as_ref().unwrap();
        assert!(c.replay_verified && q.accepted && q.completed && q.hardware_ok, "seed {}: {q:?}", c.seed);
        assert_eq!(q.stages.len(), 3);
        assert!(q.stages.iter().all(|s| {
            let r = s.race.as_ref().unwrap();
            // Four-frame sampling skips intervening tiles at speed 8.
            // Require near-full measured distance, not impossible full coverage.
            s.unique_tiles >= 16 && r.distance_reached >= 450 && r.peak_speed == 8
                && r.boosts > 0 && r.road_samples > 0 && r.offroad_permille <= 50
        }), "{q:?}");
        assert!(c.replay.as_ref().unwrap().inputs.iter().any(|i| i.buttons.iter().any(|b| b == "left" || b == "right")));
        let m = c.metrics.as_ref().unwrap();
        assert_eq!(m.final_level, 2);
        assert_eq!(m.bg_mode, 7);
        assert!(m.hdma_seen);
    }
    sp.mapper = "hirom".into();
    sp.seed = 77;
    sp.screens = 8;
    // Exercise MCP at a different length and seed on HiROM.
    let req = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makesnes_sweep","arguments":{"spec":sp,"seeds":1,"frames":1800}}});
    let response: serde_json::Value = serde_json::from_str(&mcp::handle_message(&dir, &req.to_string()).unwrap()).unwrap();
    let payload: serde_json::Value = serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(payload["selected_seed"], 77, "{payload}");
    assert_eq!(payload["candidates"][0]["replay_verified"], true);
    assert!(payload["candidates"][0]["metrics"]["spc_heartbeat"].as_u64().unwrap() > 0);
    assert!(payload["candidates"][0]["metrics"]["spc_heartbeat_changes"].as_u64().unwrap() > 0);
    assert!(payload["candidates"][0]["quality"]["stages"].as_array().unwrap().iter().all(|s| s["race"]["boosts"].as_u64().unwrap() > 0));
    let incomplete = quality::sweep(&sp, 1, 120).unwrap();
    assert!(incomplete.selected_seed.is_none());
    assert!(!incomplete.candidates[0].replay_verified);
    assert!(!incomplete.candidates[0].quality.as_ref().unwrap().completed);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn native_run_gun_vertical_campaign() {
    use makesnes::validate::{ReplaySpec, validate_rom, run_replay};
    let mut sp: spec::GameSpec = serde_json::from_str(include_str!("../examples/iron-meridian/spec.json")).unwrap();
    let (_, levels) = makesnes::campaign::generate(&sp).unwrap();
    let ascii = levels.iter().map(|l| l.to_ascii(&sp.genre)).collect::<Vec<_>>().join("---\n");
    let authored = level::parse_ascii_levels(&ascii, &sp.genre).unwrap();
    // ASCII stores spawns in lane order rather than generator order.
    for (a,b) in authored.iter().zip(&levels) {
        assert_eq!(a.grid,b.grid);
        assert_eq!(a.entities.len(),b.entities.len());
    }
    let dir = makesnes::make_private_temp_dir("ms_iron_meridian").unwrap();
    let rp: ReplaySpec = serde_json::from_str(include_str!("../examples/iron-meridian/replay.json")).unwrap();
    for mapper in ["lorom", "hirom"] {
        sp.mapper = mapper.into();
        let built = build::build_rom(&sp, Some(&authored), None, None, None).unwrap();
        let rom = dir.join(format!("{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let rep = validate_rom(&rom, Some(&built.dbg), Some(&sp), &sp.genre, true, None, Some(&rp), None).unwrap();
        assert!(rep.passed, "run-and-gun: {:?}", rep.checks.iter().map(|c| (&c.name,&c.status,&c.detail)).collect::<Vec<_>>());
        let replay = rep.checks.iter().find(|c| c.name == "emu_replay").unwrap();
        let m = replay.replay_metrics.as_ref().unwrap();
        assert_eq!(m.reached_state, 3, "{m:?}");
        assert_eq!(m.final_level, 1);
        assert!(m.stage_updates[..2].iter().all(|&n| n > 200));
        assert!(replay.samples.iter().any(|s| s.vertical_row_uploads > 32 && s.cam_x > 512));
        assert!(replay.samples.iter().any(|s| s.run_gun_kills > 0 && s.score >= 25 && s.shots_fired > 0));
        assert!(replay.samples.iter().any(|s| s.level == 1 && s.stage_visual == 1));
        // A two-frame sample advances four pixels: compare the whole exit row
        // against the actual ROM metatile, not one arbitrarily aligned pixel.
        let symbols = makesnes::validate::parse_dbg_symbols(&built.dbg);
        let off = makesnes::validate::cpu_to_file_offset(symbols["MT_TILES"], mapper)
            + usize::from(makesnes::art::MT_EXIT) * 8;
        let expected = u16::from_le_bytes([built.rom[off], built.rom[off+1]]);
        assert_ne!(expected, 0);
        assert!(replay.samples.iter().any(|s| (16..32).contains(&s.vertical_camera)
            && s.vertical_ring_tile == expected), "exit PPU row did not match ROM tile {expected:#06x}");
        if mapper == "lorom" {
            let mut idle = rp.clone();
            idle.frames = 250;
            idle.inputs.truncate(1);
            idle.assertions.clear();
            let (metrics,samples,_) = run_replay(&rom, Some(&built.dbg), &idle, None).unwrap();
            assert_eq!(metrics.reached_state, 1);
            assert!(samples.iter().all(|s| s.cam_x == 0));
            assert!(samples.iter().any(|s| s.enemy_projectiles > 0));
            assert!(samples.iter().any(|s| s.state == 1 && s.hp < 5));
            makesnes::preview::capture_preview(&rom, &dir.join("iron.png"), "png", &sp.genre, None, 1).unwrap();
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn run_gun_authoring_rejects_unplayable_maps() {
    use makesnes::{art, run_gun};
    let mut sp = spec::plan_from_idea("top-down shooter", Some(0));
    assert!(sp.validate().is_ok());
    sp.levels = 9;
    assert!(sp.validate().is_err());
    sp.levels = 2;
    sp.stage_overrides.push(makesnes::stage::StageOverride { stage: 1, enemy_hp: Some(2), ..Default::default() });
    assert!(sp.validate().is_ok());
    sp.stage_overrides[0].pickup_goal = Some(9);
    assert!(sp.validate().is_err());
    sp.stage_overrides.clear();
    for screens in [2,4,8] {
        for seed in 0..5 {
            let map = run_gun::generate(0, screens, seed);
            let compiled = run_gun::compile_map(&map).unwrap();
            assert_eq!(compiled.len(), map.width * 16);
            assert_eq!(compiled[16+8], art::MT_EXIT);
            assert_eq!(compiled[0], art::MT_GROUND_TOP);
            let parsed = level::parse_ascii_levels(&map.to_ascii(&sp.genre), &sp.genre).unwrap();
            assert_eq!(parsed[0].grid, map.grid);
            assert!(level::lint_levels(&[map], &sp.genre).is_empty());
        }
    }
    let interceptors = run_gun::generate(3, 8, 0);
    assert!(interceptors.entities.iter().any(|e| e.kind == level::ENT_FLYER));
    let authored = level::parse_ascii_levels(&interceptors.to_ascii(&sp.genre), &sp.genre).unwrap();
    assert!(run_gun::compile_map(&authored[0]).is_ok());
    let original = run_gun::generate(0, 2, 0);
    let mut bad = original.clone();
    bad.start.0 = 20;
    assert!(run_gun::compile_map(&bad).is_err());
    bad = original.clone();
    bad.set(4, 4, art::MT_SPIKE);
    assert!(run_gun::compile_map(&bad).is_err());
    bad = original.clone();
    for y in 0..14 { bad.set(15,y,art::MT_BRICK); }
    assert!(run_gun::compile_map(&bad).is_err());
    assert!(!level::lint_levels(&[bad.clone()], &sp.genre).is_empty());
    assert!(build::build_rom(&sp, Some(&[bad]), None, None, None).is_err());
    let too_many = vec![original; 9];
    assert!(build::build_rom(&sp, Some(&too_many), None, None, None).is_err());
}

#[test]
fn native_run_gun_coop_weapons() {
    use makesnes::validate::{ReplayInput, ReplaySpec, run_replay};
    let mut sp: spec::GameSpec = serde_json::from_str(include_str!("../examples/iron-meridian/spec.json")).unwrap();
    sp.levels = 1;
    sp.screens = 2;
    sp.level_themes.clear();
    sp.rules.as_mut().unwrap().player_hp = Some(8);
    let tmp = makesnes::make_private_temp_dir("ms_iron_coop").unwrap();
    for mapper in ["lorom", "hirom"] {
        sp.mapper = mapper.into();
        let built = build::build_rom(&sp, None, None, None, None).unwrap();
        let rom = tmp.join(format!("{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let input = |start,end,buttons: &[&str]| ReplayInput { start,end,buttons: buttons.iter().map(|b| (*b).into()).collect() };
        let replay = ReplaySpec { frames: 600, sample_every: 2, assertions: vec![],
            inputs: vec![input(35,85,&["up","a"]), input(90,93,&["y"]), input(100,145,&["a"]),
                input(150,153,&["y"]),input(156,580,&["up","a"])],
            inputs_p2: vec![input(22,26,&["start"]), input(45,53,&["right","a"]),input(58,66,&["left","a"]),
                input(90,93,&["y"]),input(100,145,&["up","a"]),input(150,153,&["y"]),
                input(156,580,&["up","a"])],
        };
        let (m,samples,_) = run_replay(&rom, Some(&built.dbg), &replay, None).unwrap();
        assert!(m.reached_state == 3 && m.lag_total == 0, "{mapper}: {m:?}");
        assert!(m.max_scanline_sprites <= 32 && m.max_scanline_tiles <= 34);
        assert!(m.max_rendered_logic_cycles <= makesnes::validate::MAX_NTSC_LOGIC_CYCLES, "{mapper}: {m:?}");
        assert!(m.max_nmi_cycles + makesnes::validate::NMI_EDGE_ALLOWANCE <= makesnes::validate::MAX_NTSC_NMI_CYCLES);
        assert!(m.spc_heartbeat_changes > 0 && m.spc_kon_count > 0);
        assert!(samples.iter().any(|s| s.coop == 1 && s.p2_x > 148 && s.px == 128));
        assert!(samples.iter().any(|s| s.coop == 1 && s.p1_projectiles > 0 && s.p2_projectiles > 0));
        assert!(samples.iter().any(|s| s.p1_weapon_mask == 7 && s.p2_weapon_mask == 7));
        assert!(samples.iter().any(|s| s.p1_projectiles == 2 || s.p2_projectiles == 2));
        assert!(samples.iter().any(|s| s.p1_shots > 0 && s.p2_shots > 0));
        assert!(samples.iter().any(|s| s.p2_hp > 0 && s.p2_lives > 0));
    }
    fs::remove_dir_all(tmp).unwrap();
}

#[test]
fn run_gun_authored_campaign_and_native_core_guardian_gate() {
    use makesnes::{art, run_gun, validate::{ReplayInput, ReplaySpec, run_replay, run_run_gun_autoplay}};
    let campaign: spec::GameSpec = serde_json::from_str(include_str!("../games/iron_meridian/spec.json")).unwrap();
    let mut invalid = campaign.clone();
    invalid.stage_overrides[0].name = Some("Bad\nName".into());
    assert!(invalid.validate().is_err());
    let maps = level::parse_ascii_levels(include_str!("../games/iron_meridian/levels.txt"), &campaign.genre).unwrap();
    assert_eq!(maps.len(),8);
    for (i,m) in maps.iter().enumerate() {
        let goal = makesnes::stage::resolve_stage_goal(&campaign,i);
        assert!(goal >= 2);
        run_gun::compile_map_with_goal(m,goal).unwrap();
    }
    assert_eq!(maps.iter().filter(|m| m.has_boss).count(),3);
    let built = build::build_rom(&campaign, Some(&maps), None,None,None).unwrap();
    assert_eq!(built.rom.len(),262144);

    // A deliberately small real cartridge proves the gate and guardian:
    // trying to rush past a side core cannot scroll it entirely offscreen.
    let mut sp = spec::plan_from_idea("Iron Meridian run-and-gun", Some(5));
    sp.levels=1;
    sp.screens=2;
    sp.rules.as_mut().unwrap().player_hp=Some(8);
    sp.stage_overrides=vec![makesnes::stage::StageOverride {stage:1,pickup_goal:Some(2), ..Default::default()}];
    let (_,generated)=makesnes::campaign::generate(&sp).unwrap();
    assert_eq!(generated[0].grid.iter().filter(|&&t| t==art::MT_ITEM).count(),2);
    let mut m=run_gun::generate(0,2,5);
    m.grid.fill(art::MT_EMPTY);
    m.set(30,7,art::MT_EXIT);
    m.set(8,10,art::MT_ITEM);
    m.set(20,7,art::MT_ITEM);
    m.entities=vec![level::EntitySpawn{kind:level::ENT_BOSS,x:26,y:7}];
    m.has_boss=true;
    assert!(run_gun::compile_map_with_goal(&m,1).is_err());
    let mut blocked=m.clone();
    for x in 0..32 {blocked.set(x,9,art::MT_BRICK);}
    assert!(run_gun::compile_map_with_goal(&blocked,2).is_err());
    assert!(run_gun::add_generated_cores(&mut blocked,9).is_err());
    let mut crowded=m.clone();
    for x in 3..30 {crowded.set(x,7,art::MT_BRICK);}
    assert!(run_gun::add_generated_cores(&mut crowded,8).is_err());
    let b=build::build_rom(&sp,Some(&[m]),None,None,None).unwrap();
    let dir=makesnes::make_private_temp_dir("ms_iron_objective").unwrap();
    let rom=dir.join("gate.sfc");
    fs::write(&rom,&b.rom).unwrap();
    let rush=ReplaySpec {frames:260, sample_every:2, assertions:vec![], inputs_p2:vec![],inputs:vec![
        ReplayInput{start:22,end:26,buttons:vec!["start".into()]},
        ReplayInput{start:35,end:250,buttons:vec!["up".into(),"a".into()]},
    ]};
    let (mr,sr,_)=run_replay(&rom,Some(&b.dbg),&rush,None).unwrap();
    assert_eq!(mr.reached_state,1);
    assert!(sr.iter().any(|s| s.run_gun_gate_wait==1 && s.stage_items<2));
    let pilot=run_run_gun_autoplay(&rom,&b.dbg,1200).unwrap();
    assert_eq!(pilot.metrics.reached_state,3,"{:?}",pilot.metrics);
    assert!(pilot.samples.iter().any(|s| s.stage_items==2 && s.tile_patches_applied==2 && s.patch_vram_tile==0));
    assert!(pilot.samples.iter().any(|s| s.boss_phase_mask==3 && s.boss_hp>0));
    assert_eq!(pilot.metrics.boss_phase_mask,3);
    assert!(pilot.metrics.boss_shots>0);
    assert_eq!(pilot.metrics.lag_total,0);
    assert!(pilot.metrics.max_scanline_tiles<=34);
    assert!(pilot.metrics.max_rendered_logic_cycles<=makesnes::validate::MAX_NTSC_LOGIC_CYCLES);
    let (repeated,samples,_)=run_replay(&rom,Some(&b.dbg),&pilot.replay,None).unwrap();
    assert_eq!(repeated,pilot.metrics);
    // Before the ROM initializes WRAM, emulator power-on bytes are undefined.
    // Compare every initialized gameplay sample, not pre-boot projectile slots.
    assert!(samples.iter().filter(|s| s.state != 0).eq(pilot.samples.iter().filter(|s| s.state != 0)));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn iron_full_campaign_record_and_replay() {
    use makesnes::validate::{self, ReplaySpec};
    let mut spec: spec::GameSpec = serde_json::from_str(include_str!("../games/iron_meridian/spec.json")).unwrap();
    let maps = level::parse_ascii_levels(include_str!("../games/iron_meridian/levels.txt"), &spec.genre).unwrap();
    let dir = makesnes::make_private_temp_dir("ms_iron_campaign").unwrap();
    let lorom = build::build_rom(&spec, Some(&maps), None, None, None).unwrap();
    let lo_path = dir.join("iron-lo.sfc");
    fs::write(&lo_path, &lorom.rom).unwrap();
    spec.mapper = "hirom".into();
    let hirom = build::build_rom(&spec, Some(&maps), None, None, None).unwrap();
    let hi_path = dir.join("iron-hi.sfc");
    fs::write(&hi_path, &hirom.rom).unwrap();

    // Exercise the live read-only two-controller recording API separately.
    // Goldens below are the independent, input-only verification path.
    let probe = validate::run_run_gun_autoplay_coop(&lo_path, &lorom.dbg, 150).unwrap();
    assert!(!probe.replay.inputs.is_empty() && !probe.replay.inputs_p2.is_empty());
    assert!(probe.samples.iter().any(|s| s.coop == 1 && s.p2_lives > 0));
    for (label, json, coop) in [
        ("solo", include_str!("../games/iron_meridian/campaign.json"), false),
        ("co-op", include_str!("../games/iron_meridian/coop.json"), true),
    ] {
        let replay: ReplaySpec = serde_json::from_str(json).unwrap();
        let mut baseline = None;
        for (rom, dbg) in [(&lo_path, &lorom.dbg), (&hi_path, &hirom.dbg)] {
            let (metrics, samples, checks) = validate::run_replay(rom, Some(dbg), &replay, None).unwrap();
            assert!(checks.iter().all(|c| c.passed), "{label}: {checks:?}");
            assert_eq!(metrics.reached_state, 3, "{label}: {metrics:?}");
            assert_eq!(metrics.final_level, 7);
            assert!(metrics.stage_updates[..8].iter().all(|&n| n >= 100));
            assert_eq!(metrics.lag_total, 0);
            assert!(metrics.max_scanline_sprites <= 32 && metrics.max_scanline_tiles <= 34);
            assert!(metrics.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
            assert!(metrics.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
            assert!(metrics.spc_heartbeat_changes > 100 && metrics.spc_kon_count > 0);
            for stage in [3, 6, 7] {
                assert!(samples.iter().any(|s| s.level == stage && s.boss_phase_mask == 3));
            }
            if coop {
                assert!(!replay.inputs_p2.is_empty());
                assert!(samples.iter().any(|s| s.coop == 1 && s.p2_shots > 0 && s.p2_lives > 0));
                assert!(samples.iter().any(|s| s.coop == 1 && s.p1_projectiles > 0 && s.p2_projectiles > 0));
            } else {
                assert!(replay.inputs_p2.is_empty());
            }
            let evidence = (metrics.final_score, metrics.stage_updates);
            if let Some(ref first) = baseline {
                assert_eq!(first, &evidence, "{label}: mapper replay drift");
            } else {
                baseline = Some(evidence);
            }
        }
    }
    // A separate, read-only Veteran pilot selects the native mode and records
    // a complete run. The opposite mapper must win using only that timeline.
    let hard = validate::run_run_gun_autoplay_veteran(&lo_path, &lorom.dbg, validate::MAX_REPLAY_FRAMES).unwrap();
    assert_eq!(hard.metrics.reached_state, 3, "Veteran pilot: {:?}", hard.metrics);
    assert_eq!(hard.metrics.final_level, 7);
    assert!(hard.samples.iter().any(|s| s.state == 1 && s.run_gun_veteran == 1 && s.lives == 4));
    assert!(hard.replay.inputs.iter().any(|i| i.buttons.iter().any(|b| b == "select")));
    let (repeat, samples, _) = validate::run_replay(&hi_path, Some(&hirom.dbg), &hard.replay, None).unwrap();
    for metrics in [&hard.metrics, &repeat] {
        assert_eq!(metrics.reached_state, 3, "Veteran: {metrics:?}");
        assert_eq!(metrics.final_level, 7);
        assert_eq!(metrics.lag_total, 0);
        assert!(metrics.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(metrics.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
        assert!(metrics.max_scanline_sprites <= 32 && metrics.max_scanline_tiles <= 34);
        assert!(metrics.spc_heartbeat_changes > 100 && metrics.spc_kon_count > 0);
    }
    assert!(samples.iter().filter(|s| s.state == 1).all(|s| s.run_gun_veteran == 1));
    assert_eq!(hard.metrics.stage_updates, repeat.stage_updates);
    assert_eq!(hard.metrics.final_score, repeat.final_score);
    println!("Veteran native campaign: {} frames, score {}, stage updates {:?}", hard.metrics.frames_run, hard.metrics.final_score, hard.metrics.stage_updates);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn run_gun_veteran_and_independent_strafe() {
    use makesnes::validate::{self, ReplayInput, ReplaySpec};
    let mut sp: spec::GameSpec = serde_json::from_str(include_str!("../examples/iron-meridian/spec.json")).unwrap();
    sp.levels = 1;
    sp.screens = 2;
    sp.level_themes.clear();
    sp.rules.as_mut().unwrap().lives = Some(5);
    sp.rules.as_mut().unwrap().player_hp = Some(8);
    let mut map = makesnes::run_gun::generate(0, 2, 7);
    map.grid.fill(makesnes::art::MT_EMPTY);
    map.set(30, 7, makesnes::art::MT_EXIT);
    map.entities = vec![level::EntitySpawn { kind: level::ENT_WALKER, x: 9, y: 5 },
        level::EntitySpawn { kind: level::ENT_TURRET, x: 10, y: 10 }];
    let dir = makesnes::make_private_temp_dir("ms_iron_veteran").unwrap();
    let input = |start, end, buttons: &[&str]| ReplayInput {
        start, end, buttons: buttons.iter().map(|b| (*b).into()).collect(),
    };
    for mapper in ["lorom", "hirom"] {
        sp.mapper = mapper.into();
        let built = build::build_rom(&sp, Some(std::slice::from_ref(&map)), None, None, None).unwrap();
        let rom = dir.join(format!("{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let base = ReplaySpec { frames: 180, sample_every: 1, assertions: vec![],
            inputs: vec![input(42, 60, &["left", "l", "a"]), input(85, 93, &["right"]), input(95, 115, &["down", "r", "a"])],
            inputs_p2: vec![input(30, 34, &["start"]), input(45, 57, &["right", "r", "a"]), input(63, 70, &["left"]), input(80, 100, &["down", "l", "a"])],
        };
        let (normal, ns, _) = validate::run_replay(&rom, Some(&built.dbg), &base, None).unwrap();
        let mut hard = base.clone();
        if mapper == "lorom" { hard.inputs.insert(0, input(22, 25, &["select"])); }
        else { hard.inputs_p2.insert(0, input(22, 25, &["select"])); }
        let (veteran, vs, _) = validate::run_replay(&rom, Some(&built.dbg), &hard, None).unwrap();
        let initial = |samples: &[validate::ReplaySample]| samples.iter().find(|s| s.state == 1 && s.coop == 1 && (38..=41).contains(&s.frame) && s.first_enemy_kind != 0 && s.hp > 0 && s.p2_hp > 0).unwrap().clone();
        let n = initial(&ns);
        let v = initial(&vs);
        assert_eq!((n.run_gun_veteran, n.hp, n.lives, n.p2_hp, n.p2_lives), (0, 8, 5, 8, 5));
        assert_eq!((v.run_gun_veteran, v.hp, v.lives, v.p2_hp, v.p2_lives), (1, 6, 4, 6, 4));
        assert_eq!(v.first_enemy_hp, n.first_enemy_hp + 1);
        assert!(ns.iter().filter(|s| s.state == 1).all(|s| s.first_enemy_y == n.first_enemy_y));
        assert!(vs.iter().any(|s| s.state == 1 && s.first_enemy_y != v.first_enemy_y), "{mapper}: Veteran pursuer did not move vertically");
        for (metrics, samples) in [(normal, ns), (veteran, vs)] {
            assert!(samples.iter().any(|s| (49..=58).contains(&s.frame) && s.px < 128 && s.p2_x > 144
                && (s.p1_aim_x, s.p1_aim_y, s.p2_aim_x, s.p2_aim_y) == (0,255,0,255)));
            assert!(samples.iter().any(|s| (100..=110).contains(&s.frame)
                && (s.p1_aim_x, s.p1_aim_y, s.p2_aim_x, s.p2_aim_y) == (1,0,255,0)));
            assert!(samples.iter().any(|s| s.p1_projectiles > 0 && s.p2_projectiles > 0));
            assert_eq!(metrics.lag_total, 0, "{mapper}: {metrics:?}");
            assert!(metrics.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
            assert!(metrics.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
            assert!(metrics.max_scanline_sprites <= 32 && metrics.max_scanline_tiles <= 34);
            assert!(metrics.spc_heartbeat_changes > 0 && metrics.spc_kon_count > 0);
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn run_gun_p28_flux_unlock_and_native_damage() {
    use makesnes::{art, level::EntitySpawn, stage::StageOverride, validate::{self, ReplayInput, ReplaySpec}};
    let mut sp: spec::GameSpec = serde_json::from_str(include_str!("../examples/iron-meridian/spec.json")).unwrap();
    sp.levels = 1;
    sp.screens = 2;
    sp.level_themes.clear();
    sp.rules.as_mut().unwrap().player_hp = Some(8);
    sp.stage_overrides = vec![StageOverride { stage: 1, enemy_hp: Some(8), pickup_goal: Some(1), ..Default::default() }];
    let mut map = makesnes::run_gun::generate(0, 2, 7);
    map.grid.fill(art::MT_EMPTY);
    map.set(3, 7, art::MT_ITEM);
    map.set(30, 7, art::MT_EXIT);
    map.entities = vec![EntitySpawn { kind: level::ENT_TURRET, x: 10, y: 7 }];
    let dir = makesnes::make_private_temp_dir("ms_iron_flux").unwrap();
    let input = |start, end, buttons: &[&str]| ReplayInput {
        start, end, buttons: buttons.iter().map(|b| (*b).into()).collect(),
    };
    for mapper in ["lorom", "hirom"] {
        sp.mapper = mapper.into();
        let built = build::build_rom(&sp, Some(std::slice::from_ref(&map)), None, None, None).unwrap();
        let rom = dir.join(format!("{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let cycle = || vec![input(36,38,&["y"]),input(44,46,&["y"]),input(52,54,&["y"])];
        let unlock_cycle = || vec![input(82,84,&["y"]),input(90,92,&["y"]),input(98,100,&["y"])];
        let mut p1 = cycle();
        p1.push(input(61,70,&["up"]));
        p1.extend(unlock_cycle());
        p1.push(input(110,112,&["a"]));
        let mut p2 = vec![input(22,26,&["start"])];
        p2.extend(cycle());
        p2.extend(unlock_cycle());
        p2.extend([input(151,158,&["left"]),input(164,165,&["up"]),input(170,172,&["a"])]);
        let replay = ReplaySpec { frames: 245, sample_every: 1, assertions: vec![], inputs: p1, inputs_p2: p2 };
        let (metrics, samples, _) = validate::run_replay(&rom, Some(&built.dbg), &replay, None).unwrap();
        assert!(samples.iter().any(|s| (56..=60).contains(&s.frame) && s.run_gun_flux == 0
            && s.p1_weapon == 0 && s.p2_weapon == 0), "{mapper}: locked cycle must wrap from Lance to Pulse");
        assert!(samples.iter().any(|s| (73..=80).contains(&s.frame) && s.stage_items == 1 && s.run_gun_flux == 1),
            "{mapper}: one player's real pickup must unlock the team's Flux");
        assert!(samples.iter().any(|s| (103..=109).contains(&s.frame) && s.p1_weapon == 3 && s.p2_weapon == 3));
        assert!(samples.iter().any(|s| s.p1_weapon_mask == 8 && s.p1_projectiles > 0));
        assert!(samples.iter().any(|s| s.p2_weapon_mask == 8 && s.p2_projectiles > 0));
        assert!(samples.iter().any(|s| s.first_enemy_hp == 5), "{mapper}: first Flux hit must reduce 8 HP to 5");
        assert!(samples.iter().any(|s| s.first_enemy_hp == 2), "{mapper}: second port must also deal three damage");
        assert_eq!(metrics.lag_total, 0, "{mapper}: {metrics:?}");
        assert!(metrics.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(metrics.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
        assert!(metrics.max_scanline_sprites <= 32 && metrics.max_scanline_tiles <= 34);
        assert!(metrics.spc_heartbeat_changes > 0 && metrics.spc_kon_count > 0);
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn run_gun_p28_mobile_sentry_veteran() {
    use makesnes::{art, level::EntitySpawn, validate::{self, ReplayInput, ReplaySpec}};
    let mut sp: spec::GameSpec = serde_json::from_str(include_str!("../examples/iron-meridian/spec.json")).unwrap();
    sp.levels = 1;
    sp.screens = 2;
    sp.level_themes.clear();
    let mut map = makesnes::run_gun::generate(0, 2, 0);
    map.grid.fill(art::MT_EMPTY);
    map.set(30, 7, art::MT_EXIT);
    map.entities = vec![EntitySpawn { kind: level::ENT_FLYER, x: 9, y: 4 }];
    let dir = makesnes::make_private_temp_dir("ms_iron_interceptor").unwrap();
    let input = |start, end, buttons: &[&str]| ReplayInput {
        start, end, buttons: buttons.iter().map(|b| (*b).into()).collect(),
    };
    for mapper in ["lorom", "hirom"] {
        sp.mapper = mapper.into();
        let built = build::build_rom(&sp, Some(std::slice::from_ref(&map)), None, None, None).unwrap();
        let rom = dir.join(format!("{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        let base = ReplaySpec { frames: 150, sample_every: 1, assertions: vec![], inputs: vec![],
            inputs_p2: vec![input(30, 34, &["start"])] };
        let (standard, ns, _) = validate::run_replay(&rom, Some(&built.dbg), &base, None).unwrap();
        let mut hard = base;
        hard.inputs.push(input(22, 25, &["select"]));
        let (veteran, vs, _) = validate::run_replay(&rom, Some(&built.dbg), &hard, None).unwrap();
        let initial = ns.iter().find(|s| s.state == 1 && s.first_enemy_kind == level::ENT_FLYER).unwrap().first_enemy_x;
        assert!(ns.iter().filter(|s| s.state == 1 && s.first_enemy_kind == level::ENT_FLYER).all(|s| s.first_enemy_x == initial));
        assert!(vs.iter().any(|s| s.state == 1 && s.first_enemy_kind == level::ENT_FLYER && s.first_enemy_x >= initial + 16),
            "{mapper}: Veteran interceptor must advance by at least one metatile");
        for (metrics, samples) in [(standard, ns), (veteran, vs)] {
            assert!(samples.iter().any(|s| s.state == 1 && s.coop == 1 && s.enemy_projectiles > 0));
            assert_eq!(metrics.lag_total, 0);
            assert!(metrics.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
            assert!(metrics.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
            assert!(metrics.max_scanline_sprites <= 32 && metrics.max_scanline_tiles <= 34);
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn run_gun_p28_extended_native_stage() {
    use makesnes::{campaign, run_gun, stage::StageOverride, validate};
    let mut sp = spec::plan_from_idea("original relay run-and-gun", Some(28));
    sp.levels = 1;
    sp.screens = 12;
    sp.rules.as_mut().unwrap().player_hp = Some(8);
    sp.rules.as_mut().unwrap().lives = Some(5);
    sp.rules.as_mut().unwrap().speed_preset = Some("fast".into());
    sp.stage_overrides = vec![StageOverride { stage: 1, pickup_goal: Some(3), enemy_hp: Some(2), ..Default::default() }];
    assert!(sp.validate().is_ok());
    let mut too_wide = sp.clone();
    too_wide.screens = 13;
    assert!(too_wide.validate().is_err());
    let mut platformer = spec::plan_from_idea("original platformer", Some(1));
    platformer.screens = 12;
    assert!(platformer.validate().is_err());

    let (effective, maps) = campaign::generate(&sp).unwrap();
    let map = &maps[0];
    assert_eq!(map.width, 192);
    assert_eq!(map.entities.len(), 12);
    assert!(map.entities.iter().any(|e| e.x >= 160));
    assert_eq!(run_gun::compile_map_with_goal(map, 3).unwrap().len(), 3072);
    let ascii = map.to_ascii("run-and-gun");
    assert_eq!(level::parse_ascii_levels(&ascii, "run-and-gun").unwrap()[0].width, 192);
    assert!(level::parse_ascii_levels(&ascii, "platformer").is_err());
    let json = map.to_json_value().to_string();
    let imported = level::parse_json_levels(&json).unwrap();
    assert_eq!(&imported[0], map);
    platformer.levels = 1;
    platformer.screens = 8;
    assert!(build::build_rom(&platformer, Some(&imported), None, None, None).is_err());
    let dir = makesnes::make_private_temp_dir("ms_iron_long").unwrap();
    let req = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makesnes_level","arguments":{"genre":"run-and-gun","screens":12,"levels":9,"seed":28}}});
    let response: serde_json::Value = serde_json::from_str(&makesnes::mcp::handle_message(&dir, &req.to_string()).unwrap()).unwrap();
    let result: serde_json::Value = serde_json::from_str(response["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    let generated = level::parse_ascii_levels(result["ascii"].as_str().unwrap(), "run-and-gun").unwrap();
    assert_eq!(generated.len(), 8);
    assert!(generated.iter().all(|l| l.width == 192));
    let cli = bin().args(["level","--genre","run-and-gun","--levels","9","--screens","12"]).output().unwrap();
    assert!(cli.status.success());
    assert_eq!(level::parse_ascii_levels(&String::from_utf8(cli.stdout).unwrap(), "run-and-gun").unwrap().len(), 8);

    // Eight 3 KiB world maps and their entity/rule tables must fit even LoROM.
    let mut full = sp.clone();
    full.levels = 8;
    assert!(build::build_rom(&full, None, None, None, None).is_ok());
    let lo = build::build_rom(&effective, Some(&maps), None, None, None).unwrap();
    let lo_path = dir.join("long-lo.sfc");
    fs::write(&lo_path, &lo.rom).unwrap();
    let mut hi_spec = effective.clone();
    hi_spec.mapper = "hirom".into();
    let hi = build::build_rom(&hi_spec, Some(&maps), None, None, None).unwrap();
    let hi_path = dir.join("long-hi.sfc");
    fs::write(&hi_path, &hi.rom).unwrap();

    let native = validate::run_run_gun_autoplay(&lo_path, &lo.dbg, 3500).unwrap();
    let (independent, samples, _) = validate::run_replay(&hi_path, Some(&hi.dbg), &native.replay, None).unwrap();
    for (m, s) in [(&native.metrics, &native.samples), (&independent, &samples)] {
        assert_eq!(m.reached_state, 3, "long route did not finish: {m:?}");
        assert!(m.stage_updates[0] >= 900, "long route must require actual northbound movement");
        assert!(s.iter().any(|s| s.state == 1 && s.vertical_camera >= 2048));
        assert!(s.iter().any(|s| s.state == 1 && s.vertical_camera < 16 && s.stage_items == 3));
        assert_eq!(m.lag_total, 0);
        assert!(m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
        assert!(m.max_scanline_sprites <= 32 && m.max_scanline_tiles <= 34);
        assert!(m.spc_heartbeat_changes > 0 && m.spc_kon_count > 0);
    }
    assert_eq!(native.metrics.stage_updates, independent.stage_updates);
    assert_eq!(native.metrics.final_score, independent.final_score);
    println!("Extended native 192-row route: {} updates; score {}", native.metrics.stage_updates[0], native.metrics.final_score);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn run_gun_p28_veteran_coop_full_campaign() {
    use makesnes::validate;
    let mut spec: spec::GameSpec = serde_json::from_str(include_str!("../games/iron_meridian/spec.json")).unwrap();
    let maps = level::parse_ascii_levels(include_str!("../games/iron_meridian/levels.txt"), &spec.genre).unwrap();
    let dir = makesnes::make_private_temp_dir("ms_iron_hard_coop").unwrap();
    let lo = build::build_rom(&spec, Some(&maps), None, None, None).unwrap();
    let lo_path = dir.join("coop-lo.sfc");
    fs::write(&lo_path, &lo.rom).unwrap();
    spec.mapper = "hirom".into();
    let hi = build::build_rom(&spec, Some(&maps), None, None, None).unwrap();
    let hi_path = dir.join("coop-hi.sfc");
    fs::write(&hi_path, &hi.rom).unwrap();
    let recorded = validate::run_run_gun_autoplay_veteran_coop(&lo_path, &lo.dbg, validate::MAX_REPLAY_FRAMES).unwrap();
    assert_eq!(recorded.metrics.reached_state, 3, "Veteran co-op pilot: {:?}, last {:?}", recorded.metrics, recorded.samples.last());
    assert!(!recorded.replay.inputs.is_empty() && !recorded.replay.inputs_p2.is_empty());
    assert!(recorded.replay.inputs.iter().any(|i| i.buttons.iter().any(|b| b == "select")));
    assert!(recorded.replay.inputs_p2.iter().any(|i| i.buttons.iter().any(|b| b == "start")));
    let (independent, samples, _) = validate::run_replay(&hi_path, Some(&hi.dbg), &recorded.replay, None).unwrap();
    for (m, s) in [(&recorded.metrics, &recorded.samples), (&independent, &samples)] {
        assert_eq!(m.reached_state, 3, "Veteran co-op: {m:?}");
        assert_eq!(m.final_level, 7);
        assert!(s.iter().filter(|s| s.state == 1).all(|s| s.run_gun_veteran == 1 && s.coop == 1));
        assert!(s.iter().filter(|s| s.state == 1 && s.lives > 0 && s.p2_lives > 0).count() >= 100);
        assert!(s.iter().any(|s| s.state == 1 && s.p1_projectiles > 0 && s.p2_projectiles > 0));
        assert!(m.stage_updates[..8].iter().all(|&n| n > 100));
        assert_eq!(m.lag_total, 0);
        assert!(m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
        assert!(m.max_scanline_sprites <= 32 && m.max_scanline_tiles <= 34);
        assert!(m.spc_heartbeat_changes > 100 && m.spc_kon_count > 0);
    }
    assert_eq!(recorded.metrics.stage_updates, independent.stage_updates);
    assert_eq!(recorded.metrics.final_score, independent.final_score);
    println!("Veteran co-op native campaign: {} frames, score {}, stage updates {:?}", recorded.metrics.frames_run, recorded.metrics.final_score, recorded.metrics.stage_updates);
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn iron_p29_expedition_record_and_replay() {
    use makesnes::validate::{self, ReplayAssertion, ReplaySpec, RecordedRun};
    let mut sp: spec::GameSpec = serde_json::from_str(include_str!("../games/iron_meridian/spec.json")).unwrap();
    let maps = level::parse_ascii_levels(include_str!("../games/iron_meridian/levels.txt"), &sp.genre).unwrap();
    assert_eq!(maps.iter().map(|m| m.width).collect::<Vec<_>>(), [96,112,128,144,144,160,176,192]);
    assert_eq!(maps.iter().filter(|m| m.has_boss).count(), 3);
    let goals: Vec<_> = (0..8).map(|i| makesnes::stage::resolve_stage_goal(&sp,i)).collect();
    assert_eq!(goals, [3,4,4,4,5,5,5,6]);
    assert!(level::lint_levels_with_goals(&maps, &sp.genre, &goals).is_empty());
    let dir = makesnes::make_private_temp_dir("ms_iron_expedition").unwrap();
    let lo = build::build_rom(&sp, Some(&maps), None, None, None).unwrap();
    let lo_path = dir.join("expedition-lo.sfc");
    fs::write(&lo_path, &lo.rom).unwrap();
    sp.mapper = "hirom".into();
    let hi = build::build_rom(&sp, Some(&maps), None, None, None).unwrap();
    let hi_path = dir.join("expedition-hi.sfc");
    fs::write(&hi_path, &hi.rom).unwrap();
    type Pilot = fn(&Path, &str, u32) -> Result<RecordedRun, String>;
    type Mode = (&'static str, bool, bool, Pilot, &'static str);
    let modes: [Mode; 4] = [
        ("standard-solo", false, false, validate::run_run_gun_autoplay, include_str!("../games/iron_meridian/campaign.json")),
        ("standard-coop", false, true, validate::run_run_gun_autoplay_coop, include_str!("../games/iron_meridian/coop.json")),
        ("veteran-solo", true, false, validate::run_run_gun_autoplay_veteran, include_str!("../games/iron_meridian/veteran.json")),
        ("veteran-coop", true, true, validate::run_run_gun_autoplay_veteran_coop, include_str!("../games/iron_meridian/veteran_coop.json")),
    ];
    let export = std::env::var_os("IRON_EXPORT_REPLAYS").is_some();
    for (label, veteran, coop, pilot, golden) in modes {
        let mut run = if export {
            pilot(&lo_path, &lo.dbg, validate::MAX_REPLAY_FRAMES).unwrap()
        } else {
            let replay: ReplaySpec = serde_json::from_str(golden).unwrap();
            let (metrics, samples, assertions) = validate::run_replay(&lo_path, Some(&lo.dbg), &replay, None).unwrap();
            assert!(assertions.iter().all(|a| a.passed), "{label}: {assertions:?}");
            RecordedRun { metrics, samples, assertions, replay }
        };
        assert_eq!(run.metrics.reached_state, 3, "{label}: {:?}, last {:?}", run.metrics, run.samples.last());
        if export {
            let eq = |metric: &str, value| ReplayAssertion { metric: metric.into(), min: None, max: None, eq: Some(value) };
            let min = |metric: &str, value| ReplayAssertion { metric: metric.into(), min: Some(value), max: None, eq: None };
            let max = |metric: &str, value| ReplayAssertion { metric: metric.into(), min: None, max: Some(value), eq: None };
            let mut assertions = vec![
                eq("reached_state", 3), eq("final_level", 7), eq("lag_total", 0),
                eq("final_score", u32::from(run.metrics.final_score)), eq("boss_phase_mask", 3),
                min("spc_heartbeat_changes", 100), min("spc_kon_count", 1), min("boss_shots", 1),
                max("max_scanline_sprites", 32), max("max_scanline_tiles", 34),
            ];
            for (i,n) in run.metrics.stage_updates[..8].iter().enumerate() {
                assertions.push(ReplayAssertion { metric: format!("stage_{}_updates", i+1),
                    min: Some(n*95/100), max: Some(n*105/100+1), eq: None });
            }
            for metric in ["coop_active_samples","coop_two_alive_samples","coop_dual_fire_samples"] {
                assertions.push(if coop { min(metric, if metric == "coop_dual_fire_samples" { 1 } else { 100 }) } else { eq(metric, 0) });
            }
            run.replay.assertions = assertions;
        }
        let (independent, samples, checks) = validate::run_replay(&hi_path, Some(&hi.dbg), &run.replay, None).unwrap();
        assert!(checks.iter().all(|c| c.passed), "{label}: {checks:?}");
        for (m,s) in [(&run.metrics, &run.samples), (&independent, &samples)] {
            assert_eq!(m.reached_state, 3, "{label}: {m:?}");
            assert_eq!(m.final_level, 7);
            assert!(m.timing_instrumented && m.rendered_updates > 0);
            assert_eq!(m.lag_total, 0);
            assert!((1..=validate::MAX_NTSC_LOGIC_CYCLES).contains(&m.max_rendered_logic_cycles));
            assert!(m.max_nmi_cycles > 0 && m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
            assert!(m.max_scanline_sprites <= 32 && m.max_scanline_tiles <= 34);
            assert!(m.spc_heartbeat > 0 && m.spc_heartbeat_changes > 100 && m.spc_kon_count > 0);
            for (i,map) in maps.iter().enumerate() {
                // A real northbound journey, not a shortened or clock-padded route.
                assert!(m.stage_updates[i] >= ((map.width-8)*5) as u32, "{label}, zone {}: {:?}", i+1,m.stage_updates);
                assert!(s.iter().any(|s| s.state == 1 && usize::from(s.level) == i && s.stage_items == goals[i]), "{label}: zone {} core evidence missing",i+1);
            }
            for zone in [3,6,7] {
                assert!(s.iter().any(|s| s.level == zone && s.boss_phase_mask == 3), "{label}: guardian {zone}");
            }
            assert!(s.iter().filter(|s| s.state == 1).all(|s| s.run_gun_veteran == u8::from(veteran) && s.coop == u8::from(coop)));
            if coop {
                assert!(s.iter().filter(|s| s.state == 1 && s.lives > 0 && s.p2_lives > 0).count() >= 100);
                assert!(s.iter().any(|s| s.state == 1 && s.p1_projectiles > 0 && s.p2_projectiles > 0));
            }
        }
        assert_eq!(run.metrics.stage_updates, independent.stage_updates, "{label}: mapper pacing drift");
        assert_eq!(run.metrics.final_score, independent.final_score, "{label}: mapper score drift");
        assert_eq!(coop, !run.replay.inputs_p2.is_empty());
        println!("P29 {label}: {} frames, score {}, updates {:?}", run.metrics.frames_run, run.metrics.final_score, &run.metrics.stage_updates[..8]);
        // Export candidate input-only timelines from the recording job. Small
        // indexed chunks survive log transport; all assertions come from Mesen.
        if export {
            let json = serde_json::to_string(&run.replay).unwrap();
            for (i,chunk) in json.as_bytes().chunks(2000).enumerate() {
                println!("P29_REPLAY|{label}|{i}|{}", std::str::from_utf8(chunk).unwrap());
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn run_gun_p30_native_pause_freezes_both_players() {
    use makesnes::validate::{self, ReplayInput, ReplaySample, ReplaySpec};
    let mut spec: spec::GameSpec = serde_json::from_str(include_str!("../games/iron_meridian/spec.json")).unwrap();
    let maps = level::parse_ascii_levels(include_str!("../games/iron_meridian/levels.txt"), &spec.genre).unwrap();
    let dir = makesnes::make_private_temp_dir("ms_iron_pause").unwrap();
    let input = |start, end, buttons: &[&str]| ReplayInput {
        start, end, buttons: buttons.iter().map(|s| (*s).to_string()).collect(),
    };
    for mapper in ["lorom", "hirom"] {
        spec.mapper = mapper.into();
        let built = build::build_rom(&spec, Some(&maps), None, None, None).unwrap();
        let rom = dir.join(format!("pause-{mapper}.sfc"));
        fs::write(&rom, &built.rom).unwrap();
        for coop in [false,true] {
            let mut p1 = vec![input(35,79,&["a","up"])];
            let mut p2 = Vec::new();
            if coop {
                p2.push(input(24,28,&["start"]));
                p2.push(input(35,79,&["a","up"]));
                p2.push(input(80,93,&["start","a","up"]));
                p1.push(input(80,131,&["a","up"]));
                p2.push(input(94,177,&["a","up"]));
            } else {
                p1.insert(0,input(24,28,&["start"]));
                // The unused second port must not pause a solo run.
                p2.push(input(60,67,&["start"]));
                p1.push(input(80,93,&["start","a","up"]));
                p1.push(input(94,131,&["a","up"]));
            }
            p1.push(input(132,140,&["start"]));
            p1.push(input(141,177,&["a","up"]));
            if coop {
                // Both ports at once are a single pause edge. P2 can resume
                // the shared game even though P1 also initiated the pause.
                p1.push(input(178,188,&["start"]));
                p2.push(input(178,188,&["start"]));
                p1.push(input(189,230,&["a","up"]));
                p2.push(input(189,209,&["a","up"]));
                p2.push(input(210,216,&["start"]));
                p2.push(input(217,230,&["a","up"]));
            } else {
                p1.push(input(178,230,&["a","up"]));
            }
            let replay = ReplaySpec { frames: 240, inputs: p1, inputs_p2: p2, sample_every: 1, assertions: vec![] };
            let (m,samples,_) = validate::run_replay(&rom, Some(&built.dbg), &replay, None).unwrap();
            assert!(samples.iter().filter(|s| (64..=75).contains(&s.frame)).all(|s| s.state==1 && s.coop==u8::from(coop)));
            let frozen = |start,end| {
                let section: Vec<_> = samples.iter().filter(|s| (start..=end).contains(&s.frame)).collect();
                assert_eq!(section.len(), (end-start+1) as usize);
                assert!(section.iter().all(|s| s.state==5));
                let normalize = |s: &ReplaySample| {
                    let mut v=s.clone();
                    // Emulator frame index and asynchronous SPC music continue;
                    // every CPU gameplay observation must remain identical.
                    v.frame=0;
                    v.spc_hb=0;
                    v.spc_kon=0;
                    v
                };
                let first=normalize(section[0]);
                assert!(section.iter().all(|s| normalize(s)==first), "{mapper}/{coop}: gameplay advanced while paused");
            };
            frozen(85,125);
            let before = samples.iter().find(|s| s.frame==125).unwrap();
            let resumed = samples.iter().find(|s| s.frame==175).unwrap();
            assert_eq!(resumed.state, 1);
            assert!(resumed.p1_shots != before.p1_shots || resumed.vertical_camera != before.vertical_camera);
            if coop {
                frozen(184,205);
                let again = samples.iter().find(|s| s.frame==205).unwrap();
                let after = samples.iter().find(|s| s.frame==235).unwrap();
                assert_eq!(after.state,1);
                assert!(after.p2_shots != again.p2_shots || after.vertical_camera != again.vertical_camera);
            }
            assert_eq!(m.reached_state,1);
            assert_eq!(m.lag_total,0);
            assert!(m.timing_instrumented);
            assert!((1..=validate::MAX_NTSC_LOGIC_CYCLES).contains(&m.max_rendered_logic_cycles));
            assert!(m.max_nmi_cycles>0 && m.max_nmi_cycles+validate::NMI_EDGE_ALLOWANCE<=validate::MAX_NTSC_NMI_CYCLES);
            assert!(m.max_scanline_sprites<=32 && m.max_scanline_tiles<=34);
            assert!(m.spc_heartbeat_changes>0 && m.spc_kon_count>0);
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mcp_original_inline_campaign_preflight_and_build() {
    use serde_json::{json, Value};
    let root = makesnes::make_private_temp_dir("ms_mcp_authoring").unwrap();
    let call = |name: &str, arguments: Value| -> Value {
        let request = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":arguments}});
        let reply = mcp::handle_message(&root, &request.to_string()).unwrap();
        serde_json::from_str::<Value>(&reply).unwrap()["result"].clone()
    };
    let data = |result: Value| -> Value {
        assert_ne!(result["isError"], true, "{result}");
        serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    let caps = data(call("makesnes_capabilities", json!({})));
    let schema_genres = caps["schemas"]["game-spec.schema.json"]["properties"]["genre"]["enum"].as_array().unwrap();
    let profiles = caps["native_genres"].as_array().unwrap();
    assert_eq!(profiles.len(), schema_genres.len());
    assert!(profiles.iter().all(|profile| schema_genres.contains(&profile["genre"])));
    assert_eq!(caps["level_rows"], 14);
    assert!(caps["not_native"].as_array().unwrap().contains(&json!("team sports")));
    assert_eq!(caps["schemas"].as_object().unwrap().len(), 6);

    // A deliberately authored original one-stage courier mission, not a generated preset map.
    let mut sp = spec::plan_from_idea("run-and-gun courier rescue", Some(31));
    sp.title = "LUMEN COURIER".into();
    sp.levels = 1;
    sp.stage_overrides.push(makesnes::stage::StageOverride {
        stage: 1, pickup_goal: Some(1), ..Default::default()
    });
    let generated = data(call("makesnes_check", json!({"spec":sp})));
    assert_eq!(generated["verification"], "static-only");
    let mut rows = vec![".".repeat(32); 14];
    let mut route = vec!['.'; 32];
    route[2] = 'P';
    route[12] = 'o';
    route[30] = 'X';
    rows[7] = route.into_iter().collect();
    let ascii = rows.join("\n");
    let checked = data(call("makesnes_check", json!({"spec":sp,"level_data":ascii})));
    assert_eq!(checked["verification"], "static-only");
    assert_eq!(checked["audit"]["genre"], "run-and-gun");
    assert!(checked["level_issues"].as_array().unwrap().is_empty());
    assert_ne!(checked["levels"], generated["levels"]);
    assert_eq!(fs::read_dir(&root).unwrap().count(), 0);
    let map = &checked["levels"][0];
    let check_json = data(call("makesnes_check", json!({"spec":sp,"level_data":map})));
    assert_eq!(check_json, checked);
    let built_ascii = data(call("makesnes_build", json!({"spec":sp,"level_data":ascii,"output":"ascii.sfc"})));
    let built_json = data(call("makesnes_build", json!({"spec":checked["spec"],"level_data":checked["levels"],"output":"json.sfc"})));
    assert_eq!(built_ascii["sha256"], built_json["sha256"]);
    assert_eq!(fs::read(root.join("ascii.sfc")).unwrap(), fs::read(root.join("json.sfc")).unwrap());
    assert!(root.join("json.dbg").is_file());

    let mut invalid = map.clone();
    invalid["exit"] = json!([31, 7]);
    let mut wrong_genre = sp.clone();
    wrong_genre.genre = "unknown-tactics".into();
    for (tool, args, expected) in [
        ("makesnes_check", json!({}), "invalid type"),
        ("makesnes_check", json!({"spec":wrong_genre}), "unknown genre"),
        ("makesnes_check", json!({"spec":sp,"level_data":"bad"}), "rows"),
        ("makesnes_check", json!({"spec":sp,"level_data":null}), "invalid type"),
        ("makesnes_check", json!({"spec":sp,"level_data":[map,map]}), "spec.levels"),
        ("makesnes_check", json!({"spec":sp,"level_data":invalid}), "run-and-gun map"),
        ("makesnes_check", json!({"spec":sp,"levels":"maps.txt"}), "inline level_data"),
        ("makesnes_build", json!({"spec":sp,"level_data":map,"levels":"maps.txt","output":"bad.sfc"}), "not both"),
        ("makesnes_build", json!({"spec":sp,"level_data":invalid,"output":"bad.sfc"}), "run-and-gun map"),
    ] {
        let error = call(tool, args);
        assert_eq!(error["isError"], true, "{error}");
        assert!(error["content"][0]["text"].as_str().unwrap().contains(expected), "{error}");
    }
    assert!(!root.join("bad.sfc").exists());
    let _ = fs::remove_dir_all(root);
}

#[test]
fn native_engine_catalog_and_explicit_planning_contract() {
    use makesnes::engine::{self, MapLayout};
    use serde_json::{json, Value};
    let schema: Value = serde_json::from_str(include_str!("../docs/game-spec.schema.json")).unwrap();
    let schema_genres = schema["properties"]["genre"]["enum"].as_array().unwrap();
    let root = makesnes::make_private_temp_dir("ms_native_contract").unwrap();
    let call = |name: &str, arguments: Value| -> Value {
        let req = json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":arguments}});
        let text = mcp::handle_message(&root, &req.to_string()).unwrap();
        serde_json::from_str::<Value>(&text).unwrap()["result"].clone()
    };
    let payload = |result: Value| -> Value {
        assert_ne!(result["isError"], true, "{result}");
        serde_json::from_str(result["content"][0]["text"].as_str().unwrap()).unwrap()
    };
    let catalog = payload(call("makesnes_capabilities", json!({})));
    assert_eq!(catalog["native_genres"], serde_json::to_value(&engine::NATIVE_ENGINES).unwrap());
    assert_eq!(engine::NATIVE_ENGINES.len(), schema_genres.len());
    assert!(catalog["native_genres"].as_array().unwrap().iter().all(|profile| profile.get("runtime_source").is_none()));
    let mut layouts = Vec::new();
    for native in &engine::NATIVE_ENGINES {
        assert!(schema_genres.contains(&json!(native.genre)));
        assert!(!layouts.contains(&native.map_layout));
        layouts.push(native.map_layout);
        assert_eq!(level::max_width_for_genre(native.genre), native.max_width());
        assert_eq!(native.ppu_mode, if native.map_layout == MapLayout::Mode7Track { 7 } else { 1 });
        assert_eq!(native.stage_limit("lorom"), if matches!(native.genre, "run-and-gun" | "jrpg" | "tactics" | "fighting" | "beat-em-up" | "sports") { 8 } else { 16 });
        assert_eq!(native.stage_limit("hirom"), if matches!(native.genre, "run-and-gun" | "jrpg" | "tactics" | "fighting" | "beat-em-up" | "sports") { 8 } else { 32 });
        assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join(native.runtime_entry).is_file());
        // "racing" would select the racer in the legacy keyword planner.
        let idea = "glacier racing courier";
        let sp = spec::plan_for_genre(idea, Some(32), native.genre).unwrap();
        assert_eq!(sp.genre, native.genre);
        sp.validate().unwrap();
        let planned = payload(call("makesnes_plan", json!({"idea":idea,"seed":32,"genre":native.genre})));
        assert_eq!(planned, serde_json::to_value(&sp).unwrap());
    }
    assert_eq!(spec::plan_from_idea("glacier racing courier", Some(32)).genre, "mode7-racer");
    assert!(engine::find("unknown-tactics").is_none());
    assert_eq!(level::max_width_for_genre("unknown-tactics"), level::MAX_LEVEL_WIDTH);
    let error = call("makesnes_plan", json!({"idea":"tactics","genre":"unknown-tactics"}));
    assert_eq!(error["isError"], true);
    assert!(error["content"][0]["text"].as_str().unwrap().contains("unknown genre"));
    let error = call("makesnes_plan", json!({"idea":"tactics","genre":42}));
    assert_eq!(error["isError"], true);
    assert!(error["content"][0]["text"].as_str().unwrap().contains("genre must be a string"));

    let cli = bin().args(["plan","--idea","glacier racing courier","--genre","action-rpg","--seed","32"]).output().unwrap();
    assert!(cli.status.success());
    let sp: spec::GameSpec = serde_json::from_slice(&cli.stdout).unwrap();
    assert_eq!(sp.genre, "action-rpg");
    sp.validate().unwrap();
    assert!(!bin().args(["plan","--idea","test","--genre","unknown-tactics"]).status().unwrap().success());
    // Explicit engine choice also supplies compatible assets and rules for CLI builds.
    let rom = root.join("native.sfc");
    let build = bin().args(["build","--idea","glacier racing courier","--genre","run-and-gun","-o"]).arg(&rom).output().unwrap();
    assert!(build.status.success(), "{}", String::from_utf8_lossy(&build.stderr));
    assert!(rom.is_file());
    // Reject unsupported names before any emulator or ROM inspection work.
    let report = makesnes::validate::validate_rom(&rom, None, None, "unknown-tactics", true, None, None, None);
    assert!(report.unwrap_err().contains("unknown genre"));
    assert!(makesnes::preview::capture_preview(&rom, &root.join("bad.png"), "png", "unknown-tactics", None, 1).unwrap_err().contains("unknown genre"));
    assert!(!root.join("bad.png").exists());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn p32_registry_preserves_p31_showcase_cartridge_bytes() {
    // P31 Release CI run 52783628560 assembled and strictly verified these ten
    // cartridges. This gate makes a dispatch-only refactor prove byte identity.
    let baseline = include_str!("../docs/p32-showcase-baseline.sha256");
    let root = makesnes::make_private_temp_dir("ms_registry_hashes").unwrap();
    for line in baseline.lines() {
        let (expected, filename) = line.split_once("  ").unwrap();
        let stem = filename.strip_suffix(".sfc").unwrap();
        let (name, hirom) = if let Some(name) = stem.strip_suffix("_hirom") { (name, true) } else { (stem, false) };
        let base = Path::new("games").join(name);
        let rom = root.join(filename);
        let mut command = bin();
        command.arg("build").arg("--spec").arg(base.join("spec.json"));
        for (name, option) in [("assets", "--assets"), ("levels.txt", "--levels"), ("music.json", "--music")] {
            let path = base.join(name);
            if path.exists() {
                command.arg(option).arg(path);
            }
        }
        if hirom { command.args(["--mapper", "hirom"]); }
        let result = command.arg("-o").arg(&rom).output().unwrap();
        assert!(result.status.success(), "{filename}: {}", String::from_utf8_lossy(&result.stderr));
        let actual = build::sha256_hex(&fs::read(&rom).unwrap());
        assert_eq!(actual, expected, "{filename}: P32 must preserve P31 cartridge bytes");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn jrpg_native_party_replay_on_both_mappers() {
    use makesnes::{jrpg, preview, validate::{self, ReplayAssertion, ReplayInput, ReplaySpec}};
    let mut sp: spec::GameSpec = serde_json::from_str(include_str!("../examples/starwell/spec.json")).unwrap();
    let authored = level::parse_ascii_levels(include_str!("../examples/starwell/levels.txt"), "jrpg").unwrap();
    let map = jrpg::generate(0,1,7);
    assert_eq!(level::parse_ascii_levels(&map.to_ascii("jrpg"), "jrpg").unwrap(), vec![map]);
    jrpg::validate_map(&authored[0], 1).unwrap();
    let dir = makesnes::make_private_temp_dir("ms_jrpg").unwrap();
    let input = |start,end,buttons: &[&str]| ReplayInput {start,end,buttons: buttons.iter().map(|b| (*b).into()).collect()};
    let mut inputs = vec![input(22,26,&["start"]), input(45,65,&["right"]),
        input(82,82,&["a"]), input(90,90,&["a"]), input(110,110,&["up"]),
        input(118,118,&["a"]), input(126,126,&["down"]), input(134,134,&["a"]),
        input(154,154,&["a"]), input(162,600,&["right"])];
    inputs.extend((168..600).step_by(8).map(|f| input(f,f,&["a"])));
    let replay = ReplaySpec { frames: 620, inputs, inputs_p2: vec![], sample_every: 1,
        assertions: [("reached_state",3),("jrpg_turns",12),("jrpg_wins",2),
            ("jrpg_ally_turns",1),("jrpg_enemy_turns",1),("jrpg_guard_actions",1),("jrpg_mend_actions",1)]
            .into_iter().map(|(metric,min)| ReplayAssertion { metric: metric.into(), min: Some(min), max: None, eq: None }).collect()
    };
    for mapper in ["lorom","hirom"] {
        sp.mapper = mapper.into();
        let built = build::build_rom(&sp, Some(&authored), None, None, None).unwrap();
        let rom = dir.join(format!("{mapper}.sfc"));
        fs::write(&rom,&built.rom).unwrap();
        let (m,samples,assertions) = validate::run_replay(&rom,Some(&built.dbg),&replay,None).unwrap();
        assert!(assertions.iter().all(|a| a.passed), "{mapper}: {assertions:?}");
        assert_eq!(m.final_level, 0, "the shared victory screen resets the campaign index");
        let idle: Vec<_> = samples.iter().filter(|s| (68..=79).contains(&s.frame)).collect();
        assert!(idle.iter().all(|s| s.jrpg_active == 1 && s.jrpg_actor == 0 &&
            s.jrpg_turns == 0 && s.jrpg_enemy_turns == 0 && s.px == idle[0].px));
        assert!(samples.iter().any(|s| s.jrpg_mend_actions > 0 && s.mp < 6));
        assert!(samples.iter().any(|s| s.state == 3 && s.jrpg_remaining == 0));
        assert_eq!(m.lag_total,0,"{mapper}: {m:?}");
        assert!(m.timing_instrumented && m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
        assert!(m.max_scanline_sprites <= 32 && m.max_scanline_tiles <= 34);
        assert!(m.spc_heartbeat_changes > 0 && m.spc_kon_count > 0);
        let report = validate::validate_rom(&rom,Some(&built.dbg),Some(&sp),"jrpg",true,None,None,None).unwrap();
        assert!(report.passed,"{mapper}: {:?}",report.checks);
        if mapper == "lorom" {
            let png = dir.join("preview.png");
            preview::capture_preview(&rom,&png,"png","jrpg",None,1).unwrap();
            assert!(png.is_file());
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn jrpg_map_and_spec_preflight() {
    use makesnes::{art, jrpg};
    let sp = spec::plan_for_genre("jrpg",Some(8),"jrpg").unwrap();
    let map = jrpg::generate(0,2,8);
    assert_eq!(map.entities.len(),2);
    assert!(!map.has_boss);
    assert!(level::lint_levels(std::slice::from_ref(&map),"jrpg").is_empty());
    let mut bad = sp.clone();
    bad.levels = 9;
    assert!(bad.validate().is_err());
    bad = sp.clone(); bad.room_cols = Some(2);
    assert!(bad.validate().is_err());
    bad = sp.clone(); bad.mechanics = Some(Default::default());
    assert!(bad.validate().is_err());
    bad = sp.clone(); bad.rules.as_mut().unwrap().win_score_thousands = Some(1);
    assert!(bad.validate().is_err());
    bad = sp.clone(); bad.stage_overrides[0].enemy_behavior = Some(makesnes::mechanics::EnemyBehavior::Walker);
    assert!(bad.validate().is_err());
    let mut malformed = map.clone(); malformed.width = 32;
    assert!(jrpg::validate_map(&malformed,0).is_err());
    malformed = map.clone(); malformed.set(6,6,art::MT_SPIKE);
    assert!(jrpg::validate_map(&malformed,0).is_err());
    assert!(!level::lint_levels(std::slice::from_ref(&malformed),"jrpg").is_empty());
    assert!(build::build_rom(&sp,Some(&[malformed,map.clone()]),None,None,None).is_err());
    malformed = map.clone(); malformed.start = malformed.exit;
    assert!(jrpg::validate_map(&malformed,0).is_err());
    malformed = map.clone(); malformed.entities.clear();
    assert!(jrpg::validate_map(&malformed,0).is_err());
    malformed = map.clone(); malformed.entities[0].kind = level::ENT_FLYER;
    assert!(jrpg::validate_map(&malformed,0).is_err());
    malformed = map.clone(); malformed.entities[1] = malformed.entities[0].clone();
    assert!(jrpg::validate_map(&malformed,0).is_err());
    malformed = map.clone();
    for y in 2..=12 { malformed.set(6,y,art::MT_GROUND_TOP); }
    assert!(jrpg::validate_map(&malformed,0).is_err());
    assert!(jrpg::validate_map(&map,2).is_err());
    assert!(build::build_rom(&sp,Some(&vec![map;9]),None,None,None).is_err());
}

#[test]
fn tactics_native_grid_replay_both_mappers() {
    use makesnes::{preview, tactics, validate::{self, ReplayAssertion, ReplayInput, ReplaySpec}};
    let mut sp: spec::GameSpec = serde_json::from_str(include_str!("../examples/ember-watch/spec.json")).unwrap();
    let maps = level::parse_ascii_levels(include_str!("../examples/ember-watch/levels.txt"),"tactics").unwrap();
    tactics::validate_map(&maps[0],1).unwrap();
    let dir = makesnes::make_private_temp_dir("ms_tactics").unwrap();
    let input = |start,end,button: &str| ReplayInput {start,end,buttons: vec![button.into()]};
    let mut inputs = vec![input(22,26,"start")];
    for (f,b) in [(48,"right"),(52,"right"),(56,"a"),(60,"b"),
        (90,"right"),(94,"right"),(98,"a"),(102,"b"),(144,"b"),
        (176,"a"),(180,"right"),(184,"right"),(188,"b")] {
        inputs.push(input(f,f,b));
    }
    for f in (220..400).step_by(32) {
        inputs.extend([input(f,f,"right"),input(f+4,f+4,"right"),input(f+8,f+8,"b")]);
    }
    let rp = ReplaySpec {frames: 420,inputs,inputs_p2:vec![],sample_every:1,
        assertions: [("reached_state",3),("tactics_turns",3),("tactics_enemy_moves",2),
            ("tactics_enemy_hits",1),("tactics_kills",2),("tactics_steps",10),("tactics_strikes",2)]
            .into_iter().map(|(metric,min)| ReplayAssertion {metric:metric.into(),min:Some(min),max:None,eq:None}).collect()};
    for mapper in ["lorom","hirom"] {
        sp.mapper = mapper.into();
        let built = build::build_rom(&sp,Some(&maps),None,None,None).unwrap();
        let rom = dir.join(format!("{mapper}.sfc")); fs::write(&rom,&built.rom).unwrap();
        let (m,s,a) = validate::run_replay(&rom,Some(&built.dbg),&rp,None).unwrap();
        assert!(a.iter().all(|v| v.passed),"{mapper}: {a:?}");
        assert_eq!(m.final_level,0,"the shared victory screen resets the campaign index");
        assert!(s.iter().filter(|v| v.state == 1).all(|v| v.px % 16 == 0 && v.py % 16 == 0 && v.tactics_moves <= 2 && v.tactics_attacks <= 1));
        assert!(s.windows(2).filter(|w| w[0].state == 1 && w[1].state == 1 && w[0].tactics_phase == 1).all(|w| w[0].px == w[1].px && w[0].py == w[1].py));
        assert_eq!(m.lag_total,0,"{m:?}");
        assert!(m.timing_instrumented && m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
        assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
        assert!(m.max_scanline_sprites <= 32 && m.max_scanline_tiles <= 34);
        assert!(m.spc_heartbeat_changes > 0 && m.spc_kon_count > 0);
        let report = validate::validate_rom(&rom,Some(&built.dbg),Some(&sp),"tactics",true,None,None,None).unwrap();
        assert!(report.passed,"{mapper}: {:?}",report.checks);
        if mapper == "lorom" {
            let png = dir.join("tactics.png");
            preview::capture_preview(&rom,&png,"png","tactics",None,1).unwrap();
            assert!(png.is_file());
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn tactics_preflight_rejects_incompatible_maps_and_realtime_rules() {
    use makesnes::{art, tactics};
    let sp = spec::plan_for_genre("grid tactics",Some(1),"tactics").unwrap();
    let map = tactics::generate(0,1);
    assert!(level::lint_levels(std::slice::from_ref(&map),"tactics").is_empty());
    let mut bad = sp.clone(); bad.room_cols = Some(3);
    assert!(bad.validate().is_err());
    bad = sp.clone(); bad.rules.as_mut().unwrap().speed_preset = Some("fast".into());
    assert!(bad.validate().is_err());
    let mut over = map.clone();
    for x in 3..6 { over.entities.push(level::EntitySpawn{kind:level::ENT_WALKER,x,y:10}); }
    assert!(tactics::validate_map(&over,0).is_err());
    let mut blocked = map.clone();
    blocked.set(5,7,art::MT_SPIKE);
    assert!(tactics::validate_map(&blocked,0).is_err());
    assert!(!level::lint_levels(std::slice::from_ref(&blocked),"tactics").is_empty());
    assert!(build::build_rom(&sp,Some(&[blocked,map.clone()]),None,None,None).is_err());
    assert!(build::build_rom(&sp,Some(&vec![map;9]),None,None,None).is_err());
}

#[test]
fn arcade_native_family_replays_both_mappers() {
    use makesnes::{preview, validate::{self, ReplayAssertion, ReplayInput, ReplaySpec}};
    let dir = makesnes::make_private_temp_dir("ms_arcade").unwrap();
    let input = |start,end,button: &str| ReplayInput {start,end,buttons:vec![button.into()]};
    for (genre,raw,maps) in [
        ("fighting",include_str!("../examples/copper-ring/spec.json"),include_str!("../examples/copper-ring/levels.txt")),
        ("beat-em-up",include_str!("../examples/harbor-belt/spec.json"),include_str!("../examples/harbor-belt/levels.txt")),
        ("sports",include_str!("../examples/star-goals/spec.json"),include_str!("../examples/star-goals/levels.txt")),
    ] {
        let mut sp: spec::GameSpec = serde_json::from_str(raw).unwrap();
        let maps = level::parse_ascii_levels(maps,genre).unwrap();
        let mut inputs = vec![input(22,26,"start")];
        let goals: Vec<(&str,u32)> = match genre {
            "fighting" => {
                // Hold block through the telegraphed CPU attack, then
                // finish each round using genuine light and heavy hits.
                inputs.extend([input(45,85,"right"),input(65,120,"b"),input(124,124,"a"),input(140,140,"x"),
                    input(160,220,"right"),input(224,224,"a"),input(240,240,"x")]);
                vec![("arc_round_wins",2),("arc_light",2),("arc_heavy",2),("arc_blocks",1),("arc_kills",2)]
            }
            "beat-em-up" => {
                inputs.push(input(45,600,"right"));
                inputs.extend((48..600).step_by(24).map(|f|input(f,f,"x")));
                vec![("arc_heavy",2),("arc_kills",2)]
            }
            _ => {
                // A central shot is saved, then the player aims high and
                // beats the keeper on three separate ball flights.
                inputs.extend([input(50,50,"a"),input(80,95,"up"),input(80,95,"right"),
                    input(110,110,"a"),input(150,150,"a"),input(190,190,"a")]);
                vec![("arc_goals",3),("arc_misses",1)]
            }
        };
        let rp = ReplaySpec {frames:620,inputs,inputs_p2:vec![],sample_every:1,
            assertions: std::iter::once(("reached_state",3)).chain(goals).map(|(metric,min)|
                ReplayAssertion{metric:metric.into(),min:Some(min),max:None,eq:None}).collect()};
        for mapper in ["lorom","hirom"] {
            sp.mapper = mapper.into();
            let built = build::build_rom(&sp,Some(&maps),None,None,None).unwrap();
            let rom = dir.join(format!("{genre}-{mapper}.sfc"));fs::write(&rom,&built.rom).unwrap();
            let (m,s,a) = validate::run_replay(&rom,Some(&built.dbg),&rp,None).unwrap();
            assert!(a.iter().all(|v|v.passed),"{genre}/{mapper}: {a:?}");
            assert!(s.iter().any(|v|v.state == 3));
            if genre == "beat-em-up" {
                assert!(s.iter().any(|v| v.cam_x >= 200 && v.px > 256));
            }
            if genre == "sports" {
                assert!(s.iter().any(|v| v.arc_flight == 1));
            }
            assert_eq!(m.lag_total,0,"{genre}/{mapper}: {m:?}");
            assert!(m.timing_instrumented && m.max_rendered_logic_cycles <= validate::MAX_NTSC_LOGIC_CYCLES);
            assert!(m.max_nmi_cycles + validate::NMI_EDGE_ALLOWANCE <= validate::MAX_NTSC_NMI_CYCLES);
            assert!(m.max_scanline_sprites <= 32 && m.max_scanline_tiles <= 34);
            assert!(m.spc_heartbeat_changes > 0 && m.spc_kon_count > 0);
            let report=validate::validate_rom(&rom,Some(&built.dbg),Some(&sp),genre,true,None,None,None).unwrap();
            assert!(report.passed,"{genre}/{mapper}: {:?}",report.checks);
            if mapper == "lorom" {
                let png=dir.join(format!("{genre}.png"));
                preview::capture_preview(&rom,&png,"png",genre,None,1).unwrap();
                assert!(png.is_file());
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn arcade_map_and_rules_preflight() {
    use makesnes::{arcade,art,engine::MapLayout};
    let mut sp = spec::plan_for_genre("ring",Some(1),"fighting").unwrap();
    let fight = arcade::generate(MapLayout::FightingArena,0,2,1);
    let sport = arcade::generate(MapLayout::SportsArena,0,2,1);
    let belt = arcade::generate(MapLayout::BrawlerBelt,0,2,1);
    for (genre,layout,map) in [("fighting",MapLayout::FightingArena,&fight),("sports",MapLayout::SportsArena,&sport),("beat-em-up",MapLayout::BrawlerBelt,&belt)] {
        arcade::validate_map(layout,map,0).unwrap();
        assert!(level::lint_levels(std::slice::from_ref(map),genre).is_empty());
    }
    let mut sports_spec = spec::plan_for_genre("goalkeeping",Some(1),"sports").unwrap();
    sports_spec.rules.as_mut().unwrap().player_hp = Some(5);
    assert!(sports_spec.validate().is_err());
    sp.levels=9;
    assert!(sp.validate().is_err());
    sp.levels=2; sp.stage_overrides[0].pickup_goal=Some(1);
    assert!(sp.validate().is_err());
    sp.stage_overrides[0].pickup_goal=None;
    let mut bad = fight.clone(); bad.width=32;
    assert!(arcade::validate_map(MapLayout::FightingArena,&bad,0).is_err());
    bad=fight.clone();bad.start=bad.exit;
    assert!(arcade::validate_map(MapLayout::FightingArena,&bad,0).is_err());
    bad=fight.clone();bad.entities.clear();
    assert!(arcade::validate_map(MapLayout::FightingArena,&bad,0).is_err());
    bad=fight.clone();bad.entities[0].y=8;
    assert!(arcade::validate_map(MapLayout::FightingArena,&bad,0).is_err());
    bad=sport.clone();bad.entities[0].x=10;
    assert!(arcade::validate_map(MapLayout::SportsArena,&bad,0).is_err());
    bad=belt.clone();bad.set(6,7,art::MT_GROUND_TOP);
    assert!(arcade::validate_map(MapLayout::BrawlerBelt,&bad,0).is_err());
    assert!(!level::lint_levels(std::slice::from_ref(&bad),"beat-em-up").is_empty());
    assert!(arcade::validate_map(MapLayout::BrawlerBelt,&belt,99).is_err());
    let mut bb=fight.clone();bb.set(6,7,art::MT_SPIKE);
    assert!(build::build_rom(&sp,Some(&[bb,fight.clone()]),None,None,None).is_err());
    assert!(build::build_rom(&sp,Some(&vec![fight;9]),None,None,None).is_err());
}
