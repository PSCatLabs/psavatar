use anyhow::Result;
use psavatar::{render::Stage, voice::*, *};
use std::path::Path;

#[test]
fn event_boundary() -> Result<()> {
    let mut c = Clip::new(Actor::Machine, 1, 1_000_000);
    let manifest = serde_json::to_string(&c.meta)?;
    c.cue(0, Kind::Expression, "happy", 1., 100_000)?;
    let line = c.lines();
    for bad in [
        line.replace("\"v\":1", "\"v\":2"),
        line.replace("\"turn\":1", "\"turn\":9"),
        line.replace("1.0", "2.0"),
        line.replace("happy", &"X".repeat(512)),
        line.clone() + &line,
    ] {
        assert!(Clip::decode(&manifest, &bad).is_err(), "{bad}");
    }
    assert!(Clip::decode(&manifest.replace("neutral", "untrusted"), "").is_err());
    assert!(Clip::decode(&manifest, &line.replace("{", "{\"extra\":1,")).is_ok());
    assert!(c.cue(0, Kind::Viseme, "exec", 1., 1000).is_err());
    c.cue(100, Kind::Cancel, "stop", 1., 1)?;
    assert!(c.cue(200, Kind::Gesture, "roll", 1., 10000).is_err());
    assert_eq!(
        c.sample(200),
        Clip::new(Actor::Machine, 1, 1000).sample(200)
    );
    Ok(())
}
#[test]
fn clock_drift_and_easing() -> Result<()> {
    for rate in [16000, 44100, 48000] {
        assert_eq!(clock(rate as u64 * 900, rate), 900_000_000);
    }
    let mut c = Clip::new(Actor::Companion, 3, 2_000_000);
    c.cue(0, Kind::Expression, "happy", 0.6, 400000)?;
    assert!(c.sample(0).smile < c.sample(200000).smile);
    assert_eq!(c.sample(400000).smile, c.sample(1500000).smile);
    assert_eq!(c.sample(0).blink, 0.);
    c.cue(500000, Kind::Viseme, "AA", 1., 90000)?;
    c.cue(590000, Kind::Viseme, "MBP", 1., 120000)?;
    assert!(c.sample(570000).jaw > 0.8);
    assert_eq!(c.sample(590000).jaw, 0.);
    assert!(c.sample(650000).smile > 0.6);
    Ok(())
}
#[test]
fn stack_and_graphics_isolation() -> Result<()> {
    let mut ps = pscat::Interp::with_page(640, 320).unwrap();
    ps.run_str(include_str!("../lib/actors.ps"))?;
    ps.run_str("Avatar begin 73 1 2 translate /base countdictstack def
  /before matrix currentmatrix def
  2 { 0 0 320 320 /companion /print << /bogus 9 >> draw
  320 0 320 320 /machine /auto << /view 1 >> draw
  0 0 320 320 /krampus /auto << /view 1 /tongue .8 /jaw .7 >> draw } repeat
  countdictstack base ne {dictLeak} if
  /after matrix currentmatrix def 0 1 5 {dup before exch get exch after exch get ne {ctmLeak} if} for
  count 1 ne {operandLeak} if 73 ne {changedStack} if end showpage")?;
    Ok(())
}
#[test]
fn golden_replays_and_seeks() -> Result<()> {
    for actor in CAST {
        let mut stage = Stage::new(actor, 640)?;
        let clip = silent(actor)?;
        let reference = Clip::read(&Path::new("gallery").join(format!("{}-silent", actor.id())))?;
        let at = |i| clock(i, 30);
        let a = stage.frame(clip.sample(at(45)))?.to_png();
        let b = stage.frame(clip.sample(at(160)))?.to_png();
        assert!(a != b);
        assert!(a == stage.frame(reference.sample(at(45)))?.to_png());
        for i in 0..360 {
            let p = clip.sample(at(i));
            assert_eq!(p, reference.sample(at(i)));
            assert!((0.0..=1.).contains(&p.jaw) && (0.0..=1.).contains(&p.blink));
            assert!((-1.0..=1.).contains(&p.tilt));
        }
    }
    Ok(())
}
#[test]
fn timed_and_untimed_audio() -> Result<()> {
    let mut c = Clip::new(Actor::Machine, 0, 200_000);
    let mut pcm = vec![0; 3200];
    pcm[640..1920].fill(6000);
    align(&mut c, "", &pcm, 16000)?;
    assert_eq!(c.sample(30000).jaw, 0.);
    assert!(c.sample(100000).jaw > 0.5);
    assert_eq!(c.sample(190000).jaw, 0.);
    for name in [
        "companion-happy",
        "companion-skeptical",
        "companion-dry",
        "machine-skeptical",
        "krampus-deadpan",
        "concierge-dry",
    ] {
        let dir = Path::new("gallery").join(name);
        let c = Clip::read(&dir)?;
        assert!(c.lines().contains("\"EE\""));
        let w = hound::WavReader::open(dir.join("voice.wav"))?;
        assert_eq!(
            c.meta.duration_us,
            clock(w.duration().into(), w.spec().sample_rate)
        );
        assert_eq!(c.sample(c.meta.duration_us).jaw, 0.);
    }
    Ok(())
}
#[test]
fn holiday_delivery_preserves_phonemes_with_small_timing_offsets() -> Result<()> {
    let actor = Actor::parse("krampus")?;
    assert_eq!(actor.voice(), "kal16");
    assert_eq!(actor.delivery(), "deadpan");
    let samples = vec![0; 64000];
    let mut clip = Clip::new(actor, 1, 4_000_000);
    align(&mut clip, "iy:1.85 m:3.7", &samples, 16000)?;
    assert!(clip.lines().contains("\"EE\""));
    assert_eq!(clip.sample(2_000_000).jaw, 0.);
    let mut off = Clip::new(actor, 1, 4_000_000);
    align(&mut off, "iy:1.85 m:3.1", &samples, 16000)?;
    assert!(!off.lines().contains("\"EE\""));
    assert_eq!(off.sample(1_000_000).jaw, 0.);
    Ok(())
}

struct Fixture;
impl SpeechRecognizer for Fixture {
    fn recognize(&self, _: &Job) -> Result<String> {
        Ok("Tell me stories".into())
    }
}
impl Synthesizer for Fixture {
    fn speak(&self, j: &Job, _: &str, _: &str) -> Result<Clip> {
        let mut c = Clip::new(j.actor, j.turn, 100_000);
        align(&mut c, "aa:0.08 pau:0.1", &[100; 1600], 16000)?;
        Ok(c)
    }
}
#[test]
fn offline_turn_and_failures() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let j = Job {
        dir: temp.path(),
        actor: Actor::Companion,
        turn: 0,
    };
    let (u, a, c) = j.perform("", &[], &Fixture, &Script, &Fixture)?;
    assert!(u.contains("stories") && a.contains("stories") && c.sample(60000).jaw > 0.8);
    assert!(Local.recognize(&j).is_err());
    assert!(
        j.perform(&"A".repeat(700), &[], &Fixture, &Script, &Fixture)
            .is_err()
    );
    assert!(
        Job { turn: 2, ..j }
            .perform("", &[], &Fixture, &Script, &Fixture)
            .is_err()
    );
    assert!(parse_reply("{}").is_err());
    assert_eq!(
        parse_reply(r#"{"choices":[{"message":{"content":"(foo) run"}}]}"#)?,
        "(foo) run"
    );
    Ok(())
}
