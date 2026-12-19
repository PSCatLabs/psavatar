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
        "examples/firefly.ps",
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

#[test]
fn page_direction_in_caller_space() -> Result<()> {
    let mut ps = pscat::Interp::new();
    ps.run_str(
        r#"(lib/actors.ps) run Avatar begin 20 dict begin
        /f << /expression /happy /transparent true >> def
        /t << /expression /angry /view 1 >> def
        /m /companion f t .5 mixPose def
        m /smile get .125 sub abs .00001 gt {blend} if
        m /view get 1 ne m /transparent get or {discrete} if
        /machine f t 2 mixPose /smile get -.7 sub abs .00001 gt {overflow} if
        /machine f t -1 mixPose /smile get .95 sub abs .00001 gt {underflow} if
        20 35 translate 12 rotate 2 3 scale
        /boxArgs {-160 -160 320 320 /companion /print} def
        /p boxArgs << >> [0 8] lookAt def
        p /gx get abs .00001 gt p /gy get abs .00001 gt or {zeroDistance} if
        /p boxArgs << >> [300 -392] lookAt def
        p /gx get .6 sub abs .00001 gt p /gy get .8 add abs .00001 gt or {aim} if
        /o {30 60 500 320 /machine /silk} def
        /cue << /tilt -.7 /view 1 /lift .5 >> def
        /aim o cue /face [136.72 8] attachment def
        /r o cue aim lookAt def
        r /gx get 1 sub abs .00001 gt r /gy get abs .00001 gt or {faceSpace} if
        /a o cue anchors def
        /matchPoint {aload pop /y exch def /x exch def aload pop
          y sub abs .00001 gt exch x sub abs .00001 gt or {wrongPoint} if} def
        o cue /torso [0 -135] attachment a /prop get matchPoint
        o cue /face [16.72 8] attachment a /gaze get matchPoint
        cue /gx known f /jaw known or t /tilt known or {mutated} if
        count 0 ne {leak} if end end"#,
    )?;
    Ok(())
}

#[test]
fn lantern_flash() -> Result<()> {
    let clip = Clip::read(Path::new("examples/lumen-silent"))?;
    let pose = clip.directed(2_000_000);
    assert_eq!(pose, clip.directed(2_100_000));
    assert_ne!(pose, clip.sample(2_000_000));
    compare(
        clip.meta.actor,
        "(examples/river-lights/lumen-beat.ps) run",
        pose,
    )
}
