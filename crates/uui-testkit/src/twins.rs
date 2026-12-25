// SPDX-License-Identifier: MPL-2.0

//! The same window twice, from left to right and from right to left.

use uui_core::shape::mirrored;
use uui_core::{Button, Direction, Key, Mirror, Mods, Ui};

use crate::{Shot, shot};

/// Two trees that are the same but for the direction, and hear the same. A door of the
/// [`Ui`] that forgets to turn something over, or does it twice, makes them different.
pub struct Twins {
    /// From left to right.
    pub ltr: Ui,
    /// From right to left.
    pub rtl: Ui,
    size: (i32, i32),
}

impl Twins {
    /// Two trees built by `build`, in windows of this size.
    pub fn new(size: (i32, i32), mut build: impl FnMut() -> Ui) -> Twins {
        let (ltr, mut rtl) = (build(), build());
        rtl.set_direction(Direction::Rtl);
        let mut twins = Twins { ltr, rtl, size };
        twins.each(|ui| ui.resize(size.0, size.1));
        twins
    }

    /// The same for both, where no place is told.
    pub fn each<R>(&mut self, mut f: impl FnMut(&mut Ui) -> R) -> (R, R) {
        (f(&mut self.ltr), f(&mut self.rtl))
    }

    /// The same with a pixel of the first one, or where that is on the other.
    pub fn at<R>(&mut self, x: i32, mut f: impl FnMut(&mut Ui, i32) -> R) -> (R, R) {
        (f(&mut self.ltr, x), f(&mut self.rtl, self.size.0 - 1 - x))
    }

    /// The pointer goes to a place of the first one.
    pub fn move_to(&mut self, x: i32, y: i32) {
        self.at(x, |ui, x| ui.pointer_move(x, y));
    }

    /// A press and a release.
    pub fn click(&mut self, x: i32, y: i32) {
        self.at(x, |ui, x| {
            ui.pointer_down(x, y, 1, Button::Main, Mods::default());
            ui.pointer_up(x, y);
        });
    }

    /// A key: the arrows of the second one are the other way.
    pub fn key(&mut self, key: Key, mods: Mods) {
        self.ltr.key(key, mods);
        let key = match key {
            Key::Left => Key::Right,
            Key::Right => Key::Left,
            _ => key,
        };
        self.rtl.key(key, mods);
    }

    /// [`check_turned`], for the two of them.
    #[track_caller]
    pub fn check(&mut self, what: &str) -> Shot {
        check_turned(&mut self.ltr, &mut self.rtl, self.size, what)
    }
}

/// Compares a tree with the same one from right to left: the pictures, with the second one painted turned over, and
/// where every node and item is. The answer is the picture of the first.
///
/// # Panics
/// When they are different, with `what`.
#[track_caller]
pub fn check_turned(ltr: &mut Ui, rtl: &mut Ui, (w, h): (i32, i32), what: &str) -> Shot {
    let one = shot(w, h, 0x00FF_00FF, |t| ltr.paint(t));
    // turned over twice nothing is upright: text and icons are those of the first
    let other = shot(w, h, 0x00FF_00FF, |t| rtl.paint(&mut Mirror { target: t, sum: w }));
    let wrong = one.pixels.iter().zip(&other.pixels).position(|(a, b)| a != b).map(|i| (i as i32 % w, i as i32 / w));
    assert_eq!(wrong, None, "{what}: the first pixel that is not the same");
    let turned = |mut nodes: Vec<uui_core::AccessNode>| {
        nodes.iter_mut().for_each(|n| n.rect = mirrored(n.rect, w));
        nodes
    };
    assert_eq!(ltr.access(), turned(rtl.access()), "{what}");
    for id in ltr.tab_order() {
        let hidden = ltr.rect(id) == [0; 4];
        assert_eq!(ltr.rect(id), if hidden { [0; 4] } else { mirrored(rtl.rect(id), w) }, "{what}");
    }
    assert_eq!((ltr.focus(), ltr.layer_count()), (rtl.focus(), rtl.layer_count()), "{what}");
    one
}
