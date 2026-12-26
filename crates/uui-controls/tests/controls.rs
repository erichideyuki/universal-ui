// SPDX-License-Identifier: MPL-2.0

//! Behaviour of the controls, through the tree.

use uui_controls::{Avatar, Badge, Button, ButtonGroup, CheckBox, Divider, Fab, GroupButton, Icon, IconButton, Label, Progress, RadioGroup, Slider, Switch, ToolGroup};
use uui_core::{
    Action, ButtonKind, ButtonSize, Button as Pointer, Checked, ColorRole, Flex, IconButtonKind, IconButtonWidth, Key, Mods, NodeId, Role, Ui, UiEvent, Widget,
};
use uui_testkit::{Plain, assert_partial_repaint, check, click, press, shot, shot_ui};

fn ui() -> Ui {
    uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (400, 300), Flex::column().pad(8).gap(8).align(uui_core::Align::Start))
}

fn one(widget: impl Widget) -> (Ui, NodeId) {
    let mut ui = ui();
    let root = ui.root();
    let id = ui.add(root, widget);
    ui.layout();
    (ui, id)
}

fn events(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e: UiEvent| e.action).collect()
}

/// Presses and releases at a point.
fn tap(ui: &mut Ui, x: i32, y: i32) {
    ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
    ui.pointer_up(x, y);
}

#[test]
fn button_clicks_by_mouse_keyboard_and_assistive_technology() {
    let (mut ui, id) = one(Button::new("Save"));
    click(&mut ui, id);
    ui.focus_on(Some(id));
    assert!(press(&mut ui, Key::Enter));
    assert!(press(&mut ui, Key::Space));
    ui.activate_item(id, 0);
    assert_eq!(events(&mut ui), [Action::Click; 4]);
}

#[test]
fn a_press_released_outside_or_with_the_other_button_does_nothing() {
    let (mut ui, id) = one(Button::new("Save"));
    let r = ui.rect(id);
    ui.pointer_down(r[0] + 2, r[1] + 2, 1, Pointer::Main, Mods::default());
    ui.pointer_up(390, 290);
    ui.pointer_down(r[0] + 2, r[1] + 2, 1, Pointer::Secondary, Mods::default());
    ui.pointer_up(r[0] + 2, r[1] + 2);
    assert_eq!(events(&mut ui), []);
}

#[test]
fn a_disabled_control_is_dead_and_skipped_by_tab() {
    let (mut ui, id) = one(Button::new("Save"));
    let root = ui.root();
    let other = ui.add(root, CheckBox::new("Other"));
    ui.set_enabled(id, false);
    click(&mut ui, id);
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(other));
    ui.activate_item(id, 0);
    assert_eq!(events(&mut ui), []);
    assert!(ui.access().iter().any(|n| n.id == id && n.access.disabled));
}

#[test]
fn button_sizes_and_command() {
    let (mut ui, short) = one(Button::new("Ok").command(7));
    let root = ui.root();
    let long = ui.add(root, Button::new("A much longer label").icon(Icon::Save).kind(ButtonKind::Filled));
    ui.layout();
    let (a, b) = (ui.rect(short), ui.rect(long));
    // Plain: minimum 60, height 26
    assert_eq!((a[2] - a[0], a[3] - a[1]), (60, 26));
    assert!(b[2] - b[0] > 100);
    click(&mut ui, short);
    assert_eq!(events(&mut ui), [Action::Command(7)]);
}

#[test]
fn toggle_icon_button_reports_its_state() {
    let (mut ui, id) = one(IconButton::new(Icon::Star, "Star").toggle(false));
    click(&mut ui, id);
    assert_eq!(events(&mut ui), [Action::Toggle(true)]);
    assert!(ui.get::<IconButton>(id).unwrap().is_on());
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!((node.access.role, node.access.name.as_str(), node.access.checked), (Role::Button, "Star", Some(Checked::On)));

    let (mut ui, id) = one(IconButton::new(Icon::Star, "Star"));
    click(&mut ui, id);
    assert_eq!(events(&mut ui), [Action::Click]);
}

#[test]
fn toggle_button_reports_its_state() {
    let (mut ui, id) = one(Button::new("Follow").icon(Icon::Star).toggle(false));
    assert!(!ui.get::<Button>(id).unwrap().is_on());
    click(&mut ui, id);
    ui.focus_on(Some(id));
    press(&mut ui, Key::Space);
    assert_eq!(events(&mut ui), [Action::Toggle(true), Action::Toggle(false)]);
    let mut plain = Button::new("Save");
    plain.set_on(true);
    assert!(!plain.is_on(), "a plain button has no state");
    assert_eq!((plain.access().checked, Button::new("Follow").toggle(true).access().checked), (None, Some(Checked::On)));
    let (mut ui, id) = one(Button::new("Follow").toggle(false).command(7));
    click(&mut ui, id);
    assert_eq!(events(&mut ui), [Action::Toggle(true), Action::Command(7)]);
}

/// A theme without sizes grows its own button, in the proportions of Material's.
#[test]
fn a_theme_without_sizes_has_them_all() {
    let sizes = ButtonSize::ALL.map(|size| {
        let (ui, id) = one(Button::new("Save").size(size));
        let r = ui.rect(id);
        (r[2] - r[0], r[3] - r[1])
    });
    assert!(sizes.is_sorted_by(|a, b| a.0 <= b.0 && a.1 < b.1), "{sizes:?}");
    let own = |w: IconButton| {
        let (ui, id) = one(w);
        let r = ui.rect(id);
        (r[2] - r[0], r[3] - r[1])
    };
    let icon = || IconButton::new(Icon::Star, "Star");
    assert_eq!(own(icon()), own(icon().size(ButtonSize::Small)));
    let widths = [IconButtonWidth::Narrow, IconButtonWidth::Default, IconButtonWidth::Wide].map(|w| own(icon().width(w)));
    assert!(widths[0].0 < widths[1].0 && widths[1].0 < widths[2].0 && widths.iter().all(|w| w.1 == widths[0].1), "{widths:?}");
}

#[test]
fn fab_grows_when_extended() {
    let (ui, plain) = one(Fab::new(Icon::Plus, "Compose"));
    assert_eq!(ui.rect(plain)[2] - ui.rect(plain)[0], 48);
    let (mut ui, wide) = one(Fab::new(Icon::Plus, "Compose").extended());
    assert!(ui.rect(wide)[2] - ui.rect(wide)[0] > 48);
    click(&mut ui, wide);
    assert_eq!(events(&mut ui), [Action::Click]);
}

#[test]
fn check_box_toggles_with_space_and_leaves_enter_alone() {
    let (mut ui, id) = one(CheckBox::new("Remember").mixed());
    ui.focus_on(Some(id));
    assert!(!press(&mut ui, Key::Enter));
    press(&mut ui, Key::Space);
    assert_eq!(ui.get::<CheckBox>(id).unwrap().state(), Checked::On);
    click(&mut ui, id);
    assert_eq!(events(&mut ui), [Action::Toggle(true), Action::Toggle(false)]);
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!((node.access.role, node.access.checked, node.focused), (Role::CheckBox, Some(Checked::Off), true));
}

#[test]
fn radio_group_arrows_move_and_choose_with_wrap() {
    let (mut ui, id) = one(RadioGroup::new("Size", &["Small", "Medium", "Large"]));
    let root = ui.root();
    let after = ui.add(root, Button::new("Next"));
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(id));
    press(&mut ui, Key::Space);
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Right);
    assert_eq!(events(&mut ui), [Action::Select(0), Action::Select(2), Action::Select(0), Action::Select(1)]);
    // one stop in the Tab order
    press(&mut ui, Key::Tab);
    assert_eq!(ui.focus(), Some(after));
}

#[test]
fn radio_group_items_are_clickable_and_exposed() {
    let (mut ui, id) = one(RadioGroup::new("Size", &["Small", "Large"]).selected(0));
    let items: Vec<_> = ui.access().into_iter().filter(|n| n.id == id && n.item.is_some()).collect();
    assert_eq!(items.len(), 2);
    assert_eq!((items[1].access.role, items[1].access.checked), (Role::Radio, Some(Checked::Off)));
    let r = items[1].rect;
    tap(&mut ui, r[0] + 2, r[1] + 2);
    assert_eq!(events(&mut ui), [Action::Select(1)]);
    ui.activate_item(id, 0);
    assert_eq!(events(&mut ui), [Action::Select(0)]);
    // choosing the chosen one again says nothing
    ui.activate_item(id, 0);
    assert_eq!(events(&mut ui), []);
}

#[test]
fn switch_slides_unless_motion_is_off() {
    let (mut ui, id) = one(Switch::new("Wi-Fi"));
    ui.tick(1000);
    let _ = shot_ui(&mut ui, (400, 300));
    click(&mut ui, id);
    assert_eq!(events(&mut ui), [Action::Toggle(true)]);
    let start = shot_ui(&mut ui, (400, 300));
    ui.take_damage();
    // at the pace of the display and not of a timer
    assert!(ui.needs_paint() && ui.next_wake().is_none());
    ui.tick(1060);
    let middle = shot_ui(&mut ui, (400, 300));
    ui.tick(1200);
    ui.take_damage();
    let end = shot_ui(&mut ui, (400, 300));
    assert_ne!(start, middle);
    assert_ne!(middle, end);
    assert!(!ui.needs_paint() && ui.next_wake().is_none());

    let (mut ui, id) = one(Switch::new("Wi-Fi").on(true));
    ui.set_system_motion(false);
    ui.focus_on(Some(id));
    press(&mut ui, Key::Enter);
    ui.take_damage();
    assert!(!ui.needs_paint() && ui.next_wake().is_none());
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!((node.access.role, node.access.checked), (Role::Switch, Some(Checked::Off)));
}

#[test]
fn slider_follows_keys_and_pointer_on_its_steps() {
    let (mut ui, id) = one(Slider::new("Volume", 0, 100).step(5).value(50).width(212));
    ui.focus_on(Some(id));
    for key in [Key::Right, Key::Up, Key::Left, Key::PageUp, Key::End, Key::Right, Key::Home, Key::Down] {
        press(&mut ui, key);
    }
    let v = Action::Value;
    assert_eq!(events(&mut ui), [v(55), v(60), v(55), v(65), v(100), v(0)]);
    let r = ui.rect(id);
    let y = (r[1] + r[3]) / 2;
    // Plain: thumb 12, so the centre travels over 200 pixels
    ui.pointer_down(r[0] + 6 + 100, y, 1, Pointer::Main, Mods::default());
    ui.pointer_move(r[0] + 6 + 151, y + 80);
    ui.pointer_move(999, y);
    ui.pointer_up(999, y);
    ui.pointer_move(r[0], y);
    assert_eq!(events(&mut ui), [v(50), v(75), v(100)]);
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!((node.access.role, node.access.value.as_deref()), (Role::Slider, Some("100")));
    assert_eq!(node.access.range, Some((100, 0, 100)));
}

#[test]
fn slider_takes_the_extreme_ranges() {
    let (mut ui, id) = one(Slider::new("All", i32::MIN, i32::MAX));
    ui.focus_on(Some(id));
    press(&mut ui, Key::End);
    press(&mut ui, Key::PageDown);
    click(&mut ui, id);
    assert_eq!(events(&mut ui).len(), 3);
}

#[test]
fn progress_animates_only_when_busy() {
    let (mut ui, id) = one(Progress::bar("Copying").value(400));
    let _ = shot_ui(&mut ui, (400, 300));
    assert!(!ui.needs_paint());
    let node = ui.access().into_iter().find(|n| n.id == id).unwrap();
    assert_eq!(node.access.value.as_deref(), Some("40%"));
    ui.get_mut::<Progress>(id).unwrap().set_value(None);
    let _ = shot_ui(&mut ui, (400, 300));
    assert!(ui.needs_paint());
    ui.set_system_motion(false);
    // once more, for the still look
    assert!(!ui.take_damage().is_empty() && !ui.needs_paint());
}

#[test]
fn text_and_decorations() {
    let (mut ui, id) = one(Label::new("one two three four five six seven eight nine ten").wrap());
    let root = ui.root();
    let heading = ui.add(root, Label::new("Title").heading());
    let avatar = ui.add(root, Avatar::new("ada byron lovelace"));
    let dot = ui.add(root, Badge::dot("Unread"));
    ui.resize(120, 300);
    ui.layout();
    assert!(ui.rect(id)[3] - ui.rect(id)[1] >= 3 * 18);
    assert_eq!(ui.get::<Avatar>(avatar).unwrap().initials(), "AL");
    let access = ui.access();
    let role = |id| access.iter().find(|n| n.id == id).unwrap().access.role;
    assert_eq!((role(heading), role(dot), role(avatar)), (Role::Heading, Role::Status, Role::Image));
}

#[test]
fn reference_sheet() {
    const SIZE: (i32, i32) = (560, 470);
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(12).gap(10));
    let root = ui.root();
    let row = |ui: &mut Ui| {
        let root = ui.root();
        ui.add(root, Flex::row().gap(10))
    };

    ui.add(root, Label::new("Controls").heading());
    ui.add(root, Label::new("A wrapped label that needs more than one line because the column is not wide enough for it.").wrap().color(ColorRole::TextDim));
    let buttons = row(&mut ui);
    for (text, kind) in [("Filled", ButtonKind::Filled), ("Tonal", ButtonKind::Tonal), ("Outlined", ButtonKind::Outlined), ("Text", ButtonKind::Text)] {
        ui.add(buttons, Button::new(text).kind(kind));
    }
    ui.add(buttons, Button::new("Default").default_button());
    let off = ui.add(buttons, Button::new("Off"));
    ui.set_enabled(off, false);

    let icons = row(&mut ui);
    let group = ui.add(icons, ToolGroup::new("Format").gap(2));
    ui.add(group, IconButton::new(Icon::Cut, "Cut"));
    ui.add(group, IconButton::new(Icon::Copy, "Copy"));
    ui.add(group, IconButton::new(Icon::Star, "Star").toggle(true));
    ui.add(icons, IconButton::new(Icon::Gear, "Settings").kind(IconButtonKind::Filled));
    ui.add(icons, Fab::new(Icon::Plus, "Add"));
    ui.add(icons, Fab::new(Icon::Edit, "Compose").extended());
    ui.add(icons, Button::new("Print").icon(Icon::Print));
    ui.add(icons, Divider::vertical());
    ui.add(icons, Avatar::new("Ada Lovelace"));
    ui.add(icons, Badge::new("12"));
    ui.add(icons, Badge::dot("New"));

    ui.add(root, Divider::new());
    let boxes = row(&mut ui);
    ui.add(boxes, CheckBox::new("Off"));
    ui.add(boxes, CheckBox::new("On").checked(true));
    ui.add(boxes, CheckBox::new("Mixed").mixed());
    let off = ui.add(boxes, CheckBox::new("Disabled").checked(true));
    ui.set_enabled(off, false);
    ui.add(root, RadioGroup::new("Size", &["Small", "Medium", "Large"]).selected(1).horizontal());
    let switches = row(&mut ui);
    ui.add(switches, Switch::new("Off"));
    ui.add(switches, Switch::new("On").on(true));
    let off = ui.add(switches, Switch::new("Disabled"));
    ui.set_enabled(off, false);
    let focused = ui.add(root, Slider::new("Volume", 0, 100).value(30).width(240));
    ui.add(root, Progress::bar("Copying").value(650).length(240));
    let rings = row(&mut ui);
    ui.add(rings, Progress::ring("Loading").value(250));
    ui.add(rings, Progress::ring("Waiting").busy());
    ui.add(rings, Progress::bar("Waiting").busy());
    let radios = ui.add(root, RadioGroup::new("Mode", &["Automatic", "Manual"]).selected(0));

    ui.focus_on(Some(radios));
    press(&mut ui, Key::Down);
    ui.focus_on(Some(focused));
    press(&mut ui, Key::Right);
    // over the window colour of Plain: the tree itself paints no background
    let image = shot(SIZE.0, SIZE.1, 0x00F4_F4F4, |t| ui.paint(t));
    check(env!("CARGO_MANIFEST_DIR"), "controls", &image);
    assert_partial_repaint(&mut ui, SIZE);
}

#[test]
fn keyboard_focus_shows_beside_the_box_and_the_mark_is_centred() {
    let (mut ui, id) = one(CheckBox::new("Label"));
    let r = ui.rect(id);
    let before = shot_ui(&mut ui, (400, 300));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Function(1));
    let after = shot_ui(&mut ui, (400, 300));
    let side = ui.env.size(uui_core::Size::Check);
    let changed = (r[1]..r[3]).any(|y| (r[0] + side + 2..r[2]).any(|x| before.at(x, y) != after.at(x, y)));
    assert!(changed, "the focus is around the label, whatever the theme does to the box");
    // rows of the box and of the label: the same middle, to half a pixel
    let rows = |from: i32, to: i32| {
        let drawn: Vec<i32> = (r[1]..r[3]).filter(|y| (from..to).any(|x| before.at(x, *y) != before.at(399, 299))).collect();
        drawn[0] + drawn[drawn.len() - 1]
    };
    assert!((rows(r[0], r[0] + side) - rows(r[0] + side + 2, r[2])).abs() <= 1);
}

mod items {
    use uui_controls::items::{Typed, step};

    #[test]
    fn steps_go_round_and_skip() {
        let can = |i: usize| i != 0;
        assert_eq!(step(3, None, true, can), Some(1));
        assert_eq!(step(3, Some(2), true, can), Some(1));
        assert_eq!(step(3, Some(1), false, can), Some(2));
        assert_eq!(step(3, None, true, |_| false), None);
        assert_eq!(step(0, None, true, |_| true), None);
    }

    #[test]
    fn a_typed_prefix_grows_and_is_forgotten() {
        let names = ["Beta", "Bravo", "Alpha"];
        let label = |i: usize| (i != 2).then_some(names[i]);
        let mut typed = Typed::default();
        assert_eq!(typed.find(0, ' ', None, 3, label), None);
        assert_eq!(typed.find(0, 'b', Some(0), 3, label), Some(1), "one letter moves on");
        assert_eq!(typed.find(500, 'E', Some(1), 3, label), Some(0));
        assert_eq!(typed.find(2000, 'a', Some(0), 3, label), None, "an item without a label is skipped");
    }
}

#[test]
fn a_control_disabled_while_pressed_does_not_act() {
    let kinds: [&dyn Fn(&mut Ui) -> NodeId; 4] = [
        &|ui| ui.add(ui.root(), Button::new("Save")),
        &|ui| ui.add(ui.root(), CheckBox::new("Mark")),
        &|ui| ui.add(ui.root(), RadioGroup::new("Radio", &["One", "Two"])),
        &|ui| ui.add(ui.root(), Slider::new("Slider", 0, 100)),
    ];
    for (i, add) in kinds.into_iter().enumerate() {
        for hide in [false, true] {
            let mut ui = ui();
            let id = add(&mut ui);
            ui.layout();
            let r = ui.rect(id);
            ui.pointer_down(r[0] + 4, r[1] + 4, 1, Pointer::Main, Mods::default());
            events(&mut ui);
            if hide { ui.set_visible(id, false) } else { ui.set_enabled(id, false) }
            ui.pointer_move(r[0] + 60, r[1] + 4);
            ui.pointer_up(r[0] + 4, r[1] + 4);
            ui.set_enabled(id, true);
            ui.set_visible(id, true);
            ui.pointer_move(r[0] + 90, r[1] + 4);
            assert_eq!(events(&mut ui), [], "control {i}");
        }
    }
}

fn group(items: Vec<GroupButton>) -> (Ui, NodeId, Vec<uui_core::Rect>) {
    let (mut ui, id) = one(ButtonGroup::new("Group", items));
    let rects = ui.get::<ButtonGroup>(id).unwrap().clone();
    let r = ui.rect(id);
    let rects = rects.access_items(&mut ui.env, r).iter().map(|i| i.rect).collect();
    (ui, id, rects)
}

#[test]
fn a_group_tells_which_button_was_pressed() {
    let items = || vec![GroupButton::new("One").toggle(true), GroupButton::new("Two").toggle(false), GroupButton::new("Three").enabled(false), GroupButton::only_icon(Icon::Star, "Four")];
    let (mut ui, id, at) = group(items());
    assert!(at.windows(2).all(|w| w[0][2] < w[1][0]), "{at:?}");
    for r in &at {
        tap(&mut ui, r[0] + 5, r[1] + 5);
    }
    let on = |ui: &Ui| [0, 1, 2, 3].map(|i| ui.get::<ButtonGroup>(id).unwrap().is_on(i));
    assert_eq!((events(&mut ui), on(&ui)), (vec![Action::Select(0), Action::Select(1), Action::Select(3)], [false, true, false, false]));
    // the arrows skip the one that is off, and go round
    ui.focus_on(Some(id));
    for key in [Key::Home, Key::Right, Key::Right, Key::Enter, Key::Right, Key::Space] {
        assert!(press(&mut ui, key), "{key:?}");
    }
    assert_eq!((events(&mut ui), on(&ui)), (vec![Action::Select(3), Action::Select(0)], [true, true, false, false]));
    // one at a time
    let (mut ui, id) = one(ButtonGroup::new("Group", items()).single());
    ui.focus_on(Some(id));
    for key in [Key::Right, Key::Enter] {
        press(&mut ui, key);
    }
    assert_eq!([0, 1].map(|i| ui.get::<ButtonGroup>(id).unwrap().is_on(i)), [false, true]);
}
