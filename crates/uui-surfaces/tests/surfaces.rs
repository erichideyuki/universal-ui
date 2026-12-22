// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the surfaces, through the tree.

use uui_controls::{Button, CheckBox, Label};
use uui_core::{Action, Button as Pointer, CardKind, Cursor, Flex, Key, Mods, NodeId, Role, Ui, UiEvent};
use uui_surfaces::{Card, Expander, GroupBox, close_others};
use uui_testkit::{Plain, assert_partial_repaint, check, press, shot};

fn ui() -> Ui {
    uui_testkit::ui(Box::new(Plain), Box::new(Plain), (400, 300), Flex::column().pad(8).gap(8))
}

fn events(ui: &mut Ui) -> Vec<(NodeId, Action)> {
    std::iter::from_fn(|| ui.poll()).map(|e: UiEvent| (e.source, e.action)).collect()
}

fn tap(ui: &mut Ui, x: i32, y: i32) {
    ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
    ui.pointer_up(x, y);
}

#[test]
fn a_clickable_card_answers_where_no_child_does() {
    let mut ui = ui();
    let root = ui.root();
    let card = ui.add(root, Card::new(CardKind::Outlined).clickable("Invoice"));
    let label = ui.add(card, Label::new("March"));
    let inner = ui.add(card, Button::new("Open"));
    ui.layout();
    let r = ui.rect(label);
    ui.pointer_move(r[0] + 1, r[1] + 1);
    assert_eq!(ui.cursor(), Cursor::Arrow);
    tap(&mut ui, r[0] + 1, r[1] + 1);
    let b = ui.rect(inner);
    tap(&mut ui, b[0] + 2, b[1] + 2);
    assert_eq!(events(&mut ui), [(card, Action::Click), (inner, Action::Click)]);
    let c = ui.rect(card);
    ui.pointer_move(c[0] + 2, c[1] + 2);
    assert_eq!(ui.cursor(), Cursor::Hand);

    ui.focus_on(Some(card));
    press(&mut ui, Key::Enter);
    assert_eq!(events(&mut ui), [(card, Action::Click)]);
    // a key the focused child leaves alone does not press the card
    let check = ui.add(card, CheckBox::new("Paid"));
    ui.focus_on(Some(check));
    press(&mut ui, Key::Enter);
    assert_eq!(events(&mut ui), []);
    let node = ui.access().into_iter().find(|n| n.id == card).unwrap();
    assert_eq!((node.access.role, node.access.name.as_str()), (Role::Button, "Invoice"));
}

#[test]
fn a_plain_card_is_not_in_the_way() {
    let mut ui = ui();
    let root = ui.root();
    let card = ui.add(root, Card::new(CardKind::Filled));
    ui.add(card, Label::new("Text"));
    ui.layout();
    let r = ui.rect(card);
    tap(&mut ui, r[0] + 2, r[1] + 2);
    press(&mut ui, Key::Tab);
    assert_eq!((ui.focus(), events(&mut ui).len()), (None, 0));
    // Plain: padding 13 around the child
    assert_eq!(r[3] - r[1], 18 + 2 * 13);
}

#[test]
fn group_box_pads_under_its_title() {
    let mut ui = ui();
    let root = ui.root();
    let group = ui.add(root, GroupBox::new("Options"));
    let child = ui.add(group, CheckBox::new("One"));
    ui.layout();
    assert_eq!(ui.rect(child)[1] - ui.rect(group)[1], 18 + 4);
    let access = ui.access();
    assert!(access.iter().any(|n| n.id == group && n.access.role == Role::Group && n.access.name == "Options"));
}

#[test]
fn expander_opens_by_header_and_keyboard() {
    let mut ui = ui();
    let root = ui.root();
    let panel = ui.add(root, Expander::new("Advanced"));
    let inside = ui.add(panel, CheckBox::new("Log"));
    ui.layout();
    let closed = ui.rect(panel);
    assert_eq!(closed[3] - closed[1], 30);
    tap(&mut ui, closed[0] + 5, closed[1] + 5);
    assert_eq!(events(&mut ui), [(panel, Action::Open(true))]);
    ui.layout();
    let open = ui.rect(panel);
    assert!(open[3] > closed[3]);
    // the body is not the header
    tap(&mut ui, open[2] - 3, open[3] - 3);
    let c = ui.rect(inside);
    tap(&mut ui, c[0] + 2, c[1] + 2);
    assert_eq!(events(&mut ui), [(inside, Action::Toggle(true))]);
    ui.focus_on(Some(inside));
    press(&mut ui, Key::Enter);
    assert_eq!(events(&mut ui), []);
    ui.focus_on(Some(panel));
    press(&mut ui, Key::Enter);
    assert_eq!(events(&mut ui), [(panel, Action::Open(false))]);
    press(&mut ui, Key::Space);
    ui.activate_item(panel, 0);
    assert_eq!(events(&mut ui), [(panel, Action::Open(true)), (panel, Action::Open(false))]);
    let node = ui.access().into_iter().find(|n| n.id == panel).unwrap();
    assert_eq!((node.access.role, node.access.expanded), (Role::Button, Some(false)));
}

#[test]
fn focus_never_lands_on_hidden_content() {
    let mut ui = ui();
    let root = ui.root();
    let panel = ui.add(root, Expander::new("Advanced"));
    let inside = ui.add(panel, CheckBox::new("Log"));
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(panel));
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(panel));
    assert!(!ui.access().iter().any(|n| n.id == inside));
    press(&mut ui, Key::Enter);
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(inside));
    // closing it takes the focus back to the header
    ui.get_mut::<Expander>(panel).unwrap().set_open(false);
    ui.layout();
    assert_eq!(ui.focus(), Some(panel));
}

#[test]
fn an_accordion_keeps_one_panel_open() {
    let mut ui = ui();
    let root = ui.root();
    let group = [ui.add(root, Expander::new("One").open(true)), ui.add(root, Expander::new("Two"))];
    ui.layout();
    let r = ui.rect(group[1]);
    tap(&mut ui, r[0] + 5, r[1] + 5);
    let (source, action) = events(&mut ui)[0];
    assert_eq!((source, action), (group[1], Action::Open(true)));
    close_others(&mut ui, &group, source);
    assert_eq!(group.map(|id| ui.get::<Expander>(id).unwrap().is_open()), [false, true]);
}

#[test]
fn reference_sheet() {
    const SIZE: (i32, i32) = (420, 520);
    let mut ui = uui_testkit::ui(Box::new(Plain), Box::new(Plain), SIZE, Flex::column().pad(12).gap(10));
    let root = ui.root();
    for (kind, name) in [(CardKind::Filled, "Filled card"), (CardKind::Outlined, "Outlined, clickable")] {
        let card = ui.add(root, Card::new(kind).clickable(name));
        ui.add(card, Label::new(name).heading());
        ui.add(card, Label::new("Secondary text"));
    }
    let group = ui.add(root, GroupBox::new("Group box"));
    ui.add(group, CheckBox::new("First").checked(true));
    ui.add(group, CheckBox::new("Second"));
    let off = ui.add(root, GroupBox::new("Disabled group"));
    ui.add(off, CheckBox::new("Third"));
    ui.set_enabled(off, false);
    let open = ui.add(root, Expander::new("Open panel").open(true));
    ui.add(open, Label::new("Contents of the panel"));
    ui.add(open, Button::new("Apply"));
    let closed = ui.add(root, Expander::new("Closed panel"));
    ui.add(closed, Label::new("Hidden"));
    ui.focus_on(Some(closed));
    press(&mut ui, Key::Function(1));
    // over the window colour of Plain: the tree itself paints no background
    let image = shot(SIZE.0, SIZE.1, 0x00F4_F4F4, |t| ui.paint(t));
    check(env!("CARGO_MANIFEST_DIR"), "surfaces", &image);
    assert_partial_repaint(&mut ui, SIZE);
}
