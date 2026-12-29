// SPDX-License-Identifier: MPL-2.0

//! What only shows because something moves: a press on a component that paints its items by itself, and what comes under
//! the pointer when the list gets shorter.

mod long;

use long::LONG;
use uui_core::*;
use uui_docs::{Choice, EXAMPLES, THEMES, make};
use uui_testkit::{Shot, shot, ui};

fn screen(theme: &str, id: &str) -> (Ui, (i32, i32)) {
    let style = THEMES.iter().position(|t| t.id == theme).unwrap();
    let look = || make(&Choice { style, frame: style, ..Choice::default() }).0;
    let e = EXAMPLES.iter().chain(LONG).find(|e| e.id == id).unwrap();
    let mut ui = ui(look(), look(), e.size, Flex::column().pad(16).gap(12));
    ui.set_system_motion(true);
    let root = ui.root();
    let _ = (e.build)(&mut ui, root);
    // one with no height of its own is as high as it wants
    ui.resize(e.size.0, 4000);
    ui.layout();
    let wants = ui.children(root).iter().map(|c| ui.rect(*c)[3]).max().unwrap_or(0) + 16;
    let size = (e.size.0, if e.size.1 == 0 { wants } else { e.size.1 });
    ui.resize(size.0, size.1);
    (ui, size)
}

/// Goes on for some frames, and paints only what the tree asks for.
fn run(ui: &mut Ui, image: &mut Shot, clock: &mut u32, time: u32) {
    for _ in 0..time / 20 {
        *clock += 20;
        ui.tick(*clock);
        ui.layout();
        let mut rects = Vec::new();
        ui.take_damage_in(&mut rects);
        for r in rects {
            let (width, height) = (image.width, image.height);
            let part = shot(width, height, 0, |t| {
                t.set_clip(r);
                ui.paint(t);
            });
            let r = shape::intersect(r, [0, 0, width, height]);
            for at in (r[1]..r[3]).flat_map(|y| (r[0]..r[2]).map(move |x| (y * width + x) as usize)) {
                image.pixels[at] = part.pixels[at];
            }
        }
    }
}

fn whole(ui: &mut Ui, size: (i32, i32)) -> Shot {
    shot(size.0, size.1, 0, |t| ui.paint(t))
}

fn same(a: &Shot, b: &Shot) -> bool {
    a.pixels == b.pixels
}

/// Two rows that take a press and ask for the paint of nothing.
struct Quiet;

impl Widget for Quiet {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (200, 100)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let [x0, y0, x1, y1] = cx.rect;
        for (from, to) in [(y0, y0 + 50), (y0 + 50, y1)] {
            cx.common(Common::ListRow, [x0, from, x1, to], State::NONE);
        }
    }
    fn event(&mut self, _: &mut EventCx<'_>, event: Event) -> bool {
        matches!(event, Event::Down { .. })
    }
    fn repaints_items(&self) -> bool {
        true
    }
}

#[test]
fn a_press_is_asked_for_by_the_tree_too() {
    let style = THEMES.iter().position(|t| t.id == "material").unwrap();
    let look = || make(&Choice { style, frame: style, ..Choice::default() }).0;
    let size = (240, 140);
    let mut ui = ui(look(), look(), size, Flex::column().pad(20));
    ui.set_system_motion(true);
    ui.add(ui.root(), Quiet);
    ui.resize(size.0, size.1);
    let (mut clock, mut image) = (100, whole(&mut ui, size));
    run(&mut ui, &mut image, &mut clock, 100);
    let before = whole(&mut ui, size);
    ui.pointer_down(100, 90, 1, Button::Main, Mods::default());
    run(&mut ui, &mut image, &mut clock, 80);
    assert!(!same(&before, &image), "it shows");
    assert!(same(&image, &whole(&mut ui, size)));
}

/// Also where nothing else of what is pressed changes: a second press, a row whose box is what chooses it.
#[test]
fn a_press_shows_wherever_it_is() {
    let mut shown = 0;
    for id in ["grid_choosing", "long_table", "long_grid", "long_tree", "lists"] {
        let (mut ui, size) = screen("material", id);
        let (mut clock, mut image) = (100, whole(&mut ui, size));
        for (x, y) in (60..size.1).step_by(47).flat_map(|y| (30..size.0).step_by(61).map(move |x| (x, y))) {
            for turn in 0..2 {
                ui.pointer_move(x, y);
                run(&mut ui, &mut image, &mut clock, 600);
                ui.pointer_down(x, y, 1, Button::Main, Mods::default());
                run(&mut ui, &mut image, &mut clock, 80);
                let now = whole(&mut ui, size);
                assert!(same(&image, &now), "{id} {x} {y} {turn}");
                ui.pointer_up(x, y);
                shown += 1;
            }
        }
    }
    assert!(shown > 200, "{shown}");
}

/// After a key what comes under a pointer that stands still does not light up: the keyboard has the highlight.
#[test]
fn what_a_key_moved_does_not_light_up() {
    let picture = |moves: bool| {
        let (mut ui, size) = screen("material", "dates");
        ui.set_system_motion(moves);
        ui.set_token("uui.motion.caret", Value::parse("off"));
        let (mut clock, mut image) = (100, whole(&mut ui, size));
        let mut all = Vec::new();
        // on days of the calendar, where another month comes with some of the keys
        for (x, y) in [(200, 272), (280, 200), (350, 175)] {
            ui.pointer_down(x, y, 1, Button::Main, Mods::default());
            ui.pointer_up(x, y);
            for key in [Key::PageDown, Key::Down, Key::Down, Key::Down, Key::Down, Key::Down, Key::Down] {
                ui.key(key, Mods::default());
                run(&mut ui, &mut image, &mut clock, 1500);
                all.push(whole(&mut ui, size));
            }
        }
        all
    };
    for (i, (moves, stands)) in picture(true).iter().zip(&picture(false)).enumerate() {
        assert!(same(moves, stands), "{i}");
    }
}

/// A list of places is at its end, and a section above closes: what slides under the pointer lights up.
#[test]
fn what_slides_under_the_pointer_lights_up() {
    for pages in 1..5 {
        let (mut ui, size) = screen("material-dense", "long_side_bar");
        let (mut clock, mut image) = (100, whole(&mut ui, size));
        let last = (202, 260);
        // the track of the bar, and then marks of folders and of sections
        for (x, y) in std::iter::repeat_n((237, 395), pages).chain([(225, 44), (210, 188), (115, 31), (66, 75), (56, 190), last]) {
            ui.pointer_down(x, y, 1, Button::Main, Mods::default());
            ui.pointer_up(x, y);
            run(&mut ui, &mut image, &mut clock, 1500);
            let now = whole(&mut ui, size);
            assert!(same(&image, &now), "{pages} pages, {x} {y}");
            // told again where it is, nothing changes
            ui.pointer_move(x, y);
            run(&mut ui, &mut image, &mut clock, 1500);
            assert!(same(&now, &whole(&mut ui, size)), "{pages} pages, {x} {y}: it is not lit");
        }
    }
}

/// The focus of a button changes nothing of the button from XP on: it is around it. In 3.11 and 9x it is inside.
#[test]
fn the_focus_of_a_button_is_around_it() {
    let r = [20, 20, 90, 48];
    for (index, info) in THEMES.iter().enumerate() {
        let (style, _) = make(&Choice { style: index, frame: index, ..Choice::default() });
        for part in [Common::Button(ButtonKind::Standard), Common::Button(ButtonKind::Filled), Common::Button(ButtonKind::Tonal), Common::Button(ButtonKind::Outlined), Common::Button(ButtonKind::Text), Common::IconButton(IconButtonKind::Standard), Common::Segment(Place::Middle), Common::Chip] {
            let look = |state: State| {
                shot(110, 68, 0x00F0_F0F0, |t| {
                    let (part, state) = if style.draws(part) { (Part::Common(part), state) } else { nearest(Part::Common(part), state).unwrap() };
                    style.draw(t, part, r, state.with(State::ACTIVE), style.default_colors());
                })
            };
            let (rest, on) = (look(State::NONE), look(State::FOCUSED));
            let all: Vec<(i32, i32)> = (0..68).flat_map(|y| (0..110).map(move |x| (x, y))).filter(|(x, y)| rest.at(*x, *y) != on.at(*x, *y)).collect();
            let out = all.iter().filter(|(x, y)| *x < r[0] || *x >= r[2] || *y < r[1] || *y >= r[3]).count();
            let old = ["w9x", "w311"].contains(&info.id);
            assert!(!all.is_empty() && (out == 0) == old, "{} {part:?}: {out} of {} outside", info.id, all.len());
        }
    }
}
