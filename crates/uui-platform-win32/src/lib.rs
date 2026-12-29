// SPDX-License-Identifier: MPL-2.0

//! A `universal-ui` tree in a window of Windows that somebody else owns.
//!
//! A [`Surface`] attaches to the handle of a window. The procedure of that
//! window gives every message to [`Surface::message`] first, and the messages
//! that it does not answer go on as they would without it. So a program with a
//! frame of ours and a control inside a form of another toolkit use the same
//! code: input, painting, keyboard, caret, clipboard, scale and accessibility.
//!
//! **Nothing is called in the middle of a change.** What the components did is
//! told by [`Options::told`] after the input was handled, with nothing borrowed:
//! it may change the tree, run a message loop of its own or destroy the window.
//!
//! **Thread.** Everything happens in the thread of the window.
//!
//! **Panics.** Those of a component are caught here where the program unwinds:
//! the surface is then broken ([`Surface::is_broken`]) and answers nothing more.

#![cfg(windows)]
#![warn(missing_docs)]

mod colors;
mod pace;
mod popup;
mod slide;
mod win;

use std::cell::{Cell, OnceCell, RefCell};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::ptr::null;
use std::rc::{Rc, Weak};

use uui_access_win32::{Bridge, Host, WindowAction};
use uui_core::{AccessAction, AccessNode, AccessText, Ask, Button, ColorRole, Cursor, Direction, Key, Mods, NodeId, Offset, Rect, Rgb, Role, Scale, Slide, Target, Ui};
use uui_render_soft::{Bands, Pixels};

pub use uui_access_win32::Mode;

use win::*;

const WM_DESTROY: u32 = 0x02;
const WM_SIZE: u32 = 0x05;
const WM_SETFOCUS: u32 = 0x07;
const WM_KILLFOCUS: u32 = 0x08;
const WM_PAINT: u32 = 0x0F;
const WM_ERASEBKGND: u32 = 0x14;
const WM_SETTINGCHANGE: u32 = 0x1A;
const WM_SETCURSOR: u32 = 0x20;
const WM_GETOBJECT: u32 = 0x3D;
const WM_STYLECHANGED: u32 = 0x7D;
const WM_KEYDOWN: u32 = 0x100;
const WM_CHAR: u32 = 0x102;
const WM_SYSKEYDOWN: u32 = 0x104;
const WM_SYSKEYUP: u32 = 0x105;
const WM_SYSCHAR: u32 = 0x106;
const WM_IME_STARTCOMPOSITION: u32 = 0x10D;
const WM_TIMER: u32 = 0x113;
const WM_MOUSEMOVE: u32 = 0x200;
const WM_LBUTTONDOWN: u32 = 0x201;
const WM_LBUTTONUP: u32 = 0x202;
const WM_LBUTTONDBLCLK: u32 = 0x203;
const WM_RBUTTONDOWN: u32 = 0x204;
const WM_RBUTTONDBLCLK: u32 = 0x206;
const WM_MOUSEWHEEL: u32 = 0x20A;
const WM_QUERYNEWPALETTE: u32 = 0x30F;
const WM_PALETTECHANGED: u32 = 0x311;
const WM_PRINTCLIENT: u32 = 0x318;
const WM_CAPTURECHANGED: u32 = 0x215;
const WM_MOUSELEAVE: u32 = 0x2A3;
const WM_DPICHANGED: u32 = 0x2E0;
const WM_DPICHANGED_AFTERPARENT: u32 = 0x2E3;

/// Our timer: a number that the owner of the window would not use.
const TIMER: usize = 0x5555_0001;
/// How far from a window that is on no monitor its popups may go.
const AROUND: i32 = 2000;

/// What is in the window.
pub trait Content: std::any::Any {
    /// The tree.
    fn ui(&mut self) -> &mut Ui;

    /// After every input: the place to read [`Ui::poll`] and to keep what came.
    fn pump(&mut self) {}

    /// The client area has another size, in display pixels.
    fn resize(&mut self, width: i32, height: i32) {
        self.ui().resize(width, height);
    }

    /// The display has another scale.
    fn rescale(&mut self, scale: Scale) {
        self.ui().set_scale(scale);
    }

    /// The colour behind the tree.
    fn background(&mut self) -> Rgb {
        self.ui().env.style.color(ColorRole::Window)
    }
}

/// How a surface behaves.
#[derive(Clone, Default)]
pub struct Options {
    /// A control inside a window of another toolkit. What opens from it is in
    /// windows of its own, nothing has the focus while the window has not, and
    /// Alt is not ours. Without it, the window is all ours.
    pub child: bool,
    /// Which accessibility interface answers.
    pub access: Mode,
    /// For a test with a window that is never active: the keys somebody holds
    /// meanwhile do not count, and losing the keyboard is not noticed.
    pub quiet: bool,
    /// The scale; `None` follows the display.
    pub scale: Option<Scale>,
    /// The side the window starts from. `Auto` keeps what the tree says, and a tree that says nothing goes from right to
    /// left when the window has `WS_EX_LAYOUTRTL`, now or later. That bit is taken from the window, because the
    /// system would turn over what is turned over already; a program that wants to go back sets this in the tree
    /// ([`Ui::set_direction`]).
    ///
    /// A frame of the system turns over by the same bit, so a window that has one would get its title bar back from left to
    /// right: give a child of it to [`Surface::attach`], and the window keeps the bit and its frame.
    pub direction: Direction,
    /// Called after the input was handled, when [`Content::pump`] may have kept
    /// something.
    pub told: Option<Rc<dyn Fn()>>,
}

/// The tree attached to a window. Clones are the same surface.
#[derive(Clone)]
pub struct Surface(Rc<Window>);

struct Window {
    me: Weak<Window>,
    handle: Handle,
    options: Options,
    content: RefCell<Box<dyn Content>>,
    bridge: OnceCell<Bridge>,
    /// The window has the keyboard, or acts as if it had.
    focused: Cell<bool>,
    /// A client has asked for the accessibility once.
    asked: Cell<bool>,
    /// Time, place and count of the last press.
    press: Cell<(u32, i32, i32, u8)>,
    /// The main button went down here and is not up yet.
    pressed: Cell<bool>,
    /// First half of a character outside the basic plane.
    high: Cell<Option<u16>>,
    /// The key just pressed was used: its character is not typed.
    used: Cell<bool>,
    /// Alt went down alone.
    alt: Cell<bool>,
    /// What had the focus before the menu bar, or before the keyboard left.
    before: Cell<Option<NodeId>>,
    caret: Cell<Option<Rect>>,
    /// The input is a move of the pointer with no button held, which leaves the caret where it is unless something is
    /// painted for it.
    hovers: Cell<bool>,
    /// Something was painted or moved since the caret was looked for.
    drawn: Cell<bool>,
    popups: RefCell<Vec<popup::Popup>>,
    /// The window of one that closed, hidden, for the next one.
    spare: Cell<Option<popup::Popup>>,
    /// What moves and what is painted, whose memory is used again at each frame.
    changed: RefCell<(Vec<Slide>, Vec<Rect>)>,
    /// Something is open that a press elsewhere closes.
    watching: Cell<bool>,
    /// Something that closed is still seen.
    going: Cell<bool>,
    /// When the system was last asked whether things move.
    motion: Cell<u32>,
    /// The message to follow a change is on its way.
    later: Cell<bool>,
    settle_message: u32,
    /// Tells the window that the display goes to its next frame.
    frame_message: u32,
    /// How the timer was last set.
    timer: Cell<Option<u32>>,
    closed: Cell<bool>,
    broken: Cell<bool>,
    /// Calls of [`Window::guarded`] that are running, one inside the other.
    inside: Cell<u32>,
}

/// Strips of 256 KB: a copy to the window costs more than its pixels, so fewer of them make a whole form a third
/// faster to paint (`docs/native-comparison.md`).
const fn strips() -> Bands {
    Bands::with(Bands::<u32>::ROWS, 256 * 1024)
}

thread_local! {
    /// The strip where every window of the thread is painted.
    static BANDS: RefCell<Bands> = const { RefCell::new(strips()) };
}

fn point(l: isize) -> (i32, i32) {
    (i32::from(l as i16), i32::from((l >> 16) as i16))
}

/// Dots per inch of the screen where a window is; of the main one for 0.
pub fn dpi(hwnd: isize) -> u32 {
    dpi_of(hwnd)
}

/// Draws in the real pixels of every display, where the system can. For a
/// program that is all ours, before its first window.
pub fn aware_of_dpi() {
    be_aware();
}

/// False when the user asked for less motion.
pub fn motion_wanted() -> bool {
    motion()
}

/// The language of the system is read from right to left. For a program that is translated and wants to follow it: a
/// surface only goes by what its window and its tree say.
pub fn system_right_to_left() -> bool {
    reads_right_to_left()
}

/// Paints parts of an area of `size` strip by strip.
fn paint_bands(size: (i32, i32), parts: &[Rect], back: Rgb, draw: impl FnMut(&mut dyn Target), mut put: impl FnMut(Rect, &[u32])) {
    // rows of a strip are one after the other, as SetDIBitsToDevice reads them
    let put = |r: Rect, pixels: &[u32], stride: usize| {
        debug_assert_eq!(stride, (r[2] - r[0]) as usize);
        put(r, pixels);
    };
    BANDS.with(|bands| match bands.try_borrow_mut() {
        Ok(mut bands) => bands.paint(size, parts, back, draw, put),
        // a client that asks for a paint in the middle of another
        Err(_) => strips().paint(size, parts, back, draw, put),
    });
}

/// Copies pixels to a place of a DC. Only whole rows from the first: systems
/// count the first row of an image from the top in different ways.
fn blit(dc: Handle, r: Rect, pixels: &[u32]) {
    let (w, h) = (r[2] - r[0], r[3] - r[1]);
    if pixels.len() < (w * h) as usize {
        return;
    }
    // SAFETY: the rows given are inside `pixels`.
    unsafe { SetDIBitsToDevice(dc, r[0], r[1], w as u32, h as u32, 0, 0, 0, h as u32, pixels.as_ptr(), &BitmapInfo::new(w, h), 0) };
}

/// Where the caret of a field is.
fn caret_of(ui: &mut Ui) -> Option<Rect> {
    let id = ui.focus()?;
    let text = ui.access_text(id)?;
    let last = text.lines.len().checked_sub(1)?;
    let line = text.lines.iter().enumerate().find(|(i, l)| text.caret >= l.start && (text.caret < l.end || *i == last))?.1;
    Some([text.x, line.rect[1], text.x + 1, line.rect[3]])
}

/// A node removed has no place.
fn is_gone(ui: &Ui, id: NodeId) -> bool {
    ui.rect(id) == [0; 4]
}

impl Surface {
    /// Attaches a tree to a window of this thread, which has to give its
    /// messages to [`Surface::message`] from here on. The size and the scale are
    /// taken from the window.
    pub fn attach(hwnd: isize, content: Box<dyn Content>, options: Options) -> Surface {
        let name = wide("UniversalUiSettle");
        let window = Rc::new_cyclic(|me| Window {
            me: me.clone(),
            handle: hwnd,
            options,
            content: RefCell::new(content),
            bridge: OnceCell::new(),
            focused: Cell::new(false),
            asked: Cell::new(false),
            press: Cell::default(),
            pressed: Cell::default(),
            high: Cell::default(),
            used: Cell::default(),
            alt: Cell::default(),
            before: Cell::default(),
            caret: Cell::default(),
            hovers: Cell::default(),
            drawn: Cell::default(),
            popups: RefCell::default(),
            spare: Cell::default(),
            changed: RefCell::default(),
            watching: Cell::default(),
            going: Cell::default(),
            motion: Cell::new(now()),
            later: Cell::default(),
            // SAFETY: a name that ends in zero.
            settle_message: unsafe { RegisterWindowMessageW(name.as_ptr()) },
            // SAFETY: the same.
            frame_message: unsafe { RegisterWindowMessageW(wide("UniversalUiFrame").as_ptr()) },
            timer: Cell::default(),
            closed: Cell::default(),
            broken: Cell::default(),
            inside: Cell::default(),
        });
        _ = window.bridge.set(Bridge::new(hwnd, window.clone(), window.options.access));
        window.guarded(|w| {
            let content = &mut *w.content.borrow_mut();
            let ui = content.ui();
            ui.set_system_motion(motion());
            if w.options.direction != Direction::Auto {
                ui.set_direction(w.options.direction);
            }
            ui.set_host_direction(take_mirroring(hwnd));
            ui.tick(now());
            content.rescale(w.scale());
            let (width, height) = w.size();
            if width > 0 && height > 0 {
                content.resize(width, height);
            }
        });
        // SAFETY: our window.
        unsafe { InvalidateRect(hwnd, null(), 0) };
        Surface(window)
    }

    /// The window.
    pub fn handle(&self) -> isize {
        self.0.handle
    }

    /// Answers a message of the window; `None` leaves it to the one who owns it.
    pub fn message(&self, hwnd: isize, message: u32, w: usize, l: isize) -> Option<isize> {
        self.0.guarded(|x| x.message(hwnd, message, w, l)).flatten()
    }

    /// Changes the tree as an input would: the screen and [`Options::told`]
    /// follow before it returns. `None` when the tree is in use or gone.
    pub fn input<R>(&self, f: impl FnOnce(&mut dyn Content) -> R) -> Option<R> {
        self.0.guarded(|x| x.input(f)).flatten()
    }

    /// Changes the tree; the screen follows by a message, so that many changes
    /// are painted once.
    pub fn change<R>(&self, f: impl FnOnce(&mut dyn Content) -> R) -> Option<R> {
        self.0.guarded(|x| x.change(f)).flatten()
    }

    /// Reads the tree, and nothing follows.
    pub fn read<R>(&self, f: impl FnOnce(&mut dyn Content) -> R) -> Option<R> {
        self.0.guarded(|x| x.content.try_borrow_mut().ok().map(|mut c| f(&mut **c))).flatten()
    }

    /// The keyboard comes by Tab: the focus goes to the first component, or to
    /// the last one.
    pub fn enter(&self, back: bool) {
        self.input(|c| {
            c.ui().focus_on(None);
            c.ui().tab(back)
        });
    }

    /// Tab inside the window; false when it goes out of it.
    pub fn tab(&self, back: bool) -> bool {
        self.input(|c| c.ui().tab(back)).unwrap_or(false)
    }

    /// Something is open that Escape would close.
    pub fn is_open(&self) -> bool {
        self.0.watching.get() || self.read(|c| c.ui().popups().iter().any(|p| p.light)).unwrap_or(false)
    }

    /// Posts a message to the window, which the surface answers.
    pub fn wake(&self) {
        self.0.settle_later();
    }

    /// The handles of the popups on the screen.
    pub fn popups(&self) -> Vec<isize> {
        self.0.popups.try_borrow().map(|all| all.iter().map(|p| p.hwnd).collect()).unwrap_or_default()
    }

    /// The window around became the active one or not, for the themes that show
    /// it.
    pub fn activate(&self, on: bool) {
        self.change(|c| {
            if c.ui().env.active != on {
                c.ui().activate(on);
            }
        });
    }

    /// Acts as the window with the keyboard, for a test in which it never is.
    pub fn pretend_focus(&self) {
        self.0.guarded(|x| x.keyboard(true));
    }

    /// The colour of a pixel, as it would be painted now.
    pub fn pixel(&self, x: i32, y: i32) -> Option<Rgb> {
        self.read(|c| {
            let mut one = [c.background()];
            c.ui().paint_window(&mut Offset { target: &mut Pixels::new(&mut one, 1, 1), x, y });
            one[0]
        })
    }

    /// A component panicked: nothing works here any more.
    pub fn is_broken(&self) -> bool {
        self.0.broken.get()
    }

    /// The window was destroyed, or [`Surface::detach`] called: nothing works here
    /// any more.
    pub fn is_closed(&self) -> bool {
        self.0.closed.get()
    }

    /// Ends the surface before its window, or with it (`WM_DESTROY` does the
    /// same).
    pub fn detach(&self) {
        self.0.close();
    }
}

impl Window {
    /// Runs something of ours. A panic, where the program unwinds, does not go
    /// out to who called.
    fn guarded<R>(self: &Rc<Window>, f: impl FnOnce(&Rc<Window>) -> R) -> Option<R> {
        if self.broken.get() || self.closed.get() {
            return None;
        }
        self.inside.set(self.inside.get() + 1);
        // nothing half changed is used again: it is broken from here on
        let result = catch_unwind(AssertUnwindSafe(|| f(self))).inspect_err(|_| self.broken.set(true)).ok();
        self.inside.set(self.inside.get() - 1);
        if self.broken.get() && self.inside.get() == 0 {
            // what is on the screen would stay there; nothing is in use here
            _ = catch_unwind(AssertUnwindSafe(|| self.close()));
        }
        result
    }

    fn size(&self) -> (i32, i32) {
        let mut r = [0; 4];
        // SAFETY: writes one rectangle.
        unsafe { GetClientRect(self.handle, &mut r) };
        (r[2], r[3])
    }

    fn scale(&self) -> Scale {
        self.options.scale.unwrap_or_else(|| Scale::ratio(dpi_of(self.handle), 96))
    }

    fn close(&self) {
        if self.closed.replace(true) {
            return;
        }
        popup::close(self);
        pace::gone(self.handle);
        if let Some(bridge) = self.bridge.get() {
            bridge.close();
        }
        // SAFETY: what this thread's window has of ours.
        unsafe {
            KillTimer(self.handle, TIMER);
            if self.caret.take().is_some() {
                DestroyCaret();
            }
            if self.pressed.take() && GetCapture() == self.handle {
                ReleaseCapture();
            }
        }
    }

    /// Before an input: the time, and where the popups can go.
    fn prepare(&self, content: &mut dyn Content) {
        let room = self.options.child.then(|| {
            let mut p = [0, 0];
            // SAFETY: writes one point.
            unsafe { ClientToScreen(self.handle, &mut p) };
            let (w, h) = self.size();
            work_area(self.handle).map_or([-AROUND, -AROUND, w + AROUND, h + AROUND], |r| [r[0] - p[0], r[1] - p[1], r[2] - p[0], r[3] - p[1]])
        });
        let ui = content.ui();
        ui.set_layer_room(room);
        let clock = now();
        // only a window with a frame is told that a setting changed, so a control asks, now
        // and then: nothing moves in it without coming here first
        if self.options.child && clock.wrapping_sub(self.motion.get()) >= 1000 {
            self.motion.set(clock);
            ui.set_system_motion(motion());
        }
        ui.tick(clock);
        ui.hurry(pace::is_slow());
    }

    /// Gives an input to the tree; the screen, the clients and the owner follow.
    fn input<R>(self: &Rc<Window>, f: impl FnOnce(&mut dyn Content) -> R) -> Option<R> {
        let result = self.give(f)?;
        self.tell();
        Some(result)
    }

    /// The same, and the owner is not told yet.
    fn give<R>(self: &Rc<Window>, f: impl FnOnce(&mut dyn Content) -> R) -> Option<R> {
        let result = {
            let mut content = self.content.try_borrow_mut().ok()?;
            self.prepare(&mut **content);
            let result = f(&mut **content);
            content.pump();
            result
        };
        self.settle();
        Some(result)
    }

    fn change<R>(&self, f: impl FnOnce(&mut dyn Content) -> R) -> Option<R> {
        let mut content = self.content.try_borrow_mut().ok()?;
        self.prepare(&mut **content);
        let result = f(&mut **content);
        content.pump();
        self.settle_later();
        Some(result)
    }

    fn settle_later(&self) {
        // SAFETY: a message to our window.
        if !self.later.replace(true) && unsafe { PostMessageW(self.handle, self.settle_message, 0, 0) } == 0 {
            self.later.set(false);
        }
    }

    fn mods(&self) -> Mods {
        // in a test, the keys that somebody holds meanwhile are not for this window
        // SAFETY: only asks.
        let down = |k: i32| !self.options.quiet && unsafe { GetKeyState(k) } < 0;
        Mods { shift: down(0x10), ctrl: down(0x11), alt: down(0x12), meta: down(0x5B) || down(0x5C) }
    }

    /// Tells the owner, with the tree free for it to use. The last thing of all: it
    /// may destroy the window.
    fn tell(&self) {
        if let Some(told) = &self.options.told {
            told();
        }
    }

    /// Clipboard, pixels, popups, caret and timer after a change, then the
    /// clients, with the tree free for them to use.
    fn settle(self: &Rc<Window>) {
        self.later.set(false);
        let (copied, wants) = match self.content.try_borrow_mut() {
            Ok(mut c) => (c.ui().take_copied(), c.ui().wants_paste()),
            // whoever has it settles after
            Err(_) => return,
        };
        if let Some(text) = copied {
            copy(self.handle, &text);
        }
        if wants {
            let text = pasted(self.handle);
            if let Ok(mut c) = self.content.try_borrow_mut() {
                c.ui().paste(&text);
                c.pump();
            }
        }
        self.show();
        self.place_caret();
        self.wait();
        if let Some(bridge) = self.bridge.get() {
            bridge.update();
        }
    }

    /// Moves what scrolled and paints what changed.
    fn show(&self) {
        let (Ok(mut content), Ok(mut changed)) = (self.content.try_borrow_mut(), self.changed.try_borrow_mut()) else { return };
        let (content, (slides, damage)) = (&mut **content, &mut *changed);
        // our pixels have 32 bits, and what the system makes of a colour does not depend on its place
        content.ui().take_slides(1, slides, damage);
        let told = damage.len();
        if !damage.is_empty() || !slides.is_empty() {
            self.drawn.set(true);
            // SAFETY: the DC of our window, given back.
            unsafe {
                let dc = GetDC(self.handle);
                for s in slides.iter().filter(|s| s.root.is_none()) {
                    slide::slide(self.handle, dc, s, (0, 0), damage);
                }
                self.paint(content, dc, damage);
                ReleaseDC(self.handle, dc);
            }
        }
        // what this window could not move is nothing to the popups
        damage.truncate(told);
        popup::follow(self, content, slides, damage);
    }

    /// Answers `WM_PAINT`.
    fn expose(&self) {
        // the system lets nothing be painted out of what it asks for: what
        // changed meanwhile is asked for with it
        let damage = self.content.try_borrow_mut().map(|mut c| c.ui().take_damage()).unwrap_or_default();
        self.drawn.set(self.drawn.get() || !damage.is_empty());
        for r in &damage {
            // SAFETY: our window.
            unsafe { InvalidateRect(self.handle, r, 0) };
        }
        let (mut paint, mut recolored) = (PaintStruct::default(), false);
        // SAFETY: the pair of calls around the painting of our window.
        unsafe {
            let dc = BeginPaint(self.handle, &mut paint);
            if let Ok(mut content) = self.content.try_borrow_mut() {
                // a window inside another is not told when the display changes, and the app may have changed the theme
                recolored = content.ui().set_screen(colors::colors_of(dc));
                self.paint(&mut **content, dc, &[paint.rect]);
                popup::follow(self, &mut **content, &[], &damage);
            }
            EndPaint(self.handle, &paint);
            if recolored {
                InvalidateRect(self.handle, null(), 0);
            }
        }
        // the first picture comes this way, with no input before it
        self.wait();
    }

    /// Paints parts of the window on a DC.
    fn paint(&self, content: &mut dyn Content, dc: Handle, parts: &[Rect]) {
        let (size, back) = (self.size(), content.background());
        if size.0 > 0 && size.1 > 0 {
            let _palette = colors::Palette::select(dc, content.ui().env.style.palette());
            paint_bands(size, parts, back, |t| content.ui().paint_window(t), |r, pixels| blit(dc, r, pixels));
        }
    }

    /// The caret of the system, never shown: a magnifier and an old screen
    /// reader follow it. To look for it measures all the text of the field, which is too much for every move of the
    /// pointer.
    fn place_caret(&self) {
        if self.hovers.get() && !self.drawn.get() {
            return;
        }
        self.drawn.set(false);
        let caret = match self.content.try_borrow_mut() {
            Ok(mut c) if self.focused.get() => caret_of(c.ui()),
            _ => None,
        };
        let before = self.caret.replace(caret);
        if caret == before {
            return;
        }
        // SAFETY: the caret is of this thread's window.
        unsafe {
            match caret {
                Some(r) => {
                    if before.is_none_or(|b| b[3] - b[1] != r[3] - r[1]) {
                        CreateCaret(self.handle, 0, 1, r[3] - r[1]);
                    }
                    SetCaretPos(r[0], r[1]);
                }
                None => _ = DestroyCaret(),
            }
        }
    }

    /// Wakes up for the next thing that happens by itself.
    fn wait(&self) {
        let Ok(mut content) = self.content.try_borrow_mut() else { return };
        let ui = content.ui();
        let next = ui.next_wake().map(|t| t.wrapping_sub(now()).cast_signed().max(1).cast_unsigned());
        let moves = ui.needs_paint();
        // SAFETY: only asks.
        let hidden = moves && unsafe { IsWindowVisible(self.handle) == 0 || IsIconic(root_of(self.handle)) != 0 };
        if hidden {
            // nobody sees it go: when the window shows, it is there
            ui.settle();
        }
        let next = match pace::wait(self, moves, hidden) {
            Ask::Sleep => next,
            // the timer stays behind the frames, for when they do not come. It goes on
            // by itself: set again after each paint, it would count from the end of it
            Ask::Picture { late: ms } | Ask::Timer { ms } if self.timer.get() == Some(ms) => return,
            Ask::Picture { late: ms } | Ask::Timer { ms } => Some(ms),
        };
        self.timer.set(next);
        // SAFETY: a timer of our window.
        unsafe {
            match next {
                Some(ms) => _ = SetTimer(self.handle, TIMER, ms, null()),
                None => _ = KillTimer(self.handle, TIMER),
            }
        }
    }

    /// To the menu bar and back, as Alt and F10 do. False without one.
    fn menu_bar(self: &Rc<Window>) -> bool {
        if self.options.child {
            return false;
        }
        let bar = self.content.try_borrow_mut().ok().and_then(|mut c| c.ui().access().iter().find(|n| n.access.role == Role::MenuBar).map(|n| n.id));
        let Some(bar) = bar else { return false };
        self.input(|c| {
            let ui = c.ui();
            ui.dismiss_light();
            let before = self.before.take();
            if ui.focus() != Some(bar) {
                self.before.set(ui.focus());
                ui.access_do(bar, None, AccessAction::Focus);
            } else if let Some(id) = before.filter(|id| !is_gone(ui, *id)) {
                // it stays when Tab brought it there
                ui.focus_on(Some(id));
            }
        });
        true
    }

    /// A key; true when a component used it.
    fn key(self: &Rc<Window>, vk: usize) -> bool {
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
        self.input(|c| {
            let ui = c.ui();
            let focus = ui.focus();
            let used = ui.key(key, m);
            // a space is also typed, where the key left the focus
            let types = matches!(key, Key::Letter(_)) || (key == Key::Space && ui.focus() != focus);
            self.used.set(used && types);
            used
        })
        .unwrap_or(false)
    }

    fn char(self: &Rc<Window>, unit: u16) {
        if self.used.replace(false) {
            return;
        }
        let c = match (self.high.take(), unit) {
            (_, 0xD800..=0xDBFF) => {
                self.high.set(Some(unit));
                return;
            }
            (Some(high), _) => char::decode_utf16([high, unit]).next().and_then(Result::ok),
            (None, _) => char::from_u32(unit.into()),
        };
        if let Some(c) = c.filter(|c| !c.is_control()) {
            self.input(|x| x.ui().type_char(c));
        }
    }

    /// A message of the mouse in this window or in one of its popups, at a point
    /// of the client area; false for one that means nothing here.
    fn mouse(self: &Rc<Window>, hwnd: Handle, message: u32, x: i32, y: i32) -> bool {
        match message {
            WM_MOUSEMOVE => {
                track_leave(hwnd);
                self.hovers.set(!self.pressed.get());
                self.input(|c| c.ui().pointer_move(x, y));
                self.hovers.set(false);
            }
            WM_LBUTTONUP => {
                // the capture goes first: what the press does may run a loop of
                // its own, such as a dialog
                if self.pressed.replace(false) {
                    // SAFETY: gives back what the press took.
                    unsafe { ReleaseCapture() };
                }
                self.input(|c| c.ui().pointer_up(x, y));
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONDBLCLK => {
                let (time, px, py, count) = self.press.get();
                // SAFETY: only asks.
                let near = now().wrapping_sub(time) <= unsafe { GetDoubleClickTime() } && (x - px).abs() <= 4 && (y - py).abs() <= 4;
                let count = if near { count % 3 + 1 } else { 1 };
                self.press.set((now(), x, y, count));
                let button = if message == WM_RBUTTONDOWN || message == WM_RBUTTONDBLCLK { Button::Secondary } else { Button::Main };
                if button == Button::Main {
                    self.pressed.set(true);
                    // SAFETY: our window.
                    unsafe { SetCapture(hwnd) };
                }
                let m = self.mods();
                let child = self.options.child;
                self.input(|c| {
                    let ui = c.ui();
                    ui.pointer_down(x, y, count, button, m);
                    // the press was beside everything, and still brought the keyboard
                    if child && self.focused.get() && ui.focus().is_none() {
                        first_focus(ui);
                    }
                });
            }
            _ => return false,
        }
        true
    }

    /// The keyboard came or went.
    fn keyboard(self: &Rc<Window>, on: bool) {
        if self.focused.replace(on) == on {
            return;
        }
        let child = self.options.child;
        self.input(|c| {
            let ui = c.ui();
            if !child {
                ui.activate(on);
                if !on {
                    ui.dismiss_light();
                } else if ui.focus().is_none() {
                    // something has the focus from the start, as in a dialog
                    ui.tab(false);
                }
                return;
            }
            if !on {
                ui.dismiss_light();
                self.before.set(ui.focus());
                ui.focus_on(None);
                return;
            }
            let before = self.before.take().filter(|id| !is_gone(ui, *id));
            // SAFETY: only asks. A press that brings it says itself where it goes.
            let pressing = !self.options.quiet && unsafe { GetKeyState(1) } < 0;
            if before.is_some() {
                ui.focus_on(before);
            } else if !pressing && ui.focus().is_none() {
                first_focus(ui);
            }
        });
    }

    fn message(self: &Rc<Window>, hwnd: Handle, message: u32, w: usize, l: isize) -> Option<isize> {
        if message == self.frame_message {
            pace::picture();
            return Some(0);
        }
        if message == self.settle_message {
            // the time of what waited is seen here too
            self.input(|_| {});
            return Some(0);
        }
        match message {
            WM_GETOBJECT if hwnd == self.handle => {
                let answer = self.bridge.get()?.get_object(w, l);
                if answer.is_some() && !self.asked.replace(true) {
                    self.settle_later();
                }
                return answer;
            }
            WM_DESTROY if hwnd == self.handle => {
                self.close();
                return None;
            }
            WM_SIZE => {
                let size = self.size();
                if size.0 > 0 && size.1 > 0 {
                    self.input(|c| c.resize(size.0, size.1));
                }
            }
            WM_SETFOCUS => self.keyboard(true),
            WM_KILLFOCUS if !self.options.quiet || self.options.child => self.keyboard(false),
            WM_PAINT => self.expose(),
            WM_PRINTCLIENT => {
                // what changed still has to go to the window
                let (width, height) = self.size();
                self.paint(&mut **self.content.try_borrow_mut().ok()?, w as Handle, &[[0, 0, width, height]]);
            }
            // another program took colours, or left them to this one
            WM_QUERYNEWPALETTE | WM_PALETTECHANGED if hwnd == self.handle => {
                let mut content = self.content.try_borrow_mut().ok()?;
                if !(message == WM_PALETTECHANGED && w as Handle == hwnd) && !content.ui().env.style.palette().is_empty() {
                    // SAFETY: our window.
                    unsafe { InvalidateRect(hwnd, null(), 0) };
                }
                return (message == WM_QUERYNEWPALETTE).then_some(1);
            }
            WM_ERASEBKGND => return Some(1),
            WM_SETTINGCHANGE => {
                self.input(|c| c.ui().set_system_motion(motion()));
                return None;
            }
            // `GWL_EXSTYLE`; what is changed here comes back with nothing to take
            WM_STYLECHANGED if w as i32 == -20 && hwnd == self.handle => {
                if take_mirroring(hwnd) {
                    self.input(|c| c.ui().set_host_direction(true));
                }
                return None;
            }
            // `HTCLIENT`
            WM_SETCURSOR if l & 0xFFFF == 1 => {
                let id = match self.content.try_borrow_mut().ok()?.ui().cursor() {
                    Cursor::Hand => 32649,
                    Cursor::Text => 32513,
                    Cursor::SizeHorizontal => 32644,
                    Cursor::SizeVertical => 32645,
                    Cursor::SizeDown => 32642,
                    Cursor::SizeUp => 32643,
                    // the four arrows
                    Cursor::Move => 32646,
                    _ => 32512,
                };
                // SAFETY: the shapes of the system; an old one has no hand.
                unsafe {
                    let shape = LoadCursorW(0, id);
                    SetCursor(if shape == 0 { LoadCursorW(0, 32512) } else { shape });
                }
                return Some(1);
            }
            WM_KEYDOWN => {
                self.alt.set(false);
                self.used.set(false);
                return self.key(w).then_some(0);
            }
            WM_SYSKEYDOWN => {
                self.used.set(false);
                self.alt.set(w == 0x12 && l & 1 << 30 == 0);
                return match w {
                    0x79 if self.menu_bar() => Some(0),
                    // Alt+F4 and Alt+Space are the system's
                    0x12 | 0x73 | 0x20 => None,
                    _ => self.key(w).then_some(0),
                };
            }
            WM_SYSKEYUP if w == 0x12 => {
                return (self.alt.replace(false) && self.menu_bar()).then_some(0);
            }
            WM_SYSCHAR if self.used.replace(false) => {}
            WM_CHAR => self.char(w as u16),
            WM_IME_STARTCOMPOSITION => {
                let caret = self.content.try_borrow_mut().ok().and_then(|mut c| caret_of(c.ui()));
                if let Some(r) = caret {
                    // SAFETY: the context of our window, given back.
                    unsafe {
                        let context = ImmGetContext(self.handle);
                        if context != 0 {
                            // `CFS_POINT`
                            ImmSetCompositionWindow(context, &CompositionForm { style: 2, point: [r[0], r[1]], area: [0; 4] });
                            ImmReleaseContext(self.handle, context);
                        }
                    }
                }
                return None;
            }
            WM_TIMER if w == TIMER => {
                if !pace::timer(self) {
                    self.input(|_| {});
                }
            }
            // a popup gives its own, in the same coordinates
            WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONDOWN | WM_LBUTTONDBLCLK | WM_RBUTTONDBLCLK => {
                let (x, y) = point(l);
                self.mouse(hwnd, message, x, y);
            }
            // something took the mouse from us: the press ends without acting
            WM_CAPTURECHANGED => {
                if l != hwnd && self.pressed.replace(false) {
                    self.change(|c| c.ui().pointer_up(-1, -1));
                }
            }
            WM_MOUSELEAVE => _ = self.input(|c| c.ui().pointer_leave()),
            WM_MOUSEWHEEL => {
                let (x, y) = point(l);
                let (x, y) = Host::to_client(self.as_ref(), x, y);
                let turn = i32::from((w >> 16) as u16 as i16);
                let used = self.input(|c| {
                    let ui = c.ui();
                    // three lines of 20 for a notch, 120
                    let lines = ui.env.px(60);
                    ui.wheel(x, y, -turn * lines / 120)
                });
                // what is around may scroll instead
                return used.unwrap_or(false).then_some(0);
            }
            WM_DPICHANGED | WM_DPICHANGED_AFTERPARENT => {
                if self.options.scale.is_none() {
                    let scale = if message == WM_DPICHANGED { Scale::ratio(w as u32 & 0xFFFF, 96) } else { self.scale() };
                    self.input(|c| c.rescale(scale));
                }
                if message == WM_DPICHANGED && !self.options.child {
                    // SAFETY: the message brings the rectangle the window should
                    // have.
                    unsafe {
                        let r = *(l as *const [i32; 4]);
                        SetWindowPos(self.handle, 0, r[0], r[1], r[2] - r[0], r[3] - r[1], 0x14);
                    }
                }
            }
            _ => return None,
        }
        Some(0)
    }
}

/// The focus to the first component, without marking it: nobody used Tab.
fn first_focus(ui: &mut Ui) {
    let first = ui.tab_order().first().copied();
    ui.focus_on(first);
}

impl Host for Window {
    fn nodes(&self) -> Option<Vec<AccessNode>> {
        self.client(|c| c.ui().access())
    }

    fn size(&self) -> (i32, i32) {
        Window::size(self)
    }

    fn act(&self, id: NodeId, item: Option<usize>, action: AccessAction) -> bool {
        self.client(|c| {
            self.prepare(c);
            let done = c.ui().access_do(id, item, action);
            c.pump();
            self.settle_later();
            done
        })
        .unwrap_or(false)
    }

    fn text(&self, id: NodeId) -> Option<AccessText> {
        self.client(|c| c.ui().access_text(id)).flatten()
    }

    fn write(&self, id: NodeId, text: &str) -> bool {
        self.client(|c| {
            self.prepare(c);
            let done = c.ui().access_write(id, text);
            c.pump();
            self.settle_later();
            done
        })
        .unwrap_or(false)
    }

    fn to_screen(&self, r: Rect) -> Rect {
        let mut p = [0, 0];
        // SAFETY: writes one point.
        unsafe { ClientToScreen(self.handle, &mut p) };
        [r[0] + p[0], r[1] + p[1], r[2] + p[0], r[3] + p[1]]
    }

    fn to_client(&self, x: i32, y: i32) -> (i32, i32) {
        let mut p = [x, y];
        // SAFETY: changes one point.
        unsafe { ScreenToClient(self.handle, &mut p) };
        (p[0], p[1])
    }

    fn active(&self) -> bool {
        self.focused.get()
    }

    fn is_window(&self) -> bool {
        !self.options.child
    }

    fn window(&self, dialog: Option<NodeId>, action: WindowAction) -> bool {
        let Some(dialog) = dialog else {
            if self.options.child {
                return false;
            }
            let (message, command) = match action {
                WindowAction::Close => (0x10, 0),
                WindowAction::Minimize => (0x112, 0xF020),
                WindowAction::Maximize => (0x112, 0xF030),
                WindowAction::Restore => (0x112, 0xF120),
            };
            // SAFETY: a message to our window, for later.
            return unsafe { PostMessageW(self.handle, message, command, 0) } != 0;
        };
        if action != WindowAction::Close {
            return false;
        }
        self.client(|c| {
            let ui = c.ui();
            let above = ui.access().into_iter().skip_while(|n| n.id != dialog).skip(1).any(|n| n.access.modal);
            if above {
                return false;
            }
            ui.dismiss_light();
            if !is_gone(ui, dialog) {
                // Escape, given to the dialog and not to a field that would use it
                let focus = ui.focus();
                ui.focus_on(Some(dialog));
                ui.key(Key::Escape, Mods::default());
                if !is_gone(ui, dialog) {
                    ui.focus_on(focus);
                }
            }
            c.pump();
            self.settle_later();
            is_gone(c.ui(), dialog)
        })
        .unwrap_or(false)
    }
}

impl Window {
    /// Runs something a client of the accessibility asked, which may come at any
    /// moment.
    fn client<R>(&self, f: impl FnOnce(&mut dyn Content) -> R) -> Option<R> {
        self.me.upgrade()?.guarded(|w| w.content.try_borrow_mut().ok().map(|mut c| f(&mut **c))).flatten()
    }
}
