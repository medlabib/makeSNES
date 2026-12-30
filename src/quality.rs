//! Bounded gameplay QA for generated native RPG and racing campaigns. Scores are
//! diagnostic heuristics, not predictions of enjoyment or proof for all players.
use crate::{build, campaign, spec::GameSpec, validate::{self, ReplayMetrics, ReplaySample, ReplaySpec}};
use serde::Serialize;
use std::collections::BTreeSet;

#[derive(Debug, Serialize)]
pub struct StageQuality {
    pub stage: u8,
    pub updates: u32,
    pub observed_samples: u32,
    pub unique_tiles: usize,
    pub longest_stall_frames: u32,
    pub damage_events: u32,
    pub lives_lost: u32,
    pub min_hp: Option<u8>,
    pub min_mp: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub race: Option<RaceStageQuality>,
}

/// Race-specific measurements based on the native clock, speed, course
/// position and the map tile under the vehicle at each sample.
#[derive(Debug, Serialize, Default)]
pub struct RaceStageQuality {
    pub distance_reached: u16,
    pub last_observed_clock: Option<u16>,
    pub peak_speed: u8,
    pub boosts: u8,
    pub road_samples: u32,
    pub offroad_samples: u32,
    pub offroad_permille: u32,
}

#[derive(Debug, Serialize)]
pub struct QualityReport {
    pub accepted: bool,
    pub completed: bool,
    pub hardware_ok: bool,
    pub score: u32,
    pub completion_frame: Option<u32>,
    pub stages: Vec<StageQuality>,
    pub findings: Vec<String>,
}

fn native_hardware_ok(metrics: &ReplayMetrics, mode: u8) -> bool {
    metrics.timing_instrumented && metrics.rendered_updates > 0
        && (1..=validate::MAX_NTSC_LOGIC_CYCLES).contains(&metrics.max_rendered_logic_cycles)
        && metrics.max_nmi_cycles > 0
        && metrics.max_nmi_cycles.saturating_add(validate::NMI_EDGE_ALLOWANCE) <= validate::MAX_NTSC_NMI_CYCLES
        && metrics.lag_total == 0 && metrics.max_scanline_sprites <= 32 && metrics.max_scanline_tiles <= 34
        && metrics.spc_heartbeat > 0 && metrics.spc_heartbeat_changes > 0 && metrics.spc_kon_count > 0 && metrics.bg_mode == mode
}

/// Analyze only observed gameplay samples, excluding menus and dialogue.
/// Damage and exploration counts are lower bounds at the sampling interval.
pub fn analyze(metrics: &ReplayMetrics, samples: &[ReplaySample], expected_stages: u8) -> Result<QualityReport, String> {
    if !(1..=32).contains(&expected_stages) {
        return Err("expected stages must be 1..=32".into());
    }
    let completion_frame = samples.iter().find(|s| s.state == 3).map(|s| s.frame);
    let completed = metrics.reached_state == 3 && completion_frame.is_some();
    let hardware_ok = native_hardware_ok(metrics, 1);
    let mut findings = Vec::new();
    if !completed { findings.push("No observed final victory within the controller budget.".into()); }
    if !hardware_ok { findings.push("Native timing, lag, OAM, Mode 1, or SPC evidence failed.".into()); }
    let mut stages = Vec::new();
    let mut score = 100u32;
    let mut all_stages = true;
    let mut longest_stall = 0;
    for stage in 1..=expected_stages {
        let mut report = StageQuality {
            stage, updates: metrics.stage_updates.get(usize::from(stage - 1)).copied().unwrap_or(0),
            observed_samples: 0, unique_tiles: 0, longest_stall_frames: 0,
            damage_events: 0, lives_lost: 0, min_hp: None, min_mp: None, race: None,
        };
        let mut tiles = BTreeSet::new();
        let mut previous: Option<&ReplaySample> = None;
        let mut stall = 0u32;
        for s in samples {
            if s.state != 1 || s.dialog_open != 0 || s.level != stage - 1 {
                previous = None;
                stall = 0;
                continue;
            }
            report.observed_samples += 1;
            report.min_hp = Some(report.min_hp.map_or(s.hp, |hp| hp.min(s.hp)));
            report.min_mp = Some(report.min_mp.map_or(s.mp, |mp| mp.min(s.mp)));
            tiles.insert((s.room, (u32::from(s.px) + 8) / 16, (u16::from(s.py) + 8) / 16));
            if let Some(p) = previous {
                report.lives_lost += u32::from(p.lives.saturating_sub(s.lives));
                if s.hp < p.hp || s.lives < p.lives { report.damage_events += 1; }
                if (s.room,s.px,s.py,s.score,s.stage_items,s.relics,s.keys,s.switch_on,s.boss_hp)
                    == (p.room,p.px,p.py,p.score,p.stage_items,p.relics,p.keys,p.switch_on,p.boss_hp) {
                    stall = stall.saturating_add(s.frame.saturating_sub(p.frame));
                    report.longest_stall_frames = report.longest_stall_frames.max(stall);
                } else {
                    stall = 0;
                }
            }
            previous = Some(s);
        }
        report.unique_tiles = tiles.len();
        if report.updates == 0 || report.observed_samples == 0 {
            all_stages = false;
            findings.push(format!("Stage {stage}: missing native gameplay evidence."));
        }
        longest_stall = longest_stall.max(report.longest_stall_frames);
        if report.longest_stall_frames > 90 {
            findings.push(format!("Stage {stage}: observed {} frames without movement or objective progress.", report.longest_stall_frames));
            score = score.saturating_sub((report.longest_stall_frames / 15).min(25));
        }
        if report.updates > 900 {
            findings.push(format!("Stage {stage}: {} active updates; review pacing.", report.updates));
            score = score.saturating_sub(((report.updates - 900) / 60).min(15));
        }
        score = score.saturating_sub(report.lives_lost.saturating_mul(10).min(40));
        score = score.saturating_sub(report.damage_events.saturating_mul(2).min(20));
        stages.push(report);
    }
    if score < 60 { findings.push("Diagnostic quality score below 60; inspect the replay.".into()); }
    let accepted = completed && hardware_ok && all_stages && longest_stall <= 240 && score >= 60;
    Ok(QualityReport { accepted, completed, hardware_ok, score, completion_frame, stages, findings })
}

/// Race QA deliberately does not interpret the RPG HP/MP fields. The last
/// observed clock is a sampled value, not an exact intermediate-leg finish.
pub fn analyze_race(metrics: &ReplayMetrics, samples: &[ReplaySample], expected_stages: u8) -> Result<QualityReport, String> {
    if !(1..=32).contains(&expected_stages) {
        return Err("expected stages must be 1..=32".into());
    }
    let victory = samples.iter().find(|s| s.state == 3 && s.level == expected_stages - 1);
    let completion_frame = victory.map(|s| s.frame);
    let completed = metrics.reached_state == 3 && metrics.final_level == expected_stages - 1 && victory.is_some();
    let hardware_ok = native_hardware_ok(metrics, 7) && metrics.hdma_seen;
    let mut findings = Vec::new();
    if !completed { findings.push("No observed final race victory within the controller budget.".into()); }
    if !hardware_ok { findings.push("Native timing, lag, OAM, Mode 7, HDMA, or SPC evidence failed.".into()); }
    let mut stages = Vec::new();
    let mut score = 100u32;
    let mut acceptable = true;
    for stage in 1..=expected_stages {
        let mut report = StageQuality {
            stage, updates: metrics.stage_updates.get(usize::from(stage - 1)).copied().unwrap_or(0),
            observed_samples: 0, unique_tiles: 0, longest_stall_frames: 0,
            damage_events: 0, lives_lost: 0, min_hp: None, min_mp: None, race: None,
        };
        let mut race = RaceStageQuality::default();
        let mut tiles = BTreeSet::new();
        let mut previous: Option<&ReplaySample> = None;
        let mut stall = 0u32;
        for s in samples {
            if s.state != 1 || s.level != stage - 1 {
                previous = None;
                stall = 0;
                continue;
            }
            report.observed_samples += 1;
            tiles.insert((s.px / 8, s.cam_x / 8));
            race.distance_reached = race.distance_reached.max(s.cam_x);
            race.last_observed_clock = Some(s.race_time);
            race.peak_speed = race.peak_speed.max(s.race_speed);
            race.boosts = race.boosts.max(s.race_boosts);
            race.road_samples += u32::from((2..=7).contains(&s.race_map_tile));
            race.offroad_samples += u32::from(s.race_offroad != 0);
            if let Some(p) = previous {
                if s.cam_x <= p.cam_x {
                    stall = stall.saturating_add(s.frame.saturating_sub(p.frame));
                    report.longest_stall_frames = report.longest_stall_frames.max(stall);
                } else {
                    stall = 0;
                }
            }
            previous = Some(s);
        }
        // Only the last leg is retained by the native ST_WIN screen.
        if let Some(win) = victory.filter(|_| stage == expected_stages) {
            race.distance_reached = race.distance_reached.max(win.cam_x);
            race.last_observed_clock = Some(win.race_time);
            race.peak_speed = race.peak_speed.max(win.race_speed);
            race.boosts = race.boosts.max(win.race_boosts);
        }
        report.unique_tiles = tiles.len();
        race.offroad_permille = race.offroad_samples.saturating_mul(1000).checked_div(report.observed_samples).unwrap_or(0);
        if report.updates == 0 || report.observed_samples == 0 || race.distance_reached == 0 || race.road_samples == 0 {
            acceptable = false;
            findings.push(format!("Leg {stage}: missing native road/progress evidence."));
        }
        if race.offroad_permille > 150 {
            findings.push(format!("Leg {stage}: {} per mille of active samples off-road.", race.offroad_permille));
        }
        if report.longest_stall_frames > 30 {
            findings.push(format!("Leg {stage}: {} observed frames without forward movement.", report.longest_stall_frames));
            score = score.saturating_sub((report.longest_stall_frames / 6).min(25));
        }
        if race.last_observed_clock.is_some_and(|ticks| ticks <= 16) {
            findings.push(format!("Leg {stage}: narrow or exhausted observed clock margin."));
            score = score.saturating_sub(10);
        }
        if race.boosts == 0 {
            findings.push(format!("Leg {stage}: no observed boost activation."));
            score = score.saturating_sub(5);
        }
        score = score.saturating_sub((race.offroad_permille / 10).min(40));
        acceptable &= race.offroad_permille <= 250 && report.longest_stall_frames <= 120;
        report.race = Some(race);
        stages.push(report);
    }
    if score < 60 { findings.push("Diagnostic race score below 60; inspect driving evidence.".into()); }
    let accepted = completed && hardware_ok && acceptable && score >= 60;
    Ok(QualityReport { accepted, completed, hardware_ok, score, completion_frame, stages, findings })
}

#[derive(Debug, Serialize)]
pub struct SeedTrial {
    pub seed: u64,
    pub rom_sha256: Option<String>,
    pub quality: Option<QualityReport>,
    pub metrics: Option<ReplayMetrics>,
    pub replay: Option<ReplaySpec>,
    pub replay_verified: bool,
    pub error: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct SweepReport {
    pub selected_seed: Option<u64>,
    pub candidates: Vec<SeedTrial>,
}

/// A plain recorded replay must match the map-aware pilot's native evidence.
pub fn verify_recording(quality: &mut QualityReport, original: &validate::RecordedRun, metrics: &ReplayMetrics, samples: &[ReplaySample]) -> bool {
    // The SPC runs asynchronously to the CPU. End-frame heartbeat polling can
    // count one fewer/more byte change while every sampled byte, final heartbeat,
    // KON counter, controller state and cycle measurement remains identical.
    // Keep the raw counts for diagnostics; require positive activity in both
    // runs and allow only a single edge of sampling variance.
    let heartbeat_matches = original.metrics.spc_heartbeat_changes > 0
        && metrics.spc_heartbeat_changes > 0
        && original.metrics.spc_heartbeat_changes.abs_diff(metrics.spc_heartbeat_changes) <= 1;
    let comparable = ReplayMetrics { spc_heartbeat_changes: original.metrics.spc_heartbeat_changes, ..metrics.clone() };
    let matched = heartbeat_matches && original.metrics == comparable && original.samples.as_slice() == samples;
    if !matched {
        quality.accepted = false;
        quality.findings.push("Independent controller-only replay did not reproduce the native observations.".into());
        if &original.metrics != metrics {
            quality.findings.push(format!("Pilot metrics {:?}; replay metrics {:?}", original.metrics, metrics));
        }
        if let Some((a, b)) = original.samples.iter().zip(samples).find(|(a,b)| a != b) {
            quality.findings.push(format!("First differing sample: pilot {a:?}; replay {b:?}"));
        }
    }
    matched
}

/// Seed candidates never mutate authored rules. Infrastructure errors propagate;
/// route-generation failures are retained as rejected candidates.
pub fn sweep(spec: &GameSpec, count: u32, frames: u32) -> Result<SweepReport, String> {
    spec.validate()?;
    let racing = spec.genre == "mode7-racer";
    if !racing && (spec.genre != "action-rpg" || !spec.mechanics.as_ref().is_some_and(|m| m.progression == Some(true))) {
        return Err("sweep supports generated Mode 7 racers or action-RPGs with mechanics.progression enabled".into());
    }
    if !(1..=8).contains(&count) || !(120..=7200).contains(&frames) {
        return Err("sweep requires 1..=8 seeds and 120..=7200 frames per candidate".into());
    }
    let dir = crate::make_private_temp_dir("makesnes_sweep")?;
    let result = (|| {
        let mut candidates = Vec::new();
        for i in 0..count {
            let seed = spec.seed.wrapping_add(u64::from(i));
            let mut input = spec.clone();
            input.seed = seed;
            let mut trial = SeedTrial { seed, rom_sha256: None, quality: None, metrics: None, replay: None, replay_verified: false, error: None };
            let (effective, maps) = match campaign::generate(&input) {
                Ok(pair) => pair,
                Err(err) => {
                    trial.error = Some(err);
                    candidates.push(trial);
                    continue;
                }
            };
            let built = build::build_rom(&effective, Some(&maps), None, None, None)?;
            let rom = dir.join(format!("{i}.sfc"));
            std::fs::write(&rom, &built.rom).map_err(crate::io_err)?;
            let mut run = if racing {
                validate::run_race_autoplay(&rom, &built.dbg, frames)?
            } else {
                validate::run_rpg_autoplay(&rom, &built.dbg, frames)?
            };
            let mut quality = if racing {
                analyze_race(&run.metrics, &run.samples, effective.levels)?
            } else {
                analyze(&run.metrics, &run.samples, effective.levels)?
            };
            if quality.accepted {
                run.replay.assertions.push(validate::ReplayAssertion {
                    metric: "reached_state".into(), min: None, max: None, eq: Some(3),
                });
                run.replay.assertions.push(validate::ReplayAssertion {
                    metric: "spc_heartbeat_changes".into(), min: Some(1), max: None, eq: None,
                });
                for stage in 1..=effective.levels {
                    run.replay.assertions.push(validate::ReplayAssertion {
                        metric: format!("stage_{stage}_updates"), min: Some(1), max: None, eq: None,
                    });
                }
                let (metrics, samples, _) = validate::run_replay(&rom, Some(&built.dbg), &run.replay, None)?;
                trial.replay_verified = verify_recording(&mut quality, &run, &metrics, &samples);
            }
            trial.rom_sha256 = Some(built.sha256);
            trial.metrics = Some(run.metrics);
            trial.replay = Some(run.replay);
            trial.quality = Some(quality);
            candidates.push(trial);
        }
        // Stable tie-breaking: quality descending, completion time ascending,
        // then numerical seed ascending. No seed is selected without verification.
        rank(&mut candidates);
        let selected_seed = candidates.first().filter(|c| c.replay_verified && c.quality.as_ref().is_some_and(|q| q.accepted)).map(|c| c.seed);
        Ok(SweepReport { selected_seed, candidates })
    })();
    let _ = std::fs::remove_dir_all(&dir);
    result
}

fn rank(candidates: &mut [SeedTrial]) {
    candidates.sort_by_key(|c| {
        let q = c.quality.as_ref();
        (!q.is_some_and(|v| v.accepted), std::cmp::Reverse(q.map_or(0, |v| v.score)),
            q.and_then(|v| v.completion_frame).unwrap_or(u32::MAX), c.seed)
    });
}
