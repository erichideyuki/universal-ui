// SPDX-License-Identifier: MPL-2.0

//! What a part paints while its state changes: from the look of one state to that of the other, with no jump at the ends and nothing out of its place.

use uui_testkit::every::every_part;
use uui_testkit::{Shot, shot};
use uui_theme::*;
use uui_theme_material::{Material, Seed};

const BITS: [State; 9] =
    [State::HOT, State::PUSHED, State::FOCUSED, State::ERROR, State::CHECKED, State::MIXED, State::SELECTED, State::OPEN, State::DISABLED];
const SIZE: (i32, i32) = (96, 48);
const MARGIN: i32 = 24;
const R: Rect = [MARGIN, MARGIN, MARGIN + SIZE.0, MARGIN + SIZE.1];

fn themes() -> [Material; 5] {
    let mut large = Material::new(Seed::Green, true);
    large.set_scale(Scale::ratio(3, 2));
    let expressive = |dark| Material::new(Seed::Orange, dark).expressive(true);
    [Material::new(Seed::Purple, false), Material::dense(Seed::Blue, true), large, expressive(false), expressive(true).density(2)]
}

fn area(part: Part, theme: &Material) -> Rect {
    // the marks have a size of their own
    match theme.preferred(part) {
        Some((w, h)) if matches!(part, Part::CheckBox | Part::RadioButton | Part::DropButton) => {
            let s = theme.tuning().scale;
            [MARGIN, MARGIN, MARGIN + s.px(w), MARGIN + s.px(h)]
        }
        _ => R,
    }
}

fn paint(theme: &Material, part: Part, fade: Fade) -> Shot {
    let r = area(part, theme);
    shot(SIZE.0 + 2 * MARGIN, SIZE.1 + 2 * MARGIN, 0x7F9FBF, |t| {
        if fade.is_rest() {
            theme.draw(t, part, r, fade.state(), theme.default_colors());
        } else {
            theme.draw_moving(t, part, r, &Moving { fade, inks: &[] });
        }
    })
}

/// The most that a pixel differs in a channel.
fn most(a: &Shot, b: &Shot) -> u32 {
    let far = |p: u32, q: u32| [0, 8, 16].iter().map(|s| (p >> s & 0xFF).abs_diff(q >> s & 0xFF)).max().unwrap();
    a.pixels.iter().zip(&b.pixels).map(|(p, q)| far(*p, *q)).max().unwrap()
}

fn moves(theme: &Material, part: Part, bit: State, shape: bool, on: bool) -> bool {
    // as the engine sorts them
    let animation = match bit {
        _ if shape => Animation::Shape,
        State::CHECKED | State::MIXED => Animation::Toggle,
        State::SELECTED if part == Part::MenuItem => Animation::State,
        State::SELECTED => Animation::Selection,
        State::OPEN => Animation::Expand,
        _ => Animation::State,
    };
    theme.moves(Change { animation, part, state: bit, on }).is_some()
}

/// Every change of a bit that the theme moves: the part, the state it goes to, the bit, and which of the two movements it has.
fn changes(theme: &Material, mut each: impl FnMut(Part, State, State, (bool, bool))) {
    for part in every_part() {
        if matches!(part, Part::Common(c) if !theme.draws(c)) {
            continue;
        }
        for bit in BITS {
            for other in [State::NONE, State::HOT, State::FOCUSED, State::SELECTED, State::CHECKED] {
                for on in [true, false] {
                    let to = if on { other.with(bit) } else { other.without(bit) };
                    let both = (moves(theme, part, bit, false, on), moves(theme, part, bit, true, on));
                    // a box is not checked and mixed at a time
                    let odd = other == State::CHECKED && bit == State::MIXED;
                    if other != bit && !odd && (both.0 || both.1) {
                        each(part, to, bit, both);
                    }
                }
            }
        }
    }
}

fn at(to: State, bit: State, (color, shape): (bool, bool), share: i32) -> Fade {
    let mut fade = Fade::rest(to);
    if color {
        fade = fade.with(bit, false, share);
    }
    if shape {
        fade = fade.with(bit, true, share);
    }
    fade
}

#[test]
fn a_change_starts_at_one_look_and_ends_at_the_other() {
    for theme in themes() {
        changes(&theme, |part, to, bit, both| {
            let on = to.has(bit);
            let from = if on { to.without(bit) } else { to.with(bit) };
            let (start, end) = if on { (0, ONE) } else { (ONE, 0) };
            let arrives = most(&paint(&theme, part, at(to, bit, both, end)), &paint(&theme, part, Fade::rest(to)));
            assert!(arrives <= 2, "{part:?} to {to:?} by {bit:?}: the last frame is {arrives} away");
            // what has no movement of its own is already as it ends: a ring that is gone, a mark that only fades
            if both == (true, true) || (both.0 && !matches!(bit, State::FOCUSED)) {
                let leaves = most(&paint(&theme, part, at(to, bit, both, start)), &paint(&theme, part, Fade::rest(from)));
                let ring = if bit == State::FOCUSED { 255 } else { 3 };
                assert!(leaves <= ring, "{part:?} to {to:?} by {bit:?}: the first frame is {leaves} away");
            }
        });
    }
}

#[test]
fn no_frame_leaves_the_place_of_the_part() {
    for theme in themes() {
        let scale = theme.tuning().scale;
        changes(&theme, |part, to, bit, both| {
            let (r, reach) = (area(part, &theme), scale.px(theme.reach(part)));
            for share in [1, ONE / 3, ONE * 9 / 10, ONE + ONE / 50] {
                let image = paint(&theme, part, at(to, bit, both, share));
                for (i, _) in image.pixels.iter().enumerate().filter(|(_, p)| **p != 0x7F9FBF) {
                    let (x, y) = (i as i32 % image.width, i as i32 / image.width);
                    let inside = x >= r[0] - reach && x < r[2] + reach && y >= r[1] - reach && y < r[3] + reach;
                    assert!(inside, "{part:?} to {to:?} by {bit:?} at {share}: a pixel at {x}, {y}");
                }
            }
        });
    }
}

/// A theme says how long; nothing it shows is long enough to wait for.
#[test]
fn every_movement_is_short() {
    for theme in themes() {
        changes(&theme, |part, to, bit, _| {
            for animation in Animation::ALL {
                if let Some(m) = theme.moves(Change { animation: *animation, part, state: bit, on: to.has(bit) }) {
                    assert!((50..=700).contains(&m.length()), "{part:?} {animation:?} {bit:?}: {} ms", m.length());
                }
            }
        });
        for part in [Part::MenuPopup, Part::Common(Common::Dialog { foot: 0 }), Part::Common(Common::Snackbar), Part::Common(Common::SideBar), Part::Common(Common::Tooltip)] {
            for on in [true, false] {
                let p = theme.passage(part, on);
                let all = [p.fade, p.slide.map(|s| s.0), p.grow.map(|g| g.how), p.scrim];
                let longest = all.into_iter().flatten().map(|m| m.length()).max().unwrap();
                assert!(longest <= if on { 500 } else { 250 }, "{part:?} on={on}: {longest} ms");
            }
        }
    }
}

/// The springs are tokens: another value reaches every movement that has them.
#[test]
fn the_springs_are_tokens() {
    let mut theme = Material::new(Seed::Purple, false);
    let thumb = Change { animation: Animation::Toggle, part: Part::Common(Common::Switch { position: 0 }), state: State::NONE, on: true };
    assert_eq!(theme.moves(thumb), Some(Move::spring(900, 1400)));
    assert!(theme.set_token("md.sys.motion.spring.fast.spatial.damping", Value::parse("0.6")) && theme.set_token("md.sys.motion.spring.fast.spatial.stiffness", Value::parse("800")));
    assert_eq!(theme.moves(thumb), Some(Move::spring(600, 800)));
}

/// The contrast of two colours, from 1 to 21, as WCAG 2 says.
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let light = |c: Rgb| {
        let part = |shift: u32| {
            let v = f64::from(c >> shift & 0xFF) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0) + 0.05
    };
    let (a, b) = (light(a), light(b));
    a.max(b) / a.min(b)
}

/// Where the face goes from light to dark and the label from dark to light, they are never the same on the way.
#[test]
fn a_label_can_be_read_while_its_part_is_chosen() {
    let mut seen = 0;
    for theme in themes() {
        changes(&theme, |part, to, bit, both| {
            let labelled = matches!(part, Part::PushButton | Part::Common(Common::Button(_) | Common::IconButton(_) | Common::Segment(_) | Common::Chip | Common::CalendarDay));
            if !(labelled && both.0 && matches!(bit, State::SELECTED | State::CHECKED)) {
                return;
            }
            let r = area(part, &theme);
            let ink = |share: i32| rgb(theme.label_moving(part, &Fade::rest(to).with(bit, false, share), theme.default_colors()).color);
            let read = |share: i32| {
                let (fade, ink) = (Fade::rest(to).with(bit, false, share), ink(share));
                let image = shot(SIZE.0 + 2 * MARGIN, SIZE.1 + 2 * MARGIN, theme.color(ColorRole::Window), |t| theme.draw_moving(t, part, r, &Moving { fade, inks: &[] }));
                contrast(ink, image.at((r[0] + r[2]) / 2, (r[1] + r[3]) / 2))
            };
            let rest = read(0).min(read(ONE));
            let least = (1..64).map(|i| read(ONE * i / 64)).fold(f64::MAX, f64::min);
            // where the two colours of the label read the same, each is half of the way between them from the face, and the layer of the pointer is over it
            assert!(least >= rest.min(contrast(ink(0), ink(ONE)).sqrt() * 0.85), "{} {part:?} to {to:?} by {bit:?}: {rest} at rest and {least} on the way", theme.name());
            seen += 1;
        });
    }
    assert!(seen > 100);
}

#[test]
fn the_handles_answer_to_a_press() {
    for theme in themes() {
        let s = theme.tuning().scale;
        let paint = |part: Common, (w, h): (i32, i32), state: State| {
            shot(s.px(w), s.px(h), 0x7F9FBF, |t| _ = theme.draw(t, Part::Common(part), [0, 0, s.px(w), s.px(h)], state, theme.default_colors()))
        };
        for (position, at, rest) in [(0, 16, 16), (1000, 36, 24)] {
            // how wide the colour of the middle of the handle is there
            let wide = |state| {
                let image = paint(Common::Switch { position }, (52, 32), state);
                let same = |x: &i32| image.at(*x, s.px(16)) == image.at(s.px(at), s.px(16));
                ((0..s.px(at)).rev().take_while(same).count() + (s.px(at)..s.px(52)).take_while(same).count()) as i32
            };
            for (state, want) in [(State::NONE, rest), (State::PUSHED, 28)] {
                assert!((wide(state) - s.px(want)).abs() <= 2, "{} {state:?}: {} for {want}", theme.name(), wide(state));
            }
        }
        let thumb = |state| paint(Common::SliderThumb, (4, 44), state).pixels.iter().filter(|p| **p != 0x7F9FBF).count();
        assert!(thumb(State::PUSHED) < thumb(State::NONE), "{}", theme.name());
        for part in [Common::Switch { position: 0 }, Common::SliderThumb] {
            assert!(moves(&theme, Part::Common(part), State::PUSHED, true, true), "{} {part:?}", theme.name());
        }
    }
}

struct Drawer;

impl uui_core::Widget for Drawer {
    fn measure(&self, _: &mut uui_core::Measure<'_>, max: (i32, i32)) -> (i32, i32) {
        (100, max.1)
    }
    fn paint(&self, cx: &mut uui_core::Paint<'_>) {
        cx.common(Common::SideBar, cx.rect, State::NONE);
    }
}

/// A spring that goes past its end does not take a drawer off the edge of the window.
#[test]
fn a_drawer_stays_at_the_edge() {
    for expressive in [false, true] {
        let theme = || Box::new(Material::new(Seed::Purple, false).expressive(expressive));
        let mut ui = uui_testkit::ui(theme(), theme(), (300, 60), uui_core::Flex::column());
        let see = |ui: &mut uui_core::Ui, now: u32| {
            ui.tick(now);
            ui.take_damage();
            shot(300, 60, 0xFFFFFF, |t| ui.paint(t))
        };
        see(&mut ui, 1000);
        ui.open_layer(Box::new(Drawer), uui_core::Layer { anchor: uui_core::Anchor::LeftEdge, modal: true, light: true, takes_focus: true }, None);
        see(&mut ui, 1000);
        let wide: Vec<usize> = (1..100).map(|i| {
            let image = see(&mut ui, 1000 + 8 * i);
            (0..300).take_while(|x| image.at(*x, 30) == theme().color(ColorRole::SideBar)).count()
        }).collect();
        assert!(wide.windows(2).all(|w| w[0] <= w[1]) && wide[2] < 100 && wide[98] == 100, "expressive {expressive}: {wide:?}");
    }
}
