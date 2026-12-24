use anyhow::Result;
use psavatar::{package::*, render::Stage, *};
use serde_json::json;
use std::path::Path;

#[test]
fn data_only_validation() -> Result<()> {
    assert!(check_ids(&["a".into(), "a".into()]).is_err());
    for s in ["../escape", "/root", "a) run", "", "bad/path"] {
        assert!(check_ids(&[s.into()]).is_err());
    }
    let entry = Actor::Companion.entry();
    for (key, value) in [
        ("schema", json!(2)),
        ("core", json!(0)),
        ("asset", json!(17)),
        ("preview", json!("../preview.png")),
        ("profile", json!("/tmp/live.json")),
        ("preferred", json!("missing")),
        ("styles", json!(["../bounce"])),
        ("dependencies", json!(["core"])),
        ("views", json!([2])),
        ("controls", json!({"smile":[0,8]})),
        ("anchors", json!({})),
    ] {
        let mut data = serde_json::to_value(&entry.descriptor)?;
        data[key] = value;
        let d: Descriptor = serde_json::from_value(data)?;
        assert!(d.validate("companion").is_err(), "{key}");
    }
    let mut d: Descriptor = serde_json::from_str(include_str!("../cast/companion/avatar.json"))?;
    d.motion.as_mut().unwrap().period = 0.;
    assert!(d.validate("companion").is_err());
    let mut p: Profile = serde_json::from_str(include_str!("../cast/companion/profile.json"))?;
    p.voice = "unknown".into();
    assert!(p.validate().is_err());
    let profile = serde_json::to_value(entry.live.as_ref().unwrap())?;
    for (path, value) in [
        ("/pitch", json!(2)),
        ("/personality/bio", json!(" ")),
        ("/personality/traits/warmth", json!(1.2)),
        ("/personality/maxWords", json!(200)),
        ("/personality/lines/idle", json!([])),
        ("/personality/lines/greetNew/0", json!("caf\u{e9}")),
        ("/personality/lines/greetNew/0", json!("word ".repeat(19))),
    ] {
        let mut data = profile.clone();
        data["pitch"] = json!(1);
        *data.pointer_mut(path).unwrap() = value;
        assert!(
            serde_json::from_value::<Profile>(data)?.validate().is_err(),
            "{path}"
        );
    }
    Ok(())
}

#[test]
fn a_cast_worth_browsing() -> Result<()> {
    let live: Vec<_> = catalog().iter().filter(|e| e.live.is_some()).collect();
    let mut names = std::collections::HashSet::new();
    let mut lines = std::collections::HashSet::new();
    for e in &live {
        let (d, profile) = (&e.descriptor, e.live.as_ref().unwrap());
        assert!(names.insert(&d.name), "two characters named {}", d.name);
        assert!(e.preview.starts_with(b"\x89PNG"));
        assert!(e.matches(&[d.name.as_str()]));
        assert!(!e.matches(&[d.name.as_str(), "no such term"]));
        let prompt = voice::instructions(profile);
        assert!(prompt.contains(&profile.persona) && prompt.contains("Plain text only."));
        // The alternate catalog check gives Pebble a minimal version 1 profile.
        let Some(p) = &profile.personality else {
            assert_eq!(d.id, "pebble");
            continue;
        };
        assert!(d.collection.is_some() && d.era.is_some() && d.motion.is_some());
        assert!(prompt.contains(&p.bio) && prompt.contains(&p.speech_style));
        for line in p.lines.greet_new.iter().chain(&p.lines.fallback) {
            assert!(lines.insert(line), "{} repeats {line:?}", d.id);
        }
    }
    Ok(())
}

#[test]
fn authored_lines_answer_without_a_model() -> Result<()> {
    use psavatar::voice::{Conversation, Greeting, Job, Script};
    let actor = Actor::Companion;
    let profile = actor.profile()?;
    let lines = &profile.personality.as_ref().unwrap().lines;
    let say = |turn, text: &str, history: &[(String, String)]| {
        let job = Job {
            dir: Path::new("."),
            actor,
            turn,
        };
        Script.reply(&job, text, history)
    };
    for turn in 0..9 {
        let job = Job {
            dir: Path::new("."),
            actor,
            turn,
        };
        assert!(
            lines
                .greet_new
                .contains(&Greeting.reply(&job, "Hello", &[])?)
        );
        assert!(lines.greet_new.contains(&say(turn, "Hi, Pip!", &[])?));
        assert!(lines.farewell.contains(&say(turn, "Goodbye", &[])?));
        let first = say(turn, "Tell me about lanterns", &[])?;
        assert_eq!(first, profile.script.replace("{word}", "lanterns"));
        // Later turns alternate the authored fallbacks with the echoed word.
        let second = say(turn, "And boats?", &[("lanterns".into(), first.clone())])?;
        assert!(lines.fallback.contains(&second));
        let third = say(turn, "And boats?", &[("boats".into(), second)])?;
        assert!(third.contains("boats"));
    }
    Ok(())
}

#[test]
fn stable_ids_and_revisions() -> Result<()> {
    for entry in catalog().iter().rev() {
        let actor = Actor::parse(&entry.descriptor.id)?;
        assert!(std::ptr::eq(actor.entry(), entry));
        assert_eq!(actor.profile().is_ok(), entry.live.is_some());
        let mut stage = Stage::new(actor, 640)?;
        let p = silent(actor)?.sample(3_000_000);
        let first = stage.frame(p)?.to_png();
        stage.frame(Pose::default())?;
        assert!(first == stage.frame(p)?.to_png());
    }
    assert!(!CAST.contains(&Actor::parse("pebble")?));
    for actor in CAST {
        let c = Clip::read(&Path::new("gallery").join(format!("{}-silent", actor.id())))?;
        assert_eq!(actor, c.meta.actor);
        let mut meta = serde_json::to_value(&c.meta)?;
        meta["asset"] = json!(2);
        assert!(
            Clip::decode(&meta.to_string(), "")
                .unwrap_err()
                .to_string()
                .contains("revision 2")
        );
    }
    Ok(())
}

#[test]
fn independent_packages_and_order() -> Result<()> {
    for entry in catalog() {
        let id = &entry.descriptor.id;
        let loader = format!("(cast/{id}/load.ps) run");
        let draw = format!(
            "Avatar begin 0 0 192 192 /{id} /auto << /view 1 /smile .52 /asym .32 /gx -.5 >> draw end showpage"
        );
        let other = if id == "companion" {
            "krampus"
        } else {
            "companion"
        };
        let second = format!("(cast/{other}/load.ps) run");
        let expected = std::fs::read(format!("cast/{id}/preview.png"))?;
        for (n, imports) in [
            (1, loader.clone()),
            (2, format!("{loader} {second}")),
            (2, format!("{second} {loader}")),
        ] {
            let mut ps = pscat::Interp::with_page(192, 192).unwrap();
            ps.run_str(&format!(
                "{imports} Avatar /actors get length {n} ne {{ unrelated }} if {draw}"
            ))?;
            assert!(ps.pages()[0].to_png().unwrap() == expected, "{imports}");
        }
    }
    Ok(())
}

// Run only on the reviewed packages, separately from indexing. Use the
// validated identifiers and bounded numbers to check both public APIs.
#[test]
fn advertised_rig_matches_artwork() -> Result<()> {
    for entry in catalog() {
        let d = &entry.descriptor;
        let id = &d.id;
        let mut ps = pscat::Interp::new();
        ps.run_str(&format!(
            r#"
            (cast/{id}/load.ps) run Avatar begin
            /info /{id} describe def
            /points -160 -160 320 320 /{id} /auto << >> anchors def
            info /preferred get /{} ne {{wrongDefault}} if
            info /styles get length {} ne {{wrongStyles}} if
            info /controls get length {} ne {{wrongControls}} if
        "#,
            d.preferred,
            d.styles.len(),
            d.controls.len()
        ))?;
        for style in &d.styles {
            ps.run_str(&format!("info /styles get /{style} known not {{undeclared}} if styles /{style} known not {{unloaded}} if /{id} /{style} resolveStyle /{style} ne {{fallback}} if"))?;
        }
        for (key, [min, max]) in &d.controls {
            ps.run_str(&format!("info /controls get /{key} get aload pop {max} ne exch {min} ne or {{wrongRange}} if"))?;
        }
        for (key, [x, y]) in &d.anchors {
            ps.run_str(&format!("points /{key} get aload pop {y} sub abs .00001 gt exch {x} sub abs .00001 gt or {{wrongAnchor}} if"))?;
        }
        ps.run_str("count 0 ne {leak} if end")?;
    }
    Ok(())
}
