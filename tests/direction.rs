use anyhow::Result;
use psavatar::{render::Stage, *};
use std::path::Path;

fn compare(actor: Actor, direction: &str, pose: Pose) -> Result<()> {
    let mut ps = pscat::Interp::with_page(640, 360).unwrap();
    let id = actor.id();
    ps.run_str(&format!(
        "(cast/{id}/load.ps) run Avatar begin 0 0 640 360 /{id} /auto {direction} draw end showpage"
    ))?;
    let pages = ps.pages();
    let actual = pages[0].premultiplied_rgba8();
    let mut stage = Stage::new(actor, 640)?;
    let film = stage.frame(pose)?.premultiplied;
    assert!(film == actual, "{id} {direction} {pose:?}");
    Ok(())
}

#[test]
fn held_glance() -> Result<()> {
    let clip = Clip::read(Path::new("examples/letter-silent"))?;
    let t = clock(42, 30);
    let pose = clip.directed(t);
    assert_eq!(pose, clip.directed(t + 100000));
    assert_ne!(pose, clip.sample(t));
    compare(clip.meta.actor, "(examples/letter-beat.ps) run", pose)
}

#[test]
fn expressions_match_playback() -> Result<()> {
    for actor in [Actor::Companion, Actor::Machine] {
        for name in [
            "neutral",
            "happy",
            "sad",
            "angry",
            "fearful",
            "surprised",
            "disgusted",
            "skeptical",
            "dry",
            "unknown",
        ] {
            for amount in [0.4, 1.] {
                let mut clip = Clip::new(actor, 1, 1_000_000);
                clip.cue(0, Kind::Expression, name, amount, 100_000)?;
                compare(
                    actor,
                    &format!("<< /expression /{name} /intensity {amount} >>"),
                    clip.directed(500_000),
                )?;
            }
        }
    }
    Ok(())
}

#[test]
fn direction_and_placement() -> Result<()> {
    let mut ps = pscat::Interp::new();
    ps.run_str(
        r#"(lib/actors.ps) run Avatar begin
    /machine /midnight resolveStyle /silk ne {styleLeak} if
    /companion /unknown resolveStyle /bounce ne {unknownStyle} if
    /machine describe /controls get /tongue known {badRig} if
    /krampus describe /controls get /tongue known not {missingTongue} if
    /p /machine << /expression /happy /intensity 2 /gx -8 /brow -.25 /tongue 1 /head 12 >> pose def
    p /smile get .95 ne p /brow get -.25 ne or p /gx get -1 ne or {override} if
    p /tongue known p /head known or {unsupported} if
    /companion << /expression /happy /intensity -1 >> pose /smile get 0 ne {intensity} if
    /companion << /expression /missing >> pose /jaw get 0 ne {fallback} if
    2 3 scale 40 90 translate
    /a 10 30 640 640 /companion /print << /lift 1 /view 1 >> anchors def
    a /neck get 1 get 218 ne {neckPosition} if
    a /prop get 0 get 426 ne {pinPosition} if
    a /leftEye get 0 get 270 ne {leftPosition} if
    a /rightEye get 0 get 450.8 sub abs .0001 gt {rightPosition} if
    count 0 ne {leak} if end"#,
    )?;
    Ok(())
}

#[test]
fn repeatable_pages() -> Result<()> {
    for path in [
        "examples/airmail.ps",
        "examples/direction.ps",
        "examples/wash.ps",
    ] {
        let page = std::fs::read_to_string(path)?;
        let render = || -> Result<Vec<u8>> {
            let mut ps = pscat::Interp::new();
            ps.run_str(&page)?;
            ps.run_str("count 0 ne {leak} if")?;
            assert_eq!(ps.pages().len(), 1);
            Ok(ps.pages()[0].to_png()?)
        };
        assert!(render()? == render()?, "{path}");
    }
    Ok(())
}
