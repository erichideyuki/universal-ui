// SPDX-License-Identifier: MPL-2.0

//! What a state of a button costs to paint, over what is behind it: the smallest of many times, in microseconds. No window.
//!
//!   cargo run --release -p uui-bench --example buttons [SCALE in thousandths]

use std::hint::black_box;
use std::time::Instant;

use uui_core::{ButtonForm, ButtonKind, ButtonSize, Common, Part, Scale, State, Style, Theme};
use uui_testkit::shot;
use uui_theme_material::{Material, Seed};

fn main() {
    let scale = Scale::ratio(std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(1000), 1000);
    let mut theme = Material::new(Seed::Purple, false);
    theme.set_scale(scale);
    let states = [("rest", State::NONE), ("hot", State::HOT), ("pushed", State::HOT.with(State::PUSHED)), ("focused", State::FOCUSED), ("disabled", State::DISABLED)];
    println!("{:<20}{}", "", states.map(|s| format!("{:>10}", s.0)).concat());
    for kind in [ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Elevated, ButtonKind::Outlined] {
        for size in ButtonSize::ALL {
            let part = Part::Common(Common::FormedButton(kind, ButtonForm { size: Some(size), ..ButtonForm::default() }));
            let h = scale.px(theme.button(Some(size)).height);
            let (w, edge) = (scale.px(theme.button(Some(size)).pad * 2 + 60), scale.px(16));
            let r = [edge, edge, edge + w, edge + h];
            let cost = states.map(|(_, state)| {
                // the time of one image without the button goes out
                let time = |draw: bool| {
                    let mut best = u128::MAX;
                    for _ in 0..60 {
                        let start = Instant::now();
                        black_box(shot(w + 2 * edge, h + 2 * edge, 0x00FF_FFFF, |t| {
                            if draw {
                                let _ = theme.draw(t, part, r, state, theme.default_colors());
                            }
                        }));
                        best = best.min(start.elapsed().as_nanos());
                    }
                    best
                };
                format!("{:>10.1}", time(true).saturating_sub(time(false)) as f64 / 1000.0)
            });
            println!("{:<20}{}", format!("{kind:?} {size:?}"), cost.concat());
        }
    }
}
