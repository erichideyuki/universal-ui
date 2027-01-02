// SPDX-License-Identifier: MPL-2.0

//! Windows all drawn by universal-ui, frame and all, on X11. The app's side is as that of `uui-platform-win9x`: it makes a tree and gives it to
//! [`Window::open`], with a function for what comes from it, and [`run`] keeps the events going until the last window closes.
//!
//! - One thread has all the windows, and the connection with the display ([`desk`]).
//! - Where a compositor runs ([`Desk::is_composited`]) windows, menus and tooltips have shadows, round corners and glass with an opacity of their own.
//!   Without one they are cut to their shape, and what opens from them is painted over a picture of what it covers.
//! - The window manager moves the windows and changes their size, asked by the frame (`_NET_WM_MOVERESIZE`).
//!
//! What it does not have yet: accessibility (AT-SPI), dragging files, a list of monitors.

#![cfg(unix)]
#![warn(missing_docs)]

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::ffi::{CString, c_int, c_ulong, c_void};
use std::ptr::{null, null_mut};
use std::rc::Rc;
use std::time::{Duration, Instant};

use uui_core::shape::{Corners, inset, intersect, is_empty};
use uui_core::*;
use uui_glass::{Below, Blurred, Glass, Glazed, Pane, inside_corner};
use uui_navigation::{Hit, WindowFrame};
use uui_render_soft::{Argb, Pixels};
use uui_scene::{Image, ImageAlpha};

mod compose;
mod desk;
mod popup;
mod sys;

pub use compose::{Looks, Shadow, compose};
pub use desk::{Desk, WindowId, desk};
use sys::*;

/// What a window is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    /// Of a program.
    #[default]
    Normal,
    /// A bar of the desktop: over the other windows, in no list of them, and it has the keyboard only while something is open from it.
    Bar,
    /// What is behind all the others.
    Desktop,
    /// A message that shows over the others and takes nothing from them.
    Notice,
}

/// What a window is.
pub struct Options<'a> {
    /// The title.
    pub title: &'a str,
    /// Width and height, in pixels of the display; less where they do not fit.
    pub size: (i32, i32),
    /// The least the user can make it.
    pub least: (i32, i32),
    /// Where it is on the screen: left, top, right and bottom. Where the window manager says by default.
    pub place: Option<Rect>,
    /// What it is for.
    pub kind: Kind,
    /// The name by which the desktop knows the program (`WM_CLASS`).
    pub class: &'a str,
}

impl Default for Options<'_> {
    fn default() -> Self {
        Options { title: "", size: (800, 600), least: (300, 200), place: None, kind: Kind::Normal, class: "universal-ui" }
    }
}

/// What the app does with an event of its tree.
pub type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

/// What happened on the display that is not of the tree of a window, for a shell ([`listen`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Notice {
    /// A property of a window changed ([`Desk::watch`]): its number.
    Property(WindowId, u64),
    /// A message for one of our windows: the window it is about, its number and what it brings.
    Message(WindowId, u64, [i64; 5]),
    /// A key asked for with [`hot_keys`], by its place in the list.
    Key(usize),
    /// A window is gone.
    Gone(WindowId),
    /// A window that is watched has another place or another size.
    Moved(WindowId),
    /// What one of our windows owned is of another one now.
    Lost(u64),
}

/// A window with its tree. Clones are the same window.
#[derive(Clone)]
pub struct Window(Rc<Inner>);

struct Inner {
    desk: &'static Desk,
    id: Cell<Id>,
    /// Its pixels have an opacity.
    clear: bool,
    kind: Kind,
    ui: RefCell<Ui>,
    handler: RefCell<Handler>,
    frame: Option<NodeId>,
    context: Cell<*mut c_void>,
    size: Cell<(i32, i32)>,
    /// Its corner on the screen.
    at: Cell<(i32, i32)>,
    popups: RefCell<Vec<popup::Popup>>,
    /// The pointer and the keyboard are ours, for something is open.
    grabbed: Cell<(bool, bool)>,
    closing: RefCell<Option<Rc<dyn Fn() -> bool>>>,
    glass: RefCell<Glass>,
    /// What is behind everything on the screen, for a window of glass where windows have no opacity.
    behind: RefCell<Option<Rc<Blurred>>>,
    /// The translucent line around a window of round corners, and its opacity.
    line: Cell<Option<(Rgb, u8)>>,
    shape: Cell<(i32, i32, i32, i32)>,
    press: Cell<(c_ulong, i32, i32, u8)>,
    pressed: Cell<bool>,
    alt: Cell<bool>,
    before: Cell<Option<NodeId>>,
    wake: Cell<Option<(u32, bool)>>,
    cursor: Cell<u32>,
    changed: RefCell<Vec<Rect>>,
}

type Listener = Rc<dyn Fn(&Notice)>;

#[derive(Default)]
struct Shared {
    windows: RefCell<Vec<Rc<Inner>>>,
    pacer: RefCell<Pacer<Id>>,
    copied: RefCell<String>,
    owner: Cell<Id>,
    keys: RefCell<Vec<(u32, u32)>>,
    listener: RefCell<Option<Listener>>,
    /// Events that came while something was waited for.
    later: RefCell<VecDeque<XEvent>>,
    buffer: RefCell<Vec<Argb>>,
    cursors: RefCell<Vec<(u32, Id)>>,
}

thread_local!(static SHARED: Shared = Shared::default());

fn find(id: Id) -> Option<Rc<Inner>> {
    SHARED.with(|s| s.windows.borrow().iter().find(|w| w.id.get() == id || w.popups.try_borrow().is_ok_and(|all| all.iter().any(|p| p.id == id))).cloned())
}

/// Microseconds from any point.
pub fn micros() -> u64 {
    thread_local!(static START: Instant = Instant::now());
    START.with(|s| s.elapsed().as_micros() as u64)
}

fn now() -> u32 {
    (micros() / 1000) as u32
}

/// Calls `f` with what happens on the display besides the windows of the program, with nothing of them in use.
pub fn listen(f: impl Fn(&Notice) + 'static) {
    SHARED.with(|s| *s.listener.borrow_mut() = Some(Rc::new(f)));
}

/// Asks for keys whatever program is in use, each by its keysym and its modifiers as X has them: 1 Shift, 4 Control, 8 Alt, 64 the Windows key. [`Notice::Key`]
/// tells of them. One that another program has does not come.
pub fn hot_keys(keys: &[(u64, u32)]) {
    if let Some(desk) = desk() {
        SHARED.with(|s| *s.keys.borrow_mut() = keys.iter().map(|k| (desk.grab_key(k.0, k.1), k.1)).collect());
    }
}

/// Puts a text in the clipboard, while the program runs.
pub fn copy(text: &str) {
    let Some(desk) = desk() else { return };
    SHARED.with(|s| {
        *s.copied.borrow_mut() = text.into();
        if let Some(w) = s.windows.borrow().first() {
            s.owner.set(w.id.get());
            // SAFETY: only a request.
            unsafe { XSetSelectionOwner(desk.d, desk.atom("CLIPBOARD") as Id, w.id.get(), desk.time.get()) };
        }
    });
}

fn pasted(desk: &Desk, w: Id) -> String {
    let (board, kind, to) = (desk.atom("CLIPBOARD") as Id, desk.atom("UTF8_STRING") as Id, desk.atom("UUI_PASTED"));
    // SAFETY: requests, and an event that is here.
    unsafe {
        if XGetSelectionOwner(desk.d, board) == SHARED.with(|s| s.owner.get()) {
            return SHARED.with(|s| s.copied.borrow().clone());
        }
        XConvertSelection(desk.d, board, kind, to as Id, w, desk.time.get());
        XFlush(desk.d);
        let start = Instant::now();
        let mut e = XEvent::default();
        // a program that hangs does not hang this one
        while start.elapsed() < Duration::from_millis(500) {
            if XCheckTypedWindowEvent(desk.d, w, 31, &mut e) != 0 {
                let text = if e.selection.property == 0 { None } else { desk.text(w as WindowId, "UUI_PASTED") };
                desk.forget(w as WindowId, "UUI_PASTED");
                return text.unwrap_or_default().replace("\r\n", "\n");
            }
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    String::new()
}

impl Window {
    /// Opens a window with this tree. `frame` is the [`WindowFrame`] in it, if there is one. `None` without a display.
    pub fn open(options: &Options<'_>, mut ui: Ui, frame: Option<NodeId>, handler: Handler) -> Option<Window> {
        let desk = desk()?;
        ui.set_screen(ScreenColors::Many);
        let clear = desk.is_composited();
        let work = desk.work_area();
        let (mut w, mut h) = (options.size.0.min(work[2] - work[0]), options.size.1.min(work[3] - work[1]));
        if let Some(p) = options.place {
            (w, h) = (p[2] - p[0], p[3] - p[1]);
        }
        let (w, h) = (w.max(1), h.max(1));
        // in the middle, and a little further for each window of a program that is there already
        let many = desk.numbers(desk.root(), "_NET_CLIENT_LIST").len() as i32 % 6 * 26;
        let middle = |from: i32, to: i32, size: i32| (from + (to - from - size) / 2 - 52 + many).clamp(from, (to - size).max(from));
        let at = options.place.map_or((middle(work[0], work[2], w), middle(work[1], work[3], h)), |p| (p[0], p[1]));
        let id = desk.make([at.0, at.1, at.0 + w, at.1 + h], clear, options.kind == Kind::Notice);
        let me = id as WindowId;
        desk.set_text(me, "_NET_WM_NAME", options.title);
        desk.set_text(me, "WM_NAME", options.title);
        desk.set_numbers(me, "_NET_WM_PID", "CARDINAL", &[std::process::id().into()]);
        // no frame of the window manager
        desk.set_numbers(me, "_MOTIF_WM_HINTS", "_MOTIF_WM_HINTS", &[2, 0, 0, 0, 0]);
        let atoms = |names: &[&str]| names.iter().map(|n| desk.atom(n) as i64).collect::<Vec<_>>();
        desk.set_numbers(me, "WM_PROTOCOLS", "ATOM", &atoms(&["WM_DELETE_WINDOW"]));
        let (kind, states): (_, &[&str]) = match options.kind {
            Kind::Normal => ("_NET_WM_WINDOW_TYPE_NORMAL", &[]),
            Kind::Bar => ("_NET_WM_WINDOW_TYPE_DOCK", &["_NET_WM_STATE_STICKY", "_NET_WM_STATE_SKIP_TASKBAR", "_NET_WM_STATE_SKIP_PAGER", "_NET_WM_STATE_ABOVE"]),
            Kind::Desktop => ("_NET_WM_WINDOW_TYPE_DESKTOP", &["_NET_WM_STATE_STICKY", "_NET_WM_STATE_SKIP_TASKBAR", "_NET_WM_STATE_SKIP_PAGER", "_NET_WM_STATE_BELOW"]),
            Kind::Notice => ("_NET_WM_WINDOW_TYPE_NOTIFICATION", &["_NET_WM_STATE_ABOVE"]),
        };
        desk.set_numbers(me, "_NET_WM_WINDOW_TYPE", "ATOM", &atoms(&[kind]));
        if !states.is_empty() {
            desk.set_numbers(me, "_NET_WM_STATE", "ATOM", &atoms(states));
        }
        let class = CString::new(options.class).unwrap_or_default();
        // SAFETY: our window, and texts and numbers that are here.
        let context = unsafe {
            XSetClassHint(desk.d, id, &[class.as_ptr(), class.as_ptr()]);
            // a place that the program chose, and the least size
            let placed = 1 << 2;
            XSetWMNormalHints(desk.d, id, &SizeHints { flags: 1 << 4 | placed, least: [options.least.0, options.least.1], ..SizeHints::default() });
            if desk.input.get().is_null() {
                null_mut()
            } else {
                XCreateIC(desk.input.get(), c"inputStyle".as_ptr(), 0x0408 as c_ulong, c"clientWindow".as_ptr(), id, c"focusWindow".as_ptr(), id, null::<c_void>())
            }
        };
        let inner = Rc::new(Inner {
            desk,
            id: Cell::new(id),
            clear,
            kind: options.kind,
            ui: RefCell::new(ui),
            handler: RefCell::new(handler),
            frame,
            context: Cell::new(context),
            size: Cell::new((w, h)),
            at: Cell::new(at),
            popups: RefCell::default(),
            grabbed: Cell::default(),
            closing: RefCell::default(),
            glass: RefCell::default(),
            behind: RefCell::default(),
            line: Cell::new(None),
            shape: Cell::default(),
            press: Cell::default(),
            pressed: Cell::default(),
            alt: Cell::default(),
            before: Cell::default(),
            wake: Cell::default(),
            cursor: Cell::new(0),
            changed: RefCell::default(),
        });
        SHARED.with(|s| s.windows.borrow_mut().push(inner.clone()));
        inner.input(|ui| ui.resize(w, h));
        // SAFETY: our window.
        unsafe {
            XMapRaised(desk.d, id);
            if options.kind == Kind::Desktop {
                XLowerWindow(desk.d, id);
            }
            XFlush(desk.d);
        }
        Some(Window(inner))
    }

    /// Its number on the display.
    pub fn handle(&self) -> WindowId {
        self.0.id.get() as WindowId
    }

    /// Changes the tree; the screen follows. `None` when it is in use, as inside the handler, or closed.
    pub fn update<R>(&self, f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        self.0.input(f)
    }

    /// Changes the title.
    pub fn set_title(&self, title: &str) {
        self.0.desk.set_text(self.handle(), "_NET_WM_NAME", title);
        self.0.desk.set_text(self.handle(), "WM_NAME", title);
        if let Some(frame) = self.0.frame {
            self.update(|ui| ui.get_mut::<WindowFrame>(frame).map(|f| f.set_title(title)));
        }
    }

    /// Its pictures for the lists of windows, each square and with its side, `0xAARRGGBB` not multiplied.
    pub fn set_icons(&self, all: &[(i32, Vec<u32>)]) {
        let numbers: Vec<i64> = all.iter().flat_map(|(side, pixels)| [i64::from(*side); 2].into_iter().chain(pixels.iter().map(|p| i64::from(*p)))).collect();
        self.0.desk.set_numbers(self.handle(), "_NET_WM_ICON", "CARDINAL", &numbers);
    }

    /// Puts the window in another place of the screen: left, top, right and bottom.
    pub fn place(&self, r: Rect) {
        let (w, h) = ((r[2] - r[0]).max(1), (r[3] - r[1]).max(1));
        // SAFETY: our window.
        unsafe { XMoveResizeWindow(self.0.desk.d, self.0.id.get(), r[0], r[1], w as u32, h as u32) };
        self.0.at.set((r[0], r[1]));
        self.0.resized(w, h);
        self.0.desk.flush();
    }

    /// Where it is on the screen.
    pub fn bounds(&self) -> Rect {
        let ((x, y), (w, h)) = (self.0.at.get(), self.0.size.get());
        [x, y, x + w, y + h]
    }

    /// Keeps an edge of the screen for a bar: how much from the left, the right, the top and the bottom.
    pub fn keep_edge(&self, all: [i32; 4]) {
        let (w, h) = self.0.desk.size();
        let [l, r, t, b] = all.map(i64::from);
        self.0.desk.set_numbers(self.handle(), "_NET_WM_STRUT", "CARDINAL", &[l, r, t, b]);
        let (w, h) = (i64::from(w) - 1, i64::from(h) - 1);
        let span = |on: i64, to: i64| if on > 0 { [0, to] } else { [0, 0] };
        let rest = [span(l, h), span(r, h), span(t, w), span(b, w)].concat();
        self.0.desk.set_numbers(self.handle(), "_NET_WM_STRUT_PARTIAL", "CARDINAL", &[[l, r, t, b].as_slice(), &rest].concat());
    }

    /// Closes the window, once what runs now is over.
    pub fn close(&self) {
        self.0.desk.tell(self.handle(), self.handle(), "WM_PROTOCOLS", [self.0.desk.atom("WM_DELETE_WINDOW") as i64, 0, 0, 0, 0]);
    }

    /// Asks `f` before the window closes, by whatever way: with false it stays. [`Window::close`] asks too.
    pub fn before_close(&self, f: impl Fn() -> bool + 'static) {
        *self.0.closing.borrow_mut() = Some(Rc::new(f));
    }

    /// Makes glass of some colours of the window and of what opens from it ([`Glass`]). Where windows have no opacity, `behind` is what shows through the window
    /// itself: a picture of the whole screen with nothing on it, already blurred.
    pub fn set_glass(&self, glass: Glass, behind: Option<Rc<Blurred>>) {
        let same = *self.0.glass.borrow() == glass && self.0.behind.borrow().as_ref().map(Rc::as_ptr) == behind.as_ref().map(Rc::as_ptr);
        if !same {
            *self.0.glass.borrow_mut() = glass;
            *self.0.behind.borrow_mut() = behind;
            self.0.tell_blur();
            self.repaint();
        }
    }

    /// The line around a window of round corners, in this colour and with this opacity over what is behind the window: only where windows have one.
    pub fn set_line(&self, line: Option<(Rgb, u8)>) {
        if self.0.line.replace(line) != line {
            self.repaint();
        }
    }

    /// Whether the window is still there.
    pub fn is_open(&self) -> bool {
        self.handle() != 0
    }

    /// Whether its pixels have an opacity.
    pub fn is_clear(&self) -> bool {
        self.0.clear
    }

    /// The windows of what is open from this one, the last on top.
    pub fn popups(&self) -> Vec<WindowId> {
        self.0.popups.try_borrow().map(|all| all.iter().map(|p| p.id as WindowId).collect()).unwrap_or_default()
    }

    /// Paints all of it again, now.
    pub fn repaint(&self) {
        self.0.input(|ui| ui.fonts_changed());
    }
}

impl Desk {
    /// Makes a window; `free` is one that the window manager leaves alone.
    fn make(&self, r: Rect, clear: bool, free: bool) -> Id {
        let clear = self.clear.filter(|_| clear);
        // keys, buttons, motion, leaving, exposure, structure, focus and properties
        let events = 1 | 2 | 1 << 2 | 1 << 3 | 1 << 5 | 1 << 6 | 1 << 15 | 1 << 17 | 1 << 21 | 1 << 22;
        let mut a = Attributes { redirect: free.into(), events, ..Attributes::default() };
        // SAFETY: a window of the connection, with the visual and the colours that go together. What is set: the pixel of the border, the redirection, the events and the
        // colours; without a background the system paints nothing before we do.
        unsafe {
            let (visual, depth) = match clear {
                Some((visual, map)) => {
                    a.colormap = map;
                    (visual, 32)
                }
                None => {
                    a.colormap = XDefaultColormap(self.d, self.screen);
                    (XDefaultVisual(self.d, self.screen), XDefaultDepth(self.d, self.screen))
                }
            };
            XCreateWindow(self.d, self.root() as Id, r[0], r[1], (r[2] - r[0]).max(1) as u32, (r[3] - r[1]).max(1) as u32, 0, depth, 1, visual, 1 << 3 | 1 << 9 | 1 << 11 | 1 << 13, &mut a)
        }
    }

    /// Copies pixels to a window, multiplied by their opacity where it has one.
    fn show(&self, w: Id, clear: bool, r: Rect, pixels: &[Argb]) {
        // SAFETY: `Argb` is a number of 32 bits and nothing else.
        let pixels = unsafe { std::slice::from_raw_parts(pixels.as_ptr().cast::<u32>(), pixels.len()) };
        // SAFETY: only asks.
        let (visual, depth) = match self.clear.filter(|_| clear) {
            Some((visual, _)) => (visual, 32),
            None => unsafe { (XDefaultVisual(self.d, self.screen), XDefaultDepth(self.d, self.screen) as u32) },
        };
        desk::put(self.d, w, visual, depth, r, pixels);
    }

    /// Gives a window a shape of these rectangles; `input` is only where it takes the pointer.
    fn cut(&self, w: Id, input: bool, all: Option<&[Rect]>) {
        let kind = if input { 2 } else { 0 };
        // SAFETY: as many rectangles as told.
        unsafe {
            match all {
                Some(all) => {
                    let all: Vec<Rectangle> = all.iter().map(|r| Rectangle { x: r[0] as i16, y: r[1] as i16, width: (r[2] - r[0]) as u16, height: (r[3] - r[1]) as u16 }).collect();
                    XShapeCombineRectangles(self.d, w, kind, 0, 0, all.as_ptr(), all.len() as c_int, 0, 0);
                }
                None => XShapeCombineMask(self.d, w, kind, 0, 0, 0, 0),
            }
        }
    }
}

fn faded(p: Argb, share: u8) -> Argb {
    Argb([24, 16, 8, 0].iter().fold(0, |c, s| c | ((p.0 >> s & 0xFF) * u32::from(share) + 127) / 255 << s))
}

/// Makes the corners of a picture round, and the line around it: `r` is the part of a window of `size` that the pixels are.
fn finish(pixels: &mut [Argb], r: Rect, (w, h): (i32, i32), c: Corners, line: Option<(Rgb, u8)>) {
    let wide = r[2] - r[0];
    let ink = line.map(|(color, alpha)| faded(Argb(0xFF00_0000 | color), alpha));
    let mut at = |x: i32, y: i32, f: &dyn Fn(Argb) -> Argb| {
        if x >= r[0] && x < r[2] && y >= r[1] && y < r[3] {
            let p = &mut pixels[((y - r[1]) * wide + x - r[0]) as usize];
            *p = f(*p);
        }
    };
    if let Some(ink) = ink {
        for x in c.tl..w - c.tr {
            at(x, 0, &|_| ink);
        }
        for x in c.bl..w - c.br {
            at(x, h - 1, &|_| ink);
        }
        for y in c.tl..h - c.bl {
            at(0, y, &|_| ink);
        }
        for y in c.tr..h - c.br {
            at(w - 1, y, &|_| ink);
        }
    }
    for (radius, right, foot) in [(c.tl, false, false), (c.tr, true, false), (c.bl, false, true), (c.br, true, true)] {
        for y in 0..radius {
            for x in 0..radius {
                let all = inside_corner(radius, x, y);
                // what is inside a corner smaller by the line is not of the line
                let inner = if ink.is_none() { all } else if x == 0 || y == 0 { 0 } else { inside_corner(radius - 1, x - 1, y - 1) };
                if inner == 255 {
                    continue;
                }
                let (px, py) = (if right { w - 1 - x } else { x }, if foot { h - 1 - y } else { y });
                at(px, py, &|p| {
                    let (face, edge) = (faded(p, inner), faded(ink.unwrap_or_default(), all.saturating_sub(inner)));
                    Argb(face.0.wrapping_add(edge.0))
                });
            }
        }
    }
}

/// The rectangles of a window with these corners, without half pixels.
fn hard_shape((w, h): (i32, i32), c: Corners) -> Vec<Rect> {
    let out = |radius: i32, n: i32| (0..radius).find(|x| inside_corner(radius, *x, n) >= 128).unwrap_or(radius);
    let (top, foot) = (c.tl.max(c.tr), c.bl.max(c.br));
    let mut all: Vec<Rect> = (0..top).map(|y| [if y < c.tl { out(c.tl, y) } else { 0 }, y, w - if y < c.tr { out(c.tr, y) } else { 0 }, y + 1]).collect();
    all.push([0, top, w, h - foot]);
    all.extend((0..foot).map(|y| [if y < c.bl { out(c.bl, y) } else { 0 }, h - 1 - y, w - if y < c.br { out(c.br, y) } else { 0 }, h - y]));
    all
}

/// The pixels a surface is painted over, before anything of it.
enum Ground<'a> {
    /// One colour, there; where it is a glass it is glass already.
    Color(Rgb, Rect),
    /// Nothing.
    Clear,
    /// What was there.
    Picture(&'a [u32], (i32, i32)),
}

impl Inner {
    /// Gives an input to the tree; the app, the clipboard and the screen follow.
    fn input<R>(&self, f: impl FnOnce(&mut Ui) -> R) -> Option<R> {
        if self.id.get() == 0 {
            return None;
        }
        let mut asked = Vec::new();
        let result = {
            let mut ui = self.ui.try_borrow_mut().ok()?;
            let ((x, y), (w, h)) = (self.at.get(), self.desk.size());
            // what opens from a bar at the foot stays over it, tooltips too
            let foot = if self.kind == Kind::Bar && y > h / 2 { 0 } else { h - y };
            ui.set_layer_room(Some([-x, -y, w - x, foot]));
            ui.tick(now());
            SHARED.with(|s| ui.hurry(s.pacer.borrow().is_slow(micros())));
            let result = f(&mut ui);
            self.tell(&mut ui, &mut asked);
            if let Some(text) = ui.take_copied() {
                copy(&text);
            }
            if ui.wants_paste() {
                ui.paste(&pasted(self.desk, self.id.get()));
                self.tell(&mut ui, &mut asked);
            }
            result
        };
        self.cut();
        self.show();
        self.wait();
        for command in asked {
            self.command(command);
        }
        self.desk.flush();
        Some(result)
    }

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
        let me = self.id.get() as WindowId;
        match command {
            WindowFrame::CLOSE => self.desk.tell(me, me, "WM_PROTOCOLS", [self.desk.atom("WM_DELETE_WINDOW") as i64, 0, 0, 0, 0]),
            // SAFETY: our window.
            WindowFrame::MINIMIZE => _ = unsafe { XIconifyWindow(self.desk.d, self.id.get(), self.desk.screen) },
            WindowFrame::MAXIMIZE | WindowFrame::RESTORE => self.maximize(command == WindowFrame::MAXIMIZE),
            _ => {}
        }
    }

    fn maximize(&self, on: bool) {
        let sides = ["_NET_WM_STATE_MAXIMIZED_VERT", "_NET_WM_STATE_MAXIMIZED_HORZ"].map(|n| self.desk.atom(n) as i64);
        self.desk.tell(self.desk.root(), self.id.get() as WindowId, "_NET_WM_STATE", [on.into(), sides[0], sides[1], 1, 0]);
    }

    fn resized(&self, w: i32, h: i32) {
        if self.size.replace((w, h)) != (w, h) {
            self.input(|ui| ui.resize(w, h));
        }
    }

    fn corners(&self, ui: &Ui) -> Corners {
        self.frame.and_then(|f| Some(ui.get::<WindowFrame>(f)?.corners(&ui.env))).unwrap_or(Corners::NONE)
    }

    /// Gives the window the corners of its frame, where its pixels have no opacity.
    fn cut(&self) {
        let Ok(ui) = self.ui.try_borrow() else { return };
        let (c, (w, h)) = (self.corners(&ui), self.size.get());
        let shape = (w, h, c.tl, c.bl);
        let before = self.shape.replace(shape);
        if self.clear && self.frame.is_some() && (before == (0, 0, 0, 0) || before.2 != c.tl) {
            // for the shadow that a compositor draws
            self.desk.set_numbers(self.id.get() as WindowId, "_UUI_RADIUS", "CARDINAL", &[c.tl.into()]);
        }
        if self.clear || before == shape || (before.2, before.3, c.tl, c.bl) == (0, 0, 0, 0) {
            return;
        }
        self.desk.cut(self.id.get(), false, (c.tl.max(c.bl) > 0).then(|| hard_shape((w, h), c)).as_deref());
    }

    /// Paints what changed.
    fn show(&self) {
        let (Ok(mut ui), Ok(mut damage)) = (self.ui.try_borrow_mut(), self.changed.try_borrow_mut()) else { return };
        ui.layout();
        ui.take_damage_in(&mut damage);
        self.paint(&mut ui, &damage);
        self.follow(&mut ui, &damage);
    }

    /// Paints parts of the window.
    fn paint(&self, ui: &mut Ui, parts: &[Rect]) {
        let (size, c, at) = (self.size.get(), self.corners(ui), self.at.get());
        let glass = self.glass.borrow();
        let behind = self.behind.borrow();
        let below = match &*behind {
            _ if self.clear => Some(Below::Clear),
            Some(b) => Some(Below::Picture(b, (-at.0, -at.1))),
            None => None,
        };
        let (panes, blends): (&[Pane], _) = if below.is_some() { (&glass.window, glass.blends) } else { (&[], None) };
        let back = ui.env.style.color(ColorRole::Window);
        // only what is a surface by itself paints its shadow; elsewhere what is black and comes first is a letter
        let shaded = if self.kind == Kind::Notice { [0, 0, size.0, size.1] } else { [0; 4] };
        // what is inside the frame
        let inner = self.frame.and_then(|f| ui.children(f).first().map(|c| ui.rect(*c))).unwrap_or([0; 4]);
        let line = self.line.get().filter(|_| self.clear && c.tl > 0);
        for r in parts {
            let r = intersect(*r, [0, 0, size.0, size.1]);
            if !is_empty(r) {
                // a window without a frame is a bar or a desktop, which paints all that it has
                let ground = match () {
                    () if self.clear && self.frame.is_none() => Ground::Clear,
                    // a title of glass has nothing under it
                    () if self.clear && blends.is_some() => Ground::Color(back, inner),
                    () => Ground::Color(back, r),
                };
                let end = |pixels: &mut [Argb]| if self.clear { finish(pixels, r, size, c, line) };
                self.draw(self.id.get(), size, r, ground, (below.unwrap_or(Below::Clear), panes, blends, inner, (shaded, c.tl)), end, |t| ui.paint_window(t));
            }
        }
    }

    /// Paints a part of a surface and takes it to the screen.
    #[expect(clippy::too_many_arguments, reason = "all of it is of one paint")]
    fn draw(&self, to: Id, size: (i32, i32), r: Rect, ground: Ground<'_>, glass: (Below<'_>, &[Pane], Option<u8>, Rect, (Rect, i32)), end: impl FnOnce(&mut [Argb]), paint: impl FnOnce(&mut dyn Target)) {
        let n = ((r[2] - r[0]) * (r[3] - r[1])) as usize;
        SHARED.with(|s| {
            let mut buffer = s.buffer.borrow_mut();
            buffer.clear();
            buffer.resize(n, Argb(0));
            let mut target = Pixels::part(&mut buffer[..], r, size);
            let (below, panes, blends, except, (body, radius)) = glass;
            if let Ground::Picture(pixels, (width, height)) = ground {
                target.image(0, 0, &Image { width, height, stride: width as usize, alpha: ImageAlpha::Opaque, pixels });
            }
            if panes.is_empty() && blends.is_none() {
                if let Ground::Color(c, there) = ground {
                    target.fill(intersect(r, there), c);
                }
                paint(&mut target);
            } else {
                let mut target = Glazed::new(&mut target, below, panes, blends).except(except).over(body, radius);
                if let Ground::Color(c, there) = ground {
                    target.fill(intersect(r, there), c);
                }
                paint(&mut target);
            }
            end(&mut buffer);
            self.desk.show(to, self.clear, r, &buffer);
            // one of a whole screen is not kept
            if buffer.capacity() > 1 << 20 {
                *buffer = Vec::new();
            }
        });
    }

    /// Tells a compositor where to blur what is behind the window. The property is that of KWin, which others read too.
    fn tell_blur(&self) {
        let glass = self.glass.borrow();
        let (w, h) = self.size.get();
        let on = self.clear && glass.reach > 0 && (glass.blends.is_some() || glass.window.iter().any(|p| p.alpha < 255));
        self.blur(self.id.get(), on.then_some([0, 0, w, h]));
    }

    fn blur(&self, w: Id, r: Option<Rect>) {
        const NAME: &str = "_KDE_NET_WM_BLUR_BEHIND_REGION";
        if r.is_some() {
            // how far, and how strong the colours are, for our own compositor
            let glass = self.glass.borrow();
            self.desk.set_numbers(w as WindowId, "_UUI_BLUR", "CARDINAL", &[glass.reach.into(), glass.vivid.into()]);
        }
        match r {
            Some(r) => self.desk.set_numbers(w as WindowId, NAME, "CARDINAL", &[r[0], r[1], r[2] - r[0], r[3] - r[1]].map(i64::from)),
            None => self.desk.forget(w as WindowId, NAME),
        }
    }

    /// When the window wakes up for the next thing that happens by itself.
    fn wait(&self) {
        let Ok(ui) = self.ui.try_borrow() else { return };
        let (key, moves, clock) = (self.id.get(), ui.needs_paint(), now());
        let mut next = ui.next_wake().map(|t| (t, false));
        SHARED.with(|s| {
            let mut pacer = s.pacer.borrow_mut();
            pacer.moves(key, moves);
            if let Ask::Picture { late: ms } | Ask::Timer { ms } = pacer.ask(key) {
                next = Some((clock.wrapping_add(ms), true));
            }
        });
        self.wake.set(next);
    }

    fn timer(&self) {
        let Some((_, frame)) = self.wake.take() else { return };
        if !frame {
            self.input(|_| {});
            return;
        }
        if SHARED.with(|s| s.pacer.borrow_mut().timer(micros())) {
            while let Some(key) = SHARED.with(|s| s.pacer.borrow_mut().next_window()) {
                match find(key) {
                    Some(window) => _ = window.input(|_| {}),
                    None => SHARED.with(|s| s.pacer.borrow_mut().gone(key)),
                }
            }
            SHARED.with(|s| s.pacer.borrow_mut().end(micros()));
        }
        self.wait();
    }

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

    /// The corner of a window of ours in the coordinates of the tree.
    fn from(&self, w: Id) -> (i32, i32) {
        if w == self.id.get() {
            return (0, 0);
        }
        self.popups.try_borrow().ok().and_then(|all| all.iter().find(|p| p.id == w).map(|p| (p.at[0], p.at[1]))).unwrap_or((0, 0))
    }

    fn set_cursor(&self, w: Id, x: i32, y: i32) {
        let hit = if w == self.id.get() { self.hit(x, y) } else { Hit::Client };
        // of the font of cursors, by their published numbers
        let shape = match hit {
            Hit::Resize(-1, -1) => 134,
            Hit::Resize(1, -1) => 136,
            Hit::Resize(-1, 1) => 12,
            Hit::Resize(1, 1) => 14,
            Hit::Resize(-1, _) => 70,
            Hit::Resize(1, _) => 96,
            Hit::Resize(_, -1) => 138,
            Hit::Resize(_, 1) => 16,
            _ => match self.ui.try_borrow().map(|ui| ui.cursor()).unwrap_or_default() {
                Cursor::Hand => 60,
                Cursor::Text => 152,
                Cursor::SizeHorizontal => 108,
                Cursor::SizeVertical => 116,
                Cursor::SizeDown => 14,
                Cursor::SizeUp => 12,
                Cursor::Move => 52,
                _ => 68,
            },
        };
        if self.cursor.replace(shape) != shape || w != self.id.get() {
            SHARED.with(|s| {
                let mut all = s.cursors.borrow_mut();
                // SAFETY: cursors of the connection, made once.
                unsafe {
                    let at = all.iter().position(|c| c.0 == shape).unwrap_or_else(|| {
                        all.push((shape, XCreateFontCursor(self.desk.d, shape)));
                        all.len() - 1
                    });
                    XDefineCursor(self.desk.d, w, all[at].1);
                }
            });
        }
    }

    fn mods(state: u32) -> Mods {
        Mods { shift: state & 1 != 0, ctrl: state & 4 != 0, alt: state & 8 != 0, ..Mods::default() }
    }

    fn down(&self, e: &KeyEvent, button: Button) {
        let by = self.from(e.any.window);
        let (x, y) = (e.x + by.0, e.y + by.1);
        let (time, px, py, count) = self.press.get();
        let near = e.time.wrapping_sub(time) <= 400 && (x - px).abs() <= 4 && (y - py).abs() <= 4;
        let count = if near { count % 3 + 1 } else { 1 };
        self.press.set((e.time, x, y, count));
        if button == Button::Main && e.any.window == self.id.get() {
            let hit = self.hit(x, y);
            let way = match hit {
                Hit::Resize(-1, -1) => Some(0),
                Hit::Resize(0, -1) => Some(1),
                Hit::Resize(1, -1) => Some(2),
                Hit::Resize(1, 0) => Some(3),
                Hit::Resize(1, 1) => Some(4),
                Hit::Resize(0, 1) => Some(5),
                Hit::Resize(-1, 1) => Some(6),
                Hit::Resize(-1, 0) => Some(7),
                Hit::Caption => Some(8),
                _ if self.is_title(x, y) => Some(8),
                _ => None,
            };
            if let Some(way) = way {
                self.input(Ui::dismiss_light);
                if way == 8 && count == 2 {
                    self.maximize(!self.is_maximized());
                } else {
                    self.release();
                    // SAFETY: gives the pointer to the window manager.
                    unsafe { XUngrabPointer(self.desk.d, e.time) };
                    self.desk.tell(self.desk.root(), self.id.get() as WindowId, "_NET_WM_MOVERESIZE", [e.x_root.into(), e.y_root.into(), way, 1, 1]);
                }
                return;
            }
        }
        self.pressed.set(button == Button::Main);
        self.input(|ui| ui.pointer_down(x, y, count, button, Inner::mods(e.state)));
    }

    fn is_maximized(&self) -> bool {
        let max = self.desk.atom("_NET_WM_STATE_MAXIMIZED_VERT") as i64;
        self.desk.numbers(self.id.get() as WindowId, "_NET_WM_STATE").contains(&max)
    }

    fn key(&self, e: &mut KeyEvent) {
        let (mut text, mut sym, mut status) = ([0u8; 64], 0, 0);
        // SAFETY: writes a text of at most that many bytes, and numbers that are here.
        let n = unsafe {
            if self.context.get().is_null() {
                XLookupString(e, text.as_mut_ptr().cast(), 64, &mut sym, null_mut())
            } else {
                Xutf8LookupString(self.context.get(), e, text.as_mut_ptr().cast(), 64, &mut sym, &mut status)
            }
        };
        let m = Inner::mods(e.state);
        // what a letter is without its modifiers
        let plain = unsafe { XLookupKeysym(e, 0) };
        let key = match sym {
            0xFF08 => Some(Key::Backspace),
            0xFF09 | 0xFE20 => Some(Key::Tab),
            0xFF0D | 0xFF8D => Some(Key::Enter),
            0xFF1B => Some(Key::Escape),
            0x20 => Some(Key::Space),
            0xFF50 | 0xFF95 => Some(Key::Home),
            0xFF51 | 0xFF96 => Some(Key::Left),
            0xFF52 | 0xFF97 => Some(Key::Up),
            0xFF53 | 0xFF98 => Some(Key::Right),
            0xFF54 | 0xFF99 => Some(Key::Down),
            0xFF55 | 0xFF9A => Some(Key::PageUp),
            0xFF56 | 0xFF9B => Some(Key::PageDown),
            0xFF57 | 0xFF9C => Some(Key::End),
            0xFFFF | 0xFF9F => Some(Key::Delete),
            0xFFBE..=0xFFC9 => Some(Key::Function((sym - 0xFFBD) as u8)),
            _ if (m.ctrl || m.alt) && !(m.ctrl && m.alt) && (0x21..0x7F).contains(&plain) => Some(Key::Letter((plain as u8 as char).to_ascii_lowercase())),
            _ => None,
        };
        self.alt.set(matches!(sym, 0xFFE9 | 0xFFEA));
        if key == Some(Key::Function(10)) && self.menu_bar() {
            return;
        }
        if key == Some(Key::Function(4)) && m.alt && self.kind == Kind::Normal {
            return self.command(WindowFrame::CLOSE);
        }
        let focus = self.ui.try_borrow().ok().and_then(|ui| ui.focus());
        let used = key.is_some_and(|k| self.input(|ui| ui.key(k, m) && (k != Key::Space || ui.focus() != focus)).unwrap_or(false));
        if used || m.ctrl && !m.alt {
            return;
        }
        let typed = String::from_utf8_lossy(&text[..n.clamp(0, 64) as usize]).into_owned();
        for c in typed.chars().filter(|c| !c.is_control()) {
            self.input(|ui| ui.type_char(c));
        }
    }

    fn close(&self) {
        let ask = self.closing.borrow().clone();
        if ask.is_none_or(|f| f()) {
            self.gone(true);
        }
    }

    /// The window is no more.
    fn gone(&self, destroy: bool) {
        let id = self.id.replace(0);
        if id == 0 {
            return;
        }
        self.release();
        self.popups.take();
        self.wake.set(None);
        // SAFETY: ours, and nobody uses them any more.
        unsafe {
            let context = self.context.replace(null_mut());
            if !context.is_null() {
                XDestroyIC(context);
            }
            if destroy {
                XDestroyWindow(self.desk.d, id);
            }
            XFlush(self.desk.d);
        }
        SHARED.with(|s| {
            s.pacer.borrow_mut().gone(id);
            s.windows.borrow_mut().retain(|w| w.id.get() != 0);
        });
    }
}

fn notice(n: &Notice) {
    if let Some(f) = SHARED.with(|s| s.listener.borrow().clone()) {
        f(n);
    }
}

fn answer(desk: &Desk, r: &Request) {
    let targets = desk.atom("TARGETS") as Id;
    let texts = ["UTF8_STRING", "STRING", "TEXT", "text/plain;charset=utf-8", "text/plain"].map(|n| desk.atom(n) as Id);
    let to = if r.property == 0 { r.target } else { r.property };
    let text = SHARED.with(|s| s.copied.borrow().clone());
    let mut done = to;
    let name = desk.atom_name(to as u64);
    if r.target == targets {
        let all: Vec<i64> = texts.iter().chain([&targets]).map(|a| *a as i64).collect();
        desk.set_numbers(r.requestor as WindowId, &name, "ATOM", &all);
    } else if texts.contains(&r.target) {
        desk.set_text(r.requestor as WindowId, &name, &text);
    } else {
        done = 0;
    }
    let any = Any { kind: 31, serial: 0, sent: 1, display: desk.d, window: r.requestor };
    let mut e = XEvent { selection: Selected { any, selection: r.selection, target: r.target, property: done, time: r.time } };
    // SAFETY: an event that is here.
    unsafe { XSendEvent(desk.d, r.requestor, 0, 0, &mut e) };
    desk.flush();
}

/// Takes one event where it goes.
fn dispatch(desk: &'static Desk, e: &mut XEvent) {
    // SAFETY: the kind says which of them it is.
    unsafe {
        let (kind, id) = (e.kind, e.any.window);
        if XFilterEvent(e, 0) != 0 {
            return;
        }
        if matches!(kind, 2..=6) {
            desk.time.set(e.key.time);
        }
        if kind == 2 && id == desk.root() as Id {
            let at = SHARED.with(|s| s.keys.borrow().iter().position(|k| k.0 == e.key.code && k.1 == e.key.state & (1 | 4 | 8 | 64)));
            at.iter().for_each(|i| notice(&Notice::Key(*i)));
            return;
        }
        match kind {
            28 => {
                notice(&Notice::Property(id as WindowId, e.property.atom as u64));
                if e.property.atom == desk.atom("_NET_WM_STATE") as Id
                    && let Some(w) = find(id)
                {
                    let on = w.is_maximized();
                    w.input(|ui| {
                        if let Some(f) = w.frame.and_then(|f| ui.get_mut::<WindowFrame>(f)).filter(|f| f.is_maximized() != on) {
                            f.set_maximized(on);
                        }
                    });
                }
            }
            17 => {
                notice(&Notice::Gone(e.configure.window as WindowId));
                if let Some(w) = find(e.configure.window).filter(|w| w.id.get() == e.configure.window) {
                    w.gone(false);
                }
            }
            29 => notice(&Notice::Lost(e.selection.selection as u64)),
            30 => answer(desk, &e.request),
            _ => {}
        }
        let Some(window) = find(id) else {
            match kind {
                22 => notice(&Notice::Moved(e.configure.window as WindowId)),
                33 => notice(&Notice::Message(id as WindowId, e.message.atom as u64, e.message.data.map(|d| d as i64))),
                _ => {}
            }
            return;
        };
        let w = &*window;
        let mine = id == w.id.get();
        match kind {
            2 => w.key(&mut e.key),
            3 => {
                let mut key = e.key;
                if matches!(XLookupKeysym(&mut key, 0), 0xFFE9 | 0xFFEA) && w.alt.replace(false) {
                    w.menu_bar();
                }
            }
            4 => {
                w.alt.set(false);
                match e.key.code {
                    1 => w.down(&e.key, Button::Main),
                    3 => w.down(&e.key, Button::Secondary),
                    b @ (4 | 5) => {
                        let by = w.from(id);
                        let (x, y) = (e.key.x + by.0, e.key.y + by.1);
                        w.input(|ui| {
                            let lines = ui.env.px(60);
                            ui.wheel(x, y, if b == 4 { -lines } else { lines })
                        });
                    }
                    _ => {}
                }
            }
            5 if e.key.code == 1 => {
                w.pressed.set(false);
                let by = w.from(id);
                let (x, y) = (e.key.x + by.0, e.key.y + by.1);
                w.input(|ui| ui.pointer_up(x, y));
            }
            6 => {
                // only the last of those that wait
                while XCheckTypedWindowEvent(desk.d, id, 6, e) != 0 {}
                let by = w.from(id);
                let (x, y) = (e.key.x + by.0, e.key.y + by.1);
                w.input(|ui| ui.pointer_move(x, y));
                w.set_cursor(id, e.key.x, e.key.y);
            }
            8 if !w.pressed.get() && e.crossing.mode == 0 => _ = w.input(|ui| ui.pointer_leave()),
            // a grab is not the focus going away
            9 | 10 if mine && !matches!(e.focus.mode, 1 | 2) && matches!(w.kind, Kind::Normal | Kind::Desktop) => {
                let on = kind == 9;
                if on && !w.context.get().is_null() {
                    XSetICFocus(w.context.get());
                }
                w.input(|ui| {
                    ui.activate(on);
                    if !on {
                        ui.dismiss_light();
                    }
                });
            }
            12 => {
                let x = e.expose;
                w.expose(id, [x.x, x.y, x.x + x.width, x.y + x.height]);
            }
            22 if mine => {
                // only the last of those that wait
                while XCheckTypedWindowEvent(desk.d, id, 22, e) != 0 {}
                let c = e.configure;
                if let Some(r) = desk.place(id as WindowId) {
                    let moved = w.at.replace((r[0], r[1])) != (r[0], r[1]);
                    if w.size.get() != (c.width, c.height) {
                        w.resized(c.width, c.height);
                        w.tell_blur();
                    } else if moved && w.behind.borrow().is_some() && !w.clear {
                        // what shows through it is another part of the screen
                        w.input(|ui| ui.fonts_changed());
                    }
                }
                notice(&Notice::Moved(id as WindowId));
            }
            33 => {
                let m = e.message;
                if m.atom == desk.atom("WM_PROTOCOLS") as Id && m.data[0] as u64 == desk.atom("WM_DELETE_WINDOW") {
                    w.close();
                } else {
                    notice(&Notice::Message(id as WindowId, m.atom as u64, m.data.map(|d| d as i64)));
                }
            }
            _ => {}
        }
    }
}

impl Inner {
    fn expose(&self, id: Id, r: Rect) {
        let Ok(mut ui) = self.ui.try_borrow_mut() else { return };
        if id == self.id.get() {
            self.paint(&mut ui, &[r]);
        } else {
            self.expose_popup(&mut ui, id, r);
        }
        drop(ui);
        self.desk.flush();
    }
}

/// Keeps the events going until the last window closes.
pub fn run() {
    run_every(u32::MAX, &[], || {});
}

/// The same, and calls `f` each so many milliseconds, and when there is something to read in one of `files` (a connection of the program with something else),
/// with nothing of ours in use.
pub fn run_every(ms: u32, files: &[i32], mut f: impl FnMut()) {
    let Some(desk) = desk() else { return };
    let mut last = now();
    while SHARED.with(|s| !s.windows.borrow().is_empty()) {
        if pump_one(desk) {
            wake(now());
            if now().wrapping_sub(last) < ms {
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
        if left == 0 {
            continue;
        }
        desk.flush();
        // SAFETY: the connection is open.
        let own = unsafe { XConnectionNumber(desk.d) };
        let mut all: Vec<Poll> = std::iter::once(own).chain(files.iter().copied()).map(|fd| Poll { fd, events: 1, got: 0 }).collect();
        // SAFETY: as many as told.
        unsafe { poll(all.as_mut_ptr(), all.len() as c_ulong, left.min(i32::MAX as u32) as c_int) };
        if all[1..].iter().any(|p| p.got != 0) {
            f();
        }
    }
}

/// Handles one event, if there is one.
fn pump_one(desk: &'static Desk) -> bool {
    let mut e = XEvent::default();
    if let Some(mut e) = SHARED.with(|s| s.later.borrow_mut().pop_front()) {
        dispatch(desk, &mut e);
        return true;
    }
    // SAFETY: writes an event that is here.
    unsafe {
        if XPending(desk.d) == 0 {
            return false;
        }
        XNextEvent(desk.d, &mut e);
    }
    dispatch(desk, &mut e);
    true
}

/// Handles what is waiting and comes back: for a test, and for a program with a loop of its own.
pub fn pump() {
    if let Some(desk) = desk() {
        // SAFETY: waits for what was asked.
        unsafe { XSync(desk.d, 0) };
        while pump_one(desk) {}
        wake(now());
    }
}

/// Does what is due in every window, and answers how long until the next.
fn wake(now: u32) -> u32 {
    let left = |w: &Inner| w.wake.get().map(|(at, _)| at.wrapping_sub(now).cast_signed().max(0).cast_unsigned());
    let due = SHARED.with(|s| s.windows.borrow().iter().find(|w| left(w) == Some(0)).cloned());
    if let Some(window) = due {
        window.timer();
        return 0;
    }
    SHARED.with(|s| s.windows.borrow().iter().filter_map(|w| left(w)).min().unwrap_or(u32::MAX))
}

fn common(a: Rect, b: Rect) -> Option<Rect> {
    Some(intersect(a, b)).filter(|r| !is_empty(*r))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_corner_is_round_and_its_line_goes_around_it() {
        let size = (40, 30);
        let mut pixels = vec![Argb(0xFFFF_FFFF); 40 * 30];
        finish(&mut pixels, [0, 0, 40, 30], size, Corners::all(8), Some((0, 64)));
        let at = |x: i32, y: i32| pixels[(y * 40 + x) as usize].0;
        assert_eq!((at(0, 0), at(39, 29), at(20, 0), at(0, 15), at(20, 15)), (0, 0, 0x4000_0000, 0x4000_0000, 0xFFFF_FFFF));
        // no colour is more than its opacity
        assert!(pixels.iter().all(|p| (0..3).all(|k| p.0 >> (8 * k) & 0xFF <= p.0 >> 24)));
        // and a part of it is the same pixels
        let mut part = vec![Argb(0xFFFF_FFFF); 10 * 12];
        finish(&mut part, [30, 0, 40, 12], size, Corners::all(8), Some((0, 64)));
        for y in 0..12 {
            assert_eq!(part[y * 10..][..10], pixels[y * 40 + 30..][..10]);
        }
    }

    #[test]
    fn a_hard_shape_has_all_the_rows() {
        let c = Corners { tl: 8, tr: 8, bl: 0, br: 0 };
        let all = hard_shape((40, 30), c);
        assert_eq!(all.iter().map(|r| r[3] - r[1]).sum::<i32>(), 30);
        assert!(all[0][0] > 2 && all[7][0] == 0 && all.iter().all(|r| r[0] < r[2]));
    }
}
