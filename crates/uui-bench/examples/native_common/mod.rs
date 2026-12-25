// SPDX-License-Identifier: MPL-2.0

//! What both sides of the comparison share: the scenes, the window off every screen, the clock and
//! the proof that something was drawn.

use std::ptr::{null, null_mut};
use std::time::Instant;

pub mod sys;
use sys::*;

/// Size of the window of the form, and of that of a list.
pub const FORM: (i32, i32) = (900, 660);
pub const LIST: (i32, i32) = (420, 420);
/// Rows of what scrolls.
pub const ROWS: usize = 500;
/// Nodes at the root of the tree, all open: the others are their children.
pub const ROOTS: usize = 25;
pub const COLUMNS: [(&str, i32); 4] = [("Name", 130), ("Kind", 90), ("Size", 70), ("Date", 90)];
pub const CITIES: [&str; 6] = ["Curitiba", "Fortaleza", "Manaus", "Porto Alegre", "Recife", "Salvador"];

pub fn row(i: usize) -> String {
    format!("Row number {i}")
}

pub fn cell(i: usize, column: usize) -> String {
    match column {
        0 => format!("File {i}.txt"),
        1 => "Text".into(),
        2 => format!("{} KB", i * 7 % 900),
        _ => format!("{}/12/2026", i % 28 + 1),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Form,
    List,
    Table,
    Tree,
}

impl Screen {
    pub fn size(self) -> (i32, i32) {
        if self == Screen::Form { FORM } else { LIST }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Nothing at all: what the measure itself costs.
    Nothing,
    /// The window asks for all of it.
    Whole,
    Press,
    Release,
    Toggle,
    Type,
    Progress,
    /// The list of a combo box, as it is opened: only to be painted in memory, because the system slides it.
    Open,
    /// The same list, shown at once.
    Show,
    Wheel,
}

/// Each scene: its name, its window, what is done and how many times.
pub const SCENES: [(&str, Screen, Act, usize); 11] = [
    ("nothing", Screen::Form, Act::Nothing, 100),
    ("form again", Screen::Form, Act::Whole, 60),
    ("button pressed", Screen::Form, Act::Press, 80),
    ("button released", Screen::Form, Act::Release, 80),
    ("check toggled", Screen::Form, Act::Toggle, 80),
    ("letter typed", Screen::Form, Act::Type, 60),
    ("progress", Screen::Form, Act::Progress, 80),
    ("list shown", Screen::Form, Act::Show, 40),
    ("wheel, list", Screen::List, Act::Wheel, 80),
    ("wheel, table", Screen::Table, Act::Wheel, 80),
    ("wheel, tree", Screen::Tree, Act::Wheel, 80),
];

/// What is painted alone into an image in memory.
pub const PARTS: [(&str, Screen, Act); 9] = [
    ("form", Screen::Form, Act::Whole),
    ("button", Screen::Form, Act::Press),
    ("check", Screen::Form, Act::Toggle),
    ("field", Screen::Form, Act::Type),
    ("progress", Screen::Form, Act::Progress),
    ("combo list", Screen::Form, Act::Open),
    ("list", Screen::List, Act::Whole),
    ("table", Screen::Table, Act::Whole),
    ("tree", Screen::Tree, Act::Whole),
];

/// One of the two sides.
pub trait Side {
    /// Makes a window with all of it, shown and not painted yet.
    fn open(&mut self, what: Screen) -> Handle;
    fn close(&mut self);
    /// What comes before an act and is not counted.
    fn before(&mut self, act: Act, i: usize);
    /// The input.
    fn act(&mut self, act: Act, i: usize);
    /// The window where it is seen, when it is not the main one.
    fn popup(&self) -> Option<Handle> {
        None
    }
    /// Paints one thing on a DC of 32 bits, its corner at 0, 0.
    fn print(&mut self, act: Act, dc: Handle);
    /// The size of that thing.
    fn part(&mut self, act: Act) -> (i32, i32);
    /// Pixels the last act asked to be painted and moved, when they can be known.
    fn asked(&mut self, _: Act, _: usize) -> Option<(u64, u64)> {
        None
    }
}

/// A place off every screen.
pub fn away() -> (i32, i32) {
    // SAFETY: only asks. `SM_XVIRTUALSCREEN`, `SM_YVIRTUALSCREEN`, `SM_CXVIRTUALSCREEN`
    unsafe { (GetSystemMetrics(76) + GetSystemMetrics(78) + 300, GetSystemMetrics(77) + 100) }
}

/// A window without a frame, off every screen, that is never active.
///
/// It is a layered one because of the measure: the system draws nothing of a plain window that is on
/// no screen (measured: no pixel changes and the times are too short), and all of a layered one.
pub fn window(class: &str, procedure: Procedure, size: (i32, i32), background: Handle) -> Handle {
    let name = wide(class);
    let (x, y) = away();
    // SAFETY: a class and a window of this thread, whose strings live until after the calls.
    unsafe {
        RegisterClassW(&Class { style: 0, procedure, extra: [0; 2], instance: module(), icon: 0, cursor: 0, background, menu: null(), name: name.as_ptr() });
        // WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_LAYERED | WS_EX_TRANSPARENT, WS_POPUP
        let hwnd = CreateWindowExW(0x0808_00A0, name.as_ptr(), null(), 0x8000_0000, x, y, size.0, size.1, 0, 0, module(), null());
        assert_ne!(hwnd, 0);
        SetLayeredWindowAttributes(hwnd, 0, 0, 2);
        hwnd
    }
}

/// The messages that wait.
pub fn drain() {
    let mut m = Msg::default();
    // SAFETY: the messages of this thread.
    unsafe {
        while PeekMessageW(&mut m, 0, 0, 0, 1) != 0 {
            TranslateMessage(&m);
            DispatchMessageW(&m);
        }
    }
}

/// An image in memory of 32 bits.
pub struct Image {
    pub dc: Handle,
    bitmap: Handle,
    old: Handle,
    bits: *mut u32,
    pub size: (i32, i32),
}

impl Image {
    pub fn new(size: (i32, i32)) -> Image {
        let mut bits = null_mut();
        // SAFETY: objects made here and gone in `drop`.
        unsafe {
            let dc = CreateCompatibleDC(0);
            let bitmap = CreateDIBSection(dc, &Info::new(size.0, size.1), 0, &mut bits, 0, 0);
            assert!(bitmap != 0 && !bits.is_null());
            Image { dc, bitmap, old: SelectObject(dc, bitmap), bits, size }
        }
    }

    pub fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: as many pixels as asked, and GDI is done with them.
        unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.size.0 * self.size.1) as usize)
        }
    }

    fn take(&mut self) -> Vec<u32> {
        self.pixels().iter().map(|p| p & 0x00FF_FFFF).collect()
    }
}

impl Drop for Image {
    fn drop(&mut self) {
        // SAFETY: the objects made in `new`.
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

/// What a window has now, with its children.
pub fn seen(hwnd: Handle) -> (Vec<u32>, (i32, i32)) {
    let mut r = [0; 4];
    // SAFETY: writes one rectangle.
    unsafe { GetWindowRect(hwnd, &mut r) };
    let size = (r[2] - r[0], r[3] - r[1]);
    let mut image = Image::new(size);
    // SAFETY: the DC of a window of ours, given back.
    unsafe {
        let dc = GetDC(hwnd);
        BitBlt(image.dc, 0, 0, size.0, size.1, dc, 0, 0, 0x00CC_0020);
        ReleaseDC(hwnd, dc);
    }
    (image.take(), size)
}

/// Writes a picture to look at; never inside the repository.
pub fn save(file: &str, pixels: &[u32], size: (i32, i32)) {
    let bytes = 54 + pixels.len() * 4;
    let mut out = b"BM".to_vec();
    for v in [bytes as u32, 0, 54, 40, size.0 as u32, -size.1 as u32, 32 << 16 | 1, 0, 0, 0, 0, 0, 0] {
        out.extend(v.to_le_bytes());
    }
    out.extend(pixels.iter().flat_map(|p| p.to_le_bytes()));
    std::fs::write(file, out).expect("the picture");
}

fn cycles() -> u64 {
    let mut n = 0;
    // SAFETY: writes one number.
    unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut n) };
    n
}

/// Cycles of the processor in a microsecond, while this thread runs alone.
fn rate() -> f64 {
    let mut best = f64::MAX;
    for _ in 0..5 {
        let (t, c) = (Instant::now(), cycles());
        while t.elapsed().as_micros() < 4000 {
            std::hint::spin_loop();
        }
        // the fewest cycles are of a turn that something else took; the most, of a whole one
        let one = t.elapsed().as_secs_f64() * 1e6 / (cycles() - c) as f64;
        best = best.min(one);
    }
    1.0 / best
}

pub fn middle(all: &mut [f64], of: usize) -> f64 {
    all.sort_by(f64::total_cmp);
    all[(all.len() * of / 100).min(all.len() - 1)]
}

/// Everything asked was drawn: the paints that wait, and what GDI keeps for later.
pub fn finish(hwnd: Handle, fence: bool) {
    // SAFETY: our window.
    unsafe {
        // RDW_UPDATENOW | RDW_ALLCHILDREN
        RedrawWindow(hwnd, null(), 0, 0x180);
        GdiFlush();
        if fence {
            // a pixel cannot be told before what was drawn there is
            let dc = GetDC(hwnd);
            std::hint::black_box(GetPixel(dc, 0, 0));
            ReleaseDC(hwnd, dc);
        }
    }
}

/// A line of the results: the driver reads it.
fn tell(way: &str, name: &str, mut wall: Vec<f64>, cpu: Vec<f64>, more: &str) {
    let n = wall.len();
    let cpu = cpu.iter().sum::<f64>() / n as f64;
    println!("{way}\t{name}\t{:.2}\t{:.2}\t{cpu:.2}\t{more}", middle(&mut wall, 50), middle(&mut wall, 10));
}

/// The conditions of a measure, the same for both sides. Called before anything that may make a window.
///
/// - Windows slows down and speeds up again the processes that are not in front, and these never are:
///   that is turned off, as for the program the user is in. `UUI_ECO=1` asks for the slow state instead.
/// - `UUI_DESKTOP=user` measures on the desktop of the user. Otherwise it is on a desktop of its own, that is
///   never shown and where no other program watches the windows: on that of the user each message of a
///   native control may cost more than what it draws.
pub fn settle() {
    let on = |name: &str, value: &str| std::env::var(name).is_ok_and(|v| v == value);
    // SAFETY: only this process and this thread, which has no window yet.
    unsafe {
        // HIGH_PRIORITY_CLASS, for the seconds of a run: the builds of others do not take turns with it
        SetPriorityClass(GetCurrentProcess(), 0x80);
        // ProcessPowerThrottling: version 1, PROCESS_POWER_THROTTLING_EXECUTION_SPEED
        assert_ne!(SetProcessInformation(GetCurrentProcess(), 4, &[1, 1, u32::from(on("UUI_ECO", "1"))], 12), 0, "the speed of the process");
        if let Some(mask) = std::env::var("UUI_CPUS").ok().and_then(|m| usize::from_str_radix(&m, 16).ok()) {
            SetProcessAffinityMask(GetCurrentProcess(), mask);
        }
        if !on("UUI_DESKTOP", "user") {
            // GENERIC_ALL; it is gone with the last program in it
            let desktop = CreateDesktopW(wide("uui-bench").as_ptr(), null(), null(), 0, 0x1000_0000, null());
            assert_ne!(desktop, 0, "a desktop");
            assert_ne!(SetThreadDesktop(desktop), 0, "the desktop of this thread");
        }
    }
}

/// This program is never the one the user is in.
fn check(hwnd: Handle) {
    // SAFETY: only asks.
    assert_ne!(unsafe { GetForegroundWindow() }, hwnd, "the window took the front");
}

/// Runs what the arguments ask, for one side.
pub fn main(side: &mut dyn Side, ways: &[&str], pictures: Option<&str>) {
    if ways.contains(&"start") {
        start(side);
        return;
    }
    let rate = rate();
    for way in ways {
        match *way {
            "memory" => memory(side, rate, pictures),
            way => on_window(side, way, way == "fence", rate, pictures),
        }
    }
}

fn on_window(side: &mut dyn Side, way: &str, fence: bool, rate: f64, pictures: Option<&str>) {
    let (mut wall, mut cpu) = (Vec::new(), Vec::new());
    for _ in 0..12 {
        drain();
        let (t, c) = (Instant::now(), cycles());
        let hwnd = side.open(Screen::Form);
        finish(hwnd, fence);
        wall.push(t.elapsed().as_secs_f64() * 1e6);
        cpu.push((cycles() - c) as f64 / rate);
        check(hwnd);
        side.close();
    }
    tell(way, "first paint", wall, cpu, "-\t-\t-");
    let mut last = None;
    let mut hwnd = 0;
    for (name, screen, act, times) in SCENES {
        if last != Some(screen) {
            if last.is_some() {
                side.close();
            }
            hwnd = side.open(screen);
            finish(hwnd, false);
            last = Some(screen);
        }
        let (mut wall, mut cpu) = (Vec::new(), Vec::new());
        // the first ones bring the focus and the pieces that are kept
        for i in 0..times + 4 {
            side.before(act, i);
            drain();
            finish(hwnd, false);
            let (t, c) = (Instant::now(), cycles());
            side.act(act, i);
            finish(hwnd, fence);
            if i >= 4 {
                wall.push(t.elapsed().as_secs_f64() * 1e6);
                cpu.push((cycles() - c) as f64 / rate);
            }
            check(hwnd);
        }
        // once more, to see what changed
        let i = times + 4;
        side.before(act, i);
        drain();
        finish(hwnd, false);
        let shown = |side: &dyn Side| side.popup().map_or_else(|| seen(hwnd), seen);
        if act == Act::Whole {
            // black first: only what is painted again comes back
            let (_, size) = seen(hwnd);
            // SAFETY: the DC of our window, given back.
            unsafe {
                let dc = GetDC(hwnd);
                BitBlt(dc, 0, 0, size.0, size.1, 0, 0, 0, 0x42);
                ReleaseDC(hwnd, dc);
            }
        }
        let old = shown(side);
        side.act(act, i);
        finish(hwnd, false);
        let new = shown(side);
        let changed = if matches!(act, Act::Open | Act::Show) && side.popup().is_some() {
            // the list is a window of its own, that had nothing
            new.0.iter().filter(|p| **p != 0).count()
        } else if old.1 == new.1 { old.0.iter().zip(&new.0).filter(|(a, b)| a != b).count() } else { new.0.len() };
        // and what a change that moves by itself still brings, when somebody looks at the pictures
        let until = Instant::now();
        while pictures.is_some() && until.elapsed().as_millis() < 400 {
            drain();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        finish(hwnd, false);
        let end = shown(side);
        let later = if end.1 == new.1 { end.0.iter().zip(&new.0).filter(|(a, b)| a != b).count() } else { end.0.len() };
        if let Some(folder) = pictures {
            save(&format!("{folder}/{}.bmp", name.replace([' ', ','], "-")), &end.0, end.1);
        }
        side.before(act, i + 1);
        let asked = side.asked(act, i + 1).map_or("-".to_owned(), |(painted, moved)| if moved > 0 { format!("{painted}+{moved}") } else { painted.to_string() });
        tell(way, name, wall, cpu, &format!("{changed}\t{later}\t{asked}"));
    }
    side.close();
}

fn memory(side: &mut dyn Side, rate: f64, pictures: Option<&str>) {
    let mut last = None;
    for (name, screen, act) in PARTS {
        if last != Some(screen) {
            if last.is_some() {
                side.close();
            }
            finish(side.open(screen), false);
            drain();
            last = Some(screen);
        }
        let size = side.part(act);
        let mut image = Image::new(size);
        let (mut wall, mut cpu) = (Vec::new(), Vec::new());
        for i in 0..70 {
            image.pixels().fill(0x0012_3456);
            let (t, c) = (Instant::now(), cycles());
            side.print(act, image.dc);
            // SAFETY: waits for what was drawn.
            unsafe { GdiFlush() };
            if i >= 10 {
                wall.push(t.elapsed().as_secs_f64() * 1e6);
                cpu.push((cycles() - c) as f64 / rate);
            }
        }
        let pixels = image.take();
        // a colour that nobody uses was there before
        let painted = pixels.iter().filter(|p| **p != 0x0012_3456).count();
        if let Some(folder) = pictures {
            save(&format!("{folder}/memory-{}.bmp", name.replace(' ', "-")), &pixels, size);
        }
        tell("memory", name, wall, cpu, &format!("{painted}\t0\t{}", size.0 * size.1));
    }
    side.close();
}

/// From the start of the process to the first picture, and what the process has then.
fn start(side: &mut dyn Side) {
    let hwnd = side.open(Screen::Form);
    finish(hwnd, false);
    let (mut now, mut times) = (0, [0u64; 4]);
    let mut memory = Memory { size: size_of::<Memory>() as u32, ..Memory::default() };
    // SAFETY: writes the numbers it was given room for.
    unsafe {
        GetSystemTimePreciseAsFileTime(&mut now);
        let [created, ended, kernel, user] = &mut times;
        GetProcessTimes(GetCurrentProcess(), created, ended, kernel, user);
        K32GetProcessMemoryInfo(GetCurrentProcess(), &mut memory, size_of::<Memory>() as u32);
        let (gdi, objects) = (GetGuiResources(GetCurrentProcess(), 0), GetGuiResources(GetCurrentProcess(), 1));
        println!("start\t{:.2}\t{}\t{}\t{gdi}\t{objects}", (now - times[0]) as f64 / 1e4, memory.counts[8] / 1024, memory.counts[1] / 1024);
    }
    check(hwnd);
    side.close();
}
