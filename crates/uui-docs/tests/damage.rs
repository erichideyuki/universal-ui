// SPDX-License-Identifier: MPL-2.0

//! Painting only what changed gives the same image as painting everything, in
//! every example and theme, at every scale, through pseudo-random input, with
//! ripples running.

use uui_core::{Button, Key, Mods};
use uui_docs::{Choice, EXAMPLES, Stage, THEMES};
use uui_render_soft::Bands;
use uui_testkit::marks::SCALES;

/// A small generator; the seed is in the message of a failure.
struct Random(u32);

impl Random {
    fn below(&mut self, n: u32) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 % n
    }
}

/// Paints what changed over the image of before.
fn paint(s: &mut Stage, image: &mut [u32], width: i32) {
    s.paint(&mut Bands::new(), |r, pixels, stride| {
        for (y, row) in (r[1]..).zip(pixels.chunks(stride)) {
            image[(y * width + r[0]) as usize..][..row.len()].copy_from_slice(row);
        }
    });
}

const KEYS: [Key; 10] = [Key::Tab, Key::Enter, Key::Space, Key::Escape, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End];

fn step(s: &mut Stage, random: &mut Random, (w, h): (i32, i32), clock: &mut u32, down: &mut bool) -> String {
    let (x, y) = (random.below(w as u32) as i32, random.below(h as u32) as i32);
    let mut what = random.below(12);
    // no host presses a button that is down
    if what == 5 || what == 6 {
        what = if *down { 7 } else { 5 };
    }
    *down = what == 5 || (*down && what != 7 && what != 8);
    match what {
        0..=4 => s.ui.pointer_move(x, y),
        5 => s.ui.pointer_down(x, y, 1, Button::Main, Mods::default()),
        7 | 8 => s.ui.pointer_up(x, y),
        9 => _ = s.ui.key(KEYS[random.below(10) as usize], Mods::default()),
        10 => _ = s.ui.wheel(x, y, random.below(80) as i32 - 40),
        _ => _ = s.ui.type_char('a'),
    }
    s.pump();
    // at least a frame, and short enough, most times, to meet a ripple on its way
    *clock += if random.below(4) == 0 { 400 } else { 16 + random.below(90) };
    s.ui.tick(*clock);
    s.pump();
    format!("{what} at {x},{y}")
}

/// The failures of a theme.
fn fuzz(seed: u32, style: usize) -> Vec<String> {
    let mut failures = Vec::new();
    for (i, example) in EXAMPLES.iter().enumerate() {
        // a different scale for each pair, and the seed moves them all
        let scale = SCALES[(i + style * 3 + seed as usize) % SCALES.len()];
        let choice = Choice { style, frame: style, dark: (i + style) % 2 == 1, scale, ..Choice::default() };
        let width = scale.px(example.size.0.min(if example.desktop { 900 } else { 520 }));
        let mut s = Stage::new(example, &choice, width, 100);
        let size = (width, s.natural(width).max(scale.px(example.size.1)).min(scale.px(700)));
        s.resize(size.0, size.1);
        // a busy progress bar moves with the clock, which both images share
        let mut random = Random(seed ^ (i as u32 * 97 + style as u32 * 7919));
        let (mut clock, mut down) = (0, false);
        let mut image = vec![0; (size.0 * size.1) as usize];
        paint(&mut s, &mut image, size.0);
        for n in 0..40 {
            let what = step(&mut s, &mut random, size, &mut clock, &mut down);
            paint(&mut s, &mut image, size.0);
            let partial = image.clone();
            s.ui.relayout();
            paint(&mut s, &mut image, size.0);
            let differing: Vec<usize> = (0..partial.len()).filter(|p| partial[*p] != image[*p]).collect();
            if let (Some(first), Some(last)) = (differing.first(), differing.last()) {
                let at = |p: usize| (p as i32 % size.0, p as i32 / size.0);
                let (theme, percent) = (THEMES[style].id, (scale.raw() * 100) >> 16);
                failures.push(format!("{theme} {} {percent}% step {n} ({what}): {} pixels, {:?} to {:?}", example.id, differing.len(), at(*first), at(*last)));
                break;
            }
        }
    }
    failures
}

#[test]
fn painting_the_damage_is_painting_everything() {
    let seed = std::env::var("UUI_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9E37_79B9);
    // a thread for each theme
    let failures: Vec<String> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..THEMES.len()).map(|style| scope.spawn(move || fuzz(seed, style))).collect();
        runs.into_iter().flat_map(|run| run.join().expect("a theme or a component panicked")).collect()
    });
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
}

/// Going from a control to the empty part of a container paints the control
/// and not the container.
#[test]
fn an_empty_place_is_not_painted_for_the_pointer() {
    let example = EXAMPLES.iter().find(|e| e.id == "window_notes").expect("the example");
    for (style, theme) in THEMES.iter().enumerate() {
        let (width, height) = example.size;
        let mut s = Stage::new(example, &Choice { style, frame: style, ..Choice::default() }, width, height);
        s.ui.take_damage();
        // a row of the list, the body of the note, and another place of it
        for (x, y) in [(400, 200), (900, 400), (800, 380)] {
            s.ui.pointer_move(x, y);
            let area: i32 = s.ui.take_damage().iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum();
            assert!(area < width * height / 10, "{}: {area} pixels at {x},{y}", theme.id);
        }
    }
}

/// A host paints again while the tree asks for it, so a press must not leave it
/// asking with nothing to paint.
#[test]
fn a_click_does_not_ask_for_paints_of_nothing() {
    let mut stuck = Vec::new();
    for (style, theme) in THEMES.iter().enumerate() {
        for example in EXAMPLES {
            let mut s = Stage::new(example, &Choice { style, frame: style, ..Choice::default() }, 500, 400);
            let mut image = vec![0; 500 * 400];
            paint(&mut s, &mut image, 500);
            let mut clock = 0;
            for (x, y) in (20..400).step_by(75).flat_map(|y| (20..500).step_by(120).map(move |x| (x, y))) {
                s.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
                paint(&mut s, &mut image, 500);
                s.ui.pointer_up(x, y);
                s.pump();
                for _ in 0..6 {
                    clock += 300;
                    s.ui.tick(clock);
                    paint(&mut s, &mut image, 500);
                }
                if s.ui.needs_paint() && s.ui.take_damage().is_empty() {
                    stuck.push(format!("{} {} at {x},{y}", theme.id, example.id));
                    break;
                }
            }
        }
    }
    assert!(stuck.is_empty(), "{} never rest: {}", stuck.len(), stuck.join(", "));
}
