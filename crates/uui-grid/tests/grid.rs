// SPDX-License-Identifier: MPL-2.0

//! The grid: only what is seen is asked for, columns that stay, the keyboard, and what is told and painted.

#[path = "../../uui-controls/tests/walk/mod.rs"]
mod walk;

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

use uui_core::*;
use uui_grid::*;
use uui_testkit::{Lively, Plain, assert_accessible, assert_partial_repaint, press, shot, shot_ui, ui};

const SIZE: (i32, i32) = (400, 260);

type Asked = Rc<RefCell<BTreeSet<(usize, usize)>>>;

/// Made up as it is asked, and it notes what was asked.
struct Made(usize, Asked);

impl GridSource for Made {
    fn rows(&self) -> usize {
        self.0
    }
    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        self.1.borrow_mut().insert((row, column));
        match column {
            0 => format!("Row {row}").into(),
            1 => CellValue::Number(row as i64 * 125, 2),
            2 => (row.is_multiple_of(2)).into(),
            3 => Date::from_days(row as i32).into(),
            4 if row.is_multiple_of(3) => CellValue::Pending,
            _ => format!("{row}/{column}").into(),
        }
    }
}

fn columns(n: usize) -> Vec<GridColumn> {
    let mut all = vec![GridColumn::new("Name").width(90), GridColumn::number("Price", 2).width(80), GridColumn::check("On").width(40), GridColumn::date("Day").width(90)];
    all.extend((4..n).map(|i| GridColumn::new(&format!("C{i}")).width(70)));
    all.truncate(n);
    all
}

fn screen(grid: Grid) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let id = ui.add(ui.root(), grid.named("Orders"));
    ui.layout();
    (ui, id)
}

fn fixed(mut columns: Vec<GridColumn>) -> Vec<GridColumn> {
    columns[0].fixed = Some(Fixed::Start);
    columns[4].fixed = Some(Fixed::End);
    columns
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn header(ui: &mut Ui, name: &str) -> Option<Rect> {
    ui.access().iter().find(|n| n.access.role == Role::ColumnHeader && n.access.name == name).map(|n| n.rect)
}

#[test]
fn only_the_cells_in_view_are_asked_for() {
    let asked = Asked::default();
    let (mut ui, id) = screen(Grid::new(columns(300), Made(5_000_000, asked.clone())));
    shot_ui(&mut ui, SIZE);
    assert!(asked.borrow().len() < 150, "{}", asked.borrow().len());
    ui.focus_on(Some(id));
    asked.borrow_mut().clear();
    assert!(ui.key(Key::End, Mods { ctrl: true, ..Mods::default() }));
    shot_ui(&mut ui, SIZE);
    assert_eq!(ui.get::<Grid>(id).unwrap().current(), Some((4_999_999, 299)));
    assert!(asked.borrow().contains(&(4_999_999, 299)));
    assert!(asked.borrow().len() < 150, "{}", asked.borrow().len());
    assert_accessible(&mut ui);
}

#[test]
fn columns_at_the_sides_stay() {
    let (mut ui, id) = screen(Grid::new(fixed(columns(12)), Made(100, Asked::default())));
    let (start, end) = (header(&mut ui, "Name").unwrap(), header(&mut ui, "C4").unwrap());
    assert!(header(&mut ui, "C11").is_none());
    ui.focus_on(Some(id));
    press(&mut ui, Key::Home);
    // the one at the end is the last, and the one before it comes clear of it
    press(&mut ui, Key::End);
    assert_eq!(ui.get::<Grid>(id).unwrap().current(), Some((0, 4)));
    press(&mut ui, Key::Left);
    let last = header(&mut ui, "C11").unwrap();
    assert_eq!((last[2], last[2] - last[0]), (end[0], 70));
    assert_eq!((header(&mut ui, "Name"), header(&mut ui, "C4")), (Some(start), Some(end)));
    // and back
    press(&mut ui, Key::Home);
    press(&mut ui, Key::Right);
    assert_eq!(header(&mut ui, "Price").unwrap()[0], start[2]);
    assert_accessible(&mut ui);
    // in a narrow place they would hide all the others: they scroll too
    ui.resize(190, 260);
    ui.layout();
    press(&mut ui, Key::End);
    assert_eq!(header(&mut ui, "Name"), None);
}

#[test]
fn the_keyboard_goes_from_cell_to_cell() {
    let (mut ui, id) = screen(Grid::new(columns(6), Made(50, Asked::default())));
    let at = |ui: &Ui| ui.get::<Grid>(id).unwrap().current();
    ui.focus_on(Some(id));
    assert_eq!((at(&ui), actions(&mut ui)), (Some((0, 0)), vec![]));
    for (key, cell) in [(Key::Right, (0, 1)), (Key::Down, (1, 1)), (Key::End, (1, 5)), (Key::Right, (1, 5)), (Key::Home, (1, 0)), (Key::Left, (1, 0))] {
        assert!(press(&mut ui, key));
        assert_eq!(at(&ui), Some(cell), "{key:?}");
    }
    // moving along a row chooses no other
    assert_eq!(actions(&mut ui), [Action::Select(0), Action::Select(1)]);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Click]);
    // up into the header, where a column is made wider, and back
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Up);
    assert_eq!(at(&ui), None);
    ui.key(Key::Right, Mods { shift: true, ..Mods::default() });
    assert_eq!(ui.get::<Grid>(id).unwrap().columns()[0].width, 98);
    press(&mut ui, Key::Down);
    assert_eq!(at(&ui), Some((0, 0)));
    press(&mut ui, Key::PageDown);
    assert!(at(&ui).unwrap().0 > 4);
}

#[test]
fn an_edge_is_dragged_and_fitted() {
    let (mut ui, id) = screen(Grid::new(fixed(columns(12)), Made(100, Asked::default())));
    let mut drag = |name: &str, end: bool, by: i32| {
        let r = header(&mut ui, name).unwrap();
        let (x, y) = (if end { r[2] } else { r[0] }, (r[1] + r[3]) / 2);
        ui.pointer_down(x, y, 1, Button::Main, Mods::default());
        ui.pointer_move(x + by, y);
        ui.pointer_up(x + by, y);
        let n = header(&mut ui, name).unwrap();
        n[2] - n[0]
    };
    assert_eq!(drag("Price", true, 20), 100);
    assert_eq!(drag("Price", true, -500), 24);
    // one at the end is dragged by its start
    assert_eq!(drag("C4", false, -10), 80);
    let r = header(&mut ui, "Day").unwrap();
    ui.pointer_down(r[2], r[1] + 4, 1, Button::Main, Mods::default());
    ui.pointer_up(r[2], r[1] + 4);
    actions(&mut ui);
    ui.pointer_down(r[2], r[1] + 4, 2, Button::Main, Mods::default());
    ui.pointer_up(r[2], r[1] + 4);
    assert_eq!(actions(&mut ui), [Action::Edit]);
    let day = ui.get::<Grid>(id).unwrap().columns()[3].width;
    // all of "1970-01-01" fits
    assert!(day > 60, "{day}");
}

#[test]
fn a_wider_column_brings_a_bar_and_its_height() {
    // as high as it wants: all the rows, and the bar for the columns when they do not fit
    let (mut ui, id) = screen(Grid::new(columns(4), Made(4, Asked::default())));
    let high = |ui: &Ui| ui.rect(id)[3] - ui.rect(id)[1];
    let before = high(&ui);
    let edge = header(&mut ui, "Name").unwrap();
    let y = (edge[1] + edge[3]) / 2;
    ui.pointer_down(edge[2], y, 1, Button::Main, Mods::default());
    ui.pointer_move(edge[2] + 200, y);
    ui.layout();
    assert_eq!(high(&ui), before + ui.env.size(Size::ScrollBar));
    ui.pointer_move(edge[2], y);
    ui.layout();
    assert_eq!(high(&ui), before);
}

#[test]
fn the_room_left_is_shared() {
    let widths = |ui: &mut Ui, names: [&str; 3]| names.map(|n| header(ui, n).map_or(0, |r| r[2] - r[0]));
    let grid = || vec![GridColumn::new("A").width(50), GridColumn::new("B").width(50).fill(1), GridColumn::new("C").width(50).fill(2)];
    let (mut one, id) = screen(Grid::new(grid(), Made(3, Asked::default())));
    let [a, b, c] = widths(&mut one, ["A", "B", "C"]);
    assert_eq!((a, a + b + c), (50, header(&mut one, "C").unwrap()[2] - header(&mut one, "A").unwrap()[0]));
    assert!((2 * (b - 50) - (c - 50)).abs() <= 2, "{b} {c}");
    // without shares the last one goes on
    one.get_mut::<Grid>(id).unwrap().columns_mut().iter_mut().for_each(|c| c.fill = 0);
    one.layout();
    let [x, y, z] = widths(&mut one, ["A", "B", "C"]);
    assert_eq!((x, y, x + y + z), (50, 50, a + b + c));
}

#[test]
fn what_is_told() {
    let (mut ui, _) = screen(Grid::new(columns(5), Made(9, Asked::default())));
    assert_accessible(&mut ui);
    let all = ui.access();
    let grid = all.iter().find(|n| n.access.role == Role::Grid).unwrap();
    assert_eq!(grid.access.cell, Some((9, 5)));
    let cells = |row: u32| all.iter().filter(|n| n.access.role == Role::Cell && n.access.cell.is_some_and(|c| c.0 == row)).map(|n| n.access.name.clone()).collect::<Vec<_>>();
    assert_eq!(cells(1), ["Row 0", "0.00", "Yes", "1970-01-01", "Loading"]);
    assert_eq!(cells(2), ["Row 1", "1.25", "No", "1970-01-02", "1/4"]);
}

#[test]
fn fewer_rows_and_columns_than_there_were() {
    let rows = |n: i32| (0..n).map(|i| vec![CellValue::from(i), CellValue::from("x")]).collect::<Vec<_>>();
    let (mut ui, id) = screen(Grid::new(vec![GridColumn::new("A"), GridColumn::new("B")], rows(80)));
    ui.focus_on(Some(id));
    ui.key(Key::End, Mods { ctrl: true, ..Mods::default() });
    ui.get_mut::<Grid>(id).unwrap().columns_mut().truncate(1);
    shot_ui(&mut ui, SIZE);
    assert!(press(&mut ui, Key::Down));
    let grid = ui.get_mut::<Grid>(id).unwrap();
    grid.set_source(rows(0));
    grid.refresh();
    shot_ui(&mut ui, SIZE);
    for key in [Key::Down, Key::Up, Key::End, Key::Enter, Key::Space, Key::PageDown] {
        press(&mut ui, key);
    }
    ui.get_mut::<Grid>(id).unwrap().columns_mut().clear();
    shot_ui(&mut ui, SIZE);
    assert!(!press(&mut ui, Key::Down));
}

#[test]
fn a_part_is_painted_as_the_whole() {
    for (n, sides) in [(4, false), (12, false), (12, true)] {
        let c = if sides { fixed(columns(n)) } else { columns(n) };
        let (mut ui, id) = screen(Grid::new(c, Made(100, Asked::default())));
        ui.focus_on(Some(id));
        for key in [Key::Down, Key::Right, Key::Right, Key::Right, Key::Right, Key::Right, Key::PageDown, Key::Up, Key::End, Key::Left] {
            press(&mut ui, key);
            assert_partial_repaint(&mut ui, SIZE);
        }
    }
}

#[test]
fn the_words_of_a_row_change_with_the_row() {
    // on its way from one row to another, a row has the same words whatever is painted with it
    let grid = Grid::new(columns(4), Made(100, Asked::default()));
    let mut ui = ui(Box::new(Lively::default()), Box::new(Lively::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let id = ui.add(ui.root(), grid.named("Orders"));
    ui.set_system_motion(true);
    ui.layout();
    ui.tick(100);
    ui.focus_on(Some(id));
    shot_ui(&mut ui, SIZE);
    for (n, key) in [Key::Down, Key::Down, Key::Right, Key::Up, Key::Down, Key::Left].into_iter().enumerate() {
        press(&mut ui, key);
        for step in 0..4 {
            ui.tick(100 + n as u32 * 200 + step * 30);
            // a new picture: what moves is where it is by now
            ui.take_damage();
            let whole = shot_ui(&mut ui, SIZE);
            let rows: Vec<Rect> = ui.access().iter().filter(|n| n.access.role == Role::Row).map(|n| n.rect).collect();
            assert!(rows.len() > 4);
            for r in rows {
                let r = [r[0], r[1].max(0), r[2].min(SIZE.0), r[3].min(SIZE.1)];
                let alone = shot(SIZE.0, SIZE.1, 0, |t| {
                    t.set_clip(r);
                    ui.paint(t);
                });
                let differs = (r[1]..r[3]).flat_map(|y| (r[0]..r[2]).map(move |x| (y * SIZE.0 + x) as usize)).filter(|i| whole.pixels[*i] != alone.pixels[*i]).count();
                assert_eq!(differs, 0, "after {key:?}, step {step}, the row at {r:?}");
            }
        }
    }
}

#[test]
fn a_header_that_stays_is_not_taken_for_one_that_scrolled_under_it() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let mut ui = ui(Box::new(Lively::default()), Box::new(Lively::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
        let id = ui.add(ui.root(), Grid::new(fixed(columns(12)), Made(100, Asked::default())).named("Orders"));
        ui.set_direction(direction);
        ui.set_system_motion(true);
        let mut clock = 100;
        // more than enough for all that moves
        let mut rests = |ui: &mut Ui| {
            for _ in 0..30 {
                clock += 60;
                ui.tick(clock);
                for r in ui.take_damage() {
                    shot(SIZE.0, SIZE.1, 0, |t| {
                        t.set_clip(r);
                        ui.paint(t);
                    });
                }
            }
            !ui.needs_paint()
        };
        ui.focus_on(Some(id));
        press(&mut ui, Key::Home);
        press(&mut ui, Key::Up);
        // the one that comes into view ends where those of the end start: there starts the next one, out of sight
        let on = if direction == Direction::Rtl { Key::Left } else { Key::Right };
        for _ in 0..7 {
            press(&mut ui, on);
        }
        assert!(rests(&mut ui), "{direction:?}");
        let (c8, c4) = (header(&mut ui, "C8").unwrap(), header(&mut ui, "C4").unwrap());
        assert!(c8[2] == c4[0] || c4[2] == c8[0], "{direction:?}: {c8:?} {c4:?}");
        press(&mut ui, Key::End);
        assert!(rests(&mut ui), "{direction:?}: the header of the last column never rests");
    }
}

#[test]
fn turned_over_twice_it_is_the_same() {
    for sides in [false, true] {
        walk::walk("grid", SIZE, 160, || screen(Grid::new(if sides { fixed(columns(9)) } else { columns(9) }, Made(60, Asked::default()))).0, |_| {});
    }
}
