use crate::*;
use std::{
    fs,
    io::Write,
    path::Path,
    process::{Command, Stdio},
    time::Instant,
};

pub struct Stage(psanim::Movie);
impl Stage {
    pub fn new(actor: Actor, width: u32) -> Result<Self> {
        ensure!(matches!(width, 640 | 960 | 1280), "unsupported viewport");
        let h = width * 9 / 16;
        let source = format!(
            "<< /Size [{width} {h}] /Duration 1 /FPS 30 >> animation
  {}
  Avatar begin actors length 1 ne {{ invalidPackage }} if
  actors {{ pop /selected exch def }} forall end
  /scene {{ Avatar begin 0 0 {width} {h} selected /auto <<
  /smile /smile signal /brow /brow signal /asym /asym signal /lid /lid signal
  /gx /gx signal /gy /gy signal /tilt /tilt signal /turn /turn signal
  /blink /blink signal /breath /breath signal /lift /lift signal /view /view signal
  /jaw /jaw signal /roundness /roundness signal >> draw end }} def",
            actor.entry().modules.join("\n")
        );
        let options = psanim::Options {
            budget: psanim::Budget::untrusted(),
            read_roots: Some(vec![]),
            ..Default::default()
        };
        Ok(Self(psanim::Movie::load(&source, &options)?))
    }
    pub fn frame(&mut self, p: Pose) -> Result<psanim::Frame<'_>> {
        macro_rules! send{($($key:ident),*)=>{$(self.0.set_signal(stringify!($key),p.$key);)*}}
        send!(
            smile, brow, asym, lid, gx, gy, tilt, turn, blink, breath, lift, jaw, roundness
        );
        self.0.set_signal("view", u8::from(p.view) as f64);
        Ok(self.0.render_at(0.)?)
    }
}
impl Clip {
    pub fn save(&self, dir: &Path) -> Result<()> {
        self.meta.actor.require_asset(self.meta.asset)?;
        fs::create_dir_all(dir)?;
        fs::write(
            dir.join("clip.json"),
            serde_json::to_string_pretty(&self.meta)?,
        )?;
        fs::write(dir.join("events.jsonl"), self.lines())?;
        Ok(())
    }
    pub fn read(dir: &Path) -> Result<Self> {
        let load = |s: &str, max| -> Result<String> {
            let path = dir.join(s);
            ensure!(path.metadata()?.len() <= max, "oversized input");
            Ok(fs::read_to_string(path)?)
        };
        Self::decode(&load("clip.json", 4096)?, &load("events.jsonl", 2_000_000)?)
    }
    pub fn movie(&self, dir: &Path, out: &Path) -> Result<()> {
        self.meta.actor.require_asset(self.meta.asset)?;
        let mut stage = Stage::new(self.meta.actor, 960)?;
        let mut cmd = Command::new("ffmpeg");
        cmd.args([
            "-loglevel",
            "error",
            "-y",
            "-f",
            "rawvideo",
            "-pixel_format",
            "rgba",
            "-video_size",
            "960x540",
            "-framerate",
            "30",
            "-i",
            "-",
        ]);
        if self.meta.audio.is_some() {
            let path = dir.join("voice.wav");
            let wav = hound::WavReader::open(&path)?;
            ensure!(
                wav.spec().channels == 1
                    && (8000..=96000).contains(&wav.spec().sample_rate)
                    && clock(wav.duration().into(), wav.spec().sample_rate)
                        == self.meta.duration_us,
                "audio mismatch"
            );
            cmd.args(["-f", "wav", "-i"])
                .arg(path)
                .args(["-c:a", "aac"]);
        }
        let mut ff = cmd
            .args([
                "-c:v",
                "libx264",
                "-crf",
                "18",
                "-pix_fmt",
                "yuv420p",
                "-movflags",
                "+faststart",
            ])
            .arg(out)
            .stdin(Stdio::piped())
            .spawn()?;
        let result = (|| -> Result<()> {
            let mut input = ff.stdin.take().unwrap();
            for i in 0..(self.meta.duration_us * 30).div_ceil(1_000_000) {
                input.write_all(stage.frame(self.sample(clock(i, 30)))?.premultiplied)?;
            }
            Ok(())
        })();
        let status = ff.wait()?;
        result?;
        ensure!(status.success(), "encoding failed");
        Ok(())
    }
}
pub fn benchmark(actors: &[Actor]) -> Result<()> {
    for &actor in actors {
        let mut stage = Stage::new(actor, 1280)?;
        let c = silent(actor)?;
        let mut times = vec![];
        for i in 0..360 {
            let start = Instant::now();
            std::hint::black_box(stage.frame(c.sample(clock(i, 30)))?);
            times.push(start.elapsed().as_micros());
        }
        times.sort();
        println!(
            "{actor:?} median {} us p95 {} us missed {}/360",
            times[180],
            times[342],
            times.iter().filter(|&&n| n > 33333).count()
        );
    }
    Ok(())
}
