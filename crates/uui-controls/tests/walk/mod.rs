// SPDX-License-Identifier: MPL-2.0

//! A tree in both directions that hears the same, as if by chance: used by the tests of this
//! crate and of those that build on it.

use uui_core::{Button, Key, Mods, Ui};
use uui_testkit::Twins;

/// After each step the two are the same picture, one of them turned over, with every item in its place. `open` is
/// for the layers, which a change of direction may close.
pub fn walk(name: &str, size: (i32, i32), steps: u32, build: impl FnMut() -> Ui, open: impl Fn(&mut Ui)) {
    const KEYS: [Key; 10] = [Key::Left, Key::Right, Key::Right, Key::Up, Key::Down, Key::Down, Key::Tab, Key::Enter, Key::Space, Key::Escape];
    let mut twins = Twins::new(size, build);
    let mut dice = 7u32;
    let mut roll = |of: i32| {
        dice = dice.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (dice >> 8) as i32 % of
    };
    twins.each(|ui| {
        ui.tick(1000);
        ui.layout();
        open(ui);
    });
    twins.check(name);
    for step in 0..steps {
        let (x, y, what) = (roll(size.0), roll(size.1), roll(8));
        match what {
            0 | 1 => twins.move_to(x, y),
            2 | 3 => twins.click(x, y),
            4 => {
                let to = roll(size.0);
                twins.at(x, |ui, x| ui.pointer_down(x, y, 1, Button::Main, Mods::default()));
                twins.move_to(to, y);
                twins.at(to, |ui, x| ui.pointer_up(x, y));
            }
            5 => {
                let dy = roll(80) - 40;
                twins.at(x, |ui, x| ui.wheel(x, y, dy));
            }
            _ => twins.key(KEYS[roll(KEYS.len() as i32) as usize], Mods::default()),
        }
        let (one, other) = twins.each(|ui| std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect::<Vec<_>>());
        let what = format!("{name}, step {step}: {what} at {x}, {y}");
        assert_eq!(one, other, "{what}");
        twins.each(|ui| ui.tick(2000 + step * 400));
        twins.check(&what);
    }
}
