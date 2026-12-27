// SPDX-License-Identifier: MPL-2.0

//! `uui.dll`: the components of `universal-ui` with a C interface, for wrappers
//! in other languages (`docs/wrappers.md` §3). What each function takes and
//! answers is in `include/uui.h`.
//!
//! - A surface is a window of the caller with a tree of components in it. It is a
//!   number, and so is a component: a wrong one is an error and never a bad
//!   pointer.
//! - A component is made by its kind and changed by its properties, a text or a
//!   whole number each. A new kind needs nothing new here ([`kinds`]).
//! - A panic does not leave this library. The surface where it happened answers
//!   [`Code::Broken`] from then on.
//! - A surface belongs to the thread that made it; another thread does not find
//!   it.

#![cfg(windows)]
// what is unsafe of each exported function is in the header
#![allow(clippy::missing_safety_doc)]

mod ansi;
mod classic;
mod items;
mod kinds;
mod props;
mod text;
mod themes;
mod tree;

use std::any::Any;
use std::cell::{Cell, OnceCell, RefCell};
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, Once};

use uui_core::{Direction, Scale, Value};
use uui_platform_win32::{Content, Mode, Options, Surface};

use classic::{Classic, Take};
use tree::{Queue, Told, Tree};

/// Version of the interface: the high half changes when something breaks, the
/// low one when something is added.
const VERSION: u32 = 1 << 16 | 4;

/// Answers of the functions; 0 or more is success.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Code {
    /// A null or a number out of what is accepted.
    Argument = -1,
    /// No surface with this number in this thread.
    Surface = -2,
    /// No component with this number in the surface.
    Component = -3,
    /// No property with this number, or not here.
    Property = -4,
    /// Called while the surface is being painted or changed.
    Busy = -5,
    /// The library failed in this surface, which does nothing more.
    Broken = -6,
}

/// `UuiEvent`.
#[repr(C)]
pub struct Event {
    /// Its size, in bytes.
    pub size: u32,
    /// The component, or 0.
    pub component: u32,
    /// What happened.
    pub kind: u32,
    /// The number of it.
    pub value: i32,
}

/// `UuiCallback`.
pub type Callback = unsafe extern "C" fn(*mut c_void, u32, *const Event);

/// `UuiSurfaceOptions`.
#[repr(C)]
pub struct SurfaceOptions {
    /// Its size, in bytes: a later version may add fields.
    pub size: u32,
    /// Bits: 1 for a test, 2 for MSAA only, 4 for a window that is all ours, 8 for one that answers as the control of
    /// Windows its first component takes the place of.
    pub flags: u32,
    /// The window, or 0 to only measure.
    pub hwnd: isize,
    /// Told of each event; without it they wait for `uui_poll`, and the window
    /// gets a message.
    pub callback: Option<Callback>,
    /// Given back to the callback.
    pub user: *mut c_void,
}

const QUIET: u32 = 1;
const MSAA: u32 = 2;
const WHOLE: u32 = 4;
const CLASSIC: u32 = 8;

enum Held {
    Window(Surface),
    /// Without a window: to measure a component before there is one.
    Loose(Box<RefCell<Tree>>),
}

struct Entry {
    held: Held,
    told: Queue,
    broken: Cell<bool>,
    /// The window got a message for the events that wait.
    woken: Cell<bool>,
    /// The window answers as a control of Windows; it has one from the first component on.
    classic: Option<OnceCell<Classic>>,
}

impl Entry {
    fn classic(&self) -> Option<&Classic> {
        self.classic.as_ref()?.get()
    }
}

thread_local! {
    static SURFACES: RefCell<BTreeMap<u32, Rc<Entry>>> = const { RefCell::new(BTreeMap::new()) };
}

/// Numbers are of the whole process, so that a surface of another thread is
/// never taken for one of this.
static NEXT: AtomicU32 = AtomicU32::new(1);
static LAST_ERROR: Mutex<String> = Mutex::new(String::new());

fn result(r: Result<i32, Code>) -> i32 {
    r.unwrap_or_else(|code| code as i32)
}

/// Runs an exported function: a panic becomes [`Code::Broken`].
fn guard(f: impl FnOnce() -> Result<i32, Code>) -> i32 {
    static HOOK: Once = Once::new();
    HOOK.call_once(|| {
        // only of the Rust in this library: the program has its own
        std::panic::set_hook(Box::new(|info| {
            if let Ok(mut last) = LAST_ERROR.lock() {
                *last = info.to_string();
            }
        }));
    });
    result(catch_unwind(AssertUnwindSafe(f)).unwrap_or(Err(Code::Broken)))
}

fn entry(surface: u32) -> Result<Rc<Entry>, Code> {
    SURFACES.with_borrow(|all| all.get(&surface).cloned()).ok_or(Code::Surface)
}

/// Uses the tree of a surface. After a change, the screen follows by a message.
fn with<R>(surface: u32, change: bool, f: impl FnOnce(&mut Tree) -> Result<R, Code>) -> Result<R, Code> {
    let entry = entry(surface)?;
    match &entry.held {
        Held::Window(s) => {
            let run = |c: &mut dyn Content| (c as &mut dyn Any).downcast_mut::<Tree>().ok_or(Code::Broken).and_then(f);
            let done = if change { s.change(run) } else { s.read(run) };
            done.unwrap_or_else(|| Err(alive(s).err().unwrap_or(Code::Busy)))
        }
        Held::Loose(tree) => {
            if entry.broken.get() {
                return Err(Code::Broken);
            }
            let mut tree = tree.try_borrow_mut().map_err(|_| Code::Busy)?;
            let done = catch_unwind(AssertUnwindSafe(|| f(&mut tree)));
            done.unwrap_or_else(|_| {
                entry.broken.set(true);
                Err(Code::Broken)
            })
        }
    }
}

/// What a surface that does nothing more answers.
fn alive(s: &Surface) -> Result<(), Code> {
    if s.is_broken() { Err(Code::Broken) } else if s.is_closed() { Err(Code::Surface) } else { Ok(()) }
}

fn window(surface: u32) -> Result<Surface, Code> {
    match &entry(surface)?.held {
        Held::Window(s) => alive(s).map(|()| s.clone()),
        Held::Loose(_) => Err(Code::Surface),
    }
}

/// Reads a text of UTF-16 units; `len` below 0 is up to a zero.
///
/// # Safety
/// `text` is null or points to that many units.
unsafe fn read_text(text: *const u16, len: i32) -> Result<String, Code> {
    if text.is_null() {
        return if len <= 0 { Ok(String::new()) } else { Err(Code::Argument) };
    }
    let len = usize::try_from(len).unwrap_or_else(|_| {
        // SAFETY: the caller promises the zero.
        (0..).take_while(|i| unsafe { *text.add(*i) } != 0).count()
    });
    // SAFETY: as long as the caller says.
    Ok(String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len) }))
}

/// Writes a text and a zero when they fit in `room` units; answers how many the
/// text has, without the zero.
///
/// # Safety
/// `out` is null or has room for `room` units.
unsafe fn write_text(text: &str, out: *mut u16, room: i32) -> Result<i32, Code> {
    let units: Vec<u16> = text.encode_utf16().chain([0]).collect();
    if !out.is_null() && usize::try_from(room).is_ok_and(|r| r >= units.len()) {
        // SAFETY: there is room, as just seen.
        unsafe { out.copy_from_nonoverlapping(units.as_ptr(), units.len()) };
    }
    i32::try_from(units.len() - 1).map_err(|_| Code::Argument)
}

/// Writes through a pointer of the caller.
///
/// # Safety
/// `out` is null or points to a `T`.
unsafe fn write<T>(out: *mut T, value: T) -> Result<(), Code> {
    if out.is_null() || !out.is_aligned() {
        return Err(Code::Argument);
    }
    // SAFETY: not null, aligned, and the caller's.
    unsafe { out.write(value) };
    Ok(())
}

fn public(told: Told) -> Event {
    Event { size: size_of::<Event>() as u32, component: told.component, kind: told.kind, value: told.value }
}

/// Version of the interface.
#[unsafe(no_mangle)]
pub extern "C" fn uui_version() -> u32 {
    VERSION
}

/// The last failure inside the library, for a report.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_last_error(out: *mut u16, room: i32) -> i32 {
    let text = LAST_ERROR.lock().map(|t| t.clone()).unwrap_or_default();
    // SAFETY: the pointer of the caller, as the header says.
    result(unsafe { write_text(&text, out, room) })
}

/// The themes, as items: name, name to show, and flags (1 dark, 2 accent).
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_themes(out: *mut u16, room: i32) -> i32 {
    guard(|| {
        let all: Vec<String> = themes::THEMES.iter().map(|t| format!("{}\u{1F}{}\u{1F}{}", t.0, t.1, i32::from(t.2) | i32::from(t.3) << 1)).collect();
        // SAFETY: as above.
        unsafe { write_text(&all.join("\u{1E}"), out, room) }
    })
}

/// The kinds of components, as items: name and number, for a generator of
/// wrappers.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_kinds(out: *mut u16, room: i32) -> i32 {
    guard(|| {
        let all: Vec<String> = kinds::KINDS.iter().map(|k| format!("{}\u{1F}{}", k.name.trim_end_matches('K'), k.id)).collect();
        // SAFETY: as above.
        unsafe { write_text(&all.join("\u{1E}"), out, room) }
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_surface_create(options: *const SurfaceOptions, out: *mut u32) -> i32 {
    guard(|| {
        if options.is_null() || !options.is_aligned() || out.is_null() || !out.is_aligned() {
            return Err(Code::Argument);
        }
        // SAFETY: not null and aligned; the size is read before the rest.
        if unsafe { (*options).size as usize } < size_of::<SurfaceOptions>() {
            return Err(Code::Argument);
        }
        // SAFETY: it has all the fields known here.
        let o = unsafe { &*options };
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let mut tree = Tree::new();
        if o.flags & CLASSIC != 0 {
            tree.fill();
        }
        let told = tree.told.clone();
        let held = if o.hwnd == 0 {
            Held::Loose(Box::new(RefCell::new(tree)))
        } else {
            let queue = told.clone();
            let (callback, user) = (o.callback, o.user);
            let tell = move || {
                if let Ok(e) = entry(id)
                    && e.classic.is_some()
                {
                    while let Some(event) = { queue.borrow_mut().pop_front() } {
                        if let (Some(c), Ok(s)) = (e.classic().filter(|c| c.component() == event.component), window(id)) {
                            c.happened(&s, event.kind);
                        }
                        if let Some(callback) = callback.filter(|_| entry(id).is_ok()) {
                            // SAFETY: the function the caller gave, with what it gave.
                            unsafe { callback(user, id, &public(event)) };
                        }
                    }
                    return;
                }
                if callback.is_none() && !queue.borrow().is_empty() {
                    // an event may come by a popup: the window is woken up, and
                    // whoever owns it asks for the events
                    // once until somebody asks: the message comes back here
                    if let (Ok(e), Ok(s)) = (entry(id), window(id))
                        && !e.woken.replace(true)
                    {
                        s.wake();
                    }
                }
                // one at a time: the callback may come back here, or end it all
                while let Some(callback) = callback
                    && let Some(event) = { queue.borrow_mut().pop_front() }
                {
                    // SAFETY: the function the caller gave, with what it gave.
                    unsafe { callback(user, id, &public(event)) };
                    if entry(id).is_err() {
                        break;
                    }
                }
            };
            let options = Options {
                child: o.flags & WHOLE == 0,
                access: if o.flags & MSAA != 0 { Mode::Msaa } else { Mode::Auto },
                quiet: o.flags & QUIET != 0,
                scale: None,
                direction: Direction::Auto,
                told: Some(Rc::new(tell)),
            };
            Held::Window(Surface::attach(o.hwnd, Box::new(tree), options))
        };
        SURFACES.with_borrow_mut(|all| all.insert(id, Rc::new(Entry { held, told, broken: Cell::new(false), woken: Cell::new(false), classic: (o.flags & CLASSIC != 0 && o.hwnd != 0).then(OnceCell::new) })));
        // SAFETY: checked above.
        unsafe { write(out, id) }.map(|()| 0)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn uui_surface_destroy(surface: u32) -> i32 {
    guard(|| {
        let entry = SURFACES.with_borrow_mut(|all| all.remove(&surface)).ok_or(Code::Surface)?;
        if let Held::Window(s) = &entry.held {
            s.detach();
        }
        Ok(0)
    })
}

/// 1 when the surface answered the message; 0 leaves it to the window.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_surface_message(surface: u32, hwnd: isize, message: u32, wparam: usize, lparam: isize, answer: *mut isize) -> i32 {
    guard(|| {
        let s = match window(surface) {
            // the window goes on getting messages after the one that ends it
            Err(Code::Surface) if entry(surface).is_ok_and(|e| matches!(e.held, Held::Window(_))) => return Ok(0),
            s => s?,
        };
        let entry = entry(surface)?;
        let classic = entry.classic().filter(|_| hwnd == s.handle());
        // SAFETY: a message sent to the window.
        let took = classic.map_or(Take::Surface, |c| unsafe { c.message(&s, message, wparam, lparam) });
        let value = match took {
            Take::Answer(value) => Some(value),
            Take::Surface => s.message(hwnd, message, wparam, lparam),
            Take::Window => None,
        };
        if let Some(c) = classic {
            c.after(message);
        }
        let Some(value) = value else { return Ok(0) };
        // SAFETY: the pointer of the caller, as the header says.
        unsafe { write(answer, value) }.map(|()| 1)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn uui_component_create(surface: u32, parent: u32, kind: u32) -> i32 {
    guard(|| {
        let made = with(surface, true, |t| t.create(parent, kind))?;
        if let Some(classic) = entry(surface)?.classic.as_ref().filter(|c| c.get().is_none())
            && let Some(c) = Classic::new(&window(surface)?, made, kind)
        {
            _ = classic.set(c);
        }
        Ok(made.cast_signed())
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn uui_component_destroy(surface: u32, component: u32) -> i32 {
    guard(|| with(surface, true, |t| t.destroy(component)).map(|()| 0))
}

#[unsafe(no_mangle)]
pub extern "C" fn uui_set_int(surface: u32, component: u32, property: u32, value: i32) -> i32 {
    guard(|| {
        if component == 0 && property == props::SCALE {
            // in thousandths, for a surface without a window to follow
            let scale = Scale::ratio(u32::try_from(value).ok().filter(|v| (100..=10_000).contains(v)).ok_or(Code::Argument)?, 1000);
            return with(surface, true, |t| {
                t.rescale(scale);
                Ok(0)
            });
        }
        with(surface, true, |t| t.set_int(component, property, value))?;
        if let Some(c) = entry(surface)?.classic().filter(|c| c.component() == component && property == props::CHECKED) {
            c.given_check(value);
        }
        Ok(0)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_get_int(surface: u32, component: u32, property: u32, out: *mut i32) -> i32 {
    guard(|| {
        let value = with(surface, false, |t| {
            if component == 0 && property == props::SCALE {
                return Ok(t.ui().env.px(1000));
            }
            t.int(component, property)
        })?;
        // SAFETY: the pointer of the caller, as the header says.
        unsafe { write(out, value) }.map(|()| 0)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_set_text(surface: u32, component: u32, property: u32, text: *const u16, len: i32) -> i32 {
    guard(|| {
        // SAFETY: the text of the caller, as the header says.
        let text = unsafe { read_text(text, len) }?;
        with(surface, true, |t| t.set_text(component, property, &text)).map(|()| 0)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_get_text(surface: u32, component: u32, property: u32, out: *mut u16, room: i32) -> i32 {
    guard(|| {
        let text = with(surface, false, |t| t.text(component, property))?;
        // SAFETY: the pointer of the caller, as the header says.
        unsafe { write_text(&text, out, room) }
    })
}

/// 1 when a theme in use has the token, 0 when it is only kept.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_set_token(surface: u32, name: *const u16, value: *const u16) -> i32 {
    guard(|| {
        // SAFETY: texts of the caller that end in zero, or null.
        let (name, text) = unsafe { (read_text(name, -1)?, read_text(value, -1)?) };
        let value = if value.is_null() { None } else { Some(Value::parse(&text).ok_or(Code::Argument)?) };
        with(surface, true, |t| Ok(t.set_token(&name, value))).map(i32::from)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_measure(surface: u32, component: u32, max_width: i32, max_height: i32, out: *mut [i32; 2]) -> i32 {
    guard(|| {
        let most = |v: i32| if v <= 0 { uui_core::UNBOUNDED } else { v.min(uui_core::UNBOUNDED) };
        let (w, h) = with(surface, false, |t| t.measure(component, (most(max_width), most(max_height))))?;
        // SAFETY: the pointer of the caller, as the header says.
        unsafe { write(out, [w, h]) }.map(|()| 0)
    })
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_rect(surface: u32, component: u32, out: *mut [i32; 4]) -> i32 {
    guard(|| {
        let r = with(surface, false, |t| t.rect(component))?;
        // SAFETY: as above.
        unsafe { write(out, r) }.map(|()| 0)
    })
}

/// A colour of the theme, `0x00RRGGBB`.
#[unsafe(no_mangle)]
pub extern "C" fn uui_color(surface: u32, role: u32) -> i32 {
    guard(|| with(surface, false, |t| t.color(role as usize)).map(u32::cast_signed))
}

/// The colour a point of the window has, without what is over it.
#[unsafe(no_mangle)]
pub extern "C" fn uui_pixel(surface: u32, x: i32, y: i32) -> i32 {
    guard(|| window(surface)?.pixel(x, y).map(u32::cast_signed).ok_or(Code::Busy))
}

/// Tab inside the surface: 1 when the focus stayed in it.
#[unsafe(no_mangle)]
pub extern "C" fn uui_tab(surface: u32, back: i32) -> i32 {
    guard(|| Ok(window(surface)?.tab(back != 0).into()))
}

/// The keyboard came by Tab, from before or from after.
#[unsafe(no_mangle)]
pub extern "C" fn uui_enter(surface: u32, back: i32) -> i32 {
    guard(|| {
        window(surface)?.enter(back != 0);
        Ok(0)
    })
}

/// Opens a menu at a point of the window; what is chosen comes as a command of
/// component 0.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_menu(surface: u32, items: *const u16, len: i32, name: *const u16, x: i32, y: i32) -> i32 {
    guard(|| {
        // SAFETY: texts of the caller, as the header says.
        let (items, name) = unsafe { (read_text(items, len)?, read_text(name, -1)?) };
        window(surface)?;
        with(surface, true, |t| t.menu(&items, &name, x, y)).map(|()| 0)
    })
}

/// The handles of the open popups; answers how many there are.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_popups(surface: u32, out: *mut isize, room: i32) -> i32 {
    guard(|| {
        let all = window(surface)?.popups();
        if !out.is_null() && usize::try_from(room).is_ok_and(|r| r >= all.len()) {
            // SAFETY: there is room, as the caller says.
            unsafe { out.copy_from_nonoverlapping(all.as_ptr(), all.len()) };
        }
        Ok(all.len() as i32)
    })
}

/// Next event of a surface without a callback: 1 when there was one.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn uui_poll(surface: u32, out: *mut Event) -> i32 {
    guard(|| {
        let entry = entry(surface)?;
        entry.woken.set(false);
        let next = entry.told.borrow_mut().pop_front();
        let Some(event) = next else { return Ok(0) };
        // SAFETY: the pointer of the caller, as the header says.
        unsafe { write(out, public(event)) }.map(|()| 1)
    })
}

#[cfg(test)]
mod tests;
