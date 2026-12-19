use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use std::f64::consts::TAU;
pub mod render;

pub fn clock(samples: u64, rate: u32) -> u64 {
    ((samples as u128 * 1_000_000) / rate as u128) as u64
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Actor {
    #[default]
    Companion,
    Concierge,
    Machine,
    Krampus,
}
pub const CAST: [Actor; 4] = [
    Actor::Companion,
    Actor::Concierge,
    Actor::Machine,
    Actor::Krampus,
];
impl Actor {
    pub fn id(self) -> &'static str {
        ["companion", "concierge", "machine", "krampus"][self as usize]
    }
    pub fn parse(name: &str) -> Result<Self> {
        CAST.into_iter()
            .find(|a| a.id() == name)
            .ok_or_else(|| anyhow::anyhow!("Unknown actor"))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Mood,
    Expression,
    Gesture,
    Intent,
    Viseme,
    State,
    Cancel,
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub v: u8,
    pub turn: u64,
    pub seq: u32,
    pub at_us: u64,
    pub kind: Kind,
    pub name: String,
    #[serde(default = "full")]
    pub intensity: f64,
    #[serde(default = "span")]
    pub duration_us: u64,
}
fn full() -> f64 {
    1.
}
fn span() -> u64 {
    350000
}
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Manifest {
    pub v: u8,
    pub asset: u8,
    pub actor: Actor,
    pub turn: u64,
    pub seed: u64,
    pub duration_us: u64,
    pub view: bool,
    pub audio: Option<String>,
    pub initial: String,
}
#[derive(Clone, Debug)]
pub struct Clip {
    pub meta: Manifest,
    events: Vec<Event>,
}
#[derive(Default, Debug, Clone, Copy, PartialEq)]
pub struct Pose {
    pub smile: f64,
    pub brow: f64,
    pub asym: f64,
    pub lid: f64,
    pub jaw: f64,
    pub roundness: f64,
    pub gx: f64,
    pub gy: f64,
    pub tilt: f64,
    pub turn: f64,
    pub blink: f64,
    pub breath: f64,
    pub lift: f64,
    pub view: bool,
}
fn smooth(x: f64) -> f64 {
    psanim::ease::ease("smooth", unit(x)).unwrap()
}
fn unit(x: f64) -> f64 {
    x.clamp(0., 1.)
}
fn signed(x: f64) -> f64 {
    x.clamp(-1., 1.)
}
fn noise(seed: u64, n: u64) -> f64 {
    let mut k = seed.wrapping_add(n.wrapping_mul(0x9e3779b97f4a7c15));
    k = (k ^ (k >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    k = (k ^ (k >> 27)).wrapping_mul(0x94d049bb133111eb);
    (k ^ (k >> 31)) as f64 / u64::MAX as f64
}
fn face(name: &str) -> [f64; 5] {
    // corners, brow height, lateral difference, lid opening, silent jaw
    match name {
        "happy" => [0.95, 0.48, 0.15, -0.12, 0.38],
        "sad" => [-0.86, 0.45, -0.25, -0.65, 0.],
        "angry" => [-0.7, -0.94, 0.08, -0.44, 0.],
        "fearful" => [-0.69, 0.77, 0.27, 0.7, 0.22],
        "surprised" => [0., 0.91, 0., 0.72, 0.88],
        "disgusted" => [-0.54, -0.36, 0.59, -0.55, 0.16],
        "skeptical" => [0.19, -0.19, 0.94, -0.54, 0.],
        "dry" => [0.42, -0.37, -0.44, -0.61, 0.],
        _ => [0.; 5],
    }
}
fn mouth(name: &str) -> (f64, f64) {
    match name {
        "AA" => (0.92, 0.08),
        "O" => (0.69, 0.94),
        "EE" => (0.41, 0.),
        "FV" => (0.12, 0.1),
        "mid" => (0.31, 0.26),
        _ => (0., 0.),
    }
}
impl Clip {
    pub fn new(actor: Actor, turn: u64, duration_us: u64) -> Self {
        Self {
            meta: Manifest {
                v: 1,
                asset: 1,
                actor,
                turn,
                seed: 73,
                duration_us,
                view: false,
                audio: None,
                initial: "neutral".into(),
            },
            events: vec![],
        }
    }
    pub fn decode(manifest: &str, lines: &str) -> Result<Self> {
        ensure!(
            manifest.len() < 4096 && lines.len() <= 2_000_000,
            "oversized stream"
        );
        let meta: Manifest = serde_json::from_str(manifest)?;
        ensure!(
            meta.v == 1
                && meta.asset == 1
                && meta.initial == "neutral"
                && (1..=900_000_000).contains(&meta.duration_us)
                && meta.audio.as_deref().is_none_or(|a| a == "voice.wav"),
            "unsupported manifest"
        );
        let mut c = Self {
            meta,
            events: vec![],
        };
        for line in lines.lines() {
            c.push(serde_json::from_str(line)?)?;
        }
        Ok(c)
    }
    pub fn lines(&self) -> String {
        self.events
            .iter()
            .map(|e| serde_json::to_string(e).unwrap() + "\n")
            .collect()
    }
    pub fn push(&mut self, e: Event) -> Result<()> {
        ensure!(
            e.v == 1
                && e.turn == self.meta.turn
                && self.events.len() < 8192
                && e.at_us <= self.meta.duration_us
                && (1..=60_000_000).contains(&e.duration_us)
                && (0.0..=1.0).contains(&e.intensity)
                && e.name.len() <= 32,
            "invalid cue"
        );
        ensure!(
            self.events
                .last()
                .is_none_or(|p| p.kind != Kind::Cancel && p.seq < e.seq && p.at_us <= e.at_us),
            "stale or canceled"
        );
        if e.kind == Kind::Viseme
            && !matches!(
                e.name.as_str(),
                "AA" | "O" | "EE" | "FV" | "mid" | "MBP" | "rest"
            )
        {
            bail!("unknown viseme")
        }
        self.events.push(e);
        Ok(())
    }
    pub fn cue(
        &mut self,
        at: u64,
        kind: Kind,
        name: &str,
        amount: f64,
        duration: u64,
    ) -> Result<()> {
        self.push(Event {
            v: 1,
            turn: self.meta.turn,
            seq: self.events.last().map_or(1, |e| e.seq.saturating_add(1)),
            at_us: at,
            kind,
            name: name.to_owned(),
            intensity: amount,
            duration_us: duration,
        })
    }
    pub fn sample(&self, t: u64) -> Pose {
        self.pose(t, t)
    }
    pub fn pose(&self, t: u64, idle_us: u64) -> Pose {
        let actor = self.meta.actor;
        let (amp, speed, rest, period) = match actor {
            Actor::Companion => (1., 1.13, 0.27, 3.1),
            Actor::Concierge => (0.58, 0.82, 0.1, 4.1),
            Actor::Machine => (0.8, 1.45, 0., 4.8),
            Actor::Krampus => (0.94, 0.91, -0.08, 3.65),
        };
        let seed = self.meta.seed;
        let time = idle_us as f64 / 1e6;
        let epoch = (time / period) as u64;
        let phase = time % period - period * (0.28 + 0.53 * noise(seed, epoch + 5));
        let blink = smooth(1. - phase.abs() / 0.115);
        let k = (time * speed / 1.85) as u64;
        let look = |n| noise(seed, n) * 2. - 1.;
        let x = look(k) + (look(k + 1) - look(k)) * smooth((time * speed % 1.85 - 0.7) * 5.);
        let mut p = Pose {
            view: self.meta.view,
            blink,
            breath: (time * 1.79).sin() * amp,
            gx: x * 0.39,
            gy: 0.12 * (time * 0.82).sin(),
            tilt: 0.12 * x * amp,
            turn: x * 0.19,
            smile: rest,
            ..Pose::default()
        };
        let mut expression = [0.; 5];
        let mut speech = None;
        let mut previous = (0_u64, 0., 0.);
        let mut mood = 0.;
        let mut state = [0.; 2];
        for e in &self.events[..self.events.partition_point(|e| e.at_us <= t)] {
            let age = t - e.at_us;
            let u = age as f64 / e.duration_us as f64;
            let a = e.intensity;
            match e.kind {
                Kind::Cancel => {
                    return Self {
                        meta: self.meta.clone(),
                        events: vec![],
                    }
                    .pose(0, idle_us);
                }
                Kind::State => {
                    for (v, name) in state.iter_mut().zip(["listening", "thinking"]) {
                        *v += (if e.name == name { a } else { 0. } - *v) * smooth(u)
                    }
                }
                Kind::Mood => {
                    let val = if e.name == "bright" {
                        a
                    } else if e.name == "quiet" {
                        -a
                    } else {
                        0.
                    };
                    mood += (val - mood) * smooth(u)
                }
                Kind::Expression => {
                    for (v, target) in expression.iter_mut().zip(face(&e.name)) {
                        *v += (target * a - *v) * smooth(u)
                    }
                }
                Kind::Viseme => {
                    let (j, r) = mouth(&e.name);
                    let (last, prev) = if e.at_us > previous.0 + 45000 {
                        (0., 0.)
                    } else {
                        (previous.1, previous.2)
                    };
                    previous = (e.at_us + e.duration_us, j * a, r);
                    let f = if e.name == "MBP" {
                        1.
                    } else {
                        smooth(age as f64 / 32000.)
                    };
                    speech = Some((last + (j * a - last) * f, prev + (r - prev) * f));
                    if age >= e.duration_us + 45000 {
                        speech = Some((0., 0.));
                    } else if age >= e.duration_us {
                        let w = 1. - smooth((age - e.duration_us) as f64 / 45000.);
                        speech = Some((j * a * w, r * w));
                    }
                }
                Kind::Intent => {
                    let hold = smooth(u / 0.25) * (1. - smooth((u - 0.64) / 0.36)) * a * amp;
                    match e.name.as_str() {
                        "reassure" => {
                            p.smile += hold * 0.36;
                            p.tilt += hold * 0.38;
                        }
                        "tease" => {
                            p.smile += hold * 0.41;
                            p.turn -= hold * 0.42;
                        }
                        "marvel" => {
                            p.gy += hold * 0.48;
                            p.lift += hold * 0.6;
                        }
                        "challenge" => {
                            p.tilt -= hold * 0.61;
                            p.gx += hold * 0.27;
                        }
                        "explain" => {
                            p.lift += hold * 0.46;
                            p.turn += hold * 0.57;
                        }
                        "sympathize" => {
                            p.lift -= hold * 0.25;
                            p.tilt += hold * 0.58;
                        }
                        _ => {}
                    }
                }
                Kind::Gesture => {
                    let u = u * speed;
                    if u >= 1. {
                        continue;
                    }
                    let weight = amp * a;
                    let hold = smooth(u / 0.3) * (1. - smooth((u - 0.63) / 0.37)) * weight;
                    let beat = hold - 0.36 * weight * (smooth(u / 0.1) - smooth((u - 0.1) / 0.15));
                    match e.name.as_str() {
                        "nod" => {
                            p.lift -= beat;
                            p.tilt += beat * 0.29
                        }
                        "shake" => p.turn += hold * (TAU * u * 1.7).sin(),
                        "glance" => {
                            p.gx += hold;
                            p.turn += hold * 0.72
                        }
                        "roll" => {
                            p.gy += hold;
                            p.gx += hold * (TAU * u).sin()
                        }
                        "sigh" => {
                            p.lift -= hold;
                            p.blink += hold;
                            p.tilt -= hold * 0.5
                        }
                        "smile" => p.smile += hold,
                        "pause" => {
                            p.gy += hold * 0.8;
                            p.tilt += hold * 0.5
                        }
                        _ => {}
                    }
                }
            }
        }
        let [listen, think] = state;
        let [smile, brow, asym, lid, jaw] = expression;
        p.gx = signed(p.gx * (1. - listen) + think * 0.59);
        p.gy = signed(p.gy + think * 0.66);
        p.smile = signed(p.smile + smile + mood * 0.18);
        p.brow = signed(brow + listen * 0.42);
        p.asym = signed(asym + think * 0.5);
        p.lid = signed(lid + listen * 0.23 - if actor == Actor::Krampus { 0.19 } else { 0. });
        p.tilt = signed(p.tilt + listen * 0.36 - think * 0.27 + asym * 0.23);
        p.turn = signed(p.turn);
        p.blink = unit(p.blink);
        p.lift = signed(p.lift + listen * 0.33 + mood * 0.19);
        p.breath = signed(p.breath * (1. + mood * 0.33));
        let (j, r) = speech.unwrap_or((jaw, if jaw > 0.7 { 0.85 } else { 0. }));
        p.jaw = unit(j);
        p.roundness = unit(r);
        p
    }
}

pub fn silent(actor: Actor) -> Result<Clip> {
    use Kind::*;
    let mut c = Clip::new(actor, 1, 12_000_000);
    for (ms, kind, name, len) in [
        (0, State, "listening", 350),
        (700, Gesture, "nod", 800),
        (1850, Gesture, "glance", 820),
        (2850, State, "thinking", 490),
        (3200, Expression, "skeptical", 650),
        (3800, Gesture, "pause", 1000),
        (4900, State, "idle", 460),
        (5150, Gesture, "shake", 1000),
        (5400, Expression, "surprised", 320),
        (6650, Expression, "sad", 820),
        (7350, Gesture, "sigh", 1160),
        (8700, Mood, "bright", 1300),
        (8900, Expression, "happy", 550),
        (9450, Gesture, "nod", 880),
        (10900, Expression, "neutral", 840),
    ] {
        c.cue(ms * 1000, kind, name, 0.93, len * 1000)?;
    }
    Ok(c)
}
mod host;
pub mod voice;
