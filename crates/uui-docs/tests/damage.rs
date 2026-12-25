// SPDX-License-Identifier: MPL-2.0

//! Painting only what changed gives the same image as painting everything, in
//! every example and theme, at every scale, through pseudo-random input, with
//! ripples running.

use uui_controls::Label;
use uui_core::{Button, Flex, Key, Mods, NodeId, Rect, Scroll, Slide, Ui, UiEvent};
use uui_docs::{Choice, EXAMPLES, Example, Screen, Stage, THEMES};
use uui_navigation::WindowFrame;
use uui_render_soft::{Bands, slide};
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

/// The image of before, and how many times what scrolled was moved in it.
struct Image {
    pixels: Vec<u32>,
    width: i32,
    moves: usize,
}

impl Screen<u32> for Image {
    fn slide(&mut self, s: &Slide) -> bool {
        self.moves += 1;
        // some that it does not want
        if self.moves.is_multiple_of(5) {
            return false;
        }
        slide(&mut self.pixels, self.width as usize, s.from(), s.dx, s.dy);
        true
    }

    fn put(&mut self, r: Rect, pixels: &[u32], stride: usize) {
        for (y, row) in (r[1]..).zip(pixels.chunks(stride)) {
            self.pixels[(y * self.width + r[0]) as usize..][..row.len()].copy_from_slice(row);
        }
    }
}

/// Paints what changed over the image of before.
fn paint(s: &mut Stage, image: &mut Image) {
    s.paint(&mut Bands::new(), image);
}

const KEYS: [Key; 10] = [Key::Tab, Key::Enter, Key::Space, Key::Escape, Key::Left, Key::Right, Key::Up, Key::Down, Key::Home, Key::End];

fn step(s: &mut Stage, random: &mut Random, (w, h): (i32, i32), clock: &mut u32, down: &mut bool, wheels: bool) -> String {
    let (x, y) = (random.below(w as u32) as i32, random.below(h as u32) as i32);
    let mut what = if wheels && random.below(3) > 0 { 10 } else { random.below(12) };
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

/// The failures of a theme, and how many times something was moved. With `wheels` most
/// steps scroll, in the windows on a desktop, made short.
fn fuzz(seed: u32, style: usize, wheels: bool) -> (Vec<String>, usize) {
    let (mut failures, mut moves) = (Vec::new(), 0);
    for (i, example) in EXAMPLES.iter().enumerate().filter(|(_, e)| !wheels || e.desktop) {
        // a different scale for each pair, and the seed moves them all
        let scale = SCALES[(i + style * 3 + seed as usize) % SCALES.len()];
        let rtl = Random(seed ^ (i as u32 * 131 + style as u32 * 7907 + 1)).below(2) == 1;
        let choice = Choice { style, frame: style, dark: (i + style) % 2 == 1, scale, rtl, ..Choice::default() };
        let width = scale.px(example.size.0.min(if example.desktop { 900 } else { 520 }));
        let mut s = Stage::new(example, &choice, width, 100);
        let size = (width, if wheels { scale.px(360) } else { s.natural(width).max(scale.px(example.size.1)).min(scale.px(700)) });
        s.resize(size.0, size.1);
        // a busy progress bar moves with the clock, which both images share
        let mut random = Random(seed ^ (i as u32 * 97 + style as u32 * 7919));
        let (mut clock, mut down) = (0, false);
        let mut image = Image { pixels: vec![0; (size.0 * size.1) as usize], width: size.0, moves: 0 };
        paint(&mut s, &mut image);
        for n in 0..if wheels { 120 } else { 40 } {
            let what = step(&mut s, &mut random, size, &mut clock, &mut down, wheels);
            paint(&mut s, &mut image);
            let partial = image.pixels.clone();
            s.ui.relayout();
            paint(&mut s, &mut image);
            let differing: Vec<usize> = (0..partial.len()).filter(|p| partial[*p] != image.pixels[*p]).collect();
            if let (Some(first), Some(last)) = (differing.first(), differing.last()) {
                let at = |p: usize| (p as i32 % size.0, p as i32 / size.0);
                let (theme, percent) = (THEMES[style].id, (scale.raw() * 100) >> 16);
                failures.push(format!("{theme} {} {percent}%, rtl {rtl}, step {n} ({what}): {} pixels, {:?} to {:?}", example.id, differing.len(), at(*first), at(*last)));
                break;
            }
        }
        moves += image.moves;
    }
    (failures, moves)
}

#[test]
fn painting_the_damage_is_painting_everything() {
    every_theme(false);
}

/// The desktop behind a window and its cut corners do not go along with what scrolls.
#[test]
fn moving_what_scrolls_in_a_window_is_painting_it() {
    assert!(every_theme(true) > 100, "hardly anything was moved");
}

type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

/// Rows down to the cut corners of the window, and others right over the desktop.
fn edges(ui: &mut Ui, at: NodeId) -> Handler {
    let window = ui.add(at, WindowFrame::new("Edges"));
    ui.set_grow(window, 1);
    for (parent, height) in [(window, None), (at, Some(100))] {
        let place = height.map_or(parent, |h| ui.add(parent, Flex::column().height(h)));
        let scroll = ui.add(place, Scroll::new());
        ui.set_grow(scroll, 1);
        let rows = ui.add(scroll, Flex::column());
        (0..60).for_each(|n| _ = ui.add(rows, Label::new(&format!("Row {n} of the rows, long enough to be seen"))));
    }
    Box::new(|_, _| {})
}

#[test]
fn the_corners_and_the_desktop_stand_still() {
    let example = Example { id: "edges", area: "", title: "", note: "", desktop: true, size: (400, 400), code: "", build: edges };
    let (mut wrong, mut moves) = (Vec::new(), 0);
    for (style, theme, scale, rtl) in THEMES.iter().enumerate().flat_map(|(i, t)| SCALES.iter().flat_map(move |s| [(i, t, *s, false), (i, t, *s, true)])) {
        let side = scale.px(400);
        let mut s = Stage::new(&example, &Choice { style, frame: style, scale, rtl, ..Choice::default() }, side, side);
        let mut image = Image { pixels: vec![0; (side * side) as usize], width: side, moves: 0 };
        paint(&mut s, &mut image);
        for (n, dy) in [30, 7, -12, 45].into_iter().enumerate() {
            for y in [180, 330] {
                assert!(s.ui.wheel(side / 2, scale.px(y), dy), "{}: nothing scrolls at {y}", theme.id);
                s.ui.tick(5000 * (2 * n as u32 + y as u32 / 330 + 1));
                paint(&mut s, &mut image);
                let partial = image.pixels.clone();
                s.ui.relayout();
                paint(&mut s, &mut image);
                if partial != image.pixels {
                    wrong.push(format!("{} at {y}, step {n}", theme.id));
                }
            }
        }
        moves += image.moves;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(moves > THEMES.len(), "moved {moves} times");
}

fn every_theme(wheels: bool) -> usize {
    let seed = std::env::var("UUI_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(0x9E37_79B9);
    // a thread for each theme
    let runs: Vec<(Vec<String>, usize)> = std::thread::scope(|scope| {
        let runs: Vec<_> = (0..THEMES.len()).map(|style| scope.spawn(move || fuzz(seed, style, wheels))).collect();
        runs.into_iter().map(|run| run.join().expect("a theme or a component panicked")).collect()
    });
    let failures: Vec<&str> = runs.iter().flat_map(|r| &r.0).map(String::as_str).collect();
    assert!(failures.is_empty(), "{} failures:\n{}", failures.len(), failures.join("\n"));
    runs.iter().map(|r| r.1).sum()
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
            let mut image = Image { pixels: vec![0; 500 * 400], width: 500, moves: 0 };
            paint(&mut s, &mut image);
            let mut clock = 0;
            for (x, y) in (20..400).step_by(75).flat_map(|y| (20..500).step_by(120).map(move |x| (x, y))) {
                s.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
                paint(&mut s, &mut image);
                s.ui.pointer_up(x, y);
                s.pump();
                for _ in 0..6 {
                    clock += 300;
                    s.ui.tick(clock);
                    paint(&mut s, &mut image);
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
