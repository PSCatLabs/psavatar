//! A muted scripted run. It never opens the microphone.
use crate::controller::{Controller, Phase, cast};
use anyhow::{Result, bail, ensure};
use psavatar::Actor;
use std::{
    path::Path,
    time::{Duration, Instant},
};

pub struct Smoke {
    loopback: bool,
    opened: Instant,
    asked: Option<Instant>,
    next: usize,
    interrupted: Option<Instant>,
    pub captured: bool,
    draws: Vec<Duration>,
    gaps: Vec<Duration>,
    drawn: Option<Instant>,
}

pub enum Step {
    Wait,
    /// Save the window, then set captured.
    Capture,
    /// Enter a message through the real text field.
    Type(&'static str),
    /// Press Escape while that field has focus.
    Interrupt,
    Done,
}

impl Smoke {
    pub fn new(loopback: bool) -> Self {
        Self {
            loopback,
            opened: Instant::now(),
            asked: None,
            next: 0,
            interrupted: None,
            captured: false,
            draws: vec![],
            gaps: vec![],
            drawn: None,
        }
    }
    pub fn drew(&mut self, start: Instant) {
        self.draws.push(start.elapsed());
        if let Some(last) = self.drawn.replace(start) {
            self.gaps.push(start - last);
        }
    }
    pub fn step(&mut self, c: &mut Controller) -> Result<Step> {
        let limit = if self.loopback { 300 } else { 60 };
        ensure!(
            self.opened.elapsed() < Duration::from_secs(limit),
            "smoke test timed out"
        );
        if c.failed {
            bail!("{}", c.transcript);
        }
        if c.phase == Phase::Speaking {
            if c.elapsed_us() > 0
                && let Some(asked) = self.asked.take()
            {
                println!("Playback heard after ms {}", asked.elapsed().as_millis());
            }
            if let Some(at) = self.interrupted {
                ensure!(
                    self.next > 1 || at.elapsed() < Duration::from_secs(1),
                    "Escape did not stop playback"
                );
            } else if c.elapsed_us() > 500_000 {
                if !self.captured {
                    return Ok(Step::Capture);
                }
                self.interrupted = Some(Instant::now());
                return Ok(Step::Interrupt);
            }
            return Ok(Step::Wait);
        }
        // A typed message takes a frame or two to arrive.
        if let Some(asked) = self.asked
            && c.phase == Phase::Ready
        {
            ensure!(asked.elapsed().as_secs() < 2, "the message was not sent");
            return Ok(Step::Wait);
        }
        if c.phase != Phase::Ready || self.opened.elapsed() < Duration::from_millis(400) {
            return Ok(Step::Wait);
        }
        let cast: Vec<_> = cast().map(|e| e.descriptor.id.as_str()).collect();
        if self.next > 0 {
            ensure!(!c.history.is_empty(), "turn {} had no reply", self.next);
        }
        if self.next == if self.loopback { 11 } else { cast.len() + 1 } {
            ensure!(self.interrupted.is_some(), "nothing was interrupted");
            return Ok(Step::Done);
        }
        // Interrupt the first take, then complete the rest.
        let id = match self.next {
            0 if !self.loopback && cast.contains(&"krampus") => "krampus",
            n => cast[n.saturating_sub(1) % cast.len()],
        };
        c.select(Actor::parse(id)?);
        ensure!(c.history.is_empty(), "history survived a new actor");
        self.asked = Some(Instant::now());
        self.next += 1;
        if self.loopback {
            c.transcribe(Path::new(&format!("target/question-{}.wav", self.next - 1)));
            return Ok(Step::Wait);
        }
        Ok(Step::Type(if self.next == 1 {
            "Do I get presents?"
        } else {
            "Tell me about the stars."
        }))
    }
    pub fn report(&mut self) -> String {
        let p95 = |v: &mut Vec<Duration>| {
            v.sort();
            v.get(v.len() * 95 / 100)
                .map_or(0., |d| d.as_secs_f64() * 1000.)
        };
        let seconds = self.gaps.iter().sum::<Duration>().as_secs_f64();
        format!(
            "Presented {} frames at {:.1} fps, p95 draw {:.2} ms, p95 interval {:.2} ms, interrupted {}",
            self.draws.len(),
            self.gaps.len() as f64 / seconds,
            p95(&mut self.draws),
            p95(&mut self.gaps),
            self.interrupted.is_some()
        )
    }
}
