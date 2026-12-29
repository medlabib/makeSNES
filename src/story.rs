//! SNES storytelling compiler: 95-glyph mixed-case 28x4 BG3 dialog encoder,
//! 128-bit story_flags, intro/intermission cutscenes, conditional multi-endings, and graph lint.
use crate::spec::{validate_ascii_text, GameSpec};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::fmt::Write as _;

pub const DIALOG_BOX_WIDTH: usize = 28;
pub const DIALOG_BOX_LINES: usize = 4;
pub const MAX_DIALOGUES: usize = 16;
pub const MAX_CUTSCENES: usize = 16;
pub const MAX_ENDINGS: usize = 8;

pub const TOK_END: u8 = 0x00;
pub const TOK_NEWLINE: u8 = 0xFE;
pub const TOK_PAGE: u8 = 0xFD;

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct DialogueEntry {
    #[serde(default = "default_any_room")]
    pub room: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_req: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_set: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    pub text: String,
}

fn default_any_room() -> u8 {
    0xFF
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct CutsceneBeat {
    /// `0` = opening intro before Stage 1, `1..=levels` = after clearing stage.
    pub after_level: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_req: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speaker: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub song: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_set: Option<u8>,
    pub text: String,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct EndingVariant {
    #[serde(default)]
    pub min_score_thousands: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag_req: Option<u8>,
    pub text: String,
}

#[derive(Serialize, Clone, Debug, PartialEq, Eq)]
pub struct StoryIssue {
    pub severity: String,
    pub message: String,
}

/// Word-wrap mixed-case ASCII text into BG3 `width x lines_per_page` pages with `$FE`/`$FD`/`$00`.
pub fn encode_wrapped_dialog(text: &str, width: usize, lines_per_page: usize) -> Result<Vec<u8>, String> {
    if width == 0 || lines_per_page == 0 {
        return Err("dialog width and lines_per_page must be >= 1".into());
    }
    let trimmed = text.trim();
    validate_ascii_text(trimmed, "dialog text", 240)?;

    let mut lines = Vec::new();
    let mut cur = String::new();
    for word in trimmed.split_whitespace() {
        if word.len() > width {
            return Err(format!("word '{word}' exceeds dialog box width {width}"));
        }
        if cur.is_empty() {
            cur.push_str(word);
        } else if cur.len() + 1 + word.len() <= width {
            cur.push(' ');
            cur.push_str(word);
        } else {
            lines.push(cur);
            cur = word.to_string();
        }
    }
    lines.push(cur);

    let mut out = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        if i > 0 {
            out.push(if i % lines_per_page == 0 { TOK_PAGE } else { TOK_NEWLINE });
        }
        out.extend_from_slice(line.as_bytes());
    }
    out.push(TOK_END);
    Ok(out)
}

pub fn validate_story(spec: &GameSpec) -> Result<(), String> {
    if spec.dialogues.len() > MAX_DIALOGUES {
        return Err(format!("dialogues allows at most {MAX_DIALOGUES} entries"));
    }
    if spec.cutscenes.len() > MAX_CUTSCENES {
        return Err(format!("cutscenes allows at most {MAX_CUTSCENES} entries"));
    }
    if spec.endings.len() > MAX_ENDINGS {
        return Err(format!("endings allows at most {MAX_ENDINGS} entries"));
    }
    for d in &spec.dialogues {
        if let Some(f) = d.flag_req.filter(|&f| f > 127) {
            return Err(format!("dialogue flag_req {f} exceeds 0..=127"));
        }
        if let Some(f) = d.flag_set.filter(|&f| f > 127) {
            return Err(format!("dialogue flag_set {f} exceeds 0..=127"));
        }
        encode_wrapped_dialog(&d.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?;
    }
    for c in &spec.cutscenes {
        if c.after_level > spec.levels {
            return Err(format!("cutscene after_level {} exceeds levels {}", c.after_level, spec.levels));
        }
        if let Some(f) = c.flag_req.filter(|&f| f > 127) {
            return Err(format!("cutscene flag_req {f} exceeds 0..=127"));
        }
        if let Some(s) = c.song.filter(|&s| s > 2) {
            return Err(format!("cutscene song {s} must be 0..=2"));
        }
        if let Some(f) = c.flag_set.filter(|&f| f > 127) {
            return Err(format!("cutscene flag_set {f} exceeds 0..=127"));
        }
        encode_wrapped_dialog(&c.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?;
    }
    for e in &spec.endings {
        if e.min_score_thousands > 65 {
            return Err(format!("ending min_score_thousands {} exceeds 0..=65", e.min_score_thousands));
        }
        if let Some(f) = e.flag_req.filter(|&f| f > 127) {
            return Err(format!("ending flag_req {f} exceeds 0..=127"));
        }
        encode_wrapped_dialog(&e.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?;
    }
    Ok(())
}

/// Analyze flag reachability across dialogues, cutscenes, and conditional endings.
pub fn analyze_story_graph(spec: &GameSpec) -> Vec<StoryIssue> {
    let mut issues = Vec::new();
    let mut set_flags = BTreeSet::new();
    for d in &spec.dialogues {
        if let Some(f) = d.flag_set {
            set_flags.insert(f);
        }
    }
    for c in &spec.cutscenes {
        if let Some(f) = c.flag_set {
            set_flags.insert(f);
        }
    }
    for (i, d) in spec.dialogues.iter().enumerate() {
        if let Some(f) = d.flag_req {
            if !set_flags.contains(&f) {
                issues.push(StoryIssue {
                    severity: "warn".into(),
                    message: format!("dialogue[{i}] requires flag {f}, which is never set"),
                });
            }
        }
    }
    for (i, c) in spec.cutscenes.iter().enumerate() {
        if let Some(f) = c.flag_req {
            let earlier = spec.cutscenes.iter().any(|b| b.after_level < c.after_level && b.flag_set == Some(f));
            let npc = c.after_level > 0 && spec.genre == "action-rpg" && spec.dialogues.iter().any(|d| d.flag_set == Some(f));
            if !earlier && !npc {
                issues.push(StoryIssue { severity: "warn".into(), message: format!("cutscene[{i}] requires flag {f} with no earlier source") });
            }
        }
        if spec.cutscenes[..i].iter().any(|b| b.after_level == c.after_level && (b.flag_req.is_none() || b.flag_req == c.flag_req)) {
            issues.push(StoryIssue { severity: "warn".into(), message: format!("cutscene[{i}] is shadowed by an earlier variant") });
        }
    }
    for (i, e) in spec.endings.iter().enumerate() {
        if let Some(f) = e.flag_req {
            if !set_flags.contains(&f) {
                issues.push(StoryIssue {
                    severity: "warn".into(),
                    message: format!("ending[{i}] requires flag {f}, which is never set"),
                });
            }
        }
    }
    issues
}

pub struct StoryTemplate {
    pub story_line: String,
    pub npc_text: String,
    pub ending_text: String,
    pub dialogues: Vec<DialogueEntry>,
    pub cutscenes: Vec<CutsceneBeat>,
    pub endings: Vec<EndingVariant>,
}

pub fn template_story(genre: &str, levels: u8) -> StoryTemplate {
    if genre == "mode7-racer" {
        StoryTemplate {
            story_line: "Deliver the dawn relay".into(),
            npc_text: "A/B accelerate, Y brake, D-pad steer.".into(),
            ending_text: "The dawn relay arrives safely.".into(),
            dialogues: vec![], cutscenes: vec![], endings: vec![],
        }
    } else if genre == "action-rpg" {
        StoryTemplate {
            story_line: "Reclaim the Aether Crown".into(),
            npc_text: "Seek the gilded key and open the sealed sanctum door.".into(),
            ending_text: "The Aether Crown shines once more across the realm!".into(),
            dialogues: vec![
                DialogueEntry {
                    room: 0,
                    flag_req: None,
                    flag_set: Some(0),
                    speaker: Some("Elder".into()),
                    text: "Seek the gilded key and open the sealed sanctum door.".into(),
                },
                DialogueEntry {
                    room: 0,
                    flag_req: Some(0),
                    flag_set: None,
                    speaker: Some("Elder".into()),
                    text: "Use B to slash, A for Magic Bolt, and L/R to dash.".into(),
                },
            ],
            cutscenes: vec![
                CutsceneBeat {
                    after_level: 0,
                    flag_req: None,
                    speaker: Some("Chronicle".into()),
                    song: Some(0),
                    flag_set: Some(1),
                    text: "Shadow fell over Aetheria. Recover the Crown shards.".into(),
                },
                CutsceneBeat {
                    after_level: levels.min(1),
                    flag_req: None,
                    speaker: Some("Spirit".into()),
                    song: Some(1),
                    flag_set: Some(2),
                    text: "The first seal shatters. Deeper vaults now await.".into(),
                },
            ],
            endings: vec![
                EndingVariant {
                    min_score_thousands: 0,
                    flag_req: Some(2),
                    text: "True Ending: You restored the Aether Crown and freed the realm!".into(),
                },
                EndingVariant {
                    min_score_thousands: 0,
                    flag_req: None,
                    text: "Dawn returns as the Sovereign falls.".into(),
                },
            ],
        }
    } else if genre == "shmup" {
        StoryTemplate {
            story_line: "Carry the last light home".into(),
            npc_text: "Fly with D-pad. Hold A or X to fire.".into(),
            ending_text: "The orbit relays shine again. Home is in sight.".into(),
            dialogues: vec![],
            cutscenes: vec![CutsceneBeat {
                after_level: 0, flag_req: None, speaker: Some("Relay".into()),
                song: Some(0), flag_set: None,
                text: "Courier, fly the dark lanes. Hold A to fire and recover the light.".into(),
            }],
            endings: vec![],
        }
    } else {
        StoryTemplate {
            story_line: "Cross the sunlit spires".into(),
            npc_text: "Press B to jump, Y to sprint, L/R to air-dash!".into(),
            ending_text: "The Chrono Blade rests beneath a golden horizon!".into(),
            dialogues: vec![],
            cutscenes: vec![
                CutsceneBeat {
                    after_level: 0,
                    flag_req: None,
                    speaker: Some("Guide".into()),
                    song: Some(0),
                    flag_set: Some(0),
                    text: "Ascend the three realms and reclaim the Chrono Blade.".into(),
                },
                CutsceneBeat {
                    after_level: levels.min(1),
                    flag_req: None,
                    speaker: Some("Guide".into()),
                    song: Some(1),
                    flag_set: Some(1),
                    text: "The Sentinel outpost lies ahead. Press onward!".into(),
                },
            ],
            endings: vec![
                EndingVariant {
                    min_score_thousands: 0,
                    flag_req: Some(1),
                    text: "Victory! The Chrono Blade illuminates the endless sky!".into(),
                },
                EndingVariant {
                    min_score_thousands: 0,
                    flag_req: None,
                    text: "You reached the summit and cleared the realms!".into(),
                },
            ],
        }
    }
}

fn emit_bytes(out: &mut String, label: &str, data: &[u8]) {
    let _ = writeln!(out, "{label}:");
    for chunk in data.chunks(16) {
        out.push_str("    .byte ");
        for (i, b) in chunk.iter().enumerate() {
            if i > 0 {
                out.push_str(", ");
            }
            let _ = write!(out, "${b:02X}");
        }
        out.push('\n');
    }
}

/// Emit all story strings, NPC dialogues, cutscenes, and conditional endings as safe hex bytes.
pub fn emit_story_asm(out: &mut String, spec: &GameSpec) -> Result<(), String> {
    let intro_text = spec.story_line.as_deref().unwrap_or("Adventure begins");
    let npc_default = spec.npc_text.as_deref().unwrap_or("Press A to strike!");
    let end_default = spec.ending_text.as_deref().unwrap_or("Congratulations! Victory!");

    let mut title_b = spec.title.as_bytes().to_vec();
    title_b.push(0);
    emit_bytes(out, "STR_TITLE", &title_b);

    let mut story_b = intro_text.as_bytes().to_vec();
    story_b.push(0);
    emit_bytes(out, "STR_STORY", &story_b);

    emit_bytes(out, "STR_NPC_DEFAULT", &encode_wrapped_dialog(npc_default, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?);
    emit_bytes(out, "STR_END_DEFAULT", &encode_wrapped_dialog(end_default, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?);

    // Emit dialogues table.
    let dlg_count = spec.dialogues.len();
    for (i, d) in spec.dialogues.iter().enumerate() {
        let enc = encode_wrapped_dialog(&d.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?;
        emit_bytes(out, &format!("DLG_TEXT_{i}"), &enc);
    }
    if dlg_count > 0 {
        let _ = write!(out, "DLG_ROOM: .byte ");
        for (i, d) in spec.dialogues.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", d.room);
        }
        out.push('\n');
        let _ = write!(out, "DLG_FREQ: .byte ");
        for (i, d) in spec.dialogues.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", d.flag_req.unwrap_or(0xFF));
        }
        out.push('\n');
        let _ = write!(out, "DLG_FSET: .byte ");
        for (i, d) in spec.dialogues.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", d.flag_set.unwrap_or(0xFF));
        }
        out.push('\n');
        let _ = write!(out, "DLG_PTR: .addr ");
        for i in 0..dlg_count {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "DLG_TEXT_{i}");
        }
        out.push('\n');
    }

    // Emit cutscenes table.
    let cs_count = spec.cutscenes.len();
    for (i, c) in spec.cutscenes.iter().enumerate() {
        let enc = encode_wrapped_dialog(&c.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?;
        emit_bytes(out, &format!("CS_TEXT_{i}"), &enc);
    }
    if cs_count > 0 {
        let _ = write!(out, "CS_AFTER: .byte ");
        for (i, c) in spec.cutscenes.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", c.after_level);
        }
        out.push('\n');
        let _ = write!(out, "CS_FREQ: .byte ");
        for (i, c) in spec.cutscenes.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", c.flag_req.unwrap_or(0xFF));
        }
        out.push('\n');
        let _ = write!(out, "CS_FSET: .byte ");
        for (i, c) in spec.cutscenes.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", c.flag_set.unwrap_or(0xFF));
        }
        out.push('\n');
        let _ = write!(out, "CS_SONG: .byte ");
        for (i, c) in spec.cutscenes.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", c.song.unwrap_or(0xFF));
        }
        out.push('\n');
        let _ = write!(out, "CS_PTR: .addr ");
        for i in 0..cs_count {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "CS_TEXT_{i}");
        }
        out.push('\n');
    }

    // Emit endings table.
    let end_count = spec.endings.len();
    for (i, e) in spec.endings.iter().enumerate() {
        let enc = encode_wrapped_dialog(&e.text, DIALOG_BOX_WIDTH, DIALOG_BOX_LINES)?;
        emit_bytes(out, &format!("END_TEXT_{i}"), &enc);
    }
    if end_count > 0 {
        let _ = write!(out, "END_FREQ: .byte ");
        for (i, e) in spec.endings.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", e.flag_req.unwrap_or(0xFF));
        }
        out.push('\n');
        let _ = write!(out, "END_MIN_SC: .byte ");
        for (i, e) in spec.endings.iter().enumerate() {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "${:02X}", e.min_score_thousands);
        }
        out.push('\n');
        let _ = write!(out, "END_PTR: .addr ");
        for i in 0..end_count {
            if i > 0 { out.push_str(", "); }
            let _ = write!(out, "END_TEXT_{i}");
        }
        out.push('\n');
    }
    Ok(())
}
