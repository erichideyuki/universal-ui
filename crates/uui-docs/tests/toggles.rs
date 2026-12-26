// SPDX-License-Identifier: MPL-2.0

//! Whether a toggle button is on is seen in every theme, light and dark, at rest and under the pointer: in the button itself,
//! and not only in its icon.

use uui_core::{ButtonForm, ButtonKind, ButtonSize, Common, IconButtonKind, Part, State, nearest};
use uui_docs::{Choice, THEMES, make};
use uui_testkit::shot;

#[test]
fn a_toggle_shows_whether_it_is_on() {
    let mut same = Vec::new();
    for (style, theme) in THEMES.iter().enumerate() {
        for dark in [false, true] {
            let (style, _) = make(&Choice { style, frame: style, dark, ..Choice::default() });
            for size in [None, Some(ButtonSize::Medium)] {
                let form = ButtonForm { size, square: false, toggle: true };
                let buttons = [ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined, ButtonKind::Elevated].map(|k| Common::FormedButton(k, form));
                let icons = [IconButtonKind::Standard, IconButtonKind::Filled, IconButtonKind::Tonal, IconButtonKind::Outlined].map(|k| Common::FormedIconButton(k, form));
                for part in buttons.into_iter().chain(icons) {
                    for state in [State::NONE, State::HOT] {
                        let paint = |s: State| {
                            let own = Part::Common(part);
                            let (own, s) = if style.draws(part) { (own, s) } else { nearest(own, s).unwrap() };
                            let colors = style.default_colors();
                            (style.label(own, s, colors).color, shot(90, 60, 0x0080_8080, |t| _ = style.draw(t, own, [10, 10, 80, 50], s, colors)).pixels)
                        };
                        let (off, on) = (paint(state), paint(state.with(State::CHECKED)));
                        let changed = off.1.iter().zip(&on.1).filter(|(a, b)| a != b).count();
                        // a line around it at least, or another colour of what is in it
                        if changed < 100 && off.0 == on.0 {
                            same.push(format!("{} dark={dark} {part:?} {state:?}: {changed} pixels", theme.id));
                        }
                    }
                }
            }
        }
    }
    assert!(same.is_empty(), "{} the same:\n{}", same.len(), same.join("\n"));
}
