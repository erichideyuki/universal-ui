// SPDX-License-Identifier: MPL-2.0

//! Windows all drawn by universal-ui, frame and all, from Windows 95 on. It
//! uses only functions that Windows 95 has and no standard library, so the same
//! program goes from there to the last one.
//!
//! The app makes a tree and gives it to [`Window::open`], with a function for
//! what comes from it; [`run`] keeps the messages going until the last window
//! closes. Where the tree has a [`WindowFrame`], the window moves and changes
//! its size by it, and its buttons work by themselves.
//!
//! - One thread has all the windows.
//! - What scrolls is moved on the screen, or painted again: the first scrolls
//!   tell which of the two is faster on this machine ([`Stats`]).
//! - What moves by itself follows a timer, at the rhythm of the `Pacer`.
//! - Menus and lists open inside the window, or, with [`Options::outside`], in windows of their own.
//!
//! What it does not have yet: accessibility, scales other than the one the app
//! gives to the tree.
//!
//! A program for Windows 95 turns on the feature `runtime`, and is built as
//! `demo/build.sh` does.

#![cfg_attr(not(test), no_std)]
#![cfg(windows)]

extern crate alloc;

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};
use core::ptr::null;

use uui_core::shape::{intersect, is_empty};
use uui_core::*;
use uui_glass::{Below, Blurred, Glass, Glazed, Pane};
use uui_navigation::{Hit, WindowFrame};
use uui_render_soft::{Bands, Pixel, Rgb565};

#[cfg(feature = "runtime")]
mod runtime;
mod outline;
mod popup;
mod slide;
mod sys;

#[cfg(feature = "runtime")]
pub use runtime::memory;
pub use outline::wallpaper;
use sys::*;

const CLASS: *const u8 = c"UniversalUi9x".as_ptr().cast();
/// Our timer, only while the system has the messages for itself.
const TIMER: usize = 0x5555_0001;
/// How often a window looks whether the pointer left it: Windows 95 does not tell.
const LEFT_MS: u32 = 150;

/// What a window is.
pub struct Options<'a> {
    /// The title, which the taskbar shows.
    pub title: &'a str,
    /// Width and height, in pixels of the display; less where they do not fit.
    pub size: (i32, i32),
    /// The least the user can make it.
    pub least: (i32, i32),
    /// Where it is on the screen: left, top, right and bottom. In the middle by default.
    pub place: Option<Rect>,
    /// A bar of the desktop: over the other windows, not in the taskbar, and a press on it does not take the keyboard
    /// from the program in use. It has the keyboard only while something is open from it.
    pub bar: bool,
    /// What is behind all the other windows: never in front of one, and not in the taskbar.
    pub desktop: bool,
    /// What opens (menus, lists, tooltips) is in windows of its own, and may go out of this one.
    pub outside: bool,
    /// It is not on the screen until [`Window::show`]: for who has more to say to it first, so that it is painted only once.
    pub later: bool,
    /// Out of every screen, never in front and not in the taskbar: for a test. The keys that somebody holds
    /// meanwhile do not count.
    pub hidden: bool,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options { title: "", size: (800, 600), least: (300, 200), place: None, bar: false, desktop: false, outside: false, later: false, hidden: false }
    }
}

/// What the painting of a window took so far, in microseconds.
#[derive(Clone, Copy, Debug, Default)]
pub struct Stats {
    /// Paints.
    pub paints: u32,
    /// Placing the components.
    pub layout: u64,
    /// Drawing them.
    pub paint: u64,
    /// Taking the strips to the screen.
    pub copy: u64,
    /// Moving what scrolled.
    pub moved: u64,
    /// Pixels painted.
    pub pixels: u64,
    /// Pixels moved.
    pub moved_pixels: u64,
}

/// What the app does with an event of its tree.
pub type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

/// A window with its tree. Clones are the same window.
#[derive(Clone)]
pub struct Window(Rc<Inner>);

struct Inner {
    handle: Cell<Handle>,
    ui: RefCell<Ui>,
    handler: RefCell<Handler>,
    frame: Option<NodeId>,
    least: (i32, i32),
    hidden: bool,
    bar: bool,
    desktop: bool,
    outside: bool,
    /// What of its colours is a glass, and what shows through the window itself: a picture of the screen with nothing on it.
    glass: RefCell<(Glass, Option<Rc<Blurred>>)>,
    /// Its corner on the screen when it was last painted with a glass.
    at: Cell<[i32; 2]>,
    /// The windows of what is open.
    popups: RefCell<Vec<popup::Popup>>,
    /// Asked before it closes.
    closing: RefCell<Option<Rc<dyn Fn() -> bool>>>,
    /// Told of the keys of the whole system that it asked for.
    hot_keys: RefCell<Option<Rc<dyn Fn(usize)>>>,
    /// What is around the window on the screen, when the line of the theme is not to be drawn but one that is as if translucent.
    outline: RefCell<Option<outline::Around>>,
    /// A message of the system that the program listens to, which has no number of its own.
    heard: RefCell<Option<(u32, Rc<dyn Fn(usize)>)>>,
    /// The window in use before a bar took the keyboard.
    lent: Cell<Handle>,
    /// The last window in use that was not this one, for a bar.
    front: Cell<Handle>,
    /// What moves and what is painted, whose memory is used again at each frame.
    changed: RefCell<(Vec<Slide>, Vec<Rect>)>,
    /// Time, place and count of the last press.
    press: Cell<(u32, i32, i32, u8)>,
    /// The main button went down here and is not up yet.
    pressed: Cell<bool>,
    /// The pointer is over the window.
    over: Cell<bool>,
    /// The key just pressed was used: its character is not typed.
    used: Cell<bool>,
    /// Alt went down alone.
    alt: Cell<bool>,
    /// What had the focus before the menu bar.
    before: Cell<Option<NodeId>>,
    /// When something happens by itself, and whether it is a frame.
    wake: Cell<Option<(u32, bool)>>,
    /// The system has the messages for itself: a move or a change of size.
    modal: Cell<bool>,
    /// Size and corners of the shape that the window has.
    shape: Cell<(i32, i32, i32, i32)>,
    /// The palette of the last theme, and its colours.
    palette: RefCell<(Handle, Vec<u32>)>,
    stats: Cell<Stats>,
}

/// What the windows of the program share.
struct Shared {
    thread: Cell<u32>,
    windows: RefCell<Vec<Rc<Inner>>>,
    pacer: RefCell<Pacer<Handle>>,
    many: RefCell<Bands<u32>>,
    few: RefCell<Bands<Rgb565>>,
    /// The clock of the system was asked to be finer.
    fine: Cell<bool>,
    wheel: Cell<u32>,
}

// SAFETY: `shared` gives it to one thread only.
unsafe impl Sync for Shared {}

static SHARED: Shared = Shared {
    thread: Cell::new(0),
    windows: RefCell::new(Vec::new()),
    pacer: RefCell::new(Pacer::new()),
    many: RefCell::new(Bands::with(64, 64 * 1024)),
    few: RefCell::new(Bands::with(64, 64 * 1024)),
    fine: Cell::new(false),
    wheel: Cell::new(0),
};

/// All the windows are of the first thread that opens one.
fn shared() -> &'static Shared {
    static THREAD: core::sync::atomic::AtomicU32 = core::sync::atomic::AtomicU32::new(0);
    use core::sync::atomic::Ordering::Relaxed;
    // SAFETY: only asks.
    let me = unsafe { GetCurrentThreadId() };
    let first = THREAD.compare_exchange(0, me, Relaxed, Relaxed).unwrap_or_else(|t| t);
    assert!(first == 0 || first == me, "the windows are of another thread");
    SHARED.thread.set(me);
    &SHARED
}

fn find(handle: Handle) -> Option<Rc<Inner>> {
    shared().windows.try_borrow().ok()?.iter().find(|w| w.handle.get() == handle).cloned()
}

// ----- the system -----

/// Microseconds from any point.
pub fn micros() -> u64 {
    let (mut count, mut second) = (0, 0);
    // SAFETY: each writes one number.
    unsafe {
        QueryPerformanceCounter(&mut count);
        QueryPerformanceFrequency(&mut second);
    }
    let second = second.max(1);
    count / second * 1_000_000 + count % second * 1_000_000 / second
}

fn now() -> u32 {
    (micros() / 1000) as u32
}

/// What came after the name of the program.
pub fn arguments() -> String {
    // SAFETY: the text of the system ends in zero and stays.
    let line = unsafe { core::ffi::CStr::from_ptr(GetCommandLineA().cast()) }.to_bytes();
    let line = wide(line);
    let rest = match line.strip_prefix('"') {
        Some(t) => t.split_once('"').map_or("", |t| t.1),
        None => line.split_once(' ').map_or("", |t| t.1),
    };
    rest.trim().into()
}

/// Writes a whole file, by a name in plain letters.
pub fn write_file(name: &str, data: &[u8]) -> bool {
    let name = narrow(name);
    // SAFETY: the name ends in zero and the data are there.
    unsafe {
        let file = CreateFileA(name.as_ptr(), 0x4000_0000, 0, null(), 2, 0x80, 0);
        if file == -1 {
            return false;
        }
        let mut written = 0;
        let ok = WriteFile(file, data.as_ptr(), data.len() as u32, &mut written, core::ptr::null_mut()) != 0;
        CloseHandle(file);
        ok && written as usize == data.len()
    }
}

/// A text of the code page of the system.
fn wide(text: &[u8]) -> String {
    let mut out = alloc::vec![0u16; text.len()];
    // SAFETY: a letter never needs more units than it has bytes.
    let n = unsafe { MultiByteToWideChar(0, 0, text.as_ptr(), text.len() as i32, out.as_mut_ptr(), out.len() as i32) };
    out.truncate(n.max(0) as usize);
    String::from_utf16_lossy(&out)
}

/// The same back, with a zero at the end; a letter it does not have is a `?`.
fn narrow(text: &str) -> Vec<u8> {
    let units: Vec<u16> = text.encode_utf16().collect();
    let mut out = alloc::vec![0u8; units.len() * 2 + 1];
    // SAFETY: the room is as told, and what is left of it is zeros.
    let n = unsafe { WideCharToMultiByte(0, 0, units.as_ptr(), units.len() as i32, out.as_mut_ptr(), out.len() as i32 - 1, null(), core::ptr::null_mut()) };
    out.truncate(n.max(0) as usize);
    out.push(0);
    out
}

/// A text that came from a function of the system with narrow letters.
pub fn from_system(text: &[u8]) -> String {
    wide(text)
}

/// A text for a function of the system with narrow letters, with its zero.
pub fn to_system(text: &str) -> Vec<u8> {
    narrow(text)
}

/// How many pixels of row `n` of a corner so round are out of it, those that it cuts too.
fn out_of_corner(radius: i32, n: i32) -> i32 {
    if n >= radius {
        return 0;
    }
    // in halves of a pixel, from the centre to the middle of the row
    let (r, y) = (2 * radius, 2 * (radius - n) - 1);
    let x = (r * r - y * y).isqrt();
    (r - x + 1) / 2
}

/// Puts a text in the clipboard, with the ends of lines of Windows.
pub fn copy(hwnd: Handle, text: &str) {
    let text = narrow(&text.replace("\r\n", "\n").replace('\n', "\r\n"));
    // SAFETY: the memory is ours until the clipboard takes it, and has room for the text with its zero.
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return;
        }
        EmptyClipboard();
        let memory = GlobalAlloc(2, text.len());
        let p = GlobalLock(memory);
        if !p.is_null() {
            p.copy_from_nonoverlapping(text.as_ptr(), text.len());
            GlobalUnlock(memory);
            if SetClipboardData(1, memory) == 0 {
                GlobalFree(memory);
            }
        }
        CloseClipboard();
    }
}

fn pasted(hwnd: Handle) -> String {
    // SAFETY: the memory is of the clipboard while it is open, and is read up to its zero or its end.
    unsafe {
        if OpenClipboard(hwnd) == 0 {
            return String::new();
        }
        let memory = GetClipboardData(1);
        let p = if memory == 0 { null() } else { GlobalLock(memory).cast_const() };
        let text = if p.is_null() {
            String::new()
        } else {
            let all = core::slice::from_raw_parts(p, GlobalSize(memory));
            let text = wide(all.split(|b| *b == 0).next().unwrap_or(&[]));
            GlobalUnlock(memory);
            text
        };
        CloseClipboard();
        text.replace("\r\n", "\n")
    }
}

/// The screen without the taskbar.
fn work_area() -> Rect {
    let mut r = [0; 4];
    // SAFETY: `SPI_GETWORKAREA` writes one rectangle.
    unsafe { SystemParametersInfoA(0x30, 0, r.as_mut_ptr().cast(), 0) };
    r
}

/// Bits of a pixel of the screen.
fn depth() -> u16 {
    // SAFETY: the DC of the screen, given back.
    unsafe {
        let dc = GetDC(0);
        let bits = GetDeviceCaps(dc, 12) * GetDeviceCaps(dc, 14);
        ReleaseDC(0, dc);
        bits as u16
    }
}

fn point(l: isize) -> (i32, i32) {
    (i32::from(l as i16), i32::from((l >> 16) as i16))
}

// ----- the app's side -----

impl Window {
    /// Opens a window with this tree. `frame` is the [`WindowFrame`] in it, if there is one.
    ///
    /// `None` when the system does not give a window.
    pub fn open(options: &Options<'_>, mut ui: Ui, frame: Option<NodeId>, handler: Handler) -> Option<Window> {
        ui.set_screen(match depth() {
            1..=4 => ScreenColors::C16,
            5..=8 => ScreenColors::C256,
            _ => ScreenColors::Many,
        });
        let inner = Rc::new(Inner {
            handle: Cell::new(0),
            ui: RefCell::new(ui),
            handler: RefCell::new(handler),
            frame,
            least: options.least,
            hidden: options.hidden,
            bar: options.bar,
            desktop: options.desktop,
            glass: RefCell::default(),
            at: Cell::default(),
            outside: options.outside,
            popups: RefCell::default(),
            closing: RefCell::default(),
            hot_keys: RefCell::default(),
            heard: RefCell::default(),
            outline: RefCell::new(None),
            lent: Cell::new(0),
            front: Cell::new(0),
            changed: RefCell::default(),
            press: Cell::new((0, 0, 0, 0)),
            pressed: Cell::new(false),
            over: Cell::new(false),
            used: Cell::new(false),
            alt: Cell::new(false),
            before: Cell::new(None),
            wake: Cell::new(None),
            modal: Cell::new(false),
            shape: Cell::new((0, 0, 0, 0)),
            palette: RefCell::default(),
            stats: Cell::default(),
        });
        let title = narrow(options.title);
        let work = work_area();
        let (ww, wh) = (work[2] - work[0], work[3] - work[1]);
        let (mut w, mut h) = options.size;
        if !options.hidden && ww > 0 && wh > 0 {
            (w, h) = (w.min(ww), h.min(wh));
        }
        if let Some(p) = options.place {
            (w, h) = (p[2] - p[0], p[3] - p[1]);
        }
        let at = if options.hidden { (-20_000, 0) } else if let Some(p) = options.place { (p[0], p[1]) } else { (work[0] + (ww - w) / 2, work[1] + (wh - h) / 2) };
        // SAFETY: calls as published, with texts that end in zero.
        let handle = unsafe {
            let instance = GetModuleHandleA(null());
            // again for the second window, which changes nothing
            RegisterClassA(&WndClass { style: 0, procedure, extra: [0; 2], instance, icon: 0, cursor: 0, background: 0, menu: null(), name: CLASS });
            if shared().wheel.get() == 0 {
                // the wheel of a mouse that came with a driver of its own, before Windows 98
                shared().wheel.set(RegisterWindowMessageA(c"MSWHEEL_ROLLMSG".as_ptr().cast()));
            }
            // a window without a frame of the system. It still says that it changes its size, or the system
            // would not do it, and that it has the two buttons, for the taskbar and the double click
            let style = 0x8000_0000 | if options.bar || options.desktop { 0 } else { 0x0008_0000 | 0x0004_0000 | 0x0002_0000 | 0x0001_0000 };
            // WS_EX_NOACTIVATE is nothing to an old system
            let extended = match () {
                () if options.hidden => 0x0800_0080,
                () if options.bar => 0x88,
                () if options.desktop => 0x0800_0080,
                () => 0,
            };
            CreateWindowExA(extended, CLASS, title.as_ptr(), style, at.0, at.1, w, h, 0, 0, instance, null())
        };
        if handle == 0 {
            return None;
        }
        inner.handle.set(handle);
        shared().windows.borrow_mut().push(inner.clone());
        shared().pacer.borrow_mut().display(false);
        inner.resized();
        let window = Window(inner);
        if !options.later {
            window.show();
        }
        Some(window)
    }

    /// Brings a window that was opened with [`Options::later`] to the screen.
    pub fn show(&self) {
        let (w, handle) = (&self.0, self.handle());
        // SAFETY: our window.
        unsafe {
            if w.desktop {
                // `HWND_BOTTOM`, without moving it
                SetWindowPos(handle, 1, 0, 0, 0, 0, 0x13);
            }
            ShowWindow(handle, if w.hidden || w.bar || w.desktop { 4 } else { 5 });
            if !w.hidden && !w.bar && !w.desktop {
                SetForegroundWindow(handle);
            }
        }
        w.input(|_| {});
        // all of it was painted now, and not once more when the system asks
        // SAFETY: our window.
        unsafe { ValidateRect(handle, null()) };
    }

    /// The handle of the system.
    pub fn handle(&self) -> isize {
        self.0.handle.get()
    }

    /// Changes the tree; the screen follows. `None` when it is in use, as inside the handler, or closed.
    pub fn update<R>(&self, f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        self.0.input(f)
    }

    /// Changes the title, in the taskbar too.
    pub fn set_title(&self, title: &str) {
        // SAFETY: a text that ends in zero.
        unsafe { SetWindowTextA(self.handle(), narrow(title).as_ptr()) };
        if let Some(frame) = self.0.frame {
            self.update(|ui| ui.get_mut::<WindowFrame>(frame).map(|f| f.set_title(title)));
        }
    }

    /// Puts the window in another place of the screen: left, top, right and bottom.
    pub fn place(&self, r: Rect) {
        // SAFETY: our window.
        unsafe { SetWindowPos(self.handle(), 0, r[0], r[1], r[2] - r[0], r[3] - r[1], 0x14) };
    }

    /// Closes the window, once what runs now is over.
    pub fn close(&self) {
        // SAFETY: a message to our window.
        unsafe { PostMessageA(self.handle(), 0x10, 0, 0) };
    }

    /// Asks `f` before the window closes, by whatever way: with false it stays, as when there is something that was not saved. [`Window::close`] asks too.
    pub fn before_close(&self, f: impl Fn() -> bool + 'static) {
        *self.0.closing.borrow_mut() = Some(Rc::new(f));
    }

    /// Asks the system for keys that are told to this window whatever program is in use: for each, its modifiers as in `RegisterHotKey` (1 Alt, 2 Ctrl, 4 Shift,
    /// 8 Windows) and its virtual key. `f` is called with the place of the key in the list, and nothing of the window is in use then. Answers
    /// which ones it got: the others are of some other program.
    pub fn hot_keys(&self, keys: &[(u32, u32)], f: impl Fn(usize) + 'static) -> Vec<bool> {
        *self.0.hot_keys.borrow_mut() = Some(Rc::new(f));
        // SAFETY: our window; the system forgets them with it.
        keys.iter().enumerate().map(|(i, k)| unsafe { RegisterHotKey(self.handle(), i as i32, k.0, k.1) } != 0).collect()
    }

    /// The line around a window of round corners is as if translucent, over what is behind the window, and its corners are softened into that. In the systems that have
    /// such windows it is so, and a window of this one cannot be: the theme would draw it over the window itself, as a light line that none of them has.
    /// What is behind is read when the window moves or comes to the front, and by [`Window::look_around`].
    pub fn set_translucent_line(&self, on: bool) {
        if on != self.0.outline.borrow().is_some() {
            *self.0.outline.borrow_mut() = on.then(Default::default);
            self.0.look_around();
            self.repaint();
        }
    }

    /// Reads again what is behind the line of [`Window::set_translucent_line`], and paints it where it is other: now and then, for other windows move too.
    pub fn look_around(&self) {
        self.0.look_around();
    }

    /// Makes glass of some colours of the window and of what opens from it ([`Glass`]). `behind` is what shows through the window itself: a picture of the whole screen with nothing
    /// on it, already blurred ([`wallpaper`]); through a menu is seen what is there when it opens. On a display of 256 colours there is none.
    pub fn set_glass(&self, glass: Glass, behind: Option<Rc<Blurred>>) {
        let now = self.0.glass.borrow();
        let same = now.0 == glass && now.1.as_ref().map(Rc::as_ptr) == behind.as_ref().map(Rc::as_ptr);
        drop(now);
        if !same {
            *self.0.glass.borrow_mut() = (glass, behind);
            self.repaint();
        }
    }

    /// Calls `f` with the first value of a message that the system names and does not number (`RegisterWindowMessage`), with nothing of the window in use.
    pub fn listen(&self, name: &str, f: impl Fn(usize) + 'static) {
        // SAFETY: a name that ends in zero.
        let message = unsafe { RegisterWindowMessageA(narrow(name).as_ptr()) };
        *self.0.heard.borrow_mut() = Some((message, Rc::new(f)));
    }

    /// Whether the window is still there.
    pub fn is_open(&self) -> bool {
        self.handle() != 0
    }

    /// The windows of what is open from this one, the last on top.
    pub fn popups(&self) -> Vec<isize> {
        self.0.popups.try_borrow().map(|all| all.iter().map(popup::Popup::handle).collect()).unwrap_or_default()
    }

    /// What its painting took so far.
    pub fn stats(&self) -> Stats {
        self.0.stats.get()
    }

    /// Paints all of it again, now.
    pub fn repaint(&self) {
        self.0.input(|ui| ui.fonts_changed());
    }
}

/// Keeps the messages going until the last window closes.
pub fn run() {
    run_every(u32::MAX, || {});
}

/// The same, and calls `f` each so many milliseconds, with nothing of ours in use.
pub fn run_every(ms: u32, mut f: impl FnMut()) {
    let mut msg = Msg::default();
    let mut last = now();
    while !shared().windows.borrow().is_empty() {
        // SAFETY: the messages of this thread.
        unsafe {
            if PeekMessageA(&mut msg, 0, 0, 0, 1) != 0 {
                if msg.message == 0x12 {
                    return;
                }
                TranslateMessage(&msg);
                DispatchMessageA(&msg);
                // messages that do not end leave what moves without its frames
                wake(now());
                continue;
            }
        }
        let gone = now().wrapping_sub(last);
        if gone >= ms {
            last = now();
            f();
            continue;
        }
        let left = wake(now()).min(ms - gone);
        if left > 0 {
            // SAFETY: waits for a message or for the time.
            unsafe { MsgWaitForMultipleObjects(0, null(), 0, left, 0xFF) };
        }
    }
}

/// Handles what is waiting and comes back: for a test.
pub fn pump() {
    let mut msg = Msg::default();
    // SAFETY: the messages of this thread.
    while unsafe { PeekMessageA(&mut msg, 0, 0, 0, 1) } != 0 {
        // SAFETY: as here.
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageA(&msg);
        }
    }
    wake(now());
}

/// Does what is due in every window, and answers how long until the next.
fn wake(now: u32) -> u32 {
    let left = |w: &Inner| w.wake.get().map(|(at, _)| at.wrapping_sub(now).cast_signed().max(0).cast_unsigned());
    let due: Option<Rc<Inner>> = shared().windows.borrow().iter().find(|w| left(w) == Some(0)).cloned();
    if let Some(window) = due {
        window.timer();
        return 0;
    }
    shared().windows.borrow().iter().filter_map(|w| left(w)).min().unwrap_or(u32::MAX)
}

/// Asks the system for a clock of 1 ms while something moves.
fn fine(on: bool) {
    if shared().fine.replace(on) != on {
        // SAFETY: each asking is taken back once.
        unsafe { if on { timeBeginPeriod(1) } else { timeEndPeriod(1) } };
    }
}

// ----- the window -----

impl Inner {
    fn size(&self) -> (i32, i32) {
        let mut r = [0; 4];
        // SAFETY: writes one rectangle.
        unsafe { GetClientRect(self.handle.get(), &mut r) };
        (r[2], r[3])
    }

    /// Gives an input to the tree; the app, the clipboard and the screen follow.
    fn input<R>(&self, f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if self.handle.get() == 0 {
            return None;
        }
        let mut asked = Vec::new();
        let result = {
            let mut ui = self.ui.try_borrow_mut().ok()?;
            if self.outside {
                let mut at = [0; 2];
                // SAFETY: writes one point, and only asks.
                let (w, h) = unsafe {
                    ClientToScreen(self.handle.get(), &mut at);
                    (GetSystemMetrics(0), GetSystemMetrics(1))
                };
                // a test is out of the screen, and has room around it
                ui.set_layer_room(Some(if self.hidden { [-2000, -2000, 2000, 2000] } else { [-at[0], -at[1], w - at[0], h - at[1]] }));
            }
            ui.tick(now());
            ui.hurry(shared().pacer.borrow().is_slow(micros()));
            let result = f(&mut ui);
            self.tell(&mut ui, &mut asked);
            if let Some(text) = ui.take_copied() {
                copy(self.handle.get(), &text);
            }
            if ui.wants_paste() {
                ui.paste(&pasted(self.handle.get()));
                self.tell(&mut ui, &mut asked);
            }
            result
        };
        self.cut();
        self.show();
        self.wait();
        // with nothing in use: these send messages back
        for command in asked {
            self.command(command);
        }
        Some(result)
    }

    /// The events go to the app, but those of the frame, which are for the window.
    fn tell(&self, ui: &mut Ui, asked: &mut Vec<u32>) {
        let Ok(mut handler) = self.handler.try_borrow_mut() else { return };
        while let Some(event) = ui.poll() {
            match event.action {
                Action::Command(c) if self.frame.is_some() && (WindowFrame::CLOSE..=WindowFrame::SYSTEM_MENU).contains(&c) => asked.push(c),
                _ => handler(ui, event),
            }
        }
    }

    fn command(&self, command: u32) {
        let hwnd = self.handle.get();
        // SAFETY: calls for our window.
        unsafe {
            match command {
                WindowFrame::CLOSE => _ = PostMessageA(hwnd, 0x10, 0, 0),
                WindowFrame::MINIMIZE => _ = ShowWindow(hwnd, 6),
                WindowFrame::MAXIMIZE => _ = ShowWindow(hwnd, 3),
                WindowFrame::RESTORE => _ = ShowWindow(hwnd, 9),
                // the menu of the system, as Alt and Space open it
                _ => _ = PostMessageA(hwnd, 0x112, 0xF100, 0x20),
            }
        }
    }

    /// The window has another size.
    fn resized(&self) {
        let (w, h) = self.size();
        // SAFETY: only asks.
        let maximized = unsafe { IsZoomed(self.handle.get()) } != 0;
        if w <= 0 || h <= 0 {
            return;
        }
        self.input(|ui| {
            if let Some(frame) = self.frame.and_then(|f| ui.get_mut::<WindowFrame>(f)).filter(|f| f.is_maximized() != maximized) {
                frame.set_maximized(maximized);
            }
            ui.resize(w, h);
        });
    }

    fn look_around(&self) {
        if self.outline.borrow().is_none() || self.hidden || self.handle.get() == 0 {
            return;
        }
        let (Ok(mut ui), (w, h)) = (self.ui.try_borrow_mut(), self.size()) else { return };
        let mut at = [0; 2];
        // SAFETY: our window, and one point.
        let seen = unsafe {
            ClientToScreen(self.handle.get(), &mut at);
            IsWindowVisible(self.handle.get()) != 0 && IsIconic(self.handle.get()) == 0
        };
        let corners = self.frame.and_then(|f| Some(ui.get::<WindowFrame>(f)?.corners(&ui.env))).filter(|c| c.tl > 0);
        let Some(corners) = corners.filter(|_| seen && w > 0 && h > 0) else { return };
        let now = outline::Around::read([at[0], at[1], at[0] + w, at[1] + h]);
        if self.outline.replace(Some(now.clone())).is_some_and(|old| old == now) {
            return;
        }
        // SAFETY: the DC of our window, given back.
        unsafe {
            let dc = GetDC(self.handle.get());
            let mut stats = self.stats.get();
            self.paint(&mut ui, dc, depth(), &outline::Around::parts((w, h), corners), &mut stats);
            self.stats.set(stats);
            ReleaseDC(self.handle.get(), dc);
        }
    }

    /// A window of glass is painted again where it is now, but not at each step while it is carried.
    fn moved(&self) {
        let mut at = [0; 2];
        // SAFETY: our window, and one point.
        unsafe { ClientToScreen(self.handle.get(), &mut at) };
        if !self.modal.get() && self.glass.try_borrow().is_ok_and(|g| g.1.is_some()) && self.at.get() != at {
            self.input(|ui| ui.fonts_changed());
        }
    }

    /// Gives the window the corners of its frame, which are others with another size or another theme.
    fn cut(&self) {
        let (w, h) = self.size();
        if self.frame.is_none() || w <= 0 || h <= 0 {
            return;
        }
        let Ok(ui) = self.ui.try_borrow() else { return };
        let (top, bottom) = self.frame.and_then(|f| Some(ui.get::<WindowFrame>(f)?.corners(&ui.env))).map_or((0, 0), |c| (c.tl, c.bl));
        drop(ui);
        let shape = (w, h, top, bottom);
        let before = self.shape.replace(shape);
        // a plain window has no shape, which costs the system at each move
        if before == shape || (before.2, before.3, top, bottom) == (0, 0, 0, 0) {
            return;
        }
        // SAFETY: the region is of the system once it is given.
        unsafe {
            // square at the foot: the round part is below it
            let foot = if bottom == 0 { top } else { 0 };
            let region = if top == 0 { 0 } else { CreateRoundRectRgn(0, 0, w + 1, h + 1 + foot, top * 2, top * 2) };
            SetWindowRgn(self.handle.get(), region, 1);
        }
    }

    /// Moves what scrolled and paints what changed.
    fn show(&self) {
        let (Ok(mut ui), Ok(mut changed)) = (self.ui.try_borrow_mut(), self.changed.try_borrow_mut()) else { return };
        let (slides, damage) = &mut *changed;
        let mut stats = self.stats.get();
        let start = micros();
        ui.layout();
        // SAFETY: only asks.
        if unsafe { IsWindowVisible(self.handle.get()) } == 0 {
            // what changed stays noted, and is painted when it shows
            return;
        }
        let bits = depth();
        // the dots that make up a colour in 16 bits have places of their own
        let tile = if bits == 16 { Rgb565::TILE } else { 1 };
        if stats.moves_well() {
            ui.take_slides(tile, slides, damage);
        } else {
            slides.clear();
            ui.take_damage_in(damage);
        }
        stats.layout += micros() - start;
        if damage.is_empty() && slides.is_empty() {
            self.stats.set(stats);
            self.follow(&mut ui, damage);
            return;
        }
        // SAFETY: the DC of our window, given back.
        unsafe {
            let dc = GetDC(self.handle.get());
            let start = micros();
            // what scrolls in a window of its own is painted again
            damage.extend(slides.iter().filter(|s| s.root.is_some()).map(|s| s.area));
            slides.retain(|s| s.root.is_none());
            for s in slides.drain(..) {
                stats.moved_pixels += u64::from(((s.area[2] - s.area[0]) * (s.area[3] - s.area[1])).unsigned_abs());
                slide::slide(self.handle.get(), dc, &s, damage);
            }
            if stats.moved_pixels > 0 {
                GdiFlush();
            }
            stats.moved += micros() - start;
            self.paint(&mut ui, dc, bits, damage, &mut stats);
            ReleaseDC(self.handle.get(), dc);
        }
        self.stats.set(stats);
        self.follow(&mut ui, damage);
    }

    /// Paints the window, in its own coordinates, with the glass that it has.
    fn paint_through(&self, ui: &mut Ui, t: &mut dyn Target, bits: u16, paint: impl FnOnce(&mut Ui, &mut dyn Target)) {
        let (glass, mut at) = (self.glass.borrow(), [0; 2]);
        let Some(behind) = glass.1.as_deref().filter(|_| bits > 8 && (!glass.0.window.is_empty() || glass.0.blends.is_some())) else { return paint(ui, t) };
        // what is inside the frame
        let inner = self.frame.and_then(|f| ui.children(f).first().map(|c| ui.rect(*c))).unwrap_or_default();
        // SAFETY: our window, and one point.
        unsafe { ClientToScreen(self.handle.get(), &mut at) };
        self.at.set(at);
        let panes: &[Pane] = &glass.0.window;
        paint(ui, &mut Glazed::new(t, Below::Picture(behind, (-at[0], -at[1])), panes, glass.0.blends).except(inner));
    }

    /// Paints parts of the window on a DC.
    fn paint(&self, ui: &mut Ui, dc: Handle, bits: u16, parts: &[Rect], stats: &mut Stats) {
        let outside = self.outside;
        // a bar is small, and what changes in it is seen together
        let show: Option<&dyn Fn() -> Handle> = if self.bar { Some(&|| dc) } else { None };
        let (w, h) = self.size();
        let corners = self.frame.and_then(|f| Some(ui.get::<WindowFrame>(f)?.corners(&ui.env))).filter(|c| c.tl > 0);
        let outline = self.outline.borrow();
        let outline = outline.as_ref().zip(corners);
        let line = ui.env.stroke(1);
        self.draw(ui, dc, bits, (w, h), parts, stats, show, |ui, t| {
            self.paint_through(ui, t, bits, |ui, t| if outside { ui.paint_window(t) } else { ui.paint(t) });
            if let Some((around, c)) = outline {
                around.draw(t, (w, h), c, line);
            }
        });
    }

    /// Paints parts of a surface of this size on a DC, by strips. With `show` nothing goes to the screen before all of it is ready: `show` is called then, which
    /// may bring the window there and answers the DC to copy to.
    #[expect(clippy::too_many_arguments, reason = "all of it is of one paint")]
    fn draw(&self, ui: &mut Ui, dc: Handle, bits: u16, size: (i32, i32), parts: &[Rect], stats: &mut Stats, show: Option<&dyn Fn() -> Handle>, draw: impl Fn(&mut Ui, &mut dyn Target)) {
        let back = ui.env.style.color(ColorRole::Window);
        if size.0 <= 0 || size.1 <= 0 {
            return;
        }
        if bits == 8 && show.is_none() {
            self.colors(ui, dc);
        }
        let start = micros();
        let mut copied = 0;
        let mut put = |dc: Handle, r: Rect, pixels: *const core::ffi::c_void, bits: u16| {
            let start = micros();
            let (w, h) = (r[2] - r[0], r[3] - r[1]);
            // SAFETY: the strip has these rows, one after the other.
            unsafe { SetDIBitsToDevice(dc, r[0], r[1], w as u32, h as u32, 0, 0, 0, h as u32, pixels, &BitmapInfo::new(w, h, bits), 0) };
            copied += micros() - start;
            stats.pixels += (w * h) as u64;
        };
        let mut ready: Vec<(Rect, Vec<u8>)> = Vec::new();
        let mut give = |r: Rect, pixels: *const core::ffi::c_void, bits: u16| {
            if show.is_none() {
                return put(dc, r, pixels, bits);
            }
            let len = ((r[2] - r[0]) * (r[3] - r[1])) as usize * usize::from(bits / 8);
            // SAFETY: the strip has these rows, one after the other.
            ready.push((r, unsafe { core::slice::from_raw_parts(pixels.cast::<u8>(), len) }.to_vec()));
        };
        let deep = if bits == 16 { 16 } else { 32 };
        if bits == 16 {
            // in a list of its own: the same one says what the windows of the menus paint
            let mut parts = parts.to_vec();
            let size = even(size, &mut parts);
            shared().few.borrow_mut().paint(size, &parts, back, |t| draw(ui, t), |r, p, _| give(r, p.as_ptr().cast(), 16));
        } else {
            shared().many.borrow_mut().paint(size, parts, back, |t| draw(ui, t), |r, p, _| give(r, p.as_ptr().cast(), 32));
        }
        if let Some(show) = show {
            let dc = show();
            if bits == 8 {
                self.colors(ui, dc);
            }
            ready.iter().for_each(|(r, pixels)| put(dc, *r, pixels.as_ptr().cast(), deep));
        }
        // SAFETY: only waits for what was asked to be on the screen.
        unsafe { GdiFlush() };
        stats.paints += 1;
        stats.copy += copied;
        stats.paint += (micros() - start).saturating_sub(copied);
    }

    /// The colours of the theme, on a display of 256: after the twenty of the system.
    fn colors(&self, ui: &Ui, dc: Handle) {
        const SYSTEM: [u32; 20] = [0, 0x800000, 0x008000, 0x808000, 0x000080, 0x800080, 0x008080, 0xC0C0C0, 0xC0DCC0, 0xA6CAF0, 0xFFFBF0, 0xA0A0A4, 0x808080, 0xFF0000, 0x00FF00, 0xFFFF00, 0x0000FF, 0xFF00FF, 0x00FFFF, 0xFFFFFF];
        let own = ui.env.style.palette();
        if own.is_empty() {
            return;
        }
        // SAFETY: a palette with as many colours as it says; it stays until the window goes or the theme changes.
        unsafe {
            let mut palette = self.palette.borrow_mut();
            if palette.1 != own {
                let all: Vec<u32> = [((20 + own.len()) as u32) << 16 | 0x300].into_iter().chain(SYSTEM.iter().chain(own).map(|c| (c & 0xFF) << 16 | c & 0xFF00 | c >> 16 & 0xFF)).collect();
                DeleteObject(palette.0);
                *palette = (CreatePalette(all.as_ptr()), own.to_vec());
            }
            SelectPalette(dc, palette.0, 0);
            RealizePalette(dc);
        }
    }

    /// Answers `WM_PAINT`.
    fn expose(&self) {
        let mut paint = PaintStruct::default();
        // SAFETY: the pair of calls around the painting of our window.
        unsafe {
            if let Ok(mut ui) = self.ui.try_borrow_mut() {
                // the system lets nothing be painted out of what it asks for
                for r in &ui.take_damage() {
                    InvalidateRect(self.handle.get(), r, 0);
                }
            }
            let dc = BeginPaint(self.handle.get(), &mut paint);
            if let Ok(mut ui) = self.ui.try_borrow_mut() {
                let mut stats = self.stats.get();
                self.paint(&mut ui, dc, depth(), &mut [paint.rect], &mut stats);
                self.stats.set(stats);
            }
            EndPaint(self.handle.get(), &paint);
        }
        self.wait();
    }

    /// When the window wakes up for the next thing that happens by itself.
    fn wait(&self) {
        let Ok(mut ui) = self.ui.try_borrow_mut() else { return };
        let (key, moves, clock) = (self.handle.get(), ui.needs_paint(), now());
        // SAFETY: only asks.
        let hidden = moves && unsafe { IsWindowVisible(key) == 0 || IsIconic(key) != 0 };
        if hidden {
            // nobody sees it go: when the window shows, it is there
            ui.settle();
        }
        let mut next = ui.next_wake().map(|t| (t, false));
        drop(ui);
        let mut pacer = shared().pacer.borrow_mut();
        pacer.hidden(key, hidden);
        pacer.moves(key, moves);
        if let Ask::Picture { late: ms } | Ask::Timer { ms } = pacer.ask(key) {
            next = Some((clock.wrapping_add(ms), !hidden));
        }
        drop(pacer);
        let leaves = clock.wrapping_add(LEFT_MS);
        if self.over.get() && next.is_none_or(|n| n.0.wrapping_sub(leaves).cast_signed() > 0) {
            next = Some((leaves, false));
        }
        self.wake.set(next);
        fine(shared().windows.borrow().iter().any(|w| w.wake.get().is_some_and(|n| n.1)));
        if self.modal.get() {
            self.system_timer();
        }
    }

    /// The timer of the system, while it has the messages: its shortest on Windows 95 is 55 ms.
    fn system_timer(&self) {
        // SAFETY: a timer of our window.
        unsafe {
            match self.wake.get() {
                Some((at, _)) if self.modal.get() => _ = SetTimer(self.handle.get(), TIMER, at.wrapping_sub(now()).cast_signed().max(1).cast_unsigned(), null()),
                _ => _ = KillTimer(self.handle.get(), TIMER),
            }
        }
    }

    /// The moment of [`Inner::wake`] came.
    fn timer(&self) {
        let Some((_, frame)) = self.wake.take() else { return };
        if self.over.get() && !self.pressed.get() {
            let mut at = [0; 2];
            // SAFETY: only asks.
            let here = unsafe { GetCursorPos(&mut at) != 0 && self.has(WindowFromPoint(Point(at[0], at[1]))) };
            if !here && !self.hidden {
                self.leave();
                return;
            }
        }
        if !frame {
            self.input(|_| {});
            return;
        }
        let begins = shared().pacer.borrow_mut().timer(micros());
        if begins {
            loop {
                let Some(key) = shared().pacer.borrow_mut().next_window() else { break };
                match find(key) {
                    Some(window) => _ = window.input(|_| {}),
                    None => shared().pacer.borrow_mut().gone(key),
                }
            }
            shared().pacer.borrow_mut().end(micros());
        }
        self.wait();
    }

    fn leave(&self) {
        self.over.set(false);
        self.input(|ui| ui.pointer_leave());
    }

    fn mods(&self) -> Mods {
        // SAFETY: only asks.
        let down = |k: i32| !self.hidden && unsafe { GetKeyState(k) } < 0;
        Mods { shift: down(0x10), ctrl: down(0x11), alt: down(0x12), ..Mods::default() }
    }

    /// What the frame has under a point of the window.
    fn hit(&self, x: i32, y: i32) -> Hit {
        let Ok(ui) = self.ui.try_borrow() else { return Hit::Client };
        self.frame.and_then(|f| Some(ui.get::<WindowFrame>(f)?.hit_test(&ui.env, ui.rect(f), x, y))).unwrap_or(Hit::Client)
    }

    /// A point of the first row that no control has: the window moves by it.
    fn is_title(&self, x: i32, y: i32) -> bool {
        self.hit(x, y) == Hit::Unified
            && self.ui.try_borrow_mut().is_ok_and(|mut ui| {
                ui.layer_count() <= 1
                    && !ui.access().iter().any(|n| {
                        let r = n.rect;
                        x >= r[0] && x < r[2] && y >= r[1] && y < r[3] && !matches!(n.access.role, Role::None | Role::Text | Role::Heading | Role::Group | Role::Navigation | Role::ToolBar | Role::Window | Role::Image)
                    })
            })
    }

    /// To the menu bar and back, as Alt and F10 do. False without one.
    fn menu_bar(&self) -> bool {
        let bar = self.ui.try_borrow_mut().ok().and_then(|mut ui| ui.access().iter().find(|n| n.access.role == Role::MenuBar).map(|n| n.id));
        let Some(bar) = bar else { return false };
        self.input(|ui| {
            ui.dismiss_light();
            let before = self.before.take();
            if ui.focus() != Some(bar) {
                self.before.set(ui.focus());
                ui.access_do(bar, None, AccessAction::Focus);
            } else if let Some(id) = before.filter(|id| ui.rect(*id) != [0; 4]) {
                ui.focus_on(Some(id));
            }
        });
        true
    }

    /// A key; true when a component used it.
    fn key(&self, vk: usize) -> bool {
        let m = self.mods();
        let key = match vk {
            0x08 => Key::Backspace,
            0x09 => Key::Tab,
            0x0D => Key::Enter,
            0x1B => Key::Escape,
            0x20 => Key::Space,
            0x21 => Key::PageUp,
            0x22 => Key::PageDown,
            0x23 => Key::End,
            0x24 => Key::Home,
            0x25 => Key::Left,
            0x26 => Key::Up,
            0x27 => Key::Right,
            0x28 => Key::Down,
            0x2E => Key::Delete,
            0x70..=0x7B => Key::Function((vk - 0x6F) as u8),
            // Ctrl and Alt together are AltGr, which types
            0x30..=0x39 | 0x41..=0x5A if (m.ctrl || m.alt) && !(m.ctrl && m.alt) => Key::Letter((vk as u8 as char).to_ascii_lowercase()),
            _ => return false,
        };
        self.input(|ui| {
            let focus = ui.focus();
            let used = ui.key(key, m);
            // a space is also typed, where the key left the focus
            self.used.set(used && (matches!(key, Key::Letter(_)) || (key == Key::Space && ui.focus() != focus)));
            used
        })
        .unwrap_or(false)
    }

    /// A message of the mouse in this window or in one that opened from it, at a point of this one. False for one that means
    /// nothing here.
    fn mouse(&self, hwnd: Handle, message: u32, x: i32, y: i32) -> bool {
        match message {
            0x200 => {
                self.over.set(true);
                self.input(|ui| ui.pointer_move(x, y));
            }
            0x201 | 0x203 => self.down(hwnd, x, y, Button::Main),
            0x204 | 0x206 => self.down(hwnd, x, y, Button::Secondary),
            0x202 => {
                if self.pressed.replace(false) {
                    // SAFETY: gives back what the press took.
                    unsafe { ReleaseCapture() };
                }
                self.input(|ui| ui.pointer_up(x, y));
            }
            _ => return false,
        }
        true
    }

    fn down(&self, hwnd: Handle, x: i32, y: i32, button: Button) {
        let (time, px, py, count) = self.press.get();
        // SAFETY: only asks.
        let near = now().wrapping_sub(time) <= unsafe { GetDoubleClickTime() } && (x - px).abs() <= 4 && (y - py).abs() <= 4;
        let count = if near { count % 3 + 1 } else { 1 };
        self.press.set((now(), x, y, count));
        if button == Button::Main && hwnd == self.handle.get() && self.is_title(x, y) {
            let mut at = [x, y];
            // the system moves the window, as by a title of its own
            // SAFETY: calls for our window; nothing of ours is in use.
            unsafe {
                ClientToScreen(hwnd, &mut at);
                SendMessageA(hwnd, if count == 2 { 0xA3 } else { 0xA1 }, 2, (at[1] as isize) << 16 | (at[0] as isize & 0xFFFF));
            }
            return;
        }
        if button == Button::Main {
            self.pressed.set(true);
            // SAFETY: our window.
            unsafe { SetCapture(hwnd) };
        }
        let m = self.mods();
        self.input(|ui| ui.pointer_down(x, y, count, button, m));
    }

    /// `turn` is 120 for a notch, away from the user.
    fn wheel(&self, l: isize, turn: i32) {
        let (x, y) = point(l);
        let mut at = [x, y];
        // SAFETY: changes one point.
        unsafe { ScreenToClient(self.handle.get(), &mut at) };
        self.input(|ui| {
            // three lines of 20
            let lines = ui.env.px(60);
            ui.wheel(at[0], at[1], -turn * lines / 120)
        });
    }

    fn message(&self, hwnd: Handle, message: u32, w: usize, l: isize) -> Option<isize> {
        let (x, y) = point(l);
        match message {
            // WM_SIZE, but not to an icon
            0x05 => {
                if w != 1 {
                    self.resized();
                }
            }
            // WM_ACTIVATE
            0x06 => {
                self.input(|ui| {
                    let on = w & 0xFFFF != 0;
                    ui.activate(on);
                    if !on {
                        ui.dismiss_light();
                    }
                });
                return None;
            }
            // WM_WINDOWPOSCHANGED: what comes of it goes on, and after it the window is at its place
            0x47 => {
                // SAFETY: the message as it came.
                let answer = unsafe { DefWindowProcA(hwnd, message, w, l) };
                self.look_around();
                self.moved();
                return Some(answer);
            }
            // WM_WINDOWPOSCHANGING: the desktop stays under all the others
            0x46 if self.desktop => {
                // SAFETY: the message brings a `WINDOWPOS`, whose second number is the window that it goes after.
                unsafe { *(l as *mut Handle).add(1) = 1 };
                return Some(0);
            }
            // WM_CLOSE
            0x10 => {
                let ask = self.closing.try_borrow().ok()?.clone();
                return ask.filter(|f| !f()).map(|_| 0);
            }
            // WM_HOTKEY
            0x312 => {
                let told = self.hot_keys.try_borrow().ok()?.clone();
                told.iter().for_each(|f| f(w));
            }
            0x0F => self.expose(),
            // WM_MOUSEACTIVATE: the program in use stays the one in use
            0x21 if self.bar => {
                self.note_front();
                return Some(3);
            }
            // WM_SYSCOLORCHANGE and WM_SETTINGCHANGE are for a theme that follows the system: none here does
            0x14 => return Some(1),
            // WM_SETCURSOR over the content
            0x20 if l & 0xFFFF == 1 => {
                let shape = match self.ui.try_borrow().ok()?.cursor() {
                    Cursor::Hand => 32649,
                    Cursor::Text => 32513,
                    Cursor::SizeHorizontal => 32644,
                    Cursor::SizeVertical => 32645,
                    Cursor::SizeDown => 32642,
                    Cursor::SizeUp => 32643,
                    Cursor::Move => 32646,
                    _ => 32512,
                };
                // SAFETY: the shapes of the system; an old one has no hand.
                unsafe {
                    let cursor = LoadCursorA(0, shape);
                    SetCursor(if cursor == 0 { LoadCursorA(0, 32512) } else { cursor });
                }
                return Some(1);
            }
            // WM_GETMINMAXINFO: a window without a frame would cover the taskbar
            0x24 => {
                let work = work_area();
                // SAFETY: the message brings five points to be changed.
                let info = unsafe { &mut *(l as *mut [[i32; 2]; 5]) };
                info[1] = [work[2] - work[0], work[3] - work[1]];
                info[2] = [work[0], work[1]];
                info[3] = [self.least.0, self.least.1];
            }
            // WM_NCHITTEST
            0x84 => {
                if self.bar {
                    // it comes before anything that a press does
                    self.note_front();
                }
                let mut at = [x, y];
                // SAFETY: changes one point.
                unsafe { ScreenToClient(hwnd, &mut at) };
                return Some(match self.hit(at[0], at[1]) {
                    Hit::Caption => 2,
                    Hit::Resize(-1, 0) => 10,
                    Hit::Resize(1, 0) => 11,
                    Hit::Resize(0, -1) => 12,
                    Hit::Resize(-1, -1) => 13,
                    Hit::Resize(1, -1) => 14,
                    Hit::Resize(0, 1) => 15,
                    Hit::Resize(-1, 1) => 16,
                    Hit::Resize(1, 1) => 17,
                    _ => 1,
                });
            }
            // WM_NCACTIVATE and WM_NCPAINT: there is nothing of the system to draw
            0x86 => return Some(1),
            0x85 => {}
            // WM_NCMOUSEMOVE: over the title or the border
            0xA0 => {
                if self.over.get() {
                    self.leave();
                }
                return None;
            }
            0x100 => {
                self.alt.set(false);
                self.used.set(false);
                return self.key(w).then_some(0);
            }
            0x102 => {
                if !self.used.replace(false) {
                    let text = wide(&[w as u8]);
                    if let Some(c) = text.chars().next().filter(|c| !c.is_control()) {
                        self.input(|ui| ui.type_char(c));
                    }
                }
            }
            0x104 => {
                self.used.set(false);
                self.alt.set(w == 0x12 && l & 1 << 30 == 0);
                return match w {
                    0x79 if self.menu_bar() => Some(0),
                    // Alt+F4 and Alt+Space are of the system
                    0x12 | 0x73 | 0x20 => None,
                    _ => self.key(w).then_some(0),
                };
            }
            0x105 if w == 0x12 => return (self.alt.replace(false) && self.menu_bar()).then_some(0),
            0x106 if self.used.replace(false) => {}
            0x113 if w == TIMER => self.timer(),
            popup::KEYBOARD if self.bar => self.keyboard(w != 0),
            0x200..=0x206 => _ = self.mouse(hwnd, message, x, y),
            0x20A => self.wheel(l, i32::from((w >> 16) as u16 as i16)),
            // something took the mouse from us: the press ends without acting
            0x215 => {
                if l != hwnd && self.pressed.replace(false) {
                    self.input(|ui| ui.pointer_up(-1, -1));
                }
            }
            // WM_ENTERSIZEMOVE and WM_EXITSIZEMOVE
            0x231 | 0x232 => {
                self.modal.set(message == 0x231);
                self.system_timer();
                self.moved();
            }
            _ if message == shared().wheel.get() => self.wheel(l, w as i32),
            _ => {
                let heard = self.heard.try_borrow().ok()?.clone().filter(|h| h.0 == message)?;
                heard.1(w);
            }
        }
        Some(0)
    }
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    // the whole window is ours to paint, from its beginning
    if message == 0x83 {
        return 0;
    }
    let window = find(hwnd);
    if let Some(answer) = window.as_ref().and_then(|x| x.message(hwnd, message, w, l)) {
        return answer;
    }
    // WM_NCDESTROY, the last of all
    if message == 0x82
        && let Some(window) = window
    {
        window.handle.set(0);
        window.popups.take();
        window.wake.set(None);
        shared().pacer.borrow_mut().gone(hwnd);
        shared().windows.borrow_mut().retain(|x| !Rc::ptr_eq(x, &window));
        // SAFETY: made by us, and nobody has it any more.
        unsafe { DeleteObject(window.palette.take().0) };
        // SAFETY: only leaves a message.
        unsafe {
            if shared().windows.borrow().is_empty() {
                fine(false);
                PostQuitMessage(0);
            }
        }
    }
    // SAFETY: the message as it came.
    unsafe { DefWindowProcA(hwnd, message, w, l) }
}

impl Stats {
    /// Whether to move what scrolls is faster than to paint it again. To read
    /// the memory of a display may be very slow, and then it is not. Until there are numbers of both, it moves.
    fn moves_well(&self) -> bool {
        const ENOUGH: u64 = 400_000;
        if self.moved_pixels < ENOUGH || self.pixels < ENOUGH {
            return true;
        }
        self.moved * self.pixels <= (self.paint + self.copy) * self.moved_pixels
    }
}

/// Makes the width of each part even, for a display of 16 bits: the rows of a bitmap have a whole number of 4 bytes. Answers the size of the surface that
/// has them all: in one of odd width a column past its edge is painted too, which the system cuts.
fn even(size: (i32, i32), parts: &mut [Rect]) -> (i32, i32) {
    for r in parts {
        // cut first: what goes past an edge would be cut to an odd width later
        *r = intersect(*r, [0, 0, size.0, size.1]);
        r[2] += (r[2] - r[0]) & 1;
    }
    (size.0 + 1, size.1)
}

/// Part of a rectangle that is in another, if any.
fn common(a: Rect, b: Rect) -> Option<Rect> {
    Some(intersect(a, b)).filter(|r| !is_empty(*r))
}

/// Ends the program: its entry has nobody to go back to.
#[cfg(feature = "runtime")]
pub fn exit(code: u32) -> ! {
    // SAFETY: ends the program.
    unsafe { ExitProcess(code) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A menu of 331 pixels came out slanted on a real display of 16 bits.
    #[test]
    fn every_part_has_an_even_width_inside_the_surface() {
        for width in [1, 2, 331, 332] {
            // the last ones go past the edges, as what is around a button does
            let mut parts = [[0, 0, width, 10], [width - 1, 0, width, 10], [0, 3, 1, 4], [-7, 0, 1, 4], [-8, -8, width + 8, 20], [width - 1, 0, width + 7, 9]];
            let size = even((width, 10), &mut parts);
            assert!(parts.iter().all(|r| (r[2] - r[0]) % 2 == 0 && r[0] >= 0 && r[2] <= size.0), "{width}: {parts:?}");
        }
    }
}
