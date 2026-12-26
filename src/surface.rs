//! One live actor on a stage, shared by the native hosts.
use crate::{render::Stage, *};
use std::path::Path;

#[derive(Clone, Copy)]
pub enum Attention<'a> {
    Idle,
    Listening,
    Thinking,
    /// A saved clip for the current turn.
    Speaking(&'a Path),
}

/// The performance behind a live state. A clip from another actor or turn is refused.
pub fn performance(actor: Actor, turn: u64, attention: Attention) -> Result<Clip> {
    let mut clip = Clip::new(actor, turn, 900_000_000);
    let state = match attention {
        Attention::Idle => return Ok(clip),
        Attention::Listening => "listening",
        Attention::Thinking => "thinking",
        Attention::Speaking(dir) => {
            let loaded = Clip::read(dir)?;
            ensure!(
                loaded.meta.actor == actor && loaded.meta.turn == turn,
                "stale turn"
            );
            return Ok(loaded);
        }
    };
    clip.cue(0, Kind::State, state, 1., 240000)?;
    Ok(clip)
}

pub struct Surface {
    stage: Stage,
    clip: Clip,
    last: Option<Pose>,
    entering: Option<Pose>,
}

impl Surface {
    pub fn new(clip: Clip) -> Result<Self> {
        Ok(Self {
            stage: Stage::new(clip.meta.actor, 1280)?,
            clip,
            last: None,
            entering: None,
        })
    }

    /// Ease into the next performance, or change the stage for another actor.
    pub fn show(&mut self, clip: Clip) -> Result<()> {
        if self.clip.meta.actor == clip.meta.actor {
            self.entering = self.last;
            self.clip = clip;
        } else {
            *self = Self::new(clip)?;
        }
        Ok(())
    }

    /// Draw 1280×720 premultiplied RGBA. The pixels are borrowed until the next call.
    pub fn frame(
        &mut self,
        elapsed_us: u64,
        idle_us: u64,
        view: bool,
    ) -> Result<psanim::Frame<'_>> {
        let mut p = self.clip.pose(elapsed_us, idle_us);
        // Ease changes of attention. Lip closure and blinking keep their own clocks.
        if let Some(from) = self.entering {
            let w = smooth(elapsed_us as f64 / 170000.);
            macro_rules! blend {($($field:ident),*)=>{$(p.$field=from.$field*(1.-w)+p.$field*w;)*}}
            blend!(tilt, turn, smile, brow, asym, lid, lift, gx, gy);
            if w >= 1. {
                self.entering = None;
            }
        }
        self.last = Some(p);
        p.view = view;
        self.stage.frame(p)
    }
}
