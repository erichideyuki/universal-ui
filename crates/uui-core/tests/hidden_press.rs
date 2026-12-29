// SPDX-License-Identifier: MPL-2.0

//! A press that takes what was pressed out of sight: nothing holds the pointer, and what comes under it is seen as
//! such.

use std::cell::Cell;
use std::rc::Rc;

use uui_core::*;
use uui_testkit::{Plain, assert_partial_repaint, shot_ui, ui};

/// Two places over each other: the first one until it is pressed, and then the second.
struct Swap(Rc<Cell<bool>>);

impl Widget for Swap {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let kids = cx.children();
        cx.place(kids[usize::from(self.0.get())], [r[0], r[1], r[0] + 60, r[1] + 30]);
    }
}

/// Paints its items by itself: it is told where the pointer is, and asks for the paint of what that lights.
#[derive(Default)]
struct Items {
    lit: bool,
    ups: Rc<Cell<u32>>,
    swapped: Rc<Cell<bool>>,
}

impl Widget for Items {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (60, 30)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let lit = self.lit && cx.state.has(State::HOT);
        cx.target.fill(cx.rect, if lit { 0xFF_0000 } else { 0x00_00FF });
    }
    fn hoverable(&self) -> bool {
        true
    }
    fn repaints_items(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { .. } => {
                self.swapped.set(true);
                cx.relayout();
            }
            Event::Move { .. } if !self.lit => {
                self.lit = true;
                cx.redraw();
            }
            Event::Up { .. } => self.ups.set(self.ups.get() + 1),
            _ => {}
        }
        true
    }
}

#[test]
fn what_a_press_takes_out_of_sight_holds_nothing() {
    let swapped = Rc::new(Cell::new(false));
    let ups = Rc::new(Cell::new(0));
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 100), Swap(swapped.clone()));
    let root = ui.root();
    for _ in 0..2 {
        ui.add(root, Items { ups: ups.clone(), swapped: swapped.clone(), ..Items::default() });
    }
    shot_ui(&mut ui, (200, 100));
    ui.pointer_down(10, 10, 1, Button::Main, Mods::default());
    assert!(swapped.get());
    // the one that came under the pointer is lit, and stays so
    let lit = shot_ui(&mut ui, (200, 100));
    assert_eq!(lit.at(10, 10), 0xFF_0000);
    assert_partial_repaint(&mut ui, (200, 100));
    ui.pointer_up(10, 10);
    assert_eq!(ups.get(), 0, "the press was over one that went");
    assert_eq!(shot_ui(&mut ui, (200, 100)).at(10, 10), 0xFF_0000);
}
