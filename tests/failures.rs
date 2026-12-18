use anyhow::Result;
use psavatar::{voice::*, *};

#[test]
fn reject_silence_before_model_loading() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let job = Job {
        dir: dir.path(),
        actor: Actor::Machine,
        turn: 0,
    };
    let path = dir.path().join("input.wav");
    let mut writer = hound::WavWriter::create(
        &path,
        hound::WavSpec {
            channels: 1,
            sample_rate: 16000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    for _ in 0..16000 {
        writer.write_sample(0_i16)?;
    }
    writer.finalize()?;
    assert!(
        Local
            .recognize(&job)
            .unwrap_err()
            .to_string()
            .contains("No speech")
    );
    std::fs::write(path, b"not a WAV")?;
    assert!(Local.recognize(&job).is_err());
    Ok(())
}

#[test]
fn interruption_pause_and_missing_channels() -> Result<()> {
    let mut c = Clip::new(Actor::Concierge, 13, 2_000_000);
    c.meta.seed = 976;
    c.meta.view = true;
    let rest = c.sample(500000);
    c.cue(0, Kind::Gesture, "no-such-gesture", 1., 1_000_000)?;
    assert_eq!(rest, c.sample(500000));
    c.cue(0, Kind::Intent, "challenge", 0.9, 900000)?;
    assert!(c.sample(500000).tilt < rest.tilt);
    c.cue(200000, Kind::Viseme, "O", 1., 500000)?;
    assert_eq!(c.pose(300000, 500000).jaw, c.pose(300000, 800000).jaw);
    assert!(c.cue(0, Kind::State, "idle", 1., 90000).is_err());
    c.cue(500000, Kind::Cancel, "stop", 1., 1)?;
    assert_eq!(rest, c.sample(500000));
    assert!(parse_reply(r#"{"error":{"code":"invalid_api_key"}}"#).is_err());
    assert!(parse_reply(r#"{"choices":[{"message":{"content":null}}]}"#).is_err());
    Ok(())
}
