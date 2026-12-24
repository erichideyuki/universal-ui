// SPDX-License-Identifier: MPL-2.0

//! Measures the engine on a real Windows 95 (README.md).
//!
//!   w95 probe                      what the system tells and lets do
//!   w95 modes                      the rates of the modes of DirectDraw
//!   w95 mode WIDTH HEIGHT BITS HZ [1]  changes the mode of the display; 0 is
//!                                  the rate of the driver; 1 starts Windows
//!                                  again in it, for another number of colours
//!   w95 KEY:VALUE...               the scenes; `app.rs` says the keys
//!
//! The report goes to `A:\OUT.TXT`.

#![no_std]
#![no_main]
#![windows_subsystem = "windows"]

extern crate alloc;

use alloc::format;
use alloc::string::String;

mod app;
mod probe;
mod rt;
mod scenes;
mod sys;

/// Microseconds of some counts.
pub fn micros(counts: u64) -> u32 {
    (counts * 1_000_000 / sys::frequency()) as u32
}

/// Median, 95 of 100 and the largest.
pub fn stats(all: &mut [u32]) -> String {
    if all.is_empty() {
        return "-".into();
    }
    all.sort_unstable();
    let n = all.len();
    format!("{}, {}, {}", all[n / 2], all[(n * 95 / 100).min(n - 1)], all[n - 1])
}

fn mode(args: &str) -> String {
    let mut n = args.split_whitespace().skip(1).filter_map(|a| a.parse::<u32>().ok());
    let mut mode = sys::DevMode::new();
    (mode.width, mode.height, mode.bits, mode.hertz) = (n.next().unwrap_or(800), n.next().unwrap_or(600), n.next().unwrap_or(16), n.next().unwrap_or(0));
    let restart = n.next() == Some(1);
    let answer = mode.enter(restart);
    if restart {
        // SAFETY: 2 is to start again.
        unsafe { sys::ExitWindowsEx(2, 0) };
    }
    format!("{args}: answer {answer}\r\n")
}

#[unsafe(no_mangle)]
pub extern "system" fn entry() -> ! {
    let args = sys::arguments().trim();
    let report = match args.split_whitespace().next() {
        Some("probe") => probe::run(),
        Some("modes") => probe::modes(),
        Some("mode") => mode(args),
        _ => app::run(args),
    };
    // SAFETY: the name ends in zero.
    unsafe {
        sys::write_file(b"A:\\OUT.TXT\0", report.as_bytes());
        sys::ExitProcess(0)
    }
}
