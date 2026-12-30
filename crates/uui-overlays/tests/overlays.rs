// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the overlays through `Ui`, with the plain theme.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use uui_controls::Icon;
use uui_core::*;
use uui_overlays::*;
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, Recorder, Shot, assert_partial_repaint, check, click, press, shot_ui, ui};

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
    ui(Box::new(Plain::default()), Box::new(Plain::default()), size, root)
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
fn a_submenu_that_is_clicked_has_the_focus_and_escape_closes_only_it() {
    let (mut ui, button) = menu_screen();
    click(&mut ui, button);
    let menu = popup(&mut ui);
    let at = item(&mut ui, "Recent");
    ui.pointer_move(at.0, at.1);
    // over it, the menu is open already; a second press does not change that
    for _ in 0..2 {
        press_at(&mut ui, at);
        assert_eq!(ui.layer_count(), 2);
        assert_eq!(ui.focus(), ui.owned_layer(menu), "the keyboard is in the submenu");
    }
    press(&mut ui, Key::Escape);
    assert_eq!(ui.layer_count(), 1, "one Escape, one menu");
    assert_eq!(ui.focus(), Some(menu));
    press(&mut ui, Key::Escape);
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(button)));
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
    assert_eq!(ui.get::<Owner>(id).unwrap().got, [Action::Value(3), Action::Select(3)]);
}

#[test]
fn a_list_closed_by_enter_without_a_choice_says_so() {
    let (mut ui, id) = owner(false);
    press(&mut ui, Key::Down);
    let list = ui.focus().unwrap();
    // nothing is highlighted
    *ui.get_mut::<PopupList>(list).unwrap() = PopupList::new(["One", "Two"]);
    press(&mut ui, Key::Enter);
    assert_eq!((ui.layer_count(), ui.get::<Owner>(id).unwrap().got.last()), (0, Some(&Action::Dismiss)));
}

#[test]
fn the_buttons_of_a_dialog_fit_in_any_window() {
    let shapes = [DialogShape::Windows, DialogShape::WindowsClassic, DialogShape::Macos, DialogShape::Gnome, DialogShape::Kde, DialogShape::Ios];
    for shape in shapes {
        for scale in [Scale::ONE, Scale::ratio(3, 2)] {
            for width in (200..800).step_by(20) {
                let mut ui = tree(Spacer(0), (width, 500));
                ui.set_scale(scale);
                let nodes = Dialog::new("Save", "Save the changes?")
                    .shape(shape)
                    .button(1, "Save changes", ButtonRole::Affirmative)
                    .button(2, "Do not save", ButtonRole::Other)
                    .button(3, "Cancel", ButtonRole::Cancel)
                    .show(&mut ui);
                let field = ui.add(nodes.body, Flex::column().height(30));
                ui.layout();
                let d = ui.rect(nodes.dialog);
                let inside = |r: Rect| r[0] >= d[0] && r[1] >= d[1] && r[2] <= d[2] && r[3] <= d[3];
                assert!(d[0] >= 0 && d[2] <= width, "{d:?}");
                let rects: Vec<Rect> = nodes.buttons.iter().map(|b| ui.rect(*b)).collect();
                for (i, r) in rects.iter().enumerate() {
                    assert!(inside(*r), "{shape:?} in {width}: {r:?} outside of {d:?}");
                    assert!(r[1] >= ui.rect(field)[3], "{shape:?} in {width}: {r:?} over the body");
                    assert!(rects[..i].iter().all(|o| shape::is_empty(shape::intersect(*o, *r))), "{shape:?} in {width}: {rects:?}");
                }
                if rects.windows(2).any(|w| w[0][1] != w[1][1]) {
                    let commands = [1, 2, 3].map(|c| dialog_row(&ui, &nodes, c));
                    assert!(commands.is_sorted(), "the main action is on top: {commands:?}");
                }
            }
        }
    }
}

/// Top of the button with this command.
fn dialog_row(ui: &Ui, nodes: &DialogNodes, command: u32) -> i32 {
    let names = ["Save changes", "Do not save", "Cancel"];
    let id = *nodes.buttons.iter().find(|b| ui.get::<DialogButton>(**b).unwrap().label == names[command as usize - 1]).unwrap();
    ui.rect(id)[1]
}

#[test]
fn a_popup_does_not_cover_what_opened_it() {
    for height in (90..400).step_by(7) {
        for y in (0..height - 30).step_by(11) {
            let field = [10, y, 130, y + 24];
            let kinds: [Box<dyn Widget>; 2] = [
                Box::new(PopupList::new((0..8).map(|i| uui_controls::ListItem::new(&i.to_string())))),
                Box::new(MenuPopup::new((0..12).map(|i| MenuEntry::new(i, "Entry")).collect())),
            ];
            for popup in kinds {
                let mut ui = tree(Spacer(0), (300, height));
                let id = ui.open_layer(popup, PopupList::layer(field, false), None);
                let r = ui.rect(id);
                let least = 2 * ui.env.size(Size::MenuItem) + 2 * ui.env.size(Size::MenuPad);
                assert!(r[1] >= 0 && r[3] <= height);
                if (height - field[3]).max(field[1]) >= least {
                    assert!(shape::is_empty(shape::intersect(r, field)), "{r:?} over {field:?} in {height}");
                }
            }
        }
    }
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
        // the buttons of the dialog, not that of its frame
        let names: Vec<String> = ui.access().iter().filter(|n| n.access.role == Role::Button && n.item.is_none()).map(|n| n.access.name.clone()).collect();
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
    let id = Snackbar::new("Message archived").show(&mut ui);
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

    // a press on it gives it the focus, which holds it; a drag that ends outside
    // is not the pointer over it
    let id = Snackbar::new("Message archived").show(&mut ui);
    let at = centre(ui.rect(id));
    ui.pointer_down(at.0, at.1, 1, Button::Main, Mods::default());
    ui.pointer_move(2, 2);
    ui.pointer_up(2, 2);
    ui.tick(20_000);
    assert_eq!(ui.layer_count(), 1);
    ui.focus_on(None);
    ui.tick(25_000);
    assert_eq!((ui.layer_count(), actions(&mut ui)), (0, vec![Action::Dismiss]));

    // with something to do in it, it waits
    Snackbar::new("Message archived").action(7, "Undo").show(&mut ui);
    ui.tick(1_000_000);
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
    for shape in [DialogShape::WindowsClassic, DialogShape::Windows, DialogShape::Ios] {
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

/// The plain theme with the caption of 3.11, a system box and no close button,
/// popups that tell where their border ends, and a list of what was painted.
#[derive(Default)]
struct SystemBox(Plain, Rc<RefCell<Vec<(Part, State)>>>);

impl Theme for SystemBox {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        self.1.borrow_mut().push((part, state));
        self.0.draw(t, part, r, state, colors)
    }
    fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        if matches!(part, Part::MenuPopup | Part::Common(Common::Card(_))) {
            let line = self.0.tuning().scale.stroke(1);
            return [r[0] + line, r[1], r[2] - line, r[3]];
        }
        self.0.content(part, r, state)
    }
    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        self.0.label(part, state, colors)
    }
    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        self.0.preferred(part)
    }
    fn metric(&self, metric: Metric) -> Option<i32> {
        if metric == Metric::FixedBorder { Some(2) } else { self.0.metric(metric) }
    }
    fn default_colors(&self) -> &[ColorRef] {
        &[]
    }
}

impl Style for SystemBox {
    fn tuning(&self) -> &Tuning {
        self.0.tuning()
    }
    fn tuning_mut(&mut self) -> &mut Tuning {
        self.0.tuning_mut()
    }
    fn own_corner(&self, corner: Corner) -> i32 {
        self.0.own_corner(corner)
    }
    fn draws(&self, part: Common) -> bool {
        self.0.draws(part)
    }
    fn name(&self) -> &'static str {
        "system box"
    }
    fn own_text(&self, role: TextRole) -> TextStyle {
        self.0.own_text(role)
    }
    fn own_size(&self, size: Size) -> Option<i32> {
        self.0.own_size(size)
    }
    fn own_color(&self, role: ColorRole) -> Rgb {
        self.0.own_color(role)
    }
    fn caption(&self) -> CaptionShape {
        CaptionShape { system_box: true, order: &[CaptionButton::Minimize, CaptionButton::Maximize], ..CaptionShape::BASE }
    }
}

#[test]
fn the_highlighted_row_of_a_popup_is_where_the_keyboard_goes() {
    for passive in [false, true] {
        let drawn = Rc::<RefCell<Vec<(Part, State)>>>::default();
        let theme = SystemBox(Plain::default(), drawn.clone());
        let mut ui = ui(Box::new(theme), Box::new(Plain::default()), (200, 220), column());
        let id = ui.add(ui.root(), Owner { passive, got: Vec::new() });
        ui.layout();
        ui.focus_on(Some(id));
        press(&mut ui, Key::Down);
        let at = item(&mut ui, "Charlie");
        ui.pointer_move(at.0, at.1);
        for active in [true, false] {
            ui.activate(active);
            drawn.borrow_mut().clear();
            let _ = shot_ui(&mut ui, (200, 220));
            let of = |state| drawn.borrow().iter().filter(|d| d.0 == Part::MenuItem && d.1.has(state)).map(|d| d.1).collect::<Vec<State>>();
            let (hot, chosen) = (of(State::HOT), of(State::CHECKED));
            assert_eq!([hot.len(), chosen.len()], [1, 1]);
            assert_eq!(hot[0].has(State::EMPHASIZED), active, "passive {passive}");
            // the current value is another option
            assert!(!hot[0].has(State::CHECKED) && !chosen[0].has(State::HOT));
        }
    }
}

#[test]
fn a_framed_dialog_has_the_border_and_the_buttons_of_the_frame() {
    let shown = || {
        let mut ui = ui(Box::new(Plain::default()), Box::new(SystemBox::default()), (440, 240), Spacer(0));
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

const SHAPES: [DialogShape; 6] = [DialogShape::Windows, DialogShape::WindowsClassic, DialogShape::Macos, DialogShape::Gnome, DialogShape::Kde, DialogShape::Ios];

#[test]
fn a_dialog_is_as_wide_as_the_app_asks_and_the_window_lets() {
    for shape in SHAPES {
        for scale in [Scale::ONE, Scale::ratio(3, 2)] {
            for (asked, room) in [(520, 1000), (520, 400), (200, 1000)] {
                let mut ui = tree(Spacer(0), (room, 600));
                ui.set_scale(scale);
                let nodes = Dialog::new("Font", "").shape(shape).width(asked).button(1, "OK", ButtonRole::Affirmative).button(2, "Cancel", ButtonRole::Cancel).show(&mut ui);
                let field = ui.add(nodes.body, Flex::column().height(30));
                ui.layout();
                let (d, f) = (ui.rect(nodes.dialog), ui.rect(field));
                let wide = d[2] - d[0];
                assert_eq!(wide, ui.env.px(asked).min(room - 2 * ui.env.px(8)), "{shape:?} at {scale:?}: {asked} in {room}");
                assert!(d[0] < f[0] && f[2] < d[2] && f[2] - f[0] > wide * 3 / 4, "{shape:?}: {f:?} in {d:?}");
            }
        }
    }
}

/// Tabs, a page that scrolls and a line below it, in the body or in a column inside it.
fn tall(shape: DialogShape, height: i32, title: &str, text: &str, inside: bool) -> (Ui, DialogNodes, [NodeId; 4]) {
    let mut ui = tree(Spacer(0), (600, height));
    let nodes = Dialog::new(title, text).shape(shape).button(1, "OK", ButtonRole::Affirmative).button(2, "Cancel", ButtonRole::Cancel).show(&mut ui);
    let body = if inside { ui.add(nodes.body, Flex::column().gap(4)) } else { nodes.body };
    let tabs = ui.add(body, Flex::row().height(24));
    let view = ui.add(body, Scroll::new());
    ui.set_grow(view, 1);
    let page = ui.add(view, Flex::column().height(300));
    let line = ui.add(body, Flex::row().height(16));
    ui.layout();
    (ui, nodes, [tabs, view, page, line])
}

#[test]
fn a_dialog_higher_than_the_window_scrolls_what_is_in_it() {
    for shape in SHAPES {
        for (title, text) in [("Font", ""), ("Font", "For what is chosen in the document"), ("", "")] {
            for inside in [false, true] {
                let at = format!("{shape:?}, {title:?}, {text:?}, {inside}");
                let (ui, nodes, [tabs, view, page, line]) = tall(shape, 900, title, text, inside);
                let full = ui.rect(nodes.dialog);
                // with room for all of it, nothing grows
                assert_eq!(ui.rect(view)[3] - ui.rect(view)[1], 300, "{at}");
                let above = ui.rect(tabs)[1] - full[1];
                let below = full[3] - ui.rect(line)[3];
                assert!(ui.rect(nodes.buttons[0])[1] > ui.rect(line)[3], "{at}");

                let (ui, nodes, [tabs, view, page_there, line]) = tall(shape, 280, title, text, inside);
                assert_eq!(page, page_there);
                let d = ui.rect(nodes.dialog);
                assert_eq!((d[1], d[3]), (0, 280), "{at}");
                assert_eq!((ui.rect(tabs)[1] - d[1], d[3] - ui.rect(line)[3]), (above, below), "{at}: the ends stay as they were");
                let (t, v, l) = (ui.rect(tabs), ui.rect(view), ui.rect(line));
                assert!(t[3] <= v[1] && v[1] < v[3] && v[3] <= l[1], "{at}: {t:?} {v:?} {l:?}");
                assert_eq!((t[3] - t[1], l[3] - l[1]), (24, 16), "{at}");
                assert_eq!(ui.rect(page_there)[3] - ui.rect(page_there)[1], 300, "{at}: the page keeps its height");
            }
        }
    }
}

#[test]
fn the_content_of_a_dialog_is_away_from_the_line_above_the_buttons() {
    for shape in [DialogShape::Windows, DialogShape::Ios] {
        for text in ["", "Save the changes?"] {
            let look = Recorder::default();
            let (mut ui, nodes) = {
                let mut ui = ui(Box::new(look.clone()), Box::new(Plain::default()), (600, 400), Spacer(0));
                let nodes = Dialog::new("Save", text).shape(shape).button(1, "OK", ButtonRole::Affirmative).show(&mut ui);
                (ui, nodes)
            };
            let field = ui.add(nodes.body, Flex::column().height(30));
            _ = shot_ui(&mut ui, (600, 400));
            let line = look.painted(|c| c == Common::Divider)[0].0;
            assert_eq!(line[1] - ui.rect(field)[3], ui.env.size(Size::DialogPad), "{shape:?}, {text:?}");
        }
    }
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

/// Total size of what must be painted again.
fn damage(ui: &mut Ui) -> i32 {
    ui.take_damage().iter().map(|r| (r[2] - r[0]) * (r[3] - r[1])).sum()
}

/// The plain theme, telling where the border of its popups ends.
fn bordered(scale: Scale, tokens: &[(&str, i32)]) -> Ui {
    let mut ui = ui(Box::new(SystemBox::default()), Box::new(Plain::default()), (900, 900), Page);
    ui.set_scale(scale);
    for (name, v) in tokens {
        assert!(ui.set_token(name, Some(Value::Px(*v))), "{name}");
    }
    ui
}

fn open_both(ui: &mut Ui) -> [NodeId; 2] {
    let px = |v| ui.env.px(v);
    let (menu, list) = (MenuPopup::layer_at(px(10), px(10)), Layer { takes_focus: false, ..MenuPopup::layer_at(px(10), px(160)) });
    let menu = ui.open_layer(Box::new(MenuPopup::new(entries()).active_first()), menu, None);
    let list = ui.open_layer(Box::new(PopupList::new(["Alpha", "Beta", "Gamma"]).selected(Some(0))), list, None);
    ui.layout();
    [menu, list]
}

const ACCENT: Rgb = 0x3060C0;

#[test]
fn the_highlight_goes_from_border_to_border_and_the_labels_stay() {
    for scale in SCALES {
        let shots = [None, Some(0)].map(|side| {
            let tokens: Vec<_> = side.map(|v| ("uui.size.menu-pad-x", v)).into_iter().collect();
            let mut ui = bordered(scale, &tokens);
            let popups = open_both(&mut ui);
            let line = ui.env.stroke(1);
            let rects = popups.map(|id| (ui.rect(id), ui.access().into_iter().find(|n| n.id == id && n.item == Some(0)).unwrap().rect));
            (shot_ui(&mut ui, (900, 900)), rects, line, ui.env.size(Size::MenuPad))
        });
        let [(inset, before, _, pad), (wide, after, line, _)] = &shots;
        for ((r, old), (r2, row)) in before.iter().zip(after) {
            assert_eq!(r, r2, "{scale:?}: the popup keeps its size");
            assert_eq!([old[0], old[2]], [r[0] + pad, r[2] - pad]);
            assert_eq!([row[0], row[2]], [r[0], r[2]]);
            let y = row[1] + 1;
            let lit = |s: &Shot| (r[0]..r[2]).filter(|x| s.at(*x, y) == ACCENT).collect::<Vec<_>>();
            assert_eq!(lit(wide), (r[0] + line..r[2] - line).collect::<Vec<_>>(), "{scale:?}");
            assert_eq!(lit(inset), (r[0] + pad..r[2] - pad).collect::<Vec<_>>(), "{scale:?}");
            // the letters are white over the highlight, at the same places
            let ink = |s: &Shot| {
                let points = (row[1]..row[3]).flat_map(|y| (r[0] + pad..r[2] - pad).map(move |x| (x, y)));
                points.filter(|(x, y)| s.at(*x, *y) == 0xFFFFFF).collect::<Vec<_>>()
            };
            assert!(!ink(wide).is_empty());
            assert_eq!(ink(wide), ink(inset), "{scale:?}");
        }
    }
}

#[test]
fn a_highlight_stays_inside_the_round_corners() {
    for scale in SCALES {
        let tokens = [("uui.size.menu-pad-x", 0), ("uui.size.menu-pad", 2), ("uui.corner.menu", 12), ("uui.corner.button", 12)];
        let mut ui = bordered(scale, &tokens);
        let [menu, list] = open_both(&mut ui);
        let with = shot_ui(&mut ui, (900, 900));
        let window = ui.env.style.color(ColorRole::Window);
        for id in [menu, list] {
            let r = ui.rect(id);
            let corner = |x, y| with.at(x, y);
            assert_eq!(corner(r[0] + 1, r[1] + 1), window, "{scale:?}");
            // on the second line of the first row, outside of the curve
            let y = r[1] + ui.env.px(2) + 1;
            assert_eq!([corner(r[0], y), corner(r[2] - 1, y)], [window; 2], "{scale:?}");
            assert_eq!(corner((r[0] + r[2]) / 2, y), ACCENT);
        }
        assert_partial_repaint(&mut ui, (900, 900));
    }
}

#[test]
fn hovering_paints_only_the_two_items_again() {
    for scale in SCALES {
        let mut ui = bordered(scale, &[]);
        for (id, names) in open_both(&mut ui).into_iter().zip([["New", "Open", "Wrap lines"], ["Alpha", "Beta", "Gamma"]]) {
            let row = ui.access().into_iter().find(|n| n.access.name == names[0]).unwrap().rect;
            let most = 3 * (row[2] - row[0]) * (row[3] - row[1]);
            for (i, name) in names.into_iter().enumerate() {
                let at = item(&mut ui, name);
                ui.pointer_move(at.0, at.1);
                let first = damage(&mut ui);
                assert!(i == 0 || (first > 0 && first < most), "{name}: {first} of {most}");
                ui.pointer_move(at.0 + 1, at.1);
                assert_eq!(damage(&mut ui), 0, "the same item");
            }
            // by the keyboard too
            if ui.focus() == Some(id) {
                press(&mut ui, Key::Up);
                damage(&mut ui);
                press(&mut ui, Key::Up);
                let d = damage(&mut ui);
                assert!(d > 0 && d < most, "{d} of {most}");
            }
        }
    }
}

#[test]
fn all_that_changes_in_a_popup_is_painted_again() {
    let size = (420, 300);
    for scale in [Scale::ONE, Scale::ratio(5, 4)] {
        for tokens in [&[][..], &[("uui.size.menu-pad-x", 0)]] {
            let mut ui = bordered(scale, tokens);
            ui.resize(size.0, size.1);
            let list = Layer { takes_focus: false, ..MenuPopup::layer_at(280, 10) };
            let names: Vec<String> = (0..12).map(|i| format!("Option {i}")).collect();
            ui.open_layer(Box::new(PopupList::new(names.iter().map(String::as_str)).selected(Some(9))), list, None);
            ui.open_layer(Box::new(MenuPopup::new(entries())), MenuPopup::layer_at(10, 10), None);
            let mut before = shot_ui(&mut ui, size);
            let mut seed = 7u32;
            for step in 0..400 {
                seed = seed.wrapping_mul(1_103_515_245).wrapping_add(12_345);
                let (x, y) = ((seed >> 8) as i32 % size.0, (seed >> 17) as i32 % size.1);
                match step % 8 {
                    6 => _ = press(&mut ui, [Key::Down, Key::Up, Key::End, Key::Right, Key::Left][(seed >> 5) as usize % 5]),
                    7 => _ = ui.wheel(x, y, 25),
                    _ => ui.pointer_move(x, y),
                }
                let damage = ui.take_damage();
                let after = shot_ui(&mut ui, size);
                for (i, (a, b)) in before.pixels.iter().zip(&after.pixels).enumerate() {
                    let (x, y) = (i as i32 % size.0, i as i32 / size.0);
                    assert!(a == b || damage.iter().any(|r| shape::contains(*r, x, y)), "step {step}: {x},{y} changed out of {damage:?}");
                }
                before = after;
            }
        }
    }
}

/// The row under the pointer of a menu and of a list that scroll is lit up to
/// the edge, under the bar, or up to its margin before the bar when it has one;
/// what it says ends before the bar.
#[test]
fn a_highlight_goes_on_under_the_scroll_bar() {
    let name = "A very long name of an entry that cannot be shown whole";
    for scale in SCALES {
        for tokens in [&[][..], &[("uui.size.menu-pad-x", 0)]] {
            let kinds: [Box<dyn Widget>; 2] = [
                Box::new(MenuPopup::new((0..12).map(|i| MenuEntry::new(i, name)).collect())),
                Box::new(PopupList::new([name; 12])),
            ];
            for popup in kinds {
                let mut ui = bordered(scale, tokens);
                let px = |v| ui.env.px(v);
                let size = (px(200), px(150));
                ui.resize(size.0, size.1);
                let id = ui.open_layer(popup, MenuPopup::layer_at(0, 0), None);
                ui.layout();
                let (r, bar) = (ui.rect(id), ui.env.size(Size::ScrollBar));
                let row = ui.access().into_iter().find(|n| n.id == id && n.item == Some(1)).unwrap().rect;
                let edge = ui.env.size(Size::MenuPadX);
                assert_eq!([row[0], row[2]], [r[0] + edge, r[2] - edge], "{scale:?}");
                let _ = shot_ui(&mut ui, size);
                // over the bar no entry is pointed at: the bar alone may change
                ui.take_damage();
                ui.pointer_move(r[2] - bar / 2, row[1] + 2);
                let changed = ui.take_damage();
                assert!(changed.iter().all(|d| d[0] >= r[2] - bar - scale.px(2)), "{scale:?}: {changed:?} of {r:?}");
                let rest = shot_ui(&mut ui, size);
                ui.pointer_move(r[0] + 20, row[1] + 2);
                let hot = shot_ui(&mut ui, size);
                let lit: Vec<i32> = (r[0]..r[2] - bar).filter(|x| rest.at(*x, row[1] + 1) != hot.at(*x, row[1] + 1)).collect();
                assert_eq!(lit.last(), Some(&(r[2] - bar - 1 - edge)), "{scale:?}: no gap but the margin before the bar");
                let ink = (row[1]..row[3]).flat_map(|y| (r[0] + edge..r[2] - bar - edge).map(move |x| (x, y))).filter(|(x, y)| [0x202020, 0xFFFFFF].contains(&hot.at(*x, *y)));
                let end = ink.map(|p| p.0).max().unwrap();
                assert!(end < r[2] - bar - ui.env.size(Size::MenuPad) - ui.env.size(Size::Gap) + 1, "{scale:?}: {end} of {r:?}");
            }
        }
    }
}

#[test]
fn a_menu_that_scrolls_is_as_wide_as_its_labels_and_the_bar() {
    let width = |height| {
        let mut ui = tree(Spacer(0), (400, height));
        let id = ui.open_layer(Box::new(MenuPopup::new((0..8).map(|i| MenuEntry::new(i, "A rather long entry")).collect())), MenuPopup::layer_at(0, 0), None);
        ui.layout();
        (ui.rect(id)[2] - ui.rect(id)[0], ui.env.size(Size::ScrollBar))
    };
    assert_eq!(width(100).0, width(400).0 + width(400).1);
}

#[test]
fn the_action_of_a_snackbar_has_its_own_colour() {
    let mut ui = tree(Page, (400, 200));
    ui.set_token("uui.color.inverse-link", Some(Value::Color(0x12_34_56)));
    Snackbar::new("Message archived").action(7, "Undo").show(&mut ui);
    let action = ui.access().into_iter().find(|n| n.access.name == "Undo").unwrap().rect;
    let shot = shot_ui(&mut ui, (400, 200));
    let inside = (0..400).flat_map(|x| (0..200).map(move |y| (x, y))).filter(|(x, y)| shot.at(*x, *y) == 0x12_34_56).collect::<Vec<_>>();
    assert!(!inside.is_empty() && inside.iter().all(|(x, y)| shape::contains(action, *x, *y)));
}

fn alert(size: (i32, i32), look: &Recorder, buttons: &[(u32, &str, ButtonRole)]) -> (Ui, DialogNodes) {
    let mut ui = ui(Box::new(look.clone()), Box::new(Plain::default()), size, Spacer(0));
    let dialog = Dialog::new("Delete it?", "It is not coming back.").shape(DialogShape::Ios).icon(Icon::File);
    let nodes = buttons.iter().fold(dialog, |d, (n, label, role)| d.button(*n, label, *role)).show(&mut ui);
    ui.layout();
    look.log.borrow_mut().clear();
    let _ = shot_ui(&mut ui, size);
    (ui, nodes)
}

fn seen_order(ui: &mut Ui) -> Vec<String> {
    ui.access().iter().filter(|n| n.access.role == Role::Button).map(|n| n.access.name.clone()).collect()
}

/// An iOS alert is 270 wide, and its actions go from edge to edge, at least 45
/// high, with a line above and between them: two side by side, more below each
/// other. The strip of the actions is told to the theme.
#[test]
fn an_ios_alert_has_its_actions_from_edge_to_edge() {
    let two: &[_] = &[(1, "OK", ButtonRole::Affirmative), (2, "Cancel", ButtonRole::Cancel)];
    let three: &[_] = &[(2, "Cancel", ButtonRole::Cancel), (3, "Delete", ButtonRole::Destructive), (1, "Archive", ButtonRole::Other)];
    let long: &[_] = &[(1, "Remove from every folder", ButtonRole::Affirmative), (2, "Cancel", ButtonRole::Cancel)];
    let cases = [(two, false, &["Cancel", "OK"][..]), (three, true, &["Delete", "Archive", "Cancel"]), (long, true, &["Remove from every folder", "Cancel"])];
    for (buttons, stacked, order) in cases {
        let look = Recorder::default();
        let (mut ui, nodes) = alert((440, 400), &look, buttons);
        let d = ui.rect(nodes.dialog);
        assert_eq!(d[2] - d[0], 270);
        assert_eq!(seen_order(&mut ui), order);
        let rects: Vec<Rect> = nodes.buttons.iter().map(|b| ui.rect(*b)).collect();
        assert!(rects.iter().all(|r| r[3] - r[1] >= 45), "{rects:?}");
        assert_eq!((rects[0][0], rects[rects.len() - 1][2], rects[rects.len() - 1][3]), (d[0], d[2], d[3]));
        for pair in rects.windows(2) {
            // only a line apart
            if stacked {
                assert_eq!((pair[0][0], pair[0][2], pair[1][1] - pair[0][3]), (d[0], d[2], 1));
            } else {
                assert_eq!((pair[0][1], pair[1][0] - pair[0][2]), (pair[1][1], 1));
            }
        }
        // a line above each row, and one between two side by side
        let lines: Vec<Rect> = look.painted(|c| c == Common::Divider).iter().map(|l| l.0).collect();
        assert_eq!(lines.len(), rects.len());
        assert_eq!(lines[0], [d[0], rects[0][1] - 1, d[2], rects[0][1]]);
        // the strip begins at the first line
        let Some((Part::Common(Common::Dialog { foot }), ..)) = look.log.borrow().iter().find(|(p, ..)| matches!(p, Part::Common(Common::Dialog { .. }))).copied() else {
            panic!("no dialog");
        };
        assert_eq!(foot, d[3] - lines[0][1]);
        // text buttons, and no icon beside the text
        assert_eq!(look.painted(|c| c == Common::Button(ButtonKind::Text)).len(), rects.len());
        // Tab goes in the order shown
        ui.focus_on(Some(nodes.buttons[0]));
        for next in nodes.buttons.iter().skip(1).chain([&nodes.buttons[0]]) {
            press(&mut ui, Key::Tab);
            assert_eq!(ui.focus(), Some(*next));
        }
        press(&mut ui, Key::Escape);
        assert_eq!(actions(&mut ui), [Action::Command(2)]);
    }
}

/// The strip of the other shapes grows with buttons one below the other.
#[test]
fn a_dialog_tells_where_its_strip_begins() {
    let foot = |width: i32, shape| {
        let look = Recorder::default();
        let mut ui = ui(Box::new(look.clone()), Box::new(Plain::default()), (width, 500), Spacer(0));
        let nodes = dialog(shape, ButtonRole::Affirmative).show(&mut ui);
        let _ = shot_ui(&mut ui, (width, 500));
        let (d, first) = (ui.rect(nodes.dialog), ui.rect(nodes.buttons[0]));
        let log = look.log.borrow();
        let foot = log.iter().find_map(|(p, ..)| if let Part::Common(Common::Dialog { foot }) = p { Some(*foot) } else { None }).unwrap();
        // the same space above the first button as below the last one
        let last = ui.rect(nodes.buttons[1]);
        assert_eq!(first[1] - (d[3] - foot), d[3] - last[3]);
        foot
    };
    for shape in [DialogShape::Windows, DialogShape::Macos, DialogShape::Gnome] {
        assert!(foot(150, shape) > foot(440, shape), "{shape:?}");
    }
}

/// The check of a list that drops has the colour the theme gives a check mark.
#[test]
fn the_check_of_a_list_has_the_colour_of_a_menu_check() {
    let green = |style: Box<dyn Style>| {
        let mut ui = ui(style, Box::new(Plain::default()), (200, 150), Spacer(0));
        ui.open_layer(Box::new(PopupList::new(["Alpha", "Beta"]).selected(Some(1))), MenuPopup::layer_at(0, 0), None);
        shot_ui(&mut ui, (200, 150)).pixels.iter().any(|c| (c >> 8 & 255) > (c >> 16 & 255) + 40 && (c >> 8 & 255) > (c & 255) + 40)
    };
    assert!(green(Box::<Recorder>::default()));
    assert!(!green(Box::<Plain>::default()));
}

#[test]
fn a_snackbar_with_an_action_stays_unless_the_app_gives_a_time() {
    for (bar, wake) in [
        (Snackbar::new("Done"), Some(5000)),
        (Snackbar::new("Done").timeout(None), None),
        (Snackbar::new("Done").action(7, "Undo"), None),
        (Snackbar::new("Done").action(7, "Undo").timeout(Some(9000)), Some(9000)),
        (Snackbar::new("Done").timeout(Some(9000)).action(7, "Undo"), Some(9000)),
    ] {
        let mut ui = tree(Spacer(0), (400, 200));
        bar.show(&mut ui);
        assert_eq!(ui.next_wake(), wake);
    }
}

#[test]
fn the_keyboard_reaches_a_snackbar_and_holds_it() {
    let start = |bar: Snackbar| {
        let mut ui = tree(column(), (400, 200));
        let button = ui.add(ui.root(), DialogButton::new(0, "Delete", ButtonRole::Other));
        ui.layout();
        ui.focus_on(Some(button));
        let id = bar.show(&mut ui);
        assert_eq!(ui.focus(), Some(button), "it does not take the focus");
        press(&mut ui, Key::Tab);
        assert_eq!(ui.focus(), Some(id));
        (ui, button)
    };
    let current = |ui: &mut Ui| ui.access().into_iter().find(|n| n.focused && n.item.is_some()).unwrap().access.name;
    let bar = || Snackbar::new("Message deleted").action(7, "Undo").timeout(Some(5000));
    let (mut ui, button) = start(bar());
    ui.tick(60_000);
    assert_eq!((ui.layer_count(), current(&mut ui)), (1, "Undo".into()));
    // the time starts again when the focus leaves
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(button));
    ui.tick(64_999);
    assert_eq!(ui.layer_count(), 1);
    ui.tick(65_000);
    assert_eq!((ui.layer_count(), actions(&mut ui), ui.focus()), (0, vec![Action::Dismiss], Some(button)));

    for (keys, want) in [
        (&[Key::Enter][..], Action::Command(7)),
        (&[Key::Space], Action::Command(7)),
        (&[Key::Right, Key::Enter], Action::Dismiss),
        (&[Key::Right, Key::Left, Key::Enter], Action::Command(7)),
        (&[Key::Escape], Action::Dismiss),
    ] {
        let (mut ui, button) = start(bar());
        keys.iter().for_each(|k| _ = press(&mut ui, *k));
        assert_eq!((actions(&mut ui), ui.layer_count(), ui.focus()), (vec![want], 0, Some(button)), "{keys:?}");
    }
    let (mut ui, _) = start(Snackbar::new("Saved"));
    assert_eq!(current(&mut ui), "Close");
    press(&mut ui, Key::Left);
    assert_eq!(current(&mut ui), "Close");
    assert_partial_repaint(&mut ui, (400, 200));
}

#[test]
fn the_focus_shows_in_a_snackbar() {
    let mut ui = tree(Page, (400, 200));
    Snackbar::new("Message deleted").action(7, "Undo").show(&mut ui);
    let rect = |ui: &mut Ui, name: &str| ui.access().into_iter().find(|n| n.access.name == name).unwrap().rect;
    let (undo, close) = (rect(&mut ui, "Undo"), rect(&mut ui, "Close"));
    let mut last = shot_ui(&mut ui, (400, 200));
    for (key, lit) in [(Key::Tab, vec![undo]), (Key::Right, vec![undo, close])] {
        press(&mut ui, key);
        let now = shot_ui(&mut ui, (400, 200));
        let changed: Vec<_> = (0..400).flat_map(|x| (0..200).map(move |y| (x, y))).filter(|(x, y)| now.at(*x, *y) != last.at(*x, *y)).collect();
        assert!(lit.iter().all(|r| changed.iter().any(|(x, y)| shape::contains(*r, *x, *y))));
        assert!(changed.iter().all(|(x, y)| lit.iter().any(|r| shape::contains(*r, *x, *y))));
        last = now;
    }
}

#[test]
fn escape_closes_a_dialog_without_buttons() {
    let mut ui = tree(column(), (440, 240));
    let button = ui.add(ui.root(), DialogButton::new(5, "About", ButtonRole::Other));
    ui.layout();
    ui.focus_on(Some(button));
    let nodes = Dialog::new("About", "Version 1.0").show(&mut ui);
    assert!(ui.access().iter().any(|n| n.id == nodes.dialog && n.item.is_none() && n.focused));
    press(&mut ui, Key::Enter);
    assert_eq!((ui.layer_count(), actions(&mut ui)), (1, vec![]));
    press(&mut ui, Key::Escape);
    assert_eq!((ui.layer_count(), actions(&mut ui), ui.focus()), (0, vec![Action::Dismiss], Some(button)));
}

/// "Only one snackbar may be displayed at a time" (the page of Material); one that is newer takes the place.
#[test]
fn a_snackbar_takes_the_place_of_the_one_that_is_open() {
    let mut ui = tree(Page, (400, 200));
    let first = Snackbar::new("Message deleted").action(7, "Undo").show(&mut ui);
    let second = Snackbar::new("2 messages deleted").action(7, "Undo").show(&mut ui);
    let told: Vec<_> = core::iter::from_fn(|| ui.poll()).map(|e| (e.source, e.action)).collect();
    assert_eq!((told, ui.layer_count(), ui.layer_with::<Snackbar>()), (vec![(first, Action::Dismiss)], 1, Some(second)));
    let alerts: Vec<_> = ui.access().into_iter().filter(|n| n.access.role == Role::Alert).map(|n| n.access.name).collect();
    assert_eq!(alerts, ["2 messages deleted"]);
}

/// Material, where the actions of a floating button and the corners of a split one are drawn.
fn material(root: impl Widget, size: (i32, i32)) -> Ui {
    let style = || Box::new(uui_theme_material::Material::new(uui_theme_material::Seed::Purple, false));
    ui(style(), style(), size, root)
}

fn few() -> Vec<MenuEntry> {
    vec![MenuEntry::new(1, "Later"), MenuEntry::new(2, "To myself"), MenuEntry::new(3, "Draft")]
}

fn tap(ui: &mut Ui, x: i32, y: i32) {
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
}

#[test]
fn a_split_button_is_two_buttons() {
    for own in [false, true] {
        let mut ui = if own { material(column(), (420, 300)) } else { tree(column(), (420, 300)) };
        let id = ui.add(ui.root(), SplitButton::new("Send", "More ways", few()));
        ui.layout();
        let r = ui.rect(id);
        tap(&mut ui, r[0] + 10, r[1] + 10);
        assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Click], 0));
        tap(&mut ui, r[2] - 8, r[1] + 10);
        assert_eq!((actions(&mut ui), ui.layer_count(), ui.get::<SplitButton>(id).unwrap().is_open()), (vec![], 1, true));
        press(&mut ui, Key::Down);
        press(&mut ui, Key::Enter);
        assert_eq!((actions(&mut ui), ui.layer_count(), ui.get::<SplitButton>(id).unwrap().is_open()), (vec![Action::Command(1)], 0, false));
        // a second press on the mark closes it
        tap(&mut ui, r[2] - 8, r[1] + 10);
        tap(&mut ui, r[2] - 8, r[1] + 10);
        assert_eq!(ui.layer_count(), 0);
        // the keyboard: the arrows go from one to the other, and Down opens from both
        ui.focus_on(Some(id));
        press(&mut ui, Key::Left);
        press(&mut ui, Key::Enter);
        assert_eq!(actions(&mut ui), [Action::Click]);
        press(&mut ui, Key::Right);
        press(&mut ui, Key::Space);
        assert_eq!((actions(&mut ui), ui.layer_count()), (vec![], 1));
        press(&mut ui, Key::Escape);
        press(&mut ui, Key::Left);
        press(&mut ui, Key::Down);
        assert_eq!(ui.layer_count(), 1);
    }
}

#[test]
fn a_floating_button_opens_its_actions() {
    // over it where the theme draws them and there is room, and in a menu otherwise
    for (own, high) in [(false, 400), (true, 400), (true, 100)] {
        let size = (420, high);
        let root = Flex::column().align(Align::End).justify(Justify::End).pad(10);
        let mut ui = if own { material(root, size) } else { tree(root, size) };
        let id = ui.add(ui.root(), FabMenu::new(Icon::Plus, "Make", few()));
        ui.layout();
        ui.focus_on(Some(id));
        press(&mut ui, Key::Enter);
        ui.layout();
        assert_eq!((ui.layer_count(), ui.get::<FabMenu>(id).unwrap().is_open()), (1, true));
        let (r, open) = (ui.rect(id), popup(&mut ui));
        let menu = ui.rect(open);
        if own && high == 400 {
            assert_eq!((menu[2], r[1] - menu[3], menu[3] - menu[1]), (r[2], 8, 3 * 56 + 2 * 4));
        }
        press(&mut ui, Key::Down);
        press(&mut ui, Key::Enter);
        assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(2)], 0));
        press(&mut ui, Key::Enter);
        press(&mut ui, Key::Escape);
        assert_eq!((ui.layer_count(), ui.get::<FabMenu>(id).unwrap().is_open(), ui.focus()), (0, false, Some(id)));
    }
}

/// A menu with a live entry that answers what `now` holds, and how many times it was asked.
fn live_screen(now: &Rc<RefCell<Option<Vec<MenuEntry>>>>) -> (Ui, NodeId, Rc<Cell<u32>>) {
    let asked = Rc::new(Cell::new(0));
    let live = {
        let (now, asked) = (now.clone(), asked.clone());
        Rc::new(move || {
            asked.set(asked.get() + 1);
            now.borrow().clone()
        })
    };
    let mut ui = tree(column(), (420, 300));
    let entries = vec![MenuEntry::new(1, "First"), MenuEntry::new(7, "Recent").live(live), MenuEntry::new(3, "Last")];
    let button = ui.add(ui.root(), MenuButton::new("File", entries));
    ui.layout();
    ui.focus_on(Some(button));
    (ui, button, asked)
}

#[test]
fn a_live_entry_is_asked_each_time_it_opens() {
    let now = Rc::new(RefCell::new(Some(vec![MenuEntry::new(70, "a.txt")])));
    let (mut ui, _, asked) = live_screen(&now);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    assert_eq!(asked.get(), 0, "a menu that is only shown asks nothing");
    let line = ui.access().into_iter().find(|n| n.access.name == "Recent").unwrap().access;
    assert_eq!((line.popup, line.expanded), (Some(uui_core::Popup::Menu), Some(false)));
    press(&mut ui, Key::Right);
    assert_eq!((asked.get(), ui.layer_count()), (1, 2));
    assert!(ui.access().iter().any(|n| n.access.name == "a.txt"));
    press(&mut ui, Key::Left);
    *now.borrow_mut() = Some(vec![MenuEntry::new(71, "b.txt").enabled(false), MenuEntry::new(72, "c.txt")]);
    press(&mut ui, Key::Right);
    assert_eq!((asked.get(), ui.layer_count()), (2, 2));
    assert!(!ui.access().iter().any(|n| n.access.name == "a.txt"));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(72)], 0));
    // the pointer over it opens it, once
    let at = item(&mut ui, "File");
    press_at(&mut ui, at);
    let at = item(&mut ui, "Recent");
    ui.pointer_move(at.0, at.1);
    ui.pointer_move(at.0 + 2, at.1);
    ui.layout();
    assert_eq!((asked.get(), ui.layer_count()), (3, 2));
    // with nothing to show there is nothing beside it
    *now.borrow_mut() = Some(Vec::new());
    let at = item(&mut ui, "First");
    ui.pointer_move(at.0, at.1);
    let at = item(&mut ui, "Recent");
    press_at(&mut ui, at);
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![], 1));
}

#[test]
fn a_live_entry_that_refuses_tells_its_command() {
    let now = Rc::new(RefCell::new(None));
    for by_key in [Key::Right, Key::Enter] {
        let (mut ui, button, _) = live_screen(&now);
        press(&mut ui, Key::Down);
        press(&mut ui, Key::Down);
        press(&mut ui, by_key);
        assert_eq!((actions(&mut ui), ui.layer_count(), ui.focus()), (vec![Action::Command(7)], 0, Some(button)));
    }
    // the pointer that only passes over it closes nothing
    let (mut ui, _, _) = live_screen(&now);
    press(&mut ui, Key::Down);
    let at = item(&mut ui, "Recent");
    ui.pointer_move(at.0, at.1);
    let at = item(&mut ui, "Last");
    ui.pointer_move(at.0, at.1);
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![], 1));
    let at = item(&mut ui, "Recent");
    press_at(&mut ui, at);
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(7)], 0));
    // and assistive technology
    let (mut ui, _, _) = live_screen(&now);
    press(&mut ui, Key::Down);
    let n = ui.access().into_iter().find(|n| n.access.name == "Recent").unwrap();
    assert!(ui.access_do(n.id, n.item, AccessAction::Expand));
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(7)], 0));
}

#[test]
fn a_disabled_live_entry_asks_nothing() {
    let entry = MenuEntry::new(7, "Recent").live(Rc::new(|| panic!("asked"))).enabled(false);
    assert!(!entry.is_command());
    let mut ui = tree(column(), (420, 300));
    let button = ui.add(ui.root(), MenuButton::new("File", vec![entry]));
    ui.layout();
    ui.focus_on(Some(button));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Right);
    let at = item(&mut ui, "Recent");
    press_at(&mut ui, at);
    assert_eq!((actions(&mut ui), ui.layer_count()), (vec![], 1));
}

#[test]
fn a_glyph_of_the_app_is_in_the_column_of_the_icon() {
    let shot = |entry: MenuEntry| {
        let mut ui = tree(column(), (420, 300));
        let button = ui.add(ui.root(), MenuButton::new("File", vec![entry]));
        ui.layout();
        ui.focus_on(Some(button));
        press(&mut ui, Key::Down);
        ui.pointer_move(400, 290);
        let r = ui.access().into_iter().find(|n| n.access.name == "Entry").unwrap().rect;
        (shot_ui(&mut ui, (420, 300)), r)
    };
    let ((with, r), (without, same)) = (shot(MenuEntry::new(1, "Entry").glyph('\u{E001}')), shot(MenuEntry::new(1, "Entry")));
    assert_eq!(r, same, "it takes no more room");
    let changed: Vec<(i32, i32)> = (0..300).flat_map(|y| (0..420).map(move |x| (x, y))).filter(|&(x, y)| with.at(x, y) != without.at(x, y)).collect();
    let (left, right) = (changed.iter().map(|p| p.0).min().unwrap(), changed.iter().map(|p| p.0).max().unwrap());
    let (top, bottom) = (changed.iter().map(|p| p.1).min().unwrap(), changed.iter().map(|p| p.1).max().unwrap());
    let lead = Env::new(Box::new(Plain::default()), Box::new(Plain::default()), Box::<uui_testkit::BlockText>::default()).size(Size::MenuLead);
    assert!(left >= r[0] && right < r[0] + lead + 8 && top >= r[1] && bottom < r[3], "{left} {right} {top} {bottom} in {r:?}");
}

#[test]
fn what_the_app_has_opens_beside_an_entry_and_the_menu_stays() {
    let screen = |entries: Vec<MenuEntry>| {
        let mut ui = tree(column(), (420, 300));
        let button = ui.add(ui.root(), MenuButton::new("File", entries));
        ui.layout();
        ui.focus_on(Some(button));
        (ui, button)
    };
    let entries = || {
        let more = vec![MenuEntry::new(20, "Inside")];
        vec![MenuEntry::new(1, "First"), MenuEntry::new(7, "Colours").live(Rc::new(|| None)).beside(), MenuEntry::new(3, "More").submenu(more)]
    };
    let beside = |ui: &Ui, button: NodeId| {
        let menu = ui.owned_layer(button).unwrap();
        ui.get::<MenuPopup>(menu).unwrap().beside(&ui.env, ui.rect(menu))
    };
    let expanded = |ui: &mut Ui| ui.access().into_iter().find(|n| n.access.name == "Colours").unwrap().access.expanded;
    // the pointer that comes to it is enough
    let (mut ui, button) = screen(entries());
    let at = item(&mut ui, "File");
    press_at(&mut ui, at);
    assert_eq!(beside(&ui, button), None);
    let at = item(&mut ui, "Colours");
    ui.pointer_move(at.0, at.1);
    ui.layout();
    let (i, r) = beside(&ui, button).unwrap();
    let menu = ui.rect(ui.owned_layer(button).unwrap());
    assert_eq!((i, r[0], r[2]), (1, menu[0], menu[2]));
    assert!(r[1] <= at.1 && at.1 < r[3]);
    assert_eq!((actions(&mut ui), ui.layer_count(), expanded(&mut ui)), (vec![], 1, Some(true)));
    // a press on it, or the pointer that goes away to what is beside, leaves it so
    press_at(&mut ui, at);
    ui.pointer_leave();
    assert_eq!((actions(&mut ui), beside(&ui, button).map(|b| b.0)), (vec![], Some(1)));
    // another entry takes its place, and gives it back
    let at = item(&mut ui, "More");
    ui.pointer_move(at.0, at.1);
    ui.layout();
    assert_eq!((beside(&ui, button), ui.layer_count()), (None, 2));
    let at = item(&mut ui, "Colours");
    ui.pointer_move(at.0, at.1);
    ui.layout();
    assert_eq!((beside(&ui, button).map(|b| b.0), ui.layer_count()), (Some(1), 1));
    // it closed by itself
    let menu = ui.owned_layer(button).unwrap();
    ui.send(menu, Event::Layer(Action::Dismiss));
    assert_eq!((beside(&ui, button), ui.layer_count(), expanded(&mut ui)), (None, 1, Some(false)));
    // and by the keyboard
    for key in [Key::Right, Key::Enter] {
        let (mut ui, button) = screen(entries());
        press(&mut ui, Key::Down);
        press(&mut ui, Key::Down);
        assert_eq!(beside(&ui, button), None, "the arrows only pass");
        press(&mut ui, key);
        assert_eq!((beside(&ui, button).map(|b| b.0), actions(&mut ui)), (Some(1), vec![]));
        press(&mut ui, Key::Up);
        press(&mut ui, Key::Enter);
        assert_eq!((actions(&mut ui), ui.layer_count()), (vec![Action::Command(1)], 0));
    }
}

/// A menu with a submenu, and what the app has beside another entry, with room for both at its side.
fn with_ways() -> (Ui, NodeId) {
    let lines = |from: u32| (from..from + 9).map(|i| MenuEntry::new(i, &format!("Line {i}"))).collect::<Vec<_>>();
    let mut entries = vec![MenuEntry::new(1, "Download").submenu(lines(20)), MenuEntry::new(2, "Colours").live(Rc::new(|| None)).beside()];
    entries.extend((3..10).map(|i| MenuEntry::new(i, &format!("Entry {i}"))));
    let mut ui = tree(column(), (700, 500));
    let button = ui.add(ui.root(), MenuButton::new("File", entries));
    ui.layout();
    let at = item(&mut ui, "File");
    press_at(&mut ui, at);
    ui.layout();
    let menu = ui.owned_layer(button).unwrap();
    (ui, menu)
}

/// The entry of `menu` that has something open beside it.
fn opened(ui: &Ui, menu: NodeId) -> Option<usize> {
    let m = ui.get::<MenuPopup>(menu).unwrap();
    m.beside(&ui.env, ui.rect(menu)).map(|b| b.0).or_else(|| ui.owned_layer(menu).and(Some(0)))
}

/// Takes the pointer from one place to another, a step each 15 ms.
fn glide(ui: &mut Ui, clock: &mut u32, from: (i32, i32), to: (i32, i32), steps: i32, mut each: impl FnMut(&Ui)) {
    for i in 1..=steps {
        *clock += 15;
        ui.tick(*clock);
        ui.pointer_move(from.0 + (to.0 - from.0) * i / steps, from.1 + (to.1 - from.1) * i / steps);
        ui.layout();
        each(ui);
    }
}

#[test]
fn the_pointer_crosses_other_entries_on_its_way_to_a_submenu() {
    for (name, index) in [("Download", 0), ("Colours", 1)] {
        let (mut ui, menu) = with_ways();
        let (mut clock, r) = (1000, ui.rect(menu));
        ui.tick(clock);
        let (_, y) = item(&mut ui, name);
        let from = (r[2] - 40, y);
        ui.pointer_move(from.0, from.1);
        ui.layout();
        assert_eq!(opened(&ui, menu), Some(index), "{name}");
        // to its lower lines, quickly or slowly
        for steps in [6, 60] {
            ui.pointer_move(from.0, from.1);
            glide(&mut ui, &mut clock, from, (r[2] + 60, y + 130), steps, |ui| assert_eq!(opened(ui, menu), Some(index), "{name}, {steps} steps"));
            ui.pointer_move(from.0, from.1);
            ui.layout();
            assert_eq!(opened(&ui, menu), Some(index));
        }
        // straight down is to another entry, at once
        let other = item(&mut ui, "Entry 5");
        ui.pointer_move(from.0, other.1);
        ui.layout();
        assert_eq!((opened(&ui, menu), ui.get::<MenuPopup>(menu).unwrap().active()), (None, Some(4)), "{name}");
        // and so is one where the pointer rests on the way
        ui.pointer_move(from.0, from.1);
        ui.layout();
        assert_eq!(opened(&ui, menu), Some(index), "{name}");
        let below = item(&mut ui, "Entry 3");
        glide(&mut ui, &mut clock, from, (r[2] - 20, below.1), 4, |_| {});
        assert_eq!(opened(&ui, menu), Some(index), "{name}");
        let wake = ui.next_wake().expect("it waits for the pointer");
        assert!(wake > clock && wake <= clock + 300);
        ui.tick(wake);
        ui.layout();
        assert_eq!((opened(&ui, menu), ui.get::<MenuPopup>(menu).unwrap().active()), (None, Some(2)), "{name}");
    }
}
