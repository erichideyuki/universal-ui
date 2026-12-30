// SPDX-License-Identifier: MPL-2.0

//! Pictures in the rows of a list, and rows and branches that the user carries.

use std::cell::RefCell;
use std::rc::Rc;

use uui_controls::{Button as Push, Label};
use uui_core::*;
use uui_lists::*;
use uui_testkit::marks::SCALES;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, shot_ui, ui};

const ALT: Mods = Mods { alt: true, shift: false, ctrl: false, meta: false };
const CTRL: Mods = Mods { ctrl: true, shift: false, alt: false, meta: false };
const ACCENT: Rgb = 0x3060C0;

fn screen(widget: impl Widget, scale: Scale, size: (i32, i32)) -> (Ui, NodeId) {
    let size = (scale.px(size.0), scale.px(size.1));
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, Flex::column().align(Align::Stretch));
    ui.set_scale(scale);
    ui.tick(1000);
    let id = ui.add(ui.root(), widget);
    ui.set_grow(id, 1);
    ui.layout();
    ui.focus_on(Some(id));
    (ui, id)
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    core::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn row(ui: &mut Ui, name: &str) -> Rect {
    ui.access().into_iter().find(|n| matches!(n.access.role, Role::ListItem | Role::TreeItem) && n.access.name == name).unwrap_or_else(|| panic!("no {name}")).rect
}

fn mid_of(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn down(ui: &mut Ui, name: &str, mods: Mods) {
    let (x, y) = mid_of(row(ui, name));
    ui.pointer_down(x, y, 1, Button::Main, mods);
}

/// A point of a row, so many eighths of its height from its top.
fn point(ui: &mut Ui, name: &str, eighths: i32) -> (i32, i32) {
    let r = row(ui, name);
    ((r[0] + r[2]) / 2, r[1] + (r[3] - r[1]) * eighths / 8)
}

fn drag(ui: &mut Ui, from: &str, to: &str, eighths: i32) {
    down(ui, from, Mods::default());
    let (x, y) = point(ui, to, eighths);
    ui.pointer_move(x, y);
    ui.pointer_up(x, y);
}

fn said(ui: &mut Ui) -> Option<String> {
    let nodes = ui.access();
    let node = nodes.iter().find(|n| n.access.role == Role::Status)?;
    assert_eq!(node.access.live, Some(Live::Polite));
    Some(node.access.name.clone())
}

fn labels(ui: &Ui, id: NodeId) -> String {
    ui.get::<List>(id).unwrap().items().iter().map(|i| i.label.as_str()).collect()
}

fn letters(mode: SelectionMode) -> List {
    List::new(["A", "B", "C", "D", "E"]).named("Letters").mode(mode).movable()
}

fn chosen(ui: &Ui, id: NodeId) -> Vec<usize> {
    ui.get::<List>(id).unwrap().selection().iter().copied().collect()
}

fn moved(ui: &Ui, id: NodeId) -> (Vec<usize>, usize) {
    let m = ui.get::<List>(id).unwrap().moved().unwrap().clone();
    (m.rows, m.to)
}

const SIZE: (i32, i32) = (200, 160);

#[test]
fn a_row_is_dragged_to_before_another_one_at_every_scale() {
    for scale in SCALES {
        let (mut ui, id) = screen(letters(SelectionMode::Single), scale, SIZE);
        down(&mut ui, "B", Mods::default());
        assert_eq!(actions(&mut ui), [Action::Select(1)], "a press chooses at once, as in any list");
        let (x, y) = point(&mut ui, "D", 6);
        ui.pointer_move(x, y);
        assert_eq!((labels(&ui, id).as_str(), ui.cursor()), ("ABCDE", Cursor::Move), "nothing goes before it is let go");
        // the line is where D ends
        let end = row(&mut ui, "D")[3];
        let image = shot_ui(&mut ui, (scale.px(SIZE.0), scale.px(SIZE.1)));
        assert_eq!((image.at(x, end - 1), image.at(x, end)), (ACCENT, ACCENT), "{scale:?}");
        assert_partial_repaint(&mut ui, (scale.px(SIZE.0), scale.px(SIZE.1)));
        ui.pointer_up(x, y);
        assert_eq!((labels(&ui, id).as_str(), moved(&ui, id), chosen(&ui, id)), ("ACDBE", (vec![1], 3), vec![3]));
        assert_eq!((actions(&mut ui), ui.cursor()), (vec![Action::Moved], Cursor::Arrow));
        assert_eq!(said(&mut ui).as_deref(), Some("B: place 4"));
        assert_accessible(&mut ui);
        assert_partial_repaint(&mut ui, (scale.px(SIZE.0), scale.px(SIZE.1)));
    }
}

#[test]
fn what_is_asked_to_be_painted_is_all_that_changed() {
    let size = SIZE;
    // painted by what each step asks for, over what was there
    let run = |list: bool| {
        let node = |id, name: &str| TreeNode::new(id, name);
        let (mut ui, _) = if list {
            screen(letters(SelectionMode::Single), Scale::ONE, size)
        } else {
            screen(Tree::new(vec![node(1, "A").child(node(6, "F")), node(2, "B"), node(3, "C").expanded(true).child(node(4, "D")), node(5, "E")]).named("Tree").movable(), Scale::ONE, size)
        };
        let mut pixels = vec![0u32; (size.0 * size.1) as usize];
        let mut check = |ui: &mut Ui, what: &str| {
            for _ in 0..2 {
                let damage = ui.take_damage();
                let mut t = uui_render_soft::Pixels::new(&mut pixels, size.0, size.1);
                for r in damage {
                    t.set_clip(r);
                    t.fill(r, 0);
                    ui.paint(&mut t);
                }
            }
            let whole = uui_testkit::shot(size.0, size.1, 0, |t| ui.paint(t));
            let other = (0..pixels.len()).find(|i| pixels[*i] != whole.pixels[*i]).map(|i| (i as i32 % size.0, i as i32 / size.0));
            assert_eq!(other, None, "{what}, list {list}");
        };
        check(&mut ui, "first");
        down(&mut ui, "B", Mods::default());
        check(&mut ui, "down");
        for (name, eighths) in [("D", 1), ("D", 4), ("E", 7), ("A", 1), ("A", 4), ("B", 4), ("C", 7)] {
            let (x, y) = point(&mut ui, name, eighths);
            ui.pointer_move(x, y);
            check(&mut ui, name);
        }
        let (x, y) = mid_of(row(&mut ui, "D"));
        ui.pointer_move(x, y);
        ui.pointer_up(x, y);
        check(&mut ui, "up");
        for key in [Key::Up, Key::Up, Key::Left, Key::Down, Key::Right, Key::Up, Key::Left, Key::Up] {
            ui.key(key, ALT);
            check(&mut ui, &format!("{key:?}"));
        }
        assert!(actions(&mut ui).iter().filter(|a| **a == Action::Moved).count() > 3);
    };
    run(true);
    run(false);
}

#[test]
fn a_press_that_does_not_go_far_only_chooses() {
    let (mut ui, id) = screen(letters(SelectionMode::Multiple), Scale::ONE, SIZE);
    ui.get_mut::<List>(id).unwrap().select(&[0, 1, 2]);
    let (x, y) = mid_of(row(&mut ui, "B"));
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    assert_eq!(chosen(&ui, id), [0, 1, 2], "they may be about to be carried");
    ui.pointer_move(x + 3, y - 3);
    ui.pointer_up(x + 3, y - 3);
    assert_eq!((chosen(&ui, id), actions(&mut ui)), (vec![1], vec![Action::Select(1)]));
    down(&mut ui, "C", CTRL);
    assert_eq!(chosen(&ui, id), [1, 2], "one that was not chosen is, at once");
    let (x, y) = point(&mut ui, "A", 1);
    ui.pointer_move(x, y);
    ui.pointer_up(x, y);
    assert_eq!(labels(&ui, id), "BCADE", "and is carried, with the other");
}

#[test]
fn without_the_option_nothing_is_carried() {
    let (mut ui, id) = screen(List::new(["A", "B", "C"]).named("Letters"), Scale::ONE, SIZE);
    drag(&mut ui, "A", "C", 7);
    ui.key(Key::Down, ALT);
    assert_eq!((labels(&ui, id).as_str(), chosen(&ui, id)), ("ABC", vec![1]));
    assert!(!actions(&mut ui).contains(&Action::Moved));
    let (mut ui, id) = screen(Tree::new(vec![TreeNode::new(1, "A"), TreeNode::new(2, "B")]).named("Tree"), Scale::ONE, SIZE);
    drag(&mut ui, "A", "B", 7);
    ui.key(Key::Down, ALT);
    assert_eq!(ui.get::<Tree>(id).unwrap().roots()[0].label, "A");
}

#[test]
fn several_chosen_rows_go_together() {
    let (mut ui, id) = screen(letters(SelectionMode::Multiple), Scale::ONE, SIZE);
    ui.get_mut::<List>(id).unwrap().select(&[0, 2]);
    drag(&mut ui, "C", "E", 1);
    assert_eq!((labels(&ui, id).as_str(), moved(&ui, id), chosen(&ui, id)), ("BDACE", (vec![0, 2], 2), vec![2, 3]));
    assert_eq!(said(&mut ui).as_deref(), Some("A, 1 more: place 3"));
    assert_eq!(ui.get::<List>(id).unwrap().active(), Some(3), "the focus is on what was held");
    // what the app keeps goes the same way
    let mut kept = vec![10, 11, 12, 13, 14];
    ui.get::<List>(id).unwrap().moved().unwrap().apply(&mut kept);
    assert_eq!(kept, [11, 13, 10, 12, 14]);
}

#[test]
fn a_mark_does_not_change_for_being_carried() {
    let list = letters(SelectionMode::Multiple).marks(RowMark::Check, false);
    let (mut ui, id) = screen(list, Scale::ONE, SIZE);
    ui.get_mut::<List>(id).unwrap().select(&[0, 1]);
    drag(&mut ui, "E", "A", 1);
    assert_eq!((labels(&ui, id).as_str(), chosen(&ui, id)), ("EABCD", vec![1, 2]), "only the one that is held");
    assert_eq!(actions(&mut ui), [Action::Moved]);
    down(&mut ui, "E", Mods::default());
    ui.pointer_up(50, 5);
    assert_eq!((chosen(&ui, id), actions(&mut ui)), (vec![0, 1, 2], vec![Action::Select(0)]));
}

#[test]
fn escape_and_a_press_taken_away_leave_all_as_it_was() {
    let (mut ui, id) = screen(letters(SelectionMode::Single), Scale::ONE, SIZE);
    down(&mut ui, "A", Mods::default());
    let (x, y) = point(&mut ui, "D", 7);
    ui.pointer_move(x, y);
    assert!(ui.key(Key::Down, Mods::default()), "other keys wait");
    assert!(ui.key(Key::Escape, Mods::default()), "it is not for the dialog around it");
    assert_eq!(ui.cursor(), Cursor::Arrow);
    ui.pointer_move(x, y + 1);
    ui.pointer_up(x, y);
    assert_eq!((labels(&ui, id).as_str(), chosen(&ui, id)), ("ABCDE", vec![0]));
    down(&mut ui, "A", Mods::default());
    ui.pointer_move(x, y);
    ui.set_enabled(id, false);
    ui.pointer_up(x, y);
    assert_eq!(labels(&ui, id), "ABCDE");
    ui.set_enabled(id, true);
    // with other rows there is nothing to let go
    down(&mut ui, "A", Mods::default());
    ui.pointer_move(x, y);
    ui.get_mut::<List>(id).unwrap().set_items(["X", "Y"]);
    ui.pointer_up(x, y);
    assert_eq!(labels(&ui, id), "XY");
    assert!(!actions(&mut ui).contains(&Action::Moved));
}

#[test]
fn the_keyboard_carries_rows() {
    let (mut ui, id) = screen(letters(SelectionMode::Multiple), Scale::ONE, SIZE);
    ui.get_mut::<List>(id).unwrap().select(&[1]);
    for (key, now) in [(Key::Down, "ACBDE"), (Key::Up, "ABCDE"), (Key::Up, "BACDE"), (Key::Up, "BACDE"), (Key::End, "ACDEB"), (Key::Down, "ACDEB"), (Key::Home, "BACDE")] {
        assert!(ui.key(key, ALT));
        assert_eq!(labels(&ui, id), now, "{key:?}");
    }
    assert_eq!((actions(&mut ui).len(), chosen(&ui, id), said(&mut ui).as_deref()), (5, vec![0], Some("B: place 1")));
    // those apart come together
    ui.get_mut::<List>(id).unwrap().select(&[0, 3]);
    ui.key(Key::Down, ALT);
    assert_eq!((labels(&ui, id).as_str(), chosen(&ui, id)), ("ACEBD", vec![3, 4]));
    // what was said is not left among the rows
    ui.focus_on(None);
    assert_eq!(said(&mut ui), None);
}

#[test]
fn a_long_list_scrolls_while_a_row_is_held_near_its_end() {
    let rows = (0..100).map(|i| format!("Row {i}")).collect::<Vec<_>>();
    let (mut ui, id) = screen(List::new(rows.iter().map(String::as_str)).named("Rows").movable(), Scale::ONE, SIZE);
    down(&mut ui, "Row 1", Mods::default());
    ui.pointer_move(60, SIZE.1 - 2);
    let mut clock = 1000u32;
    for _ in 0..200 {
        clock += 30;
        // a hand is never still
        ui.pointer_move(60 + (clock % 60 / 30) as i32, SIZE.1 - 2);
        ui.tick(clock);
    }
    assert_partial_repaint(&mut ui, SIZE);
    ui.pointer_move(60, 80);
    let still = ui.access().iter().find(|n| n.item.is_some()).unwrap().item;
    (0..9).for_each(|i| ui.tick(clock + i * 100));
    assert_eq!(ui.access().iter().find(|n| n.item.is_some()).unwrap().item, still, "away from the edge it stands");
    ui.pointer_up(60, 80);
    let to = moved(&ui, id).1;
    assert!(to > 40, "{to}");
    assert_eq!(ui.get::<List>(id).unwrap().items()[to].label, "Row 1");
    // and back, past the edge
    let name = rows[to + 1].clone();
    down(&mut ui, &name, Mods::default());
    ui.pointer_move(60, -30);
    (1..400).for_each(|i| ui.tick(clock + 1000 + i * 60));
    ui.pointer_up(60, -30);
    assert_eq!(moved(&ui, id).1, 0);
}

fn outline() -> Tree {
    let node = |id, name: &str| TreeNode::new(id, name);
    let a = node(1, "A").expanded(true).child(node(11, "A1")).child(node(12, "A2").expanded(true).child(node(121, "A21")));
    Tree::new(vec![a, node(2, "B").child(node(21, "B1")), node(3, "C")]).named("Outline")
}

/// The tree as text: `A(A1 A2(A21)) B(B1) C`.
fn text(nodes: &[TreeNode]) -> String {
    let one = |n: &TreeNode| if n.children.is_empty() { n.label.clone() } else { format!("{}({})", n.label, text(&n.children)) };
    nodes.iter().map(one).collect::<Vec<_>>().join(" ")
}

fn tree_text(ui: &Ui, id: NodeId) -> String {
    text(ui.get::<Tree>(id).unwrap().roots())
}

#[test]
fn a_branch_is_dragged_before_after_and_into_another_one() {
    let start = "A(A1 A2(A21)) B(B1) C";
    let cases = [
        ("C", "A", 1, "C A(A1 A2(A21)) B(B1)", None, 0),
        ("C", "A1", 4, "A(A1(C) A2(A21)) B(B1)", Some(11), 0),
        ("C", "A1", 7, "A(A1 C A2(A21)) B(B1)", Some(1), 1),
        ("C", "A", 7, "A(C A1 A2(A21)) B(B1)", Some(1), 0),
        ("C", "B", 4, "A(A1 A2(A21)) B(B1 C)", Some(2), 1),
        ("A", "C", 7, "B(B1) C A(A1 A2(A21))", None, 2),
        ("A1", "A2", 4, "A(A2(A21 A1)) B(B1) C", Some(12), 1),
        // where it is, and in itself
        ("A", "A2", 4, start, None, 0),
        ("A", "B", 1, start, None, 0),
        ("A2", "A2", 7, start, None, 0),
    ];
    for scale in SCALES {
        for (from, to, eighths, now, parent, at) in cases {
            let (mut ui, id) = screen(outline().movable(), scale, (240, 200));
            drag(&mut ui, from, to, eighths);
            assert_eq!(tree_text(&ui, id), now, "{from} to {to} {eighths} at {scale:?}");
            let tree = ui.get::<Tree>(id).unwrap();
            let own = tree.selection().unwrap();
            assert_eq!(tree.moved(), (now != start).then_some(MovedNode { id: own, parent, at }));
            assert_eq!(actions(&mut ui).contains(&Action::Moved), now != start);
            // what was carried is seen where it went
            row(&mut ui, from);
            assert_accessible(&mut ui);
            assert_partial_repaint(&mut ui, (scale.px(240), scale.px(200)));
        }
    }
}

#[test]
fn to_the_left_of_the_last_of_a_branch_is_out_of_it() {
    for (x, now) in [(100, "A(A1 A2(A21 C)) B(B1)"), (22, "A(A1 A2(A21) C) B(B1)"), (3, "A(A1 A2(A21)) C B(B1)")] {
        let (mut ui, id) = screen(outline().movable(), Scale::ONE, (240, 200));
        down(&mut ui, "C", Mods::default());
        let (_, y) = point(&mut ui, "A21", 7);
        ui.pointer_move(x, y);
        ui.pointer_up(x, y);
        assert_eq!(tree_text(&ui, id), now, "at {x}");
    }
}

#[test]
fn a_closed_branch_opens_when_held_over() {
    let (mut ui, id) = screen(outline().movable(), Scale::ONE, (240, 200));
    down(&mut ui, "A1", Mods::default());
    let (x, y) = mid_of(row(&mut ui, "B"));
    ui.pointer_move(x, y);
    ui.tick(1400);
    ui.pointer_move(x + 1, y);
    assert!(!actions(&mut ui).contains(&Action::Open(true)));
    ui.tick(1700);
    assert_eq!(actions(&mut ui), [Action::Open(true)]);
    let (x, y) = point(&mut ui, "B1", 1);
    ui.pointer_move(x, y);
    ui.pointer_up(x, y);
    assert_eq!(tree_text(&ui, id), "A(A2(A21)) B(A1 B1) C");
    assert_eq!(said(&mut ui).as_deref(), Some("A1: B, place 1"));
}

#[test]
fn the_keyboard_carries_a_branch() {
    let (mut ui, id) = screen(outline().selected(12).movable(), Scale::ONE, (240, 200));
    let steps = [
        (Key::Up, "A(A2(A21) A1) B(B1) C"),
        (Key::Up, "A(A2(A21) A1) B(B1) C"),
        (Key::Down, "A(A1 A2(A21)) B(B1) C"),
        (Key::Right, "A(A1(A2(A21))) B(B1) C"),
        (Key::Left, "A(A1 A2(A21)) B(B1) C"),
        (Key::Left, "A(A1) A2(A21) B(B1) C"),
        (Key::Left, "A(A1) A2(A21) B(B1) C"),
        (Key::Down, "A(A1) B(B1) A2(A21) C"),
        (Key::Right, "A(A1) B(B1 A2(A21)) C"),
    ];
    for (key, now) in steps {
        assert!(ui.key(key, ALT));
        assert_eq!(tree_text(&ui, id), now, "{key:?}");
        assert_eq!(ui.get::<Tree>(id).unwrap().selection(), Some(12));
        assert_accessible(&mut ui);
    }
    assert_eq!(said(&mut ui).as_deref(), Some("A2: B, place 2"));
    let all = actions(&mut ui);
    assert_eq!((all.iter().filter(|a| **a == Action::Moved).count(), all.iter().filter(|a| **a == Action::Open(true)).count()), (7, 2), "{all:?}");
    // in a window from right to left the arrows turn over
    ui.set_direction(Direction::Rtl);
    ui.key(Key::Right, ALT);
    assert_eq!(tree_text(&ui, id), "A(A1) B(B1) A2(A21) C");
}

#[test]
fn the_app_forbids_places() {
    let (mut ui, id) = screen(outline().selected(3).movable_if(|to| to.parent.is_none() && to.at > 0), Scale::ONE, (240, 200));
    drag(&mut ui, "C", "A", 1);
    drag(&mut ui, "C", "B", 4);
    assert!(ui.key(Key::Right, ALT));
    assert_eq!((tree_text(&ui, id).as_str(), ui.get::<Tree>(id).unwrap().moved()), ("A(A1 A2(A21)) B(B1) C", None));
    drag(&mut ui, "C", "B", 1);
    assert_eq!(tree_text(&ui, id), "A(A1 A2(A21)) C B(B1)");
    ui.key(Key::Up, ALT);
    assert_eq!(tree_text(&ui, id), "A(A1 A2(A21)) C B(B1)");
}

/// The rows a list asked pictures for, and where.
type Asked = Rc<RefCell<Vec<(usize, Rect)>>>;

fn album(size: (i32, i32)) -> (List, Asked) {
    let asked = Asked::default();
    let notes = asked.clone();
    let paint = move |cx: &mut Paint<'_>, row: usize, r: Rect| {
        notes.borrow_mut().push((row, r));
        cx.target.fill(r, 0x00AA_0000 + row as u32);
        cx.target.fill([r[0], r[1], r[0] + 2, r[3]], 0x0000_AA00);
    };
    let names: Vec<String> = (0..1000).map(|i| format!("Page {i}")).collect();
    (List::new(names.iter().map(String::as_str)).named("Pages").pictures(size, paint), asked)
}

#[test]
fn only_pictures_in_view_are_asked_for_in_their_size() {
    for scale in SCALES {
        for below in [false, true] {
            let size = (scale.px(200), scale.px(200));
            let (list, asked) = album((64, 40));
            let (mut ui, _) = screen(if below { list.text_below() } else { list }, scale, (200, 200));
            let image = shot_ui(&mut ui, size);
            let mut seen = asked.borrow().clone();
            seen.dedup();
            assert!((3..7).contains(&seen.len()), "{seen:?}");
            for (i, r) in seen {
                assert_eq!((r[2] - r[0], r[3] - r[1]), (scale.px(64), scale.px(40)));
                let own = row(&mut ui, &format!("Page {i}"));
                assert!(r[1] > own[1] && r[3] < own[3], "{r:?} in {own:?}");
                let left = r[0] - own[0];
                assert!(if below { (left - (own[2] - r[2])).abs() <= 1 } else { left < scale.px(20) }, "{below} {r:?} in {own:?}");
                if r[3] <= size.1 {
                    assert_eq!(image.at(r[2] - 1, r[3] - 1), 0x00AA_0000 + i as u32);
                }
            }
            assert_partial_repaint(&mut ui, size);
            assert_accessible(&mut ui);
        }
    }
}

#[test]
fn a_picture_that_changed_is_all_that_is_painted() {
    let (list, asked) = album((64, 40));
    let (mut ui, id) = screen(list, Scale::ONE, (200, 200));
    shot_ui(&mut ui, (200, 200));
    ui.take_damage();
    let r = asked.borrow().iter().find(|a| a.0 == 2).unwrap().1;
    ui.get_mut::<List>(id).unwrap().picture_changed(2);
    ui.layout();
    let damage = ui.take_damage();
    let within = |d: &Rect| d[0] >= r[0] - 4 && d[1] >= r[1] - 4 && d[2] <= r[2] + 4 && d[3] <= r[3] + 4;
    assert!(!damage.is_empty() && damage.iter().all(within), "{damage:?} for {r:?}");
    // out of view there is nothing to paint
    ui.get_mut::<List>(id).unwrap().picture_changed(900);
    ui.layout();
    assert!(ui.take_damage().is_empty());
    // another change, or another list, is of all of it
    let whole = |ui: &mut Ui| {
        ui.layout();
        ui.take_damage().iter().any(|d| d[3] - d[1] >= 190)
    };
    let list = ui.get_mut::<List>(id).unwrap();
    list.picture_changed(2);
    list.select(&[3]);
    assert!(whole(&mut ui));
    *ui.get_mut::<List>(id).unwrap() = album((64, 40)).0;
    ui.get_mut::<List>(id).unwrap().picture_changed(2);
    assert!(whole(&mut ui));
}

#[test]
fn from_right_to_left_a_picture_is_not_turned_over() {
    let (list, _) = album((64, 40));
    let (mut ui, _) = screen(list, Scale::ONE, (200, 200));
    ui.set_direction(Direction::Rtl);
    let image = shot_ui(&mut ui, (200, 200));
    let own = row(&mut ui, "Page 0");
    let y = (own[1] + own[3]) / 2;
    let green: Vec<i32> = (0..200).filter(|x| image.at(*x, y) == 0x0000_AA00).collect();
    let red = (0..200).filter(|x| image.at(*x, y) == 0x00AA_0000);
    assert!(red.clone().count() == 62 && green.len() == 2 && green[1] < red.min().unwrap(), "its left edge is at the left: {green:?}");
    assert!(green[0] > 100, "it is at the side the window reads from");
}

#[test]
fn a_list_in_something_else_leaves_presses_beside_it_alone() {
    let (mut ui, list) = screen(letters(SelectionMode::Single), Scale::ONE, (200, 260));
    let root = ui.root();
    let label = ui.add(root, Label::new("Beside"));
    let button = ui.add(root, Push::new("Off"));
    ui.set_enabled(button, false);
    ui.layout();
    for id in [label, button] {
        let (x, y) = mid_of(ui.rect(id));
        ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        ui.pointer_move(60, 20);
        ui.pointer_up(60, 20);
    }
    assert_eq!(labels(&ui, list), "ABCDE");
    assert!(actions(&mut ui).is_empty());
}

#[test]
fn a_row_goes_where_the_pointer_is_when_the_list_stops_gliding() {
    let list = List::new((0..60).map(|i| format!("Row {i}")).map(|t| ListItem::new(&t))).named("Rows").movable();
    let size = (200, 200);
    let mut ui = ui(Box::new(uui_testkit::Lively::default()), Box::new(uui_testkit::Lively::default()), size, Flex::column().align(Align::Stretch));
    ui.set_system_motion(true);
    let id = ui.add(ui.root(), list);
    ui.set_grow(id, 1);
    let mut clock = 1000;
    let mut frames = |ui: &mut Ui| {
        for _ in 0..40 {
            clock += 30;
            ui.tick(clock);
            shot_ui(ui, size);
        }
    };
    frames(&mut ui);
    down(&mut ui, "Row 1", Mods::default());
    ui.pointer_move(100, 100);
    frames(&mut ui);
    assert!(ui.wheel(100, 100, 300));
    frames(&mut ui);
    let under = ui.access().into_iter().find(|n| n.access.role == Role::ListItem && n.rect[1] <= 100 && n.rect[3] > 100).unwrap();
    let under: usize = under.access.name.trim_start_matches("Row ").parse().unwrap();
    assert!(under > 8, "it scrolled");
    ui.pointer_up(100, 100);
    let to = moved(&ui, id).1;
    assert!(to.abs_diff(under) <= 1, "at {to}, over {under}");
}

#[test]
fn what_changes_under_a_press_is_not_carried_in_its_place() {
    // rows that the keyboard moves
    let (mut ui, id) = screen(letters(SelectionMode::Single), Scale::ONE, (200, 200));
    down(&mut ui, "B", Mods::default());
    ui.key(Key::Down, ALT);
    let (x, y) = point(&mut ui, "E", 7);
    ui.pointer_move(x, y);
    ui.pointer_up(x, y);
    assert_eq!(labels(&ui, id), "ACBDE");
    // a node that the app selects
    let nodes = (0..4).map(|i| TreeNode::new(i, ["A", "B", "C", "D"][i as usize])).collect();
    let (mut ui, id) = screen(Tree::new(nodes).named("Tree").movable(), Scale::ONE, (200, 200));
    down(&mut ui, "A", Mods::default());
    let (x, y) = point(&mut ui, "B", 7);
    ui.pointer_move(x, y);
    ui.get_mut::<Tree>(id).unwrap().select(Some(2));
    let (x, y) = point(&mut ui, "D", 7);
    ui.pointer_move(x, y);
    ui.pointer_up(x, y);
    assert!(ui.get::<Tree>(id).unwrap().moved().is_none());
}
