// SPDX-License-Identifier: MPL-2.0

//! Columns that go to other places: dragging, the keyboard, columns at the sides, those that group, and what goes along.

use uui_core::*;
use uui_grid::*;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};

const SIZE: (i32, i32) = (560, 280);

fn columns() -> Vec<GridColumn> {
    ["A", "B", "C", "D", "E"].iter().map(|t| GridColumn::new(t).width(90)).collect()
}

fn rows() -> Vec<Vec<CellValue<'static>>> {
    (0..12).map(|r| (0..5).map(|c| if c == 1 { ["x", "y"][r % 2].into() } else { format!("{}{r}", char::from(b'a' + c)).into() }).collect()).collect()
}

fn screen(grid: Grid) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let id = ui.add(ui.root(), grid.named("Letters").visible_rows(6));
    ui.layout();
    (ui, id)
}

fn grid(ui: &Ui, id: NodeId) -> &Grid {
    ui.get::<Grid>(id).unwrap()
}

fn header(ui: &mut Ui, name: &str) -> Rect {
    ui.access().iter().find(|n| n.access.role == Role::ColumnHeader && n.access.name == name).unwrap_or_else(|| panic!("no {name}")).rect
}

/// The headers as they are read.
fn seen(ui: &mut Ui) -> String {
    ui.access().iter().filter(|n| n.access.role == Role::ColumnHeader).map(|n| n.access.name.clone()).collect()
}

fn middle(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn drag(ui: &mut Ui, from: (i32, i32), to: (i32, i32)) {
    ui.pointer_down(from.0, from.1, 1, Button::Main, Mods::default());
    for i in 1..=3 {
        ui.pointer_move(from.0 + (to.0 - from.0) * i / 3, from.1 + (to.1 - from.1) * i / 3);
        ui.layout();
        assert_partial_repaint(ui, SIZE);
    }
    ui.pointer_up(to.0, to.1);
    ui.layout();
    assert_partial_repaint(ui, SIZE);
}

/// Drags a header to the first or the second half of another.
fn put(ui: &mut Ui, name: &str, other: &str, after: bool) {
    let (from, to) = (middle(header(ui, name)), header(ui, other));
    drag(ui, from, (if after { to[2] - 12 } else { to[0] + 12 }, from.1));
}

fn edits(ui: &mut Ui) -> usize {
    std::iter::from_fn(|| ui.poll()).filter(|e| e.action == Action::Edit).count()
}

const MOVE: Mods = Mods { shift: true, ctrl: false, alt: true, meta: false };

#[test]
fn a_header_goes_beside_another() {
    let (mut ui, id) = screen(Grid::new(columns(), rows()));
    put(&mut ui, "A", "C", false);
    assert_eq!((seen(&mut ui), edits(&mut ui)), ("BACDE".into(), 1));
    put(&mut ui, "A", "E", true);
    assert_eq!((seen(&mut ui), edits(&mut ui)), ("BCDEA".into(), 1));
    put(&mut ui, "D", "B", false);
    assert_eq!((seen(&mut ui), grid(&ui, id).column_order()), ("DBCEA".into(), vec![3, 1, 2, 4, 0]));
    edits(&mut ui);
    // to where it is already, and on itself
    put(&mut ui, "B", "D", true);
    put(&mut ui, "B", "C", false);
    put(&mut ui, "B", "B", true);
    // out of the headers
    let from = middle(header(&mut ui, "B"));
    drag(&mut ui, from, (from.0 + 200, from.1 + 90));
    assert_eq!((seen(&mut ui), edits(&mut ui), grid(&ui, id).sorts().len()), ("DBCEA".into(), 0, 0), "and no drag sorts");
    // a value is still that of its column
    let first = ui.access().iter().filter(|n| n.access.role == Role::Cell).take(5).map(|n| n.access.name.clone()).collect::<Vec<_>>();
    assert_eq!(first, ["d0", "x", "c0", "e0", "a0"]);
    assert_accessible(&mut ui);
    // a press sorts the column that is there now
    let (x, y) = middle(header(&mut ui, "E"));
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
    assert_eq!(grid(&ui, id).sorts()[0].column, 4);
}

#[test]
fn a_mark_shows_where_it_goes() {
    let (mut ui, id) = screen(Grid::new(columns(), rows()));
    let (a, c) = (middle(header(&mut ui, "A")), header(&mut ui, "C"));
    let end = ui.rect(id)[3] - 2;
    let accent = ui.env.style.color(ColorRole::Accent);
    let line = |ui: &mut Ui, x: i32| {
        let s = shot_ui(ui, SIZE);
        // from the header to the end of the grid, inside of its border
        // but where what is dragged is over it
        let label = (a.1 + 6)..(a.1 + 48);
        (c[1]..end).filter(|y| !label.contains(y)).all(|y| s.pixels[((y * SIZE.0) + x) as usize] == accent)
    };
    ui.pointer_down(a.0, a.1, 1, Button::Main, Mods::default());
    ui.pointer_move(c[0] + 10, a.1);
    assert!(line(&mut ui, c[0]) && !line(&mut ui, c[2]));
    ui.pointer_move(c[2] - 10, a.1);
    assert!(line(&mut ui, c[2]) && !line(&mut ui, c[0]));
    assert!(ui.key(Key::Escape, Mods::default()));
    ui.pointer_up(c[2] - 10, a.1);
    ui.layout();
    assert_eq!((seen(&mut ui), grid(&ui, id).sorts().len()), ("ABCDE".into(), 0));
    assert!(!line(&mut ui, c[2]));
}

#[test]
fn columns_stay_on_their_side() {
    let mut c = columns();
    (c[0].fixed, c[1].fixed, c[4].fixed) = (Some(Fixed::Start), Some(Fixed::Start), Some(Fixed::End));
    c[3].movable = false;
    let (mut ui, id) = screen(Grid::new(c, rows()));
    put(&mut ui, "A", "C", true);
    put(&mut ui, "C", "B", false);
    put(&mut ui, "C", "E", true);
    assert_eq!(seen(&mut ui), "ABCDE");
    put(&mut ui, "A", "B", true);
    assert_eq!(seen(&mut ui), "BACDE");
    // one that does not move, beside which others go
    put(&mut ui, "D", "C", false);
    assert_eq!(seen(&mut ui), "BACDE");
    put(&mut ui, "C", "D", true);
    assert_eq!(seen(&mut ui), "BADCE");
    // a grid where none does
    let (mut ui, id2) = screen(Grid::new(columns(), rows()).movable(false));
    put(&mut ui, "A", "C", true);
    ui.focus_on(Some(id2));
    press(&mut ui, Key::Up);
    ui.key(Key::Right, MOVE);
    assert_eq!(seen(&mut ui), "ABCDE");
    assert_eq!(id, id2);
}

#[test]
fn the_keyboard_moves_a_column() {
    let mut c = columns();
    c[0].fixed = Some(Fixed::Start);
    let (mut ui, id) = screen(Grid::new(c, rows()));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Right);
    for want in ["ACBDE", "ACDBE", "ACDEB", "ACDEB"] {
        assert!(ui.key(Key::Right, MOVE));
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
        assert_eq!(seen(&mut ui), want);
    }
    for _ in 0..5 {
        ui.key(Key::Left, MOVE);
    }
    ui.layout();
    assert_eq!((seen(&mut ui), edits(&mut ui)), ("ABCDE".into(), 6), "not among those of a side");
    // the keyboard is still on it: a key without Alt changes its width
    ui.key(Key::Right, Mods { shift: true, ..Mods::default() });
    assert_eq!(grid(&ui, id).columns()[1].width, 98);
}

#[test]
fn what_groups_comes_back_where_it_is_let_go() {
    let (mut ui, id) = screen(Grid::new(columns(), rows()).group_panel(true).grouped(1, true));
    assert_eq!(seen(&mut ui), "ACDE");
    let chip = ui.access().iter().find(|n| n.access.role == Role::Button && n.access.name == "B").unwrap().rect;
    let e = header(&mut ui, "E");
    drag(&mut ui, middle(chip), (e[0] + 10, (e[1] + e[3]) / 2));
    assert_eq!((seen(&mut ui), grid(&ui, id).groups().len()), ("ACDBE".into(), 0));
    // while it groups the others move around it
    ui.get_mut::<Grid>(id).unwrap().set_groups(&[Sort { column: 1, ascending: true }]);
    ui.layout();
    put(&mut ui, "E", "A", false);
    ui.get_mut::<Grid>(id).unwrap().set_groups(&[]);
    ui.layout();
    assert_eq!(seen(&mut ui), "EACDB");
    // and a header still goes to the strip, unless it does not group
    let strip = ui.access().iter().find(|n| n.access.role == Role::ToolBar).unwrap().rect;
    ui.get_mut::<Grid>(id).unwrap().columns_mut()[2].groupable = false;
    ui.layout();
    for name in ["C", "D"] {
        let from = middle(header(&mut ui, name));
        drag(&mut ui, from, middle(strip));
    }
    assert_eq!(grid(&ui, id).groups().iter().map(|g| g.column).collect::<Vec<_>>(), [3]);
}

#[test]
fn a_header_at_the_edge_scrolls_the_columns() {
    let mut c = columns();
    c.iter_mut().for_each(|c| c.width = 200);
    c[0].fixed = Some(Fixed::Start);
    c[0].width = 100;
    let (mut ui, id) = screen(Grid::new(c, rows()));
    assert_eq!(seen(&mut ui), "ABCD");
    let (from, r) = (middle(header(&mut ui, "B")), ui.rect(id));
    let mut clock = 1_000;
    ui.tick(clock);
    ui.pointer_down(from.0, from.1, 1, Button::Main, Mods::default());
    ui.pointer_move(r[2] - 20, from.1);
    for _ in 0..60 {
        clock += 40;
        ui.tick(clock);
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
    }
    assert!(seen(&mut ui).ends_with('E'));
    ui.pointer_up(r[2] - 20, from.1);
    ui.layout();
    assert_eq!(grid(&ui, id).column_order(), [0, 2, 3, 4, 1]);
    assert_eq!(ui.next_wake(), None);
}

#[test]
fn what_goes_along_with_a_column() {
    let (mut ui, id) = screen(Grid::new(columns(), rows()).totals(vec![Summary::new(0, SummaryKind::Count)]).selecting(Selecting::Cells));
    let filters = FilterRow::new(&mut ui, id);
    ui.get_mut::<Grid>(id).unwrap().move_column(0, None);
    ui.get_mut::<Grid>(id).unwrap().move_column(3, Some(1));
    ui.layout();
    assert_eq!(seen(&mut ui), "DBCEA");
    // the fields, for the eye, for Tab and for a reader
    for (column, name) in ["A", "B", "C", "D", "E"].iter().enumerate() {
        let (field, under) = (ui.rect(filters.field(column).unwrap()), header(&mut ui, name));
        assert!(field[0] >= under[0] && field[2] <= under[2], "{name}");
    }
    let order: Vec<NodeId> = [3, 1, 2, 4, 0].iter().map(|c| filters.field(*c).unwrap()).collect();
    assert_eq!(ui.tab_order()[1..], order);
    assert_eq!(ui.access().iter().filter(|n| n.access.role == Role::TextField).map(|n| n.id).collect::<Vec<_>>(), order);
    // cells beside each other, and what is copied
    ui.get_mut::<Grid>(id).unwrap().choose_range((0, 3), (0, 2));
    assert_eq!(grid(&ui, id).copy_text().unwrap(), "d0\tx\tc0");
    ui.get_mut::<Grid>(id).unwrap().move_column(1, None);
    assert!(grid(&ui, id).ranges().is_empty(), "they are not neighbours any more");
    // kept by the app and given back, with numbers that are not there and twice the same
    ui.get_mut::<Grid>(id).unwrap().set_column_order(&[4, 9, 4, 0]);
    ui.layout();
    assert_eq!((seen(&mut ui), grid(&ui, id).column_order()), ("EABCD".into(), vec![4, 0, 1, 2, 3]));
    // a column more, and two less
    ui.get_mut::<Grid>(id).unwrap().columns_mut().push(GridColumn::new("F"));
    ui.layout();
    assert_eq!(grid(&ui, id).column_order(), [4, 0, 1, 2, 3, 5]);
    ui.get_mut::<Grid>(id).unwrap().columns_mut().truncate(3);
    shot_ui(&mut ui, SIZE);
    assert_eq!((grid(&ui, id).column_order(), seen(&mut ui)), (vec![0, 1, 2], "ABC".into()));
}
