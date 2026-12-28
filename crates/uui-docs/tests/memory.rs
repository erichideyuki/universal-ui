// SPDX-License-Identifier: MPL-2.0

//! The checks of memory over every example, which together have every component (`docs/workflows.md`, workflow M).
//!
//! `cargo test -p uui-docs --test memory -- --ignored --nocapture peaks` tells the most that each example has at once.

use std::sync::atomic::{AtomicUsize, Ordering};

use uui_core::*;
use uui_docs::{Choice, EXAMPLES, Example, Screen, Stage, THEMES};
use uui_render_soft::Bands;

#[global_allocator]
static MEMORY: uui_memory::Counting = uui_memory::Counting;

const SIZE: (i32, i32) = (720, 420);
const KEYS: [Key; 10] = [Key::Tab, Key::Enter, Key::Space, Key::Escape, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End];

/// A screen that keeps nothing: only its strips are of the host.
struct Nowhere;

impl Screen<u32> for Nowhere {
    fn slide(&mut self, _: &Slide) -> bool {
        true
    }

    fn put(&mut self, _: Rect, _: &[u32], _: usize) {}
}

fn choice(id: &str) -> Choice {
    Choice { style: THEMES.iter().position(|t| t.id == id).unwrap(), ..Choice::default() }
}

/// An old theme, one with shadows, and the one with the most movements.
const LOOKS: [&str; 3] = ["w9x", "macos", "material-wavy"];

struct Use {
    stage: Stage,
    bands: Bands<u32>,
    clock: u32,
}

impl Use {
    fn new(example: &Example, theme: &str) -> Use {
        let mut stage = Stage::new(example, &choice(theme), SIZE.0, SIZE.1);
        stage.ui.set_system_motion(true);
        Use { stage, bands: Bands::new(), clock: 1000 }
    }

    fn after(&mut self, ms: u32) {
        self.stage.pump();
        self.clock += ms;
        self.stage.ui.tick(self.clock);
        self.stage.pump();
        self.stage.paint(&mut self.bands, &mut Nowhere);
    }

    /// Somebody who does anything.
    fn wander(&mut self, steps: u32, mut dice: u32) {
        let mut down = false;
        for _ in 0..steps {
            let mut below = |n: u32| {
                dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (dice >> 16) % n
            };
            let ((x, y), what, more, wait) = ((below(SIZE.0 as u32) as i32, below(SIZE.1 as u32) as i32), below(12), below(80), below(300));
            let ui = &mut self.stage.ui;
            match what {
                0..=3 => ui.pointer_move(x, y),
                4 | 5 if !down => {
                    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
                    down = true;
                }
                4..=7 => {
                    ui.pointer_up(x, y);
                    down = false;
                }
                8 | 9 => _ = ui.key(KEYS[more as usize % KEYS.len()], Mods::default()),
                10 => _ = ui.wheel(x, y, more as i32 - 40),
                _ => _ = ui.type_char('a'),
            }
            self.after(wait);
        }
    }

    /// The same things each time, that end where they began: the pointer over a net of places with a click in each, which opens what opens, Escape, a
    /// letter that is taken back, and the wheel both ways.
    fn round(&mut self) {
        for i in 0..24 {
            let (x, y) = (30 + i % 6 * 120, 40 + i / 6 * 95);
            self.stage.ui.pointer_move(x, y);
            for _ in 0..2 {
                self.stage.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
                self.stage.ui.pointer_up(x, y);
                self.after(400);
                self.stage.ui.key(Key::Escape, Mods::default());
                self.after(400);
            }
            self.stage.ui.type_char('a');
            self.stage.ui.key(Key::Backspace, Mods::default());
            self.stage.ui.wheel(x, y, 60);
            self.after(100);
            self.stage.ui.wheel(x, y, -60);
            self.after(400);
        }
        self.stage.ui.pointer_leave();
        self.stage.describe();
        self.after(3000);
        // work in pieces, as the order of a million rows, has memory of its own until it ends; it asks to go on at once
        let mut pieces = 0;
        while self.stage.ui.next_wake().is_some_and(|at| at <= self.clock) {
            self.after(16);
            pieces += 1;
            assert!(pieces < 10_000, "it never ends");
        }
    }
}

/// Every example in every look, in a few threads; all that failed, and not only the first.
fn every(check: impl Fn(&Example, &str) + std::panic::RefUnwindSafe + Sync) {
    let next = AtomicUsize::new(0);
    let one = || {
        let mut bad = Vec::new();
        while let i = next.fetch_add(1, Ordering::Relaxed)
            && i < EXAMPLES.len() * LOOKS.len()
        {
            let (example, theme) = (&EXAMPLES[i / LOOKS.len()], LOOKS[i % LOOKS.len()]);
            if let Err(e) = std::panic::catch_unwind(|| check(example, theme)) {
                bad.push(format!("{} in {theme}: {}", example.id, e.downcast_ref::<String>().cloned().unwrap_or_default()));
            }
        }
        bad
    };
    let bad: Vec<String> = std::thread::scope(|s| {
        let threads: Vec<_> = (0..4).map(|_| s.spawn(one)).collect();
        threads.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn nothing_is_left_of_a_window_that_closed() {
    every(|example, theme| {
        uui_memory::nothing_left("closed", || {
            let mut u = Use::new(example, theme);
            u.wander(60, 7);
            // the theme changes while it is open, as when the system goes dark
            u.stage.restyle(&choice(LOOKS[usize::from(theme == LOOKS[0])]));
            u.after(16);
            u.wander(20, 11);
            u.stage.describe();
            u
        });
    });
}

#[test]
fn a_long_use_does_not_grow() {
    every(|example, theme| {
        let mut u = Use::new(example, theme);
        // the letters that were drawn once are kept, up to a limit: a month that comes for the first time brings some
        let letters: String = (' '..='~').collect();
        for role in TextRole::ALL {
            u.stage.ui.env.width(*role, &letters);
        }
        u.round();
        uui_memory::does_not_grow("a long use", 9, || u.round());
    });
}

/// Components that come and go in a window that stays.
#[test]
fn what_is_taken_out_of_a_window_leaves_nothing() {
    for theme in LOOKS {
        let mut u = Use::new(&EXAMPLES[0], theme);
        let root = u.stage.ui.root();
        uui_memory::does_not_grow(theme, 60, || {
            for example in EXAMPLES.iter().filter(|e| !e.desktop).take(6) {
                let at = u.stage.ui.add(root, uui_core::Flex::column());
                let _handler = (example.build)(&mut u.stage.ui, at);
                u.after(200);
                u.stage.ui.remove(at);
                u.after(200);
            }
        });
    }
}

/// One that asks to be woken and goes before that, in a window that nobody else wakes.
#[test]
fn what_waits_for_a_time_and_goes_leaves_nothing() {
    struct Late;
    impl Widget for Late {
        fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
            (10, 10)
        }
        fn event(&mut self, cx: &mut EventCx<'_>, _: Event) -> bool {
            cx.wake_at(1_000_000);
            true
        }
    }
    let mut stage = Stage::new(&EXAMPLES[0], &choice(LOOKS[0]), SIZE.0, SIZE.1);
    let root = stage.ui.root();
    // enough for the list to double in the last third
    uui_memory::does_not_grow("late", 300, || {
        let id = stage.ui.add(root, Late);
        stage.ui.send(id, Event::Tick);
        assert!(stage.ui.next_wake().is_some());
        stage.ui.remove(id);
    });
}

#[test]
#[ignore = "tells numbers"]
fn peaks() {
    println!("{:16} {}", "KB at most", LOOKS.map(|l| format!("{l:>14}")).concat());
    for example in EXAMPLES {
        let of = |theme: &str| uui_memory::nothing_left(example.id, || { let mut u = Use::new(example, theme); u.wander(60, 7); u });
        println!("{:16} {}", example.id, LOOKS.map(|l| format!("{:>14}", of(l).div_ceil(1024))).concat());
    }
}
