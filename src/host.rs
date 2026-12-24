//! Single-window bridge. Frames stay on the main thread, model jobs run on a worker.
use crate::{voice::*, *};
use std::{
    cell::RefCell,
    ffi::{CStr, CString, c_char},
    path::Path,
    sync::atomic::Ordering,
};

struct Surface {
    stage: render::Stage,
    clip: Clip,
    last: Option<Pose>,
    entering: Option<Pose>,
}
thread_local! {static SURFACE:RefCell<Option<Surface>>=const{RefCell::new(None)};}

#[unsafe(no_mangle)]
pub extern "C" fn avatar_reset(turn: u64) {
    GENERATION.store(turn, Ordering::Release);
}

#[unsafe(no_mangle)]
extern "C" fn avatar_catalog() -> *mut c_char {
    #[derive(Serialize)]
    struct Card<'a> {
        #[serde(flatten)]
        descriptor: &'a package::Descriptor,
        personality: Option<&'a package::Personality>,
    }
    let live: Vec<_> = catalog()
        .iter()
        .filter_map(|e| {
            Some(Card {
                descriptor: &e.descriptor,
                personality: e.live.as_ref()?.personality.as_ref(),
            })
        })
        .collect();
    CString::new(serde_json::to_string(&live).unwrap_or_default())
        .unwrap_or_default()
        .into_raw()
}

// Static PNG bytes. The caller never frees them.
#[unsafe(no_mangle)]
unsafe extern "C" fn avatar_preview(id: *const c_char, length: *mut usize) -> *const u8 {
    let found = unsafe { string(id) }.and_then(|id| Actor::parse(&id));
    match found {
        Ok(actor) if !length.is_null() => {
            let png = actor.entry().preview;
            unsafe { *length = png.len() };
            png.as_ptr()
        }
        _ => std::ptr::null(),
    }
}

fn live_actor(id: &str) -> Result<Actor> {
    let actor = Actor::parse(id)?;
    actor.profile()?;
    Ok(actor)
}

// All string arguments come from scoped Swift withCString calls.
unsafe fn string(p: *const c_char) -> Result<String> {
    ensure!(!p.is_null(), "null input");
    Ok(unsafe { CStr::from_ptr(p) }.to_str()?.into())
}

#[unsafe(no_mangle)]
unsafe extern "C" fn avatar_reply(
    turn: u64,
    id: *const c_char,
    path: *const c_char,
    input: *const c_char,
    history: *const c_char,
    greeting: bool,
) -> *mut c_char {
    let result = std::panic::catch_unwind(|| -> Result<String> {
        let path = unsafe { string(path)? };
        let job = Job {
            dir: Path::new(&path),
            actor: live_actor(&unsafe { string(id)? })?,
            turn,
        };
        let history: Vec<(String, String)> = serde_json::from_str(&unsafe { string(history)? })?;
        let provider: &dyn Conversation = if greeting {
            &Greeting
        } else if std::env::var_os("PSAVATAR_URL").is_some() {
            &Endpoint
        } else {
            &Script
        };
        let (u, a, c) = job.perform(
            &unsafe { string(input)? },
            &history,
            &Local,
            provider,
            &LiveVoice,
        )?;
        c.save(job.dir)?;
        Ok(serde_json::to_string(&[u, a])?)
    });
    let message = match result {
        Ok(Ok(s)) => s,
        Ok(Err(e)) => format!("{e}"),
        Err(_) => "Voice failure".into(),
    };
    CString::new(message).unwrap_or_default().into_raw()
}

#[unsafe(no_mangle)]
unsafe extern "C" fn avatar_free(s: *mut c_char) {
    if !s.is_null() {
        drop(unsafe { CString::from_raw(s) })
    }
}

#[unsafe(no_mangle)]
unsafe extern "C" fn avatar_state(id: *const c_char, mode: u32, path: *const c_char) -> bool {
    let result = std::panic::catch_unwind(|| {
        SURFACE.with_borrow_mut(|surface| -> Result<()> {
            let actor = live_actor(&unsafe { string(id)? })?;
            let mut clip = Clip::new(actor, GENERATION.load(Ordering::Acquire), 900_000_000);
            match mode {
                1 | 2 => clip.cue(
                    0,
                    Kind::State,
                    if mode == 1 { "listening" } else { "thinking" },
                    1.,
                    240000,
                )?,
                3 => {
                    let dir = unsafe { string(path)? };
                    let loaded = Clip::read(Path::new(&dir))?;
                    ensure!(
                        loaded.meta.actor == actor && loaded.meta.turn == clip.meta.turn,
                        "stale turn"
                    );
                    clip = loaded;
                }
                0 => {}
                _ => bail!("unsupported mode"),
            }
            if let Some(s) = surface
                && s.clip.meta.actor == actor
            {
                s.entering = s.last;
                s.clip = clip;
            } else {
                *surface = Some(Surface {
                    stage: render::Stage::new(actor, 1280)?,
                    clip,
                    last: None,
                    entering: None,
                });
            }
            Ok(())
        })
    });
    matches!(result, Ok(Ok(())))
}

// Pixel memory is borrowed until the next frame or state change on this thread.
#[unsafe(no_mangle)]
extern "C" fn avatar_frame(samples: u64, rate: u32, idle: u64, view: bool) -> *const u8 {
    std::panic::catch_unwind(|| {
        SURFACE.with_borrow_mut(|surface| {
            let Some(s) = surface else {
                return std::ptr::null();
            };
            if rate == 0 {
                return std::ptr::null();
            }
            let elapsed=clock(samples,rate);
            let mut p = s.clip.pose(elapsed, idle);
            // Ease changes of attention. Lip closure and blinking keep their own clocks.
            if let Some(from)=s.entering{
                let w=smooth(elapsed as f64/170000.);
                macro_rules! blend {($($field:ident),*)=>{$(p.$field=from.$field*(1.-w)+p.$field*w;)*}}
                blend!(tilt,turn,smile,brow,asym,lid,lift,gx,gy);
                if w>=1.{s.entering=None;}
            }
            s.last=Some(p);
            p.view = view;
            match s.stage.frame(p) {
                Ok(f) => f.premultiplied.as_ptr(),
                Err(_) => std::ptr::null(),
            }
        })
    })
    .unwrap_or(std::ptr::null())
}
