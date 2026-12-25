// SPDX-License-Identifier: MPL-2.0

//! What scrolls is moved in a real window, and after each step the window has the pixels of a
//! whole paint. The windows are on the screen with no opacity at all: nobody sees them, the pointer
//! goes through, and they are never active. The clipboard is not touched.
//!
//! `UUI_SEED` gives other walks, `UUI_THEME` only one theme, `UUI_RTL` one direction, 0 or 1.

#![cfg(windows)]

use std::cell::{Cell, RefCell};
use std::ptr::{null, null_mut};
use std::rc::Rc;

use uui_core::{Arrange, Env, Extent, Flex, Measure, NodeId, Paint, Rect, Scale, Scroll, Ui, UiEvent, Widget, shape};
use uui_docs::{Choice, EXAMPLES, THEMES, make};
use uui_platform_win32::{Content, Options, Surface};
use uui_render_soft::Pixels;
use uui_testkit::Plain;

type Handle = isize;

#[repr(C)]
struct Class {
    style: u32,
    procedure: unsafe extern "system" fn(Handle, u32, usize, isize) -> isize,
    extra: [i32; 2],
    handles: [Handle; 4],
    names: [*const u16; 2],
}

/// `BITMAPINFO`, 32 bits a pixel and the first row on top.
#[repr(C)]
struct Info {
    size: u32,
    width: i32,
    height: i32,
    planes_bits: u32,
    rest: [u32; 7],
}

#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: Handle,
    message: u32,
    w: usize,
    l: isize,
    time: u32,
    point: [i32; 2],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn RegisterClassW(class: *const Class) -> u16;
    fn CreateWindowExW(extended: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: Handle, menu: Handle, instance: Handle, data: *const u8) -> Handle;
    fn SetLayeredWindowAttributes(hwnd: Handle, key: u32, alpha: u8, flags: u32) -> i32;
    fn DestroyWindow(hwnd: Handle) -> i32;
    fn DefWindowProcW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn PeekMessageW(m: *mut Msg, hwnd: Handle, first: u32, last: u32, remove: u32) -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn SendMessageW(hwnd: Handle, message: u32, w: usize, l: isize) -> isize;
    fn SetWindowPos(hwnd: Handle, after: Handle, x: i32, y: i32, w: i32, h: i32, flags: u32) -> i32;
    fn ClientToScreen(hwnd: Handle, point: *mut [i32; 2]) -> i32;
    fn InvalidateRect(hwnd: Handle, r: *const Rect, erase: i32) -> i32;
    fn UpdateWindow(hwnd: Handle) -> i32;
    fn GetCaretPos(point: *mut [i32; 2]) -> i32;
    fn GetDC(hwnd: Handle) -> Handle;
    fn ReleaseDC(hwnd: Handle, dc: Handle) -> i32;
}

#[link(name = "gdi32")]
unsafe extern "system" {
    fn CreateCompatibleDC(dc: Handle) -> Handle;
    fn CreateDIBSection(dc: Handle, info: *const Info, usage: u32, bits: *mut *mut u32, section: Handle, offset: u32) -> Handle;
    fn SelectObject(dc: Handle, object: Handle) -> Handle;
    fn DeleteDC(dc: Handle) -> i32;
    fn DeleteObject(object: Handle) -> i32;
    fn BitBlt(dc: Handle, x: i32, y: i32, w: i32, h: i32, from: Handle, sx: i32, sy: i32, how: u32) -> i32;
    fn GdiFlush() -> i32;
}

thread_local! {
    static SURFACE: RefCell<Option<Surface>> = const { RefCell::new(None) };
}

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    // `WM_MOUSELEAVE`: the pointer of the user is elsewhere
    if message == 0x2A3 {
        return 0;
    }
    let surface = SURFACE.with(|s| s.try_borrow().ok().and_then(|s| s.clone())).filter(|s| s.handle() == hwnd);
    // SAFETY: the parameters as they came.
    surface.and_then(|s| s.message(hwnd, message, w, l)).unwrap_or_else(|| unsafe { DefWindowProcW(hwnd, message, w, l) })
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

/// A window with no opacity, or one inside another.
fn window(parent: Handle, r: Rect) -> Handle {
    child(parent, if parent == 0 { 0x0808_00A0 } else { 0 }, r)
}

/// `WS_VISIBLE`, and `WS_CLIPSIBLINGS` in a child.
fn child(parent: Handle, extended: u32, r: Rect) -> Handle {
    let name = wide("UniversalUiScrolls");
    let style = if parent == 0 { 0x9000_0000 } else { 0x5400_0000 };
    // SAFETY: a class and a window of this thread, whose strings live until after the calls.
    unsafe {
        RegisterClassW(&Class { style: 0, procedure, extra: [0; 2], handles: [0; 4], names: [null(), name.as_ptr()] });
        let hwnd = CreateWindowExW(extended, name.as_ptr(), null(), style, r[0], r[1], r[2], r[3], parent, 0, 0, null());
        // the DC of 0 is the screen
        assert_ne!(hwnd, 0);
        if parent == 0 {
            SetLayeredWindowAttributes(hwnd, 0, 0, 2);
        }
        hwnd
    }
}

/// What a window has now, but where another covers it.
fn seen(hwnd: Handle, (w, h): (i32, i32)) -> Vec<u32> {
    // SAFETY: objects made here and gone at the end; the image has as many pixels.
    unsafe {
        let (dc, own, mut bits) = (GetDC(hwnd), CreateCompatibleDC(0), null_mut());
        let image = CreateDIBSection(own, &Info { size: 40, width: w, height: -h, planes_bits: 32 << 16 | 1, rest: [0; 7] }, 0, &mut bits, 0, 0);
        let old = SelectObject(own, image);
        BitBlt(own, 0, 0, w, h, dc, 0, 0, 0x00CC_0020);
        GdiFlush();
        let all = std::slice::from_raw_parts(bits, (w * h) as usize).iter().map(|p| p & 0x00FF_FFFF).collect();
        SelectObject(own, old);
        DeleteObject(image);
        DeleteDC(own);
        ReleaseDC(hwnd, dc);
        all
    }
}

type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

struct Tree(Ui, Handler);

impl Content for Tree {
    fn ui(&mut self) -> &mut Ui {
        &mut self.0
    }
    fn pump(&mut self) {
        while let Some(event) = self.0.poll() {
            (self.1)(&mut self.0, event);
        }
        // the clipboard is that of the user
        self.0.take_copied();
        if self.0.wants_paste() {
            self.0.paste("pasted");
        }
    }
}

/// A form with no opacity and a surface in it.
struct Screen {
    form: Handle,
    hwnd: Handle,
    size: (i32, i32),
    surface: Surface,
}

impl Screen {
    /// Half of them from right to left, by the bit of the window.
    fn new(ui: Ui, handler: Handler, size: (i32, i32), rtl: bool) -> Screen {
        let form = window(0, [30, 30, size.0, size.1]);
        let hwnd = child(form, if rtl { 0x0040_0000 } else { 0 }, [0, 0, size.0, size.1]);
        let surface = Surface::attach(hwnd, Box::new(Tree(ui, handler)), Options { quiet: true, scale: Some(Scale::ONE), ..Options::default() });
        SURFACE.set(Some(surface.clone()));
        // SAFETY: our window.
        unsafe { UpdateWindow(hwnd) };
        Screen { form, hwnd, size, surface }
    }

    fn send(&self, message: u32, w: usize, x: i32, y: i32) {
        // SAFETY: a message to our window.
        unsafe { SendMessageW(self.hwnd, message, w, ((y << 16) | (x & 0xFFFF)) as isize) };
    }

    fn wheel(&self, x: i32, y: i32, turn: i32) {
        let mut p = [x, y];
        // SAFETY: changes one point.
        unsafe { ClientToScreen(self.hwnd, &mut p) };
        self.send(0x20A, (turn as usize & 0xFFFF) << 16, p[0], p[1]);
    }

    /// The messages that wait: timers, frames and what the system asks to be painted.
    fn run(&self) {
        let mut m = Msg::default();
        // SAFETY: the messages of this thread.
        while unsafe { PeekMessageW(&mut m, 0, 0, 0, 1) } != 0 {
            unsafe { DispatchMessageW(&m) };
        }
    }

    /// Where the field with the focus has its caret.
    fn caret(&self) -> Option<[i32; 2]> {
        self.surface.read(|c| {
            let text = c.ui().focus().and_then(|id| c.ui().access_text(id))?;
            let last = text.lines.len() - 1;
            let line = text.lines.iter().enumerate().find(|(i, l)| text.caret >= l.start && (text.caret < l.end || *i == last))?.1;
            Some([text.x, line.rect[1]])
        })?
    }

    /// The caret of the system, which a magnifier follows, is there too. While something moves it is not asked: the
    /// clock went on meanwhile.
    fn check_caret(&self) -> Result<(), String> {
        let mut now = [0, 0];
        // SAFETY: writes one point.
        unsafe { GetCaretPos(&mut now) };
        match self.caret() {
            Some(own) if own != now && self.surface.read(|c| c.ui().needs_paint()) == Some(false) => Err(format!("the caret of the system is at {now:?}, and that of the field at {own:?}")),
            _ => Ok(()),
        }
    }

    /// The window has what a whole paint gives, out of `covered`.
    fn check(&self, covered: Rect) -> Result<(), String> {
        let first = self.compare(covered);
        // the first paint of a ripple finds the part it is in, and a part of the window may have been painted without it:
        // the next frame has it
        if first.is_err() && self.surface.read(|c| c.ui().needs_paint()) == Some(true) { self.compare(covered) } else { first }
    }

    fn compare(&self, covered: Rect) -> Result<(), String> {
        // what the program changed and what the system asks for
        self.surface.input(|_| {});
        // SAFETY: our window.
        unsafe { UpdateWindow(self.hwnd) };
        let (w, h) = self.size;
        let mut want = vec![0; (w * h) as usize];
        self.surface.read(|c| {
            want.fill(c.background());
            c.ui().paint_window(&mut Pixels::new(&mut want, w, h));
        });
        assert!(!self.surface.is_broken());
        let now = seen(self.hwnd, self.size);
        let wrong: Vec<(i32, i32)> = (0..w * h).filter(|i| now[*i as usize] != want[*i as usize] & 0x00FF_FFFF).map(|i| (i % w, i / w)).filter(|(x, y)| !((covered[0]..covered[2]).contains(x) && (covered[1]..covered[3]).contains(y))).collect();
        match wrong.first() {
            None => Ok(()),
            Some(first) => {
                let bounds = wrong.iter().fold([w, h, 0, 0], |b, p| [b[0].min(p.0), b[1].min(p.1), b[2].max(p.0 + 1), b[3].max(p.1 + 1)]);
                Err(format!("{} pixels, the first at {first:?}, in {bounds:?} of {:?}", wrong.len(), self.size))
            }
        }
    }
}

impl Drop for Screen {
    fn drop(&mut self) {
        self.surface.detach();
        SURFACE.set(None);
        // SAFETY: ours.
        unsafe { DestroyWindow(self.form) };
    }
}

/// Rows that note how many pixels were asked of them.
struct Rows(Rc<Cell<i32>>);

impl Widget for Rows {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0.min(400), 3000)
    }
    fn arrange(&self, _: &mut Arrange<'_>, _: Rect) {}
    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, clip) = (cx.rect, shape::intersect(cx.target.clip(), cx.rect));
        self.0.set(self.0.get() + (clip[2] - clip[0]) * (clip[3] - clip[1]));
        for y in clip[1]..clip[3] {
            cx.target.fill([r[0], y, r[2], y + 1], ((y - r[1]) as u32 * 977) & 0x00FF_FFFF);
        }
    }
}

fn rows(rtl: bool) -> (Screen, Rc<Cell<i32>>) {
    let painted = Rc::new(Cell::new(0));
    let style = || Box::new(Plain::default());
    let mut ui = uui_testkit::ui(style(), style(), (200, 150), Scroll::new());
    let root = ui.root();
    ui.add(root, Rows(painted.clone()));
    ui.set_system_motion(false);
    (Screen::new(ui, Box::new(|_, _| {}), (200, 150), rtl), painted)
}

const NOTHING: Rect = [0; 4];

#[test]
fn a_turn_of_the_wheel_paints_what_comes_in() {
    [false, true].into_iter().for_each(wheel_paints_what_comes_in);
}

fn wheel_paints_what_comes_in(rtl: bool) {
    let (s, painted) = rows(rtl);
    assert_eq!(s.surface.read(|c| c.ui().is_rtl()), Some(rtl));
    s.check(NOTHING).unwrap();
    for turn in [-120, -120, 40, -80] {
        painted.set(0);
        s.wheel(20, 20, turn);
        let n = painted.get();
        s.check(NOTHING).unwrap();
        // 60 pixels for a notch
        println!("{turn}: painted {n} of {} pixels", 200 * 150);
        assert!(n > 0 && n <= 200 * turn.abs() / 2, "{n} for {turn}");
    }
}

#[test]
fn what_is_over_the_window_and_what_waits_to_be_painted() {
    [false, true].into_iter().for_each(over_and_waiting);
}

fn over_and_waiting(rtl: bool) {
    let (s, _) = rows(rtl);
    let over = window(s.form, [30, 40, 60, 30]);
    // SAFETY: windows of the test. To the front: SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE.
    unsafe {
        SetWindowPos(over, 0, 0, 0, 0, 0, 0x13);
        s.wheel(20, 20, -120);
        s.check([30, 40, 90, 70]).unwrap();
        s.wheel(20, 20, 60);
        s.check([30, 40, 90, 70]).unwrap();
        // it goes away in the middle: before the paint that the system asks for, three turns
        SetWindowPos(over, 0, 100, 90, 0, 0, 0x15);
        [-60, -30, 60].iter().for_each(|t| s.wheel(20, 20, *t));
        s.check([100, 90, 160, 120]).unwrap();
        DestroyWindow(over);
        s.wheel(20, 20, -60);
        s.check(NOTHING).unwrap();
        InvalidateRect(s.hwnd, &[0, 20, 50, 60], 0);
        s.wheel(20, 20, -60);
        s.check(NOTHING).unwrap();
        // a paint of the owner on another DC, between the change and the move
        s.surface.change(|c| c.ui().wheel(20, 20, 25));
        let (dc, old) = (CreateCompatibleDC(0), seen(s.hwnd, s.size));
        SendMessageW(s.hwnd, 0x318, dc as usize, 4);
        DeleteDC(dc);
        assert!(old == seen(s.hwnd, s.size));
        s.run();
        s.check(NOTHING).unwrap();
        // the window goes out of what it is in, and comes back
        SetWindowPos(s.hwnd, 0, -50, -60, 0, 0, 0x15);
        s.wheel(120, 100, -60);
        SetWindowPos(s.hwnd, 0, 0, 0, 0, 0, 0x15);
        s.check(NOTHING).unwrap();
    }
}

/// Numbers that look random and are the same at every run.
struct Dice(u64);

impl Dice {
    fn roll(&mut self, sides: i32) -> i32 {
        self.0 = self.0.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        ((self.0 >> 33) as i32) % sides.max(1)
    }
    fn of<T: Copy>(&mut self, all: &[T]) -> T {
        all[self.roll(all.len() as i32) as usize]
    }
    fn inside(&mut self, r: Rect) -> (i32, i32) {
        (r[0] + self.roll(r[2] - r[0]), r[1] + self.roll(r[3] - r[1]))
    }
}

fn nodes(ui: &Ui) -> Vec<NodeId> {
    let mut all = vec![ui.root()];
    let mut at = 0;
    while at < all.len() {
        all.extend_from_slice(ui.children(all[at]));
        at += 1;
    }
    all
}

/// The example in an area that scrolls, two thirds as high.
fn screen(example: usize, theme: usize, motion: bool, rtl: bool) -> Screen {
    let choice = Choice { style: theme, frame: theme, ..Choice::default() };
    let (controls, frame) = make(&choice);
    let mut ui = Ui::new(Env::new(controls, frame, Box::<uui_text_web::WebText>::default()), Flex::column().pad(16).gap(12));
    let mut root = ui.root();
    let e = &EXAMPLES[example];
    if e.size.1 == 0 {
        let scroll = ui.add(root, Scroll::new());
        ui.set_grow(scroll, 1);
        root = ui.add(scroll, Flex::column().pad(8).gap(12));
    }
    let handler = (e.build)(&mut ui, root);
    ui.set_motion(if motion { uui_core::Motion::On } else { uui_core::Motion::Off });
    let width = e.size.0.min(640);
    ui.resize(width, 4000);
    ui.layout();
    let wants = ui.children(root).iter().map(|c| ui.rect(*c)[3]).max().unwrap_or(0) + 16;
    let height = if e.size.1 == 0 { (wants * 2 / 3).max(90) } else { e.size.1 }.min(600);
    Screen::new(ui, handler, (width, height), rtl)
}

fn walk(example: usize, theme: usize, seed: u64) -> Result<(), String> {
    let mut dice = Dice(seed * 1300 + (example * 50 + theme) as u64);
    let rtl = dice.roll(2) == 0;
    let rtl = std::env::var("UUI_RTL").map_or(rtl, |v| v == "1");
    let s = screen(example, theme, dice.roll(2) == 0, rtl);
    let all = [0, 0, s.size.0, s.size.1];
    let mut over: Option<(Handle, Rect)> = None;
    let mut down = false;
    let mut done = Vec::new();
    s.surface.pretend_focus();
    for _ in 0..70 {
        if let Some((o, _)) = over {
            // it paints itself, when nothing waits: `WHITENESS`
            // SAFETY: the DC of a window of the test, given back.
            unsafe {
                let dc = GetDC(o);
                BitBlt(dc, 0, 0, 50, 40, 0, 0, 0, 0x00FF_0062);
                ReleaseDC(o, dc);
            }
        }
        for _ in 0..=dice.roll(3) {
            let r = s.surface.read(|c| {
                let ui = c.ui();
                let id = dice.of(&nodes(ui));
                ui.visible_part(id, ui.rect(id))
            }).unwrap();
            let r = shape::intersect(r, all);
            let (x, y) = dice.inside(if shape::is_empty(r) { all } else { r });
            let step = dice.roll(20);
            done.push((step, x, y));
            match step {
                0..=8 => s.wheel(x, y, dice.of(&[-120, -120, -120, 120, 120, -240, 30, -7, 1000])),
                9 | 10 => s.send(0x200, 0, x, y),
                11 | 12 if down => {
                    down = false;
                    s.send(0x202, 0, x, y);
                }
                11 | 12 => {
                    down = true;
                    // on the bar, half the times
                    s.send(0x201, 0, if step != 11 { x } else if rtl { r[0] + dice.roll(12) } else { r[2] - 1 - dice.roll(12) }, y);
                }
                13 => s.send(0x100, dice.of(&[0x21, 0x22, 0x22, 0x23, 0x24, 0x26, 0x28, 0x09, 0x1B]), 0, 0),
                14 => s.send(0x204, 0, x, y),
                // SAFETY: windows of the test: SWP_NOACTIVATE, and SWP_NOSIZE | SWP_NOMOVE to the front.
                15 | 16 => unsafe {
                    if let Some((o, _)) = over.take() {
                        DestroyWindow(o);
                    } else {
                        // half with `WS_EX_TRANSPARENT`: what they draw is on the DC of the surface too
                        let o = child(s.form, if step == 16 { 0x20 } else { 0 }, [x - 20, y - 20, 50, 40]);
                        SetWindowPos(o, 0, 0, 0, 0, 0, 0x13);
                        over = Some((o, [x - 20, y - 20, x + 30, y + 20]));
                    }
                },
                17 => _ = unsafe { InvalidateRect(s.hwnd, &[x - 30, y - 30, x + 30, y + 30], 0) },
                18 => _ = s.surface.change(|c| c.ui().wheel(x, y, 20)),
                // SAFETY: our window. A paint in the middle of a change
                _ if dice.roll(2) == 0 => _ = unsafe { UpdateWindow(s.hwnd) },
                _ => s.run(),
            }
        }
        s.check(over.map_or(NOTHING, |o| o.1)).and_then(|()| s.check_caret()).map_err(|what| format!("{} in {}, rtl {rtl}, seed {seed}: {what}; after {:?}", EXAMPLES[example].id, THEMES[theme].id, &done[done.len().saturating_sub(8)..]))?;
    }
    Ok(())
}

#[test]
fn a_window_that_scrolls_has_the_pixels_of_a_whole_paint() {
    let number = |name: &str| std::env::var(name).ok().and_then(|v| v.parse::<u64>().ok());
    let (seed, only) = (number("UUI_SEED").unwrap_or(1), std::env::var("UUI_THEME").ok());
    // with letters as blocks a label of `window_editor` is wider than its field, and farther out of it than a
    // component may paint: that is not of what scrolls
    let pairs: Vec<(usize, usize)> = (0..EXAMPLES.len()).filter(|e| EXAMPLES[*e].id != "window_editor").flat_map(|e| (0..THEMES.len()).map(move |t| (e, t))).filter(|(e, t)| match &only {
        Some(id) => THEMES[*t].id == id,
        None => (e + t + seed as usize).is_multiple_of(5),
    }).collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    let wrong = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..4 {
            scope.spawn(|| {
                while let Some((e, t)) = pairs.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
                    if let Err(what) = walk(*e, *t, seed) {
                        wrong.lock().unwrap().push(what);
                    }
                }
            });
        }
    });
    let wrong = wrong.into_inner().unwrap();
    println!("{} walks", pairs.len());
    assert!(wrong.is_empty(), "{} of {} walks:\n{}", wrong.len(), pairs.len(), wrong.join("\n"));
}

/// A text area of 300 lines that has the focus, with others below it.
fn long_text() -> Screen {
    let at = |id: &str| EXAMPLES.iter().position(|e| e.id == id).unwrap();
    let s = screen(at("text_areas"), 0, false, false);
    let text: String = (0..300).map(|i| format!("The line {i} of a text that is long\n")).collect();
    s.surface.pretend_focus();
    s.surface.input(|c| {
        let ui = c.ui();
        ui.focus_on(None);
        ui.tab(false);
        ui.paste(&text);
    });
    s.check_caret().unwrap();
    assert!(s.caret().is_some());
    s
}

#[test]
fn the_caret_of_the_system_follows_the_one_that_is_seen() {
    let s = long_text();
    let same = |what: &str| s.check_caret().unwrap_or_else(|e| panic!("{what}: {e}"));
    let mut last = s.caret();
    let mut moved = |what: &str| {
        same(what);
        assert_ne!(std::mem::replace(&mut last, s.caret()), s.caret(), "{what} did not move it");
    };
    s.send(0x102, 'a' as usize, 0, 0);
    moved("a letter");
    // Home, up and right
    for key in [0x24, 0x26, 0x27] {
        s.send(0x100, key, 0, 0);
        moved("a key");
    }
    s.wheel(100, 60, 120);
    moved("the wheel");
    s.surface.input(|c| c.ui().focus_on(None));
    assert_eq!(s.caret(), None);
    s.surface.enter(false);
    same("the focus back");
    s.surface.input(|c| c.ui().set_scale(Scale::ratio(3, 2)));
    moved("another scale");
    s.surface.input(|c| c.ui().set_scale(Scale::ONE));
    moved("the scale back");
    // the program changes it, and the system asks for the paint before what follows the change
    s.surface.change(|c| c.ui().type_char('b'));
    // SAFETY: our window.
    unsafe {
        InvalidateRect(s.hwnd, null(), 0);
        UpdateWindow(s.hwnd);
    }
    s.run();
    moved("a change that the system painted");
    // SAFETY: a message to our window: `WM_SIZE`, narrower.
    unsafe { SetWindowPos(s.hwnd, 0, 0, 0, s.size.0 / 2, s.size.1, 0x16) };
    same("another size");
    // the program changes it, and a move of the pointer that changes nothing comes first
    s.send(0x200, 0, 5, 5);
    s.surface.change(|c| c.ui().type_char('c'));
    s.send(0x200, 0, 6, 5);
    moved("a change before a move");
    // and the same after the system painted it
    s.surface.change(|c| c.ui().type_char('d'));
    // SAFETY: our window.
    unsafe {
        InvalidateRect(s.hwnd, null(), 0);
        UpdateWindow(s.hwnd);
    }
    s.send(0x200, 0, 5, 5);
    moved("a change that was painted before a move");
    // a press selects from the caret, and a drag takes the caret along
    let r = s.surface.read(|c| c.ui().focus().map(|id| c.ui().rect(id))).flatten().unwrap();
    s.send(0x201, 1, r[0] + 30, r[1] + 50);
    moved("a press");
    s.send(0x200, 1, r[0] + 90, r[1] + 50);
    moved("a drag");
    s.send(0x202, 0, r[0] + 90, r[1] + 50);
    s.wheel(r[0] + 30, r[1] + 50, -120);
    moved("the wheel, the other way");
}

/// How long the window takes for a move of the pointer that changes nothing: `cargo test --release -- --ignored --nocapture`.
#[test]
#[ignore = "a measure"]
fn a_move_beside_a_long_text() {
    let s = long_text();
    let turn = |n: i32| (0..n).for_each(|i| s.send(0x200, 0, 5 + i % 2, 5));
    turn(100);
    let start = std::time::Instant::now();
    turn(1000);
    println!("{:?} a move", start.elapsed() / 1000);
}
