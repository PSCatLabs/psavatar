//! Single-window bridge. Frames stay on the main thread, model jobs run on a worker.
use crate::{surface::*, voice::*, *};
use std::{
    cell::RefCell,
    ffi::{CStr, CString, c_char},
    path::Path,
    sync::atomic::Ordering,
};

thread_local! {static SURFACE:RefCell<Option<Surface>>=const{RefCell::new(None)};}

#[unsafe(no_mangle)]
pub extern "C" fn avatar_reset(turn: u64) {
    GENERATION.store(turn, Ordering::Release);
}

#[unsafe(no_mangle)]
extern "C" fn avatar_catalog() -> *mut c_char {
    let live: Vec<_> = catalog()
        .iter()
        .filter(|e| e.live.is_some())
        .map(|e| &e.descriptor)
        .collect();
    CString::new(serde_json::to_string(&live).unwrap_or_default())
        .unwrap_or_default()
        .into_raw()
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
) -> *mut c_char {
    let result = std::panic::catch_unwind(|| -> Result<String> {
        let path = unsafe { string(path)? };
        let job = Job {
            dir: Path::new(&path),
            actor: live_actor(&unsafe { string(id)? })?,
            turn,
        };
        let history: Vec<(String, String)> = serde_json::from_str(&unsafe { string(history)? })?;
        let provider: &dyn Conversation = if std::env::var_os("PSAVATAR_URL").is_some() {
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
            let turn = GENERATION.load(Ordering::Acquire);
            let dir;
            let attention = match mode {
                0 => Attention::Idle,
                1 => Attention::Listening,
                2 => Attention::Thinking,
                3 => {
                    dir = unsafe { string(path)? };
                    Attention::Speaking(Path::new(&dir))
                }
                _ => bail!("unsupported mode"),
            };
            let clip = performance(actor, turn, attention)?;
            match surface {
                Some(s) => s.show(clip)?,
                None => *surface = Some(Surface::new(clip)?),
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
            match s.frame(clock(samples, rate), idle, view) {
                Ok(f) => f.premultiplied.as_ptr(),
                Err(_) => std::ptr::null(),
            }
        })
    })
    .unwrap_or(std::ptr::null())
}
