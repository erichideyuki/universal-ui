// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the fields, through the tree.

use uui_core::{
    Action, Align, Arrange, Button as Pointer, Checked, ColorRole, Extent, Flex, Key, Measure, Mods, NodeId, Paint, Rect, Role, Ui, UiEvent, Widget,
};
use uui_inputs::{Chip, ChipField, ComboBox, NumberField, SearchField, SegmentedButton, Select, TextArea, TextField};
use uui_testkit::{Plain, assert_partial_repaint, check, click, press, shot_ui};

const SHIFT: Mods = Mods { shift: true, ctrl: false, alt: false, meta: false };
const CTRL: Mods = Mods { shift: false, ctrl: true, alt: false, meta: false };

fn ui() -> Ui {
    uui_testkit::ui(Box::new(Plain), Box::new(Plain), (400, 400), Flex::column().pad(8).gap(8).align(Align::Start))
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
    ui.env.motion = false;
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
    assert_eq!((node.access.role, node.access.name.as_str()), (Role::TextField, "Name, Required"));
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
    press(&mut ui, Key::Home);
    assert_eq!(now(&ui), 1);
    press(&mut ui, Key::End);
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
    ui.activate_item(id, 0);
    assert_eq!(chips(&ui), "");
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
    let mut ui = uui_testkit::ui(Box::new(Plain), Box::new(Plain), (760, 620), Back);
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
