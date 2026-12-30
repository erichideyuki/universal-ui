// SPDX-License-Identifier: MPL-2.0

use std::cell::RefCell;
use std::rc::Rc;

use uui_controls::{Button, Label};
use uui_core::{Action, Align, ColorRole, Flex, NodeId, Paint, Rect, Ui, UiEvent};
use uui_lists::{List, ListItem, SelectionMode};

const COLORS: [u32; 4] = [0x2F5D9E, 0x2E7D5B, 0xB4552D, 0x6B4C9A];

/// A small slide 160 by 90: a band with the colour of its theme, a title, and lines or bars.
fn slide(cx: &mut Paint<'_>, r: Rect, color: u32, bars: bool) {
    let at = |[a, b, c, d]: Rect| {
        let (x, y) = (|v: i32| r[0] + (r[2] - r[0]) * v / 160, |v: i32| r[1] + (r[3] - r[1]) * v / 90);
        [x(a), y(b), x(c), y(d)]
    };
    cx.target.fill(r, 0xC8C8C8);
    cx.target.fill(at([1, 1, 159, 89]), 0xFFFFFF);
    cx.target.fill(at([1, 1, 159, 26]), color);
    cx.target.fill(at([12, 10, 96, 17]), 0xFFFFFF);
    for i in 0..4 {
        let part = if bars { [20 + i * 32, 74 - i * 9, 38 + i * 32, 80] } else { [12, 38 + i * 11, 140 - i * 22, 42 + i * 11] };
        cx.target.fill(at(part), if bars { color } else { 0x9A9A9A });
    }
}

pub fn build(ui: &mut Ui, at: NodeId) -> impl FnMut(&mut Ui, UiEvent) + use<> {
    let row = ui.add(at, Flex::row().align(Align::Start).gap(16));

    // What the app keeps of each slide goes with its row: the number of its colour, and what is on it.
    let deck = Rc::new(RefCell::new(vec![(0, false), (1, true), (2, false), (3, true), (0, false)]));
    let shown = deck.clone();
    let slides = List::new(["Opening", "Numbers", "Plans", "Costs", "Questions"]).named("Slides").mode(SelectionMode::Multiple).selected(0);
    let paint = move |cx: &mut Paint<'_>, row: usize, r: Rect| {
        let (color, bars) = shown.borrow()[row];
        slide(cx, r, COLORS[color], bars);
    };
    let slides = ui.add(row, slides.pictures((128, 72), paint).text_below().visible_rows(3).movable());
    ui.set_grow(slides, 2);

    let side = ui.add(row, Flex::column().gap(12));
    ui.set_grow(side, 3);
    let files = [("Annual report", "24 slides"), ("New office", "9 slides"), ("Training", "31 slides")].map(|(name, size)| ListItem::new(name).secondary(size));
    ui.add(side, List::new(files).named("Recent").pictures((64, 36), |cx: &mut Paint<'_>, row: usize, r: Rect| slide(cx, r, COLORS[row + 1], row == 0)).visible_rows(3));
    let color = ui.add(side, Button::new("Another colour"));
    let told = ui.add(side, Label::new("Drag a slide, or use Alt with Up and Down.").color(ColorRole::TextDim).wrap());

    move |ui, event| match event.action {
        Action::Moved if event.source == slides => {
            let Some(moved) = ui.get::<List>(slides).and_then(List::moved).cloned() else { return };
            moved.apply(&mut deck.borrow_mut());
            let text = format!("Moved to place {}.", moved.to + 1);
            ui.get_mut::<Label>(told).unwrap().set_text(&text);
        }
        Action::Click if event.source == color => {
            let list = ui.get_mut::<List>(slides).unwrap();
            for row in list.selection().clone() {
                let slide = &mut deck.borrow_mut()[row];
                slide.0 = (slide.0 + 1) % COLORS.len();
                list.picture_changed(row);
            }
        }
        _ => {}
    }
}
