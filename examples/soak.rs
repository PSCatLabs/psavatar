//! Run a 15-minute logical session as fast as the CPU allows.
use psavatar::{Clip, clock, render::Stage};
use std::path::Path;
fn main() -> anyhow::Result<()> {
    let mut total = 0;
    for scene in ["companion-happy", "concierge-dry", "machine-skeptical"] {
        let clip = Clip::read(&Path::new("gallery").join(scene))?;
        let mut stage = Stage::new(clip.meta.actor, 1280)?;
        let mut misses = 0;
        let mut samples = Vec::new();
        for n in 0..9000 {
            let begin = std::time::Instant::now();
            let t = clock(n * 1600, 48000);
            let p = clip.pose(t % clip.meta.duration_us, t);
            std::hint::black_box(stage.frame(p)?);
            let cost = begin.elapsed().as_micros();
            if cost > 33333 {
                misses += 1;
            }
            samples.push(cost);
            total += 1;
        }
        samples.sort();
        println!(
            "{scene} p50 {} us p95 {} us misses {misses}",
            samples[4500], samples[8550]
        );
    }
    assert_eq!(clock(total * 1600, 48000), 900_000_000);
    Ok(())
}
