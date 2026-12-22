// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the overlays through `Ui`, with the plain theme.

use uui_controls::Icon;
use uui_core::*;
use uui_overlays::*;
use uui_testkit::{Plain, Shot, assert_partial_repaint, check, click, press, shot_ui, ui};

fn entries() -> Vec<MenuEntry> {
    vec![
        MenuEntry::new(1, "New").icon(Icon::File).shortcut("Ctrl+N"),
        MenuEntry::new(2, "Open").shortcut("Ctrl+O"),
        MenuEntry::separator(),
        MenuEntry::new(3, "Wrap lines").checked(true),
        MenuEntry::new(4, "Export").enabled(false),
        MenuEntry::new(5, "Recent").submenu(vec![MenuEntry::new(51, "a.txt"), MenuEntry::new(52, "b.txt")]),
    ]
}

fn tree(root: impl Widget, size: (i32, i32)) -> Ui {
    ui(Box::new(Plain), Box::new(Plain), size, root)
}

/// A root that paints the window colour, for the sheet.
struct Page;

impl Widget for Page {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let color = cx.color(ColorRole::Window);
        cx.target.fill(cx.rect, color);
    }
}

fn column() -> Flex {
    Flex::column().align(Align::Start).pad(10)
}

fn menu_screen() -> (Ui, NodeId) {
    let mut ui = tree(column(), (420, 300));
    let button = ui.add(ui.root(), MenuButton::new("File", entries()));
    ui.layout();
    ui.focus_on(Some(button));
    (ui, button)
}

fn popup(ui: &mut Ui) -> NodeId {
    ui.focus().expect("a menu has the focus")
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    core::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn centre(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

/// The middle of an item a component paints.
fn item(ui: &mut Ui, name: &str) -> (i32, i32) {
    centre(ui.access().iter().find(|n| n.access.name == name).unwrap_or_else(|| panic!("no item {name}")).rect)
}

fn press_at(ui: &mut Ui, (x, y): (i32, i32)) {
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
}

#[test]
fn menu_keyboard_wraps_skips_separators_and_returns_focus() {
    let (mut ui, button) = menu_screen();
    press(&mut ui, Key::Down);
    assert_eq!(ui.layer_count(), 1);
    let menu = popup(&mut ui);
    let active = |ui: &Ui| ui.get::<MenuPopup>(menu).unwrap().active();
    assert_eq!(active(&ui), Some(0));
    press(&mut ui, Key::Up);
    assert_eq!(active(&ui), Some(5), "wraps to the last");
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    assert_eq!(active(&ui), Some(3), "the separator is skipped");
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!(ui.layer_count(), 1, "a disabled entry is focused but does nothing");
    assert!(actions(&mut ui).is_empty());
    press(&mut ui, Key::Home);
    press(&mut ui, Key::Enter);
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(actions(&mut ui), [Action::Command(1)]);
    assert_eq!(ui.focus(), Some(button));
    assert!(!ui.get::<MenuButton>(button).unwrap().is_open());
}

#[test]
fn submenu_opens_right_closes_left_and_reports_through_the_button() {
    let (mut ui, button) = menu_screen();
    press(&mut ui, Key::Up);
    let menu = popup(&mut ui);
    press(&mut ui, Key::Right);
    assert_eq!(ui.layer_count(), 2);
    press(&mut ui, Key::Left);
    assert_eq!(ui.layer_count(), 1);
    assert_eq!(ui.focus(), Some(menu));
    press(&mut ui, Key::Enter);
    assert_eq!(ui.layer_count(), 2, "Enter opens it too");
    press(&mut ui, Key::Escape);
    assert_eq!(ui.layer_count(), 1, "Escape closes one level");
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(actions(&mut ui), [Action::Command(52)]);
    assert_eq!(ui.focus(), Some(button));
}

#[test]
fn tab_closes_every_level_and_typing_moves() {
    let (mut ui, _) = menu_screen();
    press(&mut ui, Key::Enter);
    let menu = popup(&mut ui);
    ui.type_char('r');
    assert_eq!(ui.get::<MenuPopup>(menu).unwrap().active(), Some(5));
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Tab);
    assert_eq!(ui.layer_count(), 0);
    assert!(actions(&mut ui).is_empty());
}

#[test]
fn menu_with_the_mouse() {
    let (mut ui, button) = menu_screen();
    click(&mut ui, button);
    assert_eq!(ui.layer_count(), 1);
    click(&mut ui, button);
    assert_eq!(ui.layer_count(), 0, "a second press closes it");
    click(&mut ui, button);
    let at = item(&mut ui, "Recent");
    ui.pointer_move(at.0, at.1);
    assert_eq!(ui.layer_count(), 2, "hover opens the submenu");
    let at = item(&mut ui, "Open");
    ui.pointer_move(at.0, at.1);
    assert_eq!(ui.layer_count(), 1, "another entry closes it");
    let at = item(&mut ui, "Export");
    press_at(&mut ui, at);
    assert_eq!(ui.layer_count(), 1, "disabled");
    let at = item(&mut ui, "Recent");
    ui.pointer_move(at.0, at.1);
    let at = item(&mut ui, "b.txt");
    ui.pointer_move(at.0, at.1);
    press_at(&mut ui, at);
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(actions(&mut ui), [Action::Command(52)]);
    click(&mut ui, button);
    press_at(&mut ui, (400, 290));
    assert_eq!(ui.layer_count(), 0, "a press outside closes");
    assert!(!ui.get::<MenuButton>(button).unwrap().is_open());
}

#[test]
fn context_menu_and_menu_bar_requests() {
    let mut ui = tree(Spacer(0), (300, 300));
    ui.open_layer(Box::new(MenuPopup::new(entries()).in_menu_bar().active_first()), MenuPopup::layer_at(280, 280), None);
    let menu = popup(&mut ui);
    let r = ui.rect(menu);
    assert!(r[2] <= 300 && r[3] <= 300, "kept inside the window: {r:?}");
    press(&mut ui, Key::Right);
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(actions(&mut ui), [Action::Value(1)]);
}

#[test]
fn a_tall_menu_scrolls_to_the_marked_entry() {
    let mut ui = tree(Spacer(0), (200, 100));
    let many = (0..30).map(|i| MenuEntry::new(i, &format!("Entry {i}"))).collect();
    let id = ui.open_layer(Box::new(MenuPopup::new(many)), MenuPopup::layer_at(0, 0), None);
    assert_eq!(ui.rect(id)[3], 100);
    press(&mut ui, Key::End);
    let last = ui.access().into_iter().find(|n| n.access.name == "Entry 29").unwrap().rect;
    assert!(last[1] >= 0 && last[3] <= 100, "{last:?}");
}

#[test]
fn menu_access_and_disabled_button() {
    let (mut ui, button) = menu_screen();
    ui.set_enabled(button, false);
    click(&mut ui, button);
    assert_eq!(ui.layer_count(), 0);
    ui.set_enabled(button, true);
    ui.activate_item(button, 0);
    let nodes = ui.access();
    let wrap = nodes.iter().find(|n| n.access.name == "Wrap lines").unwrap();
    assert_eq!((wrap.access.role, wrap.access.checked), (Role::MenuItem, Some(Checked::On)));
    assert!(nodes.iter().find(|n| n.access.name == "Export").unwrap().access.disabled);
    assert_eq!(nodes.iter().find(|n| n.access.name == "Recent").unwrap().access.expanded, Some(false));
    let menu = popup(&mut ui);
    ui.activate_item(menu, 1);
    assert_eq!(actions(&mut ui), [Action::Command(2)]);
}

/// An owner of a popup list, as a select is.
#[derive(Default)]
struct Owner {
    passive: bool,
    got: Vec<Action>,
}

impl Widget for Owner {
    fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
        (120, 25)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Key(Key::Down, _) | Event::Down { .. } => {
                let mut list = PopupList::new(["Alpha", "Beta", "Bravo", "Charlie"]).selected(Some(0));
                if self.passive {
                    list = list.passive();
                }
                cx.open(list, PopupList::layer(cx.rect, self.passive));
                true
            }
            Event::Layer(a) => {
                self.got.push(a);
                true
            }
            _ => false,
        }
    }
}

fn owner(passive: bool) -> (Ui, NodeId) {
    let mut ui = tree(column(), (200, 220));
    let id = ui.add(ui.root(), Owner { passive, got: Vec::new() });
    ui.layout();
    ui.focus_on(Some(id));
    (ui, id)
}

#[test]
fn popup_list_keyboard_and_typeahead() {
    let (mut ui, id) = owner(false);
    press(&mut ui, Key::Down);
    let list = popup(&mut ui);
    assert!(ui.rect(list)[2] - ui.rect(list)[0] >= 120, "at least as wide as the field");
    let at = |ui: &Ui| ui.get::<PopupList>(list).unwrap().highlighted();
    assert_eq!(at(&ui), Some(0));
    press(&mut ui, Key::Up);
    assert_eq!(at(&ui), Some(0), "no wrap");
    ui.type_char('b');
    assert_eq!(at(&ui), Some(1));
    ui.type_char('r');
    assert_eq!(at(&ui), Some(2));
    press(&mut ui, Key::Enter);
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(ui.get::<Owner>(id).unwrap().got, [Action::Select(2)]);
    assert_eq!(ui.focus(), Some(id));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Escape);
    assert_eq!(ui.get::<Owner>(id).unwrap().got.last(), Some(&Action::Dismiss));
}

#[test]
fn a_passive_list_leaves_the_focus_with_its_owner() {
    let (mut ui, id) = owner(true);
    press(&mut ui, Key::Down);
    assert_eq!(ui.focus(), Some(id));
    let at = item(&mut ui, "Charlie");
    press_at(&mut ui, at);
    assert_eq!(ui.focus(), Some(id));
    assert_eq!(ui.get::<Owner>(id).unwrap().got, [Action::Select(3)]);
}

fn dialog(shape: DialogShape, role: ButtonRole) -> Dialog {
    Dialog::new("Delete message", "The message will be removed from every folder. This cannot be undone.")
        .shape(shape)
        .button(1, "Delete", role)
        .button(2, "Cancel", ButtonRole::Cancel)
}

fn shown(shape: DialogShape, role: ButtonRole) -> (Ui, DialogNodes) {
    let mut ui = tree(Spacer(0), (440, 240));
    let nodes = dialog(shape, role).show(&mut ui);
    ui.layout();
    (ui, nodes)
}

#[test]
fn dialog_order_follows_the_host() {
    use DialogShape::*;
    for (shape, first) in [(WindowsClassic, "Delete"), (Windows, "Delete"), (Macos, "Cancel"), (Gnome, "Cancel"), (Kde, "Delete")] {
        let (mut ui, nodes) = shown(shape, ButtonRole::Affirmative);
        let names: Vec<String> = ui.access().iter().filter(|n| n.access.role == Role::Button).map(|n| n.access.name.clone()).collect();
        assert_eq!(names[0], first, "{shape:?}");
        let (a, b) = (ui.rect(nodes.buttons[0]), ui.rect(nodes.buttons[1]));
        assert!(a[2] <= b[0], "{shape:?}: {a:?} {b:?}");
        if matches!(shape, Windows | Macos | Gnome) {
            assert!((a[2] - a[0] - (b[2] - b[0])).abs() <= 1, "{shape:?} equal widths");
        }
    }
}

#[test]
fn dialog_focus_trap_and_keys() {
    let (mut ui, nodes) = shown(DialogShape::Windows, ButtonRole::Affirmative);
    assert_eq!(ui.focus(), Some(nodes.buttons[0]), "default button");
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(nodes.buttons[1]));
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(nodes.buttons[0]), "Tab stays inside");
    press(&mut ui, Key::Escape);
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(actions(&mut ui), [Action::Command(2)]);

    let (mut ui, nodes) = shown(DialogShape::Macos, ButtonRole::Destructive);
    assert_eq!(ui.focus(), Some(nodes.buttons[0]), "cancel has the focus when data would be lost");
    press(&mut ui, Key::Tab);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Command(1)]);
    assert_eq!(ui.layer_count(), 0);
}

#[test]
fn dialog_body_mouse_and_close_button() {
    let (mut ui, nodes) = shown(DialogShape::WindowsClassic, ButtonRole::Affirmative);
    let extra = ui.add(nodes.body, Owner::default());
    ui.layout();
    assert!(ui.rect(extra)[3] <= ui.rect(nodes.buttons[0])[1]);
    ui.focus_on(Some(extra));
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Command(1)], "Enter from the body answers the default");

    let (mut ui, nodes) = shown(DialogShape::WindowsClassic, ButtonRole::Affirmative);
    press_at(&mut ui, (2, 2));
    assert_eq!(ui.layer_count(), 1, "modal: a press outside does nothing");
    let r = ui.rect(nodes.dialog);
    // the close button of the plain frame: 24 by 20 inside a 4 border and a 30 band
    press_at(&mut ui, (r[2] - 4 - 12, r[1] + 4 + 15));
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(actions(&mut ui), [Action::Command(2)]);

    let (mut ui, nodes) = shown(DialogShape::Gnome, ButtonRole::Affirmative);
    click(&mut ui, nodes.buttons[0]);
    assert_eq!(actions(&mut ui), [Action::Command(2)]);
}

#[test]
fn snackbar_times_out_and_waits_under_the_pointer() {
    let mut ui = tree(Spacer(0), (400, 200));
    let id = Snackbar::new("Message archived").action(7, "Undo").show(&mut ui);
    assert_eq!(ui.next_wake(), Some(5000));
    assert_eq!(ui.focus(), None);
    ui.tick(4000);
    assert_eq!(ui.layer_count(), 1);
    let at = centre(ui.rect(id));
    ui.pointer_move(at.0, at.1);
    ui.tick(6000);
    assert_eq!(ui.layer_count(), 1, "held by the pointer");
    ui.pointer_move(2, 2);
    ui.tick(10_999);
    assert_eq!(ui.layer_count(), 1);
    ui.tick(11_000);
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(actions(&mut ui), [Action::Dismiss]);

    Snackbar::new("Message archived").action(7, "Undo").timeout(None).show(&mut ui);
    let at = item(&mut ui, "Undo");
    press_at(&mut ui, at);
    assert_eq!(actions(&mut ui), [Action::Command(7)]);
    assert_eq!(ui.layer_count(), 0);
}

#[test]
fn popover_and_drawer_close_from_outside() {
    let (mut ui, id) = owner(false);
    let pop = ui.open_layer(Box::new(Popover::new("Details")), Popover::layer(ui.rect(id)), None);
    let inside = ui.add(pop, Owner::default());
    ui.layout();
    assert!(ui.rect(inside)[0] > ui.rect(pop)[0]);
    press(&mut ui, Key::Escape);
    assert_eq!(ui.layer_count(), 0);
    let drawer = Drawer::new("Navigation").show(&mut ui);
    ui.layout();
    assert_eq!((ui.rect(drawer)[0], ui.rect(drawer)[3]), (0, 220));
    assert!(ui.rect(drawer)[2] < 200);
    press_at(&mut ui, (195, 100));
    assert_eq!(ui.layer_count(), 0);
}

#[test]
fn partial_repaint() {
    let (mut ui, _) = menu_screen();
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Right);
    assert_partial_repaint(&mut ui, (420, 300));
    for shape in [DialogShape::WindowsClassic, DialogShape::Windows] {
        assert_partial_repaint(&mut shown(shape, ButtonRole::Affirmative).0, (440, 240));
    }
    let (mut ui, _) = owner(false);
    press(&mut ui, Key::Down);
    assert_partial_repaint(&mut ui, (200, 220));
}

fn blit(sheet: &mut Shot, part: &Shot, x: i32, y: i32) {
    for row in 0..part.height {
        for col in 0..part.width {
            sheet.pixels[((y + row) * sheet.width + x + col) as usize] = part.at(col, row);
        }
    }
}

#[test]
fn sheet() {
    let mut sheet = Shot { width: 900, height: 1010, pixels: vec![0x00A0_B0A0; 900 * 1010] };

    let mut ui = tree(Page, (420, 270));
    let file = ui.add(ui.root(), column());
    let button = ui.add(file, MenuButton::new("File", entries()));
    ui.layout();
    ui.focus_on(Some(button));
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Right);
    blit(&mut sheet, &shot_ui(&mut ui, (420, 270)), 0, 0);

    let mut ui = tree(Page, (200, 130));
    let holder = ui.add(ui.root(), column());
    let id = ui.add(holder, Owner::default());
    ui.layout();
    ui.focus_on(Some(id));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    blit(&mut sheet, &shot_ui(&mut ui, (200, 130)), 430, 0);

    let mut ui = tree(Page, (260, 130));
    let holder = ui.add(ui.root(), column());
    let over = ui.add(holder, MenuButton::overflow("More", entries()));
    ui.layout();
    ui.focus_on(Some(over));
    let pop = ui.open_layer(Box::new(Popover::new("Details")), Popover::layer([10, 50, 40, 60]), None);
    ui.add(pop, DialogButton::new(0, "Inside a popover", ButtonRole::Other));
    blit(&mut sheet, &shot_ui(&mut ui, (260, 130)), 640, 0);

    let mut ui = tree(Page, (460, 70));
    Snackbar::new("Message archived").action(7, "Undo").show(&mut ui);
    blit(&mut sheet, &shot_ui(&mut ui, (460, 70)), 430, 140);

    let mut ui = tree(Page, (460, 70));
    let drawer = Drawer::new("Navigation").show(&mut ui);
    ui.add(drawer, DialogButton::new(0, "Inbox", ButtonRole::Other));
    ui.add(drawer, DialogButton::new(0, "Archive", ButtonRole::Other));
    blit(&mut sheet, &shot_ui(&mut ui, (460, 70)), 430, 215);

    use DialogShape::*;
    let shapes = [(WindowsClassic, ButtonRole::Affirmative), (Windows, ButtonRole::Affirmative), (Macos, ButtonRole::Destructive), (Gnome, ButtonRole::Destructive), (Kde, ButtonRole::Affirmative)];
    for (i, (shape, role)) in shapes.into_iter().enumerate() {
        let mut ui = tree(Page, (440, 240));
        dialog(shape, role).show(&mut ui);
        press(&mut ui, Key::Function(1));
        blit(&mut sheet, &shot_ui(&mut ui, (440, 240)), 450 * (i as i32 % 2), 290 + 240 * (i as i32 / 2));
    }
    check(env!("CARGO_MANIFEST_DIR"), "overlays", &sheet);
}

#[test]
fn activating_an_open_menu_button_closes_it() {
    let (mut ui, button) = menu_screen();
    for layers in [1, 0, 1] {
        ui.activate_node(button);
        assert_eq!((ui.layer_count(), ui.get::<MenuButton>(button).unwrap().is_open()), (layers, layers == 1));
    }
}

#[test]
fn only_the_main_button_chooses_in_a_menu() {
    for button in [Button::Secondary, Button::Main] {
        let mut ui = tree(column(), (420, 300));
        let menu = ui.open_layer(Box::new(MenuPopup::new(entries())), MenuPopup::layer_at(10, 10), None);
        ui.layout();
        let r = ui.rect(menu);
        ui.pointer_down(r[0] + 40, r[1] + 12, 1, button, Mods::default());
        ui.pointer_up(r[0] + 40, r[1] + 12);
        assert_eq!(ui.poll().is_some(), button == Button::Main);
    }
}

/// The plain theme with the caption of 3.11: a system box and no close button.
struct SystemBox;

impl Theme for SystemBox {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        Plain.draw(t, part, r, state, colors)
    }
    fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        Plain.content(part, r, state)
    }
    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        Plain.label(part, state, colors)
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        Plain.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        if metric == Metric::FixedBorder { Some(2) } else { Plain.metric(metric) }
    }
    fn default_colors(&self) -> &[ColorRef] {
        &[]
    }
}

impl Style for SystemBox {
    fn draws(&self, part: Common) -> bool {
        Plain.draws(part)
    }
    fn name(&self) -> &'static str {
        "system box"
    }
    fn text(&self, role: TextRole) -> TextStyle {
        Plain.text(role)
    }
    fn size(&self, size: Size) -> i32 {
        Plain.size(size)
    }
    fn color(&self, role: ColorRole) -> Rgb {
        Plain.color(role)
    }
    fn caption(&self) -> CaptionShape {
        CaptionShape { system_box: true, order: &[CaptionButton::Minimize, CaptionButton::Maximize], ..CaptionShape::BASE }
    }
}

#[test]
fn a_framed_dialog_has_the_border_and_the_buttons_of_the_frame() {
    let shown = || {
        let mut ui = ui(Box::new(Plain), Box::new(SystemBox), (440, 240), Spacer(0));
        let nodes = dialog(DialogShape::WindowsClassic, ButtonRole::Affirmative).show(&mut ui);
        ui.layout();
        (ui, nodes)
    };
    let (mut ui, nodes) = shown();
    let r = ui.rect(nodes.dialog);
    press_at(&mut ui, (r[2] - 2 - 12, r[1] + 2 + 10));
    assert_eq!(ui.layer_count(), 1, "no close button at the right");
    // the border is the fixed one, 2, and not the 4 of a resizable window; the
    // box, 20 high, is in the middle of the title, 30 high
    press_at(&mut ui, (r[0] + 2, r[1] + 2 + 5));
    assert_eq!(ui.layer_count(), 0);
    assert_eq!(actions(&mut ui), [Action::Command(2)]);
}

#[test]
fn a_command_key_does_not_answer_a_dialog() {
    let (mut ui, _) = shown(DialogShape::Windows, ButtonRole::Affirmative);
    ui.key(Key::Enter, Mods { ctrl: true, ..Mods::default() });
    assert_eq!(ui.layer_count(), 1);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Command(1)]);
}

#[test]
fn a_child_that_grows_stays_inside_the_drawer() {
    let mut ui = tree(Spacer(0), (400, 200));
    let drawer = Drawer::new("Navigation").show(&mut ui);
    ui.add(drawer, Spacer(20));
    let scroll = ui.add(drawer, Scroll::new());
    ui.set_grow(scroll, 1);
    ui.add(scroll, Flex::column().height(900));
    ui.layout();
    assert!(ui.rect(scroll)[3] <= 200, "{:?}", ui.rect(scroll));
}
