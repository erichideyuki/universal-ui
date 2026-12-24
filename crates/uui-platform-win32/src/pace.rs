// SPDX-License-Identifier: MPL-2.0

//! What the rhythm of what moves needs from Windows. When a window is painted
//! is decided by the engine ([`Pacer`]), the same for every host; here is only
//! what tells it the facts: the clock, whether a window is seen, how many
//! pictures its monitor shows, and when the display goes to the next one.
//!
//! The last comes from `DwmFlush`. `WM_TIMER` cannot give it: it comes at steps
//! of about 16 ms of a clock that is not the one of the display. A thread of ours
//! waits in it while some window asks for a frame, tells it with a message, and
//! ends a moment after nothing asks.

use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::null_mut;
use std::rc::{Rc, Weak};
use std::sync::{Condvar, LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use uui_core::{Ask, Micros, Pacer};

use crate::Window;
use crate::win::*;

/// How long the thread waits for another request before it ends.
const IDLE: Duration = Duration::from_millis(500);
/// Frames closer than this are of a call that did not wait.
const SHORTEST: Duration = Duration::from_millis(3);

struct Pace {
    /// One window of each thread that waits, the message to tell it, and the
    /// moment before which it is not told.
    waiting: Vec<(Handle, u32, Instant)>,
    running: bool,
}

static PACE: Mutex<Pace> = Mutex::new(Pace { waiting: Vec::new(), running: false });
static ASKED: Condvar = Condvar::new();

fn lock() -> MutexGuard<'static, Pace> {
    // the list is whole whatever happened to another thread
    PACE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where the clock of the engine starts.
static START: LazyLock<Instant> = LazyLock::new(Instant::now);

fn now() -> Micros {
    START.elapsed().as_micros() as Micros
}

/// The windows of this thread where something moved.
struct Here {
    pacer: RefCell<Pacer<Handle>>,
    windows: RefCell<Vec<(Handle, Weak<Window>)>>,
    /// Those of the last frame, whose owners are still to be told; kept for its memory.
    painted: RefCell<Vec<Handle>>,
}

thread_local! {
    static HERE: Here = const { Here { pacer: RefCell::new(Pacer::new()), windows: RefCell::new(Vec::new()), painted: RefCell::new(Vec::new()) } };
}

/// Tells that something moves in a window or not, and answers what it waits for.
pub fn wait(window: &Window, moves: bool, hidden: bool) -> Ask {
    HERE.with(|here| {
        let (mut pacer, key, now) = (here.pacer.borrow_mut(), window.handle, now());
        if moves {
            let mut windows = here.windows.borrow_mut();
            if !windows.iter().any(|w| w.0 == key) {
                windows.push((key, window.me.clone()));
            }
            pacer.display(dwm_flush().is_some());
            if pacer.wants_monitor(key, now) {
                pacer.monitor(key, refresh_of(key), now);
            }
            pacer.hidden(key, hidden);
        }
        pacer.moves(key, moves);
        next(&mut pacer, window, now);
        pacer.ask(key)
    })
}

/// Has the next picture of the display told, when a frame needs it.
fn next(pacer: &mut Pacer<Handle>, window: &Window, now: Micros) {
    if let Some(after) = pacer.request(now)
        && !ask(window.handle, window.frame_message, *START + Duration::from_micros(after))
    {
        pacer.display(false);
    }
}

/// The display goes to its next picture.
pub fn picture() {
    if HERE.with(|here| here.pacer.borrow_mut().picture(now())) {
        frame();
    } else {
        // it was too soon, or for a window that is not there any more
        again();
    }
}

/// The timer of a window: true when it was for its frames, and not for something
/// that waits.
pub fn timer(window: &Window) -> bool {
    let (begins, frames) = HERE.with(|here| {
        let mut pacer = here.pacer.borrow_mut();
        match pacer.ask(window.handle) {
            Ask::Sleep | Ask::Timer { ms: Pacer::<Handle>::HIDDEN_MS } => (false, false),
            _ => (pacer.timer(now()), true),
        }
    });
    if begins {
        frame();
    }
    frames
}

/// Paints the windows of the frame that began.
fn frame() {
    let mut painted = HERE.with(|here| here.painted.take());
    while let Some(key) = HERE.with(|here| here.pacer.borrow_mut().next_window()) {
        match find(key) {
            Some(window) => {
                window.guarded(|w| w.give(|_| {}));
                painted.push(key);
            }
            None => gone(key),
        }
    }
    HERE.with(|here| here.pacer.borrow_mut().end(now()));
    again();
    // only now, with the frame over: a program may open a dialog when it is told, with
    // frames of its own, and its time is not that of the painting
    for key in painted.drain(..) {
        // one after the other, with nothing of ours in use: a handler may close any
        if let Some(window) = find(key) {
            window.guarded(|w| w.tell());
        }
    }
    HERE.with(|here| here.painted.replace(painted));
}

fn again() {
    let window = HERE.with(|here| here.windows.borrow().iter().find_map(|w| w.1.upgrade()));
    if let Some(window) = window {
        HERE.with(|here| next(&mut here.pacer.borrow_mut(), &window, now()));
    }
}

fn find(key: Handle) -> Option<Rc<Window>> {
    HERE.with(|here| here.windows.borrow().iter().find(|w| w.0 == key).and_then(|w| w.1.upgrade())).filter(|w| !w.closed.get())
}

/// A window closed.
pub fn gone(key: Handle) {
    HERE.with(|here| {
        here.pacer.borrow_mut().gone(key);
        here.windows.borrow_mut().retain(|w| w.0 != key);
    });
}

/// The machine cannot show a movement.
pub fn is_slow() -> bool {
    HERE.with(|here| here.pacer.borrow().is_slow(now()))
}

/// Asks for `message` at the first frame of the display from `after` on.
fn ask(hwnd: Handle, message: u32, after: Instant) -> bool {
    if dwm_flush().is_none() {
        return false;
    }
    let mut pace = lock();
    if !pace.running {
        // the module stays loaded while the thread runs in it
        let Some(module) = hold_module() else { return false };
        // SAFETY: a function of this module, with the signature asked for; the
        // handle of the thread is not used.
        unsafe {
            let thread = CreateThread(null_mut(), 0, run, module as *mut c_void, 0, null_mut());
            if thread == 0 {
                FreeLibrary(module);
                return false;
            }
            CloseHandle(thread);
        }
        pace.running = true;
    }
    pace.waiting.push((hwnd, message, after));
    ASKED.notify_one();
    true
}

unsafe extern "system" fn run(module: *mut c_void) -> u32 {
    frames();
    // SAFETY: gives back what `ask` held; nothing of this module runs after.
    unsafe { FreeLibraryAndExitThread(module as Handle, 0) }
}

fn frames() {
    let Some(flush) = dwm_flush() else { return };
    let mut last = Instant::now();
    loop {
        {
            let pace = lock();
            let (mut pace, _) = ASKED.wait_timeout_while(pace, IDLE, |p| p.waiting.is_empty()).unwrap_or_else(PoisonError::into_inner);
            if pace.waiting.is_empty() {
                // under the lock: whoever asks next starts another
                pace.running = false;
                return;
            }
        }
        loop {
            // SAFETY: no parameters.
            let failed = unsafe { flush() } < 0;
            if failed {
                // nothing is composed (Windows 7 without effects)
                std::thread::sleep(Duration::from_millis(15));
            }
            if last.elapsed() >= SHORTEST {
                break;
            }
            // a call that does not wait would spin
            std::thread::sleep(Duration::from_millis(1));
        }
        last = Instant::now();
        lock().waiting.retain(|(hwnd, message, after)| {
            if *after > last {
                return true;
            }
            // SAFETY: a message; a window gone meanwhile only refuses it.
            unsafe { PostMessageW(*hwnd, *message, 0, 0) };
            false
        });
    }
}
