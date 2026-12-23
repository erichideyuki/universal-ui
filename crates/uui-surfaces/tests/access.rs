// SPDX-License-Identifier: MPL-2.0

//! What a screen reader is told of the surfaces.

use uui_controls::{Button, Label};
use uui_core::{AccessAction, Action, Align, CardKind, Flex, Role, Ui};
use uui_surfaces::{Card, Expander, GroupBox};
use uui_testkit::{Plain, assert_accessible};

fn screen() -> Ui {
    uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 400), Flex::column().pad(8).gap(8).align(Align::Start))
}

#[test]
fn an_expander_opens_and_its_body_comes_after_it() {
    let mut ui = screen();
    let panel = ui.add(ui.root(), Expander::new("Details"));
    let inside = ui.add(panel, Button::new("Change"));
    assert_accessible(&mut ui);
    assert_eq!(ui.access().len(), 1);
    assert!(ui.access_do(panel, None, AccessAction::Collapse) && ui.poll().is_none());
    assert!(ui.access_do(panel, None, AccessAction::Expand));
    assert_eq!(ui.poll().map(|e| e.action), Some(Action::Open(true)));
    assert_accessible(&mut ui);
    let nodes: Vec<_> = ui.access().into_iter().map(|n| (n.id, n.depth, n.access.expanded)).collect();
    assert_eq!(nodes, [(panel, 0, Some(true)), (inside, 0, None)]);
    // some screen readers press the middle of it, which has to be in the header
    let r = ui.access()[0].rect;
    assert!(r[3] <= ui.rect(inside)[1]);
    let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    ui.pointer_down(x, y, 1, uui_core::Button::Main, uui_core::Mods::default());
    ui.pointer_up(x, y);
    assert_eq!(ui.poll().map(|e| e.action), Some(Action::Open(false)));
}

#[test]
fn groups_and_cards() {
    let mut ui = screen();
    let root = ui.root();
    let group = ui.add(root, GroupBox::new("Options"));
    let first = ui.add(group, Button::new("One"));
    let bare = ui.add(root, GroupBox::new(""));
    ui.add(bare, Button::new("Two"));
    let card = ui.add(root, Card::new(CardKind::Filled).clickable("Invoice 12"));
    let note = ui.add(card, Label::new("Due tomorrow"));
    let plain = ui.add(root, Card::new(CardKind::Filled));
    ui.add(plain, Label::new("Text"));
    assert_accessible(&mut ui);
    let nodes = ui.access();
    let of = |id| nodes.iter().find(|n| n.id == id).map(|n| (n.access.role, n.depth));
    assert_eq!((of(group), of(first)), (Some((Role::Group, 0)), Some((Role::Button, 1))));
    assert_eq!((of(card), of(note)), (Some((Role::Button, 0)), Some((Role::Text, 0))));
    assert_eq!((of(bare), of(plain)), (None, None));
}
