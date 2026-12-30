// SPDX-License-Identifier: MPL-2.0

//! The split view and the panes that the user makes wider or narrower, through the tree.

use uui_controls::{Button, Label};
use uui_core::*;
use uui_navigation::*;
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, ui};

fn window(root: impl Widget, size: (i32, i32)) -> Ui {
    ui(Box::new(Plain::default()), Box::new(Plain::default()), size, root)
}

fn split(view: SplitView, size: (i32, i32)) -> (Ui, [NodeId; 3]) {
    let mut ui = window(view, size);
    let root = ui.root();
    let (a, b) = (ui.add(root, Button::new("One")), ui.add(root, Button::new("Two")));
    ui.layout();
    (ui, [root, a, b])
}

fn drag(ui: &mut Ui, from: (i32, i32), to: (i32, i32)) {
    ui.pointer_move(from.0, from.1);
    ui.pointer_down(from.0, from.1, 1, uui_core::Button::Main, Mods::default());
    ui.pointer_move(to.0, to.1);
    ui.pointer_up(to.0, to.1);
    ui.layout();
}

fn events(ui: &mut Ui) -> Vec<(NodeId, Action)> {
    core::iter::from_fn(|| ui.poll()).map(|e| (e.source, e.action)).collect()
}

#[test]
fn one_side_keeps_its_length_and_the_other_takes_the_rest() {
    let (mut ui, [_, a, b]) = split(SplitView::row().first(100).between(Between::space(10)), (400, 200));
    assert_eq!((ui.rect(a), ui.rect(b)), ([0, 0, 100, 200], [110, 0, 400, 200]));
    ui.resize(600, 200);
    ui.layout();
    assert_eq!((ui.rect(a)[2], ui.rect(b)[0]), (100, 110));

    let (mut ui, [_, a, b]) = split(SplitView::column().second(60).between(Between::NONE), (400, 200));
    assert_eq!((ui.rect(a), ui.rect(b)), ([0, 0, 400, 140], [0, 140, 400, 200]));
    ui.resize(400, 300);
    ui.layout();
    assert_eq!(ui.rect(b), [0, 240, 400, 300]);

    let (mut ui, [_, a, _]) = split(SplitView::row().share(250).between(Between::NONE), (400, 200));
    assert_eq!(ui.rect(a)[2], 100);
    ui.resize(800, 200);
    ui.layout();
    assert_eq!(ui.rect(a)[2], 200);
}

#[test]
fn limits_hold_and_the_length_comes_back_with_the_room() {
    let (mut ui, [view, a, _]) = split(SplitView::row().first(200).limits(80, 250).other_least(100).between(Between::NONE), (400, 200));
    for (width, first) in [(400, 200), (250, 150), (150, 80), (60, 60), (400, 200)] {
        ui.resize(width, 200);
        ui.layout();
        assert_eq!(ui.rect(a)[2], first, "in {width}");
    }
    ui.get_mut::<SplitView>(view).unwrap().set_length(900);
    ui.layout();
    assert_eq!(ui.rect(a)[2], 250);
}

#[test]
fn a_hidden_side_leaves_all_the_room_to_the_other() {
    let (mut ui, [_, a, b]) = split(SplitView::row().first(100).resizable("Width"), (400, 200));
    ui.set_visible(a, false);
    ui.layout();
    assert_eq!(ui.rect(b), [0, 0, 400, 200]);
    assert_eq!(ui.tab_order(), [b], "nothing to move");
    ui.set_visible(a, true);
    ui.layout();
    assert_eq!(ui.rect(a)[2], 100);
}

#[test]
fn it_is_dragged_from_beside_a_thin_line_at_every_scale() {
    for scale in SCALES {
        for second in [false, true] {
            for column in [false, true] {
                let view = if column { SplitView::column() } else { SplitView::row() };
                let view = if second { view.second(100) } else { view.first(100) };
                let side = scale.px(400);
                let (mut ui, [root, a, _]) = split(view.limits(50, 300).resizable("Side"), (side, side));
                ui.set_scale(scale);
                ui.layout();
                let end = |ui: &Ui| ui.rect(a)[if column { 3 } else { 2 }];
                let at = |v: i32| if column { (scale.px(50), v) } else { (v, scale.px(50)) };
                let from = end(&ui);
                // over the button of the first side, and not on the line
                let p = at(from - scale.px(2));
                ui.pointer_move(p.0, p.1);
                assert_eq!(ui.cursor(), if column { Cursor::SizeVertical } else { Cursor::SizeHorizontal });
                let by = scale.px(40) * if second { -1 } else { 1 };
                drag(&mut ui, p, at(from - scale.px(2) + by));
                assert!((end(&ui) - from - by).abs() <= 1, "{scale:?} {second} {column}: {} to {}", from, end(&ui));
                let got = events(&mut ui);
                assert!(matches!(got[..], [(id, Action::Value(139..=141))] if id == root), "{got:?}");
                assert_eq!(ui.focus(), None, "a press on the line leaves the focus");
                // the limits stop it, however far the pointer goes
                let q = at(end(&ui));
                drag(&mut ui, q, at(if second { 0 } else { side }));
                assert!((299..=301).contains(&ui.get::<SplitView>(root).unwrap().length()));
                // two clicks give back the first length
                let q = at(end(&ui));
                ui.pointer_down(q.0, q.1, 2, uui_core::Button::Main, Mods::default());
                ui.pointer_up(q.0, q.1);
                ui.layout();
                assert_eq!(end(&ui), from);
            }
        }
    }
}

#[test]
fn one_that_is_not_resizable_leaves_the_pointer_to_its_sides() {
    let (mut ui, [_, a, _]) = split(SplitView::row().first(100), (400, 200));
    ui.pointer_move(99, 50);
    assert_eq!(ui.cursor(), Cursor::Arrow);
    drag(&mut ui, (99, 50), (99, 50));
    assert_eq!(events(&mut ui), [(a, Action::Click)]);
    assert!(ui.access().iter().all(|n| n.access.role != Role::Separator));
}

#[test]
fn the_keyboard_and_a_screen_reader_move_it() {
    let (mut ui, [root, a, b]) = split(SplitView::row().second(100).limits(50, 300).resizable("Width of the notes"), (401, 200));
    assert_eq!(ui.tab_order(), [root, a, b]);
    assert_accessible(&mut ui);
    let node = ui.access().into_iter().find(|n| n.id == root).unwrap().access;
    assert_eq!((node.role, node.name.as_str(), node.range, node.vertical), (Role::Separator, "Width of the notes", Some((100, 50, 300)), Some(true)));
    ui.focus_on(Some(root));
    press(&mut ui, Key::Right);
    assert_eq!(ui.get::<SplitView>(root).unwrap().length(), 84, "to the right the second side gets narrower");
    press(&mut ui, Key::End);
    ui.layout();
    assert_eq!(ui.rect(b)[0], 101);
    press(&mut ui, Key::Home);
    assert!(!press(&mut ui, Key::Up), "it is of somebody else");
    ui.layout();
    assert!(ui.access_do(root, None, AccessAction::SetValue(120)));
    assert!(ui.access_do(root, None, AccessAction::Increase));
    ui.layout();
    assert_eq!(ui.rect(b)[0], 401 - 136);
    // the keys of what is inside are not its own
    events(&mut ui);
    ui.focus_on(Some(a));
    press(&mut ui, Key::Left);
    assert_eq!(events(&mut ui), []);
}

#[test]
fn a_part_of_the_window_is_painted_as_the_whole() {
    for between in [Between::NONE, Between::LINE, Between::space(12).grip(), Between::border(6), Between::space(9).line()] {
        let (mut ui, [root, ..]) = split(SplitView::row().first(150).between(between).resizable("Width"), (300, 120));
        assert_partial_repaint(&mut ui, (300, 120));
        ui.focus_on(Some(root));
        press(&mut ui, Key::Right);
        assert_partial_repaint(&mut ui, (300, 120));
    }
}

fn panes(list: &[PaneDecl], size: (i32, i32)) -> (Ui, NodeId, Vec<NodeId>) {
    let screen = list.iter().fold(Scaffold::new().spacing(16), |s, p| s.pane(*p));
    let mut ui = window(screen, size);
    let s = ui.root();
    let ids = (0..list.len()).map(|i| Scaffold::set_pane(&mut ui, s, i, Label::new("Pane"))).collect();
    (ui, s, ids)
}

#[test]
fn a_pane_is_dragged_by_the_space_beside_it() {
    let view = PaneDecl::view().flush();
    for (list, pane, by) in [
        ([view.width(280).limits(220, 400), view.divider().limits(300, 0)], 0, 1),
        ([PaneDecl::card().width(280).limits(220, 400), PaneDecl::card().limits(300, 0)], 0, 1),
        ([PaneDecl::new().width(280).limits(220, 400), PaneDecl::new().limits(300, 0)], 0, 1),
        ([PaneDecl::card().limits(300, 0), PaneDecl::card().width(280).limits(220, 400)], 1, -1),
    ] {
        let (mut ui, s, ids) = panes(&list, (1000, 500));
        let edge = Scaffold::set_resizable(&mut ui, s, pane, "Width of the list");
        ui.layout();
        assert_accessible(&mut ui);
        let r = ui.rect(edge);
        assert!(r[2] - r[0] >= 8 && r[1] < 100 && r[3] >= 480, "{r:?}");
        let wide = |ui: &Ui| ui.rect(ids[pane])[2] - ui.rect(ids[pane])[0];
        let before = wide(&ui);
        let p = ((r[0] + r[2]) / 2, 250);
        ui.pointer_move(p.0, p.1);
        assert_eq!(ui.cursor(), Cursor::SizeHorizontal);
        drag(&mut ui, p, (p.0 + 50 * by, p.1));
        assert_eq!(wide(&ui), before + 50);
        assert_eq!(events(&mut ui), [(edge, Action::Value(330))]);
        assert_eq!(ui.rect(edge)[0], r[0] + 50 * by);
        // its own limit
        drag(&mut ui, (p.0 + 50 * by, p.1), (p.0 + 400 * by, p.1));
        assert_eq!((wide(&ui), ui.get::<Scaffold>(s).unwrap().pane_width(pane)), (before + 120, 400));
        // and that of the other
        ui.resize(660, 500);
        ui.layout();
        let node = ui.access().into_iter().find(|n| n.id == edge).unwrap().access;
        let (now, _, most) = node.range.unwrap();
        assert!(now == most && most < 400, "{node:?}");
        // one pane at a time
        ui.resize(500, 500);
        ui.layout();
        assert_eq!(ui.rect(edge), [0; 4]);
        ui.resize(1000, 500);
        Scaffold::set_pane_width(&mut ui, s, pane, 0);
        ui.layout();
        assert_eq!(wide(&ui), before);
        assert_partial_repaint(&mut ui, (1000, 500));
    }
}

#[test]
fn from_right_to_left_the_sides_change_places() {
    let (mut ui, [root, a, _]) = split(SplitView::row().first(100).resizable("Width"), (400, 200));
    ui.set_direction(Direction::Rtl);
    ui.layout();
    assert_eq!(ui.rect(a), [300, 0, 400, 200]);
    drag(&mut ui, (299, 50), (259, 50));
    assert_eq!(ui.get::<SplitView>(root).unwrap().length(), 140);
    ui.focus_on(Some(root));
    press(&mut ui, Key::Left);
    assert_eq!(ui.get::<SplitView>(root).unwrap().length(), 156);
}

#[test]
fn a_press_inside_a_side_is_not_for_the_division() {
    let mut ui = window(SplitView::row().first(100).resizable("Width"), (400, 200));
    let root = ui.root();
    let (one, two) = (ui.add(root, Flex::column()), ui.add(root, Flex::column()));
    ui.add(one, Label::new("Title"));
    let off = ui.add(one, Button::new("Off"));
    ui.set_enabled(off, false);
    let field = ui.add(two, Button::new("Two"));
    ui.focus_on(Some(field));
    ui.layout();
    let r = ui.rect(off);
    for from in [(10, 5), (r[0] + 4, r[1] + 4), (50, 150), (300, 150)] {
        drag(&mut ui, from, (from.0 + 60, from.1));
        ui.pointer_down(from.0, from.1, 2, uui_core::Button::Main, Mods::default());
        ui.pointer_up(from.0, from.1);
        assert_eq!((ui.get::<SplitView>(root).unwrap().length(), ui.focus()), (100, Some(field)), "from {from:?}");
    }
    assert_eq!(events(&mut ui), []);
}

#[test]
fn a_pane_takes_only_what_the_others_can_give() {
    let view = PaneDecl::view().flush();
    // the first one was dragged, and gives nothing any more
    let (mut ui, s, ids) = panes(&[view, view, view], (1200, 500));
    let first = Scaffold::set_resizable(&mut ui, s, 0, "First");
    let second = Scaffold::set_resizable(&mut ui, s, 1, "Second");
    Scaffold::set_pane_width(&mut ui, s, 0, 500);
    ui.layout();
    ui.focus_on(Some(second));
    press(&mut ui, Key::End);
    ui.layout();
    let wide = |ui: &Ui, i: usize| ui.rect(ids[i])[2] - ui.rect(ids[i])[0];
    assert_eq!((wide(&ui, 0), wide(&ui, 1)), (500, 700));
    assert_eq!(ui.get::<Scaffold>(s).unwrap().pane_width(1), 700);
    assert!(ui.rect(first)[2] > 0);

    // the last pane has what is left: with no share beside it, its edge would move nothing
    let (mut ui, s, _) = panes(&[view.width(280), view.width(300)], (1000, 500));
    let edge = Scaffold::set_resizable(&mut ui, s, 1, "Last");
    ui.layout();
    assert_eq!(ui.rect(edge), [0; 4]);
}
