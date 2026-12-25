// SPDX-License-Identifier: MPL-2.0

//! The double mirror (`docs/rtl.md` §7): an example from right to left, painted turned over and with the pointer turned
//! over, is the example from left to right, pixel by pixel, and so is the place of every node.

use uui_core::{Button, Key, Mods, Role};
use uui_docs::{Choice, EXAMPLES, Example, Stage, THEMES};
use uui_testkit::marks::SCALES;
use uui_testkit::{BlockText, check_turned};

/// A small generator; the seed is in the message of a failure.
struct Random(u32);

impl Random {
    fn below(&mut self, n: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 % n as u32) as i32
    }
}

struct Pair {
    ltr: Stage,
    rtl: Stage,
    size: (i32, i32),
    clock: u32,
    what: String,
}

impl Pair {
    fn new(example: &Example, choice: Choice) -> Pair {
        let px = |v| choice.scale.px(v);
        let width = px(example.size.0.min(if example.desktop { 900 } else { 520 }));
        // the glyph of a space is empty in this engine: what hangs is not drawn against the window
        let [mut ltr, mut rtl] = [false, true].map(|rtl| Stage::with_text(example, &Choice { rtl, ..choice }, Box::<BlockText>::default(), width, 100));
        let size = (width, ltr.natural(width).max(px(example.size.1)).min(px(700)));
        [&mut ltr, &mut rtl].into_iter().for_each(|s| s.resize(size.0, size.1));
        let theme = THEMES[choice.style].id;
        Pair { ltr, rtl, size, clock: 0, what: format!("{theme} {} {}%, dark {}", example.id, choice.scale.px(100), choice.dark) }
    }

    /// The same for both, with a pixel of the first or where that is on the other.
    fn at(&mut self, x: i32, f: impl Fn(&mut Stage, i32)) {
        f(&mut self.ltr, x);
        f(&mut self.rtl, self.size.0 - 1 - x);
        [&mut self.ltr, &mut self.rtl].into_iter().for_each(Stage::pump);
    }

    fn tick(&mut self, ms: u32) {
        self.clock += ms;
        let clock = self.clock;
        self.at(0, |s, _| s.ui.tick(clock));
    }

    /// The caret goes by the letters, so a text with the focus is not turned over. Its keys are not either.
    fn writes(&mut self) -> bool {
        let focus = self.ltr.ui.focus();
        self.ltr.ui.access().iter().any(|n| Some(n.id) == focus && matches!(n.access.role, Role::TextField | Role::SearchField | Role::ComboBox | Role::SpinButton))
    }

    fn check(&mut self, step: &str) {
        if self.writes() {
            self.at(0, |s, _| s.ui.focus_on(None));
        }
        check_turned(&mut self.ltr.ui, &mut self.rtl.ui, self.size, &format!("{}, {step}", self.what));
    }

    /// The pointer over it, a press, a key or a turn of the wheel.
    fn step(&mut self, random: &mut Random) -> String {
        let (w, h) = self.size;
        let (mut x, mut y) = (random.below(w), random.below(h));
        let nodes = self.ltr.ui.tab_order();
        // most times on something that hears it
        if !nodes.is_empty() && random.below(4) > 0 {
            let r = self.ltr.ui.rect(nodes[random.below(nodes.len() as i32) as usize]);
            (x, y) = (r[0] + random.below((r[2] - r[0]).max(1)), r[1] + random.below((r[3] - r[1]).max(1)));
        }
        let what = random.below(8);
        match what {
            0 | 1 => self.at(x, |s, x| s.ui.pointer_move(x, y)),
            2 | 3 => {
                let button = if random.below(6) == 0 { Button::Secondary } else { Button::Main };
                self.at(x, |s, x| {
                    s.ui.pointer_move(x, y);
                    s.ui.pointer_down(x, y, 1, button, Mods::default());
                });
                self.tick(random.below(200) as u32);
                self.check(&format!("pressed at {x},{y}"));
                // some are drags
                let to = if random.below(3) == 0 { random.below(w) } else { x };
                self.at(to, |s, x| {
                    s.ui.pointer_move(x, y);
                    s.ui.pointer_up(x, y);
                });
            }
            4 | 5 => {
                let keys = [Key::Tab, Key::Left, Key::Right, Key::Up, Key::Down, Key::Space, Key::Enter, Key::Escape, Key::Home, Key::End];
                let key = keys[random.below(keys.len() as i32) as usize];
                self.ltr.ui.key(key, Mods::default());
                let key = match key {
                    Key::Left => Key::Right,
                    Key::Right => Key::Left,
                    _ => key,
                };
                self.rtl.ui.key(key, Mods::default());
                self.at(0, |_, _| {});
            }
            6 => {
                let dy = random.below(120) - 60;
                self.at(x, |s, x| _ = s.ui.wheel(x, y, dy));
            }
            _ => {}
        }
        // in the middle of what moves, or after it
        self.tick([16, 60, 140, 2000][random.below(4) as usize]);
        format!("{what} at {x},{y}")
    }
}

/// Runs `f` for each theme, in a thread of its own.
fn every_theme(f: impl Fn(usize) + Sync) {
    std::thread::scope(|scope| {
        let runs: Vec<_> = (0..THEMES.len()).map(|style| scope.spawn({ let f = &f; move || f(style) })).collect();
        let failed = runs.into_iter().filter_map(|r| r.join().err()).count();
        assert_eq!(failed, 0, "themes that are not the same turned over; see above");
    });
}

#[test]
fn every_example_theme_and_scale_turned_over() {
    every_theme(|style| {
        for (i, example) in EXAMPLES.iter().enumerate() {
            for (n, scale) in SCALES.into_iter().enumerate() {
                let choice = Choice { style, frame: style, dark: THEMES[style].dark && (i + n) % 2 == 1, scale, ..Choice::default() };
                Pair::new(example, choice).check("at rest");
            }
        }
    });
}

#[test]
fn every_state_turned_over() {
    let seed = std::env::var("UUI_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9E37_79B9u32);
    every_theme(|style| {
        for (i, example) in EXAMPLES.iter().enumerate() {
            let scale = SCALES[(i + style * 3 + seed as usize) % SCALES.len()];
            // the frame of another theme
            let frame = if i % 3 == 0 { (style + i + 1) % THEMES.len() } else { style };
            let mut pair = Pair::new(example, Choice { style, frame, dark: THEMES[style].dark && i % 2 == 1, scale, ..Choice::default() });
            let mut random = Random(seed ^ (i as u32 * 97 + style as u32 * 7919 + 1));
            for n in 0..16 {
                let what = pair.step(&mut random);
                pair.check(&format!("step {n} ({what}), seed {seed}"));
            }
        }
    });
}
