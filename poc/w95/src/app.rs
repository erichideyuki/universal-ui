// SPDX-License-Identifier: MPL-2.0

//! The window: the messages, the frames of what moves, the copy to the screen
//! and what each of them took.
//!
//! `KEY:VALUE` arguments:
//!
//! | key | what |
//! |---|---|
//! | `theme` | `w9x` (default), `w10`, `xp`, `7`, `material`, `material-low`, `dense`, `expressive`, `winui` |
//! | `scenes` | names with `+` between them; all of the first list without it; `moves` is one movement each |
//! | `frames` | who tells the pictures of the display to the `Pacer`: `mm` (default, a clock of `timeSetEvent`), `blank` (`WaitForVerticalBlank`), `timer` (nobody: `SetTimer`); `all` paints without rest, for a profile |
//! | `hz` | the rate of the monitor, which the system does not tell; 60 |
//! | `motion` | 0 is less motion |
//! | `hurry` | 0 shows the movements also when the `Pacer` says that the machine is too slow |
//! | `slide` | 0 paints again what scrolls; without it the card moves the pixels that stay |
//! | `set` | a token and its value, as `set:uui.motion.ripple/off`; as many times as wanted |
//! | `bits` | of a pixel in a strip; that of the screen without it |
//! | `strip` | KB of a strip |
//! | `secs` | of each scene; 6 |

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::fmt::Write as _;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicIsize, AtomicU32, Ordering::Relaxed};

use uui_core::shape::{intersect, is_empty};
use uui_core::{Ask, ColorRole, Micros, Pacer, Rect, Slide};
use uui_render_soft::{Bands, Pixel, Rgb565};

use crate::scenes::{ALL, MORE, MOVES, Scene};
use crate::sys::*;
use crate::{micros, probe, rt, stats};

const WM_PAINT: u32 = 0x0F;
const WM_ERASEBKGND: u32 = 0x14;
const WM_TIMER: u32 = 0x113;
/// The script goes on.
const WM_STEP: u32 = 0x8001;
/// A frame of what moves.
const WM_FRAME: u32 = 0x8002;

/// It fits in a screen of 800 x 600 with a task bar.
const SIZE: (i32, i32) = (760, 540);

static WINDOW: AtomicIsize = AtomicIsize::new(0);
/// The counter when the last step was posted, and whether it was answered.
static POSTED: AtomicU32 = AtomicU32::new(0);
static WAITING: AtomicU32 = AtomicU32::new(0);
/// For the thread of the display: a frame is wanted, from this time on.
static WANTED: AtomicU32 = AtomicU32::new(0);
static AFTER: AtomicU32 = AtomicU32::new(0);
static ASKED: AtomicIsize = AtomicIsize::new(0);

#[derive(Clone, Copy, PartialEq)]
enum Frames {
    Timer,
    Mm,
    Blank,
    All,
}

/// What one input or frame took, in microseconds: the input, the layout, the
/// paint and the copy, with the moves; and the pixels copied.
struct Sample {
    what: &'static str,
    parts: [u32; 4],
    pixels: u32,
}

/// An input and all that moved after it. The times count from the input.
struct Go {
    what: &'static str,
    start: u64,
    /// The first and the second time something was painted, and the last.
    first: u32,
    second: u32,
    end: u32,
    /// Frames, what all took, and the longest.
    frames: u32,
    cost: u32,
    most: u32,
    /// The `Pacer` said that the machine is too slow.
    slow: bool,
}

struct App {
    window: Handle,
    theme: String,
    todo: Vec<&'static str>,
    scene: Option<(&'static str, Scene)>,
    started: u64,
    step: usize,
    frames: Frames,
    pacer: Pacer<()>,
    hz: u32,
    motion: bool,
    hurry: bool,
    tokens: Vec<(&'static str, &'static str)>,
    bits: u16,
    bands: Bands<u32>,
    bands16: Bands<Rgb565>,
    changed: Vec<Rect>,
    slides: Vec<Slide>,
    /// The card moves what scrolled.
    slide: bool,
    steps_of_scene: usize,
    /// How the timer is set, in milliseconds.
    timer: Option<u32>,
    /// Without rest: the next frame was posted.
    posted: bool,
    /// When the last frame was.
    picture: Micros,
    samples: Vec<Sample>,
    intervals: Vec<u32>,
    last_frame: u64,
    delays: Vec<u32>,
    gone: Vec<Go>,
    busy: u64,
    busy_frames: u64,
    first: [u32; 5],
    out: String,
}

fn time() -> u32 {
    // SAFETY: only asks.
    unsafe { timeGetTime() }
}

/// The clock of the [`Pacer`].
fn now() -> Micros {
    count() * 1_000_000 / frequency()
}

unsafe extern "system" fn told(_: u32, _: u32, _: usize, _: usize, _: usize) {
    // SAFETY: a message to our window; it may be posted from here.
    unsafe { PostMessageA(WINDOW.load(Relaxed), WM_FRAME, 0, 0) };
}

/// Moves what scrolled on the screen. What came from where the window does not show, or was still to be
/// asked for by the system, goes to `changed`, as in `uui-platform-win32`.
unsafe fn slide(window: Handle, dc: Handle, s: &Slide, changed: &mut Vec<Rect>) {
    let there = |r: Rect| intersect(s.area, [r[0] + s.dx, r[1] + s.dy, r[2] + s.dx, r[3] + s.dy]);
    let (to, mut lost, mut waits) = (there(s.area), [0; 4], [0; 4]);
    // SAFETY: the DC of our window; they write one rectangle each.
    let parts = unsafe {
        if ScrollDC(dc, s.dx, s.dy, &s.area, &s.area, 0, &mut lost) == 0 {
            [to, [0; 4]]
        } else {
            [intersect(lost, to), if GetUpdateRect(window, &mut waits, 0) != 0 { there(waits) } else { [0; 4] }]
        }
    };
    changed.extend(parts.into_iter().filter(|r| !is_empty(*r)));
}

/// The user: a step every 50 ms, unless the last one was not answered yet, as
/// the system does with the moves of the pointer.
unsafe extern "system" fn user(_: usize) -> u32 {
    loop {
        // SAFETY: a message to our window.
        unsafe {
            Sleep(50);
            if WAITING.swap(1, Relaxed) == 0 {
                POSTED.store(count() as u32, Relaxed);
                PostMessageA(WINDOW.load(Relaxed), WM_STEP, 0, 0);
            }
        }
    }
}

/// Tells a frame when the display is between two pictures.
unsafe extern "system" fn display(_: usize) -> u32 {
    let Some(dd) = DirectDraw::new() else { return 1 };
    loop {
        // SAFETY: an event made before this thread, and a message to our window.
        unsafe {
            if WANTED.load(Relaxed) == 0 {
                WaitForSingleObject(ASKED.load(Relaxed), u32::MAX);
            }
            dd.wait();
            let late = (now() as u32).wrapping_sub(AFTER.load(Relaxed)).cast_signed() >= 0;
            if late && WANTED.swap(0, Relaxed) != 0 {
                PostMessageA(WINDOW.load(Relaxed), WM_FRAME, 0, 0);
            }
        }
    }
}

impl App {
    /// Does something to the tree, which answers its name, and paints what
    /// changed. Without a name nothing was done.
    fn act(&mut self, f: impl FnOnce(&mut Scene) -> Option<&'static str>) {
        let Some((_, scene)) = &mut self.scene else { return };
        let t0 = count();
        scene.ui.tick(time());
        scene.ui.hurry(self.hurry && self.pacer.is_slow(now()));
        let what = f(scene);
        while scene.ui.poll().is_some() {}
        let t1 = count();
        let Some(what) = what else {
            self.busy += t1 - t0;
            return;
        };
        scene.ui.layout();
        let t2 = count();
        if self.slide {
            scene.ui.take_slides(if self.bits == 16 { Rgb565::TILE } else { 1 }, &mut self.slides, &mut self.changed);
        } else {
            scene.ui.take_damage_in(&mut self.changed);
        }
        let (mut copy, mut pixels) = (0, 0);
        if !self.changed.is_empty() || !self.slides.is_empty() {
            // SAFETY: the DC of our window, given back; the strips are as large
            // as told.
            unsafe {
                let dc = GetDC(self.window);
                let t = count();
                for s in self.slides.drain(..) {
                    slide(self.window, dc, &s, &mut self.changed);
                }
                copy += count() - t;
                let back = scene.ui.env.style.color(ColorRole::Window);
                let bits = self.bits;
                let mut put = |r: Rect, bytes: *const core::ffi::c_void| {
                    let t = count();
                    let (w, h) = (r[2] - r[0], r[3] - r[1]);
                    SetDIBitsToDevice(dc, r[0], r[1], w as u32, h as u32, 0, 0, 0, h as u32, bytes, &BitmapInfo::new(w, h, bits), 0);
                    copy += count() - t;
                    pixels += (w * h) as u32;
                };
                let ui = &mut scene.ui;
                if bits == 16 {
                    // the rows of a bitmap have a whole number of 4 bytes
                    for r in &mut self.changed {
                        r[2] += (r[2] - r[0]) & 1;
                        if r[2] > SIZE.0 {
                            r[0] -= 1;
                            r[2] -= 1;
                        }
                    }
                    self.bands16.paint(SIZE, &self.changed, back, |t| ui.paint(t), |r, p, _| put(r, p.as_ptr().cast()));
                } else {
                    self.bands.paint(SIZE, &self.changed, back, |t| ui.paint(t), |r, p, _| put(r, p.as_ptr().cast()));
                }
                ReleaseDC(self.window, dc);
            }
        }
        let end = count();
        self.busy += end - t0;
        if what == "frame" {
            self.busy_frames += end - t0;
        }
        if scene.is_of_moves() {
            let painted = micros(end - t0);
            if what != "frame" {
                self.gone.push(Go { what, start: t0, first: 0, second: 0, end: 0, frames: 0, cost: 0, most: 0, slow: self.pacer.is_slow(now()) });
            }
            if let Some(go) = self.gone.last_mut().filter(|_| pixels > 0) {
                go.end = micros(end - go.start);
                if go.first == 0 {
                    go.first = go.end;
                } else if go.second == 0 {
                    go.second = go.end;
                }
                if what == "frame" {
                    (go.frames, go.cost, go.most) = (go.frames + 1, go.cost + painted, go.most.max(painted));
                }
                go.slow |= self.pacer.is_slow(now());
            }
        }
        self.pacer.moves((), scene.ui.needs_paint());
        self.samples.push(Sample { what, parts: [micros(t1 - t0), micros(t2 - t1), micros(end - t2 - copy), micros(copy)], pixels });
        self.wait();
    }

    /// Asks for the next frame, or for the time when something is to be done.
    fn wait(&mut self) {
        let Some((_, scene)) = &self.scene else { return };
        // SAFETY: timers, events and messages of ours.
        unsafe {
            if self.frames == Frames::All {
                if scene.ui.needs_paint() && !self.posted {
                    self.posted = true;
                    PostMessageA(self.window, WM_FRAME, 0, 0);
                }
                return;
            }
            if let Some(at) = self.pacer.request(now()) {
                if self.frames == Frames::Blank {
                    AFTER.store(at as u32, Relaxed);
                    WANTED.store(1, Relaxed);
                    SetEvent(ASKED.load(Relaxed));
                } else {
                    // the next of the pictures a monitor of this rate would show
                    let each = 1_000_000 / u64::from(self.hz);
                    let missed = at.saturating_sub(self.picture).div_ceil(each).max(1);
                    let wait = (self.picture + missed * each).saturating_sub(now()).min(1_000_000);
                    timeSetEvent(((wait + 500) / 1000).max(1) as u32, 1, told, 0, 0);
                }
            }
            let ms = match self.pacer.ask(()) {
                Ask::Picture { late } => Some(late),
                Ask::Timer { ms } => Some(ms),
                Ask::Sleep => scene.ui.next_wake().map(|t| t.wrapping_sub(time()).cast_signed().max(1).cast_unsigned()),
            };
            // set again, a timer that repeats would count from here
            if ms != self.timer || !scene.ui.needs_paint() {
                match ms {
                    Some(ms) => _ = SetTimer(self.window, 1, ms, null()),
                    None => _ = KillTimer(self.window, 1),
                }
                self.timer = ms;
            }
        }
    }

    /// A picture of the display, or the timer.
    fn frame(&mut self, told: bool) {
        self.posted = false;
        let at = now();
        let moves = self.scene.as_ref().is_some_and(|s| s.1.ui.needs_paint());
        if self.frames != Frames::All && moves {
            if !(if told { self.pacer.picture(at) } else { self.pacer.timer(at) }) {
                return self.wait();
            }
            while self.pacer.next_window().is_some() {}
            // the clock of ours beats at the rate given
            let each = 1_000_000 / u64::from(self.hz);
            self.picture = if at > self.picture + 4 * each { at } else { self.picture + (at - self.picture + each / 2) / each * each };
        }
        let start = count();
        if self.last_frame != 0 {
            self.intervals.push(micros(start - self.last_frame));
        }
        self.act(|_| Some("frame"));
        self.pacer.end(now());
        self.wait();
        let moves = self.scene.as_ref().is_some_and(|s| s.1.ui.needs_paint());
        self.last_frame = if moves { start } else { 0 };
    }

    fn next_scene(&mut self) {
        self.scene = None;
        let Some(name) = self.todo.pop() else {
            // SAFETY: ends the loop.
            unsafe { PostQuitMessage(0) };
            return;
        };
        let (before, ..) = rt::memory();
        rt::restart_peak();
        let t0 = count();
        let scene = Scene::new(name, &self.theme, SIZE, self.motion, &self.tokens);
        let build = micros(count() - t0);
        self.scene = Some((name, scene));
        self.act(|_| Some("first"));
        let first = self.samples.pop().map_or([0; 4], |s| s.parts);
        self.first = [build, first[0] + first[1], first[2], first[3], micros(count() - t0)];
        let (live, peak, _) = rt::memory();
        _ = write!(self.out, "\r\n== {name}\r\nfirst paint {} ms: build {}, layout {}, paint {}, copy {}; memory {} KB, most {} KB\r\n", self.first[4] / 1000, build / 1000, self.first[1] / 1000, self.first[2] / 1000, self.first[3] / 1000, (live - before) / 1024, (peak - before) / 1024);
        (self.busy, self.busy_frames, self.step, self.last_frame) = (0, 0, 0, 0);
        self.samples.clear();
        self.intervals.clear();
        self.delays.clear();
        self.gone.clear();
        if self.scene.as_ref().is_some_and(|s| s.1.is_of_moves()) {
            // each scene meets a machine that is not known yet
            self.pacer = Pacer::new();
            self.pacer.display(self.frames != Frames::Timer);
            self.pacer.monitor((), Some(self.hz), 0);
        }
        self.started = count();
    }

    fn report(&mut self) {
        let took = micros(count() - self.started);
        let frames = self.samples.iter().filter(|s| s.what == "frame" && s.pixels > 0).count() as u32;
        let share = |busy: u64| micros(busy) / (took / 1000).max(1);
        let tenths = u64::from(frames) * 10_000_000 / u64::from(took);
        _ = write!(self.out, "frames {frames}, {}.{} a second; between them (us) {}\r\nthread (of 1000): all {}, frames {}; wait for an answer (us) {}\r\n", tenths / 10, tenths % 10, stats(&mut self.intervals), share(self.busy), share(self.busy_frames), stats(&mut self.delays));
        for g in &self.gone {
            _ = write!(self.out, "go {}: first {}, second {}, end {}, frames {}, each {}, most {}{}\r\n", g.what, g.first, g.second, g.end, g.frames, g.cost / g.frames.max(1), g.most, if g.slow { ", slow" } else { "" });
        }
        let mut names: Vec<&str> = Vec::new();
        for s in &self.samples {
            if !names.contains(&s.what) {
                names.push(s.what);
            }
        }
        for name in names {
            let of = || self.samples.iter().filter(|s| s.what == name && (name != "frame" || s.pixels > 0));
            let n = of().count();
            if n == 0 {
                continue;
            }
            let mut line = format!("{name}: {n}; all {}", stats(&mut of().map(|s| s.parts.iter().sum()).collect::<Vec<u32>>()));
            for (i, part) in ["input", "layout", "paint", "copy"].iter().enumerate() {
                _ = write!(line, " | {part} {}", stats(&mut of().map(|s| s.parts[i]).collect::<Vec<u32>>()));
            }
            _ = write!(self.out, "{line} | pixels {}\r\n", stats(&mut of().map(|s| s.pixels).collect::<Vec<u32>>()));
        }
    }

    fn message(&mut self, message: u32) -> bool {
        match message {
            WM_STEP => {
                let late = (count() as u32).wrapping_sub(POSTED.load(Relaxed));
                WAITING.store(0, Relaxed);
                if self.scene.is_none() {
                    return true;
                }
                // the first one waited for the screen to be made
                if self.step > 0 {
                    self.delays.push(micros(late.into()));
                }
                let n = self.step;
                self.step += 1;
                let steps = self.scene.as_ref().and_then(|s| s.1.steps()).unwrap_or(self.steps_of_scene);
                if n >= steps {
                    self.report();
                    self.next_scene();
                    return true;
                }
                self.act(|scene| scene.step(n));
            }
            WM_FRAME => self.frame(true),
            WM_TIMER => self.frame(false),
            WM_PAINT => {
                let mut p = PaintStruct::default();
                // SAFETY: the pair of calls around the painting of our window.
                unsafe {
                    BeginPaint(self.window, &mut p);
                    EndPaint(self.window, &p);
                }
                if let Some((_, scene)) = &mut self.scene {
                    // it was covered: only at the start, nothing goes over it
                    scene.ui.activate(true);
                    self.act(|_| Some("exposed"));
                }
            }
            WM_ERASEBKGND => {}
            _ => return false,
        }
        true
    }
}

/// The window has one, used only in its thread.
static mut APP: *mut App = null_mut();

unsafe extern "system" fn procedure(hwnd: Handle, message: u32, w: usize, l: isize) -> isize {
    // SAFETY: set before the window is shown; no function called from
    // `message` sends a message to this window.
    unsafe {
        match APP.as_mut() {
            Some(app) => {
                if app.message(message) {
                    (message == WM_ERASEBKGND).into()
                } else {
                    DefWindowProcA(hwnd, message, w, l)
                }
            }
            None => DefWindowProcA(hwnd, message, w, l),
        }
    }
}

pub fn run(args: &'static str) -> String {
    // the emulator goes to the speed that is measured once it sees the program
    // SAFETY: only waits.
    unsafe { Sleep(4000) };
    let entry = count();
    let value = |key: &str| args.split_whitespace().find_map(|a| a.strip_prefix(key)?.strip_prefix(':'));
    let number = |key: &str, default: u32| value(key).and_then(|v| v.parse().ok()).unwrap_or(default);
    let free = probe::free();
    // SAFETY: calls as published; the application lives until the loop ends.
    unsafe {
        timeBeginPeriod(1);
        let screen = GetDC(0);
        let bits = GetDeviceCaps(screen, 12);
        let mut out = format!("{args}\r\nscreen {} x {}, {bits} bits\r\ntimes in microseconds: median, 95 of 100, largest\r\n", GetDeviceCaps(screen, 8), GetDeviceCaps(screen, 10));
        ReleaseDC(0, screen);
        let frames = match value("frames") {
            Some("timer") => Frames::Timer,
            Some("blank") => Frames::Blank,
            Some("all") => Frames::All,
            _ => Frames::Mm,
        };
        let instance = GetModuleHandleA(null());
        let class = WndClass { style: 0, proc_: procedure, extra: [0; 2], instance, icon: 0, cursor: LoadCursorA(0, 32512), background: 0, menu: null(), name: b"UuiW95\0".as_ptr() };
        RegisterClassA(&class);
        // WS_POPUP, above the others
        let window = CreateWindowExA(8, class.name, b"universal-ui\0".as_ptr(), 0x8000_0000, 8, 8, SIZE.0, SIZE.1, 0, 0, instance, null());
        WINDOW.store(window, Relaxed);
        let hz = number("hz", 60).clamp(1, 1000);
        let strip = number("strip", 64) as usize * 1024;
        let wanted = |n: &&'static str| value("scenes").map_or(ALL.contains(n), |v| v.split('+').any(|v| v == *n || v == "moves" && MOVES.contains(n)));
        let mut todo: Vec<&'static str> = ALL.into_iter().chain(MOVES).chain(MORE).filter(wanted).collect();
        todo.reverse();
        let mut app = App {
            window,
            theme: value("theme").unwrap_or("w9x").into(),
            todo,
            scene: None,
            started: 0,
            step: 0,
            frames,
            pacer: Pacer::new(),
            hz,
            motion: number("motion", 1) != 0,
            hurry: number("hurry", 1) != 0,
            tokens: args.split_whitespace().filter_map(|a| a.strip_prefix("set:")?.split_once('/')).collect(),
            bits: number("bits", if bits == 16 { 16 } else { 32 }) as u16,
            bands: Bands::with(64, strip),
            bands16: Bands::with(64, strip),
            changed: Vec::new(),
            slides: Vec::new(),
            slide: number("slide", 1) != 0,
            steps_of_scene: number("secs", 6) as usize * 20,
            timer: None,
            posted: false,
            picture: 0,
            samples: Vec::new(),
            intervals: Vec::new(),
            last_frame: 0,
            delays: Vec::new(),
            gone: Vec::new(),
            busy: 0,
            busy_frames: 0,
            first: [0; 5],
            out: String::new(),
        };
        app.pacer.display(frames != Frames::Timer);
        app.pacer.monitor((), Some(hz), 0);
        // out of the way of what is measured
        SetCursorPos(799, 0);
        ShowWindow(window, 5);
        SetForegroundWindow(window);
        app.next_scene();
        out.push_str(&format!("from the start of the program to the first paint: {} ms\r\n", micros(count() - entry) / 1000));
        APP = &mut app;
        let mut id = 0;
        if frames == Frames::Blank {
            ASKED.store(CreateEventA(null(), 0, 0, null()), Relaxed);
            CreateThread(null(), 0, display, 0, 0, &mut id);
        }
        let thread = CreateThread(null(), 0, user, 0, 0, &mut id);
        // on time whatever the window does
        SetThreadPriority(thread, 15);
        let mut msg = Msg::default();
        while GetMessageA(&mut msg, 0, 0, 0) > 0 {
            DispatchMessageA(&msg);
        }
        APP = null_mut();
        let (live, _, calls) = rt::memory();
        _ = write!(app.out, "\r\nat the end: {} KB of ours, {calls} requests of memory; free memory went from {} to {} KB\r\n", live / 1024, free / 1024, probe::free() / 1024);
        out + &app.out
    }
}
