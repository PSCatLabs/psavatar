use anyhow::{Result, bail};
use psavatar::*;
use std::{env, path::Path};
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.first().map(String::as_str) {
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
        _ => bail!("use bench | talk | smoke INPUT.wav | silent | replay DIR OUT.mp4"),
    }
}
