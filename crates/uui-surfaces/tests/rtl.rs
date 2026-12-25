// SPDX-License-Identifier: MPL-2.0

//! The surfaces in a window from right to left.

#[path = "../../uui-controls/tests/walk/mod.rs"]
mod walk;

use uui_controls::{Button, Label};
use uui_core::{Align, CardKind, Flex};
use uui_surfaces::{Card, Expander, GroupBox};
use uui_testkit::{Plain, ui};

#[test]
fn turned_over_twice_they_are_the_same() {
    walk::walk("surfaces", (300, 300), 150, || {
        let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (300, 300), Flex::column().pad(8).gap(8).align(Align::Start));
        let root = ui.root();
        let group = ui.add(root, GroupBox::new("Options"));
        ui.add(group, Button::new("One"));
        let card = ui.add(root, Card::new(CardKind::Outlined).clickable("Invoice"));
        ui.add(card, Label::new("Due tomorrow"));
        let panel = ui.add(root, Expander::new("Details"));
        ui.add(panel, Button::new("Change"));
        ui
    }, |_| {});
}
