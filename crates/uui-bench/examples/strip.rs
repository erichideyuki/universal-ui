// SPDX-License-Identifier: MPL-2.0

//! Frames of what moves, one below the other, in a PPM image:
//!   cargo run --release -p uui-bench --example strip -- FILE

use uui_docs::{Choice, THEMES, make};
use uui_render_soft::Pixels;
use uui_core::{ButtonKind, Common, Ink, Part, State, Target};

fn main() {
    let file = std::env::args().nth(1).expect("a file");
    let (w, h) = (1500, 1010);
    let mut pixels = vec![0xFFFFFF; w * h];
    let mut t = Pixels::new(&mut pixels, w as i32, h as i32);
    for (col, name) in ["material", "winui", "macos", "ios"].into_iter().enumerate() {
        let style = THEMES.iter().position(|t| t.id == name).unwrap();
        let (theme, _) = make(&Choice { style, ..Choice::default() });
        let x = 10 + col as i32 * 370;
        for i in 0..20 {
            let (clock, y) = (i as u32 * 100, 10 + i * 30);
            theme.draw(&mut t, Part::Common(Common::ProgressBusy { clock }), [x, y + 8, x + 280, y + 12], State::NONE, theme.default_colors());
            theme.draw(&mut t, Part::Common(Common::ProgressRingBusy { clock }), [x + 300, y - 6, x + 326, y + 20], State::NONE, theme.default_colors());
        }
    }
    let style = THEMES.iter().position(|t| t.id == "material").unwrap();
    let (theme, _) = make(&Choice { style, ..Choice::default() });
    let two = |r: [i32; 4], age: u32| {
        // held 300 ms; another press comes at 200 ms after the release
        let mut inks = vec![Ink { at: Some((r[0] + (r[2] - r[0]) / 4, r[1] + 20)), age, left: age.checked_sub(300) }];
        if age >= 500 {
            inks.push(Ink { at: Some((r[2] - (r[2] - r[0]) / 5, r[1] + 20)), age: age - 500, left: age.checked_sub(700) });
        }
        inks.retain(|i| i.left.is_none_or(|l| l < 750));
        inks
    };
    for (i, age) in (0..14).map(|i| (i, 40 + i as u32 * 90)) {
        let (x, y) = (10 + (i % 7) * 210, 640 + (i / 7) * 180);
        for (kind, r) in [(ButtonKind::Filled, [x, y, x + 190, y + 40]), (ButtonKind::Outlined, [x, y + 50, x + 190, y + 90])] {
            theme.draw_ink(&mut t, Part::Common(Common::Button(kind)), r, State::HOT, &two(r, age));
        }
        let r = [x, y + 100, x + 190, y + 160];
        t.fill(r, 0xF4F4F8);
        theme.draw_ink(&mut t, Part::Common(Common::ListRow), r, State::HOT, &two(r, age));
    }
    let mut out = format!("P6 {w} {h} 255\n").into_bytes();
    out.extend(pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]));
    std::fs::write(file, out).unwrap();
}
