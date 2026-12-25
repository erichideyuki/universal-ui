// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the surfaces, through the tree.

use uui_controls::{Button, CheckBox, Label};
use uui_core::{
    Action, Button as Pointer, CardKind, Common, Cursor, Flex, Key, Mods, NodeId, Part, Role, Size, State, TextRole, Ui, UiEvent, Value,
};
use uui_surfaces::{Card, Expander, GroupBox, close_others};
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, Recorder, assert_partial_repaint, check, press, shot, shot_ui};

fn ui() -> Ui {
    uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 300), Flex::column().pad(8).gap(8))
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

/// A window with one of each surface: card, group and its child, expander and
/// its child.
fn every_surface(ui: &mut Ui) -> [NodeId; 6] {
    let root = ui.root();
    let card = ui.add(root, Card::new(CardKind::Outlined).clickable("Card").pad(9).gap(3));
    let in_card = ui.add(card, Label::new("Text"));
    ui.add(card, Label::new("Text"));
    let group = ui.add(root, GroupBox::new("Group"));
    let in_group = ui.add(group, CheckBox::new("One"));
    let panel = ui.add(root, Expander::new("Panel").open(true));
    let in_panel = ui.add(panel, CheckBox::new("Two"));
    ui.layout();
    [card, in_card, group, in_group, panel, in_panel]
}

#[test]
fn paddings_are_converted_once_at_every_scale() {
    const SIZE: (i32, i32) = (900, 900);
    let mut ui = ui();
    ui.resize(SIZE.0, SIZE.1);
    let [card, in_card, group, in_group, panel, in_panel] = every_surface(&mut ui);
    for scale in SCALES {
        ui.set_scale(scale);
        ui.layout();
        let start = |a: NodeId, b: NodeId| (ui.rect(b)[0] - ui.rect(a)[0], ui.rect(b)[1] - ui.rect(a)[1]);
        let (pad, line) = (ui.env.size(Size::CardPad), ui.env.line(TextRole::Body));
        assert_eq!(start(card, in_card), (ui.env.px(9), ui.env.px(9)));
        assert_eq!(ui.rect(card)[3] - ui.rect(card)[1], 2 * ui.env.px(9) + ui.env.px(3) + 2 * line);
        assert_eq!(start(group, in_group), (pad, line + ui.env.size(Size::Gap) / 2));
        assert_eq!(start(panel, in_panel), (pad, ui.env.size(Size::SideItem) + pad));
        assert_partial_repaint(&mut ui, SIZE);
    }
}

/// The part of a group below its title is painted without it: painted row by row it is the whole one, also with
/// letters that leave their line.
#[test]
fn a_group_painted_row_by_row_is_the_whole_one() {
    const SIZE: (i32, i32) = (200, 160);
    for scale in SCALES {
        for tokens in [&[][..], &[("uui.text.body.line", 1)], &[("uui.text.body.size", 30)], &[("uui.text.body.size", 30), ("uui.text.body.line", 3)]] {
            let mut ui = ui();
            ui.resize(SIZE.0, SIZE.1);
            let root = ui.root();
            let group = ui.add(root, GroupBox::new("Ag|j"));
            ui.add(group, CheckBox::new("One"));
            tokens.iter().for_each(|(name, v)| assert!(ui.set_token(name, Some(Value::Px(*v)))));
            ui.set_scale(scale);
            let whole = shot_ui(&mut ui, SIZE);
            let rows = shot(SIZE.0, SIZE.1, 0x00FF_00FF, |t| {
                for y in 0..SIZE.1 {
                    t.set_clip([0, y, SIZE.0, y + 1]);
                    ui.paint(t);
                }
            });
            // letters over the top of the group are out of what it may paint
            let top = ui.rect(group)[1] * SIZE.0;
            let wrong = (top..SIZE.0 * SIZE.1).find(|i| whole.pixels[*i as usize] != rows.pixels[*i as usize]).map(|i| (i % SIZE.0, i / SIZE.0));
            assert_eq!(wrong, None, "{tokens:?} at {scale:?}");
        }
    }
}

#[test]
fn the_pointer_over_a_header_leaves_the_body_alone() {
    let mut ui = ui();
    let [.., panel, inside] = every_surface(&mut ui);
    let damage = |ui: &mut Ui, x, y| {
        let _ = shot(400, 300, 0, |t| ui.paint(t));
        let _ = ui.take_damage();
        ui.pointer_move(x, y);
        ui.take_damage()
    };
    let (r, spill) = (ui.rect(panel), ui.env.spill() + 2);
    let header = r[1] + ui.env.size(Size::SideItem);
    let light = damage(&mut ui, r[0] + 40, r[1] + 5);
    assert!(!light.is_empty() && light.iter().all(|d| d[3] <= header + spill), "{light:?}");
    assert!(damage(&mut ui, r[0] + 41, r[1] + 5).is_empty());
    let body = ui.rect(inside)[1];
    let off = damage(&mut ui, r[2] - 3, body);
    assert!(!off.is_empty() && off.iter().all(|d| d[3] <= header + spill), "{off:?}");
}

#[test]
fn reference_sheet() {
    const SIZE: (i32, i32) = (420, 520);
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(12).gap(10));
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

fn with(look: &Recorder) -> Ui {
    uui_testkit::ui(Box::new(look.clone()), Box::new(Plain::default()), (400, 300), Flex::column().pad(8).gap(8))
}

/// A theme may put the title above the frame, in its own text and indent; the
/// contents then have the padding of a card on top.
#[test]
fn the_title_of_a_group_goes_above_when_the_theme_says_so() {
    let look = Recorder::default();
    let mut ui = with(&look);
    let group = ui.add(ui.root(), GroupBox::new("Options"));
    let child = ui.add(group, CheckBox::new("One"));
    let bare = ui.add(ui.root(), GroupBox::new(""));
    let _ = shot_ui(&mut ui, (400, 300));
    let r = ui.rect(group);
    // the small text has lines of 16, and half of the gap of 8 follows
    let frame = look.log.borrow().iter().find(|(p, ..)| *p == Part::GroupBox).unwrap().1;
    assert_eq!(frame, [r[0], r[1] + 16 + 4, r[2], r[3]]);
    assert_eq!(ui.rect(child)[1] - frame[1], 13);
    assert_eq!(ui.rect(bare)[3] - ui.rect(bare)[1], 2 * 13);
}

#[test]
fn an_expander_has_a_height_and_a_chevron_of_its_own() {
    let look = Recorder::default();
    let mut ui = with(&look);
    let panel = ui.add(ui.root(), Expander::new("Advanced"));
    let height = |ui: &mut Ui| {
        ui.layout();
        ui.rect(panel)[3] - ui.rect(panel)[1]
    };
    // that of an item of a side bar, until a theme or the app says otherwise
    assert_eq!(height(&mut ui), 30);
    assert!(ui.set_token("uui.size.expander-header", Some(Value::Px(48))));
    assert_eq!(height(&mut ui), 48);
    // thin and smooth, so no pixel need have the whole colour: violet is
    // enough, at the end of the header, inside its line
    let violet = |ui: &mut Ui| {
        let shot = shot_ui(ui, (400, 300));
        (12..36).any(|y| (350..388).any(|x| (shot.at(x, y) >> 16 & 255) > (shot.at(x, y) >> 8 & 255) + 40))
    };
    assert!(violet(&mut ui));
    let mut plain = self::ui();
    plain.add(plain.root(), Expander::new("Advanced"));
    assert!(!violet(&mut plain));
}

/// Cards, groups and the body of an expander tell what stands on them.
#[test]
fn a_card_in_a_card_is_told() {
    let look = Recorder::default();
    let mut ui = with(&look);
    let root = ui.root();
    let outer = [ui.add(root, Card::new(CardKind::Filled)), ui.add(root, GroupBox::new("Group")), ui.add(root, Expander::new("More").open(true))];
    for node in outer {
        ui.add(node, Card::new(CardKind::Outlined));
    }
    let _ = shot_ui(&mut ui, (400, 300));
    let nested = |kind| look.painted(|c| c == Common::Card(kind)).iter().map(|(_, s)| s.has(State::NESTED)).collect::<Vec<_>>();
    assert_eq!((nested(CardKind::Filled), nested(CardKind::Outlined)), (vec![false], vec![true; 3]));
}
