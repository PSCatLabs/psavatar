//! Data-only validation shared by the build and catalog tests.
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Descriptor {
    pub schema: u8,
    pub id: String,
    pub asset: u8,
    pub core: u8,
    pub name: String,
    pub role: String,
    pub description: String,
    pub provenance: String,
    pub preview: String,
    pub tags: Vec<String>,
    /// Picker heading and period label. Older packages omit both.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub collection: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub era: Option<String>,
    pub dependencies: Vec<String>,
    pub preferred: String,
    pub styles: Vec<String>,
    pub views: Vec<u8>,
    pub bounds: [i16; 4],
    pub anchors: BTreeMap<String, [f64; 2]>,
    pub controls: BTreeMap<String, [i8; 2]>,
    pub motion: Option<Motion>,
    pub profile: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Motion {
    pub amplitude: f64,
    pub speed: f64,
    pub smile: f64,
    pub period: f64,
    pub lid: f64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Profile {
    pub voice: String,
    pub delivery: String,
    pub modulate: bool,
    pub intent: String,
    pub persona: String,
    pub script: String,
    /// Tape speed applied to the shared voices, 0.75 deep to 1.35 small.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pitch: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub personality: Option<Personality>,
}

/// The conversational part of GamingDen's persona contract, as data.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Personality {
    pub bio: String,
    pub speech_style: String,
    pub traits: Traits,
    pub lines: Lines,
    pub max_words: u8,
    pub topics_avoid: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Traits {
    pub warmth: f64,
    pub mischief: f64,
    pub patience: f64,
    pub talkativeness: f64,
    pub competitiveness: f64,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Lines {
    pub greet_new: Vec<String>,
    pub thinking: Vec<String>,
    pub idle: Vec<String>,
    pub farewell: Vec<String>,
    pub fallback: Vec<String>,
}

pub fn identifier(id: &str) -> bool {
    id.starts_with(|c: char| c.is_ascii_lowercase())
        && id.len() <= 40
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

pub fn check_ids(ids: &[String]) -> Result<()> {
    let mut seen = HashSet::new();
    for id in ids {
        ensure!(identifier(id), "invalid ID {id}");
        ensure!(seen.insert(id), "duplicate ID {id}");
    }
    Ok(())
}

fn label(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 512 && !value.chars().any(char::is_control)
}

impl Descriptor {
    pub fn validate(&self, id: &str) -> Result<()> {
        ensure!(identifier(id) && id == self.id, "mismatched package ID");
        ensure!(
            self.schema == 1 && self.asset == 1 && self.core == 1,
            "unsupported package, asset or core revision"
        );
        ensure!(
            self.preview == "preview.png"
                && self.profile.as_deref().is_none_or(|p| p == "profile.json"),
            "invalid package path"
        );
        ensure!(
            [&self.name, &self.role, &self.description, &self.provenance]
                .into_iter()
                .all(|s| label(s))
                && self
                    .tags
                    .iter()
                    .chain(&self.collection)
                    .chain(&self.era)
                    .all(|s| label(s)),
            "invalid display metadata"
        );
        check_ids(&self.styles)?;
        ensure!(
            self.styles.contains(&self.preferred),
            "missing preferred style"
        );
        let mut expected = vec![
            "core".to_string(),
            "expressions".into(),
            "features/face".into(),
        ];
        expected.extend(self.styles.iter().map(|s| format!("styles/{s}")));
        ensure!(
            self.dependencies == expected,
            "missing or invalid dependencies"
        );
        ensure!(
            self.bounds == [-160, -160, 160, 160] && self.views == [0, 1],
            "invalid framing or views"
        );
        let anchors = ["neck", "leftEye", "rightEye", "prop", "gaze"];
        ensure!(self.anchors.len() == anchors.len(), "unsupported anchor");
        for key in anchors {
            ensure!(
                self.anchors
                    .get(key)
                    .is_some_and(|a| a.iter().all(|x| x.abs() <= 160.)),
                "invalid anchor {key}"
            );
        }
        let mut controls = BTreeMap::new();
        for key in [
            "smile",
            "brow",
            "leftBrow",
            "rightBrow",
            "asym",
            "lid",
            "gx",
            "gy",
            "tilt",
            "turn",
            "breath",
            "lift",
        ] {
            controls.insert(key.into(), [-1, 1]);
        }
        for key in ["jaw", "roundness", "blink", "view", "tongue"] {
            if key != "tongue" || self.controls.contains_key(key) {
                controls.insert(key.into(), [0, 1]);
            }
        }
        ensure!(self.controls == controls, "unsupported controls or ranges");
        if let Some(m) = &self.motion {
            ensure!(
                (0.0..=2.).contains(&m.amplitude)
                    && (0.1..=4.).contains(&m.speed)
                    && (0.5..=30.).contains(&m.period)
                    && m.smile.abs() <= 1.
                    && m.lid.abs() <= 1.,
                "invalid motion"
            );
        }
        Ok(())
    }
}

pub fn valid_voice(voice: &str) -> bool {
    matches!(voice, "slt" | "rms" | "awb" | "kal16")
}

pub fn valid_delivery(delivery: &str) -> bool {
    matches!(delivery, "happy" | "dry" | "skeptical" | "deadpan")
}

impl Profile {
    pub fn validate(&self) -> Result<()> {
        ensure!(valid_voice(&self.voice), "unknown voice");
        ensure!(valid_delivery(&self.delivery), "unknown delivery");
        ensure!(
            matches!(
                self.intent.as_str(),
                "tease" | "reassure" | "explain" | "challenge" | "sympathize" | "marvel"
            ),
            "unknown intent"
        );
        ensure!(
            label(&self.persona)
                && label(&self.script)
                && self.script.matches("{word}").count() == 1,
            "invalid persona or script"
        );
        ensure!(
            self.pitch.is_none_or(|p| (0.75..=1.35).contains(&p)),
            "invalid pitch"
        );
        self.personality.as_ref().map_or(Ok(()), |p| p.validate())
    }
}

/// Local synthesis reads these lines aloud, so they stay short and plain.
fn spoken(line: &str) -> bool {
    label(line) && line.is_ascii() && line.split_whitespace().count() <= 18
}

impl Personality {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            label(&self.bio)
                && label(&self.speech_style)
                && self.topics_avoid.iter().all(|s| label(s)),
            "invalid biography or speech style"
        );
        let t = &self.traits;
        ensure!(
            [
                t.warmth,
                t.mischief,
                t.patience,
                t.talkativeness,
                t.competitiveness
            ]
            .iter()
            .all(|v| (0.0..=1.).contains(v)),
            "invalid traits"
        );
        ensure!((8..=45).contains(&self.max_words), "invalid word limit");
        let l = &self.lines;
        for (name, lines) in [
            ("greetNew", &l.greet_new),
            ("thinking", &l.thinking),
            ("idle", &l.idle),
            ("farewell", &l.farewell),
            ("fallback", &l.fallback),
        ] {
            ensure!(
                (1..=12).contains(&lines.len()) && lines.iter().all(|s| spoken(s)),
                "invalid {name} lines"
            );
        }
        Ok(())
    }
}
