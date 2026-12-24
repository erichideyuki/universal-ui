// SPDX-License-Identifier: MPL-2.0

//! What a program can know and do here: the clocks, the timers, the rate of the
//! monitor, the functions for text, and what a copy to the screen costs.

use alloc::string::String;
use alloc::vec::Vec;
use alloc::{format, vec};
use core::ffi::c_void;
use core::fmt::Write as _;
use core::ptr::{null, null_mut};
use core::sync::atomic::{AtomicU32, Ordering::Relaxed};

use crate::sys::*;
use crate::{micros, stats};

/// The steps a clock takes, in microseconds of the counter: the smallest and
/// the median of some.
fn steps(clock: impl Fn() -> u32) -> String {
    let mut all = Vec::new();
    let mut last = clock();
    while clock() == last {}
    last = clock();
    let mut at = count();
    let end = at + frequency();
    while all.len() < 40 && count() < end {
        let now = clock();
        if now != last {
            let t = count();
            all.push(micros(t - at));
            (at, last) = (t, now);
        }
    }
    stats(&mut all)
}

static RUNG: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn ring(_: u32, _: u32, _: usize, _: usize, _: usize) {
    RUNG.fetch_add(1, Relaxed);
}

/// Time between the messages of a timer asked for every `ms`.
fn timer(ms: u32) -> String {
    let mut all = Vec::new();
    // SAFETY: a timer of the thread, and its messages.
    unsafe {
        let id = SetTimer(0, 0, ms, null());
        let mut msg = Msg::default();
        GetMessageA(&mut msg, 0, 0x113, 0x113);
        let mut at = count();
        for _ in 0..30 {
            GetMessageA(&mut msg, 0, 0x113, 0x113);
            let t = count();
            all.push(micros(t - at));
            at = t;
        }
        KillTimer(0, id);
    }
    stats(&mut all)
}

fn each(times: usize, mut f: impl FnMut()) -> String {
    let mut all: Vec<u32> = (0..times)
        .map(|_| {
            let t = count();
            f();
            micros(count() - t)
        })
        .collect();
    stats(&mut all)
}

pub fn run() -> String {
    let mut out = String::new();
    macro_rules! say { ($($t:tt)*) => { _ = write!(out, "{}\r\n", format!($($t)*)) } }
    // SAFETY: calls as published, on objects made here.
    unsafe {
        say!("times in microseconds: median, 95 of 100, largest");
        say!("version {:08x}, divisions right {}", GetVersion(), crate::rt::divisions_are_right());
        say!("counter {} per second; two reads {}", frequency(), each(200, || _ = count()));
        say!("GetTickCount step {}", steps(|| GetTickCount()));
        say!("timeGetTime step {}", steps(|| timeGetTime()));
        for ms in [1, 10, 16, 20, 33, 50] {
            say!("SetTimer {ms}: {}", timer(ms));
        }
        for ms in [1, 5, 10, 16] {
            say!("Sleep {ms}: {}", each(30, || Sleep(ms)));
        }
        timeBeginPeriod(1);
        say!("after timeBeginPeriod(1): SetTimer 10 {}, Sleep 1 {}, Sleep 10 {}, timeGetTime step {}", timer(10), each(30, || Sleep(1)), each(30, || Sleep(10)), steps(|| timeGetTime()));
        for ms in [5, 10, 16] {
            RUNG.store(0, Relaxed);
            let t = count();
            let id = timeSetEvent(ms, 1, ring, 0, 1);
            Sleep(1000);
            timeKillEvent(id);
            say!("timeSetEvent every {ms}: {} calls in {} us", RUNG.load(Relaxed), micros(count() - t));
        }

        let screen = GetDC(0);
        say!("screen {} x {}, {} bits, VREFRESH {}, RASTERCAPS {:x}", GetDeviceCaps(screen, 8), GetDeviceCaps(screen, 10), GetDeviceCaps(screen, 12), GetDeviceCaps(screen, 116), GetDeviceCaps(screen, 38));
        let mut mode = DevMode::new();
        say!("EnumDisplaySettings current: {} -> {} x {} x {} at {}", EnumDisplaySettingsA(null(), u32::MAX, &mut mode), mode.width, mode.height, mode.bits, mode.hertz);
        let mut line = String::from("modes:");
        for i in 0.. {
            let mut mode = DevMode::new();
            if EnumDisplaySettingsA(null(), i, &mut mode) == 0 {
                break;
            }
            _ = write!(line, " {}x{}x{}@{}", mode.width, mode.height, mode.bits, mode.hertz);
        }
        say!("{line}");

        let before = free();
        let t = count();
        match DirectDraw::new() {
            None => say!("DirectDraw: not there"),
            Some(dd) => {
                say!("DirectDraw made in {} us, {} KB less free", micros(count() - t), before.saturating_sub(free()) / 1024);
                let (r, hz) = dd.frequency();
                say!("GetMonitorFrequency {r:08x}: {hz}");
                let (r, line) = dd.line();
                say!("GetScanLine {r:08x}: {line}");
                let r = dd.wait();
                // the thread that waits takes the processor or not
                let (mut worst, mut last, mut wraps) = (0, 0, 0);
                let t = count();
                for _ in 0..2000 {
                    let line = dd.line().1;
                    worst = worst.max(line);
                    wraps += u32::from(line < last);
                    last = line;
                }
                say!("GetScanLine 2000 times: {} us, highest {worst}, {wraps} turns", micros(count() - t));
                say!("WaitForVerticalBlank {r:08x}: {}", each(60, || _ = dd.wait()));
                say!("the processor left while it waits: {}", left(dd));
            }
        }

        // text: which functions of the wide family answer
        let name: Vec<u16> = "MS Sans Serif\0".encode_utf16().collect();
        let dc = CreateCompatibleDC(screen);
        SetLastError(0);
        let font = CreateFontW(-11, 0, 0, 0, 400, 0, 0, 0, 1, 0, 0, 0, 0x22, name.as_ptr());
        say!("CreateFontW {font:x}, error {}", GetLastError());
        let mut tm = [0; 16];
        SetLastError(0);
        say!("GetTextMetricsW {}, height {}, error {}", GetTextMetricsW(dc, &mut tm), tm[0], GetLastError());
        let mut face = [0u16; 32];
        SetLastError(0);
        say!("GetTextFaceW {}, error {}", GetTextFaceW(dc, 32, face.as_mut_ptr()), GetLastError());
        let mut size = [0; 2];
        let text: Vec<u16> = "Wide \u{e9} \u{416}".encode_utf16().collect();
        say!("GetTextExtentPoint32W {}: {size:?}", GetTextExtentPoint32W(dc, text.as_ptr(), text.len() as i32, &mut size));
        say!("  the size: {size:?}; TextOutW {}", TextOutW(dc, 0, 0, text.as_ptr(), text.len() as i32));

        // the copy of a strip to the screen
        let (w, h) = (640i32, 32i32);
        for bits in [32u16, 16, 24] {
            let stride = (w as usize * bits as usize / 8).next_multiple_of(4);
            let pixels = vec![0x55u8; stride * h as usize];
            let info = BitmapInfo::new(w, h, bits);
            let direct = each(40, || {
                SetDIBitsToDevice(screen, 0, 0, w as u32, h as u32, 0, 0, 0, h as u32, pixels.as_ptr().cast(), &info, 0);
                GdiFlush();
            });
            let mut memory: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(screen, &info, 0, &mut memory, 0, 0);
            let mut section = String::from("none");
            if bitmap != 0 {
                let old = SelectObject(dc, bitmap);
                section = each(40, || {
                    BitBlt(screen, 0, 0, w, h, dc, 0, 0, 0x00CC_0020);
                    GdiFlush();
                });
                SelectObject(dc, old);
                DeleteObject(bitmap);
            }
            say!("copy {w} x {h} of {bits} bits: SetDIBitsToDevice {direct}; section and BitBlt {section}");
        }
        say!("move 700 x 440 within the screen by 48 rows (a scroll): {}", each(20, || {
            BitBlt(screen, 0, 0, 700, 440, screen, 0, 48, 0x00CC_0020);
            GdiFlush();
        }));
        if GetDeviceCaps(screen, 12) == 8 {
            // the numbers of the colours of the screen, with nothing to convert
            let pixels = vec![0x55u8; (w * h) as usize];
            let info = Indexed::new(w, h);
            say!("copy {w} x {h} of 8 bits, with the numbers of the screen: {}", each(40, || {
                SetDIBitsToDevice(screen, 0, 0, w as u32, h as u32, 0, 0, 0, h as u32, pixels.as_ptr().cast(), (&raw const info).cast(), 1);
                GdiFlush();
            }));
        }
        DeleteDC(dc);
        DeleteObject(font);
        ReleaseDC(0, screen);
    }
    out
}

/// The rates of the modes of DirectDraw, which take the whole screen.
pub fn modes() -> String {
    let mut out = String::new();
    let Some(dd) = DirectDraw::new() else { return "no DirectDraw\r\n".into() };
    macro_rules! say { ($($t:tt)*) => { _ = write!(out, "{}\r\n", format!($($t)*)) } }
    // SAFETY: a window made here and given back.
    unsafe {
        let window = CreateWindowExA(8, b"STATIC\0".as_ptr(), b"\0".as_ptr(), 0x9000_0000, 0, 0, 100, 100, 0, 0, 0, null());
        for (w, h, bits) in [(320, 200, 8), (320, 240, 8), (640, 400, 8), (640, 400, 16), (640, 480, 16), (800, 600, 16)] {
            let r = dd.enter(window, w, h, bits);
            if r >= 0 {
                say!("DirectDraw mode {w} x {h} x {bits}: a picture every {}, GetMonitorFrequency {:?}", each(60, || _ = dd.wait()), dd.frequency());
            } else {
                say!("DirectDraw mode {w} x {h} x {bits}: {r:08x}");
            }
        }
        dd.leave();
        DestroyWindow(window);
    }
    out
}

/// Free physical memory in bytes.
pub fn free() -> u32 {
    let mut s = [0u32; 8];
    s[0] = 32;
    // SAFETY: the structure is eight numbers, the first its size.
    unsafe { GlobalMemoryStatus(&mut s) };
    s[3]
}

static WORK: AtomicU32 = AtomicU32::new(0);
static STOP: AtomicU32 = AtomicU32::new(0);

unsafe extern "system" fn work(_: usize) -> u32 {
    while STOP.load(Relaxed) == 0 {
        WORK.fetch_add(1, Relaxed);
    }
    0
}

/// How much another thread gets done while this one waits for the display,
/// against while it sleeps.
fn left(dd: DirectDraw) -> String {
    // SAFETY: a thread that only counts, until told to stop.
    unsafe {
        // the 95 asks for a place for the number
        let mut id = 0;
        let thread = CreateThread(null(), 0, work, 0, 0, &mut id);
        SetThreadPriority(thread, -1);
        let rate = |f: &mut dyn FnMut()| {
            let (n, t) = (WORK.load(Relaxed), count());
            f();
            (WORK.load(Relaxed) - n) / (micros(count() - t) / 1000).max(1)
        };
        let asleep = rate(&mut || Sleep(1000));
        let waiting = rate(&mut || (0..60).for_each(|_| _ = dd.wait()));
        STOP.store(1, Relaxed);
        Sleep(50);
        CloseHandle(thread);
        format!("{waiting} of {asleep} turns a millisecond")
    }
}
