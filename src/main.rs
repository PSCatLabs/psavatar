use anyhow::{Result, bail};
use psavatar::*;
use std::{env, path::Path};
mod movie;
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str) {
        Some("catalog") => {
            let entries: Vec<_> = catalog()
                .iter()
                .filter(|e| {
                    args[1..].iter().all(|q| {
                        let d = &e.descriptor;
                        match q.as_str() {
                            "--live" => e.live.is_some(),
                            "--gallery" => CAST.iter().any(|a| a.id() == d.id),
                            _ => [&d.id, &d.name, &d.role]
                                .into_iter()
                                .chain(&d.tags)
                                .chain(&d.styles)
                                .chain(d.controls.keys())
                                .any(|s| s.to_lowercase().contains(&q.to_lowercase())),
                        }
                    })
                })
                .collect();
            println!("{}", serde_json::to_string_pretty(&entries)?);
            Ok(())
        }
        Some("movie") => movie::export(&args[1..]),
        Some("bench") => render::benchmark(),
        Some("replay") if args.len() == 3 => {
            let dir = Path::new(&args[1]);
            Clip::read(dir)?.movie(dir, Path::new(&args[2]))
        }
        Some("talk") => {
            use voice::*;
            for (actor, reading) in CAST
                .into_iter()
                .map(|a| (a, a.delivery()))
                .chain([(Actor::Companion, "dry"), (Actor::Companion, "skeptical")])
            {
                let dir = Path::new("gallery").join(format!("{}-{reading}", actor.id()));
                std::fs::create_dir_all(&dir)?;
                let c = Local.speak(
                    &Job {
                        dir: &dir,
                        actor,
                        turn: 0,
                    },
                    if actor == Actor::Krampus {
                        HOLIDAY_LINE
                    } else {
                        LINE
                    },
                    reading,
                )?;
                c.save(&dir)?;
                Clip::read(&dir)?.movie(&dir, &dir.with_extension("mp4"))?;
            }
            Ok(())
        }
        Some("smoke") if args.len() == 2 => {
            use voice::*;
            let temp = tempfile::tempdir()?;
            std::fs::copy(&args[1], temp.path().join("input.wav"))?;
            let job = Job {
                dir: temp.path(),
                actor: Actor::Companion,
                turn: 0,
            };
            let (u, a, c) = job.perform("", &[], &Local, &Script, &Local)?;
            println!("{u} → {a} ({} us)", c.meta.duration_us);
            Ok(())
        }
        Some("silent") => {
            for actor in CAST {
                let dir = Path::new("gallery").join(format!("{}-silent", actor.id()));
                let c = silent(actor)?;
                c.save(&dir)?;
                c.movie(&dir, &dir.with_extension("mp4"))?;
            }
            Ok(())
        }
        _ => bail!(
            "use catalog [--live] [--gallery] [QUERY...] | bench | movie --help | talk | smoke INPUT.wav | silent | replay DIR OUT.mp4"
        ),
    }
}
