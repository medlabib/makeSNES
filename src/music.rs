//! 6-channel SNES S-DSP music compiler (lead, harm, pad, bass, arp, drum) supporting 8/16/32/64-step patterns.
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SongSpec {
    pub tempo: u8,
    pub lead: Vec<String>,
    pub harm: Vec<String>,
    #[serde(default)]
    pub pad: Vec<String>,
    pub bass: Vec<String>,
    #[serde(default)]
    pub arp: Vec<String>,
    pub drum: Vec<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct MusicSpec {
    pub main: SongSpec,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<SongSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boss: Option<SongSpec>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub echo: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub echo_feedback: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledSong {
    pub tempo: u8,
    pub lead: [u8; 64],
    pub harm: [u8; 64],
    pub pad: [u8; 64],
    pub bass: [u8; 64],
    pub arp: [u8; 64],
    pub drum: [u8; 64],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompiledMusic {
    pub songs: [CompiledSong; 3],
    pub echo: bool,
    pub echo_feedback: u8,
}

/// Parse a chromatic note token (`C2`..`B6`, sharps/flats accepted) into index `1..=60` (`0` = rest).
pub fn parse_note(tok: &str) -> Result<u8, String> {
    let t = tok.trim();
    if matches!(t, "-" | "." | "R" | "r" | "0") {
        return Ok(0);
    }
    if t.len() < 2 || t.len() > 3 {
        return Err(format!("unknown note '{tok}' (expected rest '-' or C2..B6)"));
    }
    let bytes = t.as_bytes();
    let base = match bytes[0].to_ascii_uppercase() {
        b'C' => 0i32,
        b'D' => 2,
        b'E' => 4,
        b'F' => 5,
        b'G' => 7,
        b'A' => 9,
        b'B' => 11,
        _ => return Err(format!("unknown note '{tok}'")),
    };
    let (acc, oct_ch) = if t.len() == 3 {
        let a = match bytes[1] {
            b'#' => 1,
            b'b' | b'B' => -1,
            _ => return Err(format!("unknown note '{tok}'")),
        };
        (a, bytes[2])
    } else {
        (0, bytes[1])
    };
    if !oct_ch.is_ascii_digit() {
        return Err(format!("unknown note '{tok}'"));
    }
    let oct = (oct_ch - b'0') as i32;
    let semi = (oct - 2) * 12 + base + acc;
    if !(0..60).contains(&semi) {
        return Err(format!("note '{tok}' out of range C2..B6"));
    }
    Ok((semi + 1) as u8)
}

pub fn parse_drum(tok: &str) -> Result<u8, String> {
    match tok.trim() {
        "-" | "." | "0" => Ok(0),
        "K" | "k" | "1" => Ok(1),
        "S" | "s" | "2" => Ok(2),
        "H" | "h" | "3" => Ok(3),
        other => Err(format!("unknown drum hit '{other}' (expected -, K, S, or H)")),
    }
}

fn compile_track(tokens: &[String], label: &str, parse_fn: fn(&str) -> Result<u8, String>) -> Result<[u8; 64], String> {
    if tokens.is_empty() {
        return Ok([0u8; 64]);
    }
    if !matches!(tokens.len(), 8 | 16 | 32 | 64) {
        return Err(format!("music track '{label}' must have 8, 16, 32, or 64 steps, got {}", tokens.len()));
    }
    let mut out = [0u8; 64];
    for (i, tok) in tokens.iter().enumerate() {
        let v = parse_fn(tok).map_err(|e| format!("music track '{label}' step {}: {e}", i + 1))?;
        for step in (i..64).step_by(tokens.len()) {
            out[step] = v;
        }
    }
    Ok(out)
}

pub fn compile_song(spec: &SongSpec, name: &str) -> Result<CompiledSong, String> {
    if !(2..=32).contains(&spec.tempo) {
        return Err(format!("music song '{name}' tempo must be 2..=32, got {}", spec.tempo));
    }
    Ok(CompiledSong {
        tempo: spec.tempo,
        lead: compile_track(&spec.lead, &format!("{name}.lead"), parse_note)?,
        harm: compile_track(&spec.harm, &format!("{name}.harm"), parse_note)?,
        pad: compile_track(&spec.pad, &format!("{name}.pad"), parse_note)?,
        bass: compile_track(&spec.bass, &format!("{name}.bass"), parse_note)?,
        arp: compile_track(&spec.arp, &format!("{name}.arp"), parse_note)?,
        drum: compile_track(&spec.drum, &format!("{name}.drum"), parse_drum)?,
    })
}

fn v(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

/// Lush default 6-channel 16-bit SNES soundtracks per genre.
pub fn default_music_spec(genre: &str) -> MusicSpec {
    let (main, alt, boss) = if matches!(genre, "action-rpg" | "jrpg" | "tactics") {
        (
            SongSpec {
                tempo: 10,
                lead: v(&["D4", "-", "F4", "A4", "G4", "-", "F4", "E4", "D4", "-", "C4", "D4", "A3", "-", "-", "-"]),
                harm: v(&["F4", "-", "A4", "C5", "Bb4", "-", "A4", "G4", "F4", "-", "E4", "F4", "E4", "-", "-", "-"]),
                pad: v(&["D3", "-", "-", "-", "-", "-", "-", "-", "Bb2", "-", "-", "-", "A2", "-", "-", "-"]),
                bass: v(&["D2", "-", "D3", "-", "D2", "-", "D3", "-", "Bb2", "-", "Bb2", "-", "A2", "-", "C3", "-"]),
                arp: v(&["D4", "F4", "A4", "D5", "C4", "E4", "G4", "C5", "Bb3", "D4", "F4", "Bb4", "A3", "C#4", "E4", "A4"]),
                drum: v(&["K", "-", "H", "-", "S", "-", "H", "-", "K", "H", "-", "H", "S", "-", "H", "H"]),
            },
            SongSpec {
                tempo: 12,
                lead: v(&["A3", "-", "C4", "E4", "F4", "-", "E4", "C4"]),
                harm: v(&["E4", "-", "-", "-", "A4", "-", "-", "-"]),
                pad: v(&["A2", "-", "-", "-", "F2", "-", "-", "-"]),
                bass: v(&["A2", "-", "E2", "-", "F2", "-", "C2", "-"]),
                arp: v(&["A3", "C4", "E4", "A4", "F3", "A3", "C4", "F4"]),
                drum: v(&["K", "-", "-", "H", "S", "-", "-", "H"]),
            },
            SongSpec {
                tempo: 6,
                lead: v(&["D4", "D4", "F4", "G4", "Ab4", "G4", "F4", "E4", "D4", "D4", "A4", "G4", "F4", "E4", "F4", "C#4"]),
                harm: v(&["A3", "A3", "D4", "E4", "F4", "E4", "D4", "C#4", "A3", "A3", "F4", "E4", "D4", "C#4", "D4", "A3"]),
                pad: v(&["D3", "-", "-", "-", "Eb3", "-", "-", "-", "D3", "-", "-", "-", "A2", "-", "-", "-"]),
                bass: v(&["D2", "D2", "D3", "D2", "Eb2", "Eb2", "Eb3", "Eb2", "D2", "D2", "D3", "D2", "A2", "A2", "C3", "A2"]),
                arp: v(&["D4", "F4", "A4", "D4", "Eb4", "G4", "Bb4", "Eb4", "D4", "F4", "A4", "D4", "A3", "C#4", "E4", "A3"]),
                drum: v(&["K", "H", "S", "H", "K", "K", "S", "H"]),
            },
        )
    } else {
        (
            SongSpec {
                tempo: 8,
                lead: v(&["C5", "-", "G4", "E4", "F4", "-", "A4", "G4", "E4", "-", "C4", "D4", "G4", "-", "-", "-"]),
                harm: v(&["E4", "-", "C4", "G4", "A4", "-", "F4", "E4", "C4", "-", "G3", "B3", "D4", "-", "-", "-"]),
                pad: v(&["C3", "-", "-", "-", "F3", "-", "-", "-", "A3", "-", "-", "-", "G3", "-", "-", "-"]),
                bass: v(&["C2", "-", "C3", "-", "F2", "-", "F3", "-", "A2", "-", "A2", "-", "G2", "-", "B2", "-"]),
                arp: v(&["C4", "E4", "G4", "C5", "F4", "A4", "C5", "F5", "A3", "C4", "E4", "A4", "G3", "B3", "D4", "G4"]),
                drum: v(&["K", "-", "H", "H", "S", "-", "H", "-", "K", "K", "H", "-", "S", "-", "H", "H"]),
            },
            SongSpec {
                tempo: 9,
                lead: v(&["A4", "-", "E4", "G4", "F4", "-", "D4", "E4"]),
                harm: v(&["C4", "-", "A3", "C4", "A3", "-", "F3", "G3"]),
                pad: v(&["A2", "-", "-", "-", "D3", "-", "-", "-"]),
                bass: v(&["A2", "-", "E2", "-", "D2", "-", "G2", "-"]),
                arp: v(&["A3", "C4", "E4", "A4", "D4", "F4", "A4", "D5"]),
                drum: v(&["K", "-", "H", "-", "S", "-", "H", "-"]),
            },
            SongSpec {
                tempo: 6,
                lead: v(&["E4", "E4", "G4", "A4", "Bb4", "A4", "G4", "F#4", "E4", "G4", "B4", "C5", "B4", "A4", "G4", "F#4"]),
                harm: v(&["B3", "B3", "E4", "F#4", "G4", "F#4", "E4", "D#4", "B3", "E4", "G4", "A4", "G4", "F#4", "E4", "D#4"]),
                pad: v(&["E3", "-", "-", "-", "F3", "-", "-", "-", "E3", "-", "-", "-", "B2", "-", "-", "-"]),
                bass: v(&["E2", "E2", "E3", "E2", "F2", "F2", "F3", "F2", "E2", "E2", "E3", "E2", "B2", "B2", "D3", "B2"]),
                arp: v(&["E4", "G4", "B4", "E5", "F4", "A4", "C5", "F5", "E4", "G4", "B4", "E5", "B3", "D#4", "F#4", "B4"]),
                drum: v(&["K", "H", "S", "H", "K", "K", "S", "H"]),
            },
        )
    };
    MusicSpec { main, alt: Some(alt), boss: Some(boss), echo: Some(true), echo_feedback: Some(0x36) }
}

pub fn compile_music(spec: &MusicSpec, echo_override: Option<bool>) -> Result<CompiledMusic, String> {
    let main = compile_song(&spec.main, "main")?;
    let alt = match spec.alt.as_ref() {
        Some(s) => compile_song(s, "alt")?,
        None => main.clone(),
    };
    let boss = match spec.boss.as_ref() {
        Some(s) => compile_song(s, "boss")?,
        None => main.clone(),
    };
    let echo = echo_override.or(spec.echo).unwrap_or(true);
    let echo_feedback = spec.echo_feedback.unwrap_or(0x36).min(0x50);
    Ok(CompiledMusic { songs: [main, alt, boss], echo, echo_feedback })
}
