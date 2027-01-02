// SPDX-License-Identifier: MPL-2.0

//! The dark colours of the era themes: what is written can be read on what it is written on, and the light ones are not touched by them.

use uui_testkit::shot;
use uui_theme::*;
use uui_theme_era::{Classic, SevenLike, XpLike};

fn themes() -> Vec<(&'static str, Box<dyn Style>)> {
    vec![
        ("w311", Box::new(Classic::w311().with_dark(true))),
        ("w9x", Box::new(Classic::w9x().with_dark(true))),
        ("xp-like", Box::new(XpLike::modern().with_dark(true))),
        ("7-like", Box::new(SevenLike::default().with_dark(true))),
        ("w10", Box::new(Classic::w10().with_dark(true))),
        ("w10 square", Box::new(Classic::w10().square().with_dark(true))),
    ]
}

/// The contrast of two colours, as WCAG 2 defines it.
fn contrast(a: Rgb, b: Rgb) -> f64 {
    let light = |c: Rgb| {
        let part = |s: u32| {
            let v = f64::from(c >> s & 0xFF) / 255.0;
            if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * part(16) + 0.7152 * part(8) + 0.0722 * part(0)
    };
    let (a, b) = (light(a) + 0.05, light(b) + 0.05);
    if a > b { a / b } else { b / a }
}

#[test]
fn the_colours_of_a_dark_theme_can_be_read() {
    use ColorRole::*;
    let mut bad = Vec::new();
    for (name, t) in themes() {
        assert!(t.dark(), "{name}");
        for ground in [Window, View, SideBar] {
            assert!(contrast(t.color(ground), 0) < 3.0, "{name}: {ground:?} is not dark");
            for (ink, least) in [(Text, 7.0), (TextDim, 4.5), (Link, 4.0), (Error, 3.5), (TextDisabled, 2.5)] {
                let c = contrast(t.color(ink), t.color(ground));
                if c < least {
                    bad.push(format!("{name}: {ink:?} on {ground:?} is {c:.1}"));
                }
            }
        }
        let c = contrast(t.color(OnSelection), t.color(Selection));
        if c < 4.0 {
            bad.push(format!("{name}: what is chosen is {c:.1}"));
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The label of a part against what the theme paints in the middle of it.
#[test]
fn a_label_can_be_read_on_its_part() {
    use Common::*;
    let states = [State::NONE, State::HOT, State::PUSHED, State::SELECTED, State::SELECTED.with(State::HOT), State::CHECKED, State::DEFAULT];
    let parts = [
        Part::PushButton,
        Part::MenuItem,
        Part::Common(Button(ButtonKind::Standard)),
        Part::Common(Button(ButtonKind::Filled)),
        Part::Common(Button(ButtonKind::Tonal)),
        Part::Common(Button(ButtonKind::Text)),
        Part::Common(ListRow),
        Part::Common(SideItem),
        Part::Common(Tab(Place::First)),
        Part::Common(ColumnHeader(Place::First)),
        Part::Common(Chip),
        Part::Common(Segment(Place::First)),
        Part::Common(Field { kind: FieldKind::default(), notch: None }),
        Part::Common(Tooltip),
        Part::Common(StatusBar),
        Part::Common(ExpanderHeader),
        Part::Common(TaskPaneHeader),
    ];
    let mut bad = Vec::new();
    for (name, t) in themes() {
        let colors = t.default_colors().to_vec();
        for part in parts {
            for s in states {
                let s = s.with(State::ACTIVE);
                let under = t.color(if matches!(part, Part::Common(ListRow)) { ColorRole::View } else { ColorRole::Window });
                let image = shot(80, 24, under, |target| {
                    t.draw(target, part, [0, 0, 80, 24], s, &colors);
                });
                let back = image.pixels[(12 * 80 + 8) as usize];
                let ink = rgb(t.label(part, s, &colors).color);
                let c = contrast(ink, back);
                if c < 3.0 {
                    bad.push(format!("{name}: {part:?} in {s:?} has {ink:06X} on {back:06X}: {c:.1}"));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

#[test]
fn light_again_is_as_it_was() {
    assert_eq!(Classic::w9x().with_dark(true).with_dark(false), Classic::w9x());
    assert_eq!(Classic::w311().with_dark(true).with_dark(false), Classic::w311());
}
