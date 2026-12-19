use anyhow::Result;

#[test]
fn pinned_stills() -> Result<()> {
    for name in [
        "pairs", "story", "sheet", "guest", "styles", "portrait", "krampus", "holiday",
    ] {
        let mut ps = pscat::Interp::new();
        ps.gfx_mut().set_transparent_background();
        let src = std::fs::read_to_string(format!("demos/{name}.ps"))?;
        ps.run_str(&src.replace("(lib/actors.ps) run", include_str!("../lib/actors.ps")))?;
        let actual = ps.pages()[0].to_png().unwrap();
        let golden = std::fs::read(format!("gallery/{name}.png"))?;
        assert!(
            actual == golden,
            "unexpected render for {name}: check the gallery"
        );
    }
    Ok(())
}
#[test]
fn scheduled_cues() {
    for hz in [16000_u32, 44100, 48000] {
        let mut errors = vec![];
        for cue in (0..900_000_000_u64).step_by(103117) {
            let frame = (cue * 30).div_ceil(1_000_000);
            let consumed = (frame * hz as u64).div_ceil(30);
            let presented = psavatar::clock(consumed, hz);
            errors.push(presented - cue);
        }
        errors.sort();
        assert!(errors[errors.len() * 95 / 100] < 33_334);
    }
}
