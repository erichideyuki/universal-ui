// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the fields, through the tree.

use uui_core::{
    Action, Align, Arrange, Button as Pointer, Checked, ColorRole, Common, Extent, Flex, Key, Measure, Mods, NodeId, Paint, Part, Rect, Rgb, Role, Scale, Scroll, Size, State, TextRole, Ui, UiEvent, Value,
    Widget,
};
use uui_controls::ListItem;
use uui_inputs::{Chip, ChipField, ChipSet, ComboBox, NumberField, SearchField, SegmentedButton, Select, TextArea, TextField};
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, Recorder, Shot, assert_partial_repaint, check, click, press, shot_ui};

const SHIFT: Mods = Mods { shift: true, ctrl: false, alt: false, meta: false };
const CTRL: Mods = Mods { shift: false, ctrl: true, alt: false, meta: false };

fn ui() -> Ui {
    uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 400), Flex::column().pad(8).gap(8).align(Align::Start))
}

fn one(widget: impl Widget) -> (Ui, NodeId) {
    let mut ui = ui();
    let root = ui.root();
    let id = ui.add(root, widget);
    ui.layout();
    (ui, id)
}

/// The same with the focus on it.
fn focused(widget: impl Widget) -> (Ui, NodeId) {
    let (mut ui, id) = one(widget);
    ui.focus_on(Some(id));
    (ui, id)
}

fn events(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e: UiEvent| e.action).collect()
}

fn typed(ui: &mut Ui, text: &str) {
    for c in text.chars() {
        ui.type_char(c);
    }
}

fn tap(ui: &mut Ui, x: i32, y: i32, count: u8) {
    ui.pointer_down(x, y, count, Pointer::Main, Mods::default());
    ui.pointer_up(x, y);
}

fn text_of(ui: &Ui, id: NodeId) -> String {
    ui.get::<TextField>(id).unwrap().value().into()
}

fn selection(ui: &Ui, id: NodeId) -> (usize, usize) {
    ui.get::<TextField>(id).unwrap().selection()
}

#[test]
fn typing_moving_and_deleting() {
    let (mut ui, id) = focused(TextField::new("Name"));
    typed(&mut ui, "héllo wörld");
    assert_eq!(text_of(&ui, id), "héllo wörld");
    assert_eq!(events(&mut ui), [Action::Edit; 11]);
    press(&mut ui, Key::Home);
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Delete);
    assert_eq!(text_of(&ui, id), "hllo wörld");
    press(&mut ui, Key::End);
    ui.key(Key::Backspace, CTRL);
    assert_eq!(text_of(&ui, id), "hllo ");
    press(&mut ui, Key::Home);
    ui.key(Key::Delete, CTRL);
    assert_eq!(text_of(&ui, id), "");
    events(&mut ui);
    // nothing left to delete: no event
    press(&mut ui, Key::Backspace);
    assert_eq!(events(&mut ui), []);
}

#[test]
fn selection_is_replaced_and_goes_through_the_clipboard() {
    let (mut ui, id) = focused(TextField::new("").text("one two"));
    ui.key(Key::Left, SHIFT);
    ui.key(Key::Left, CTRL);
    assert_eq!(selection(&ui, id), (4, 4));
    ui.key(Key::Home, SHIFT);
    assert_eq!(selection(&ui, id), (0, 4));
    ui.key(Key::Letter('c'), CTRL);
    assert_eq!(ui.take_copied().as_deref(), Some("one "));
    ui.key(Key::Letter('x'), CTRL);
    assert_eq!((ui.take_copied().as_deref(), text_of(&ui, id).as_str()), (Some("one "), "two"));
    ui.key(Key::Letter('a'), CTRL);
    ui.key(Key::Letter('v'), CTRL);
    assert!(ui.wants_paste());
    ui.paste("a\nb\u{7}c");
    assert_eq!(text_of(&ui, id), "a bc");
    // Left over a selection goes to its start
    ui.key(Key::Letter('a'), CTRL);
    press(&mut ui, Key::Left);
    assert_eq!(selection(&ui, id), (0, 0));
}

#[test]
fn enter_and_tab_are_left_to_the_parents_and_space_is_text() {
    let (mut ui, id) = focused(TextField::new("Name"));
    assert!(!press(&mut ui, Key::Enter));
    assert!(press(&mut ui, Key::Space));
    ui.type_char(' ');
    assert_eq!(text_of(&ui, id), " ");
    let root = ui.root();
    let next = ui.add(root, TextField::new("Other"));
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(next));
}

#[test]
fn password_read_only_and_limit() {
    let (mut ui, id) = focused(TextField::new("Password").password().text("secret"));
    ui.key(Key::Letter('a'), CTRL);
    ui.key(Key::Letter('c'), CTRL);
    ui.key(Key::Letter('x'), CTRL);
    assert_eq!(ui.take_copied(), None);
    assert_eq!(text_of(&ui, id), "secret");
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!(node.access.value.as_deref(), Some("••••••"));

    let (mut ui, id) = focused(TextField::new("").text("fixed").read_only());
    typed(&mut ui, "x");
    press(&mut ui, Key::Backspace);
    ui.paste("y");
    ui.key(Key::Letter('a'), CTRL);
    ui.key(Key::Letter('c'), CTRL);
    assert_eq!((text_of(&ui, id).as_str(), ui.take_copied().as_deref()), ("fixed", Some("fixed")));
    assert_eq!(events(&mut ui), []);

    let (mut ui, id) = focused(TextField::new("").max_length(3));
    typed(&mut ui, "abcde");
    assert_eq!(text_of(&ui, id), "abc");
    assert_eq!(events(&mut ui).len(), 3);
}

#[test]
fn the_mouse_places_drags_and_selects_words() {
    // Plain with block text: 6 px per character, text from 6 px inside the box
    let (mut ui, id) = one(TextField::new("").text("alpha beta"));
    let r = ui.rect(id);
    let (x, y) = (r[0] + 6, r[1] + 12);
    tap(&mut ui, x + 6 * 3 + 1, y, 1);
    assert_eq!(selection(&ui, id), (3, 3));
    ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
    ui.pointer_move(x + 6 * 4, y);
    ui.pointer_up(x + 6 * 4, y);
    assert_eq!(selection(&ui, id), (0, 4));
    tap(&mut ui, x + 6 * 8, y, 2);
    assert_eq!(selection(&ui, id), (6, 10));
    tap(&mut ui, x + 6, y, 3);
    assert_eq!(selection(&ui, id), (0, 10));
    ui.pointer_down(x + 6 * 2, y, 1, Pointer::Main, SHIFT);
    ui.pointer_up(x + 6 * 2, y);
    assert_eq!(selection(&ui, id), (0, 2));
}

#[test]
fn a_long_text_scrolls_to_the_caret() {
    let (mut ui, id) = focused(TextField::new("").width(72));
    typed(&mut ui, &"x".repeat(40));
    let r = ui.rect(id);
    // a press at the right end lands near the end of the text, not at column 10
    tap(&mut ui, r[2] - 8, r[1] + 12, 1);
    assert!(selection(&ui, id).0 >= 38);
    press(&mut ui, Key::Home);
    tap(&mut ui, r[0] + 7, r[1] + 12, 1);
    assert_eq!(selection(&ui, id), (0, 0));
    assert_partial_repaint(&mut ui, (400, 400));
}

#[test]
fn disabled_is_dead_and_the_caret_blinks() {
    let (mut ui, id) = one(TextField::new("Name"));
    ui.set_enabled(id, false);
    click(&mut ui, id);
    press(&mut ui, Key::Tab);
    typed(&mut ui, "a");
    assert_eq!((text_of(&ui, id).as_str(), ui.focus()), ("", None));

    let (mut ui, _) = focused(TextField::new("Name"));
    ui.tick(100);
    let lit = shot_ui(&mut ui, (400, 400));
    let due = ui.next_wake().expect("blinks");
    ui.tick(due);
    assert_ne!(lit, shot_ui(&mut ui, (400, 400)));
    // without motion the caret stays
    ui.set_system_motion(false);
    ui.tick(due + 500);
    let steady = shot_ui(&mut ui, (400, 400));
    ui.tick(due + 1000);
    assert_eq!(steady, shot_ui(&mut ui, (400, 400)));
    assert_eq!(ui.next_wake(), None);
}

#[test]
fn error_and_helper_take_a_line_and_are_told() {
    let (mut ui, id) = one(TextField::new("Name"));
    let before = ui.rect(id);
    ui.get_mut::<TextField>(id).unwrap().set_error(Some("Required"));
    ui.layout();
    assert!(ui.rect(id)[3] > before[3]);
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!((node.access.role, node.access.name.as_str(), node.access.description.as_str()), (Role::TextField, "Name", "Required"));
}

#[test]
fn search_clears_and_submits() {
    let (mut ui, id) = focused(SearchField::new("Search mail"));
    typed(&mut ui, "ab");
    press(&mut ui, Key::Enter);
    assert!(press(&mut ui, Key::Escape));
    assert_eq!(events(&mut ui), [Action::Edit, Action::Edit, Action::Click, Action::Edit]);
    // with nothing to clear, Escape goes to the parents
    assert!(!press(&mut ui, Key::Escape));
    typed(&mut ui, "cd");
    events(&mut ui);
    let r = ui.rect(id);
    tap(&mut ui, r[2] - 10, (r[1] + r[3]) / 2, 1);
    assert_eq!(ui.get::<SearchField>(id).unwrap().value(), "");
    assert_eq!(events(&mut ui), [Action::Edit]);
    assert_eq!(ui.access().into_iter().find(|n| n.id == id).unwrap().access.role, Role::SearchField);
}

#[test]
fn number_field_steps_clamps_and_takes_what_is_typed() {
    let (mut ui, id) = focused(NumberField::new("Copies", 1, 20).value(5).step(2));
    let now = |ui: &Ui| ui.get::<NumberField>(id).unwrap().current();
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::PageUp);
    press(&mut ui, Key::PageUp);
    assert_eq!(events(&mut ui), [Action::Value(7), Action::Value(5), Action::Value(15), Action::Value(20)]);
    ui.key(Key::Home, CTRL);
    assert_eq!(now(&ui), 1);
    ui.key(Key::End, CTRL);
    assert_eq!(now(&ui), 20);
    events(&mut ui);
    ui.key(Key::Letter('a'), CTRL);
    typed(&mut ui, "x9z9");
    assert_eq!(events(&mut ui), [Action::Edit, Action::Edit]);
    assert!(!press(&mut ui, Key::Enter));
    assert_eq!((now(&ui), events(&mut ui)), (20, vec![]));
    ui.key(Key::Letter('a'), CTRL);
    typed(&mut ui, "3");
    ui.focus_on(None);
    assert_eq!(now(&ui), 3);
    assert_eq!(events(&mut ui), [Action::Edit, Action::Value(3)]);
}

#[test]
fn home_and_end_of_a_number_move_in_its_text() {
    for (field, all) in [(NumberField::new("Copies", 1, 500), "312"), (NumberField::new("Left", 0, 5000).decimals(2).unit("cm"), "3.12 cm")] {
        let (mut ui, id) = focused(field.value(312));
        press(&mut ui, Key::End);
        press(&mut ui, Key::Home);
        assert_eq!((ui.get::<NumberField>(id).unwrap().current(), events(&mut ui)), (312, vec![]));
        typed(&mut ui, "4");
        press(&mut ui, Key::End);
        press(&mut ui, Key::Backspace);
        assert_eq!(shows(&mut ui, id), format!("4{}", &all[..all.len() - 1]));
        // Shift chooses on the way, as in any field
        ui.key(Key::Home, SHIFT);
        typed(&mut ui, "7");
        assert_eq!(shows(&mut ui, id), "7");
    }
}

#[test]
fn number_field_buttons_repeat_while_held() {
    let (mut ui, id) = one(NumberField::new("", 0, 100));
    let r = ui.rect(id);
    let now = |ui: &Ui| ui.get::<NumberField>(id).unwrap().current();
    ui.pointer_down(r[2] - 10, r[1] + 6, 1, Pointer::Main, Mods::default());
    assert_eq!(now(&ui), 1);
    ui.tick(400);
    ui.tick(460);
    assert_eq!(now(&ui), 3);
    ui.pointer_up(r[2] - 10, r[1] + 6);
    ui.tick(2000);
    assert_eq!(now(&ui), 3);
    tap(&mut ui, r[2] - 10, r[3] - 6, 1);
    assert_eq!(now(&ui), 2);
}

/// Centimetres with two decimals, up to 50 cm.
fn measure() -> NumberField {
    NumberField::new("Left", -5000, 5000).decimals(2).unit("cm").units(&[("mm", 1, 10), ("in", 254, 100), ("\"", 254, 100), ("pt", 254, 7200)]).step(25)
}

fn shows(ui: &mut Ui, id: NodeId) -> String {
    ui.access().into_iter().find(|n| n.id == id && n.item.is_none()).unwrap().access.value.unwrap()
}

/// Types over what is there, and what the field makes of it.
fn takes(ui: &mut Ui, id: NodeId, text: &str) -> (i32, String) {
    ui.key(Key::Letter('a'), CTRL);
    typed(ui, text);
    press(ui, Key::Enter);
    (ui.get::<NumberField>(id).unwrap().current(), shows(ui, id))
}

#[test]
fn a_number_shows_its_decimals_and_its_unit() {
    let shown = |n: NumberField| {
        let (mut ui, id) = one(n);
        shows(&mut ui, id)
    };
    assert_eq!(shown(measure().value(125)), "1.25 cm");
    assert_eq!(shown(measure().value(-5).separator(',')), "-0,05 cm");
    assert_eq!(shown(measure()), "0.00 cm");
    assert_eq!(shown(NumberField::new("Zoom", 10, 500).unit("%").value(100)), "100%");
    assert_eq!(shown(NumberField::new("Size", 0, 500).decimals(1).value(105)), "10.5");
    assert_eq!(shown(NumberField::new("", i32::MIN, i32::MAX).decimals(9).value(i32::MIN)), "-2.147483648");
}

#[test]
fn a_number_is_read_in_any_of_its_units() {
    let (mut ui, id) = focused(measure());
    for (text, value, shown) in [
        ("1.25 cm", 125, "1.25 cm"),
        ("1,5", 150, "1.50 cm"),
        ("12 mm", 120, "1.20 cm"),
        ("0,5 in", 127, "1.27 cm"),
        ("2\"", 508, "5.08 cm"),
        ("72PT", 254, "2.54 cm"),
        ("  3Mm ", 30, "0.30 cm"),
        ("-.5", -50, "-0.50 cm"),
        ("7.", 700, "7.00 cm"),
        // to the nearest, and from the middle away from zero
        ("0.05 mm", 1, "0.01 cm"),
        ("-0.05 mm", -1, "-0.01 cm"),
        ("0.049999999999999999999999999999999999999999999 mm", 0, "0.00 cm"),
        // inside the limits
        ("999 in", 5000, "50.00 cm"),
    ] {
        assert_eq!(takes(&mut ui, id, text), (value, shown.into()), "{text}");
    }
    takes(&mut ui, id, "1");
    events(&mut ui);
    for text in ["", "cm", ".", "-", "1.2.3", "1 2", "5 m", "5 cmm", "1 cm 5", "1-", "99999999999999999999999999999999999999999"] {
        assert_eq!(takes(&mut ui, id, text), (100, "1.00 cm".into()), "{text}");
    }
    assert!(events(&mut ui).iter().all(|e| *e == Action::Edit));
    // what no number here has is not written
    ui.key(Key::Letter('a'), CTRL);
    typed(&mut ui, "1k2z%");
    assert_eq!(shows(&mut ui, id), "12");
    ui.paste("3 kg");
    assert_eq!(shows(&mut ui, id), "12");
    ui.paste(" mm");
    ui.focus_on(None);
    assert_eq!(shows(&mut ui, id), "1.20 cm");
}

#[test]
fn a_measure_steps_to_the_next_multiple() {
    let (mut ui, id) = focused(measure().value(110));
    let after = |ui: &mut Ui, key| {
        press(ui, key);
        ui.get::<NumberField>(id).unwrap().current()
    };
    assert_eq!([Key::Up, Key::Up, Key::Down].map(|k| after(&mut ui, k)), [125, 150, 125]);
    // from what is typed over the number, which a step leaves selected
    typed(&mut ui, "11 mm");
    assert_eq!([Key::Down, Key::PageUp, Key::PageDown, Key::PageDown].map(|k| after(&mut ui, k)), [100, 350, 100, -150]);
    // a page is always more than a step
    typed(&mut ui, "2.40");
    assert_eq!(after(&mut ui, Key::PageUp), 475);
    typed(&mut ui, "-1.1");
    assert_eq!([Key::Up, Key::Down].map(|k| after(&mut ui, k)), [-100, -125]);
    typed(&mut ui, "-1.1");
    assert_eq!(after(&mut ui, Key::Down), -125);
    ui.key(Key::End, CTRL);
    assert_eq!(after(&mut ui, Key::Up), 5000);
    let (mut ui, id) = focused(NumberField::new("", i32::MIN, i32::MAX).decimals(1).step(i32::MAX).value(i32::MAX - 1));
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Up);
    assert_eq!(ui.get::<NumberField>(id).unwrap().current(), i32::MAX);
    // a plain number adds, as always
    let (mut ui, id) = focused(NumberField::new("", 0, 500).step(25).value(110));
    press(&mut ui, Key::Up);
    assert_eq!(ui.get::<NumberField>(id).unwrap().current(), 135);
}

#[test]
fn a_mixed_number_is_empty_until_it_gets_one() {
    for plain in [true, false] {
        let field = || if plain { NumberField::new("Left", 0, 5000).step(25) } else { NumberField::new("Left", 0, 5000).step(25).decimals(2).unit("cm") }.mixed();
        let (mut ui, id) = focused(field());
        let now = |ui: &Ui| ui.get::<NumberField>(id).unwrap().shown();
        assert_eq!((now(&ui), shows(&mut ui, id)), (None, String::new()));
        // to pass through it, or to type what is not a number, sets nothing
        press(&mut ui, Key::Enter);
        ui.focus_on(None);
        ui.focus_on(Some(id));
        typed(&mut ui, ",");
        press(&mut ui, Key::Enter);
        assert_eq!((now(&ui), shows(&mut ui, id)), (None, String::new()));
        assert!(!events(&mut ui).iter().any(|e| matches!(e, Action::Value(_))));
        // the number it starts from is a change too
        press(&mut ui, Key::Down);
        assert_eq!((now(&ui), events(&mut ui)), (Some(0), vec![Action::Value(0)]));
        ui.get_mut::<NumberField>(id).unwrap().set_shown(None);
        press(&mut ui, Key::Up);
        assert_eq!((now(&ui), events(&mut ui)), (Some(25), vec![Action::Value(25)]));
        ui.get_mut::<NumberField>(id).unwrap().set_shown(None);
        typed(&mut ui, "0");
        press(&mut ui, Key::Enter);
        assert_eq!((now(&ui), events(&mut ui)), (Some(0), vec![Action::Edit, Action::Value(0)]));
        ui.get_mut::<NumberField>(id).unwrap().set_shown(None);
        ui.get_mut::<NumberField>(id).unwrap().set_value(50);
        assert_eq!((now(&ui), ui.get::<NumberField>(id).unwrap().current()), (Some(50), 50));
    }
}

#[test]
fn a_measure_paints_what_changed_at_every_scale() {
    for scale in SCALES {
        let (mut ui, id) = focused(measure().value(110).width(110));
        ui.set_scale(scale);
        ui.layout();
        let size = (ui.env.px(400), ui.env.px(400));
        type Act<'a> = &'a dyn Fn(&mut Ui);
        let acts: [Act; 7] = [
            &|ui| _ = press(ui, Key::Up),
            &|ui| typed(ui, "1"),
            &|ui| typed(ui, "2 mm"),
            &|ui| _ = press(ui, Key::Enter),
            &|ui| {
                let r = ui.rect(id);
                tap(ui, r[2] - ui.env.px(10), r[3] - ui.env.px(6), 1);
            },
            &|ui| ui.get_mut::<NumberField>(id).unwrap().set_shown(None),
            &|ui| ui.focus_on(None),
        ];
        for (i, act) in acts.iter().enumerate() {
            let mut kept = shot_ui(&mut ui, size);
            ui.take_damage();
            act(&mut ui);
            for d in ui.take_damage() {
                let part = uui_testkit::shot(size.0, size.1, 0xff00ff, |t| {
                    t.set_clip(d);
                    ui.paint(t);
                });
                for y in d[1].max(0)..d[3].min(size.1) {
                    for x in d[0].max(0)..d[2].min(size.0) {
                        kept.pixels[(y * size.0 + x) as usize] = part.at(x, y);
                    }
                }
            }
            assert_eq!(pixels_that_differ(&kept, &shot_ui(&mut ui, size)), None, "act {i} at {scale:?}");
        }
        assert_partial_repaint(&mut ui, size);
        assert_eq!(ui.get::<NumberField>(id).unwrap().shown(), None);
    }
}

#[test]
fn text_area_wraps_and_moves_by_lines() {
    // width 120: 12 (padding) and 15 (bar) leave 93 px, 15 characters
    let (mut ui, id) = focused(TextArea::new("Notes").width(120).rows(2));
    let area = |ui: &Ui| ui.get::<TextArea>(id).unwrap().selection().0;
    typed(&mut ui, "aaaa bbbb cccc dddd");
    press(&mut ui, Key::Enter);
    typed(&mut ui, "ee");
    assert_eq!(ui.get::<TextArea>(id).unwrap().value(), "aaaa bbbb cccc dddd\nee");
    ui.key(Key::Home, CTRL);
    assert_eq!(area(&ui), 0);
    press(&mut ui, Key::Down);
    assert_eq!(area(&ui), 15);
    press(&mut ui, Key::End);
    assert_eq!(area(&ui), 19);
    // the column is kept over a shorter line
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Up);
    assert_eq!(area(&ui), 19);
    press(&mut ui, Key::Up);
    press(&mut ui, Key::End);
    assert_eq!(area(&ui), 14);
    ui.key(Key::Letter('a'), CTRL);
    ui.paste("x\r\ny");
    assert_eq!(ui.get::<TextArea>(id).unwrap().value(), "x\ny");
    assert!(events(&mut ui).iter().all(|a| *a == Action::Edit));
    assert_partial_repaint(&mut ui, (400, 400));
}

#[test]
fn text_area_click_and_wheel() {
    let (mut ui, id) = one(TextArea::new("").width(120).rows(2).text("l1\nl2\nl3\nl4\nl5"));
    let r = ui.rect(id);
    let at = |ui: &Ui| ui.get::<TextArea>(id).unwrap().selection().0;
    tap(&mut ui, r[0] + 6, r[1] + 6 + 18 + 4, 1);
    assert_eq!(at(&ui), 3);
    assert!(ui.wheel(r[0] + 10, r[1] + 10, 18));
    tap(&mut ui, r[0] + 6, r[1] + 6 + 4, 1);
    assert_eq!(at(&ui), 3);
    tap(&mut ui, r[0] + 6, r[1] + 6 + 18 + 4, 1);
    assert_eq!(at(&ui), 6);
}

#[test]
fn select_opens_chooses_and_types_ahead() {
    let (mut ui, id) = focused(Select::new("Size", ["Small", "Medium", "Large"]));
    press(&mut ui, Key::Enter);
    assert_eq!(ui.layer_count(), 1);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(id)));
    assert_eq!(events(&mut ui), [Action::Select(1)]);
    press(&mut ui, Key::Down);
    assert!(press(&mut ui, Key::Escape));
    assert_eq!((ui.layer_count(), events(&mut ui)), (0, vec![]));
    ui.type_char('l');
    assert_eq!(events(&mut ui), [Action::Select(2)]);
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!((node.access.role, node.access.value.as_deref(), node.access.expanded), (Role::ComboBox, Some("Large"), Some(false)));
    // a second press on the field closes the list
    click(&mut ui, id);
    assert_eq!(ui.layer_count(), 1);
    click(&mut ui, id);
    assert_eq!((ui.layer_count(), ui.get::<Select>(id).unwrap().is_open()), (0, false));
}

fn combo() -> (Ui, NodeId) {
    focused(ComboBox::new("Fruit", ["Apple", "Apricot", "Banana", "Cherry"]))
}

fn shown(ui: &Ui, id: NodeId) -> (Vec<usize>, Option<usize>) {
    let (list, active) = ui.get::<ComboBox>(id).unwrap().suggestions();
    (list.to_vec(), active)
}

#[test]
fn combo_box_filters_while_the_focus_stays() {
    let (mut ui, id) = combo();
    typed(&mut ui, "ap");
    assert_eq!((shown(&ui, id), ui.focus(), ui.layer_count()), ((vec![0, 1], None), Some(id), 1));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    assert_eq!(shown(&ui, id).1, Some(1));
    press(&mut ui, Key::Down);
    assert_eq!(shown(&ui, id).1, Some(0));
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Enter);
    assert_eq!(ui.get::<ComboBox>(id).unwrap().value(), "Apricot");
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(id)));
    assert_eq!(events(&mut ui), [Action::Edit, Action::Edit, Action::Select(1)]);
}

#[test]
fn combo_box_takes_what_is_highlighted_and_keeps_its_list() {
    let (mut ui, id) = focused(ComboBox::new("Number", (0..20).map(|i| ListItem::new(&i.to_string()))));
    let list = |ui: &mut Ui| ui.access().into_iter().find(|n| n.access.role == Role::List).expect("open").id;
    let row = |ui: &mut Ui, name: &str| ui.access().into_iter().find(|n| n.access.role == Role::ListItem && n.access.name == name).map(|n| n.rect);
    press(&mut ui, Key::Down);
    let first = list(&mut ui);
    // the last row with the pointer over it, and the key after it
    let r = row(&mut ui, "3").unwrap();
    ui.pointer_move(r[0] + 5, r[1] + 5);
    assert_eq!(shown(&ui, id).1, Some(3));
    press(&mut ui, Key::Down);
    assert_eq!(shown(&ui, id).1, Some(4));
    for _ in 0..8 {
        press(&mut ui, Key::Down);
    }
    // going back up inside the rows in view does not scroll
    let top = row(&mut ui, "10").unwrap();
    press(&mut ui, Key::Up);
    assert_eq!((row(&mut ui, "10"), shown(&ui, id).1), (Some(top), Some(11)));
    assert_eq!(list(&mut ui), first);
    ui.pointer_move(top[0] + 5, top[1] + 5);
    press(&mut ui, Key::Enter);
    assert_eq!((ui.get::<ComboBox>(id).unwrap().value(), ui.layer_count()), ("10", 0));
}

#[test]
fn combo_box_escape_click_and_restriction() {
    let (mut ui, id) = combo();
    typed(&mut ui, "b");
    assert!(press(&mut ui, Key::Escape));
    assert_eq!((ui.layer_count(), ui.get::<ComboBox>(id).unwrap().value()), (0, "b"));
    assert!(press(&mut ui, Key::Escape));
    assert_eq!(ui.get::<ComboBox>(id).unwrap().value(), "");
    events(&mut ui);
    // the drop button lists everything; a press on a row chooses it
    let r = ui.rect(id);
    tap(&mut ui, r[2] - 8, r[3] - 8, 1);
    assert_eq!(shown(&ui, id).0, [0, 1, 2, 3]);
    let list = ui.access().into_iter().find(|n| n.access.name == "Cherry").expect("row").rect;
    tap(&mut ui, list[0] + 10, list[1] + 5, 1);
    assert_eq!(events(&mut ui), [Action::Select(3)]);
    assert_eq!((ui.get::<ComboBox>(id).unwrap().value(), ui.focus()), ("Cherry", Some(id)));

    let (mut ui, id) = focused(ComboBox::new("Fruit", ["Apple", "Banana"]).restricted());
    typed(&mut ui, "banana");
    ui.focus_on(None);
    assert_eq!((ui.get::<ComboBox>(id).unwrap().value(), ui.layer_count()), ("Banana", 0));
    ui.focus_on(Some(id));
    typed(&mut ui, "zz");
    ui.focus_on(None);
    assert_eq!(ui.get::<ComboBox>(id).unwrap().value(), "");
}

#[test]
fn escape_goes_through_a_combo_box_with_nothing_typed() {
    let (mut ui, id) = focused(ComboBox::new("Font", ["Arial", "Ubuntu", "Verdana"]).text("Arial"));
    let value = |ui: &Ui| ui.get::<ComboBox>(id).unwrap().value().to_owned();
    assert!(!press(&mut ui, Key::Escape));
    assert_eq!((value(&ui).as_str(), events(&mut ui)), ("Arial", vec![]));
    // with the list open it is of the list
    press(&mut ui, Key::Down);
    assert!(press(&mut ui, Key::Escape));
    assert_eq!((ui.layer_count(), value(&ui).as_str()), (0, "Arial"));
    assert!(!press(&mut ui, Key::Escape));
    // what is typed goes, and what was there comes back
    ui.key(Key::Letter('a'), CTRL);
    typed(&mut ui, "u");
    events(&mut ui);
    assert!(press(&mut ui, Key::Escape));
    assert_eq!((value(&ui).as_str(), events(&mut ui)), ("u", vec![]), "first the list");
    assert!(press(&mut ui, Key::Escape));
    assert_eq!((value(&ui).as_str(), ui.get::<ComboBox>(id).unwrap().chosen(), events(&mut ui)), ("Arial", Some(0), vec![Action::Edit]));
    assert!(!press(&mut ui, Key::Escape));
    // a choice, and what was typed and taken, are values
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert!(!press(&mut ui, Key::Escape));
    assert_eq!(value(&ui), "Ubuntu");
    for by_enter in [true, false] {
        ui.key(Key::Letter('a'), CTRL);
        typed(&mut ui, "Mono");
        assert_eq!(ui.layer_count(), 0, "no such font");
        if by_enter {
            press(&mut ui, Key::Enter);
        } else {
            ui.focus_on(None);
            ui.focus_on(Some(id));
        }
        assert!(!press(&mut ui, Key::Escape));
        assert_eq!(value(&ui), "Mono");
        ui.get_mut::<ComboBox>(id).unwrap().set_text("Arial");
    }
}

#[test]
fn chips_act_filter_and_ask_to_be_removed() {
    let (mut ui, id) = focused(Chip::new("Unread").filter(false));
    press(&mut ui, Key::Space);
    click(&mut ui, id);
    assert_eq!(events(&mut ui), [Action::Toggle(true), Action::Toggle(false)]);
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!(node.access.checked, Some(Checked::Off));

    let (mut ui, id) = focused(Chip::new("Ann").removable());
    let r = ui.rect(id);
    tap(&mut ui, r[2] - 14, (r[1] + r[3]) / 2, 1);
    press(&mut ui, Key::Delete);
    tap(&mut ui, r[0] + 10, (r[1] + r[3]) / 2, 1);
    assert_eq!(events(&mut ui), [Action::Dismiss, Action::Dismiss, Action::Click]);
}

#[test]
fn chip_field_adds_and_removes() {
    let (mut ui, id) = focused(ChipField::new("To").width(200));
    let chips = |ui: &Ui| ui.get::<ChipField>(id).unwrap().values().join(",");
    typed(&mut ui, "ann");
    assert!(press(&mut ui, Key::Enter));
    typed(&mut ui, "  bob ");
    press(&mut ui, Key::Enter);
    assert!(!press(&mut ui, Key::Enter));
    assert_eq!(chips(&ui), "ann,bob");
    assert_eq!(events(&mut ui), [Action::Edit; 2]);
    // the first one only goes to the chip
    press(&mut ui, Key::Backspace);
    assert_eq!(chips(&ui), "ann,bob");
    press(&mut ui, Key::Backspace);
    assert_eq!(chips(&ui), "ann");
    typed(&mut ui, "cat");
    press(&mut ui, Key::Enter);
    press(&mut ui, Key::Left);
    press(&mut ui, Key::Left);
    press(&mut ui, Key::Delete);
    assert_eq!(chips(&ui), "cat");
    let items: Vec<_> = ui.access().into_iter().filter(|n| n.access.role == Role::ListItem).collect();
    assert_eq!(items.len(), 1);
    // after the chips come the marks that remove them
    ui.activate_item(id, 1);
    assert_eq!(chips(&ui), "");
}

/// The item of a chip field where the keyboard is: a chip, or after all of them the mark of one.
fn chip_at(ui: &mut Ui, id: NodeId) -> Option<usize> {
    ui.access().into_iter().find(|n| n.id == id && n.item.is_none()).unwrap().access.active_item
}

#[test]
fn backspace_takes_a_chip_after_it_was_on_it_and_goes_on() {
    let (mut ui, id) = focused(ChipField::new("To").chips(["a", "b", "c", "d"]).width(300));
    let count = |ui: &Ui| ui.get::<ChipField>(id).unwrap().values().len();
    typed(&mut ui, "x");
    // the text, then to the last chip, and then one at each repeat of the key
    for (chips, at) in [(4, None), (4, Some(3)), (3, Some(2)), (2, Some(1)), (1, Some(0)), (0, None), (0, None)] {
        press(&mut ui, Key::Backspace);
        assert_eq!((count(&ui), chip_at(&mut ui, id)), (chips, at));
    }
    assert_eq!(events(&mut ui).len(), 4);
    ui.get_mut::<ChipField>(id).unwrap().set_chips(["a", "b", "c"]);
    // Backspace goes to the one before, and Delete stays in the place
    for key in [Key::Backspace, Key::Left, Key::Backspace] {
        press(&mut ui, key);
    }
    assert_eq!((ui.get::<ChipField>(id).unwrap().values().join(","), chip_at(&mut ui, id)), ("a,c".into(), Some(0)));
    press(&mut ui, Key::Delete);
    assert_eq!((ui.get::<ChipField>(id).unwrap().values().join(","), chip_at(&mut ui, id)), ("c".into(), Some(0)));
    // back to the text
    press(&mut ui, Key::Right);
    assert_eq!(chip_at(&mut ui, id), None);
}

#[test]
fn the_keyboard_reaches_the_mark_of_a_chip() {
    let (mut ui, id) = focused(ChipField::new("To").chips(["a", "b", "c"]).width(300));
    let shift = Mods { shift: true, ..Mods::default() };
    press(&mut ui, Key::Left);
    press(&mut ui, Key::Left);
    assert_eq!(chip_at(&mut ui, id), Some(1));
    press(&mut ui, Key::Tab);
    assert_eq!(chip_at(&mut ui, id), Some(4));
    ui.key(Key::Tab, shift);
    assert_eq!(chip_at(&mut ui, id), Some(1));
    // the arrows go by chips
    for (key, at) in [(Key::Tab, 4), (Key::Left, 1), (Key::Tab, 4), (Key::Right, 2)] {
        press(&mut ui, key);
        assert_eq!(chip_at(&mut ui, id), Some(at));
    }
    press(&mut ui, Key::Tab);
    // the character of the space is not typed
    press(&mut ui, Key::Space);
    typed(&mut ui, " ");
    assert_eq!((chip_at(&mut ui, id), ui.get::<ChipField>(id).unwrap().values().len()), (Some(1), 2));
    for _ in 0..2 {
        press(&mut ui, Key::Tab);
        press(&mut ui, Key::Space);
        typed(&mut ui, " ");
    }
    assert_eq!((ui.get::<ChipField>(id).unwrap().values().len(), ui.get::<ChipField>(id).unwrap().typed()), (0, ""));
    // from the mark Tab leaves
    ui.get_mut::<ChipField>(id).unwrap().set_chips(["a"]);
    press(&mut ui, Key::Left);
    press(&mut ui, Key::Tab);
    let next = ui.add(ui.root(), uui_controls::Button::new("Next"));
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(next));
}

/// Tab goes from a chip to its mark, and Shift+Tab the same way back.
#[test]
fn tab_stops_at_the_mark_of_a_chip_alone() {
    let (mut ui, id) = focused(Chip::new("Ann").removable());
    let next = ui.add(ui.root(), uui_controls::Button::new("Next"));
    press(&mut ui, Key::Tab);
    assert_eq!((ui.focus(), chip_at(&mut ui, id)), (Some(id), Some(1)));
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(next));
    for at in [1, 0] {
        ui.key(Key::Tab, SHIFT);
        assert_eq!((ui.focus(), chip_at(&mut ui, id)), (Some(id), Some(at)));
    }
    // forward again it starts at the chip
    press(&mut ui, Key::Tab);
    press(&mut ui, Key::Space);
    assert_eq!(events(&mut ui), [Action::Dismiss]);
    // one with nothing at its end is one stop
    let (mut ui, id) = focused(Chip::new("Ann"));
    let next = ui.add(ui.root(), uui_controls::Button::new("Next"));
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(next));
    ui.key(Key::Tab, SHIFT);
    assert_eq!(ui.focus(), Some(id));
}

/// What of a picture is not the same in another, in a rectangle.
fn differs_in(a: &Shot, b: &Shot, r: Rect) -> bool {
    (r[1]..r[3]).any(|y| (r[0]..r[2]).any(|x| a.at(x, y) != b.at(x, y)))
}

#[test]
fn a_chip_and_its_mark_have_their_own_states() {
    for field in [false, true] {
        let (mut ui, id) = if field { focused(ChipField::new("").chips(["Someone"]).width(300)) } else { focused(Chip::new("Someone").removable()) };
        ui.focus_on(None);
        let size = (400, 200);
        ui.resize(size.0, size.1);
        let rest = shot_ui(&mut ui, size);
        let mark = ui.access().into_iter().find(|n| n.id == id && n.access.name == "Remove").unwrap().rect;
        let (y, on, body) = ((mark[1] + mark[3]) / 2, mark[2] - 13, mark[0] - 20);
        // inside of the chip, clear of its edge and of the mark
        let left = [body - 12, mark[1] + 4, body + 8, mark[3] - 4];
        let around = [mark[0] + 1, mark[1] + 4, mark[2] - 5, mark[3] - 4];
        ui.pointer_move(on, y);
        let hot = shot_ui(&mut ui, size);
        assert!(differs_in(&rest, &hot, around) && !differs_in(&rest, &hot, left), "{field}: the pointer on the mark");
        ui.pointer_down(on, y, 1, Pointer::Main, Mods::default());
        let held = shot_ui(&mut ui, size);
        assert!(differs_in(&hot, &held, around) && !differs_in(&rest, &held, left), "{field}: a press on the mark");
        // let go outside, nothing is removed
        ui.pointer_move(390, 190);
        ui.pointer_up(390, 190);
        assert!(!events(&mut ui).contains(&Action::Dismiss) && ui.access().iter().any(|n| n.access.name == "Remove"));
        // and no ring until a key is used
        let focused = shot_ui(&mut ui, size);
        ui.pointer_down(body, y, 1, Pointer::Main, Mods::default());
        ui.pointer_up(body, y);
        ui.pointer_move(390, 190);
        let clicked = shot_ui(&mut ui, size);
        let chip = [mark[0] - 60, mark[1] - 3, mark[2] + 3, mark[3] + 3];
        assert!(!differs_in(&focused, &clicked, chip), "{field}: a click shows no ring");
        // a key shows it; in the field the first Backspace does no more than that
        press(&mut ui, if field { Key::Backspace } else { Key::Left });
        let ring = shot_ui(&mut ui, size);
        assert!(differs_in(&clicked, &ring, chip) && ui.access().iter().any(|n| n.access.name == "Remove"), "{field}: a key shows it");
        press(&mut ui, if field { Key::Tab } else { Key::Right });
        assert!(differs_in(&ring, &shot_ui(&mut ui, size), chip), "{field}: the ring of the mark is another");
        assert_partial_repaint(&mut ui, size);
    }
}

#[test]
fn chip_field_grows_with_its_chips() {
    let (mut ui, id) = one(ChipField::new("").width(150));
    let height = |ui: &Ui| ui.rect(id)[3] - ui.rect(id)[1];
    let before = height(&ui);
    ui.get_mut::<ChipField>(id).unwrap().set_chips(["first one", "second one", "third"]);
    ui.layout();
    assert!(height(&ui) > before);
    assert_partial_repaint(&mut ui, (400, 400));
}

#[test]
fn segmented_single_and_multiple() {
    let (mut ui, id) = focused(SegmentedButton::new("View", &["Day", "Week", "Month"]).selected(0));
    press(&mut ui, Key::Right);
    press(&mut ui, Key::End);
    press(&mut ui, Key::Right);
    assert_eq!(events(&mut ui), [Action::Select(1), Action::Select(2), Action::Select(0)]);
    let r = ui.rect(id);
    tap(&mut ui, r[2] - 5, r[1] + 5, 1);
    tap(&mut ui, r[2] - 5, r[1] + 5, 1);
    assert_eq!(events(&mut ui), [Action::Select(2)]);
    let items: Vec<_> = ui.access().into_iter().filter(|n| n.access.role == Role::Radio).collect();
    assert_eq!((items.len(), items[2].access.checked), (3, Some(Checked::On)));

    let (mut ui, id) = focused(SegmentedButton::new("Style", &["B", "I"]).multiple().selected(0));
    press(&mut ui, Key::Right);
    assert_eq!(events(&mut ui), []);
    press(&mut ui, Key::Space);
    let s = ui.get::<SegmentedButton>(id).unwrap();
    assert!(s.is_selected(0) && s.is_selected(1));
    press(&mut ui, Key::Space);
    assert!(!ui.get::<SegmentedButton>(id).unwrap().is_selected(1));
}

/// A window background, so that the sheet reads like a window.
struct Back;

impl Widget for Back {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        Flex::row().pad(12).gap(16).align(Align::Start).measure(cx, max)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        Flex::row().pad(12).gap(16).align(Align::Start).arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let color = cx.color(ColorRole::Window);
        cx.target.fill(cx.rect, color);
    }
}

#[test]
fn sheet() {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (760, 620), Back);
    let root = ui.root();
    let [a, b, c] = [0, 1, 2].map(|_| ui.add(root, Flex::column().gap(8).align(Align::Start)));
    ui.add(a, TextField::new("Label").placeholder("Placeholder"));
    ui.add(a, TextField::new("With text").text("Ada Lovelace").helper("A helper line"));
    let error = ui.add(a, TextField::new("E-mail").text("ada@"));
    ui.get_mut::<TextField>(error).unwrap().set_error(Some("Not an address"));
    ui.add(a, TextField::new("Password").password().text("secret"));
    let off = ui.add(a, TextField::new("Disabled").text("cannot"));
    ui.set_enabled(off, false);
    ui.add(a, TextField::new("Too long").text("a text that does not fit in the box at all").leading(uui_controls::Icon::Edit));
    ui.add(a, SearchField::new("Search"));
    ui.add(a, SearchField::new("Search").text("invoices"));
    ui.add(a, NumberField::new("Copies", 0, 9).value(9));

    ui.add(
        b,
        TextArea::new("Notes")
            .width(220)
            .rows(4)
            .text("A wrapped text area with more than four lines of text, so that the scroll bar shows.\nSecond paragraph.\nThird."),
    );
    ui.add(b, Select::new("Select", ["Small", "Medium"]).selected(1));
    ui.add(b, Select::new("Nothing chosen", ["Small"]).placeholder("Choose one"));
    ui.add(b, ComboBox::new("Combo box", ["Apple", "Banana"]).selected(0));
    ui.add(b, ChipField::new("Recipients").chips(["ann", "bob", "a longer name"]).width(220));

    let chips = ui.add(c, Flex::row().gap(6));
    ui.add(chips, Chip::new("Assist").icon(uui_controls::Icon::Star));
    ui.add(chips, Chip::new("Filter").filter(true));
    let chips = ui.add(c, Flex::row().gap(6));
    ui.add(chips, Chip::new("Removable").removable());
    let off = ui.add(chips, Chip::new("Off"));
    ui.set_enabled(off, false);
    ui.add(c, SegmentedButton::new("View", &["Day", "Week", "Month"]).selected(1));
    ui.add(c, SegmentedButton::new("Style", &["Bold", "Italic"]).multiple().selected(0).selected(1));
    let field = ui.add(c, TextField::new("Focused, with a selection").text("select this part"));
    ui.focus_on(Some(field));
    ui.key(Key::Left, Mods { shift: true, ctrl: true, alt: false, meta: false });
    let open = ui.add(c, Select::new("Open select", ["First", "Second", "Third"]).selected(1));
    click(&mut ui, open);
    ui.focus_on(Some(field));
    ui.layout();
    check(env!("CARGO_MANIFEST_DIR"), "inputs", &shot_ui(&mut ui, (760, 620)));
    assert_partial_repaint(&mut ui, (760, 620));
}

#[test]
fn activating_an_open_list_closes_it() {
    let (mut ui, select) = one(Select::new("City", ["Recife", "Natal"]));
    let root = ui.root();
    let combo = ui.add(root, ComboBox::new("Town", ["Recife", "Natal"]));
    for id in [select, combo] {
        for layers in [1, 0, 1] {
            ui.activate_node(id);
            assert_eq!(ui.layer_count(), layers);
        }
    }
}

#[test]
fn a_space_on_a_chip_is_not_typed() {
    let (mut ui, id) = focused(ChipField::new("To").width(200));
    typed(&mut ui, "a");
    press(&mut ui, Key::Enter);
    press(&mut ui, Key::Left);
    typed(&mut ui, " ");
    press(&mut ui, Key::Delete);
    assert!(ui.get::<ChipField>(id).unwrap().values().is_empty());
}

#[test]
fn the_caret_stays_on_the_wrapped_line_it_was_sent_to() {
    // 15 characters a line, as above
    let (mut ui, id) = focused(TextArea::new("").width(120).rows(3).text("aaaa bbbb cccc dddd eeee"));
    let at = |ui: &Ui| ui.get::<TextArea>(id).unwrap().selection().0;
    ui.key(Key::End, CTRL);
    press(&mut ui, Key::Up);
    assert!(at(&ui) < 15, "{}", at(&ui));
    let r = ui.rect(id);
    // right of the text of the first line
    tap(&mut ui, r[2] - 24, r[1] + 6 + 4, 1);
    assert_eq!(at(&ui), 14);
}

#[test]
fn the_mouse_selects_in_a_chip_field_as_in_a_text_field() {
    let (mut ui, id) = focused(ChipField::new("").width(200));
    typed(&mut ui, "one two");
    let r = ui.rect(id);
    let (x, y) = (r[0] + 8, (r[1] + r[3]) / 2);
    tap(&mut ui, x, y, 1);
    tap(&mut ui, x, y, 2);
    press(&mut ui, Key::Delete);
    assert_eq!(ui.get::<ChipField>(id).unwrap().typed(), " two");
    ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
    ui.pointer_move(r[2] - 10, y);
    ui.pointer_up(r[2] - 10, y);
    press(&mut ui, Key::Delete);
    assert_eq!(ui.get::<ChipField>(id).unwrap().typed(), "");
}

fn pixels_that_differ(a: &Shot, b: &Shot) -> Option<Rect> {
    let mut out: Option<Rect> = None;
    for y in 0..a.height {
        for x in 0..a.width {
            if a.at(x, y) != b.at(x, y) {
                let r = out.get_or_insert([x, y, x + 1, y + 1]);
                *r = [r[0].min(x), r[1].min(y), r[2].max(x + 1), r[3].max(y + 1)];
            }
        }
    }
    out
}

#[test]
fn the_caret_and_the_selection_fit_the_letters() {
    const TEXT: Rgb = 0x202020;
    for scale in SCALES {
        let widgets: [fn(&mut Ui) -> NodeId; 3] = [
            |ui| ui.add(ui.root(), TextField::new("Name")),
            |ui| ui.add(ui.root(), TextArea::new("Name")),
            |ui| ui.add(ui.root(), ChipField::new("Name")),
        ];
        for add in widgets {
            let mut ui = ui();
            ui.set_scale(scale);
            let id = add(&mut ui);
            ui.resize(900, 400);
            ui.focus_on(Some(id));
            typed(&mut ui, "abcdef");
            for _ in 0..3 {
                press(&mut ui, Key::Left);
            }
            let lit = shot_ui(&mut ui, (900, 400));
            ui.take_damage();
            let due = ui.next_wake().expect("blinks");
            ui.tick(due);
            let damage = ui.take_damage();
            let dark = shot_ui(&mut ui, (900, 400));
            let caret = pixels_that_differ(&lit, &dark).expect("a caret");
            assert_eq!(caret[2] - caret[0], ui.env.stroke(1), "{scale:?}");
            assert!(damage.len() == 1 && damage[0][2] - damage[0][0] < ui.env.px(10), "only the caret is painted again: {damage:?}");
            // the letters are blocks with a pixel between them
            let r = ui.rect(id);
            let foot = (caret[1]..caret[3]).rev().find(|y| (r[0]..r[2]).filter(|x| dark.at(*x, *y) == TEXT).count() > 6).expect("letters");
            let starts: Vec<i32> = (r[0] + 1..r[2]).filter(|x| dark.at(*x, foot) == TEXT && dark.at(x - 1, foot) != TEXT).collect();
            assert_eq!((starts.len(), starts[3]), (6, caret[0]), "{scale:?}");
            // ascent above the baseline and descent below it
            let m = ui.env.metrics(uui_core::TextRole::Body);
            assert_eq!([caret[1], caret[3]], [foot + 1 - m.ascent, foot + 1 + m.descent], "{scale:?}");
            ui.key(Key::End, SHIFT);
            ui.tick(due + 1);
            let band = shot_ui(&mut ui, (900, 400));
            let (x, y) = (starts[4], caret[1]);
            assert_eq!([band.at(x, y), band.at(starts[2], y)], [0x3060C0, 0xFFFFFF], "{scale:?}");
            assert_ne!(band.at(x, y - 1), 0x3060C0, "{scale:?}");
        }
    }
}

#[test]
fn a_drop_down_list_has_its_own_height() {
    for scale in SCALES {
        let mut ui = ui();
        ui.set_scale(scale);
        ui.set_token("uui.size.select", Some(Value::Px(31)));
        let ids = [
            ui.add(ui.root(), TextField::new("")),
            ui.add(ui.root(), Select::new("", ["One"])),
            ui.add(ui.root(), ComboBox::new("", ["One"])),
        ];
        ui.layout();
        let heights = ids.map(|id| ui.rect(id)[3] - ui.rect(id)[1]);
        assert_eq!(heights, [scale.px(25), scale.px(31), scale.px(31)]);
        assert_eq!(ui.rect(ids[1])[2] - ui.rect(ids[1])[0], scale.px(200).min(400 - 2 * scale.px(8)));
    }
}

#[test]
fn hovering_paints_only_the_two_segments_again() {
    let (mut ui, id) = one(SegmentedButton::new("Day", &["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]));
    let r = ui.rect(id);
    let width = (r[2] - r[0]) / 7;
    ui.pointer_move(r[0] + 3, r[1] + 5);
    ui.take_damage();
    for i in 1..7 {
        ui.pointer_move(r[0] + i * width + 3, r[1] + 5);
        let d: i32 = ui.take_damage().iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum();
        assert!(d > 0 && d < 3 * width * (r[3] - r[1]), "{d}");
    }
}

#[test]
fn the_arrows_of_a_number_field_are_a_mirror() {
    for scale in SCALES {
        for height in 20..34 {
            let (mut ui, id) = one(NumberField::new("", -9, 9));
            ui.set_scale(scale);
            ui.set_token("uui.size.field", Some(Value::Px(height)));
            ui.layout();
            let r = ui.rect(id);
            let s = shot_ui(&mut ui, (r[2] + 20, r[3] + 20));
            let mid = r[2] - ui.env.size(Size::IconButtonWidth) * 3 / 8;
            for dy in 0..(r[3] - r[1]) / 2 {
                for x in mid - 4..mid + 4 {
                    assert_eq!(s.at(x, r[1] + dy), s.at(x, r[3] - 1 - dy), "{x}, {dy} of {r:?} at {scale:?}");
                }
            }
        }
    }
}

#[test]
fn a_field_without_the_focus_lets_the_host_sleep() {
    type Add<'a> = &'a dyn Fn(&mut Ui, NodeId) -> NodeId;
    let fields: [Add; 4] = [
        &|ui, r| ui.add(r, TextField::new("Name")),
        &|ui, r| ui.add(r, TextArea::new("Notes")),
        &|ui, r| ui.add(r, NumberField::new("Copies", 0, 9)),
        &|ui, r| ui.add(r, ChipField::new("Tags")),
    ];
    for add in fields {
        let mut ui = ui();
        let root = ui.root();
        let id = add(&mut ui, root);
        ui.layout();
        ui.focus_on(Some(id));
        for t in 1..5 {
            ui.tick(t * 1000);
        }
        assert!(ui.next_wake().is_some());
        ui.focus_on(None);
        ui.tick(6000);
        let _ = shot_ui(&mut ui, (400, 400));
        assert_eq!((ui.next_wake(), ui.needs_paint()), (None, false));
    }
}

#[test]
fn an_edit_paints_its_lines_only() {
    let size = (400, 400);
    for scale in [Scale::ONE, Scale::ratio(3, 2)] {
        let (mut ui, id) = focused(TextArea::new("Notes").width(160).rows(6).text("one two three four\nfive\nsix"));
        ui.set_scale(scale);
        ui.layout();
        ui.focus_on(None);
        ui.focus_on(Some(id));
        let mut kept = shot_ui(&mut ui, size);
        let mut act = |ui: &mut Ui, name: &str| -> i32 {
            let mut tall = 0;
            for d in ui.take_damage() {
                tall = tall.max(d[3] - d[1]);
                let part = uui_testkit::shot(size.0, size.1, 0xff00ff, |t| {
                    t.set_clip(d);
                    ui.paint(t);
                });
                for y in d[1]..d[3] {
                    for x in d[0]..d[2] {
                        kept.pixels[(y * size.0 + x) as usize] = part.at(x, y);
                    }
                }
            }
            let whole = shot_ui(ui, size);
            assert_eq!(pixels_that_differ(&kept, &whole), None, "{name} at {scale:?}");
            tall
        };
        let r = ui.rect(id);
        let line = ui.env.line(TextRole::Body);
        ui.type_char('a');
        assert!(act(&mut ui, "a letter") <= 3 * line, "of {r:?}");
        type Act<'a> = &'a dyn Fn(&mut Ui);
        let few: [(&str, Act); 14] = [
            ("wrapping", &|ui| typed(ui, "bcd efgh ijkl")),
            ("down", &|ui| _ = press(ui, Key::Down)),
            ("select", &|ui| _ = ui.key(Key::Down, SHIFT)),
            ("select more", &|ui| _ = ui.key(Key::Left, SHIFT)),
            ("replace", &|ui| _ = ui.type_char('Z')),
            ("new line", &|ui| _ = press(ui, Key::Enter)),
            ("back", &|ui| _ = press(ui, Key::Backspace)),
            ("blink", &|ui| ui.tick(ui.env.clock + 700)),
            ("after the blink", &|ui| _ = press(ui, Key::Left)),
            ("press", &|ui| tap(ui, r[0] + 30, r[1] + 50, 1)),
            ("word", &|ui| tap(ui, r[0] + 30, r[1] + 50, 2)),
            ("many lines", &|ui| ui.paste("1\n2\n3\n4\n5\n6\n7\n8")),
            ("all", &|ui| _ = ui.key(Key::Letter('a'), CTRL)),
            ("nothing", &|ui| _ = press(ui, Key::Delete)),
        ];
        for (name, f) in few {
            f(&mut ui);
            act(&mut ui, name);
        }
        assert_eq!(text_of_area(&ui, id), "");
    }
}

fn text_of_area(ui: &Ui, id: NodeId) -> String {
    ui.get::<TextArea>(id).unwrap().value().into()
}

/// The arrow of a held spin button goes where the theme moves its content.
#[test]
fn a_pushed_spin_button_moves_its_arrow() {
    let (mut ui, id) = one(NumberField::new("", -9, 9));
    let r = ui.rect(id);
    let size = (r[2] + 20, r[3] + 20);
    let x = r[2] - ui.env.size(Size::IconButtonWidth) * 3 / 8;
    // the ink of the arrow in the upper half, away from the lines around it
    let top = |s: &Shot| (r[1] + 3..(r[1] + r[3]) / 2).find(|y| (x - 5..x + 5).any(|x| s.at(x, *y) & 0xFF < 0x60)).expect("an arrow");
    let rest = top(&shot_ui(&mut ui, size));
    ui.pointer_down(x, r[1] + 5, 1, uui_core::Button::Main, Mods::default());
    assert_eq!(top(&shot_ui(&mut ui, size)), rest + 1);
}

/// With a theme that draws it, a list to choose from is a button: it has the
/// states of one, and its drop button none. The others get a field.
#[test]
fn a_select_is_a_part_of_its_own() {
    let look = Recorder::default();
    let mut ui = uui_testkit::ui(Box::new(look.clone()), Box::new(Plain::default()), (400, 400), Flex::column().pad(8).align(Align::Start));
    let id = ui.add(ui.root(), Select::new("Size", ["Small", "Large"]));
    let combo = ui.add(ui.root(), ComboBox::new("Name", ["Ann", "Bob"]));
    ui.layout();
    let state = |ui: &mut Ui| {
        look.log.borrow_mut().clear();
        let _ = shot_ui(ui, (400, 400));
        let drop = look.log.borrow().iter().filter(|(p, ..)| *p == Part::DropButton).map(|d| d.2).collect::<Vec<_>>();
        (look.painted(|c| matches!(c, Common::Select { .. })), drop)
    };
    let (select, _) = state(&mut ui);
    assert!(!select.is_empty());
    // what can be typed in stays a field
    assert!(!look.painted(|c| matches!(c, Common::Combo { .. })).is_empty());
    let combo = ui.rect(combo);
    assert!(select.iter().all(|(r, _)| r[1] < combo[1]));
    let r = select[0].0;
    ui.pointer_move((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    let (select, drop) = state(&mut ui);
    assert!(select[0].1.has(State::HOT) && !drop[0].has(State::HOT));
    click(&mut ui, id);
    let (select, drop) = state(&mut ui);
    assert!(select[0].1.has(State::OPEN) && !drop[0].has(State::OPEN));
}

/// The segment after the chosen one is told, for the line between them, and the
/// labels have a text of their own.
#[test]
fn segments_know_of_the_chosen_neighbour() {
    let look = Recorder::default();
    let mut ui = uui_testkit::ui(Box::new(look.clone()), Box::new(Plain::default()), (400, 100), Flex::column().align(Align::Start));
    let id = ui.add(ui.root(), SegmentedButton::new("Range", &["Day", "Week", "Month"]).selected(1));
    let _ = shot_ui(&mut ui, (400, 100));
    let after: Vec<bool> = look.painted(|c| matches!(c, Common::Segment(_))).iter().map(|(_, s)| s.has(State::AFTER_SELECTED)).collect();
    assert_eq!(after, [false, false, true]);
    let before = ui.rect(id);
    assert!(ui.set_token("uui.text.segment.size", Some(Value::Px(24))));
    ui.layout();
    assert!(ui.rect(id)[2] > before[2]);
}

/// One step, as in the field of Windows: what is typed in a row goes at once, and to undo again brings it back.
#[test]
fn a_field_takes_back_its_last_change() {
    let undo = |ui: &mut Ui| _ = ui.key(Key::Letter('z'), CTRL);
    let (mut ui, id) = focused(TextField::new("").text("ab"));
    undo(&mut ui);
    assert_eq!((text_of(&ui, id).as_str(), events(&mut ui)), ("ab", vec![]));
    typed(&mut ui, "cde");
    undo(&mut ui);
    assert_eq!(text_of(&ui, id), "ab");
    undo(&mut ui);
    assert_eq!(text_of(&ui, id), "abcde");
    // what came back is selected; the caret goes elsewhere: another change
    assert_eq!(ui.get::<TextField>(id).unwrap().selection(), (2, 5));
    press(&mut ui, Key::End);
    typed(&mut ui, "f");
    press(&mut ui, Key::Home);
    typed(&mut ui, "xy");
    undo(&mut ui);
    assert_eq!(text_of(&ui, id), "abcdef");
    // what was selected is selected again
    ui.key(Key::Letter('a'), CTRL);
    press(&mut ui, Key::Delete);
    assert_eq!(text_of(&ui, id), "");
    events(&mut ui);
    undo(&mut ui);
    let field = ui.get::<TextField>(id).unwrap();
    assert_eq!((field.value(), field.selection()), ("abcdef", (0, 6)));
    assert_eq!(events(&mut ui).len(), 1);
    // nothing of a text that the program put there
    ui.get_mut::<TextField>(id).unwrap().set_text("new");
    undo(&mut ui);
    assert_eq!(text_of(&ui, id), "new");
    // one that cannot be written in stays as it is
    ui.paste("er");
    ui.get_mut::<TextField>(id).unwrap().set_read_only(true);
    undo(&mut ui);
    assert_eq!(text_of(&ui, id), "newer");
}

#[test]
fn a_field_writes_in_capital_or_small_letters() {
    let (mut ui, id) = focused(TextField::new(""));
    ui.get_mut::<TextField>(id).unwrap().set_case(Some(uui_inputs::Case::Upper));
    typed(&mut ui, "a\u{e7}");
    ui.paste("b");
    ui.get_mut::<TextField>(id).unwrap().set_case(Some(uui_inputs::Case::Lower));
    ui.paste("C");
    assert_eq!(text_of(&ui, id), "A\u{c7}Bc");
}

#[test]
fn a_set_of_chips_is_one_choice_or_several() {
    let labels = ["Any", "Restaurant", "Bar", "Museum"];
    let on = |ui: &Ui, id| (0..4).filter(|i| ui.get::<ChipSet>(id).unwrap().is_selected(*i)).collect::<Vec<_>>();
    let (mut ui, id) = focused(ChipSet::new("Kind", &labels).selected(0));
    for key in [Key::Right, Key::Space, Key::End, Key::Enter, Key::Enter] {
        assert!(press(&mut ui, key), "{key:?}");
    }
    assert_eq!((events(&mut ui), on(&ui, id)), (vec![Action::Select(1), Action::Select(3), Action::Select(3)], vec![]));
    // one is always chosen
    let (mut ui, id) = focused(ChipSet::new("Kind", &labels).required().selected(0));
    press(&mut ui, Key::Enter);
    assert_eq!((events(&mut ui), on(&ui, id)), (vec![], vec![0]));
    let (mut ui, id) = focused(ChipSet::new("Kind", &labels).multiple().selected(0));
    for key in [Key::Left, Key::Space] {
        press(&mut ui, key);
    }
    assert_eq!(on(&ui, id), [0, 3]);
    // in lines, when there is no room for one, and nothing moves when one is chosen
    let size = |ui: &Ui, id| { let r = ui.rect(id); (r[2] - r[0], r[3] - r[1]) };
    let mut narrow = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (150, 400), Flex::column().align(Align::Start));
    let set = narrow.add(narrow.root(), ChipSet::new("Kind", &labels).multiple());
    narrow.layout();
    let before = size(&narrow, set);
    assert!(before.0 <= 150 && before.1 > 2 * size(&ui, id).1, "{before:?}");
    narrow.get_mut::<ChipSet>(set).unwrap().set_selected(&[0, 1, 2, 3]);
    narrow.layout();
    assert_eq!(size(&narrow, set), before);
}

#[test]
fn a_chip_with_a_menu_has_two_targets() {
    let menu = || vec![uui_overlays::MenuEntry::new(7, "Anyone"), uui_overlays::MenuEntry::new(8, "Known")];
    let (mut ui, id) = focused(Chip::new("From").filter(false).menu("Kinds of people", menu()));
    let r = ui.rect(id);
    ui.pointer_down(r[0] + 6, r[1] + 6, 1, Pointer::Main, Mods::default());
    ui.pointer_up(r[0] + 6, r[1] + 6);
    assert_eq!((events(&mut ui), ui.layer_count()), (vec![Action::Toggle(true)], 0));
    ui.layout();
    let r = ui.rect(id);
    ui.pointer_down(r[2] - 6, r[1] + 6, 1, Pointer::Main, Mods::default());
    ui.pointer_up(r[2] - 6, r[1] + 6);
    assert_eq!((events(&mut ui), ui.layer_count()), (vec![], 1));
    press(&mut ui, Key::Escape);
    // for assistive technology it is two buttons
    let told: Vec<_> = ui.access().iter().filter(|n| n.access.role == Role::Button).map(|n| (n.access.name.clone(), n.access.checked, n.access.expanded)).collect();
    assert_eq!(told, [("From".into(), Some(Checked::On), None), ("Kinds of people".into(), None, Some(false))]);
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Enter);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!((events(&mut ui), ui.layer_count()), (vec![Action::Command(8)], 0));
}

#[test]
fn a_text_area_has_its_lines_unless_it_is_asked_to_take_the_room() {
    let text = "l1\nl2\nl3\nl4\nl5\nl6\nl7\nl8\nl9\nl10\nl11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20";
    let window = |area: TextArea, grow: u16| {
        let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (300, 240), Flex::column());
        let id = ui.add(ui.root(), area.text(text));
        ui.set_grow(id, grow);
        let below = ui.add(ui.root(), uui_controls::Label::new("Below"));
        ui.layout();
        ui.focus_on(Some(id));
        (ui, id, below)
    };
    let caret = |ui: &Ui, id: NodeId| ui.get::<TextArea>(id).unwrap().selection().0;

    let (mut ui, id, _) = window(TextArea::new("").named("Notes").rows(2), 0);
    let lines = ui.rect(id)[3];
    assert!(lines < 60, "two lines, with all the room there is");
    press(&mut ui, Key::PageDown);
    assert_eq!(caret(&ui, id), 6, "a page is its lines");

    // a share of what is free: what is after it has its place
    let (mut ui, id, below) = window(TextArea::new("").named("Notes").rows(2), 1);
    assert_eq!((ui.rect(id)[3], ui.rect(below)[3]), (ui.rect(below)[1], 240));
    let r = ui.rect(id);
    tap(&mut ui, r[0] + 6, r[3] - 12, 1);
    assert!(caret(&ui, id) >= 27, "the box and its text go to the foot: {}", caret(&ui, id));
    ui.key(Key::Home, CTRL);
    press(&mut ui, Key::PageDown);
    assert!(caret(&ui, id) >= 27, "a page is what is seen");
    assert_partial_repaint(&mut ui, (300, 240));
    ui.set_grow(id, 0);
    ui.layout();
    assert_eq!(ui.rect(id)[3], lines);

    // all of the container, and with it when it changes
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (300, 240), Flex::column());
    let id = ui.add(ui.root(), TextArea::new("Notes").text(text).fill());
    ui.layout();
    assert_eq!(ui.rect(id), [0, 0, 300, 240]);
    ui.resize(200, 120);
    ui.layout();
    assert_eq!(ui.rect(id), [0, 0, 200, 120]);
    assert_partial_repaint(&mut ui, (200, 120));

    // in what scrolls it fills what is seen, and is never less than its lines
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (300, 30), Scroll::new());
    let id = ui.add(ui.root(), TextArea::new("").named("Notes").rows(2).fill());
    ui.layout();
    assert_eq!(ui.rect(id)[3], lines);
}
