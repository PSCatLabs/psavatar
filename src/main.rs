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
        Some("silent") => {
            for actor in CAST {
                let dir = Path::new("gallery").join(format!("{}-silent", actor.id()));
                let c = silent(actor)?;
                c.save(&dir)?;
                c.movie(&dir, &dir.with_extension("mp4"))?;
            }
            Ok(())
        }
        _ => bail!("use bench | silent | replay DIR OUT.mp4"),
    }
}
