// SPDX-License-Identifier: MPL-2.0

//! What an app puts in a status bar, and what tabs tell for one to be renamed.

use uui_controls::{Button, Label, Slider};
use uui_core::*;
use uui_navigation::*;
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};
use uui_theme_era::Classic;
use uui_theme_ios::Ios;
use uui_theme_macos::Macos;
use uui_theme_material::{Material, Seed};
use uui_theme_winui::WinUi;

fn themes() -> Vec<Box<dyn Style>> {
    vec![
        Box::new(Plain::default()),
        Box::new(Classic::w9x()),
        Box::new(Macos::new(false, Macos::ACCENT)),
        Box::new(Ios::new(false, uui_theme_ios::ACCENTS[0].1.light.rgb())),
        Box::new(Material::new(Seed::ALL[0], false)),
        Box::new(WinUi::new(false, uui_theme_winui::ACCENT)),
    ]
}

fn window(root: impl Widget, size: (i32, i32)) -> Ui {
    ui(Box::new(Plain::default()), Box::new(Plain::default()), size, root)
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn down(ui: &mut Ui, (x, y): (i32, i32), count: u8, button: uui_core::Button) {
    ui.pointer_down(x, y, count, button, Mods::default());
    if button == uui_core::Button::Main {
        ui.pointer_up(x, y);
    }
    ui.layout();
}

fn middle(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

/// A field as short as the test needs: it tells `Edit` at each letter, and leaves Enter and Escape alone.
#[derive(Default)]
struct Field(String);

impl Widget for Field {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        (cx.px(500), cx.px(20))
    }
    fn focusable(&self) -> bool {
        true
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Text(c) => {
                self.0.push(c);
                cx.emit(Action::Edit);
            }
            Event::Down { .. } => {}
            _ => return false,
        }
        true
    }
    fn access(&self) -> Access {
        Access::new(Role::Group, "Name")
    }
}

// ----- status bar -----

#[test]
fn a_child_has_the_room_after_the_fields_and_the_grip_keeps_its_corner() {
    for style in themes() {
        let mut ui = ui(style, Box::new(Plain::default()), (900, 200), Flex::column());
        let root = ui.root();
        let plain = ui.add(root, StatusBar::new("Ready"));
        let bar = ui.add(root, StatusBar::new("Ready").field("Line 1", Some(80)).grip());
        let row = ui.add(bar, Flex::row().gap(8));
        ui.add(row, Label::new("Page 1"));
        for scale in SCALES {
            ui.set_scale(scale);
            ui.layout();
            let (b, r) = (ui.rect(bar), ui.rect(row));
            assert!(r[0] >= scale.px(80) && r[0] < scale.px(260), "after the fields: {r:?}");
            assert!(b[2] - r[2] >= ui.rect(plain)[3] - ui.rect(plain)[1], "beside the grip: {r:?} in {b:?}");
            assert!(r[2] > scale.px(500).min(900 - scale.px(80)), "all that is left: {r:?}");
            assert!(b[1] < r[1] && r[3] < b[3], "clear of the lines of the theme");
        }
    }
}

#[test]
fn the_bar_grows_with_what_is_in_it_and_only_then() {
    struct Tall(i32);
    impl Widget for Tall {
        fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
            (cx.px(30), cx.px(self.0))
        }
    }
    for scale in SCALES {
        let mut ui = window(Flex::column(), (900, 400));
        ui.set_scale(scale);
        let root = ui.root();
        let [plain, low, high] = [(); 3].map(|()| ui.add(root, StatusBar::default()));
        ui.add(low, Tall(8));
        ui.add(high, Tall(50));
        ui.layout();
        let tall = |ui: &Ui, id| ui.rect(id)[3] - ui.rect(id)[1];
        assert_eq!(tall(&ui, low), tall(&ui, plain));
        assert_eq!(tall(&ui, high), scale.px(50) + 2 * scale.px(3));
    }
}

#[test]
fn several_children_go_one_after_the_other() {
    let mut ui = window(StatusBar::default(), (400, 60));
    let root = ui.root();
    let (a, b) = (ui.add(root, Button::new("One")), ui.add(root, Button::new("Two")));
    ui.layout();
    assert_eq!(ui.rect(b)[0], ui.rect(a)[2] + 8);
    assert!(ui.rect(b)[2] < 390);
}

#[test]
fn fields_are_as_they_were_without_children() {
    // the field without a width still has all that is left
    let mut bar = window(StatusBar::new("Ready").field("Line 1", Some(80)).grip(), (300, 24));
    let before = shot_ui(&mut bar, (300, 24));
    let root = bar.root();
    let child = bar.add(root, Label::new("x"));
    let with = shot_ui(&mut bar, (300, 24));
    assert_ne!(before.pixels, with.pixels, "the second field comes beside the first");
    bar.remove(child);
    assert_eq!(before.pixels, shot_ui(&mut bar, (300, 24)).pixels);
    assert_eq!(bar.access()[0].access.live, Some(Live::Polite));
}

#[test]
fn only_the_fields_are_live() {
    let mut ui = window(StatusBar::new("Ready"), (500, 40));
    let bar = ui.root();
    let row = ui.add(bar, Flex::row().gap(8));
    let percent = ui.add(row, Label::new("100 %"));
    let zoom = ui.add(row, Slider::new("Zoom", 0, 200).value(100).width(100));
    assert_accessible(&mut ui);
    let told = |ui: &mut Ui| -> Vec<(Role, String)> { ui.access().into_iter().filter(|n| n.access.live.is_some()).map(|n| (n.access.role, n.access.name)).collect() };
    assert_eq!(told(&mut ui), [(Role::Text, "Ready".into())]);
    assert_eq!(ui.access()[0].access, Access::new(Role::Status, ""));
    ui.get_mut::<Slider>(zoom).unwrap().set_value(120);
    ui.get_mut::<Label>(percent).unwrap().set_text("120 %");
    assert_eq!(told(&mut ui), [(Role::Text, "Ready".into())], "nothing to say of a slider");
    ui.get_mut::<StatusBar>(bar).unwrap().set_text(0, "Saved");
    assert_eq!(told(&mut ui), [(Role::Text, "Saved".into())]);
    // with no text there is nothing to tell
    ui.get_mut::<StatusBar>(bar).unwrap().set_text(0, "");
    assert_eq!(told(&mut ui), []);
    assert_accessible(&mut ui);
}

#[test]
fn a_quiet_bar_is_read_and_not_told() {
    for holds in [false, true] {
        let mut ui = window(StatusBar::new("Page 1").field("1,412 words", None).quiet(), (500, 40));
        let bar = ui.root();
        if holds {
            ui.add(bar, Label::new("100 %"));
        }
        ui.get_mut::<StatusBar>(bar).unwrap().set_text(1, "1,413 words");
        assert_accessible(&mut ui);
        let nodes = ui.access();
        assert!(nodes.iter().any(|n| n.access.name == "Page 1, 1,413 words"), "{nodes:?}");
        assert!(nodes.iter().all(|n| n.access.live.is_none()), "{nodes:?}");
    }
}

#[test]
fn what_is_in_a_bar_works_and_paints_as_a_whole() {
    for style in themes() {
        let mut ui = ui(style, Box::new(Plain::default()), (500, 80), Flex::column());
        let root = ui.root();
        let bar = ui.add(root, StatusBar::new("Ready").grip());
        let row = ui.add(bar, Flex::row().gap(8));
        let (label, off, on) = (ui.add(row, Label::new("Page 1")), ui.add(row, Button::new("Off")), ui.add(row, Button::new("On")));
        ui.set_enabled(off, false);
        ui.layout();
        for id in [label, off] {
            let at = middle(ui.rect(id));
            down(&mut ui, at, 1, uui_core::Button::Main);
        }
        assert_eq!(actions(&mut ui), []);
        assert_eq!(ui.tab_order(), [on]);
        press(&mut ui, Key::Tab);
        assert_partial_repaint(&mut ui, (500, 80));
        press(&mut ui, Key::Enter);
        assert_eq!(actions(&mut ui), [Action::Click]);
        ui.get_mut::<StatusBar>(bar).unwrap().set_text(0, "A longer text");
        assert_partial_repaint(&mut ui, (500, 80));
    }
}

// ----- tabs -----

const SIZE: (i32, i32) = (600, 300);

fn sheets(style: Box<dyn Style>, tabs: Tabs) -> (Ui, NodeId) {
    let mut ui = ui(style, Box::new(Plain::default()), SIZE, Flex::column());
    let root = ui.root();
    let id = ui.add(root, tabs.named("Sheets"));
    for _ in 0..3 {
        let panel = Tabs::add_panel(&mut ui, id, Flex::column().pad(10));
        ui.add(panel, Label::new("What is in it"));
        let off = ui.add(panel, Button::new("Off"));
        ui.set_enabled(off, false);
    }
    ui.layout();
    (ui, id)
}

fn three() -> Tabs {
    Tabs::new(&["Budget", "Travel", "People"])
}

fn tab(ui: &mut Ui, id: NodeId, i: usize) -> Rect {
    Tabs::tab_rect(ui, id, i).expect("the tab shows")
}

#[test]
fn two_clicks_and_the_menu_are_told_only_when_asked() {
    for asked in [false, true] {
        let (mut ui, id) = sheets(Box::new(Plain::default()), if asked { three().editable() } else { three() });
        let at = middle(tab(&mut ui, id, 1));
        down(&mut ui, at, 1, uui_core::Button::Main);
        down(&mut ui, at, 2, uui_core::Button::Main);
        assert_eq!(actions(&mut ui), if asked { vec![Action::Select(1), Action::DoubleClick(1)] } else { vec![Action::Select(1)] });
        let at = middle(tab(&mut ui, id, 2));
        down(&mut ui, at, 1, uui_core::Button::Secondary);
        assert_eq!(actions(&mut ui), if asked { vec![Action::Select(2), Action::Menu { item: Some(2), x: at.0, y: at.1 }] } else { vec![] });
        ui.focus_on(Some(id));
        ui.key(Key::Function(10), Mods { shift: true, ..Mods::default() });
        let i = if asked { 2 } else { 1 };
        let r = tab(&mut ui, id, i);
        assert_eq!(actions(&mut ui), if asked { vec![Action::Menu { item: Some(2), x: r[0], y: r[3] }] } else { vec![] });
        let popups = ui.access().iter().filter(|n| n.access.popup == Some(Popup::Menu)).count();
        assert_eq!(popups, if asked { 3 } else { 0 });
        assert_eq!(ui.access_do(id, Some(0), AccessAction::Expand), asked);
        assert_eq!(actions(&mut ui).len(), if asked { 2 } else { 0 });
        assert_accessible(&mut ui);
        assert_partial_repaint(&mut ui, SIZE);
    }
}

#[test]
fn the_panel_the_empty_strip_and_a_disabled_tab_have_no_menu() {
    let items = vec![TabItem::new("Budget"), TabItem::new("Travel").enabled(false), TabItem::new("People")];
    let (mut ui, id) = sheets(Box::new(Classic::w9x()), Tabs::items(items).editable());
    let texts: Vec<Rect> = ui.access().iter().filter(|n| matches!(n.access.role, Role::Text | Role::Button)).map(|n| n.rect).collect();
    assert_eq!(texts.len(), 2);
    let mut places: Vec<(i32, i32)> = texts.into_iter().map(middle).collect();
    places.push(middle(tab(&mut ui, id, 1)));
    // after the last tab
    places.push((ui.rect(id)[2] - 2, tab(&mut ui, id, 2)[1] + 3));
    for at in places {
        for button in [uui_core::Button::Main, uui_core::Button::Secondary] {
            down(&mut ui, at, 2, button);
        }
    }
    assert_eq!(actions(&mut ui), []);
    // two quick clicks that begin on another tab only choose
    let at = middle(tab(&mut ui, id, 2));
    down(&mut ui, at, 2, uui_core::Button::Main);
    assert_eq!(actions(&mut ui), [Action::Select(2)]);
}

#[test]
fn a_tab_that_waits_is_chosen_before_its_menu() {
    let items = vec![TabItem::new("File").waits(true), TabItem::new("Home"), TabItem::new("View")];
    let (mut ui, id) = sheets(Box::new(Plain::default()), Tabs::items(items).selected(1).editable());
    ui.focus_on(Some(id));
    press(&mut ui, Key::Left);
    assert_eq!(actions(&mut ui), []);
    ui.key(Key::Function(10), Mods { shift: true, ..Mods::default() });
    assert!(matches!(actions(&mut ui)[..], [Action::Select(0), Action::Menu { item: Some(0), .. }]));
}

/// The rectangle of each tab is the one that takes the press there, and the one a screen reader is told.
fn agree(ui: &mut Ui, id: NodeId, what: &str) {
    let told: Vec<Rect> = ui.access().into_iter().filter(|n| n.id == id && n.item.is_some()).map(|n| n.rect).collect();
    for (i, told) in told.into_iter().enumerate() {
        let seen = ui.visible_part(id, told);
        assert_eq!(Tabs::tab_rect(ui, id, i), (!shape::is_empty(seen)).then_some(seen), "{what}, tab {i}");
        if !shape::is_empty(seen) {
            let at = middle(seen);
            down(ui, at, 1, uui_core::Button::Secondary);
            assert!(matches!(actions(ui).last(), Some(Action::Menu { item: Some(n), x, y }) if *n == i && (*x, *y) == at), "{what}, tab {i}");
        }
    }
}

#[test]
fn the_rectangle_of_a_tab_is_right_in_every_theme_scale_and_direction() {
    for (t, style) in themes().into_iter().enumerate() {
        let (mut ui, id) = sheets(style, three().editable());
        for rtl in [false, true] {
            ui.set_host_direction(rtl);
            for scale in SCALES {
                ui.set_scale(scale);
                ui.resize(SIZE.0, SIZE.1);
                agree(&mut ui, id, &format!("theme {t}, rtl {rtl}, {scale:?}"));
            }
            // the menu of the keyboard starts where the tab does
            ui.focus_on(Some(id));
            ui.key(Key::Function(10), Mods { shift: true, ..Mods::default() });
            let r = tab(&mut ui, id, 2);
            let x = if rtl { r[2] - 1 } else { r[0] };
            assert_eq!(actions(&mut ui), [Action::Menu { item: Some(2), x, y: r[3] }]);
        }
    }
}

#[test]
fn the_rectangle_follows_tabs_that_scroll_and_is_what_shows() {
    for rtl in [false, true] {
        let mut ui = window(Flex::column(), (300, 100));
        ui.set_host_direction(rtl);
        let root = ui.root();
        let scroll = ui.add(root, Scroll::new());
        ui.set_grow(scroll, 1);
        let column = ui.add(scroll, Flex::column());
        ui.add(column, Label::new("Above"));
        let id = ui.add(column, three().editable());
        ui.add(column, Tall);
        ui.layout();
        let before = tab(&mut ui, id, 1);
        agree(&mut ui, id, "before");
        ui.wheel(20, 90, 10);
        let after = tab(&mut ui, id, 1);
        assert_eq!(after, [before[0], before[1] - 10, before[2], before[3] - 10], "it went up with the rest");
        // the tabs were told nothing since: they only moved
        ui.wheel(20, 90, 5);
        assert_eq!(tab(&mut ui, id, 1), [before[0], before[1] - 15, before[2], before[3] - 15]);
        agree(&mut ui, id, "scrolled");
        // half of the tab is above the window
        let after = tab(&mut ui, id, 1);
        let by = after[1] + (after[3] - after[1]) / 2;
        ui.wheel(20, 90, by);
        assert_eq!(tab(&mut ui, id, 1)[1], 0);
        agree(&mut ui, id, "cut");
        ui.wheel(20, 90, 60);
        assert_eq!(Tabs::tab_rect(&mut ui, id, 1), None);
        assert_eq!(Tabs::open_field(&mut ui, id, 1, Field::default()), None);
    }

    struct Tall;
    impl Widget for Tall {
        fn measure(&self, _: &mut Measure<'_>, _: Extent) -> Extent {
            (10, 400)
        }
    }
    // tabs with less room than they need
    for style in themes() {
        let (mut ui, id) = sheets(style, Tabs::new(&["A long name", "Another long name", "The last long one"]).editable());
        ui.resize(120, 300);
        agree(&mut ui, id, "narrow");
    }
}

#[test]
fn a_new_label_is_that_of_the_tab_and_of_its_panel() {
    let (mut ui, id) = sheets(Box::new(Plain::default()), three());
    let before = tab(&mut ui, id, 0);
    Tabs::set_label(&mut ui, id, 0, "The budget of the year");
    assert!(tab(&mut ui, id, 0)[2] > before[2]);
    assert_eq!(ui.get::<Tabs>(id).unwrap().tabs()[0].label, "The budget of the year");
    let named = ui.access().into_iter().filter(|n| n.access.name == "The budget of the year").map(|n| n.access.role).collect::<Vec<_>>();
    assert_eq!(named, [Role::Tab, Role::TabPanel]);
    assert_partial_repaint(&mut ui, SIZE);
    // one that is not there
    Tabs::set_label(&mut ui, id, 7, "None");
    assert_eq!(actions(&mut ui), []);
}

#[test]
fn a_field_goes_over_the_tab_and_takes_and_gives_back_the_keyboard() {
    for style in themes() {
        let (mut ui, id) = sheets(style, three().editable());
        ui.set_system_motion(false);
        for rtl in [false, true] {
            ui.set_host_direction(rtl);
            for scale in SCALES {
                ui.set_scale(scale);
                ui.resize(SIZE.0, SIZE.1);
                let r = tab(&mut ui, id, 0);
                let over = Tabs::open_field(&mut ui, id, 0, Field::default()).unwrap();
                assert_eq!(ui.focus(), Some(over.field));
                let l = ui.rect(over.layer);
                assert_eq!(shape::intersect(l, r), r, "all of the tab is under it");
                let start = if rtl { l[2] == r[2] } else { l[0] == r[0] };
                assert!(start || l[0] == 0 || l[2] == SIZE.0, "it starts where the tab does: {l:?} over {r:?}");
                assert_eq!(l[2] - l[0], (r[2] - r[0]).max(scale.px(120)), "as wide as the tab, and not as the field wants");
                assert_partial_repaint(&mut ui, SIZE);
                ui.close_layer(over.layer);
                assert_eq!(ui.focus(), Some(id));
            }
        }
    }
}

#[test]
fn enter_a_press_elsewhere_and_escape_end_the_field_each_in_its_way() {
    let (mut ui, id) = sheets(Box::new(Plain::default()), three().editable());
    let told = |ui: &mut Ui| -> Vec<(NodeId, Action)> { std::iter::from_fn(|| ui.poll()).map(|e| (e.source, e.action)).collect() };
    let at = middle(tab(&mut ui, id, 0));
    // as an app does: the field opens while the button is still down
    ui.pointer_down(at.0, at.1, 2, uui_core::Button::Main, Mods::default());
    assert_eq!(told(&mut ui), [(id, Action::DoubleClick(0))]);
    let over = Tabs::open_field(&mut ui, id, 0, Field::default()).unwrap();
    ui.pointer_up(at.0, at.1);
    ui.type_char('a');
    press(&mut ui, Key::Enter);
    assert_eq!(told(&mut ui), [(over.field, Action::Edit), (over.layer, Action::Click)]);
    assert_eq!(ui.focus(), Some(over.field), "it is the app that closes it");
    assert_accessible(&mut ui);
    // a press on the field, and one below it that is still of the layer, keep it
    let at = middle(ui.rect(over.field));
    down(&mut ui, at, 1, uui_core::Button::Main);
    assert_eq!((told(&mut ui), ui.layer_count()), (vec![], 1));
    down(&mut ui, (300, 280), 1, uui_core::Button::Main);
    assert_eq!(told(&mut ui), [(over.layer, Action::Dismiss)]);
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(id)));

    Tabs::open_field(&mut ui, id, 0, Field::default()).unwrap();
    press(&mut ui, Key::Escape);
    assert_eq!(told(&mut ui), []);
    assert_eq!((ui.layer_count(), ui.focus()), (0, Some(id)));
}

#[test]
fn a_disabled_tab_is_not_told_as_having_a_menu() {
    let tabs = Tabs::items(vec![TabItem::new("One"), TabItem::new("Two").enabled(false)]).editable().named("Sheets");
    let (mut ui, id) = sheets(Box::new(Plain::default()), tabs);
    let popups: Vec<_> = ui.access().into_iter().filter(|n| n.id == id && n.access.role == Role::Tab).map(|n| n.access.popup).collect();
    assert_eq!(popups, [Some(Popup::Menu), None]);
}
