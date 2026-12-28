// SPDX-License-Identifier: MPL-2.0

//! Several rows, rectangles of cells, and what is copied.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::*;
use uui_grid::*;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};

const SIZE: (i32, i32) = (520, 300);

/// Rows by their keys, which the app may change.
#[derive(Clone)]
struct Keyed(Rc<RefCell<Vec<u64>>>);

impl GridSource for Keyed {
    fn rows(&self) -> usize {
        self.0.borrow().len()
    }
    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        let key = self.0.borrow()[row];
        match column {
            0 => format!("N{key}").into(),
            1 => ["Oslo", "Kyoto", "Recife"][key as usize % 3].into(),
            2 => CellValue::Number(key as i64 * 125, 2),
            _ => CellValue::Bool(key.is_multiple_of(2)),
        }
    }
    fn key(&self, row: usize) -> Option<u64> {
        Some(self.0.borrow()[row])
    }
}

fn keyed(count: u64) -> Keyed {
    Keyed(Rc::new(RefCell::new((0..count).collect())))
}

fn columns() -> Vec<GridColumn> {
    vec![GridColumn::new("Name").width(120), GridColumn::new("City").width(100), GridColumn::number("Price", 2).width(100), GridColumn::check("Paid").width(80)]
}

fn screen(grid: Grid) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let id = ui.add(ui.root(), grid.named("Orders").visible_rows(8));
    ui.layout();
    (ui, id)
}

fn grid(ui: &Ui, id: NodeId) -> &Grid {
    ui.get::<Grid>(id).unwrap()
}

fn change(ui: &mut Ui, id: NodeId, f: impl FnOnce(&mut Grid)) {
    f(ui.get_mut::<Grid>(id).unwrap());
    ui.layout();
}

fn chosen(ui: &Ui, id: NodeId) -> Vec<usize> {
    grid(ui, id).chosen_rows().collect()
}

fn told(ui: &mut Ui) -> Vec<usize> {
    std::iter::from_fn(|| ui.poll()).filter_map(|e| if let Action::Select(n) = e.action { Some(n) } else { None }).collect()
}

/// The middle of the cell with this text.
fn cell(ui: &mut Ui, name: &str) -> (i32, i32) {
    let r = ui.access().iter().find(|n| n.access.role == Role::Cell && n.access.name == name).unwrap_or_else(|| panic!("no {name}")).rect;
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn click(ui: &mut Ui, name: &str, mods: Mods) {
    let (x, y) = cell(ui, name);
    ui.pointer_down(x, y, 1, Button::Main, mods);
    ui.pointer_up(x, y);
    ui.layout();
    assert_partial_repaint(ui, SIZE);
}

fn key(ui: &mut Ui, key: Key, mods: Mods) {
    assert!(ui.key(key, mods));
    ui.layout();
    assert_partial_repaint(ui, SIZE);
}

fn copied(ui: &mut Ui) -> String {
    ui.key(Key::Letter('c'), CTRL);
    ui.take_copied().expect("something was copied")
}

const NONE: Mods = Mods { shift: false, ctrl: false, alt: false, meta: false };
const SHIFT: Mods = Mods { shift: true, ..NONE };
const CTRL: Mods = Mods { ctrl: true, ..NONE };
const BOTH: Mods = Mods { shift: true, ctrl: true, ..NONE };

#[test]
fn rows_are_chosen_with_the_pointer() {
    let (mut ui, id) = screen(Grid::new(columns(), keyed(20)).selecting(Selecting::Rows));
    click(&mut ui, "N2", NONE);
    click(&mut ui, "N5", CTRL);
    assert_eq!((chosen(&ui, id), told(&mut ui)), (vec![2, 5], vec![2, 5]));
    click(&mut ui, "N3", SHIFT);
    assert_eq!(chosen(&ui, id), [3, 4, 5], "from the last one to here");
    click(&mut ui, "N1", BOTH);
    assert_eq!(chosen(&ui, id), [1, 2, 3, 4, 5]);
    click(&mut ui, "N4", CTRL);
    assert_eq!(chosen(&ui, id), [1, 2, 3, 5]);
    let marked: Vec<String> = ui.access().iter().filter(|n| n.access.role == Role::Row && n.access.selected == Some(true)).map(|n| n.access.name[..2].into()).collect();
    assert_eq!(marked, ["N1", "N2", "N3", "N5"]);
    assert_accessible(&mut ui);
    click(&mut ui, "N1", NONE);
    told(&mut ui);
    click(&mut ui, "N1", NONE);
    assert_eq!((chosen(&ui, id), told(&mut ui)), (vec![1], vec![]), "nothing changed");
}

#[test]
fn rows_are_chosen_with_the_keyboard() {
    let (mut ui, id) = screen(Grid::new(columns(), keyed(20)).selecting(Selecting::Rows));
    ui.focus_on(Some(id));
    key(&mut ui, Key::Down, NONE);
    key(&mut ui, Key::Down, NONE);
    assert_eq!(chosen(&ui, id), Vec::<usize>::new(), "the arrows only move");
    key(&mut ui, Key::Space, NONE);
    key(&mut ui, Key::Down, NONE);
    key(&mut ui, Key::Down, NONE);
    key(&mut ui, Key::Space, NONE);
    assert_eq!(chosen(&ui, id), [2, 4]);
    key(&mut ui, Key::Down, SHIFT);
    key(&mut ui, Key::Down, SHIFT);
    assert_eq!(chosen(&ui, id), [4, 5, 6]);
    key(&mut ui, Key::Up, SHIFT);
    key(&mut ui, Key::End, BOTH);
    assert_eq!(chosen(&ui, id), (4..20).collect::<Vec<_>>());
    key(&mut ui, Key::Letter('a'), CTRL);
    assert_eq!(grid(&ui, id).chosen_count(), 20);
    key(&mut ui, Key::Space, NONE);
    assert_eq!((grid(&ui, id).chosen_count(), grid(&ui, id).is_chosen(19)), (19, false));
}

#[test]
fn what_is_chosen_stays_so() {
    let source = keyed(12);
    let (mut ui, id) = screen(Grid::new(columns(), source.clone()).selecting(Selecting::Rows));
    change(&mut ui, id, |g| g.choose_rows([1, 4, 9, 50]));
    assert_eq!(chosen(&ui, id), [1, 4, 9]);
    change(&mut ui, id, |g| g.set_sorts(&[Sort { column: 0, ascending: false }]));
    change(&mut ui, id, |g| g.set_groups(&[Sort { column: 1, ascending: true }]));
    change(&mut ui, id, |g| g.set_filter(Some(Filter::Column(1, Test::Is("Oslo".into())))));
    assert_eq!(chosen(&ui, id), [1, 4, 9], "those that are not shown too");
    // Ctrl+A is of what is shown: here those of Oslo, though their group is closed
    ui.focus_on(Some(id));
    key(&mut ui, Key::Letter('a'), CTRL);
    assert_eq!(chosen(&ui, id), [0, 1, 3, 4, 6, 9]);
    change(&mut ui, id, |g| { g.set_filter(None); g.set_groups(&[]); g.set_sorts(&[]); });
    // the app puts two rows before, and takes one out: they are known by their keys, and so is the current one
    change(&mut ui, id, |g| g.set_current(6, 0));
    let mut now: Vec<u64> = vec![100, 101];
    now.extend((0..12).filter(|k| *k != 4));
    *source.0.borrow_mut() = now.clone();
    change(&mut ui, id, Grid::refresh);
    let keys = |ui: &Ui| chosen(ui, id).iter().map(|r| now[*r]).collect::<Vec<_>>();
    assert_eq!((keys(&ui), grid(&ui, id).current().map(|c| now[c.0])), (vec![0, 1, 3, 6, 9], Some(6)));
    // and in another source
    change(&mut ui, id, |g| g.set_source(keyed(7)));
    assert_eq!(chosen(&ui, id), [0, 1, 3, 6]);
    // one without keys has nothing of them
    change(&mut ui, id, |g| g.set_source(vec![vec![CellValue::from("a")]; 9]));
    assert_eq!(chosen(&ui, id), Vec::<usize>::new());
    change(&mut ui, id, |g| g.choose_rows([2, 8]));
    change(&mut ui, id, Grid::refresh);
    assert_eq!(chosen(&ui, id), [2, 8]);
}

#[test]
fn boxes_choose_with_one_finger() {
    let (mut ui, id) = screen(Grid::new(columns(), keyed(6)).selecting(Selecting::Rows).check_boxes(true));
    let all = |ui: &mut Ui| ui.access().iter().find(|n| n.access.role == Role::CheckBox).cloned().unwrap();
    assert_eq!(all(&mut ui).access.checked, Some(Checked::Off));
    let press_box = |ui: &mut Ui, name: &str| {
        let (x, y) = (all(ui).rect[0] + 4, cell(ui, name).1);
        ui.pointer_down(x, y, 1, Button::Main, NONE);
        ui.pointer_up(x, y);
        ui.layout();
        assert_partial_repaint(ui, SIZE);
    };
    press_box(&mut ui, "N1");
    press_box(&mut ui, "N3");
    assert_eq!((chosen(&ui, id), all(&mut ui).access.checked), (vec![1, 3], Some(Checked::Mixed)));
    press_box(&mut ui, "N1");
    assert_eq!(chosen(&ui, id), [3]);
    // beside the box it is a press as any other
    click(&mut ui, "N4", NONE);
    assert_eq!(chosen(&ui, id), [4]);
    let r = all(&mut ui).rect;
    for count in [6, 0] {
        ui.pointer_down(r[0] + 4, (r[1] + r[3]) / 2, 1, Button::Main, NONE);
        ui.pointer_up(r[0] + 4, (r[1] + r[3]) / 2);
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
        assert_eq!((grid(&ui, id).chosen_count(), grid(&ui, id).sorts().len()), (count, 0));
    }
    let node = all(&mut ui).item;
    assert!(ui.access_do(id, node, AccessAction::Activate));
    assert_eq!((grid(&ui, id).chosen_count(), all(&mut ui).access.checked), (6, Some(Checked::On)));
    assert_accessible(&mut ui);
    // all that is shown, and then more
    change(&mut ui, id, |g| { g.choose_rows([0, 3]); g.set_filter(Some(Filter::Column(1, Test::Is("Oslo".into())))) });
    assert_eq!(all(&mut ui).access.checked, Some(Checked::On));
    change(&mut ui, id, |g| g.set_filter(None));
    assert_eq!(all(&mut ui).access.checked, Some(Checked::Mixed));
}

#[test]
fn cells_are_chosen_as_in_a_spreadsheet() {
    let (mut ui, id) = screen(Grid::new(columns(), keyed(20)).selecting(Selecting::Cells));
    let (from, to) = (cell(&mut ui, "N1"), cell(&mut ui, "5.00"));
    ui.pointer_down(from.0, from.1, 1, Button::Main, NONE);
    ui.pointer_move(to.0, to.1 - 20);
    ui.layout();
    assert_partial_repaint(&mut ui, SIZE);
    ui.pointer_move(to.0, to.1);
    ui.pointer_up(to.0, to.1);
    ui.layout();
    assert_partial_repaint(&mut ui, SIZE);
    assert_eq!(grid(&ui, id).ranges(), [(1..=4, vec![0, 1, 2])]);
    assert_eq!(ui.access().iter().filter(|n| n.access.role == Role::Cell && n.access.selected == Some(true)).count(), 12);
    assert_accessible(&mut ui);
    assert_eq!(copied(&mut ui), "N1\tKyoto\t1.25\r\nN2\tRecife\t2.50\r\nN3\tOslo\t3.75\r\nN4\tKyoto\t5.00");
    // back over where it began, with Shift
    click(&mut ui, "N0", SHIFT);
    assert_eq!(grid(&ui, id).ranges(), [(0..=1, vec![0])]);
    // one more, away from it: nothing is between them
    click(&mut ui, "3.75", CTRL);
    assert_eq!(grid(&ui, id).ranges(), [(0..=1, vec![0]), (3..=3, vec![2])]);
    assert_eq!(copied(&mut ui), "N0\t\r\nN1\t\r\n\t3.75");
    // the keyboard: grows, and goes to the edges
    click(&mut ui, "N2", NONE);
    key(&mut ui, Key::Right, SHIFT);
    key(&mut ui, Key::Down, SHIFT);
    assert_eq!(grid(&ui, id).ranges(), [(2..=3, vec![0, 1])]);
    key(&mut ui, Key::Down, BOTH);
    key(&mut ui, Key::Right, BOTH);
    assert_eq!(grid(&ui, id).ranges(), [(2..=19, vec![0, 1, 2, 3])]);
    key(&mut ui, Key::Up, CTRL);
    assert_eq!((grid(&ui, id).ranges(), grid(&ui, id).current()), (vec![(0..=0, vec![3])], Some((0, 3))));
    key(&mut ui, Key::Letter('a'), CTRL);
    assert_eq!(grid(&ui, id).ranges(), [(0..=19, vec![0, 1, 2, 3])]);
    // other places: nothing is chosen
    change(&mut ui, id, |g| g.set_sorts(&[Sort { column: 0, ascending: false }]));
    assert!(grid(&ui, id).ranges().is_empty());
    change(&mut ui, id, |g| g.choose_range((5, 2), (1, 1)));
    assert_eq!(grid(&ui, id).ranges(), [(1..=5, vec![1, 2])]);
}

#[test]
fn a_drag_out_of_the_rows_goes_on() {
    let mut c = columns();
    c.iter_mut().for_each(|c| c.width *= 2);
    let (mut ui, id) = screen(Grid::new(c, keyed(400)).selecting(Selecting::Cells));
    let from = cell(&mut ui, "N1");
    let r = ui.rect(id);
    let mut clock = 1_000;
    ui.tick(clock);
    ui.pointer_down(from.0, from.1, 1, Button::Main, NONE);
    ui.pointer_move(from.0, r[3] + 60);
    let last = |ui: &Ui| *grid(ui, id).ranges()[0].0.end();
    let mut before = last(&ui);
    for _ in 0..5 {
        clock += 100;
        ui.tick(clock);
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
        assert!(last(&ui) > before, "it goes on by itself");
        before = last(&ui);
    }
    // sideways too
    ui.pointer_move(r[2] + 30, from.1);
    for _ in 0..4 {
        clock += 100;
        ui.tick(clock);
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
    }
    assert_eq!(grid(&ui, id).ranges()[0].1, [0, 1, 2, 3]);
    ui.pointer_up(r[2] + 30, from.1);
    before = last(&ui);
    clock += 500;
    ui.tick(clock);
    assert_eq!(last(&ui), before);
}

#[test]
fn what_is_copied() {
    // one cell, whatever can be chosen
    let (mut ui, _) = screen(Grid::new(columns(), keyed(6)));
    click(&mut ui, "2.50", NONE);
    assert_eq!(copied(&mut ui), "2.50");
    // rows in the order they are seen, with the columns that are; a closed group has its rows
    let (mut ui, id) = screen(Grid::new(columns(), keyed(7)).selecting(Selecting::Rows).sorted(0, false).grouped(1, true));
    change(&mut ui, id, |g| g.choose_rows([0, 3, 4]));
    ui.focus_on(Some(id));
    assert_eq!(copied(&mut ui), "N4\t5.00\tYes\r\nN3\t3.75\tNo\r\nN0\t0.00\tYes");
    // what would break the lines, and what a spreadsheet would work out
    let odd = ["a\tb", "two\nlines", "say \"no\"", "=1+1", "-5", "@x\t", "plain", ""];
    let rows: Vec<Vec<CellValue<'static>>> = odd.iter().map(|t| vec![(*t).into(), CellValue::Number(-5, 0)]).collect();
    let (mut ui, id) = screen(Grid::new(vec![GridColumn::new("Text"), GridColumn::new("Number")], rows).selecting(Selecting::Rows));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Down);
    ui.key(Key::Letter('a'), CTRL);
    assert_eq!(copied(&mut ui), "\"a\tb\"\t-5\r\n\"two\nlines\"\t-5\r\n\"say \"\"no\"\"\"\t-5\r\n'=1+1\t-5\r\n'-5\t-5\r\n\"'@x\t\"\t-5\r\nplain\t-5\r\n\t-5");
}

#[test]
fn cells_go_over_the_lines_of_groups() {
    let (mut ui, id) = screen(Grid::new(columns(), keyed(6)).selecting(Selecting::Cells).grouped(1, true).expanded(true));
    // two rows in each group
    change(&mut ui, id, |g| g.choose_range((1, 0), (4, 2)));
    shot_ui(&mut ui, SIZE);
    ui.focus_on(Some(id));
    assert_eq!(copied(&mut ui), "N1\t1.25\r\nN4\t5.00\r\nN0\t0.00");
    change(&mut ui, id, Grid::collapse_all);
    assert!(grid(&ui, id).ranges().is_empty());
    ui.key(Key::Letter('a'), CTRL);
    assert_eq!(copied(&mut ui), "", "only lines of groups");
}

#[test]
fn many_rows_are_copied_in_pieces() {
    let (mut ui, id) = screen(Grid::new(columns(), keyed(60_000)).selecting(Selecting::Rows));
    ui.focus_on(Some(id));
    ui.key(Key::Letter('a'), CTRL);
    ui.key(Key::Letter('c'), CTRL);
    assert!(grid(&ui, id).is_copying() && ui.take_copied().is_none());
    let (mut clock, mut told) = (5_000, false);
    while grid(&ui, id).is_copying() {
        clock += 60;
        ui.tick(clock);
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
        told |= grid(&ui, id).progress().is_some();
    }
    let text = ui.take_copied().unwrap();
    assert_eq!((told, text.lines().count(), text.lines().last()), (true, 60_000, Some("N59999\tRecife\t74,998.75\tNo")));
    assert_eq!((grid(&ui, id).progress(), grid(&ui, id).copy_text()), (None, Some(text)));
    // the rows go to other places meanwhile: it is given up, and the rows are not
    ui.key(Key::Letter('c'), CTRL);
    change(&mut ui, id, |g| g.set_sorts(&[Sort { column: 0, ascending: false }]));
    for _ in 0..200 {
        clock += 16;
        ui.tick(clock);
        ui.layout();
    }
    assert!(!grid(&ui, id).is_copying() && !grid(&ui, id).is_arranging() && ui.take_copied().is_none());
    assert_eq!(grid(&ui, id).chosen_count(), 60_000);
}

/// How long a million rows take, for `cargo test --release -- --ignored --nocapture`.
#[test]
#[ignore = "a measure"]
fn how_long_a_million_takes() {
    let (mut ui, id) = screen(Grid::new(columns(), keyed(1_000_000)).selecting(Selecting::Rows).check_boxes(true));
    ui.focus_on(Some(id));
    let mut timed = |what: &str, f: &mut dyn FnMut(&mut Ui)| {
        let start = std::time::Instant::now();
        f(&mut ui);
        println!("{what}: {} us", start.elapsed().as_micros());
    };
    timed("all", &mut |ui| _ = ui.key(Key::Letter('a'), CTRL));
    timed("one out of them", &mut |ui| _ = ui.key(Key::Space, NONE));
    timed("copied", &mut |ui| { println!("{} MB", ui.get::<Grid>(id).unwrap().copy_text().unwrap().len() >> 20) });
    timed("found again by their keys", &mut |ui| ui.get_mut::<Grid>(id).unwrap().refresh());
}
