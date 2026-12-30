// SPDX-License-Identifier: MPL-2.0

//! What a screen reader is told of the fields, and what it can do in them.

use uui_core::*;
use uui_inputs::*;
use uui_testkit::{Plain, assert_accessible, press};

const SHIFT: Mods = Mods { shift: true, ctrl: false, alt: false, meta: false };

/// A field alone in a small window, with the focus.
fn focused(widget: impl Widget) -> (Ui, NodeId) {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 400), Flex::column().pad(8).gap(8).align(Align::Start));
    let id = ui.add(ui.root(), widget);
    ui.layout();
    ui.focus_on(Some(id));
    assert_accessible(&mut ui);
    (ui, id)
}

fn told(ui: &mut Ui, id: NodeId) -> Access {
    assert_accessible(ui);
    ui.access().into_iter().find(|n| n.id == id && n.item.is_none()).unwrap().access
}

fn text(ui: &mut Ui, id: NodeId) -> AccessText {
    assert_accessible(ui);
    ui.access_text(id).unwrap()
}

fn events(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn write(ui: &mut Ui, s: &str) {
    s.chars().for_each(|c| {
        ui.type_char(c);
    });
}

#[test]
fn the_caret_and_the_selection_can_be_followed() {
    let (mut ui, id) = focused(TextField::new("Name").text("Aña Lima"));
    press(&mut ui, Key::Home);
    let mut carets = Vec::new();
    for _ in 0..3 {
        press(&mut ui, Key::Right);
        carets.push(text(&mut ui, id).caret);
    }
    assert_eq!(carets, [1, 3, 4]);
    ui.key(Key::Right, SHIFT);
    let t = text(&mut ui, id);
    assert_eq!((t.anchor, t.caret), (4, 5));
    ui.key(Key::Left, SHIFT);
    ui.key(Key::Left, SHIFT);
    let t = text(&mut ui, id);
    assert_eq!((t.anchor, t.caret), (4, 3));
    // the edges are where the letters are: a press there puts the caret there
    let line = t.lines[0].clone();
    let y = (line.rect[1] + line.rect[3]) / 2;
    for (i, at) in [0, 1, 3, 4, 5].into_iter().enumerate() {
        ui.pointer_down(line.edges[i], y, 1, Button::Main, Mods::default());
        ui.pointer_up(line.edges[i], y);
        assert_eq!(text(&mut ui, id).caret, at);
    }
    // and the other way: a screen reader puts them
    assert!(ui.access_do(id, None, AccessAction::Select(5, 1)));
    assert_eq!(ui.get::<TextField>(id).unwrap().selection(), (1, 5));
    let t = text(&mut ui, id);
    assert_eq!((t.anchor, t.caret), (5, 1));
    assert!(events(&mut ui).is_empty());
}

#[test]
fn a_scrolled_line_tells_where_it_is() {
    let (mut ui, id) = focused(TextField::new("Name").width(80).text("a text much longer than its field"));
    let end = text(&mut ui, id).lines[0].clone();
    let r = ui.rect(id);
    assert!(end.edges[0] < r[0] && *end.edges.last().unwrap() <= r[2]);
    ui.focus_on(None);
    assert!(text(&mut ui, id).lines[0].edges[0] >= r[0]);
}

#[test]
fn the_lines_of_an_area_are_as_wrapped() {
    let source = "one two three four five six\n\nlast é";
    let (mut ui, id) = focused(TextArea::new("Notes").width(100).text(source));
    let t = text(&mut ui, id);
    assert!(t.lines.len() > 4);
    let line = |l: &AccessLine| source[l.start..l.end].to_string();
    let all: String = t.lines.iter().map(line).collect();
    assert_eq!(all, source);
    let empty = t.lines.iter().find(|l| line(l) == "\n").unwrap();
    assert_eq!(empty.edges.len(), 2);
    assert_eq!(empty.edges[0], empty.edges[1]);
    assert!(t.lines.windows(2).all(|w| w[0].rect[3] == w[1].rect[1]));
    assert_eq!(t.caret, 0);
    press(&mut ui, Key::Down);
    let second = text(&mut ui, id);
    assert_eq!(second.caret, second.lines[1].start);
    // to the end: it scrolls, and the last line is inside the field
    assert!(ui.access_do(id, None, AccessAction::Select(source.len(), source.len())));
    let t = text(&mut ui, id);
    let (last, r) = (t.lines.last().unwrap().rect, ui.rect(id));
    assert!(t.caret == source.len() && last[3] <= r[3] && t.lines[0].rect[1] < r[1]);
    let a = told(&mut ui, id);
    assert!(a.multiline && !a.read_only);
}

#[test]
fn a_password_is_only_bullets() {
    let (mut ui, id) = focused(TextField::new("Password").password().text("sécret"));
    let a = told(&mut ui, id);
    assert_eq!((a.password, a.value.as_deref()), (true, Some("••••••")));
    let t = text(&mut ui, id);
    assert_eq!((t.caret, t.lines[0].edges.len()), (18, 7));
    // positions are those of the bullets
    assert!(ui.access_do(id, None, AccessAction::Select(3, 9)));
    assert_eq!(ui.get::<TextField>(id).unwrap().selection(), (1, 4));
    assert!(ui.access_write(id, "olá123"));
    assert_eq!(ui.get::<TextField>(id).unwrap().value(), "olá123");
}

#[test]
fn the_state_of_a_field_is_not_in_its_name() {
    let (mut ui, id) = focused(TextField::new("Name").placeholder("As in the card").helper("First and last").required());
    let a = told(&mut ui, id);
    assert_eq!((a.name.as_str(), a.placeholder.as_str(), a.description.as_str()), ("Name", "As in the card", "First and last"));
    assert!(a.required && !a.invalid);
    ui.get_mut::<TextField>(id).unwrap().set_error(Some("It is empty"));
    let a = told(&mut ui, id);
    assert_eq!((a.name.as_str(), a.description.as_str(), a.invalid), ("Name", "It is empty", true));
    // without a label the placeholder is the name, once
    let (mut ui, id) = focused(TextField::new("").placeholder("Name"));
    let a = told(&mut ui, id);
    assert_eq!((a.name.as_str(), a.placeholder.as_str()), ("Name", ""));
    let (mut ui, id) = focused(TextField::new("Key").text("x").read_only());
    assert!(told(&mut ui, id).read_only && !ui.access_write(id, "y"));
}

#[test]
fn writing_replaces_the_text() {
    let (mut ui, id) = focused(TextField::new("Name").text("old").max_length(5));
    assert!(ui.access_write(id, "newer text"));
    assert_eq!(ui.get::<TextField>(id).unwrap().value(), "newer");
    assert!(ui.access_write(id, ""));
    assert_eq!(ui.get::<TextField>(id).unwrap().value(), "");
    assert_eq!(events(&mut ui), [Action::Edit; 2]);
    let (mut ui, id) = focused(TextArea::new("Notes").text("a"));
    assert!(ui.access_write(id, "b\nc"));
    assert_eq!(ui.get::<TextArea>(id).unwrap().value(), "b\nc");
    // a clipboard asked by another field still goes to it
    let (mut ui, id) = focused(TextField::new("One"));
    ui.key(Key::Letter('v'), Mods { ctrl: true, ..Mods::default() });
    let two = ui.add(ui.root(), TextField::new("Two"));
    assert!(ui.access_write(two, "x"));
    ui.paste("y");
    assert_eq!(ui.get::<TextField>(id).unwrap().value(), "y");
}

#[test]
fn buttons_in_a_field() {
    let (mut ui, id) = focused(TextField::new("Folder").trailing(uui_controls::Icon::Folder, "Choose"));
    assert!(ui.access_do(id, Some(0), AccessAction::Activate));
    let alt = Mods { alt: true, ..Mods::default() };
    assert!(ui.key(Key::Down, alt));
    assert_eq!(events(&mut ui), [Action::Click; 2]);
    let (mut ui, id) = focused(SearchField::new("Search").text("a"));
    ui.key(Key::Down, alt);
    assert!(events(&mut ui).is_empty() && ui.get::<SearchField>(id).unwrap().value() == "a");
    let (mut ui, _) = focused(TextField::new("Plain"));
    assert!(!ui.key(Key::Down, alt));
    let (mut ui, id) = focused(SearchField::new("Search"));
    assert_eq!(told(&mut ui, id).role, Role::SearchField);
    assert_eq!(ui.access().len(), 1);
    ui.env.words.clear = "Limpar".into();
    write(&mut ui, "ab");
    assert_eq!(ui.access()[1].access.name, "Limpar");
    events(&mut ui);
    assert!(ui.access_do(id, Some(0), AccessAction::Activate));
    assert_eq!(events(&mut ui), [Action::Edit]);
    assert_eq!(ui.get::<SearchField>(id).unwrap().value(), "");
}

#[test]
fn a_number_is_a_spin_button() {
    let (mut ui, id) = focused(NumberField::new("Copies", 1, 20).value(5).step(2));
    let a = told(&mut ui, id);
    assert_eq!((a.role, a.value.as_deref(), a.range), (Role::SpinButton, Some("5"), Some((5, 1, 20))));
    assert!(ui.access_do(id, None, AccessAction::Increase));
    assert!(ui.access_do(id, None, AccessAction::Decrease));
    assert!(ui.access_do(id, None, AccessAction::SetValue(99)));
    assert_eq!(events(&mut ui), [Action::Value(7), Action::Value(5), Action::Value(20)]);
    // while it is typed, the text is what the caret is in
    assert!(ui.access_write(id, "12"));
    let a = told(&mut ui, id);
    assert_eq!((a.value.as_deref(), a.range, text(&mut ui, id).caret), (Some("12"), Some((20, 1, 20)), 2));
    assert!(!ui.access_write(id, "many"));
    // a deletion comes as an empty text; spaces are not one
    assert!(ui.access_do(id, None, AccessAction::Select(1, 2)));
    ui.paste(" ");
    assert_eq!(told(&mut ui, id).value.as_deref(), Some("12"));
    ui.paste("");
    assert_eq!(told(&mut ui, id).value.as_deref(), Some("1"));
    ui.paste("");
    assert_eq!(told(&mut ui, id).value.as_deref(), Some("1"));
    assert!(ui.access_write(id, ""));
    assert_eq!(told(&mut ui, id).value.as_deref(), Some(""));
}

/// The words are the number: a range would tell 125.
#[test]
fn a_measure_is_told_with_its_unit() {
    let (mut ui, id) = focused(NumberField::new("Left", 0, 5000).decimals(2).unit("cm").units(&[("mm", 1, 10)]).step(25).value(110));
    let a = told(&mut ui, id);
    assert_eq!((a.role, a.name.as_str(), a.value.as_deref(), a.range), (Role::SpinButton, "Left", Some("1.10 cm"), None));
    assert!(ui.access_do(id, None, AccessAction::Increase));
    assert_eq!(told(&mut ui, id).value.as_deref(), Some("1.25 cm"));
    // as the field of a page writes it, letter by letter
    for s in ["1", "12", "12 ", "12 m", "12 mm"] {
        assert!(ui.access_write(id, s), "{s}");
        assert_eq!(told(&mut ui, id).value.as_deref(), Some(s));
    }
    assert!(!ui.access_write(id, "12 kg"));
    ui.focus_on(None);
    assert_eq!(told(&mut ui, id).value.as_deref(), Some("1.20 cm"));
    ui.get_mut::<NumberField>(id).unwrap().set_shown(None);
    let a = told(&mut ui, id);
    assert_eq!((a.value.as_deref(), a.range), (Some(""), None));
}

#[test]
fn a_select_opens_and_closes() {
    let (mut ui, id) = focused(Select::new("Size", ["Small", "Large"]).placeholder("Choose one").required());
    let a = told(&mut ui, id);
    assert_eq!((a.role, a.popup, a.expanded, a.value), (Role::ComboBox, Some(Popup::List), Some(false), None));
    assert_eq!((a.placeholder.as_str(), a.required), ("Choose one", true));
    assert!(ui.access_text(id).is_none() && !ui.access_write(id, "Large"));
    for _ in 0..2 {
        assert!(ui.access_do(id, None, AccessAction::Expand));
        assert_eq!(told(&mut ui, id).expanded, Some(true));
    }
    let list = ui.owned_layer(id).unwrap();
    assert!(ui.access_do(id, None, AccessAction::Collapse));
    assert_eq!((told(&mut ui, id).expanded, ui.focus(), ui.layer_count()), (Some(false), Some(id), 0));
    assert!(ui.rect(list) == [0; 4]);
    assert!(ui.access_do(id, None, AccessAction::Expand));
    let list = ui.owned_layer(id).unwrap();
    assert!(ui.access_do(list, Some(1), AccessAction::Activate));
    let a = told(&mut ui, id);
    assert_eq!((a.value.as_deref(), a.expanded, ui.focus()), (Some("Large"), Some(false), Some(id)));
    let (mut ui, id) = focused(Select::new("Size", Vec::<&str>::new()));
    assert!(!ui.access_do(id, None, AccessAction::Expand));
}

#[test]
fn a_combo_box_keeps_the_focus_and_its_list_the_active_option() {
    let (mut ui, id) = focused(ComboBox::new("Fruit", ["Apple", "Avocado", "Cherry"]).required());
    write(&mut ui, "a");
    let a = told(&mut ui, id);
    assert_eq!((a.value.as_deref(), a.expanded, a.popup, a.required), (Some("a"), Some(true), Some(Popup::List), true));
    assert_eq!(text(&mut ui, id).caret, 1);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    let list = ui.owned_layer(id).unwrap();
    assert_eq!((told(&mut ui, list).active_item, ui.focus()), (Some(1), Some(id)));
    assert!(ui.access_do(id, None, AccessAction::Collapse) && ui.owned_layer(id).is_none());
    assert!(ui.access_do(id, None, AccessAction::Expand) && ui.owned_layer(id).is_some());
}

#[test]
fn chips() {
    let (mut ui, id) = focused(ChipField::new("To").chips(["Ana", "Bob"]).helper("Names"));
    write(&mut ui, "cy");
    let a = told(&mut ui, id);
    assert_eq!((a.value.as_deref(), a.description.as_str(), a.active_item), (Some("cy"), "Names", None));
    assert!(ui.access_do(id, None, AccessAction::Select(0, 0)));
    press(&mut ui, Key::Left);
    assert_eq!(told(&mut ui, id).active_item, Some(1));
    // to choose a chip does not remove it: its button does
    assert!(ui.access_do(id, Some(0), AccessAction::Activate));
    assert_eq!((told(&mut ui, id).active_item, ui.get::<ChipField>(id).unwrap().values().len()), (Some(0), 2));
    let remove = ui.access().into_iter().find(|n| n.access.role == Role::Button && n.access.description == "Ana").unwrap();
    assert!(ui.access_do(id, remove.item, AccessAction::Activate));
    assert_eq!(ui.get::<ChipField>(id).unwrap().values(), ["Bob"]);
    let (mut ui, id) = focused(Chip::new("Unread").filter(true).removable());
    let a = told(&mut ui, id);
    assert_eq!((a.role, a.active_item), (Role::Group, Some(0)));
    let two = |ui: &mut Ui| ui.access().into_iter().filter(|n| n.id == id && n.item.is_some()).map(|n| (n.access.name, n.access.checked, n.access.description)).collect::<Vec<_>>();
    assert_eq!(two(&mut ui), [("Unread".into(), Some(Checked::On), "Delete removes it".into()), ("Remove".into(), None, "Unread".into())]);
    assert!(ui.access_do(id, Some(0), AccessAction::Activate));
    assert_eq!(two(&mut ui)[0].1, Some(Checked::Off));
    // the keyboard goes to the mark, and assistive technology too
    press(&mut ui, Key::Right);
    assert_eq!(told(&mut ui, id).active_item, Some(1));
    press(&mut ui, Key::Left);
    assert!(ui.access_do(id, Some(1), AccessAction::Focus));
    assert_eq!(told(&mut ui, id).active_item, Some(1));
}

#[test]
fn segments() {
    let (mut ui, id) = focused(SegmentedButton::new("Style", &["B", "I"]).multiple());
    assert!(ui.access_do(id, Some(1), AccessAction::Focus));
    assert_eq!((told(&mut ui, id).active_item, events(&mut ui).len()), (Some(1), 0));
    assert!(ui.access_do(id, Some(1), AccessAction::Activate));
    assert_eq!(events(&mut ui), [Action::Select(1)]);
    // in a single choice, to be the current one is to be chosen
    let (mut ui, id) = focused(SegmentedButton::new("View", &["Day", "Week"]).selected(0));
    assert!(ui.access_do(id, Some(0), AccessAction::Focus) && events(&mut ui).is_empty());
    assert!(ui.access_do(id, Some(1), AccessAction::Focus));
    assert_eq!((told(&mut ui, id).active_item, events(&mut ui)), (Some(1), vec![Action::Select(1)]));
    assert!(!ui.access_do(id, Some(2), AccessAction::Focus));
}
