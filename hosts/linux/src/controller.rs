//! One conversation, without any window toolkit. A view sends select, submit, talk, finish
//! and cancel, then reads the fields and frames. Another host can replace the view.
use crate::audio::{Playback, Recording};
use anyhow::{Context, Result, anyhow};
use psavatar::{Actor, Entry, catalog, surface::*, voice::*};
use std::{
    fs,
    os::unix::fs::PermissionsExt,
    panic::{AssertUnwindSafe, catch_unwind},
    path::Path,
    sync::{
        atomic::Ordering,
        mpsc::{Receiver, Sender, channel},
    },
    thread::JoinHandle,
    time::{Duration, Instant},
};
use tempfile::TempDir;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Listening,
    Thinking,
    Speaking,
}

pub struct Request {
    turn: u64,
    actor: Actor,
    dir: TempDir,
    prompt: String,
    history: Vec<(String, String)>,
}
struct Reply {
    turn: u64,
    dir: TempDir,
    spoken: Result<(String, String)>,
}
pub type Perform = fn(&Request) -> Result<(String, String)>;

fn perform(r: &Request) -> Result<(String, String)> {
    let job = Job {
        dir: r.dir.path(),
        actor: r.actor,
        turn: r.turn,
    };
    let chat: &dyn Conversation = if std::env::var_os("PSAVATAR_URL").is_some() {
        &Endpoint
    } else {
        &Script
    };
    let (user, answer, clip) = job.perform(&r.prompt, &r.history, &Local, chat, &LiveVoice)?;
    clip.save(job.dir)?;
    Ok((user, answer))
}

fn private_dir() -> Result<TempDir> {
    Ok(tempfile::Builder::new()
        .prefix("psavatar-")
        .permissions(fs::Permissions::from_mode(0o700))
        .tempdir()?)
}

pub fn cast() -> impl Iterator<Item = &'static Entry> {
    catalog().iter().filter(|e| e.live.is_some())
}

pub struct Controller {
    pub actor: Actor,
    pub phase: Phase,
    pub turned: bool,
    pub failed: bool,
    pub transcript: String,
    pub history: Vec<(String, String)>,
    muted: bool,
    turn: u64,
    surface: Surface,
    since: Instant,
    opened: Instant,
    recording: Option<Recording>,
    playback: Option<Playback>,
    // Dropping a turn's directory deletes its audio.
    dir: Option<TempDir>,
    requests: Option<Sender<Request>>,
    replies: Receiver<Reply>,
    worker: Option<JoinHandle<()>>,
}

impl Controller {
    pub fn new(muted: bool) -> Result<Self> {
        Self::with(muted, perform)
    }
    fn with(muted: bool, perform: Perform) -> Result<Self> {
        let actor = cast()
            .find(|e| e.descriptor.id == "companion")
            .or_else(|| cast().next())
            .context("No approved voices")?;
        let actor = Actor::parse(&actor.descriptor.id)?;
        let (requests, inbox) = channel::<Request>();
        let (outbox, replies) = channel();
        let worker = std::thread::spawn(move || {
            for r in inbox {
                let spoken = catch_unwind(AssertUnwindSafe(|| perform(&r)))
                    .unwrap_or_else(|_| Err(anyhow!("Voice failure")));
                let _ = fs::remove_file(r.dir.path().join("input.wav"));
                let reply = Reply {
                    turn: r.turn,
                    dir: r.dir,
                    spoken,
                };
                if outbox.send(reply).is_err() {
                    break;
                }
            }
        });
        let mut c = Self {
            actor,
            phase: Phase::Ready,
            turned: false,
            failed: false,
            transcript: String::new(),
            history: vec![],
            muted,
            turn: 0,
            surface: Surface::new(performance(actor, 0, Attention::Idle)?)?,
            since: Instant::now(),
            opened: Instant::now(),
            recording: None,
            playback: None,
            dir: None,
            requests: Some(requests),
            replies,
            worker: Some(worker),
        };
        c.select(actor);
        Ok(c)
    }

    /// Where a typed or recognized message goes next.
    pub fn route() -> String {
        match std::env::var("PSAVATAR_URL") {
            Ok(url) => {
                let host = url.split('/').nth(2).unwrap_or("configured endpoint");
                format!("Text to {}", host.rsplit('@').next().unwrap_or(host))
            }
            Err(_) => "Local, scripted replies".into(),
        }
    }

    fn enter(&mut self, phase: Phase) -> Result<()> {
        let attention = match (phase, &self.dir) {
            (Phase::Speaking, Some(dir)) => Attention::Speaking(dir.path()),
            (Phase::Speaking, None) => return Err(anyhow!("Unable to load performance")),
            (Phase::Ready, _) => Attention::Idle,
            (Phase::Listening, _) => Attention::Listening,
            (Phase::Thinking, _) => Attention::Thinking,
        };
        self.surface
            .show(performance(self.actor, self.turn, attention)?)?;
        self.phase = phase;
        self.since = Instant::now();
        Ok(())
    }

    /// Stop whatever this turn is doing. Late results from it are discarded.
    pub fn cancel(&mut self) {
        self.turn += 1;
        GENERATION.store(self.turn, Ordering::Release);
        self.recording = None;
        self.playback = None;
        self.dir = None;
        self.failed = false;
        self.phase = Phase::Ready;
        if let Err(e) = self.enter(Phase::Ready) {
            self.failed = true;
            self.transcript = e.to_string();
        }
    }
    fn fail(&mut self, error: anyhow::Error) {
        self.cancel();
        self.failed = true;
        self.transcript = error.to_string();
    }
    fn attempt(&mut self, action: impl FnOnce(&mut Self) -> Result<()>) {
        if let Err(e) = action(self) {
            self.fail(e);
        }
    }

    pub fn select(&mut self, actor: Actor) {
        self.actor = actor;
        self.history.clear();
        let d = &actor.entry().descriptor;
        self.transcript = format!("{}, {}. {}", d.name, d.role, d.description);
        self.cancel();
    }

    /// Returns false when the message should stay in the input field.
    pub fn submit(&mut self, text: &str) -> bool {
        let text = text.trim();
        if self.phase != Phase::Ready || text.is_empty() {
            return false;
        }
        if text.len() > 600 {
            self.fail(anyhow!("Shorten your message to 600 bytes."));
            return false;
        }
        self.cancel();
        self.attempt(|c| c.request(text, private_dir()?));
        true
    }

    /// Open the microphone. Only an explicit action may call this.
    pub fn talk(&mut self) {
        if self.phase != Phase::Ready {
            return;
        }
        self.cancel();
        self.attempt(|c| {
            c.dir = Some(private_dir()?);
            c.recording = Some(Recording::start()?);
            c.enter(Phase::Listening)
        });
    }
    pub fn finish(&mut self) {
        let Some(recording) = self.recording.take() else {
            return;
        };
        self.attempt(|c| {
            let dir = c.dir.take().context("No microphone input")?;
            recording.finish(&dir.path().join("input.wav"))?;
            c.request("", dir)
        });
    }
    /// Recognize an existing synthetic recording without a microphone.
    pub fn transcribe(&mut self, wav: &Path) {
        self.cancel();
        self.attempt(|c| {
            let dir = private_dir()?;
            fs::copy(wav, dir.path().join("input.wav"))?;
            c.request("", dir)
        });
    }

    fn request(&mut self, prompt: &str, dir: TempDir) -> Result<()> {
        self.enter(Phase::Thinking)?;
        let request = Request {
            turn: self.turn,
            actor: self.actor,
            dir,
            prompt: prompt.into(),
            history: self.history.clone(),
        };
        self.requests
            .as_ref()
            .and_then(|r| r.send(request).ok())
            .context("Voice failure")
    }

    fn speak(&mut self, reply: Reply) -> Result<()> {
        let (user, answer) = reply.spoken?;
        self.transcript = format!(
            "You: {user}\n{}: {answer}",
            self.actor.entry().descriptor.name
        );
        self.history.push((user, answer));
        let extra = self.history.len().saturating_sub(4);
        self.history.drain(..extra);
        let dir = self.dir.insert(reply.dir);
        self.playback = Some(Playback::start(&dir.path().join("voice.wav"), self.muted)?);
        self.enter(Phase::Speaking)
    }

    /// Advance devices and results. Call about 30 times a second, visible or not.
    pub fn tick(&mut self) {
        while let Ok(reply) = self.replies.try_recv() {
            if reply.turn == self.turn && self.phase == Phase::Thinking {
                self.attempt(|c| c.speak(reply));
            }
        }
        if let Some(r) = &self.recording {
            if r.failed() {
                self.fail(anyhow!("Recording interrupted"));
            } else if r.full() {
                self.finish();
            }
        }
        if let Some(p) = &self.playback {
            if p.failed() || self.since.elapsed() > Duration::from_secs(65) {
                self.fail(anyhow!("Playback interrupted"));
            } else if p.finished() {
                self.cancel();
            }
        }
    }

    /// Time heard during speech, or time in the current state.
    pub fn elapsed_us(&self) -> u64 {
        self.playback
            .as_ref()
            .map_or_else(|| self.since.elapsed().as_micros() as u64, Playback::micros)
    }

    /// 1280×720 opaque RGBA.
    pub fn frame(&mut self) -> Result<&[u8]> {
        let elapsed = self.elapsed_us();
        let idle = self.opened.elapsed().as_micros() as u64;
        Ok(self
            .surface
            .frame(elapsed, idle, self.turned)?
            .premultiplied)
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.cancel();
        self.requests = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(r: &Request) -> Result<(String, String)> {
        let mode = fs::metadata(r.dir.path())?.permissions().mode();
        anyhow::ensure!(mode & 0o777 == 0o700, "public directory");
        match r.prompt.as_str() {
            "panic" => panic!("expected by the test"),
            "slow" => std::thread::sleep(Duration::from_millis(80)),
            _ => {}
        }
        // No voice.wav, so a delivered reply stops before opening a device.
        Ok((r.prompt.clone(), format!("{} heard", r.history.len())))
    }
    fn settle(c: &mut Controller) {
        let start = Instant::now();
        while c.phase == Phase::Thinking && start.elapsed() < Duration::from_secs(5) {
            c.tick();
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(c.phase, Phase::Ready);
    }

    // One test, because the generation counter belongs to the process.
    #[test]
    fn turns() {
        let mut c = Controller::with(true, fake).unwrap();
        assert_eq!(c.actor, Actor::Companion);
        assert!(!c.submit("  ") && !c.failed);
        assert!(!c.submit(&"x".repeat(601)) && c.failed);

        assert!(c.submit("slow"));
        assert!(!c.submit("second") && c.phase == Phase::Thinking);
        c.cancel();
        assert_eq!(c.phase, Phase::Ready);
        std::thread::sleep(Duration::from_millis(160));
        c.tick();
        assert!(c.history.is_empty() && !c.failed, "stale reply was used");

        for _ in 0..6 {
            assert!(c.submit("hello"));
            settle(&mut c);
        }
        assert_eq!(c.history.len(), 4);
        assert_eq!(c.history[3].1, "4 heard");

        c.submit("panic");
        settle(&mut c);
        assert!(c.failed && c.transcript == "Voice failure");

        c.select(Actor::Krampus);
        assert!(c.history.is_empty() && !c.failed);
        assert_eq!(c.frame().unwrap().len(), 1280 * 720 * 4);
    }
}
