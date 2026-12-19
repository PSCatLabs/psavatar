//! Single scripted take. Keep speech and the encoder's output local until success.
use anyhow::{Context, Result, bail, ensure};
use psavatar::{
    Actor, Clip,
    package::{valid_delivery, valid_voice},
    voice::{Job, synthesize},
};
use std::{fs, io::Read, path::Path};

const USAGE: &str = "psavatar movie ID OUT.mp4 [--voice slt|rms|awb|kal16] [--delivery happy|dry|skeptical|deadpan] [--turned] [--save-clip] < script.txt
Read a short English script from stdin (1–600 UTF-8 bytes). Use catalog for IDs.
Illustration-only actors require --voice and default to happy delivery.
--save-clip also creates OUT/ with editable v1 events, manifest and synthetic speech.
Use fresh output names. Run bash scripts/setup.sh --movie to prepare local tools.";

pub fn export(args: &[String]) -> Result<()> {
    if matches!(args, [help] if help == "--help") {
        println!("{USAGE}");
        return Ok(());
    }
    let [id, path, options @ ..] = args else {
        bail!("{USAGE}");
    };
    let actor = Actor::parse(id)?;
    let mut voice = None;
    let mut delivery = None;
    let mut turned = false;
    let mut save = false;
    let mut options = options.iter();
    while let Some(flag) = options.next() {
        match flag.as_str() {
            "--voice" if voice.is_none() => {
                let value = options.next().context(USAGE)?;
                ensure!(valid_voice(value), "Unknown voice. {USAGE}");
                voice = Some(value.as_str());
            }
            "--delivery" if delivery.is_none() => {
                let value = options.next().context(USAGE)?;
                ensure!(valid_delivery(value), "Unknown delivery. {USAGE}");
                delivery = Some(value.as_str());
            }
            "--turned" if !turned => turned = true,
            "--save-clip" if !save => save = true,
            _ => bail!("{USAGE}"),
        }
    }
    let profile = actor.entry().live.as_ref();
    let voice = voice
        .or_else(|| profile.map(|p| p.voice.as_str()))
        .context("Illustration-only actor. Specify --voice slt, rms, awb or kal16")?;
    let delivery = delivery.unwrap_or_else(|| profile.map_or("happy", |p| p.delivery.as_str()));
    let out = Path::new(path);
    ensure!(
        out.extension().is_some_and(|e| e == "mp4"),
        "Expected OUT.mp4"
    );
    let replay = out.with_extension("");
    ensure!(!out.try_exists()?, "Movie already exists");
    ensure!(
        !save || !replay.try_exists()?,
        "Replay directory already exists"
    );
    let mut script = String::new();
    std::io::stdin().take(601).read_to_string(&mut script)?;
    ensure!(script.len() <= 600, "Expected at most 600 bytes of speech");
    let script = script.trim();
    ensure!(
        script.chars().any(char::is_alphanumeric),
        "Expected spoken text"
    );
    ensure!(
        Path::new("target/flite/bin/flite").is_file(),
        "Run bash scripts/setup.sh --movie"
    );
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    let scratch = tempfile::tempdir_in(parent)?;
    let dir = scratch.path();
    let job = Job {
        dir,
        actor,
        turn: 0,
    };
    let mut clip = synthesize(&job, script, delivery, voice)?;
    clip.meta.view = turned;
    clip.save(dir)?;
    let encoded = tempfile::Builder::new()
        .suffix(".mp4")
        .tempfile_in(parent)?
        .into_temp_path();
    Clip::read(dir)?.movie(dir, &encoded)?;
    if save {
        fs::create_dir(&replay)?;
        for name in ["clip.json", "events.jsonl", "voice.wav"] {
            fs::rename(dir.join(name), replay.join(name))?;
        }
        println!("Replay {}", replay.display());
    }
    encoded.persist_noclobber(out)?;
    println!(
        "{} • {:.2} s • {}",
        actor.id(),
        clip.meta.duration_us as f64 / 1e6,
        out.display()
    );
    Ok(())
}
