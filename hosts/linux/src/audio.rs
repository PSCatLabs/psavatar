//! Default input and output devices. Nothing is opened until a turn asks for it.
use anyhow::{Context, Result, bail, ensure};
use cpal::{
    Device, Error, ErrorKind, FromSample, Sample, SampleFormat, SizedSample, Stream, StreamConfig,
    StreamInstant,
    traits::{DeviceTrait, HostTrait, StreamTrait},
};
use std::{
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

pub const LISTEN_SECONDS: u32 = 30;
const SPEECH_RATE: u32 = 16000;

/// Windowed sinc conversion. Voices use odd rates and recognition needs 16 kHz.
fn resample(input: &[f32], from: u32, to: u32) -> Vec<f32> {
    const REACH: usize = 16;
    const STEPS: usize = 256;
    if from == to || input.is_empty() {
        return input.to_vec();
    }
    let table: Vec<f32> = (0..=REACH * STEPS + 1)
        .map(|i| {
            let x = std::f64::consts::PI * i as f64 / STEPS as f64;
            let sinc = if i == 0 { 1. } else { x.sin() / x };
            let window = if i < REACH * STEPS {
                0.5 + 0.5 * (x / REACH as f64).cos()
            } else {
                0.
            };
            (sinc * window) as f32
        })
        .collect();
    let ratio = f64::from(from) / f64::from(to);
    let scale = ratio.recip().min(1.);
    let reach = REACH as f64 / scale;
    let length = (input.len() as u64 * u64::from(to)).div_ceil(from.into());
    (0..length)
        .map(|n| {
            let at = n as f64 * ratio;
            let first = (at - reach).ceil().max(0.) as usize;
            let last = ((at + reach) as usize).min(input.len() - 1);
            let mut sum = 0.;
            for (k, sample) in input.iter().enumerate().take(last + 1).skip(first) {
                let x = (at - k as f64).abs() * scale * STEPS as f64;
                let i = x as usize;
                sum += sample * (table[i] + (table[i + 1] - table[i]) * (x - i as f64) as f32);
            }
            sum * scale as f32
        })
        .collect()
}

fn watch(failed: &Arc<AtomicBool>) -> impl FnMut(Error) + Send + 'static {
    let failed = failed.clone();
    move |e| {
        // The stream keeps running after these.
        if !matches!(
            e.kind(),
            ErrorKind::DeviceChanged | ErrorKind::Xrun | ErrorKind::RealtimeDenied
        ) {
            failed.store(true, Ordering::Release);
        }
    }
}

/// The first frame of the latest buffer and when it reaches the speaker.
#[derive(Clone, Copy, Default)]
struct Mark {
    frame: u64,
    at: Option<StreamInstant>,
}

impl Mark {
    fn heard(self, now: StreamInstant, rate: u32, total: u64) -> u64 {
        let Some(at) = self.at else { return 0 };
        let frames = |d: std::time::Duration| (d.as_secs_f64() * f64::from(rate)) as u64;
        let frame = if now >= at {
            self.frame + frames(now.duration_since(at))
        } else {
            self.frame.saturating_sub(frames(at.duration_since(now)))
        };
        frame.min(total)
    }
}

pub struct Playback {
    stream: Stream,
    mark: Arc<Mutex<Mark>>,
    failed: Arc<AtomicBool>,
    rate: u32,
    total: u64,
}

impl Playback {
    pub fn start(path: &Path, muted: bool) -> Result<Self> {
        let mut wav = hound::WavReader::open(path)?;
        ensure!(wav.spec().channels == 1, "Unexpected speech format");
        let gain = if muted { 0. } else { 1. / 32768. };
        let samples = wav
            .samples::<i16>()
            .map(|s| Ok(f32::from(s?) * gain))
            .collect::<Result<Vec<_>>>()?;
        let device = cpal::default_host()
            .default_output_device()
            .context("No audio output")?;
        let supported = device.default_output_config().context("No audio output")?;
        let config: StreamConfig = supported.into();
        let rate = config.sample_rate;
        let samples = resample(&samples, wav.spec().sample_rate, rate);
        let total = samples.len() as u64;
        let mark = Arc::new(Mutex::new(Mark::default()));
        let failed = Arc::new(AtomicBool::new(false));
        let build = match supported.sample_format() {
            SampleFormat::F32 => output::<f32>,
            SampleFormat::I16 => output::<i16>,
            SampleFormat::I32 => output::<i32>,
            f => bail!("Unsupported output format {f}"),
        };
        let stream = build(&device, config, samples, mark.clone(), &failed)?;
        stream.play()?;
        Ok(Self {
            stream,
            mark,
            failed,
            rate,
            total,
        })
    }
    /// How much of the performance has been heard. Waits at zero for the device.
    pub fn micros(&self) -> u64 {
        psavatar::clock(self.heard(), self.rate)
    }
    fn heard(&self) -> u64 {
        let mark = *self.mark.lock().unwrap();
        mark.heard(self.stream.now(), self.rate, self.total)
    }
    pub fn finished(&self) -> bool {
        self.heard() >= self.total
    }
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }
}

fn output<T: SizedSample + FromSample<f32>>(
    device: &Device,
    config: StreamConfig,
    samples: Vec<f32>,
    mark: Arc<Mutex<Mark>>,
    failed: &Arc<AtomicBool>,
) -> Result<Stream> {
    let channels = usize::from(config.channels);
    let mut next = 0;
    Ok(device.build_output_stream(
        config,
        move |data: &mut [T], info: &cpal::OutputCallbackInfo| {
            *mark.lock().unwrap() = Mark {
                frame: next as u64,
                at: Some(info.timestamp().playback),
            };
            for frame in data.chunks_mut(channels) {
                frame.fill(T::from_sample(samples.get(next).copied().unwrap_or(0.)));
                next += 1;
            }
        },
        watch(failed),
        None,
    )?)
}

pub struct Recording {
    stream: Stream,
    samples: Arc<Mutex<Vec<f32>>>,
    failed: Arc<AtomicBool>,
    rate: u32,
}

impl Recording {
    pub fn start() -> Result<Self> {
        let missing = "No microphone found. Check the input device or type a message.";
        let device = cpal::default_host()
            .default_input_device()
            .context(missing)?;
        let supported = device.default_input_config().context(missing)?;
        let config: StreamConfig = supported.into();
        let rate = config.sample_rate;
        // Reserved here so the audio thread never allocates.
        let limit = (rate * LISTEN_SECONDS) as usize;
        let samples = Arc::new(Mutex::new(Vec::with_capacity(limit)));
        let failed = Arc::new(AtomicBool::new(false));
        let build = match supported.sample_format() {
            SampleFormat::F32 => input::<f32>,
            SampleFormat::I16 => input::<i16>,
            SampleFormat::I32 => input::<i32>,
            f => bail!("Unsupported microphone format {f}"),
        };
        let stream = build(&device, config, samples.clone(), limit, &failed)
            .context("Microphone unavailable. Check permissions or type a message.")?;
        stream.play()?;
        Ok(Self {
            stream,
            samples,
            failed,
            rate,
        })
    }
    /// The limit is kept by the capture callback, so a hidden window cannot extend it.
    pub fn full(&self) -> bool {
        let samples = self.samples.lock().unwrap();
        samples.len() >= (self.rate * LISTEN_SECONDS) as usize
    }
    pub fn failed(&self) -> bool {
        self.failed.load(Ordering::Acquire)
    }
    /// Close the microphone, then write what recognition expects.
    pub fn finish(self, path: &Path) -> Result<()> {
        drop(self.stream);
        let samples = std::mem::take(&mut *self.samples.lock().unwrap());
        write_speech(&samples, self.rate, path)
    }
}

fn input<T: SizedSample>(
    device: &Device,
    config: StreamConfig,
    samples: Arc<Mutex<Vec<f32>>>,
    limit: usize,
    failed: &Arc<AtomicBool>,
) -> Result<Stream>
where
    f32: FromSample<T>,
{
    let channels = usize::from(config.channels);
    Ok(device.build_input_stream(
        config,
        move |data: &[T], _: &cpal::InputCallbackInfo| {
            let mut samples = samples.lock().unwrap();
            let room = limit - samples.len();
            samples.extend(data.chunks(channels).take(room).map(|frame| {
                frame.iter().map(|&s| f32::from_sample(s)).sum::<f32>() / channels as f32
            }));
        },
        watch(failed),
        None,
    )?)
}

fn write_speech(samples: &[f32], rate: u32, path: &Path) -> Result<()> {
    // A blocked microphone on ChromeOS can look like a working silent one.
    ensure!(
        samples.iter().any(|s| s.abs() > 1e-5),
        "The microphone sent only silence. On a Chromebook, allow Linux to use the microphone in Settings, or type a message."
    );
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: SPEECH_RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut wav = hound::WavWriter::create(path, spec)?;
    for s in resample(samples, rate, SPEECH_RATE) {
        wav.write_sample((s.clamp(-1., 1.) * 32767.) as i16)?;
    }
    Ok(wav.finalize()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f64, rate: u32, seconds: f64) -> Vec<f32> {
        (0..(f64::from(rate) * seconds) as usize)
            .map(|i| (std::f64::consts::TAU * hz * i as f64 / f64::from(rate)).sin() as f32)
            .collect()
    }
    fn level(samples: &[f32]) -> f32 {
        let middle = &samples[samples.len() / 4..samples.len() * 3 / 4];
        (middle.iter().map(|s| s * s).sum::<f32>() / middle.len() as f32).sqrt()
    }

    #[test]
    fn conversion_keeps_speech_and_removes_aliases() {
        let up = resample(&tone(440., 17040, 0.5), 17040, 48000);
        assert_eq!(up.len(), 24000);
        let expected = tone(440., 48000, 0.5);
        for (a, b) in up[2000..22000].iter().zip(&expected[2000..22000]) {
            assert!((a - b).abs() < 0.01);
        }
        assert!(level(&resample(&tone(1000., 48000, 0.5), 48000, 16000)) > 0.69);
        // This would fold to 4 kHz if every third sample were kept.
        assert!(level(&resample(&tone(12000., 48000, 0.5), 48000, 16000)) < 0.01);
        assert!(resample(&[], 48000, 16000).is_empty());
    }

    #[test]
    fn position_follows_the_speaker() {
        let mark = Mark {
            frame: 4800,
            at: Some(StreamInstant::from_millis(1000)),
        };
        let at = |ms| mark.heard(StreamInstant::from_millis(ms), 48000, 9000);
        assert_eq!(Mark::default().heard(StreamInstant::ZERO, 48000, 9000), 0);
        assert_eq!((at(950), at(1000), at(1050)), (2400, 4800, 7200));
        assert_eq!((at(0), at(5000)), (0, 9000));
    }

    #[test]
    fn captured_speech_is_16_khz_mono() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("input.wav");
        assert!(write_speech(&[0.; 48000], 48000, &path).is_err());
        assert!(!path.exists());
        write_speech(&tone(300., 44100, 1.), 44100, &path).unwrap();
        let wav = hound::WavReader::open(&path).unwrap();
        assert_eq!((wav.spec().channels, wav.spec().sample_rate), (1, 16000));
        assert_eq!(wav.duration(), 16000);
    }
}
