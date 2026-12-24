//! Local speech and a text-only chat boundary. No child invokes a shell.
use crate::*;
use anyhow::Context;
use serde_json::{Value, json};
use std::{
    env,
    io::{Read, Write},
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};
pub static GENERATION: AtomicU64 = AtomicU64::new(0);
pub const LINE: &str = "Well, that changes everything. Shall we try it again?";
pub struct Job<'a> {
    pub dir: &'a Path,
    pub actor: Actor,
    pub turn: u64,
}
pub trait SpeechRecognizer {
    fn recognize(&self, job: &Job) -> Result<String>;
}
pub trait Synthesizer {
    fn speak(&self, job: &Job, text: &str, reading: &str) -> Result<Clip>;
}
pub trait Conversation {
    fn reply(&self, job: &Job, prompt: &str, history: &[(String, String)]) -> Result<String>;
}
pub struct Local;
pub const HOLIDAY_LINE: &str =
    "I checked the list twice. You're on it three times. That's impressive.";

// The live route may override timbre. Scripted exports always use the cast defaults.
pub struct LiveVoice;
impl Synthesizer for LiveVoice {
    fn speak(&self, job: &Job, text: &str, reading: &str) -> Result<Clip> {
        job.actor.profile()?;
        let override_voice = env::var("PSAVATAR_VOICE").ok();
        synthesize(
            job,
            text,
            reading,
            override_voice.as_deref().unwrap_or(job.actor.voice()),
        )
    }
}
impl Actor {
    pub fn voice(self) -> &'static str {
        self.profile().map_or("", |p| &p.voice)
    }
    pub fn delivery(self) -> &'static str {
        self.profile().map_or("", |p| &p.delivery)
    }
}
pub struct Script;
/// An authored introduction. The visitor asked for it with a button, so nothing is transcribed.
pub struct Greeting;
pub struct Endpoint;
fn valid(text: &str) -> Result<()> {
    ensure!(
        !text.trim().is_empty() && text.len() <= 600 && !text.contains('\0'),
        "Expected 1–600 bytes of speech"
    );
    Ok(())
}
impl Job<'_> {
    fn check(&self) -> Result<()> {
        ensure!(self.turn == GENERATION.load(Ordering::Acquire), "Canceled");
        Ok(())
    }
    fn run(&self, cmd: &mut Command, input: &[u8]) -> Result<String> {
        self.check()?;
        let mut output = tempfile::tempfile()?;
        let start = Instant::now();
        let mut child = cmd
            .env_remove("PSAVATAR_KEY")
            .stdin(Stdio::piped())
            .stdout(output.try_clone()?)
            .stderr(Stdio::null())
            .spawn()
            .context("Tool unavailable. Run bash scripts/setup.sh")?;
        if let Some(mut stdin) = child.stdin.take() {
            let _ = stdin.write_all(input);
        }
        loop {
            if let Some(status) = child.try_wait()? {
                ensure!(
                    status.success(),
                    "Adapter failed. Check setup, endpoint and credentials."
                );
                break;
            }
            if self.check().is_err() || start.elapsed() > Duration::from_secs(40) {
                let _ = child.kill();
                let _ = child.wait();
                bail!("Canceled or timed out");
            }
            std::thread::sleep(Duration::from_millis(8));
        }
        use std::io::Seek;
        output.rewind()?;
        ensure!(output.metadata()?.len() <= 65536, "Oversized response");
        let mut s = String::new();
        output.read_to_string(&mut s)?;
        self.check()?;
        Ok(s)
    }
    pub fn perform(
        &self,
        typed: &str,
        history: &[(String, String)],
        stt: &dyn SpeechRecognizer,
        chat: &dyn Conversation,
        voice: &dyn Synthesizer,
    ) -> Result<(String, String, Clip)> {
        self.check()?;
        let profile = self.actor.profile()?;
        let started = Instant::now();
        let user = if typed.is_empty() {
            stt.recognize(self)?
        } else {
            typed.to_string()
        };
        valid(&user)?;
        self.check()?;
        let recognized = Instant::now();
        let answer = chat.reply(self, &user, history)?;
        valid(&answer)?;
        self.check()?;
        let answered = Instant::now();
        let mut c = voice.speak(self, &answer, self.actor.delivery())?;
        self.check()?;
        // Choose a short semantic beat without putting drawing instructions in the prompt.
        let intent = if answer.contains("sorry") {
            "sympathize"
        } else if answer.contains('!') {
            "marvel"
        } else if answer.contains('?') {
            "challenge"
        } else {
            &profile.intent
        };
        c.events.insert(
            0,
            Event {
                v: 1,
                turn: self.turn,
                seq: 0,
                at_us: 0,
                kind: Kind::Intent,
                name: intent.into(),
                intensity: 0.8,
                duration_us: 1_350_000,
            },
        );
        if env::var_os("PSAVATAR_METRICS").is_some() {
            eprintln!(
                "STT {} chat {} TTS {} ms",
                (recognized - started).as_millis(),
                (answered - recognized).as_millis(),
                answered.elapsed().as_millis()
            );
        }
        Ok((user, answer, c))
    }
}
impl SpeechRecognizer for Local {
    fn recognize(&self, job: &Job) -> Result<String> {
        let file = job.dir.join("input.wav");
        let mut wav = hound::WavReader::open(&file)?;
        ensure!(
            wav.spec().channels == 1
                && wav.spec().sample_rate == 16000
                && (3200..=496000).contains(&wav.duration()),
            "Expected 0.2–31 s mono 16 kHz audio"
        );
        ensure!(
            wav.samples::<i16>()
                .filter_map(Result::ok)
                .filter(|s| s.unsigned_abs() > 280)
                .take(160)
                .count()
                == 160,
            "No speech detected"
        );
        let model = env::var_os("PSAVATAR_WHISPER_MODEL")
            .unwrap_or_else(|| "target/ggml-tiny.en.bin".into());
        ensure!(
            Path::new(&model).is_file(),
            "Missing Whisper model. Run bash scripts/setup.sh"
        );
        let s = job.run(
            Command::new("target/whisper/build/bin/whisper-cli")
                .args(["-np", "-nt", "-m"])
                .arg(model)
                .arg("-f")
                .arg(file),
            &[],
        )?;
        ensure!(
            !s.contains("[BLANK_AUDIO]") && !s.trim().is_empty(),
            "No speech recognized"
        );
        Ok(s.trim().into())
    }
}
impl Conversation for Greeting {
    fn reply(&self, job: &Job, _: &str, _: &[(String, String)]) -> Result<String> {
        let profile = job.actor.profile()?;
        Ok(match &profile.personality {
            Some(p) => pick(&p.lines.greet_new, job.turn).into(),
            None => format!("Hello. I am {}.", profile.persona),
        })
    }
}
fn pick(lines: &[String], turn: u64) -> &str {
    &lines[(turn % lines.len() as u64) as usize]
}
impl Conversation for Script {
    fn reply(&self, job: &Job, prompt: &str, history: &[(String, String)]) -> Result<String> {
        let profile = job.actor.profile()?;
        let words: Vec<_> = prompt
            .split_whitespace()
            .map(|s| s.trim_matches(|c: char| !c.is_alphabetic()))
            .filter(|s| !s.is_empty() && s.chars().all(char::is_alphabetic))
            .collect();
        // Hellos, goodbyes and every later turn can use the character's own lines.
        if let Some(lines) = profile.personality.as_ref().map(|p| &p.lines) {
            let said = |options: &[&str]| {
                words.len() <= 4
                    && words
                        .iter()
                        .any(|w| options.contains(&w.to_lowercase().as_str()))
            };
            if said(&["bye", "goodbye", "farewell", "goodnight"]) {
                return Ok(pick(&lines.farewell, job.turn).into());
            }
            if said(&["hello", "hi", "hey", "greetings"]) {
                return Ok(pick(&lines.greet_new, job.turn).into());
            }
            if let Some((_, last)) = history.last()
                && !lines.fallback.contains(last)
            {
                return Ok(pick(&lines.fallback, job.turn).into());
            }
        }
        let word = words
            .iter()
            .filter(|s| {
                !matches!(
                    **s,
                    "about" | "there" | "something" | "could" | "would" | "please"
                )
            })
            .max_by_key(|s| s.len())
            .filter(|s| s.len() < 36)
            .unwrap_or(&"that");
        Ok(profile.script.replace("{word}", word))
    }
}
/// Everything a chat model is told about a character.
pub fn instructions(profile: &package::Profile) -> String {
    let persona = &profile.persona;
    let Some(p) = &profile.personality else {
        return format!(
            "You are {persona}. Reply in two short spoken English sentences. Plain text only."
        );
    };
    let avoid = if p.topics_avoid.is_empty() {
        String::new()
    } else {
        format!(" Politely avoid {}.", p.topics_avoid.join(", "))
    };
    format!(
        "You are {persona}.\nAbout you: {}\nHow you speak: {}\nStay in character.{avoid} Reply in one or two short spoken English sentences, at most {} words. Plain text only.",
        p.bio, p.speech_style, p.max_words
    )
}
pub fn parse_reply(s: &str) -> Result<String> {
    let value: Value = serde_json::from_str(s).map_err(|_| anyhow::anyhow!("Invalid chat JSON"))?;
    let text = value["choices"][0]["message"]["content"]
        .as_str()
        .context("Missing assistant message")?
        .trim();
    valid(text)?;
    Ok(text.into())
}
impl Conversation for Endpoint {
    fn reply(&self, job: &Job, prompt: &str, history: &[(String, String)]) -> Result<String> {
        let url = env::var("PSAVATAR_URL")?;
        ensure!(
            url.starts_with("https://")
                || url.starts_with("http://127.0.0.1:")
                    && url.split('/').nth(2).is_some_and(|s| s
                        .strip_prefix("127.0.0.1:")
                        .is_some_and(|v| v.parse::<u16>().is_ok())),
            "Use HTTPS or HTTP on 127.0.0.1 with a port"
        );
        let profile = job.actor.profile()?;
        // Two tokens a word leaves room for punctuation and names within the authored limit.
        let budget = profile
            .personality
            .as_ref()
            .map_or(56, |p| u32::from(p.max_words) * 2)
            .max(56);
        let mut messages = vec![json!({"role":"system","content":instructions(profile)})];
        for (u, a) in history.iter().skip(history.len().saturating_sub(4)) {
            valid(u)?;
            valid(a)?;
            messages.push(json!({"role":"user","content":u}));
            messages.push(json!({"role":"assistant","content":a}));
        }
        messages.push(json!({"role":"user","content":prompt}));
        let body = serde_json::to_vec(
            &json!({"model":env::var("PSAVATAR_MODEL").context("Set PSAVATAR_MODEL")?,"messages":messages,"max_tokens":budget}),
        )?;
        let mut cmd = Command::new("/usr/bin/curl");
        cmd.args([
            "-q",
            "-fsS",
            "--globoff",
            "--noproxy",
            "127.0.0.1",
            "--max-time",
            "30",
            "--max-filesize",
            "65536",
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            "--url",
            &url,
        ]);
        let mut header = tempfile::NamedTempFile::new()?;
        if let Ok(token) = env::var("PSAVATAR_KEY") {
            ensure!(
                token.bytes().all(|b| b.is_ascii_graphic()) && !token.is_empty(),
                "Invalid API key"
            );
            writeln!(header, "Authorization: Bearer {token}")?;
            cmd.arg("-H").arg(format!("@{}", header.path().display()));
        }
        parse_reply(&job.run(&mut cmd, &body)?)
    }
}
pub fn align(c: &mut Clip, timing: &str, samples: &[i16], rate: u32) -> Result<()> {
    ensure!(rate >= 8000 && !samples.is_empty(), "invalid audio");
    let mut times = vec![];
    let mut end = 0.;
    let mut offset = 0.;
    for token in timing.split_whitespace() {
        let (ph, t) = token.split_once(':').context("Invalid phoneme data")?;
        let t = t.parse::<f64>()?;
        ensure!((0.0..120.).contains(&t), "Invalid segment");
        if offset + t < end {
            offset = end;
        }
        end = offset + t;
        let name = match ph {
            "m" | "b" | "p" => "MBP",
            "pau" | "sil" => "rest",
            "f" | "v" => "FV",
            "ow" | "uw" | "ao" | "w" | "oy" | "uh" => "O",
            "iy" | "ih" | "ey" | "eh" => "EE",
            "aa" | "ah" | "ae" | "ay" | "aw" => "AA",
            _ => "mid",
        };
        times.push((name, end));
    }
    let mut start = 0;
    // kal16 segment durations can differ slightly from the final waveform.
    // Normalize modest offsets and use the envelope for larger mismatches.
    if end > 0.
        && (end * 1e6 - c.meta.duration_us as f64).abs()
            < (c.meta.duration_us as f64 * 0.10).max(200000.)
    {
        for (name, t) in times {
            let next = (t / end * c.meta.duration_us as f64).round() as u64;
            if next > start {
                c.cue(start, Kind::Viseme, name, 1., next - start)?;
                start = next;
            }
        }
    } else {
        // Conservative RMS proxy for untimed audio. Never infer phonemes from level.
        for chunk in samples.chunks(rate as usize / 25) {
            let rms = (chunk.iter().map(|&s| f64::from(s).powi(2)).sum::<f64>()
                / chunk.len() as f64)
                .sqrt();
            let len = clock(chunk.len() as u64, rate);
            c.cue(
                start,
                Kind::Viseme,
                "AA",
                ((rms - 200.) / 5200.).clamp(0., 0.7),
                len,
            )?;
            start += len;
        }
    }
    Ok(())
}
impl Synthesizer for Local {
    fn speak(&self, job: &Job, text: &str, reading: &str) -> Result<Clip> {
        synthesize(job, text, reading, job.actor.voice())
    }
}
/// Offline takes can cast a local voice without configuring a live persona.
pub fn synthesize(job: &Job, text: &str, reading: &str, voice: &str) -> Result<Clip> {
    let live = job.actor.entry().live.as_ref();
    let modulate = live.is_some_and(|p| p.modulate);
    valid(text)?;
    ensure!(
        package::valid_voice(voice),
        "Choose kal16, slt, rms or awb for PSAVATAR_VOICE"
    );
    let file = job.dir.join("voice.wav");
    let speed = match reading {
        "happy" => 1.065,
        "dry" => 0.92,
        "deadpan" => 0.84,
        _ => 1.0,
    } * live.and_then(|p| p.pitch).unwrap_or(1.);
    let timing = job.run(
        Command::new("target/flite/bin/flite")
            .args(["-voice", voice, "-psdur", "-f", "/dev/stdin", "-o"])
            .arg(&file),
        text.as_bytes(),
    )?;
    let mut wav = hound::WavReader::open(&file)?;
    let rate = wav.spec().sample_rate;
    ensure!(
        wav.spec().channels == 1
            && rate >= 8000
            && wav.duration() > 0
            && wav.duration() < rate * 60,
        "Unexpected speech format"
    );
    let mut samples = wav
        .samples::<i16>()
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut spec = wav.spec();
    drop(wav);
    spec.sample_rate = (rate as f64 * speed) as u32;
    {
        let mut out = hound::WavWriter::create(file, spec)?;
        for (i, s) in samples.iter_mut().enumerate() {
            if modulate {
                *s = (f64::from(*s) * (0.76 + 0.34 * (TAU * 37. * i as f64 / rate as f64).sin()))
                    as i16;
            }
            out.write_sample(*s)?;
        }
        out.finalize()?;
    }
    let mut c = Clip::new(job.actor, job.turn, clock(samples.len() as u64, rate));
    c.meta.audio = Some("voice.wav".into());
    let (gesture, delay) = match reading {
        "happy" => ("nod", 0.13),
        "dry" => ("roll", 0.37),
        "deadpan" => ("roll", 0.26),
        _ => ("shake", 0.23),
    };
    let deadpan = reading == "deadpan";
    c.cue(
        0,
        Kind::Expression,
        if deadpan { "dry" } else { reading },
        0.87,
        320000,
    )?;
    align(&mut c, &timing, &samples, rate)?;
    c.meta.duration_us = clock(samples.len() as u64, spec.sample_rate);
    for e in &mut c.events {
        e.at_us = (e.at_us as f64 / speed).round() as u64;
        e.duration_us = (e.duration_us as f64 / speed).round() as u64;
    }
    // Interleave authored beats with synthesis time, then assign wire order.
    for (frac, kind, name, len) in [
        (delay, Kind::Gesture, gesture, 990000),
        (
            0.62,
            Kind::Gesture,
            if deadpan { "nod" } else { "glance" },
            740000,
        ),
        (0.84, Kind::Expression, "neutral", 600000),
    ] {
        c.events.push(Event {
            turn: job.turn,
            v: 1,
            at_us: (c.meta.duration_us as f64 * frac) as u64,
            kind,
            name: name.into(),
            duration_us: len,
            intensity: 0.85,
            seq: 0,
        });
    }
    if deadpan {
        for (frac, name) in [(0.38, "skeptical"), (0.71, "happy")] {
            c.events.push(Event {
                turn: job.turn,
                v: 1,
                at_us: (c.meta.duration_us as f64 * frac) as u64,
                kind: Kind::Expression,
                name: name.into(),
                duration_us: 260000,
                intensity: 0.87,
                seq: 0,
            });
        }
    }
    c.events.sort_by_key(|e| e.at_us);
    for (i, e) in c.events.iter_mut().enumerate() {
        e.seq = i as u32 + 1;
    }
    Ok(c)
}
