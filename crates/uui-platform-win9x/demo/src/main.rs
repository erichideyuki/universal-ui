// SPDX-License-Identifier: MPL-2.0

//! A mail program with our frame and our controls, from Windows 95 on.
//!
//!   mail                    opens it
//!   mail theme:N            in another theme (`mail::THEMES`, from 0)
//!   mail times [theme:N]    does what a person does, by itself, and writes what
//!                           each thing took to MAIL.TXT, where it was started

#![no_std]
#![no_main]
#![windows_subsystem = "windows"]

extern crate alloc;

use alloc::boxed::Box;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use uui_core::{Button, Env, Flex, Mods, Style, Ui};
use uui_platform_win9x::{Options, Stats, Window, arguments, memory, micros, pump, run, write_file};
use uui_text_gdi::Gdi;
use uui_theme_era::{Classic, SevenLike, XpLike};
use uui_theme_material::{Material, Seed};

mod mail;

use mail::{App, QUIT, THEME, THEMES};

fn style(theme: usize) -> Box<dyn Style> {
    match theme {
        0 => Box::new(Material::new(Seed::ALL[0], false)),
        1 => Box::new(Material::dense(Seed::ALL[0], false)),
        2 => Box::new(Classic::w9x()),
        3 => Box::new(Classic::w311()),
        4 => Box::new(XpLike::default()),
        _ => Box::new(SevenLike::default()),
    }
}

fn open(theme: usize) -> Option<(Window, Rc<RefCell<App>>)> {
    let mut ui = Ui::new(Env::new(style(theme), style(theme), Box::<Gdi>::default()), Flex::column());
    let app = Rc::new(RefCell::new(App::build(&mut ui, theme)));
    let frame = app.borrow().frame;
    let (kept, window) = (app.clone(), Rc::new(RefCell::new(None::<Window>)));
    let me = window.clone();
    let handler = move |ui: &mut Ui, event| {
        let mut app = kept.borrow_mut();
        match app.event(ui, event) {
            Some(QUIT) => _ = me.borrow().as_ref().map(Window::close),
            Some(theme) => {
                let theme = (theme - THEME) as usize;
                ui.set_styles(style(theme), style(theme));
                app.change(ui, theme);
            }
            None => {}
        }
    };
    let opened = Window::open(&Options { title: "Correio", size: (960, 680), least: (360, 280), hidden: false }, ui, Some(frame), Box::new(handler))?;
    *window.borrow_mut() = Some(opened.clone());
    Some((opened, app))
}

/// Milliseconds with one place.
fn ms(microseconds: u64) -> String {
    format!("{}.{}", microseconds / 1000, microseconds / 100 % 10)
}

/// Does `act` so many times, and tells the median and the worst time from the input to the screen, and what it was.
fn times(window: &Window, out: &mut String, name: &str, n: usize, act: impl Fn(&mut Ui, usize)) {
    let before = window.stats();
    let mut all: Vec<u64> = (0..n)
        .map(|i| {
            let start = micros();
            window.update(|ui| act(ui, i));
            let took = micros() - start;
            // what moves goes on meanwhile, as with a person
            let end = micros() + 60_000;
            while micros() < end {
                pump();
            }
            took
        })
        .collect();
    all.sort_unstable();
    let (s, n) = (window.stats(), n as u64);
    let each = |a: u64, b: u64| ms((a - b) / n);
    let Stats { layout, paint, copy, moved, pixels, .. } = before;
    *out += &format!(
        "{name} | median {} ms, worst {} ms | each, with what moves after: layout {}, paint {}, copy {}, move {} ms, {} pixels\r\n",
        ms(all[all.len() / 2]), ms(all[all.len() - 1]), each(s.layout, layout), each(s.paint, paint), each(s.copy, copy), each(s.moved, moved), (s.pixels - pixels) / n
    );
}

fn measure(theme: usize) {
    let start = micros();
    let Some((window, app)) = open(theme) else { return };
    let mut out = format!("{}\r\nfrom nothing to the first picture | {} ms\r\n", THEMES[theme], ms(micros() - start));
    let list = app.borrow().list;
    // the middle of row `i` of the list
    let row = move |ui: &Ui, i: usize| {
        let r = ui.rect(list);
        (r[0] + 120, r[1] + 40 + i as i32 * 90)
    };
    times(&window, &mut out, "all painted again", 5, |ui, _| {
        let r = ui.rect(ui.root());
        ui.resize(r[2] - 1, r[3]);
        ui.resize(r[2], r[3]);
        ui.fonts_changed();
    });
    times(&window, &mut out, "the pointer over another mail", 20, |ui, i| {
        let p = row(ui, i % 4);
        ui.pointer_move(p.0, p.1);
    });
    times(&window, &mut out, "another mail opened", 12, |ui, i| {
        let p = row(ui, i % 4);
        ui.pointer_move(p.0, p.1);
        ui.pointer_down(p.0, p.1, 1, Button::Main, Mods::default());
        ui.pointer_up(p.0, p.1);
    });
    times(&window, &mut out, "the list scrolled by a notch", 24, |ui, i| {
        let p = row(ui, 1);
        ui.wheel(p.0, p.1, if i / 6 % 2 == 0 { 60 } else { -60 });
    });
    let at = Cell::new(theme);
    times(&window, &mut out, "another theme", 6, |ui, _| {
        at.set((at.get() + 1) % THEMES.len());
        ui.set_styles(style(at.get()), style(at.get()));
        app.borrow_mut().change(ui, at.get());
    });
    let (live, peak) = memory();
    out += &format!("asked for {} KB, most {} KB\r\n", live / 1024, peak / 1024);
    write_file("MAIL.TXT", out.as_bytes());
    window.close();
    run();
}

#[unsafe(no_mangle)]
pub extern "system" fn entry() -> i32 {
    let args = arguments();
    let theme = args.split_whitespace().find_map(|a| a.strip_prefix("theme:")?.parse().ok()).filter(|t| *t < THEMES.len()).unwrap_or(0);
    if args.split_whitespace().any(|a| a == "times") {
        measure(theme);
    } else if open(theme).is_some() {
        run();
    }
    uui_platform_win9x::exit(0)
}
