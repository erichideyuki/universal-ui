// SPDX-License-Identifier: MPL-2.0

//! The rhythm of what moves by itself. The window is out of the screen and
//! never active.

#![cfg(windows)]

use std::cell::RefCell;
use std::ptr::null;
use std::rc::Rc;
use std::time::{Duration, Instant};

use uui_core::{Extent, Measure, Motion, Paint, Scale, Ui, Widget};
use uui_platform_win32::{Content, Options, Surface};
use uui_testkit::Plain;

#[repr(C)]
#[derive(Default)]
struct Msg {
    hwnd: isize,
    message: u32,
    w: usize,
    l: isize,
    time: u32,
    point: [i32; 2],
}

#[link(name = "user32")]
unsafe extern "system" {
    fn CreateWindowExW(extended: u32, class: *const u16, title: *const u16, style: u32, x: i32, y: i32, w: i32, h: i32, parent: isize, menu: isize, instance: isize, data: *const u8) -> isize;
    fn DestroyWindow(hwnd: isize) -> i32;
    fn PeekMessageW(m: *mut Msg, hwnd: isize, first: u32, last: u32, remove: u32) -> i32;
    fn SetTimer(hwnd: isize, id: usize, milliseconds: u32, f: *const u8) -> usize;
    fn WaitMessage() -> i32;
    fn DispatchMessageW(m: *const Msg) -> isize;
    fn SetWindowPlacement(hwnd: isize, placement: *const Placement) -> i32;
}

/// `WINDOWPLACEMENT`.
#[repr(C)]
struct Placement {
    size: u32,
    flags: u32,
    show: u32,
    minimized: [i32; 2],
    maximized: [i32; 2],
    normal: [i32; 4],
}

/// When each paint was, and the time it was told.
type Log = Rc<RefCell<Vec<(Instant, u32)>>>;

/// It takes `2` to paint, as on a slow machine.
struct Moving(Log, bool, Duration);

impl Widget for Moving {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (40, 40)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let start = Instant::now();
        self.0.borrow_mut().push((start, cx.env.clock));
        while start.elapsed() < self.2 {}
    }
    fn animates(&self) -> bool {
        self.1
    }
}

struct Tree(Ui);

impl Content for Tree {
    fn ui(&mut self) -> &mut Ui {
        &mut self.0
    }
}

/// Runs the messages of the window for a time.
fn run(surface: &Surface, time: Duration) {
    let end = Instant::now() + time;
    let mut m = Msg::default();
    while Instant::now() < end {
        // SAFETY: the messages of this thread.
        unsafe {
            while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 {
                if m.hwnd != surface.handle() || surface.message(m.hwnd, m.message, m.w, m.l).is_none() {
                    DispatchMessageW(&m);
                }
            }
            WaitMessage();
        }
    }
}

#[test]
fn what_moves_follows_the_display() {
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    // SAFETY: a window of this thread, WS_POPUP and WS_VISIBLE, never active.
    let hwnd = unsafe { CreateWindowExW(0x0800_0080, class.as_ptr(), null(), 0x9000_0000, -9000, -8000, 200, 100, 0, 0, 0, null()) };
    let log = Log::default();
    let style = || Box::new(Plain::default());
    let ui = uui_testkit::ui(style(), style(), (200, 100), Moving(log.clone(), true, Duration::ZERO));
    let surface = Surface::attach(hwnd, Box::new(Tree(ui)), Options { child: true, quiet: true, scale: Some(Scale::ratio(1, 1)), ..Options::default() });
    surface.input(|c| c.ui().set_system_motion(true));
    run(&surface, Duration::from_secs(3));
    let seen = log.borrow().clone();
    let mut gaps: Vec<f64> = seen.windows(2).map(|p| (p[1].0 - p[0].0).as_secs_f64() * 1000.0).collect();
    gaps.sort_by(f64::total_cmp);
    let mut steps: Vec<u32> = seen.windows(2).map(|p| p[1].1.wrapping_sub(p[0].1)).collect();
    steps.sort_unstable();
    let at = |share: usize| (gaps[gaps.len() * share / 100], steps[steps.len() * share / 100]);
    println!("{} paints in 3 s; gap and step in ms: p5 {:?}, middle {:?}, p95 {:?}", seen.len(), at(5), at(50), at(95));
    assert!(at(50).0 < 20.0, "a frame every {:.1} ms", at(50).0);
    // it stops when nothing moves
    let root = surface.read(|c| c.ui().root()).unwrap();
    surface.input(|c| c.ui().get_mut::<Moving>(root).unwrap().1 = false);
    let before = log.borrow().len();
    surface.wake();
    let end = Instant::now() + Duration::from_millis(300);
    while Instant::now() < end {
        let mut m = Msg::default();
        // SAFETY: the messages of this thread.
        while unsafe { PeekMessageW(&mut m, hwnd, 0, 0, 1) } != 0 {
            surface.message(m.hwnd, m.message, m.w, m.l);
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(log.borrow().len() <= before + 1, "nothing moves and it paints");
    surface.detach();
    // SAFETY: ours.
    unsafe { DestroyWindow(hwnd) };
}

/// A window out of the screen, never active, or a control in one.
fn window(style: u32, parent: isize) -> isize {
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    let at = if parent == 0 { (-9000, -8000) } else { (0, 0) };
    // SAFETY: a window of this thread.
    unsafe { CreateWindowExW(if parent == 0 { 0x0800_0080 } else { 0 }, class.as_ptr(), null(), style, at.0, at.1, 200, 100, parent, 0, 0, null()) }
}

/// What is busy, whatever the system says of movement.
fn busy(hwnd: isize, told: Option<Rc<dyn Fn()>>) -> (Surface, Log) {
    let log = Log::default();
    let style = || Box::new(Plain::default());
    let mut ui = uui_testkit::ui(style(), style(), (200, 100), Moving(log.clone(), true, Duration::ZERO));
    ui.set_motion(Motion::On);
    (Surface::attach(hwnd, Box::new(Tree(ui)), Options { child: true, quiet: true, scale: Some(Scale::ratio(1, 1)), told, ..Options::default() }), log)
}

/// Runs the messages of all the windows for a time, as a dialog does.
fn run_all(surfaces: &RefCell<Vec<Surface>>, time: Duration) {
    let end = Instant::now() + time;
    let mut m = Msg::default();
    while Instant::now() < end {
        // SAFETY: the messages of this thread.
        while unsafe { PeekMessageW(&mut m, 0, 0, 0, 1) } != 0 {
            let surface = surfaces.borrow().iter().find(|s| s.handle() == m.hwnd).cloned();
            if surface.is_none_or(|s| s.message(m.hwnd, m.message, m.w, m.l).is_none()) {
                // SAFETY: the same.
                unsafe { DispatchMessageW(&m) };
            }
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn end(surfaces: &RefCell<Vec<Surface>>, windows: &[isize]) {
    surfaces.take().iter().for_each(Surface::detach);
    // SAFETY: ours.
    windows.iter().for_each(|w| _ = unsafe { DestroyWindow(*w) });
}

/// A dialog that the program opens when it is told of something.
#[test]
fn what_moves_goes_on_while_the_program_runs_its_messages_and_after() {
    let surfaces: Rc<RefCell<Vec<Surface>>> = Rc::default();
    let windows = [window(0x9000_0000, 0), window(0x9000_0000, 0)];
    let (b, log) = busy(windows[1], None);
    // paints of the other window while the dialog was open, and when it closed
    let seen: Rc<RefCell<Option<(usize, Instant)>>> = Rc::default();
    let told = {
        let (surfaces, log, seen, times) = (surfaces.clone(), log.clone(), seen.clone(), RefCell::new(0));
        move || {
            // far from the start: it is told in a frame
            if times.replace_with(|t| *t + 1) == 20 {
                let before = log.borrow().len();
                run_all(&surfaces, Duration::from_millis(800));
                seen.replace(Some((log.borrow().len() - before, Instant::now())));
            }
        }
    };
    let (a, _) = busy(windows[0], Some(Rc::new(told)));
    surfaces.replace(vec![a.clone(), b.clone()]);
    a.wake();
    b.wake();
    let start = Instant::now();
    while seen.borrow().is_none() && start.elapsed() < Duration::from_secs(5) {
        run_all(&surfaces, Duration::from_millis(20));
    }
    let (during, closed) = seen.take().expect("it was told");
    let before = log.borrow().len();
    run_all(&surfaces, Duration::from_millis(400));
    let after = log.borrow().len() - before;
    let first = log.borrow().get(before).map(|l| l.0 - closed);
    println!("{during} paints in 800 ms of the dialog, {after} in the 400 ms after it, the first {first:?} later");
    end(&surfaces, &windows);
    assert!(during > 15, "{during} paints while the program ran its messages");
    assert!(after > 7, "{after} paints after it");
}

#[test]
fn a_minimised_window_stands_still_and_so_does_what_is_in_it() {
    let top = window(0x9000_0000, 0);
    let control = window(0x5000_0000, top);
    let place = |show| {
        let p = Placement { size: size_of::<Placement>() as u32, flags: 1, show, minimized: [-9000, -8000], maximized: [-9000, -8000], normal: [-9000, -8000, -8800, -7900] };
        // SAFETY: our window; it stays out of the screen and does not become active.
        assert_ne!(unsafe { SetWindowPlacement(top, &p) }, 0);
    };
    let (a, _) = busy(top, None);
    let (b, log) = busy(control, None);
    // told at each frame, painted or not
    let surfaces = RefCell::new(vec![a, b]);
    surfaces.borrow().iter().for_each(Surface::wake);
    let count = |time| {
        let before = log.borrow().len();
        run_all(&surfaces, Duration::from_millis(time));
        log.borrow().len() - before
    };
    let shown = count(500);
    // minimised, and not active
    place(7);
    count(50);
    let minimised = count(1000);
    place(4);
    count(300);
    let again = count(500);
    println!("paints: {shown} in 500 ms, {minimised} in 1 s minimised, {again} in 500 ms after it");
    end(&surfaces, &[control, top]);
    assert!(shown > 10 && again > 10, "{shown} {again}");
    assert!(minimised <= 6, "{minimised} paints in a second with nobody to see them");
}

#[test]
fn what_moves_starts_with_the_first_picture_and_no_input() {
    let hwnd = window(0x9000_0000, 0);
    let (s, log) = busy(hwnd, None);
    // the system asks nothing of a window out of the screen
    s.message(hwnd, 0x0F, 0, 0);
    let surfaces = RefCell::new(vec![s]);
    run_all(&surfaces, Duration::from_millis(500));
    let paints = log.borrow().len();
    end(&surfaces, &[hwnd]);
    assert!(paints > 10, "{paints} paints");
}

/// Four windows that each take 20 ms to paint, on one thread.
#[test]
fn a_slow_machine_still_answers() {
    let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
    // SAFETY: windows of this thread, out of the screen and never active.
    let window = |style: u32| unsafe { CreateWindowExW(0x0800_0080, class.as_ptr(), null(), 0x8000_0000 | style, -9000, -8000, 200, 100, 0, 0, 0, null()) };
    let logs: Vec<Log> = (0..4).map(|_| Log::default()).collect();
    let make = |log: &Log| {
        let style = || Box::new(Plain::default());
        let ui = uui_testkit::ui(style(), style(), (200, 100), Moving(log.clone(), true, Duration::from_millis(20)));
        let surface = Surface::attach(window(0x1000_0000), Box::new(Tree(ui)), Options { child: true, quiet: true, scale: Some(Scale::ratio(1, 1)), ..Options::default() });
        surface.input(|c| c.ui().set_system_motion(true));
        surface
    };
    let mut all: Vec<Option<Surface>> = logs.iter().map(|l| Some(make(l))).collect();
    // a timer comes only when nothing else waits, the input included
    let other = window(0);
    // SAFETY: ours.
    unsafe { SetTimer(other, 7, 50, null()) };
    let (start, mut busy, mut free, mut closed) = (Instant::now(), Duration::ZERO, 0, 0);
    let mut m = Msg::default();
    while start.elapsed() < Duration::from_secs(4) {
        // SAFETY: the messages of this thread.
        unsafe {
            if PeekMessageW(&mut m, 0, 0, 0, 1) == 0 {
                WaitMessage();
                continue;
            }
        }
        let t = Instant::now();
        if m.hwnd == other {
            free += 1;
        } else if let Some(s) = all.iter().flatten().find(|s| s.handle() == m.hwnd) {
            s.message(m.hwnd, m.message, m.w, m.l);
        }
        busy += t.elapsed();
        // windows that go away take nothing from the others
        if start.elapsed() > Duration::from_secs(1 + closed as u64) && closed < 2 {
            let s = all[closed].take().unwrap();
            s.detach();
            // SAFETY: ours.
            unsafe { DestroyWindow(s.handle()) };
            closed += 1;
        }
    }
    let share = busy.as_secs_f64() / 4.0;
    println!("thread busy {:.0} %, {free} timers, paints {:?}", share * 100.0, logs.iter().map(|l| l.borrow().len()).collect::<Vec<_>>());
    assert!(share < 0.65, "what moves took {share} of the thread");
    assert!(free > 20, "only {free} timers came in 4 s");
    let last = logs[3].borrow().last().unwrap().0;
    assert!(last > start + Duration::from_millis(3700), "the ones that stayed stopped");
    for s in all.into_iter().flatten() {
        s.detach();
        // SAFETY: ours.
        unsafe { DestroyWindow(s.handle()) };
    }
    // SAFETY: ours.
    unsafe { DestroyWindow(other) };
}
