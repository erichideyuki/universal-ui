// SPDX-License-Identifier: MPL-2.0

//! A window of the size of one control: its list and its tooltip leave it.

use uui_controls::{Icon, IconButton};
use uui_core::{Action, Button as Pointer, Flex, Key, Mods, NodeId, Offset, PopupLayer, Rect, Stack, Ui, Widget, shape};
use uui_inputs::{ComboBox, Select};
use uui_testkit::{Plain, Shot, press, shot};

const WINDOW: (i32, i32) = (100, 30);
const BACK: u32 = 0x00FF_00FF;
/// The work area of a screen of 1000 × 700, from a window at (200, 100).
const ROOM: Rect = [-200, -100, 800, 600];

fn small(widget: impl Widget, room: Rect) -> (Ui, NodeId) {
    let mut ui = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), WINDOW, Stack);
    ui.set_layer_room(Some(room));
    let root = ui.root();
    let id = ui.add(root, widget);
    ui.take_damage();
    (ui, id)
}

fn options() -> Vec<&'static str> {
    vec!["Red", "Green", "Blue", "White", "Black", "Grey"]
}

fn events(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn only(ui: &mut Ui) -> PopupLayer {
    ui.layout();
    let popups = ui.popups();
    assert_eq!(popups.len(), 1);
    popups[0]
}

fn click_at(ui: &mut Ui, x: i32, y: i32) {
    ui.pointer_down(x, y, 1, Pointer::Main, Mods::default());
    ui.pointer_up(x, y);
}

/// What a surface of its own shows.
fn popup_shot(ui: &mut Ui, p: PopupLayer) -> Shot {
    shot(p.rect[2] - p.rect[0], p.rect[3] - p.rect[1], BACK, |t| ui.paint_popup(p.root, &mut Offset { target: t, x: p.rect[0], y: p.rect[1] }))
}

#[test]
fn the_list_opens_whole_below_or_above() {
    // what it takes when nothing limits it
    let mut large = uui_testkit::ui(Box::new(Plain::default()), Box::new(Plain::default()), (1000, 700), Flex::row().align(uui_core::Align::Start));
    let root = large.root();
    let free = large.add(root, Select::new("", options()).width(100));
    large.focus_on(Some(free));
    press(&mut large, Key::Down);
    let list = large.owned_layer(free).expect("a list");
    let (whole, at) = (large.rect(list), large.rect(free));
    assert!(large.popups().is_empty(), "without a room everything is in the window");

    let (mut ui, id) = small(Select::new("", options()).width(100), ROOM);
    click_at(&mut ui, 50, 15);
    let p = only(&mut ui);
    assert_eq!(p.root, ui.owned_layer(id));
    assert!(p.light && p.takes_focus);
    assert_eq!((p.body[2] - p.body[0], p.body[3] - p.body[1]), (whole[2] - whole[0], whole[3] - whole[1]));
    assert!(p.body[1] >= 0 && p.body[3] > WINDOW.1, "below the field: {:?}", p.body);
    assert!(at[3] <= whole[3]);

    // the window is at the bottom of the screen
    let (mut ui, _) = small(Select::new("", options()).width(100), [-200, -640, 800, 40]);
    click_at(&mut ui, 50, 15);
    let p = only(&mut ui);
    assert_eq!(p.body[3] - p.body[1], whole[3] - whole[1]);
    assert!(p.body[3] <= WINDOW.1 && p.body[1] < 0, "above the field: {:?}", p.body);

    // and at the right of it
    let (mut ui, _) = small(Select::new("", ["A very long option, wider than the field it is in"]).width(100), [-900, -100, 100, 600]);
    click_at(&mut ui, 50, 15);
    let p = only(&mut ui);
    assert!(p.body[2] <= 100 && p.body[0] < 0, "inside the screen: {:?}", p.body);
}

#[test]
fn an_option_is_chosen_outside_the_window() {
    let (mut ui, id) = small(Select::new("", options()).width(100), ROOM);
    click_at(&mut ui, 50, 15);
    let p = only(&mut ui);
    let items: Vec<Rect> = ui.access().into_iter().filter(|n| Some(n.id) == p.root && n.item.is_some()).map(|n| n.rect).collect();
    assert_eq!(items.len(), 6);
    let (x, y) = ((items[2][0] + items[2][2]) / 2, (items[2][1] + items[2][3]) / 2);
    assert!(y > WINDOW.1);
    ui.pointer_move(x, items[0][1] + 2);
    ui.take_damage();
    ui.pointer_move(x, y);
    let changed = ui.take_damage();
    assert!(!changed.is_empty() && changed.iter().all(|r| r[1] >= p.rect[1] && r[3] <= p.rect[3]), "the row under the pointer: {changed:?}");
    click_at(&mut ui, x, y);
    assert_eq!(events(&mut ui), [Action::Select(2)]);
    assert_eq!(ui.get::<Select>(id).and_then(Select::chosen), Some(2));
    assert!(ui.popups().is_empty());

    press(&mut ui, Key::Down);
    only(&mut ui);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!(events(&mut ui), [Action::Select(3)]);
    ui.layout();
    assert!(ui.popups().is_empty());
    assert_eq!(ui.focus(), Some(id));
}

#[test]
fn it_closes_from_outside() {
    for how in 0..4 {
        let (mut ui, id) = small(Select::new("", options()).width(100), ROOM);
        click_at(&mut ui, 50, 15);
        let p = only(&mut ui);
        ui.take_damage();
        match how {
            // where there is neither the window nor the list
            0 => click_at(&mut ui, -150, -50),
            1 => {
                press(&mut ui, Key::Escape);
            }
            2 => ui.dismiss_light(),
            _ => click_at(&mut ui, 50, 15),
        }
        ui.layout();
        assert!(ui.popups().is_empty(), "{how}");
        assert!(!ui.get::<Select>(id).is_some_and(Select::is_open), "{how}");
        // what was open is told as changed too, and painting it is harmless
        assert!(ui.take_damage().iter().any(|r| !shape::is_empty(shape::intersect(*r, p.body))), "{how}");
        assert!(popup_shot(&mut ui, p).pixels.iter().all(|x| *x == BACK), "{how}");
    }
}

#[test]
fn each_surface_paints_its_own() {
    let (mut ui, _) = small(Select::new("", options()).width(100), ROOM);
    click_at(&mut ui, 50, 15);
    ui.pointer_move(50, 60);
    let p = only(&mut ui);
    let changed = ui.take_damage();
    assert!(changed.iter().any(|r| shape::intersect(*r, p.body) == p.body), "the list is new: {changed:?}");
    assert!(changed.iter().all(|r| r[0] >= ROOM[0] && r[1] >= ROOM[1] && r[2] <= ROOM[2] && r[3] <= ROOM[3]));

    let (w, h) = (ROOM[2] - ROOM[0], ROOM[3] - ROOM[1]);
    let all = shot(w, h, BACK, |t| ui.paint(&mut Offset { target: t, x: ROOM[0], y: ROOM[1] }));
    let popup = popup_shot(&mut ui, p);
    for y in p.body[1]..p.body[3] {
        for x in p.body[0]..p.body[2] {
            assert_eq!(popup.at(x - p.rect[0], y - p.rect[1]), all.at(x - ROOM[0], y - ROOM[1]), "{x}, {y}");
        }
    }
    assert!(popup.pixels.iter().any(|x| *x != BACK));
    // the window has only the field, as when it is painted by itself
    let window = shot(WINDOW.0, WINDOW.1, BACK, |t| ui.paint_window(t));
    for (x, y) in (0..WINDOW.0).flat_map(|x| (0..p.body[1].min(WINDOW.1)).map(move |y| (x, y))) {
        assert_eq!(window.at(x, y), all.at(x - ROOM[0], y - ROOM[1]), "{x}, {y}");
    }
}

#[test]
fn a_list_that_leaves_the_focus_in_the_field_leaves_the_window_too() {
    let (mut ui, id) = small(ComboBox::new("", options()).width(100), ROOM);
    ui.focus_on(Some(id));
    press(&mut ui, Key::Down);
    let p = only(&mut ui);
    assert!(p.light && !p.takes_focus && p.body[3] > WINDOW.1);
    ui.wheel(p.body[0] + 10, p.body[3] - 10, 20);
    click_at(&mut ui, p.body[0] + 20, p.body[3] - 20);
    assert_eq!(events(&mut ui), [Action::Select(5)]);
    assert_eq!(ui.focus(), Some(id));
}

#[test]
fn the_tooltip_leaves_the_window() {
    let (mut ui, _) = small(IconButton::new(Icon::Close, "Close the document"), ROOM);
    ui.tick(1000);
    ui.pointer_move(10, 10);
    ui.tick(1100);
    ui.layout();
    assert!(ui.popups().is_empty());
    ui.tick(1700);
    assert!(ui.needs_paint());
    let p = only(&mut ui);
    assert_eq!((p.root, p.light, p.takes_focus), (None, false, false));
    assert!(p.body[1] >= 30 - 1 && p.body[2] > 60, "{:?}", p.body);
    assert!(popup_shot(&mut ui, p).pixels.iter().any(|x| *x != BACK));
    ui.take_damage();
    ui.pointer_leave();
    assert!(ui.popups().is_empty());
    assert!(ui.take_damage().iter().any(|r| !shape::is_empty(shape::intersect(*r, p.body))));
}
