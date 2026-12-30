use makesnes::{
    art, art_gen, build, hardware, iteration, level, mcp, mechanics, music, palette, png_import,
    preview, rules, spc, spec, stage, story, tile, validate,
};
use std::fs;
use std::path::Path;

fn make_png(path: &Path, w: u32, h: u32, color_type: png::ColorType, data: &[u8]) {
    let f = fs::File::create(path).unwrap();
    let mut enc = png::Encoder::new(f, w, h);
    enc.set_color(color_type);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().unwrap();
    writer.write_image_data(data).unwrap();
}

#[test]
fn lib_helpers_coverage() {
    let d = makesnes::make_private_temp_dir("ms_cov_lib").unwrap();
    let nested = d.join("a/b/file.txt");
    makesnes::ensure_parent(&nested).unwrap();
    makesnes::ensure_parent(Path::new("file.txt")).unwrap();
    fs::write(&nested, "hello").unwrap();
    assert_eq!(makesnes::read_text_bounded(&nested, 10).unwrap(), "hello");
    assert!(makesnes::read_text_bounded(&nested, 2).is_err());
    assert_eq!(makesnes::read_bytes_bounded(&nested, 10).unwrap(), b"hello");
    assert!(makesnes::read_bytes_bounded(&nested, 2).is_err());
    assert!(makesnes::read_text_bounded(&d.join("missing"), 10).is_err());
    assert!(makesnes::read_bytes_bounded(&d.join("missing"), 10).is_err());
    assert_eq!(makesnes::lua_escape("a\\b\"c\nd\re\x01"), "a\\\\b\\\"c\\nd\\re\\001");
    assert_eq!(makesnes::dbg_path_for(Path::new("game.sfc")).unwrap(), Path::new("game.dbg"));
    assert!(makesnes::dbg_path_for(Path::new("/")).is_none());
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn palette_and_tile_coverage() {
    let b = palette::rgb_to_bgr555(255, 128, 0);
    assert!(palette::is_legal_bgr555(b));
    assert!(!palette::is_legal_bgr555(0x8000));
    assert_eq!(palette::bgr555_to_rgb(0), [0, 0, 0]);
    assert!(palette::contrast_ratio(0, 0x7FFF) > 15.0);
    assert!(palette::contrast_ratio(0x7FFF, 0) > 15.0);
    assert!(palette::oklab_dist2(palette::rgb_to_oklab([0, 0, 0]), palette::rgb_to_oklab([255, 255, 255])) > 0.1);
    assert_eq!(palette::extract_palette(&[], 3).len(), 4);
    let px = [[10u8, 20, 30], [200, 10, 50], [20, 220, 40], [240, 240, 240], [100, 100, 200]];
    assert_eq!(palette::extract_palette_15(&px).len(), 16);
    assert_eq!(palette::extract_palette_3(&px).len(), 4);
    assert_eq!(palette::nearest_palette_index([255, 255, 255], &palette::extract_palette_3(&px)), 3);
    assert!(!palette::build_hdma_sky_gradient(&[]).is_empty());
    let g = palette::build_hdma_sky_gradient(&[(20, 0x001F), (120, 0x03E0), (200, 0x7C00)]);
    assert_eq!(*g.last().unwrap(), 0);
    assert_eq!(palette::encode_cgram(&[0x1234, 0xFFFF]), vec![0x34, 0x12, 0xFF, 0x7F]);
    assert_eq!(palette::parse_hex_rgb("#112233").unwrap(), [0x11, 0x22, 0x33]);
    assert!(palette::parse_hex_rgb("bad").is_err());
    assert!(palette::parse_palette_csv("#000000,#FFFFFF").is_ok());
    assert!(palette::parse_palette_csv("").is_err());
    let too_many = vec!["#111111"; 16].join(",");
    assert!(palette::parse_palette_csv(&too_many).is_err());

    let mut t4 = tile::TileSet4bpp::new(2);
    let mut pix = [0u8; 64];
    pix[0] = 15;
    pix[1] = 3;
    pix[2] = 4;
    pix[3] = 8;
    t4.push_raw(&pix).unwrap();
    let (idx, hf, vf) = t4.insert_dedup(&tile::flip_tile(&pix, true, true)).unwrap();
    assert_eq!((idx, hf, vf), (0, true, true));
    let mut pix2 = [0u8; 64];
    pix2[7] = 5;
    assert_eq!(t4.insert_dedup(&pix2).unwrap().0, 1);
    assert!(t4.push_raw(&pix).is_err());
    let mut pix3 = [0u8; 64];
    pix3[12] = 9;
    assert!(t4.insert_dedup(&pix3).is_err());
    assert_eq!(t4.to_padded_bytes(128).len(), 128);

    let mut t2 = tile::TileSet2bpp::new(1);
    t2.push_raw(&[2u8; 64]).unwrap();
    assert!(t2.push_raw(&[1u8; 64]).is_err());
    assert_eq!(t2.to_padded_bytes(32).len(), 32);
    assert_eq!(tile::encode_sprite_16x16_4bpp(&[1u8; 256]).len(), 4);
    assert_eq!(tile::encode_sprite_32x32_4bpp(&[2u8; 1024]).len(), 16);
    assert_eq!(tile::encode_tilemap(&[0x1234]), vec![0x34, 0x12]);
}

#[test]
fn art_artgen_and_png_import_coverage() {
    for c in 0x20u8..=0x7Eu8 {
        let _ = art::glyph_5x7(c as char);
    }
    let _ = art::glyph_5x7('\n');
    for th in art::THEMES {
        let _ = art::find_theme(th.name);
        let _ = art::build_cgram_palette(th);
    }
    let _ = art::find_theme("nonexistent");
    for mt in 0..art::MT_COUNT as u8 {
        let _ = art::builtin_metatile(mt);
    }
    for p in art::PLAYERS {
        for f in 0..3 { let _ = art::builtin_sprite_16(p, f); }
    }
    for e in art::ENEMIES {
        for f in 0..3 { let _ = art::builtin_sprite_16(e, f); }
    }
    for it in art::ITEMS {
        let _ = art::builtin_sprite_16(it, 0);
    }
    let _ = art::builtin_sprite_16("proj", 0);
    for b in art::BOSSES {
        let _ = art::builtin_boss_32(b);
    }
    let _ = art::pack_assets("emerald", "knight", &["slime".into(), "wisp".into()], "gem", None, None).unwrap();
    let _ = art::build_bg2_rpg_floor();

    let d = makesnes::make_private_temp_dir("ms_cov_png").unwrap();
    let rgba_p = d.join("player.png");
    let mut rgba_data = vec![20u8; 32 * 16 * 4];
    for i in 0..(32 * 16) {
        rgba_data[i * 4 + 3] = 255;
        if i % 3 == 0 {
            rgba_data[i * 4] = 200;
            rgba_data[i * 4 + 1] = 10;
            rgba_data[i * 4 + 2] = (i % 250) as u8;
        }
    }
    make_png(&rgba_p, 32, 16, png::ColorType::Rgba, &rgba_data);
    let rgb_p = d.join("enemy.png");
    make_png(&rgb_p, 16, 16, png::ColorType::Rgb, &vec![100u8; 16 * 16 * 3]);
    let ga_p = d.join("flyer.png");
    make_png(&ga_p, 16, 16, png::ColorType::GrayscaleAlpha, &vec![200u8; 16 * 16 * 2]);
    let g_p = d.join("item.png");
    make_png(&g_p, 16, 16, png::ColorType::Grayscale, &vec![180u8; 16 * 16]);
    let boss_p = d.join("boss.png");
    make_png(&boss_p, 32, 32, png::ColorType::Rgb, &vec![150u8; 32 * 32 * 3]);
    let tiles_p = d.join("tiles.png");
    let mut tdata = vec![0u8; 32 * 16 * 4];
    tdata[3] = 255;
    tdata[0] = 255;
    make_png(&tiles_p, 32, 16, png::ColorType::Rgba, &tdata);

    let ov_file = png_import::load_overrides(&rgba_p).unwrap();
    assert!(ov_file.player_palette.is_some());
    let ov_dir = png_import::load_overrides(&d).unwrap();
    assert!(ov_dir.boss.is_some() && ov_dir.item.is_some() && !ov_dir.tiles.is_empty());
    assert!(png_import::load_overrides(&d.join("missing")).is_err());

    let mut img = png_import::load_png(&rgba_p).unwrap();
    let mut empty = png_import::RgbaImage { width: 0, height: 0, rgba: vec![] };
    art_gen::strip_chroma_bg(&mut empty);
    art_gen::strip_chroma_bg(&mut img);
    let _ = art_gen::audit_sprite(&img, 3);
    let (idx, pal) = art_gen::quantize_4bpp(&img, None, true);
    art_gen::write_preview_png(&d.join("prev.png"), img.width, img.height, &idx, &pal, 2).unwrap();
    let _ = art_gen::quantize_4bpp(&img, Some(&pal), false);
    let _ = art_gen::normalize_frame(&img, 16, 16, false);
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn spc_and_music_coverage() {
    assert_eq!(music::parse_note("-").unwrap(), 0);
    assert_eq!(music::parse_note("C#4").unwrap(), 26);
    assert_eq!(music::parse_note("Bb3").unwrap(), 23);
    assert!(music::parse_note("X").is_err());
    assert!(music::parse_note("H4").is_err());
    assert!(music::parse_note("C$4").is_err());
    assert!(music::parse_note("CX").is_err());
    assert!(music::parse_note("C9").is_err());
    assert_eq!(music::parse_drum("K").unwrap(), 1);
    assert_eq!(music::parse_drum("S").unwrap(), 2);
    assert_eq!(music::parse_drum("H").unwrap(), 3);
    assert_eq!(music::parse_drum("-").unwrap(), 0);
    assert!(music::parse_drum("Z").is_err());

    let mut bad_song = music::default_music_spec("platformer");
    bad_song.main.tempo = 1;
    assert!(music::compile_music(&bad_song, None).is_err());
    bad_song.main.tempo = 8;
    bad_song.main.lead = vec!["C4".into(); 3];
    assert!(music::compile_music(&bad_song, None).is_err());
    bad_song.main.lead = vec!["ZZ".into(); 8];
    assert!(music::compile_music(&bad_song, None).is_err());

    let mut minimal = music::default_music_spec("action-rpg");
    minimal.alt = None;
    minimal.boss = None;
    minimal.main.pad = vec![];
    let cm = music::compile_music(&minimal, Some(false)).unwrap();
    let cs = spc::compile_spc(&cm, false, 0).unwrap();
    assert!(cs.driver_bytes > 0 && cs.brr_bytes > 0);
    let cm_echo = music::compile_music(&music::default_music_spec("platformer"), Some(true)).unwrap();
    assert!(spc::compile_spc(&cm_echo, true, 0x36).is_ok());
    assert_eq!(spc::note_to_dsp_pitch(0), 0);
    assert!(spc::note_to_dsp_pitch(25) > 0);

    let mut bad_asm = spc::SpcAsm::new(0x0200);
    bad_asm.bra("missing");
    assert!(bad_asm.finish().is_err());

    let mut far_asm = spc::SpcAsm::new(0x0200);
    far_asm.label("top");
    for _ in 0..140 {
        far_asm.nop();
    }
    far_asm.bra("top");
    assert!(far_asm.finish().is_err());

    // Touch unused tiny SpcAsm helpers directly to keep 100% line/fn coverage cleanly.
    let mut a = spc::SpcAsm::new(0x0200);
    a.mov_x_dp(0x10);
    a.mov_y_dp(0x10);
    a.mov_dp_x(0x10);
    a.mov_a_abs_y(0x0600);
    a.mov_a_dp_x(0x10);
    a.mov_a_x();
    a.inc_dp(0x10);
    a.adc_a_dp(0x10);
    a.label("ok");
    a.bcs("ok");
    assert!(a.finish().is_ok());
}

#[test]
fn spec_rules_mechanics_stage_story_level_coverage() {
    for idea in [
        "ice mage platformer",
        "cave ranger quest",
        "lava mech platformer",
        "space cat platformer",
        "dusk knight platformer",
        "citadel knight platformer",
        "temple rpg",
        "!!!",
        "alpha beta gamma delta epsilon supercalifragilisticexpialidocious",
    ] {
        let sp = spec::plan_from_idea(idea, None);
        sp.validate().unwrap();
    }

    let base = spec::plan_from_idea("knight platformer", Some(1));
    let mut s = base.clone(); s.title = "".into(); assert!(s.validate().is_err());
    let mut s = base.clone(); s.title = "BAD\nTITLE".into(); assert!(s.validate().is_err());
    let mut s = base.clone(); s.genre = "bogus".into(); assert!(s.validate().is_err());
    let mut s = base.clone(); s.mapper = "bogus".into(); assert!(s.validate().is_err());
    let mut s = base.clone(); s.levels = 20; assert!(s.validate().is_err());
    let mut s = base.clone(); s.screens = 1; assert!(s.validate().is_err());
    let mut s = base.clone(); s.tile_budget = 0; assert!(s.validate().is_err());
    let mut s = base.clone(); s.sprite_budget = 0; assert!(s.validate().is_err());
    let mut s = base.clone(); s.player.sprite = "nope".into(); assert!(s.validate().is_err());
    let mut s = base.clone(); s.enemies = vec![]; assert!(s.validate().is_err());
    let mut s = base.clone(); s.enemies = vec!["nope".into()]; assert!(s.validate().is_err());
    let mut s = base.clone(); s.collectibles = vec![]; assert!(s.validate().is_err());
    let mut s = base.clone(); s.collectibles = vec!["nope".into()]; assert!(s.validate().is_err());
    let mut s = base.clone(); s.theme = "nope".into(); assert!(s.validate().is_err());
    let mut s = base.clone(); s.level_themes = vec!["nope".into()]; assert!(s.validate().is_err());
    let mut s = base.clone(); s.genre = "action-rpg".into(); s.room_cols = Some(9); assert!(s.validate().is_err());
    let mut s = base.clone(); s.music = Some(music::default_music_spec("platformer")); assert!(s.validate().is_ok());

    // Rules coverage
    let mut rspec = base.clone();
    rspec.rules = Some(rules::GameRules { difficulty: Some("easy".into()), jump_power: Some("low".into()), gravity: Some(0x70), ..Default::default() });
    assert!(rules::validate_rules(&rspec).is_err());
    rspec.rules = Some(rules::GameRules { difficulty: Some("bad".into()), ..Default::default() });
    assert!(rules::validate_rules(&rspec).is_err());
    rspec.rules = Some(rules::GameRules { lives: Some(0), ..Default::default() });
    assert!(rules::validate_rules(&rspec).is_err());
    for (diff, jp, sp) in [("easy", "low", "slow"), ("normal", "high", "normal"), ("hard", "moon", "fast")] {
        let mut out = String::new();
        let mut rs = base.clone();
        rs.rules = Some(rules::GameRules { difficulty: Some(diff.into()), jump_power: Some(jp.into()), speed_preset: Some(sp.into()), ..Default::default() });
        rules::validate_rules(&rs).unwrap();
        rules::emit_rules_inc(&mut out, &rs);
    }

    // Mechanics coverage
    let mut m = mechanics::Mechanics {
        ability: Some(mechanics::Ability::AirJump),
        enemy_behavior: Some(mechanics::EnemyBehavior::Flyer),
        interaction: Some(mechanics::Interaction::DropOnKill),
        objective: Some(mechanics::Objective::Collect(5)),
        animation: Some(mechanics::Animation { player_ticks: 6, enemy_ticks: 10 }),
        boss_phases: vec![mechanics::BossPhase { hp: 4, attack_ticks: 60 }],
        enemy_combat: Some(mechanics::EnemyCombat { windup_ticks: 24, recovery_ticks: 48, stagger_ticks: 12 }),
        progression: None,
    };
    m.validate("platformer", false).unwrap();
    assert!(m.validate("platformer", true).is_err());
    assert!(m.validate("action-rpg", false).is_err());
    let mut out = String::new();
    mechanics::Mechanics::emit_inc(&mut out, Some(&m));
    let mut phases = String::new();
    mechanics::Mechanics::emit_inc(&mut phases, Some(&mechanics::Mechanics {
        boss_phases: vec![mechanics::BossPhase { hp: 32, attack_ticks: 180 }; 3],
        ..Default::default()
    }));
    assert!(phases.contains("MECH_BOSS_HP = 96"));
    assert!(phases.contains("MECH_BOSS_T3 = 180"));
    assert!(phases.contains("MECH_BOSS_HP3 = 32"));
    assert!(out.contains("MECH_ENEMY_COMBAT = 1") && out.contains("MECH_ENEMY_WINDUP = 24"));
    assert!(phases.contains("MECH_ENEMY_COMBAT = 0"));
    let combat = mechanics::Mechanics {
        enemy_combat: Some(mechanics::EnemyCombat { windup_ticks: 8, recovery_ticks: 12, stagger_ticks: 4 }),
        ..Default::default()
    };
    assert!(combat.validate("shmup", false).is_err());
    assert!(combat.validate("mode7-racer", false).is_err());
    assert!(combat.validate("action-rpg", false).is_ok());
    for bad in [
        mechanics::EnemyCombat { windup_ticks: 7, recovery_ticks: 48, stagger_ticks: 12 },
        mechanics::EnemyCombat { windup_ticks: 24, recovery_ticks: 121, stagger_ticks: 12 },
        mechanics::EnemyCombat { windup_ticks: 24, recovery_ticks: 48, stagger_ticks: 31 },
    ] {
        let mech = mechanics::Mechanics { enemy_combat: Some(bad), ..Default::default() };
        assert!(mech.validate("platformer", false).is_err());
    }
    m.ability = Some(mechanics::Ability::SpinSlash);
    m.enemy_behavior = Some(mechanics::EnemyBehavior::Guard);
    m.interaction = Some(mechanics::Interaction::HealOnPickup);
    m.objective = Some(mechanics::Objective::DefeatBoss);
    m.validate("action-rpg", false).unwrap();
    assert!(m.validate("platformer", false).is_err());
    mechanics::Mechanics::emit_inc(&mut out, Some(&m));
    for ab in [mechanics::Ability::WallJump, mechanics::Ability::AirDash, mechanics::Ability::ChargeShot, mechanics::Ability::MagicBolt, mechanics::Ability::DashRoll] {
        mechanics::Mechanics::emit_inc(&mut out, Some(&mechanics::Mechanics { ability: Some(ab), ..Default::default() }));
    }
    for eb in [mechanics::EnemyBehavior::Jumper, mechanics::EnemyBehavior::Turret, mechanics::EnemyBehavior::Wisp, mechanics::EnemyBehavior::Walker] {
        mechanics::Mechanics::emit_inc(&mut out, Some(&mechanics::Mechanics { enemy_behavior: Some(eb), ..Default::default() }));
    }
    let bad_obj = mechanics::Mechanics { objective: Some(mechanics::Objective::Collect(0)), ..Default::default() };
    assert!(bad_obj.validate("platformer", false).is_err());
    let bad_anim = mechanics::Mechanics { animation: Some(mechanics::Animation { player_ticks: 1, enemy_ticks: 10 }), ..Default::default() };
    assert!(bad_anim.validate("platformer", false).is_err());
    let bad_bp = mechanics::Mechanics { boss_phases: vec![mechanics::BossPhase { hp: 1, attack_ticks: 30 }; 4], ..Default::default() };
    assert!(bad_bp.validate("platformer", false).is_err());
    let bad_bp2 = mechanics::Mechanics { boss_phases: vec![mechanics::BossPhase { hp: 0, attack_ticks: 30 }], ..Default::default() };
    assert!(bad_bp2.validate("platformer", false).is_err());

    // Stage overrides coverage
    let mut ss = base.clone();
    ss.level_themes = vec!["glacier".into()];
    ss.stage_overrides = vec![stage::StageOverride { stage: 1, theme: Some("volcano".into()), song: Some(2), enemy_behavior: Some(mechanics::EnemyBehavior::Flyer), ..Default::default() }];
    stage::validate_stage_overrides(&ss).unwrap();
    assert_eq!(stage::resolve_stage_theme(&ss, 0), "volcano");
    assert_eq!(stage::resolve_stage_song(&ss, 0), 2);
    assert_eq!(stage::resolve_stage_theme(&ss, 1), "twilight");
    assert_eq!(stage::resolve_stage_song(&ss, 1), 1);
    let mut ss2 = base.clone(); ss2.level_themes = vec!["glacier".into()]; assert_eq!(stage::resolve_stage_theme(&ss2, 0), "glacier");
    ss.stage_overrides[0].stage = 99; assert!(stage::validate_stage_overrides(&ss).is_err());
    ss.stage_overrides[0].stage = 1; ss.stage_overrides[0].theme = Some("bad".into()); assert!(stage::validate_stage_overrides(&ss).is_err());
    ss.stage_overrides[0].theme = None; ss.stage_overrides[0].song = Some(9); assert!(stage::validate_stage_overrides(&ss).is_err());
    ss.stage_overrides[0].song = None; ss.stage_overrides[0].enemy_behavior = Some(mechanics::EnemyBehavior::Guard); assert!(stage::validate_stage_overrides(&ss).is_err());
    ss.genre = "action-rpg".into(); ss.stage_overrides[0].enemy_behavior = Some(mechanics::EnemyBehavior::Flyer); assert!(stage::validate_stage_overrides(&ss).is_err());

    // Story coverage
    assert!(story::encode_wrapped_dialog("hello", 0, 1).is_err());
    assert!(story::encode_wrapped_dialog("supercalifragilisticexpialidociousword", 8, 2).is_err());
    let enc = story::encode_wrapped_dialog("one two three four five six seven eight", 8, 2).unwrap();
    assert!(enc.contains(&story::TOK_PAGE) && enc.contains(&story::TOK_NEWLINE));
    let mut st = base.clone();
    st.dialogues = vec![story::DialogueEntry { room: 0, flag_req: Some(9), flag_set: Some(1), speaker: None, text: "hi".into() }];
    st.endings = vec![story::EndingVariant { min_score_thousands: 0, flag_req: Some(8), text: "end".into() }];
    assert_eq!(story::analyze_story_graph(&st).len(), 2);
    st.dialogues[0].flag_req = Some(200); assert!(story::validate_story(&st).is_err());
    st.dialogues[0].flag_req = None; st.dialogues[0].flag_set = Some(200); assert!(story::validate_story(&st).is_err());
    st.dialogues = vec![story::DialogueEntry { room: 0, flag_req: None, flag_set: None, speaker: None, text: "hi".into() }; 17]; assert!(story::validate_story(&st).is_err());
    st.dialogues = vec![]; st.cutscenes = vec![story::CutsceneBeat { after_level: 9, flag_req: None, speaker: None, song: None, flag_set: None, text: "x".into() }]; assert!(story::validate_story(&st).is_err());
    st.cutscenes[0].after_level = 0; st.cutscenes[0].song = Some(9); assert!(story::validate_story(&st).is_err());
    st.cutscenes[0].song = None; st.cutscenes[0].flag_set = Some(200); assert!(story::validate_story(&st).is_err());
    st.cutscenes = vec![story::CutsceneBeat { after_level: 0, flag_req: None, speaker: None, song: None, flag_set: None, text: "x".into() }; 17]; assert!(story::validate_story(&st).is_err());
    st.cutscenes = vec![]; st.endings = vec![story::EndingVariant { min_score_thousands: 0, flag_req: Some(200), text: "x".into() }]; assert!(story::validate_story(&st).is_err());
    st.endings = vec![story::EndingVariant { min_score_thousands: 0, flag_req: None, text: "x".into() }; 9]; assert!(story::validate_story(&st).is_err());

    // Level coverage
    let mut lv = level::generate_campaign_level("platformer", 1, 2, 2, 1, 2);
    let _ = lv.get(999, 999);
    lv.set(1, 1, art::MT_ONEWAY);
    lv.set(2, 1, art::MT_SPIKE);
    lv.set(3, 1, art::MT_SPRING);
    lv.set(4, 1, art::MT_USED);
    lv.set(5, 1, art::MT_CHECKPOINT);
    lv.set(6, 1, art::MT_DECOR_ARCH);
    lv.set(7, 1, art::MT_DECOR_BUSH);
    lv.set(8, 1, art::MT_WATER);
    lv.set(9, 1, art::MT_DOOR);
    lv.set(10, 1, art::MT_CHEST);
    lv.set(11, 1, art::MT_TREE);
    lv.entities.push(level::EntitySpawn { kind: level::ENT_JUMPER, x: 1, y: 2 });
    lv.entities.push(level::EntitySpawn { kind: level::ENT_TURRET, x: 2, y: 2 });
    lv.entities.push(level::EntitySpawn { kind: level::ENT_NPC, x: 3, y: 2 });
    lv.entities.push(level::EntitySpawn { kind: level::ENT_KEY, x: 4, y: 2 });
    lv.entities.push(level::EntitySpawn { kind: level::ENT_MOVING, x: 5, y: 2 });
    lv.entities.push(level::EntitySpawn { kind: level::ENT_ITEM, x: 6, y: 2 });
    let asc = lv.to_ascii("platformer");
    let parsed = level::parse_ascii_levels(&asc, "platformer").unwrap();
    let jv = parsed[0].to_json_value();
    let jp = level::parse_json_levels(&jv.to_string()).unwrap();
    let _ = level::parse_json_levels(&serde_json::Value::Array(vec![jv]).to_string()).unwrap();
    assert_eq!(jp[0].width, lv.width);
    assert!(level::parse_ascii_levels("", "platformer").is_err());
    assert!(level::parse_ascii_levels("abc\n", "platformer").is_err());
    let mut bad_l = lv.clone(); bad_l.start = (99, 99); bad_l.exit = (99, 99);
    for k in 0..17 { bad_l.entities.push(level::EntitySpawn { kind: 1, x: k, y: 5 }); }
    assert!(level::lint_levels(&[bad_l], "action-rpg").len() >= 3);
    let mut door_l = level::generate_campaign_level("action-rpg", 0, 1, 2, 1, 2);
    door_l.entities.retain(|e| e.kind != level::ENT_KEY);
    for t in &mut door_l.grid { if *t == art::MT_CHEST { *t = art::MT_EMPTY; } }
    door_l.set(1, 5, art::MT_DOOR);
    assert!(!level::lint_levels(&[door_l], "action-rpg").is_empty());
    let _ = level::parse_ascii_levels(&level::generate_campaign_level("action-rpg", 0, 2, 2, 1, 2).to_ascii("action-rpg"), "action-rpg").unwrap();
    assert!(level::parse_json_levels(r#"{"width":4,"height":14,"grid":[],"start":[0,0],"exit":[1,1]}"#).is_err());
    assert!(level::parse_json_levels(r#"{"width":16,"height":14,"grid":[0],"start":[0,0],"exit":[1,1]}"#).is_err());
}

#[test]
fn hardware_validate_preview_iteration_mcp_errors() {
    let bad_cgram = [0x8000u16, 0x0000, 0x0000, 0x0000];
    let hw = hardware::check_crt_safety(&bad_cgram, 2, 2);
    assert!(hw.checks.iter().any(|c| c.status == "fail"));
    assert!(hw.checks.iter().any(|c| c.status == "warn"));
    let rom_ok = vec![0u8; 262_144];
    assert!(hardware::flash_guide("fxpak_pro", &rom_ok, "lorom").is_ok());
    assert!(hardware::flash_guide("super_everdrive", &rom_ok, "lorom").is_ok());
    assert!(hardware::flash_guide("retrostage", &rom_ok, "lorom").is_ok());
    assert!(hardware::flash_guide("unknown", &rom_ok, "lorom").is_err());
    assert!(hardware::flash_guide("fxpak_pro", &[0u8; 1024], "lorom").unwrap().checks.iter().any(|c| c.status == "fail"));

    assert!(validate::validate_static(&[0u8; 1024], None, None).iter().any(|c| c.status == "fail"));
    let mut bad_rom = vec![0u8; 262_144];
    bad_rom[0x7FD5] = 0x30;
    let mut sp = spec::plan_from_idea("cat", Some(1));
    sp.mapper = "hirom".into();
    let vc = validate::validate_static(&bad_rom, None, Some(&sp));
    assert!(vc.iter().any(|c| c.name == "checksum" && c.status == "fail"));
    assert!(vc.iter().any(|c| c.name == "mapper_match" && c.status == "fail"));
    assert!(validate::detect_mapper(&[0u8; 10]).is_none());
    assert_eq!(validate::cpu_to_file_offset(0xC10010, "hirom"), 0x10010);
    assert_eq!(validate::cpu_to_file_offset(0x818010, "lorom"), 0x8010);

    let d = makesnes::make_private_temp_dir("ms_cov_misc").unwrap();
    let bad_p = d.join("bad.sfc");
    fs::write(&bad_p, &bad_rom).unwrap();
    assert!(iteration::inspect_rom(&bad_p, None).is_ok());
    let tiny = d.join("tiny.sfc");
    fs::write(&tiny, [1u8; 8]).unwrap();
    assert!(iteration::inspect_rom(&tiny, None).is_ok());
    assert!(preview::capture_preview(&bad_p, &d.join("o.bmp"), "bmp", "platformer", None, 1).is_err());

    assert!(mcp::resolve_in_root(&d, "", true).is_err());
    assert!(mcp::resolve_in_root(&d, "a\0b", false).is_err());
    assert!(mcp::resolve_in_root(&d, "../outside", false).is_err());
    assert!(mcp::handle_message(&d, "not json").unwrap().contains("-32700"));
    assert!(mcp::handle_message(&d, r#"{"jsonrpc":"2.0","id":1,"method":"unknown"}"#).unwrap().contains("-32601"));
    assert!(mcp::handle_message(&d, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"nope","arguments":{}}}"#).unwrap().contains("isError"));
    assert!(mcp::handle_message(&d, r#"{"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makesnes_build","arguments":{"output":"x.sfc"}}}"#).unwrap().contains("isError"));
    let _ = fs::remove_dir_all(&d);
}

#[test]
fn remaining_branch_coverage() {
    // lib::err_str
    assert_eq!(makesnes::err_str("boom"), "boom");

    // art.rs: pack_assets with full AssetOverrides
    let ov = png_import::AssetOverrides {
        player: vec![[1u8; 256]; 3],
        player_palette: Some([0x03E0u16; 16]),
        enemy: vec![[2u8; 256]; 3],
        flyer: vec![[3u8; 256]; 3],
        boss: Some([4u8; 1024]),
        item: Some([5u8; 256]),
        tiles: vec![None, Some([1u8; 256])],
        parallax: Some((vec![0u8; 8192], vec![0u8; 4096])),
    };
    let packed = art::pack_assets("emerald", "knight", &["slime".into(), "wisp".into()], "gem", Some(&ov), None).unwrap();
    assert_eq!(packed.bg2_chr.len(), 8192);
    let _ = art::pack_assets("emerald", "knight", &["slime".into(), "wisp".into()], "gem", Some(&png_import::AssetOverrides::default()), None).unwrap();

    // art_gen.rs: solid 4x4 opaque image hits all strip_chroma_bg bounds; <=15 colors avoids warning.
    let solid = png_import::RgbaImage {
        width: 4,
        height: 4,
        rgba: [10u8, 20, 30, 255].repeat(16),
    };
    let mut s2 = solid.clone();
    art_gen::strip_chroma_bg(&mut s2);
    assert!(art_gen::audit_sprite(&solid, 1).warnings.is_empty());
    let mut many = Vec::with_capacity(64 * 4);
    for i in 0..64u8 {
        many.extend_from_slice(&[i * 4, i.wrapping_mul(8), i.wrapping_mul(16), 255]);
    }
    let many_img = png_import::RgbaImage { width: 8, height: 8, rgba: many };
    assert!(!art_gen::audit_sprite(&many_img, 1).warnings.is_empty());

    // png_import.rs: empty dir (false branches) + out-of-bounds PNG dimensions.
    let d = makesnes::make_private_temp_dir("ms_cov_rem").unwrap();
    let empty_d = d.join("empty_assets");
    fs::create_dir_all(&empty_d).unwrap();
    let empty_ov = png_import::load_overrides(&empty_d).unwrap();
    assert!(empty_ov.player.is_empty() && empty_ov.boss.is_none());
    let wide_png = d.join("wide.png");
    make_png(&wide_png, 2049, 1, png::ColorType::Rgba, &vec![0u8; 2049 * 4]);
    assert!(png_import::load_png(&wide_png).is_err());

    // hardware.rs: short cgram slice (< 4) skips contrast check.
    let short_hw = hardware::check_crt_safety(&[], 8, 8);
    assert!(!short_hw.checks.iter().any(|c| c.name == "crt_contrast"));

    // level.rs: out-of-bounds set, MT_SWITCH ASCII export, parser errors, unreachable exit.
    let mut lv = level::generate_campaign_level("action-rpg", 0, 1, 2, 1, 2);
    lv.set(999, 999, 1);
    lv.set(3, 3, art::MT_SWITCH);
    assert!(lv.to_ascii("action-rpg").contains('S'));
    assert!(level::parse_ascii_levels(&vec!["...."; 14].join("\n"), "platformer").is_err());
    let mut jagged = vec![".".repeat(16); 14];
    jagged[1] = ".".repeat(15);
    assert!(level::parse_ascii_levels(&jagged.join("\n"), "platformer").is_err());
    let mut bad_ch = vec![".".repeat(16); 14];
    bad_ch[2] = "Z...............".into();
    assert!(level::parse_ascii_levels(&bad_ch.join("\n"), "platformer").is_err());
    let mut boxed = level::generate_campaign_level("action-rpg", 0, 1, 2, 1, 2);
    let (ex, ey) = (boxed.exit.0 as usize, boxed.exit.1 as usize);
    for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
        boxed.set((ex as isize + dx) as usize, (ey as isize + dy) as usize, art::MT_GROUND_TOP);
    }
    assert!(level::lint_levels(&[boxed], "action-rpg").iter().any(|i| i.message.contains("unreachable")));

    // mechanics.rs: enemy_behavior incompatibility without ability error first.
    let bad_eb = mechanics::Mechanics {
        enemy_behavior: Some(mechanics::EnemyBehavior::Guard),
        ..Default::default()
    };
    assert!(bad_eb.validate("platformer", false).is_err());

    // rules.rs: rules: None early return + explicit gravity.
    let mut sp_norules = spec::plan_from_idea("cat platformer", Some(1));
    sp_norules.rules = None;
    rules::validate_rules(&sp_norules).unwrap();
    sp_norules.rules = Some(rules::GameRules { gravity: Some(0x50), ..Default::default() });
    let mut r_inc = String::new();
    rules::emit_rules_inc(&mut r_inc, &sp_norules);
    assert!(r_inc.contains("RULE_GRAVITY = $50"));

    // spec.rs: citadel theme + >28 char title truncation + valid level_themes/None text fields.
    let cit = spec::plan_from_idea("citadel hero platformer", Some(1));
    assert_eq!(cit.theme, "citadel");
    let long_t = spec::plan_from_idea("supercalifragilisticexpialidocious quest", Some(1));
    assert_eq!(long_t.title.len(), 28);
    let mut valid_sp = cit.clone();
    valid_sp.level_themes = vec!["glacier".into()];
    valid_sp.story_line = None;
    valid_sp.ending_text = None;
    valid_sp.validate().unwrap();

    // story.rs: default_any_room, cutscene with flag_set: None, emit_story_asm with empty cutscenes/endings.
    let de: story::DialogueEntry = serde_json::from_str(r#"{"text":"hi"}"#).unwrap();
    assert_eq!(de.room, 0xFF);
    let mut st_sp = cit.clone();
    st_sp.cutscenes = vec![story::CutsceneBeat { after_level: 0, flag_req: None, speaker: None, song: None, flag_set: None, text: "x".into() }];
    let _ = story::analyze_story_graph(&st_sp);
    st_sp.cutscenes.clear();
    st_sp.endings.clear();
    let mut s_asm = String::new();
    story::emit_story_asm(&mut s_asm, &st_sp).unwrap();

    // build.rs: custom level with empty entities covers eb.push(0).
    let mut empty_ent_lv = level::generate_campaign_level("platformer", 0, 1, 2, 1, 2);
    empty_ent_lv.entities.clear();
    empty_ent_lv.has_boss = false;
    let built_empty = build::build_rom(&cit, Some(&[empty_ent_lv]), None, None, None).unwrap();
    assert_eq!(built_empty.rom.len(), 262_144);

    // validate.rs: real HiROM detect_mapper, unexpected map_mode, malformed sym & out-of-range CGRAM_DATA, mesen_command existing settings.json.
    let mut hi_sp = cit.clone();
    hi_sp.mapper = "hirom".into();
    let built_hi = build::build_rom(&hi_sp, None, None, None, None).unwrap();
    assert_eq!(validate::detect_mapper(&built_hi.rom), Some("hirom"));
    let mut bad_mode = vec![0u8; 262_144];
    bad_mode[0x7FD5] = 0x20;
    let dbg_misc = "sym\tid=1,name=\"NO_VAL\"\nsym\tid=2,name=\"CGRAM_DATA\",val=0x7FFFFF\n";
    let vc = validate::validate_static(&bad_mode, Some(dbg_misc), None);
    assert!(vc.iter().any(|c| c.name == "map_mode" && c.status == "fail"));
    let _ = validate::validate_static(&bad_mode, Some("sym\tid=1,name=\"OK\",val=0x8000\n"), None);
    let xdg = d.join("xdg");
    let _ = validate::mesen_command(Path::new("/bin/true"), Path::new("r.sfc"), Path::new("l.lua"), &xdg, 5);
    let _ = validate::mesen_command(Path::new("/bin/true"), Path::new("r.sfc"), Path::new("l.lua"), &xdg, 5);

    // mcp.rs: symlink write rejection + makesnes_build with spec, assets, levels (.txt & .json), music.
    #[cfg(unix)]
    {
        let target = d.join("real.sfc");
        let link = d.join("link.sfc");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(mcp::resolve_in_root(&d, "link.sfc", false).unwrap_err().contains("symlink"));
    }
    let sp_val = serde_json::to_value(&cit).unwrap();
    let spr_p = d.join("spr.png");
    make_png(&spr_p, 16, 16, png::ColorType::Rgba, &vec![128u8; 16 * 16 * 4]);
    let lvl_txt_p = d.join("lv.txt");
    fs::write(&lvl_txt_p, level::generate_campaign_level("platformer", 0, 1, 2, 1, 2).to_ascii("platformer")).unwrap();
    let lvl_json_p = d.join("lv.json");
    fs::write(&lvl_json_p, level::generate_campaign_level("platformer", 0, 1, 2, 1, 2).to_json_value().to_string()).unwrap();
    let mus_p = d.join("mus.json");
    fs::write(&mus_p, serde_json::to_string(&music::default_music_spec("platformer")).unwrap()).unwrap();
    let m1 = mcp::handle_message(
        &d,
        &serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makesnes_build","arguments":{
            "spec": sp_val, "assets": "spr.png", "levels": "lv.txt", "music": "mus.json", "output": "m1.sfc"
        }}})
        .to_string(),
    )
    .unwrap();
    assert!(!m1.contains("isError"), "{m1}");
    let m2 = mcp::handle_message(
        &d,
        &serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"makesnes_build","arguments":{
            "spec": sp_val, "levels": "lv.json", "output": "m2.sfc"
        }}})
        .to_string(),
    )
    .unwrap();
    assert!(!m2.contains("isError"), "{m2}");

    let _ = fs::remove_dir_all(&d);
}


#[test]
fn invalid_build_inputs_fail_before_assembly() {
    let sp = spec::plan_from_idea("platformer", Some(1));
    let valid = level::generate_campaign_level("platformer", 0, 1, 2, 1, 2);
    assert!(matches!(build::build_rom(&sp, Some(&[]), None, None, None), Err(e) if e.contains("level count")));
    let too_many = vec![valid.clone(); 17];
    assert!(matches!(build::build_rom(&sp, Some(&too_many), None, None, None), Err(e) if e.contains("level count")));
    let mut bad = valid.clone();
    bad.grid.clear();
    assert!(matches!(build::build_rom(&sp, Some(&[bad]), None, None, None), Err(e) if e.contains("invalid dimensions")));
    let mut bad = valid.clone();
    bad.grid[0] = 255;
    assert!(build::build_rom(&sp, Some(&[bad]), None, None, None).is_err());
    let mut bad = valid;
    bad.entities.push(level::EntitySpawn { kind: 255, x: 1, y: 1 });
    assert!(build::build_rom(&sp, Some(&[bad]), None, None, None).is_err());
    let dir = makesnes::make_private_temp_dir("ms_small_tiles").unwrap();
    make_png(&dir.join("tiles.png"), 16, 1, png::ColorType::Rgba, &[128; 64]);
    assert!(matches!(png_import::load_overrides(&dir), Err(e) if e.contains("16x16")));
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn mcp_rejects_unsafe_sidecars_and_asset_children() {
    let root = makesnes::make_private_temp_dir("ms_sidecar_root").unwrap();
    let outside = makesnes::make_private_temp_dir("ms_sidecar_outside").unwrap();
    let call = |name: &str, args: serde_json::Value| {
        let req = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":name,"arguments":args}});
        mcp::handle_message(&root, &req.to_string()).unwrap()
    };
    assert!(call("makesnes_build", serde_json::json!({"idea":"platformer","output":"same.dbg"})).contains("own debug"));
    fs::create_dir(root.join("assets")).unwrap();
    let _ = call("makesnes_build", serde_json::json!({"idea":"platformer","assets":"assets","output":"inside.sfc"}));
    #[cfg(unix)]
    {
        let sentinel = outside.join("sentinel.dbg");
        fs::write(&sentinel, b"unchanged").unwrap();
        std::os::unix::fs::symlink(&sentinel, root.join("escape.dbg")).unwrap();
        assert!(call("makesnes_build", serde_json::json!({"idea":"platformer","output":"escape.sfc"})).contains("symlink"));
        assert!(!root.join("escape.sfc").exists());
        fs::write(root.join("escape.sfc"), b"test").unwrap();
        assert!(call("makesnes_inspect", serde_json::json!({"rom":"escape.sfc"})).contains("escapes sandbox"));
        assert!(call("makesnes_validate", serde_json::json!({"rom":"escape.sfc"})).contains("escapes sandbox"));
        assert_eq!(fs::read(&sentinel).unwrap().as_slice(), b"unchanged");
        let img = outside.join("player.png");
        make_png(&img, 16, 16, png::ColorType::Rgba, &[128; 1024]);
        std::os::unix::fs::symlink(&img, root.join("assets/player.png")).unwrap();
        assert!(call("makesnes_build", serde_json::json!({"idea":"platformer","assets":"assets","output":"bad.sfc"})).contains("escapes sandbox"));
    }
    fs::remove_dir_all(root).unwrap();
    fs::remove_dir_all(outside).unwrap();
}

#[test]
fn native_stage_contracts_and_story_variants() {
    let mut sp = spec::plan_from_idea("platformer", Some(12));
    sp.levels = 3;
    sp.stage_overrides = vec![
        stage::StageOverride { stage: 1, pickup_goal: Some(0), drop_through: Some(true), enemy_hp: Some(3), ..Default::default() },
        stage::StageOverride { stage: 2, theme: Some("glacier".into()), pickup_goal: Some(1), ..Default::default() },
    ];
    sp.mechanics = Some(mechanics::Mechanics { objective: Some(mechanics::Objective::Collect(1)), ..Default::default() });
    assert_eq!(stage::resolve_stage_goal(&sp, 0), 0);
    assert_eq!(stage::resolve_stage_goal(&sp, 1), 1);
    assert_eq!(stage::resolve_stage_goal(&sp, 2), 1);
    assert_eq!(stage::resolve_enemy_hp(&sp, 0), 3);
    assert!(stage::resolve_drop_through(&sp, 0));
    sp.validate().unwrap();
    let mut bad = sp.clone();
    bad.stage_overrides.push(bad.stage_overrides[0].clone());
    assert!(bad.validate().unwrap_err().contains("duplicate"));
    bad = sp.clone(); bad.stage_overrides[0].pickup_goal = Some(100);
    assert!(bad.validate().unwrap_err().contains("pickup_goal"));
    bad = sp.clone(); bad.stage_overrides[0].enemy_hp = Some(0);
    assert!(bad.validate().unwrap_err().contains("enemy_hp"));
    bad = sp.clone(); bad.genre = "action-rpg".into(); bad.mechanics = None;
    assert!(bad.validate().unwrap_err().contains("drop_through"));
    bad = sp.clone(); bad.stage_overrides[1].pickup_goal = Some(99);
    assert!(matches!(build::build_rom(&bad, None, None, None, None), Err(e) if e.contains("authored pickups")));
    let one = level::generate_campaign_level("platformer", 0, 3, 2, 12, 2);
    assert!(matches!(build::build_rom(&sp, Some(&[one]), None, None, None), Err(e) if e.contains("built campaign")));
    let ov = png_import::AssetOverrides { player_palette: Some([0; 16]), ..Default::default() };
    let b = build::build_rom(&sp, None, None, Some(&ov), None).unwrap();
    let symbols = validate::parse_dbg_symbols(&b.dbg);
    let off = validate::cpu_to_file_offset(symbols["CGRAM_STAGE_1"], "lorom");
    assert_eq!(&b.rom[off + 256..off + 288], &[0;32]);
    assert_ne!(&b.rom[off..off + 256], &b.rom[validate::cpu_to_file_offset(symbols["CGRAM_DATA"], "lorom")..][..256]);
    let mut st = sp.clone();
    st.cutscenes = serde_json::from_value(serde_json::json!([
        {"after_level":0,"flag_set":4,"text":"Intro"},
        {"after_level":1,"flag_req":4,"text":"Branch"},
        {"after_level":1,"text":"Fallback"},
        {"after_level":1,"flag_req":9,"text":"Shadowed"},
        {"after_level":2,"flag_req":9,"text":"Missing"}
    ])).unwrap();
    assert!(story::analyze_story_graph(&st).iter().any(|i| i.message.contains("shadowed")));
    assert!(story::analyze_story_graph(&st).iter().any(|i| i.message.contains("no earlier source")));
    let mut data = String::new();
    story::emit_story_asm(&mut data, &st).unwrap();
    assert!(data.contains("CS_FREQ: .byte $FF, $04, $FF, $09, $09"));
    st.cutscenes[0].flag_req = Some(128);
    assert!(story::validate_story(&st).unwrap_err().contains("flag_req"));
    st.cutscenes[0].flag_req = None;
    st.genre = "action-rpg".into();
    st.dialogues = serde_json::from_value(serde_json::json!([{"flag_set":9,"text":"Source"}])).unwrap();
    assert!(!story::analyze_story_graph(&st).iter().any(|i| i.message.contains("no earlier source")));
}

#[test]
fn enemy_precedence_and_deterministic_layouts() {
    use mechanics::EnemyBehavior::*;
    let mut sp = spec::plan_from_idea("platformer", Some(5));
    for (behavior, kind) in [(Walker, level::ENT_WALKER), (Flyer, level::ENT_FLYER),
        (Jumper, level::ENT_JUMPER), (Turret, level::ENT_TURRET),
        (Patrol, level::ENT_WALKER), (Wisp, level::ENT_FLYER), (Guard, level::ENT_JUMPER)] {
        sp.mechanics = Some(mechanics::Mechanics { enemy_behavior: Some(behavior), ..Default::default() });
        assert_eq!(stage::resolve_enemy_kind(&sp, 0), kind);
    }
    sp.stage_overrides = vec![stage::StageOverride { stage: 1, enemy_behavior: Some(Flyer), ..Default::default() }];
    assert_eq!(stage::resolve_enemy_kind(&sp, 0), level::ENT_FLYER);
    for rooms in 1..=4 {
        for seed in 0..6 {
            let a = level::generate_campaign_level("action-rpg", 2, 3, 2, seed, rooms);
            assert_eq!(a, level::generate_campaign_level("action-rpg", 2, 3, 2, seed, rooms));
            assert_eq!(a.width, rooms as usize * 16);
            assert_eq!(a.entities.iter().filter(|e| e.kind == level::ENT_BOSS).count(), 1);
            assert!(level::lint_levels(std::slice::from_ref(&a), "action-rpg").is_empty());
            assert_ne!(a.grid, level::generate_campaign_level("action-rpg", 2, 3, 2, seed+1, rooms).grid);
            assert!(a.entities.iter().all(|e| a.get(e.x as usize, e.y as usize) == art::MT_EMPTY));
        }
    }
    for stage in 0..4 {
        let a = level::generate_campaign_level("platformer", stage, 4, 8, 1, 2);
        assert_eq!(a, level::generate_campaign_level("platformer", stage, 4, 8, 1, 2));
        for x in 0..a.width-2 {
            assert!((x..x+3).any(|col| a.get(col, 11) != art::MT_EMPTY));
        }
    }
}

#[test]
fn shmup_planning_and_flight_level_contract() {
    let mut sp = spec::plan_from_idea("shmup courier", Some(7));
    assert_eq!(sp.genre, "shmup");
    assert_eq!(sp.theme, "starfield");
    assert_eq!(sp.player.sprite, "ship");
    sp.validate().unwrap();
    sp.mechanics = Some(mechanics::Mechanics { enemy_behavior: Some(mechanics::EnemyBehavior::Turret), ..Default::default() });
    sp.validate().unwrap();
    let mut lv = level::generate_campaign_level("shmup", 1, 2, 8, 12, 2);
    assert!(lv.has_boss);
    assert!(level::validate_shmup_level(&lv, 1).is_ok());
    let original = lv.clone();
    lv.start = (16, 7);
    assert!(level::validate_shmup_level(&lv, 0).is_err());
    lv = original.clone();
    lv.entities[0].y = 1;
    assert!(level::validate_shmup_level(&lv, 0).is_err());
    lv = original.clone();
    lv.has_boss = false;
    assert!(level::validate_shmup_level(&lv, 0).is_err());
    lv = original.clone();
    lv.grid[0] = art::MT_GROUND_TOP;
    assert!(level::validate_shmup_level(&lv, 0).is_err());
    lv = original;
    assert!(level::validate_shmup_level(&lv, 99).is_err());
    let short = level::generate_campaign_level("shmup", 0, 2, 2, 3, 2);
    assert!(!short.has_boss);
    assert!(level::validate_shmup_level(&short, 1).is_ok());
    let mut bad = short;
    bad.start = (16, 7);
    assert!(matches!(build::build_rom(&sp, Some(&[bad]), None, None, None), Err(e) if e.contains("shmup requires width")));
    let (chr, map) = art::build_bg2_starfield();
    assert_eq!((chr.len(), map.len()), (8192, 4096));
    assert_ne!(art::builtin_sprite_16("ship", 0), art::builtin_sprite_16("ship", 1));
    assert_ne!(art::builtin_sprite_16("drone", 0), art::builtin_sprite_16("skimmer", 0));
}

#[test]
fn boss_authoring_rejects_ambiguous_gate() {
    let mut sp = spec::plan_from_idea("platformer", Some(7));
    sp.levels = 1;
    let mut lv = level::generate_campaign_level("platformer", 0, 1, 2, 7, 2);
    let boss = lv.entities.iter().find(|e| e.kind == level::ENT_BOSS).unwrap().clone();
    lv.entities.push(boss.clone());
    assert!(matches!(build::build_rom(&sp, Some(&[lv.clone()]), None, None, None), Err(e) if e.contains("exactly one in-pool boss")));
    lv.entities = vec![level::EntitySpawn { kind: level::ENT_WALKER, x: 4, y: 8 }; 16];
    lv.entities.push(boss);
    assert!(matches!(build::build_rom(&sp, Some(&[lv.clone()]), None, None, None), Err(e) if e.contains("exactly one in-pool boss")));
    lv.has_boss = false;
    lv.entities[16] = lv.entities[0].clone();
    assert!(level::lint_levels(std::slice::from_ref(&lv), "platformer").iter().any(|i| i.severity == "error" && i.message.contains("active slot limit")));
    assert!(matches!(build::build_rom(&sp, Some(&[lv]), None, None, None), Err(e) if e.contains("active slot limit is 16")));
}

#[test]
fn mode7_track_authoring_contract() {
    use makesnes::race;
    let mut sp = spec::plan_from_idea("mode7 racer", Some(8));
    assert_eq!(sp.genre, "mode7-racer");
    assert_eq!(sp.player.sprite, "car");
    sp.validate().unwrap();
    assert_eq!(race::time_limit(&sp, 0, 64), 384);
    sp.rules = Some(rules::GameRules { difficulty: Some("easy".into()), ..Default::default() });
    assert_eq!(race::time_limit(&sp, 0, 64), 448);
    sp.rules.as_mut().unwrap().difficulty = Some("hard".into());
    assert_eq!(race::time_limit(&sp, 0, 64), 320);
    sp.stage_overrides = vec![stage::StageOverride { stage: 1, race_time_limit: Some(420), ..Default::default() }];
    assert_eq!(race::time_limit(&sp, 0, 64), 420);
    sp.validate().unwrap();
    sp.stage_overrides[0].race_time_limit = Some(179);
    assert!(sp.validate().unwrap_err().contains("race_time_limit"));
    let mut platform = spec::plan_from_idea("platformer", Some(8));
    platform.stage_overrides = vec![stage::StageOverride { stage: 1, race_time_limit: Some(420), ..Default::default() }];
    assert!(platform.validate().unwrap_err().contains("race_time_limit"));
    sp.stage_overrides.clear();
    sp.rules = None;
    let valid = level::generate_campaign_level("mode7-racer", 2, 3, 8, 8, 2);
    let track = race::compile_track(&valid).unwrap();
    assert_eq!(track.flags[0], 2);
    assert_eq!(track.flags[127], 2);
    assert!(track.flags.contains(&1));
    assert_eq!(level::parse_ascii_levels(&valid.to_ascii("mode7-racer"), "mode7-racer").unwrap()[0], valid);
    let mirrored = race::generate(2, 8, 9);
    assert_ne!(valid.grid, mirrored.grid);
    let short = race::generate(0, 2, 8);
    let track = race::compile_track(&short).unwrap();
    assert_eq!(track.centers[127], track.centers[31]);
    assert_eq!(race::road_tiles().len(), 512);
    assert_eq!(race::perspective().last(), Some(&0));
    let mut bad = short.clone();
    bad.start.0 = 1;
    assert!(race::compile_track(&bad).is_err());
    assert!(matches!(build::build_rom(&sp, Some(&[bad]), None, None, None), Err(e) if e.contains("racer requires")));
    let mut bad = short.clone();
    bad.set(1, 2, art::MT_DECOR_ARCH);
    assert!(race::compile_track(&bad).is_err());
    let mut bad = short.clone();
    bad.set(1, 0, art::MT_BRICK);
    assert!(race::compile_track(&bad).is_err());
    let mut bad = short.clone();
    bad.set(1, 7, art::MT_EMPTY);
    assert!(race::compile_track(&bad).is_err());
    bad.set(1, 3, art::MT_DECOR_ARCH);
    assert!(race::compile_track(&bad).is_err());
    sp.mechanics = Some(mechanics::Mechanics::default());
    assert!(sp.validate().is_err());
    sp.mechanics = None;
    sp.rules = Some(rules::GameRules { player_hp: Some(3), ..Default::default() });
    assert!(sp.validate().is_err());
    assert_ne!(art::builtin_sprite_16("car", 0), art::builtin_sprite_16("car", 2));
}

#[test]
fn key_budget_and_level_topology_diagnostics() {
    let mut lv = level::Level {
        width: 16, height: 14, grid: vec![art::MT_GROUND_TOP; 16 * 14],
        start: (2, 7), exit: (13, 7), has_boss: false,
        entities: vec![level::EntitySpawn { kind: level::ENT_KEY, x: 3, y: 7 }],
    };
    for x in 1..15 { lv.set(x, 7, art::MT_EMPTY); }
    lv.set(13, 7, art::MT_EXIT);
    lv.set(5, 7, art::MT_DOOR);
    lv.set(10, 7, art::MT_DOOR);
    lv.set(12, 7, art::MT_ITEM);
    let issues = level::lint_levels(std::slice::from_ref(&lv), "action-rpg");
    assert!(issues.iter().any(|i| i.message.contains("exit portal may be unreachable")));
    // A chest is a genuine native key source, not just a pickup.
    lv.set(8, 7, art::MT_CHEST);
    assert!(level::lint_levels_with_goals(std::slice::from_ref(&lv), "action-rpg", &[2]).is_empty());
    // Key behind its own lock: simply counting all keys is insufficient.
    let mut trapped = lv.clone();
    trapped.entities[0].x = 7;
    let issues = level::lint_levels(&[trapped], "action-rpg");
    assert!(issues.iter().any(|i| i.message.contains("key or boss spawn")));
    assert!(issues.iter().any(|i| i.message.contains("unreachable from start")));
    // One key can open either an optional treasure gate or the exit gate,
    // but cannot satisfy the quota AND reach the exit in a single route.
    lv.set(5, 7, art::MT_EMPTY);
    lv.set(8, 7, art::MT_EMPTY);
    lv.set(12, 7, art::MT_EMPTY);
    lv.set(4, 6, art::MT_DOOR);
    lv.set(4, 5, art::MT_ITEM);
    assert!(level::lint_levels(std::slice::from_ref(&lv), "action-rpg").is_empty());
    let issues = level::lint_levels_with_goals(&[lv.clone()], "action-rpg", &[1]);
    assert!(issues.iter().any(|i| i.message.contains("at most 0 pickups")));
    lv.set(3, 6, art::MT_CHEST);
    assert!(level::lint_levels_with_goals(&[lv.clone()], "action-rpg", &[2]).is_empty());

    // A pathological optional-door map must terminate with an honest warning.
    lv.grid.fill(art::MT_EMPTY);
    lv.set(13, 7, art::MT_EXIT);
    for x in 1..=11 {
        lv.set(x, 3, art::MT_DOOR);
        lv.set(x, 5, art::MT_CHEST);
    }
    assert!(level::lint_levels(&[lv.clone()], "action-rpg").iter().any(|i| i.message.contains("inconclusive")));
    lv.grid.pop();
    assert!(level::lint_levels(&[lv], "action-rpg").iter().any(|i| i.severity == "error"));

    let mut plat = level::generate_campaign_level("platformer", 0, 2, 2, 8, 2);
    for x in 4..8 { for y in 0..14 { plat.set(x, y, art::MT_EMPTY); } }
    plat.set(plat.exit.0 as usize, plat.exit.1 as usize, art::MT_EMPTY);
    let issues = level::lint_levels(&[plat], "platformer");
    assert!(issues.iter().any(|i| i.message.contains("bottomless gap")));
    assert!(issues.iter().any(|i| i.message.contains("no exit metatile")));
}

#[test]
fn generated_levels_have_teaching_routes_and_valid_markers() {
    for stage in 0..4 {
        for seed in 0..16 {
            for rooms in 1..=4 {
                let lv = level::generate_campaign_level("action-rpg", stage, 4, 2, seed, rooms);
                let doors = lv.grid.iter().filter(|&&t| t == art::MT_DOOR).count();
                assert_eq!(doors, if stage == 0 { 0 } else { rooms as usize - 1 });
                assert_eq!(lv.entities.iter().filter(|e| e.kind == level::ENT_KEY).count(), doors);
                assert!(level::lint_levels_with_goals(std::slice::from_ref(&lv), "action-rpg", &[1]).is_empty());
            }
            for screens in 2..=8 {
                let lv = level::generate_campaign_level("platformer", stage, 4, screens, seed, 2);
                assert!(lv.entities.len() <= 16);
                assert!(lv.grid.chunks_exact(lv.width).nth(10).unwrap().contains(&art::MT_ITEM));
                assert!(level::lint_levels(std::slice::from_ref(&lv), "platformer").is_empty());
                assert!(lv.entities.iter().all(|e| lv.get(e.x as usize, e.y as usize) == art::MT_EMPTY));
                let parsed = level::parse_ascii_levels(&lv.to_ascii("platformer"), "platformer").unwrap();
                assert_eq!(parsed[0].grid, lv.grid);
            }
        }
    }
    let mut lv = level::generate_campaign_level("platformer", 0, 2, 2, 1, 2);
    // Authored bricks remain supported even when the new generator favors
    // one-way ledges and question blocks for optional aerial routes.
    lv.set(5, 5, art::MT_BRICK);
    let text = lv.to_ascii("platformer");
    assert_eq!(level::parse_ascii_levels(&text, "platformer").unwrap()[0].get(5, 5), art::MT_BRICK);
    for (bad, msg) in [
        (text.replace('P', "."), "missing P"),
        (text.replace('X', "."), "missing X"),
        (text.replacen('.', "P", 1), "multiple P"),
        (text.replacen('.', "X", 1), "multiple X"),
    ] {
        assert!(matches!(level::parse_ascii_levels(&bad, "platformer"), Err(e) if e.contains(msg)));
    }
}

#[test]
fn rpg_progression_authoring_and_switch_topology() {
    use stage::Relic::*;
    let mut sp = spec::plan_from_idea("action-rpg", Some(1));
    sp.levels = 2;
    let mut lv = level::Level {
        width: 16, height: 14, grid: vec![art::MT_GROUND_TOP; 16 * 14],
        start: (2, 7), exit: (13, 7), entities: vec![], has_boss: false,
    };
    for x in 1..15 { lv.set(x, 7, art::MT_EMPTY); }
    lv.set(13, 7, art::MT_EXIT);
    lv.set(3, 7, art::MT_RUNE);
    lv.set(4, 7, art::MT_BLADE);
    lv.set(5, 7, art::MT_WARD);
    lv.set(6, 7, art::MT_SHRINE);
    lv.set(7, 7, art::MT_SWITCH);
    lv.set(8, 7, art::MT_SEAL);
    let roundtrip = level::parse_ascii_levels(&lv.to_ascii("action-rpg"), "action-rpg").unwrap();
    assert_eq!(roundtrip[0].grid, lv.grid);
    sp.stage_overrides = vec![stage::StageOverride { stage: 1, required_relics: vec![Rune, Blade, Ward], ..Default::default() }];
    assert!(stage::validate_stage_overrides(&sp).is_err());
    assert!(stage::validate_progression_levels(&sp, &[lv.clone()]).is_err());
    let m = mechanics::Mechanics { progression: Some(true), ..Default::default() };
    assert!(m.validate("platformer", false).is_err());
    m.validate("action-rpg", false).unwrap();
    sp.mechanics = Some(m);
    let mut inc = String::new();
    mechanics::Mechanics::emit_inc(&mut inc, sp.mechanics.as_ref());
    assert!(inc.contains("MECH_PROGRESSION = 1"));
    stage::validate_stage_overrides(&sp).unwrap();
    assert_eq!(stage::resolve_relic_goal(&sp, 0), 7);
    assert_eq!(stage::resolve_relic_goal(&sp, 1), 0);
    assert!(stage::validate_progression_levels(&sp, &[lv.clone()]).is_ok());
    assert!(level::lint_levels(&[lv.clone()], "action-rpg").is_empty());
    sp.stage_overrides[0].required_relics.push(Rune);
    assert!(stage::validate_stage_overrides(&sp).is_err());
    assert_eq!(sp.stage_overrides[0].required_relics.pop(), Some(Rune));
    let mut blocked = lv.clone();
    blocked.set(7, 7, art::MT_EMPTY);
    blocked.set(9, 7, art::MT_SWITCH);
    blocked.set(5, 7, art::MT_EMPTY);
    blocked.set(10, 7, art::MT_WARD);
    assert!(level::lint_levels(&[blocked], "action-rpg").iter().any(|i| i.message.contains("relic may be unreachable")));
    let mut bad = lv.clone();
    bad.set(7, 7, art::MT_SWITCH_ON);
    let text = bad.to_ascii("action-rpg");
    let parsed = level::parse_ascii_levels(&text, "action-rpg").unwrap();
    assert!(stage::validate_progression_levels(&sp, &parsed).is_err());
    let mut later = lv.clone();
    for x in 3..=8 { later.set(x, 7, art::MT_EMPTY); }
    sp.stage_overrides.push(stage::StageOverride { stage: 2, required_relics: vec![Rune], ..Default::default() });
    assert!(stage::validate_progression_levels(&sp, &[lv.clone(), later.clone()]).is_ok());
    sp.stage_overrides[0].required_relics.clear();
    assert!(stage::validate_progression_levels(&sp, &[lv, later]).unwrap_err().contains("offered locally"));
}

#[test]
fn generated_progression_campaign_contracts() {
    use makesnes::campaign;
    // Seed, length and room-count matrix: each stage must have a genuine
    // route with its native relic and shard gates, not a metadata-only goal.
    for seed in 0..8 {
        for count in [1, 2, 3, 6] {
            for rooms in 1..=4 {
                let mut sp = spec::plan_from_idea("relic dungeon rpg", Some(seed));
                sp.levels = count;
                sp.room_cols = Some(rooms);
                let (effective, maps) = campaign::generate(&sp).unwrap();
                let (repeat, again) = campaign::generate(&sp).unwrap();
                assert_eq!(maps, again);
                assert_eq!(serde_json::to_value(&effective).unwrap(), serde_json::to_value(&repeat).unwrap());
                let mut inventory = 0;
                for (i, lv) in maps.iter().enumerate() {
                    let required = stage::resolve_relic_goal(&effective, i);
                    let goal = stage::resolve_stage_goal(&effective, i);
                    assert_eq!(required, if i+1 == count as usize || i >= 2 { 7 } else if i == 1 { 3 } else { 1 });
                    assert!(level::rpg_exit_route(lv, required & !inventory, goal));
                    inventory |= required;
                    assert_eq!(lv.width, rooms as usize * 16);
                    assert!(lv.entities.len() <= 16);
                    assert!(lv.entities.iter().all(|e| lv.get(e.x as usize, e.y as usize) == art::MT_EMPTY));
                    assert!(lv.grid.contains(&art::MT_SHRINE));
                    assert!(lv.grid.contains(&art::MT_DOOR), "optional chest/key cache absent");
                    assert_eq!(lv.grid.contains(&art::MT_SEAL), i > 0 || count == 1);
                    assert_eq!(lv.has_boss, i+1 == count as usize);
                    assert!(level::lint_levels_with_goals(std::slice::from_ref(lv), "action-rpg", &[goal]).is_empty());
                    assert_eq!(stage::resolve_enemy_hp(&effective, i), 1+i.min(2) as u8);
                }
                assert_eq!(inventory, 7);
                assert!(effective.cutscenes.len() <= story::MAX_CUTSCENES);
            }
        }
    }

    // Authored rules, themes and story remain authoritative.
    let mut sp = spec::plan_from_idea("citadel relic quest", Some(u64::MAX));
    sp.mapper = "hirom".into();
    sp.levels = 32;
    sp.room_cols = Some(4);
    sp.story_line = None;
    sp.npc_text = None;
    sp.ending_text = None;
    sp.level_themes = vec!["emerald".into(), "volcano".into()];
    let m = sp.mechanics.as_mut().unwrap();
    m.objective = Some(mechanics::Objective::Collect(1));
    m.enemy_behavior = Some(mechanics::EnemyBehavior::Guard);
    sp.stage_overrides = vec![stage::StageOverride {
        stage: 1, required_relics: vec![stage::Relic::Ward], pickup_goal: Some(2),
        theme: Some("glacier".into()), enemy_hp: Some(5), enemy_behavior: Some(mechanics::EnemyBehavior::Wisp),
        ..Default::default()
    }];
    sp.cutscenes = serde_json::from_value(serde_json::json!([{"after_level":0,"text":"An authored beginning."}])).unwrap();
    let (effective, levels) = campaign::generate(&sp).unwrap();
    assert_eq!(levels.len(), 32);
    assert_eq!(effective.cutscenes, sp.cutscenes);
    assert_eq!(effective.stage_overrides[0], sp.stage_overrides[0]);
    assert_eq!(stage::resolve_stage_goal(&effective, 1), 1);
    assert_eq!(stage::resolve_stage_theme(&effective, 1), "volcano");
    assert_eq!(stage::resolve_stage_theme(&effective, 31), "sanctuary");
    assert_eq!(stage::resolve_enemy_kind(&effective, 1), level::ENT_JUMPER);
    assert!(effective.story_line.is_some() && effective.npc_text.is_some() && effective.ending_text.is_some());
    sp.stage_overrides[0].pickup_goal = Some(99);
    assert!(campaign::generate(&sp).unwrap_err().contains("no proven route"));
    let standard = spec::plan_from_idea("classic action-rpg", Some(9));
    let (same, maps) = campaign::generate(&standard).unwrap();
    assert_eq!(serde_json::to_value(&standard).unwrap(), serde_json::to_value(&same).unwrap());
    assert_eq!(maps[0], level::generate_campaign_level("action-rpg", 0, 3, 4, 9, 2));
}

#[test]
fn relic_gates_and_pickups_require_one_joint_route() {
    let mut lv = level::Level {
        width: 16, height: 14, grid: vec![art::MT_GROUND_TOP; 16 * 14],
        start: (2, 7), exit: (13, 7), has_boss: false,
        entities: vec![level::EntitySpawn { kind: level::ENT_KEY, x: 3, y: 7 }],
    };
    for x in 1..15 { lv.set(x, 7, art::MT_EMPTY); }
    lv.set(13, 7, art::MT_EXIT);
    lv.set(9, 7, art::MT_DOOR);
    lv.set(4, 6, art::MT_DOOR);
    lv.set(4, 5, art::MT_RUNE);
    lv.set(12, 7, art::MT_ITEM);
    assert!(level::rpg_exit_route(&lv, 0, 1));
    assert!(!level::rpg_exit_route(&lv, 1, 1));
    lv.set(3, 6, art::MT_CHEST);
    assert!(level::rpg_exit_route(&lv, 1, 2));

    lv.grid.fill(art::MT_EMPTY);
    lv.set(13, 7, art::MT_EXIT);
    for x in 1..=11 {
        lv.set(x, 3, art::MT_DOOR);
        lv.set(x, 5, art::MT_CHEST);
    }
    assert!(!level::rpg_exit_route(&lv, 0, 0), "truncated search must not certify a route");
}

#[test]
fn quality_evidence_and_replay_compression() {
    use makesnes::{quality, validate::{RecordedRun, ReplayMetrics, ReplaySample, ReplaySpec}};
    let mut m = ReplayMetrics {
        reached_state: 3, timing_instrumented: true, rendered_updates: 350,
        max_rendered_logic_cycles: 100_000, max_nmi_cycles: 10_000,
        spc_heartbeat: 1, spc_heartbeat_changes: 10, spc_kon_count: 1, bg_mode: 1,
        stage_updates: vec![100, 200], ..Default::default()
    };
    let first = ReplaySample { state: 1, frame: 8, hp: 5, mp: 4, lives: 3, ..Default::default() };
    let second = ReplaySample { px: 32, frame: 12, ..first.clone() };
    let next = ReplaySample { level: 1, frame: 16, ..second.clone() };
    let win = ReplaySample { state: 3, frame: 20, ..next.clone() };
    let samples = vec![first.clone(), second.clone(), next.clone(), win.clone()];
    let mut q = quality::analyze(&m, &samples, 2).unwrap();
    assert!(q.accepted && q.completed && q.hardware_ok);
    assert_eq!(q.completion_frame, Some(20));
    assert_eq!(q.score, 100);
    assert_eq!(q.stages[0].unique_tiles, 2);
    assert_eq!(q.stages[1].min_hp, Some(5));
    let run = RecordedRun {
        metrics: m.clone(), samples: samples.clone(), assertions: vec![],
        replay: ReplaySpec { frames: 20, inputs: vec![], inputs_p2: vec![], sample_every: 4, assertions: vec![] },
    };
    assert!(quality::verify_recording(&mut q, &run, &m, &samples));
    let edge = ReplayMetrics { spc_heartbeat_changes: 11, ..m.clone() };
    assert!(quality::verify_recording(&mut q, &run, &edge, &samples));
    let early_edge = ReplayMetrics { spc_heartbeat_changes: 9, ..m.clone() };
    assert!(quality::verify_recording(&mut q, &run, &early_edge, &samples));
    for count in [0, 8, 12] {
        let mut rejected = quality::analyze(&m, &samples, 2).unwrap();
        let audio_drift = ReplayMetrics { spc_heartbeat_changes: count, ..m.clone() };
        assert!(!quality::verify_recording(&mut rejected, &run, &audio_drift, &samples));
    }
    let inactive = RecordedRun {
        metrics: ReplayMetrics { spc_heartbeat_changes: 0, ..m.clone() },
        samples: samples.clone(), assertions: vec![], replay: run.replay.clone(),
    };
    let mut rejected = quality::analyze(&m, &samples, 2).unwrap();
    assert!(!quality::verify_recording(&mut rejected, &inactive, &edge, &samples));
    assert!(!quality::verify_recording(&mut q, &run, &m, &samples[..3]));
    assert!(!q.accepted && q.findings[0].contains("Independent"));
    let differing_metrics = ReplayMetrics { frames_run: m.frames_run + 1, ..m.clone() };
    let mut differing_samples = samples.clone();
    differing_samples[0].hp = 1;
    assert!(!quality::verify_recording(&mut q, &run, &differing_metrics, &differing_samples));
    assert!(q.findings.iter().any(|f| f.contains("Pilot metrics")));
    assert!(q.findings.iter().any(|f| f.contains("First differing sample")));
    assert!(quality::analyze(&m, &samples, 0).is_err());
    assert!(quality::analyze(&m, &samples, 33).is_err());
    m.reached_state = 4;
    m.lag_total = 1;
    m.stage_updates = vec![2000];
    let stalled = ReplaySample { frame: 450, hp: 1, lives: 0, ..first.clone() };
    let worse = ReplaySample { frame: 800, ..stalled.clone() };
    let resumed = ReplaySample { frame: 810, px: 80, ..worse.clone() };
    let dialogue = ReplaySample { frame: 1000, dialog_open: 1, ..resumed.clone() };
    let resumed_after_dialogue = ReplaySample { frame: 1200, ..resumed.clone() };
    let bad = quality::analyze(&m, &[first, stalled, worse, resumed, dialogue, resumed_after_dialogue], 2).unwrap();
    assert!(!bad.accepted && !bad.completed && !bad.hardware_ok);
    assert!(bad.score < 60);
    assert_eq!(bad.stages[0].longest_stall_frames, 792);
    assert_eq!(bad.stages[0].lives_lost, 3);
    assert_eq!(bad.stages[0].damage_events, 1);
    assert_eq!(bad.stages[0].min_hp, Some(1));
    assert_eq!(bad.stages[1].observed_samples, 0);
    assert_eq!(bad.stages[1].min_hp, None);
    for finding in ["victory", "Native timing", "pacing", "without movement", "missing native", "below 60"] {
        assert!(bad.findings.iter().any(|f| f.contains(finding)), "{finding}");
    }
    let spans = validate::compress_controller(&[(0, 0), (1, 2), (2, 2), (4, 2), (5, 2049)]);
    assert_eq!(spans.len(), 3);
    assert_eq!((spans[0].start, spans[0].end), (1, 2));
    assert_eq!(spans[1].start, 4);
    assert_eq!(spans[2].buttons, vec!["a", "right"]);
}

#[test]
fn bounded_seed_sweep_rejects_invalid_designs() {
    use makesnes::quality;
    let mut sp = spec::plan_from_idea("relic dungeon RPG", Some(u64::MAX));
    assert!(quality::sweep(&sp, 0, 120).is_err());
    assert!(quality::sweep(&sp, 9, 120).is_err());
    assert!(quality::sweep(&sp, 1, 119).is_err());
    assert!(quality::sweep(&sp, 1, 7201).is_err());
    assert!(quality::sweep(&spec::GameSpec::default(), 1, 120).is_err());
    sp.levels = 0;
    assert!(quality::sweep(&sp, 1, 120).is_err());
    sp.levels = 2;
    sp.stage_overrides = vec![stage::StageOverride { stage: 1, pickup_goal: Some(99), ..Default::default() }];
    let report = quality::sweep(&sp, 2, 120).unwrap();
    assert!(report.selected_seed.is_none());
    assert_eq!(report.candidates.iter().map(|c| c.seed).collect::<Vec<_>>(), vec![0, u64::MAX]);
    assert!(report.candidates.iter().all(|c| c.error.as_ref().unwrap().contains("no proven route") && !c.replay_verified));
    let dir = makesnes::make_private_temp_dir("ms_sweep_mcp").unwrap();
    let call = |args: serde_json::Value| {
        let req = serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/call","params":{"name":"makesnes_sweep","arguments":args}});
        serde_json::from_str::<serde_json::Value>(&mcp::handle_message(&dir, &req.to_string()).unwrap()).unwrap()
    };
    let r = call(serde_json::json!({"spec": sp}));
    let data: serde_json::Value = serde_json::from_str(r["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert!(data["selected_seed"].is_null());
    assert_eq!(data["candidates"].as_array().unwrap().len(), 3);
    let r = call(serde_json::json!({"spec": sp, "seeds": 1, "frames": 120}));
    assert!(r["result"]["content"][0]["text"].as_str().unwrap().contains("no proven route"));
    for args in [serde_json::json!({"spec": sp, "seeds": 4294967297u64}), serde_json::json!({"spec": sp, "frames": -1})] {
        let r = call(args);
        assert!(r.to_string().contains("must be an integer"), "{r}");
    }
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn v020_contract_and_audit_coverage() {
    // Mono SPC700 compile_spc_with_pan centers chan_voll and chan_volr.
    let cm = music::compile_music(&music::default_music_spec("platformer"), Some(false)).unwrap();
    let mono = spc::compile_spc_with_pan(&cm, false, 0, false).unwrap();
    let song_data = &mono.chunks[2].data;
    assert_eq!(&song_data[0x86..0x8C], &song_data[0x8C..0x92]);

    // audit_spec uses pack_assets_for_genre (mode7-racer reports 224 OBJ tiles, stereo_pan, sprite_budget).
    let racer = spec::plan_from_idea("mode7 racer", Some(1));
    let audited = iteration::audit_spec(&racer).unwrap();
    assert_eq!(audited["vram"]["obj_tiles_used"].as_u64(), Some(224));
    assert_eq!(audited["vram"]["sprite_budget"].as_u64(), Some(128));
    assert_eq!(audited["spc700"]["stereo_pan"].as_bool(), Some(true));

    // tile_budget enforcement in build_rom and audit_spec.
    let mut tiny_budget = spec::plan_from_idea("platformer", Some(1));
    tiny_budget.tile_budget = 1;
    assert!(iteration::audit_spec(&tiny_budget).unwrap_err().contains("tile_budget"));
    assert!(build::build_rom(&tiny_budget, None, None, None, None).is_err());

    // Strict GameSpec, rules, and story validation branches.
    let mut sp = spec::plan_from_idea("platformer", Some(1));
    sp.collectibles = vec!["gem".into(), "invalid_item".into()];
    assert!(sp.validate().unwrap_err().contains("unknown collectible"));

    let mut sp = spec::plan_from_idea("platformer", Some(1));
    sp.room_cols = Some(2);
    assert!(sp.validate().unwrap_err().contains("room_cols"));

    let mut sp = spec::plan_from_idea("shmup", Some(1));
    sp.dialogues = vec![story::DialogueEntry { room: 0, flag_req: None, flag_set: None, speaker: None, text: "hi".into() }];
    assert!(sp.validate().unwrap_err().contains("dialogues"));

    let mut sp = spec::plan_from_idea("platformer", Some(1));
    sp.rules = Some(rules::GameRules { magic_cost: Some(2), ..Default::default() });
    assert!(rules::validate_rules(&sp).unwrap_err().contains("action-rpg"));

    let mut sp = spec::plan_from_idea("action-rpg", Some(1));
    sp.rules = Some(rules::GameRules { gravity: Some(0x48), ..Default::default() });
    assert!(rules::validate_rules(&sp).unwrap_err().contains("platformer"));

    let mut sp = spec::plan_from_idea("shmup", Some(1));
    sp.rules = Some(rules::GameRules { dash_speed: Some(4), ..Default::default() });
    assert!(rules::validate_rules(&sp).unwrap_err().contains("dash_speed"));

    let mut sp = spec::plan_from_idea("platformer", Some(1));
    sp.endings = vec![story::EndingVariant { min_score_thousands: 66, flag_req: None, text: "end".into() }];
    assert!(story::validate_story(&sp).unwrap_err().contains("min_score_thousands"));
}

#[test]
fn race_seed_profiles_and_sampled_quality() {
    use makesnes::{quality, race, validate::{ReplayMetrics, ReplaySample}};
    // Multiple seeds must represent distinct routes, not just different ROM hashes.
    let mut profiles = std::collections::BTreeSet::new();
    let mut boost_profiles = std::collections::BTreeSet::new();
    for seed in 0..8 {
        let map = race::generate(2, 8, seed);
        let track = race::compile_track(&map).unwrap();
        let repeat = race::compile_track(&race::generate(2, 8, seed)).unwrap();
        assert_eq!(track.centers, repeat.centers);
        assert_eq!(track.flags, repeat.flags);
        assert!(profiles.insert((track.centers, track.flags)));
        boost_profiles.insert(track.flags);
    }
    assert_eq!(boost_profiles.len(), 4);
    for stage in [0, 1, 2, 31] {
        for seed in [0, 1, 7, 77, 65535, u64::MAX] {
            for screens in [2, 4, 8] {
                let map = race::generate(stage, screens, seed);
                let track = race::compile_track(&map).unwrap();
                assert_eq!(track.centers[0], 64);
                assert!(track.flags.contains(&1));
                assert_eq!(track.flags[map.width - 1], 2);
                assert!(track.centers.windows(2).all(|pair| pair[0].abs_diff(pair[1]) <= 1));
            }
        }
    }
    let mut m = ReplayMetrics {
        reached_state: 3, final_level: 1, timing_instrumented: true, rendered_updates: 180,
        max_rendered_logic_cycles: 70_000, max_nmi_cycles: 15_000, spc_heartbeat: 1, spc_heartbeat_changes: 20,
        spc_kon_count: 3, bg_mode: 7, hdma_seen: true, stage_updates: vec![80, 100],
        ..Default::default()
    };
    let first = ReplaySample {
        state: 1, frame: 28, race_speed: 4, cam_x: 8, px: 516,
        race_time: 250, race_map_tile: 5, ..Default::default()
    };
    let next = ReplaySample {
        frame: 32, race_speed: 8, race_boosts: 1, cam_x: 40, race_time: 246,
        ..first.clone()
    };
    let leg2 = ReplaySample { frame: 40, level: 1, ..first.clone() };
    let leg2_progress = ReplaySample { frame: 44, level: 1, ..next.clone() };
    let win = ReplaySample { state: 3, frame: 80, cam_x: 504, race_time: 210, ..leg2_progress.clone() };
    let good = quality::analyze_race(&m, &[first.clone(), next, leg2, leg2_progress, win], 2).unwrap();
    assert!(good.accepted && good.completed && good.hardware_ok);
    assert_eq!(good.score, 100);
    assert_eq!(good.completion_frame, Some(80));
    assert_eq!(good.stages[0].unique_tiles, 2);
    let last = good.stages[1].race.as_ref().unwrap();
    assert_eq!(last.distance_reached, 504);
    assert_eq!(last.last_observed_clock, Some(210));
    assert_eq!(last.peak_speed, 8);
    assert_eq!(last.boosts, 1);
    assert_eq!(last.road_samples, 2);
    assert_eq!(last.offroad_permille, 0);
    assert!(good.stages[1].min_hp.is_none());
    let mut frozen = m.clone();
    frozen.spc_heartbeat_changes = 0;
    assert!(!quality::analyze_race(&frozen, &[], 2).unwrap().hardware_ok);
    assert!(quality::analyze_race(&m, &[], 0).is_err());
    assert!(quality::analyze_race(&m, &[], 33).is_err());
    m.reached_state = 4;
    m.hdma_seen = false;
    m.stage_updates = vec![150];
    let off = ReplaySample {
        frame: 40, race_map_tile: 1, race_speed: 2, race_offroad: 1, cam_x: 8,
        race_time: 16, ..first.clone()
    };
    let stuck = ReplaySample { frame: 180, race_time: 0, ..off.clone() };
    let bad = quality::analyze_race(&m, &[first, off, stuck], 2).unwrap();
    assert!(!bad.accepted && !bad.completed && !bad.hardware_ok);
    assert!(bad.score < 60);
    assert_eq!(bad.stages[0].longest_stall_frames, 152);
    let leg = bad.stages[0].race.as_ref().unwrap();
    assert_eq!(leg.offroad_permille, 666);
    assert_eq!(leg.offroad_samples, 2);
    assert_eq!(bad.stages[1].race.as_ref().unwrap().last_observed_clock, None);
    for finding in ["victory", "HDMA", "off-road", "without forward", "clock margin", "no observed boost", "missing native", "below 60"] {
        assert!(bad.findings.iter().any(|f| f.contains(finding)), "{finding}: {:?}", bad.findings);
    }
}
