// SPDX-License-Identifier: MPL-2.0

//! Moments of an example after some input, side by side in a PNG:
//!   cargo run --release -p uui-docs --example film -- FILE THEME EXAMPLE STEP... [every=40] [frames=8] [scale=100] [dark=1] [crop=x,y,w,h] [size=w,h] [fonts=1]
//!
//! `THEME` is one of the page, or `lively`, the plain one where everything moves.
//! A step is `move:x,y`, `down:x,y`, `up:x,y`, `click:x,y`, `right:x,y`, `key:Down`, `ctrl:F1`, `wait:ms`
//! or `film`: what comes before it settles, and what comes after it is filmed;
//! without it, the last step is. Positions are in logical pixels. `fonts=1` writes with the fonts of Windows, and not with blocks.

use uui_core::{Button, ColorRole, Env, Flex, Key, Mods, Scale, Style, Ui, UiEvent};
use uui_docs::{Choice, EXAMPLES, THEMES, make};
use uui_render_soft::Pixels;
use uui_testkit::{Lively, Shot, png};

type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

struct Film {
    ui: Ui,
    handler: Handler,
    size: (i32, i32),
    pixels: Vec<u32>,
    clock: u32,
}

impl Film {
    fn after(&mut self, ms: u32) {
        self.clock += ms;
        self.ui.tick(self.clock);
        while let Some(event) = self.ui.poll() {
            (self.handler)(&mut self.ui, event);
        }
        let back = self.ui.env.style.color(ColorRole::Window);
        for r in self.ui.take_damage() {
            let mut t = Pixels::new(&mut self.pixels, self.size.0, self.size.1);
            uui_core::Target::set_clip(&mut t, r);
            uui_core::Target::fill(&mut t, r, back);
            self.ui.paint(&mut t);
        }
    }

    fn step(&mut self, step: &str, scale: Scale) {
        let (what, rest) = step.split_once(':').unwrap_or((step, ""));
        let at = || {
            let (x, y) = rest.split_once(',').expect("x,y");
            (scale.px(x.parse().unwrap()), scale.px(y.parse().unwrap()))
        };
        match what {
            "move" => self.ui.pointer_move(at().0, at().1),
            "down" => self.ui.pointer_down(at().0, at().1, 1, Button::Main, Mods::default()),
            "up" => self.ui.pointer_up(at().0, at().1),
            "click" => {
                self.step(&format!("down:{rest}"), scale);
                self.step(&format!("up:{rest}"), scale);
            }
            "right" => self.ui.pointer_down(at().0, at().1, 1, Button::Secondary, Mods::default()),
            "ctrl" => {
                let number = rest.strip_prefix('F').expect("F1 to F12").parse().unwrap();
                self.ui.key(Key::Function(number), Mods { ctrl: true, ..Mods::default() });
            }
            "wait" => self.after(rest.parse().unwrap()),
            "key" => {
                let keys = [Key::Tab, Key::Enter, Key::Space, Key::Escape, Key::Up, Key::Down, Key::Left, Key::Right, Key::Home, Key::End];
                let key = keys.into_iter().find(|k| format!("{k:?}") == rest).expect("a key");
                self.ui.key(key, Mods::default());
            }
            _ => panic!("{step} is not a step"),
        }
    }
}

fn text(real: bool) -> Box<dyn uui_text::TextEngine> {
    #[cfg(windows)]
    if real {
        return Box::new(uui_text_gdi::Gdi::default());
    }
    let _ = real;
    Box::<uui_text_web::WebText>::default()
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let option = |name: &str| args.iter().find_map(|a| a.strip_prefix(name)?.strip_prefix('=')).map(String::from);
    let number = |name: &str, or: u32| option(name).map_or(or, |v| v.parse().expect("a number"));
    let words: Vec<&String> = args.iter().filter(|a| !a.contains('=')).collect();
    let [file, theme, example, steps @ ..] = &words[..] else { panic!("FILE THEME EXAMPLE STEP...") };
    let scale = Scale::ratio(number("scale", 100), 100);
    let style = || -> Box<dyn Style> {
        match THEMES.iter().position(|t| t.id == *theme) {
            Some(style) => make(&Choice { style, frame: style, dark: number("dark", 0) != 0, ..Choice::default() }).0,
            None => Box::new(Lively::default()),
        }
    };
    let mut ui = Ui::new(Env::new(style(), style(), text(option("fonts").is_some())), Flex::column().pad(16).gap(12));
    let e = EXAMPLES.iter().find(|e| e.id == *example).expect("an example of the page");
    let root = ui.root();
    let handler = (e.build)(&mut ui, root);
    ui.set_scale(scale);
    let wanted: Vec<i32> = option("size").map_or(vec![e.size.0, if e.size.1 == 0 { 400 } else { e.size.1 }], |c| c.split(',').map(|v| v.parse().unwrap()).collect());
    let size = (scale.px(wanted[0]), scale.px(wanted[1]));
    ui.resize(size.0, size.1);
    let mut film = Film { ui, handler, size, pixels: vec![0; (size.0 * size.1) as usize], clock: 1000 };
    film.after(0);
    let start = steps.iter().position(|s| *s == "film").unwrap_or(steps.len().saturating_sub(1));
    for step in &steps[..start] {
        film.step(step, scale);
        film.after(0);
        film.after(3000);
    }
    for step in steps[start..].iter().filter(|s| **s != "film") {
        film.step(step, scale);
    }
    let crop: Vec<i32> = option("crop").map_or(vec![0, 0, wanted[0], wanted[1].max(400)], |c| c.split(',').map(|v| v.parse().unwrap()).collect());
    let [x, y, w, h] = [0, 1, 2, 3].map(|i| scale.px(crop[i]));
    let (w, h) = (w.min(size.0 - x), h.min(size.1 - y));
    let (frames, every) = (number("frames", 8) as i32, number("every", 40));
    let across = (1600 / (w + 8)).clamp(1, frames);
    let sheet = (across * (w + 8), (frames + across - 1) / across * (h + 8));
    let mut out = vec![0x808080; (sheet.0 * sheet.1) as usize];
    for i in 0..frames {
        film.after(if i == 0 { 0 } else { every });
        let (left, top) = (i % across * (w + 8), i / across * (h + 8));
        for row in 0..h {
            let from = ((y + row) * size.0 + x) as usize;
            out[((top + row) * sheet.0 + left) as usize..][..w as usize].copy_from_slice(&film.pixels[from..][..w as usize]);
        }
    }
    std::fs::write(file, png(&Shot { width: sheet.0, height: sheet.1, pixels: out })).unwrap();
}
