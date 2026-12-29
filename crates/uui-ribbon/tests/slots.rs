// SPDX-License-Identifier: MPL-2.0

//! The room that the ribbon keeps for what the app shows over it: where it is in each form, how wide, and that nothing of the
//! ribbon is there.

mod common;

use common::{THEMES, Window};
use uui_controls::Icon;
use uui_core::*;
use uui_ribbon::*;

const TALL: u32 = 0x1000_0001;
const FIELD: u32 = 0x1000_0002;
const AFTER: u32 = 3;
const SIZE: (i32, i32) = (900, 420);

fn tall() -> Tool {
    Tool::new(TALL, "Styles list", Icon::More, ToolKind::Slot { tall: true, base: 20, step: 50, least: 2, most: 8, small: 90 })
}

fn field() -> Tool {
    Tool::new(FIELD, "Font size", Icon::More, ToolKind::Slot { tall: false, base: 60, step: 0, least: 0, most: 0, small: 44 })
}

fn button(command: u32, label: &str) -> Tool {
    Tool::new(command, label, Icon::Copy, ToolKind::Button)
}

fn ribbon() -> Ribbon {
    let groups = vec![
        RibbonGroup::cells("text", "Text", Icon::Font, vec![Cell::Rows(vec![vec![button(1, "Before"), field(), button(AFTER, "After")], vec![button(4, "Below")]])]),
        RibbonGroup::cells("styles", "Styles", Icon::Theme, vec![Cell::Large(tall())]),
        RibbonGroup::columns("end", "End", Icon::Search, vec![button(5, "Find").medium(), button(6, "Replace").medium(), button(7, "Select").large()]),
    ];
    Ribbon::new("Letter", vec![RibbonTab::groups("Home", groups).id("home")]).arrangement(Arrangement::new().top(&["text", "styles", "end"]))
}

fn window(style: &str, width: i32) -> Window {
    Window::with(style, (width, SIZE.1), ribbon())
}

/// Every place of a slot, by its line of assistive technology.
fn places(w: &mut Window, name: &str) -> Vec<Rect> {
    w.all(name)
        .into_iter()
        .filter(|n| n.access.role == Role::Group && n.item.is_some())
        .map(|n| {
            assert!(!n.access.disabled && n.access.popup.is_none());
            n.rect
        })
        .collect()
}

#[track_caller]
fn place(w: &mut Window, name: &str) -> Rect {
    let all = places(w, name);
    assert_eq!(all.len(), 1, "{name}: {all:?}");
    all[0]
}

fn wide(r: Rect) -> i32 {
    r[2] - r[0]
}

fn high(r: Rect) -> i32 {
    r[3] - r[1]
}

/// In `r` there is only the surface that is around it, which may change from top to bottom.
#[track_caller]
fn empty(w: &mut Window, r: Rect, what: &str) {
    assert!(r[0] >= 0 && r[1] >= 0 && r[2] <= w.size.0 && r[3] <= w.size.1, "{what}: {r:?} is out of the window");
    w.ui.layout();
    // the round corners of a toolbar go two pixels into its last tool
    let r = shape::inset(r, 2);
    let shot = uui_testkit::shot_ui(&mut w.ui, w.size);
    for y in r[1]..r[3] {
        let first = shot.at(r[0], y);
        assert!((r[0]..r[2]).all(|x| shot.at(x, y) == first), "{what}: something is painted at line {y} of {r:?}");
    }
}

/// It takes no press and no pointer, and tells nothing.
#[track_caller]
fn takes_nothing(w: &mut Window, r: Rect, what: &str) {
    let (x, y) = Window::centre(r);
    let layers = w.ui.layer_count();
    w.commands();
    w.ui.pointer_move(x, y);
    empty(w, r, what);
    w.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    empty(w, r, what);
    w.ui.pointer_up(x, y);
    w.ui.layout();
    assert_eq!((w.commands(), w.ui.layer_count()), (vec![], layers), "{what}");
}

#[test]
fn a_slot_is_empty_in_every_theme_and_in_every_place() {
    for style in THEMES {
        // in the panel
        let mut w = window(style, SIZE.0);
        let (t, f) = (place(&mut w, "Styles list"), place(&mut w, "Font size"));
        assert_eq!((wide(t), wide(f)), (20 + 8 * 50, 60), "{style}");
        let row = w.find("Before").rect;
        assert_eq!((f[1], f[3], high(row)), (row[1], row[3], high(f)), "{style}: one row high");
        assert!(high(t) >= 3 * high(row), "{style}");
        for r in [t, f] {
            takes_nothing(&mut w, r, style);
        }
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);

        // in a group that is a button
        let mut w = window(style, 150);
        assert_eq!(places(&mut w, "Styles list"), [] as [Rect; 0], "{style}");
        w.click("Styles");
        let t = place(&mut w, "Styles list");
        assert!(wide(t) >= 120 && (wide(t) - 20) % 50 == 0, "{style}: {t:?}");
        takes_nothing(&mut w, t, style);
        w.key(Key::Escape);
        assert_eq!(w.ui.layer_count(), 0, "{style}");

        // docked, both one row high and with the small width
        let mut w = window(style, SIZE.0);
        w.click("Collapse into toolbars");
        let (t, f) = (place(&mut w, "Styles list"), place(&mut w, "Font size"));
        let row = w.find("Before").rect;
        assert_eq!((wide(t), high(t), wide(f), high(f)), (90, high(row), 44, high(row)), "{style}");
        for r in [t, f] {
            takes_nothing(&mut w, r, style);
        }
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);

        // loose
        let a = Arrangement::new().top(&["text"]).loose("styles", Loose { x: 120, y: 120, width: 200 });
        Ribbon::set_arrangement(&mut w.ui, w.nodes.ribbon, a);
        let t = place(&mut w, "Styles list");
        assert_eq!((wide(t), high(t)), (90, high(row)), "{style}");
        takes_nothing(&mut w, t, style);

        // behind the »
        let tools = (0..4).map(|i| button(20 + i, &format!("Tool {i}"))).chain([field()]).collect();
        let narrow = Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![RibbonGroup::columns("text", "Text", Icon::Font, tools)])]);
        let across = w.ui.env.size(Size::ToolWidth);
        let mut w = Window::with(style, (5 * across, SIZE.1), narrow.form_at_first(Form::Toolbars));
        assert_eq!(places(&mut w, "Font size"), [] as [Rect; 0], "{style}");
        w.click("Text: More");
        let f = place(&mut w, "Font size");
        assert!(f[0] >= 0 && f[2] <= w.size.0, "{style}: {f:?}");
        assert_eq!((wide(f), high(f)), (44, high(row)), "{style}");
        // the surface of a menu has a line of its own in the theme 7, and shows what is below in others: there it is only the same with
        // the pointer and without
        let inside = |w: &mut Window| {
            let shot = uui_testkit::shot_ui(&mut w.ui, w.size);
            (f[1]..f[3]).flat_map(|y| (f[0]..f[2]).map(move |x| (x, y))).map(|p| shot.at(p.0, p.1)).collect::<Vec<_>>()
        };
        let before = inside(&mut w);
        let (x, y) = Window::centre(f);
        w.commands();
        w.ui.pointer_move(x, y);
        w.ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        assert!(before == inside(&mut w), "{style}");
        w.ui.pointer_up(x, y);
        w.ui.layout();
        assert_eq!((w.commands(), w.ui.layer_count()), (vec![], 1), "{style}");
        if ["w311", "w9x", "xp", "w10", "material"].contains(&style) {
            empty(&mut w, f, style);
        }
    }
}

#[test]
fn a_slot_that_grows_gives_way_before_the_groups() {
    let mut before = i32::MAX;
    let mut seen = std::collections::BTreeSet::new();
    for width in (150..900).rev().step_by(5) {
        let mut w = window("w10", width);
        let Some(&t) = places(&mut w, "Styles list").first() else { continue };
        let steps = (wide(t) - 20) / 50;
        assert_eq!((wide(t) - 20) % 50, 0);
        assert!((2..=8).contains(&steps), "{width}: {t:?}");
        // the last group is whole for as long as there are steps to give
        let find = w.find("Find").rect;
        let whole = wide(find) > 40;
        assert!(whole || steps <= 3 || before < wide(t), "{width}: the groups gave way first");
        if whole {
            assert!(wide(t) <= before, "{width}");
            seen.insert(steps);
        }
        before = wide(t);
        assert!(t[2] <= width, "{width}: {t:?}");
    }
    assert_eq!(seen.into_iter().collect::<Vec<_>>(), [2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn a_slot_is_never_narrower_than_it_asks_for() {
    for scale in [Scale::ONE, Scale::ratio(5, 4), Scale::ratio(3, 2), Scale::ratio(2, 1)] {
        let mut w = window("w10", 1800);
        w.ui.set_scale(scale);
        w.ui.layout();
        let (t, f) = (place(&mut w, "Styles list"), place(&mut w, "Font size"));
        for (r, asked) in [(t, 20 + 8 * 50), (f, 60)] {
            let exact = scale.px64(asked);
            assert!(wide(r) * 64 >= exact && wide(r) * 64 <= exact + 9 * 64, "{r:?} at {scale:?}");
        }
        empty(&mut w, t, "scaled");
    }
}

#[test]
fn the_keyboard_goes_over_a_slot() {
    for bars in [false, true] {
        let mut w = window("w10", SIZE.0);
        if bars {
            w.click("Collapse into toolbars");
        }
        w.focus("Before");
        w.key(Key::Right);
        w.commands();
        w.key(Key::Enter);
        assert_eq!(w.commands(), [AFTER], "toolbars {bars}");
        // asked for by assistive technology, it stays where it was
        let n = w.all("Font size").into_iter().find(|n| n.access.role == Role::Group).unwrap();
        w.ui.access_do(n.id, n.item, AccessAction::Focus);
        assert!(!w.ui.access_do(n.id, n.item, AccessAction::Activate) || w.commands().is_empty());
    }
}

#[test]
fn the_menu_of_a_tab_opens_the_room_of_a_slot_beside_it() {
    let mut w = window("w10", SIZE.0);
    w.click("Collapse into toolbars");
    Ribbon::set_arrangement(&mut w.ui, w.nodes.ribbon, Arrangement::new());
    w.click("Home");
    for (name, size) in [("Styles list", 20 + 8 * 50), ("Font size", 60)] {
        w.expand(name);
        assert_eq!(w.ui.layer_count(), 2);
        let r = place(&mut w, name);
        assert_eq!(wide(r), size);
        takes_nothing(&mut w, r, name);
        w.key(Key::Escape);
        assert_eq!(w.ui.layer_count(), 1, "{name}");
    }
}

#[test]
fn two_that_grow_share_what_there_is() {
    let of = |n, name: &str| Tool::new(n, name, Icon::More, ToolKind::Slot { tall: true, base: 10, step: 40, least: 1, most: 6, small: 40 });
    let groups = || vec![RibbonGroup::columns("a", "A", Icon::Theme, vec![of(1, "First")]), RibbonGroup::columns("b", "B", Icon::Theme, vec![of(2, "Second")])];
    let mut w = Window::with("w10", (400, 300), Ribbon::new("Letter", vec![RibbonTab::groups("Home", groups())]));
    let (a, b) = (place(&mut w, "First"), place(&mut w, "Second"));
    assert!((wide(a) - wide(b)).abs() <= 40 && wide(a) > 50 && b[2] <= 400, "{a:?} {b:?}");
}

#[test]
fn a_slot_is_turned_over_with_its_window() {
    let mut w = window("material", SIZE.0);
    let left = place(&mut w, "Font size");
    w.ui.set_direction(Direction::Rtl);
    w.ui.layout();
    let right = place(&mut w, "Font size");
    assert_eq!([SIZE.0 - right[2], right[1], SIZE.0 - right[0], right[3]], left);
    empty(&mut w, right, "from right to left");
}
