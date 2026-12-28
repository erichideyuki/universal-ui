// SPDX-License-Identifier: MPL-2.0

//! Sorting, filtering and searching in the grid: presses, keys, fields, what is told, and the work in pieces.

use uui_core::*;
use uui_grid::*;
use uui_inputs::TextField;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};

const SIZE: (i32, i32) = (460, 300);
const NAMES: [&str; 6] = ["Bia", "ana", "Élio", "Caio", "Ana", "Davi"];

/// As many as wanted: a name, a number and a yes or no.
struct People(usize);

impl GridSource for People {
    fn rows(&self) -> usize {
        self.0
    }
    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        match column {
            0 => NAMES[row % 6].into(),
            1 => CellValue::Number((row as i64 * 7_919) % 1_000, 1),
            _ => row.is_multiple_of(2).into(),
        }
    }
}

fn columns() -> Vec<GridColumn> {
    vec![GridColumn::new("Name").width(120), GridColumn::number("Hours", 1).width(100), GridColumn::check("On").width(60)]
}

fn screen(grid: Grid) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let id = ui.add(ui.root(), grid.named("People"));
    ui.layout();
    (ui, id)
}

fn header(ui: &mut Ui, name: &str) -> (Rect, Option<bool>) {
    ui.access().iter().find(|n| n.access.role == Role::ColumnHeader && n.access.name == name).map(|n| (n.rect, n.access.sorted)).unwrap()
}

fn click(ui: &mut Ui, name: &str, mods: Mods) {
    let r = header(ui, name).0;
    let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
    ui.pointer_down(x, y, 1, Button::Main, mods);
    ui.pointer_up(x, y);
}

fn grid(ui: &Ui, id: NodeId) -> &Grid {
    ui.get::<Grid>(id).unwrap()
}

/// The rows of the source as they are shown.
fn rows(ui: &Ui, id: NodeId) -> Vec<usize> {
    let g = grid(ui, id);
    (0..g.rows()).map(|p| g.row_at(p).unwrap()).collect()
}

fn sorts(ui: &Ui, id: NodeId) -> Vec<(usize, bool)> {
    grid(ui, id).sorts().iter().map(|s| (s.column, s.ascending)).collect()
}

fn told(ui: &mut Ui) -> Vec<i32> {
    std::iter::from_fn(|| ui.poll()).filter_map(|e| if let Action::Value(n) = e.action { Some(n) } else { None }).collect()
}

const SHIFT: Mods = Mods { shift: true, ctrl: false, alt: false, meta: false };
const CTRL: Mods = Mods { shift: false, ctrl: true, alt: false, meta: false };

#[test]
fn a_press_on_a_header_sorts() {
    let (mut ui, id) = screen(Grid::new(columns(), People(6)));
    click(&mut ui, "Name", Mods::default());
    // the same without case and accents, and those that are alike as they were
    assert_eq!(rows(&ui, id), [1, 4, 0, 3, 5, 2]);
    assert_eq!((told(&mut ui), header(&mut ui, "Name").1, header(&mut ui, "Hours").1), (vec![6], Some(true), None));
    click(&mut ui, "Name", Mods::default());
    assert_eq!(rows(&ui, id), [2, 5, 3, 0, 1, 4]);
    // one at a time: Shift is only a press
    click(&mut ui, "Hours", SHIFT);
    assert_eq!(sorts(&ui, id), [(1, true)]);
    click(&mut ui, "Hours", CTRL);
    assert_eq!((sorts(&ui, id), rows(&ui, id)), (vec![], (0..6).collect()));
    // a press that ends somewhere else, and one on an edge
    let r = header(&mut ui, "Name").0;
    ui.pointer_down(r[0] + 20, r[1] + 5, 1, Button::Main, Mods::default());
    ui.pointer_up(r[0] + 20, r[3] + 40);
    ui.pointer_down(r[2], r[1] + 5, 1, Button::Main, Mods::default());
    ui.pointer_up(r[2], r[1] + 5);
    assert!(sorts(&ui, id).is_empty());
}

#[test]
fn several_columns_and_the_ones_that_do_not_sort() {
    let mut c = columns();
    c[2].sortable = false;
    let (mut ui, id) = screen(Grid::new(c, People(12)).sorting(Sorting::Multiple));
    click(&mut ui, "Name", Mods::default());
    click(&mut ui, "Hours", SHIFT);
    click(&mut ui, "Hours", SHIFT);
    assert_eq!(sorts(&ui, id), [(0, true), (1, false)]);
    let hours = |row: usize| (row * 7_919) % 1_000;
    let got = rows(&ui, id);
    assert!(got[..4].iter().all(|r| [1, 4].contains(&(r % 6))) && got[..4].is_sorted_by_key(|r| std::cmp::Reverse(hours(*r))), "{got:?}");
    click(&mut ui, "Name", SHIFT);
    assert_eq!(sorts(&ui, id), [(0, false), (1, false)], "it keeps its turn");
    click(&mut ui, "On", Mods::default());
    assert_eq!(sorts(&ui, id).len(), 2);
    click(&mut ui, "Name", CTRL);
    assert_eq!(sorts(&ui, id), [(1, false)]);
    let (mut ui, id) = screen(Grid::new(columns(), People(12)).sorting(Sorting::None));
    click(&mut ui, "Name", Mods::default());
    assert!(sorts(&ui, id).is_empty());
}

#[test]
fn the_keyboard_sorts_and_the_current_row_goes_along() {
    let (mut ui, id) = screen(Grid::new(columns(), People(6)));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    assert_eq!(grid(&ui, id).current(), Some((2, 0)));
    ui.get_mut::<Grid>(id).unwrap().set_sorts(&[Sort { column: 0, ascending: true }]);
    assert_eq!((grid(&ui, id).current(), grid(&ui, id).place_of(2)), (Some((2, 0)), Some(5)));
    press(&mut ui, Key::Up);
    assert_eq!(grid(&ui, id).current(), Some((5, 0)));
    for _ in 0..5 {
        press(&mut ui, Key::Up);
    }
    press(&mut ui, Key::Right);
    told(&mut ui);
    press(&mut ui, Key::Enter);
    assert_eq!((sorts(&ui, id), told(&mut ui)), (vec![(1, true)], vec![6]));
    press(&mut ui, Key::Space);
    assert_eq!(sorts(&ui, id), [(1, false)]);
    // for a screen reader, which presses the header
    let node = ui.access().iter().find(|n| n.access.role == Role::ColumnHeader && n.access.name == "Name").and_then(|n| n.item);
    ui.access_do(id, node, AccessAction::Activate);
    assert_eq!(sorts(&ui, id), [(0, true)]);
}

#[test]
fn many_rows_are_arranged_in_pieces() {
    const MANY: usize = 60_000;
    let (mut ui, id) = screen(Grid::new(columns(), People(MANY)));
    ui.tick(1_000);
    ui.layout();
    assert_eq!(ui.next_wake(), None);
    ui.get_mut::<Grid>(id).unwrap().set_sorts(&[Sort { column: 1, ascending: true }]);
    ui.layout();
    let mut clock = 1_000;
    let mut pieces = 0;
    while grid(&ui, id).is_arranging() {
        // what was there is still there, and the keyboard answers
        assert_eq!((grid(&ui, id).rows(), grid(&ui, id).row_at(3)), (MANY, Some(3)));
        assert!(ui.next_wake().is_some(), "it wants to go on");
        clock += 16;
        ui.tick(clock);
        ui.layout();
        pieces += 1;
        if pieces == 3 {
            // another wish in the middle: the first one is dropped
            ui.get_mut::<Grid>(id).unwrap().set_filter(Some(Filter::Column(0, Test::Contains("AN".into()))));
            ui.layout();
        }
        assert!(pieces < 1_000);
    }
    assert!(pieces > 5);
    assert_eq!((told(&mut ui), grid(&ui, id).rows()), (vec![20_000], 20_000));
    let hours = |row: usize| (row * 7_919) % 1_000;
    let got = rows(&ui, id);
    assert!(got.is_sorted_by_key(|r| (hours(*r), *r)) && got.iter().all(|r| [1, 4].contains(&(r % 6))));
    assert_eq!(ui.next_wake(), None);
    // only the filter changes: the order is there already
    ui.get_mut::<Grid>(id).unwrap().set_filter(None);
    assert_eq!((grid(&ui, id).rows(), grid(&ui, id).is_arranging()), (20_000, true));
    // no order and no filter needs no work
    ui.get_mut::<Grid>(id).unwrap().set_sorts(&[]);
    assert_eq!((grid(&ui, id).rows(), grid(&ui, id).is_arranging()), (MANY, false));
}

#[test]
fn a_second_press_only_turns_the_order_over() {
    let mut clock = 0;
    let mut run = |ui: &mut Ui, id: NodeId| {
        let from = clock;
        while grid(ui, id).is_arranging() {
            clock += 16;
            ui.tick(clock);
            ui.layout();
        }
        (clock - from) / 16
    };
    let wanted = |ascending: bool, filter: bool| {
        let mut all: Vec<usize> = (0..60_000).filter(|r| !filter || r % 2 == 0).collect();
        all.sort_by(|a, b| { let o = (a * 7_919 % 1_000).cmp(&(b * 7_919 % 1_000)); if ascending { o } else { o.reverse() } });
        all
    };
    let (mut ui, id) = screen(Grid::new(columns(), People(60_000)));
    click(&mut ui, "Hours", Mods::default());
    let first = run(&mut ui, id);
    assert_eq!(rows(&ui, id), wanted(true, false));
    click(&mut ui, "Hours", Mods::default());
    let second = run(&mut ui, id);
    assert_eq!(rows(&ui, id), wanted(false, false));
    assert!(second < first, "{second} pieces, and {first} before");
    ui.get_mut::<Grid>(id).unwrap().set_filter(Some(Filter::Column(2, Test::Is(true.into()))));
    ui.layout();
    run(&mut ui, id);
    assert_eq!(rows(&ui, id), wanted(false, true));
    click(&mut ui, "Hours", Mods::default());
    run(&mut ui, id);
    assert_eq!(rows(&ui, id), wanted(true, true));
    // other rows: nothing of before counts
    ui.get_mut::<Grid>(id).unwrap().set_filter(None);
    ui.get_mut::<Grid>(id).unwrap().set_source(People(12));
    click(&mut ui, "Hours", Mods::default());
    let hours: Vec<usize> = rows(&ui, id).iter().map(|r| r * 7_919 % 1_000).collect();
    assert!(hours.len() == 12 && hours.is_sorted_by(|a, b| a >= b), "{hours:?}");
}

/// The names and the places that are in view, as a screen reader has them.
fn seen(ui: &mut Ui) -> Vec<(u32, String)> {
    ui.access().iter().filter(|n| n.access.role == Role::Row && n.access.position.is_some()).map(|n| (n.access.position.unwrap().0, n.access.name.clone())).collect()
}

/// Goes on with the work, so many milliseconds at a time, until `stop`; false when it ended before.
fn until(ui: &mut Ui, id: NodeId, clock: &mut u32, by: u32, stop: impl Fn(&Grid) -> bool) -> bool {
    while grid(ui, id).is_arranging() {
        if stop(grid(ui, id)) {
            return true;
        }
        *clock += by;
        ui.tick(*clock);
        ui.layout();
    }
    false
}

#[test]
fn the_rows_in_view_come_before_the_end() {
    const MANY: usize = 200_000;
    let hours = |row: usize| row * 7_919 % 1_000;
    let mut wanted: Vec<usize> = (0..MANY).collect();
    wanted.sort_by_key(|r| hours(*r));
    let (mut ui, id) = screen(Grid::new(columns(), People(MANY)));
    let mut clock = 0;
    click(&mut ui, "Hours", Mods::default());
    assert!(until(&mut ui, id, &mut clock, 30, |g| g.row_at(1) != Some(1)), "before all is in order");
    let view = seen(&mut ui).len();
    assert!(view > 5 && (0..view).all(|p| grid(&ui, id).row_at(p) == Some(wanted[p])));
    let early = seen(&mut ui);
    // far away nothing is known yet, and the grid says so
    assert_eq!((grid(&ui, id).row_at(MANY / 2), grid(&ui, id).rows()), (None, MANY));
    let (x, y) = { let r = ui.rect(id); (r[0] + 50, r[1] + 80) };
    ui.wheel(x, y, 2_000_000);
    ui.layout();
    let far = seen(&mut ui);
    assert!(far[0].0 > 1_000 && far.iter().all(|r| r.1.contains("Loading")), "{far:?}");
    assert_partial_repaint(&mut ui, SIZE);
    // a press there chooses nothing, for nobody knows what it would be
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
    assert!(!std::iter::from_fn(|| ui.poll()).any(|e| matches!(e.action, Action::Select(_))));
    assert_eq!(grid(&ui, id).current(), None);
    ui.wheel(x, y, -3_000_000);
    ui.layout();
    assert_eq!(seen(&mut ui), early);
    until(&mut ui, id, &mut clock, 30, |_| false);
    assert_eq!((seen(&mut ui), rows(&ui, id)), (early, wanted));
}

#[test]
fn the_row_stays_where_it_is_on_the_screen() {
    const MANY: usize = 200_000;
    let hours = |row: usize| row * 7_919 % 1_000;
    let mut wanted: Vec<usize> = (0..MANY).collect();
    wanted.sort_by_key(|r| hours(*r));
    let place = |row: usize| wanted.iter().position(|r| *r == row).unwrap();
    let top = |ui: &mut Ui, id: NodeId, row: usize| {
        let at = grid(ui, id).place_of(row).unwrap() as u32 + 1;
        ui.access().iter().find(|n| n.access.role == Role::Row && n.access.position.is_some_and(|p| p.0 == at)).map(|n| n.rect[1])
    };
    for chosen in [Some(1_008), None] {
        let (mut ui, id) = screen(Grid::new(columns(), People(MANY)).after_sort(AfterSort::Row));
        let row = ui.env.row(Size::TableRow, TextRole::Body);
        let (x, y) = { let r = ui.rect(id); (r[0] + 50, r[1] + 80) };
        ui.wheel(x, y, 1_005 * row);
        ui.layout();
        if let Some(chosen) = chosen {
            ui.get_mut::<Grid>(id).unwrap().set_current(chosen, 0);
        }
        // without one it is the first in view
        let row = chosen.unwrap_or(1_005);
        let was = top(&mut ui, id, row).unwrap();
        let mut clock = 0;
        click(&mut ui, "Hours", Mods::default());
        assert!(until(&mut ui, id, &mut clock, 30, |g| g.row_at(1).is_none()), "its place is known before the end");
        assert_eq!((top(&mut ui, id, row), grid(&ui, id).place_of(row)), (Some(was), Some(place(row))));
        assert!(!seen(&mut ui).iter().any(|r| r.1.contains("Loading")), "and what is around it");
        if chosen.is_some() {
            assert_eq!(grid(&ui, id).current(), None, "the keyboard is on the header");
        }
        until(&mut ui, id, &mut clock, 30, |_| false);
        assert_eq!((top(&mut ui, id, row), rows(&ui, id)), (Some(was), wanted.clone()));
        // at once too, when there are few
        let (mut ui, id) = screen(Grid::new(columns(), People(600)).after_sort(AfterSort::Row));
        ui.wheel(x, y, 100 * ui.env.row(Size::TableRow, TextRole::Body));
        ui.layout();
        let was = top(&mut ui, id, 100).unwrap();
        click(&mut ui, "Hours", Mods::default());
        ui.layout();
        assert_eq!(top(&mut ui, id, 100), Some(was));
    }
}

#[test]
fn what_stays_can_be_changed() {
    let (mut ui, id) = screen(Grid::new(columns(), People(600)));
    assert_eq!(grid(&ui, id).stays(), AfterSort::Place);
    let (x, y) = { let r = ui.rect(id); (r[0] + 50, r[1] + 80) };
    ui.wheel(x, y, 100 * ui.env.row(Size::TableRow, TextRole::Body));
    ui.layout();
    let first = |ui: &mut Ui, id: NodeId| { let place = seen(ui)[0].0 as usize - 1; (place, grid(ui, id).row_at(place).unwrap()) };
    assert_eq!(first(&mut ui, id), (100, 100));
    click(&mut ui, "Hours", Mods::default());
    ui.layout();
    let (place, row) = first(&mut ui, id);
    assert!(place == 100 && row != 100, "the bar stays: {place}, {row}");
    ui.get_mut::<Grid>(id).unwrap().set_after_sort(AfterSort::Row);
    click(&mut ui, "Name", Mods::default());
    ui.layout();
    let after = first(&mut ui, id);
    assert!(after.0 != 100 && after.1 == row, "the row stays: {after:?}");
}

#[test]
fn who_scrolls_meanwhile_is_left_alone() {
    let (mut ui, id) = screen(Grid::new(columns(), People(200_000)).after_sort(AfterSort::Row));
    let (x, y) = { let r = ui.rect(id); (r[0] + 50, r[1] + 80) };
    ui.wheel(x, y, 20_000);
    ui.layout();
    click(&mut ui, "Hours", Mods::default());
    let mut clock = 0;
    until(&mut ui, id, &mut clock, 30, |_| true);
    ui.wheel(x, y, 5_000);
    ui.layout();
    let there = seen(&mut ui)[0].0;
    until(&mut ui, id, &mut clock, 30, |_| false);
    assert_eq!(seen(&mut ui)[0].0, there);
}

#[test]
fn long_work_is_told_and_short_work_is_not() {
    // a filter has no rows to show before the end
    let some = || Some(Filter::Column(1, Test::More(CellValue::Number(10, 0))));
    for (slow, told) in [(1, false), (45, true)] {
        let (mut ui, id) = screen(Grid::new(columns(), People(400_000)));
        let quiet = shot_ui(&mut ui, SIZE);
        ui.get_mut::<Grid>(id).unwrap().set_filter(some());
        ui.layout();
        let mut clock = 5_000;
        let got = until(&mut ui, id, &mut clock, slow, |g| g.progress().is_some());
        assert_eq!(got, told, "{slow}");
        if told {
            assert!((5_300..5_700).contains(&clock), "not at once: {clock}");
            assert!(shot_ui(&mut ui, SIZE) != quiet);
            assert!(ui.access().iter().any(|n| n.access.role == Role::Grid && n.access.description == "Loading"));
            assert_accessible(&mut ui);
            let mut last = 0;
            while grid(&ui, id).is_arranging() {
                let now = grid(&ui, id).progress().unwrap();
                assert!(now >= last && now <= 1000, "{last}, {now}");
                last = now;
                assert_partial_repaint(&mut ui, SIZE);
                clock += slow;
                ui.tick(clock);
                ui.layout();
            }
            assert!(last > 800, "{last}");
        }
        assert_eq!(grid(&ui, id).progress(), None);
    }
}

#[test]
fn fields_under_the_headers_filter() {
    let (mut ui, id) = screen(Grid::new(columns(), People(12)));
    let before = ui.rect(id)[3] - ui.rect(id)[1];
    let filters = FilterRow::new(&mut ui, id);
    ui.layout();
    assert!(ui.rect(id)[3] - ui.rect(id)[1] > before, "they have a row of their own");
    let field = filters.field(0).unwrap();
    let under = header(&mut ui, "Name").0;
    let r = ui.rect(field);
    assert!(r[0] >= under[0] && r[2] <= under[2] && r[1] >= under[3], "{r:?} under {under:?}");
    let type_in = |ui: &mut Ui, column: usize, text: &str| {
        ui.focus_on(filters.field(column));
        text.chars().for_each(|c| _ = ui.type_char(c));
        while let Some(e) = ui.poll() {
            assert!(filters.event(ui, &e));
        }
    };
    type_in(&mut ui, 0, "an");
    assert_eq!(rows(&ui, id), [1, 4, 7, 10]);
    type_in(&mut ui, 2, "y");
    assert_eq!(rows(&ui, id), [4, 10]);
    type_in(&mut ui, 1, ">");
    assert_eq!(rows(&ui, id), [4, 10], "not a question yet");
    type_in(&mut ui, 1, "50");
    assert_eq!(rows(&ui, id), [4], "67.6 and not 19.0");
    // the keys of a field are not of the rows, but for the one that goes down to them
    ui.key(Key::Enter, Mods::default());
    ui.key(Key::PageDown, Mods::default());
    assert_eq!((ui.focus(), grid(&ui, id).current()), (filters.field(1), None));
    ui.key(Key::Down, Mods::default());
    assert_eq!((ui.focus(), grid(&ui, id).current()), (Some(id), Some((4, 0))));
    filters.clear(&mut ui);
    assert_eq!((grid(&ui, id).rows(), ui.get::<TextField>(field).unwrap().value()), (12, ""));
    let names: Vec<String> = ui.access().iter().filter(|n| n.access.role == Role::TextField).map(|n| n.access.name.clone()).collect();
    assert_eq!(names, ["Filter Name", "Filter Hours", "Filter On"]);
    assert_accessible(&mut ui);
}

/// The bar at the foot tells the filters in words, leaves them out and takes them again, and takes them away.
#[test]
fn a_bar_tells_the_filters_and_turns_them_off() {
    let (mut ui, id) = screen(Grid::new(columns(), People(12)));
    let filters = FilterRow::new(&mut ui, id);
    let root = ui.root();
    let bar = FilterBar::new(&mut ui, root, id).with_button(&mut ui, "Customize...");
    ui.layout();
    let boxes = |ui: &mut Ui| ui.access().iter().filter(|n| n.access.role == Role::CheckBox).map(|n| (n.id, n.access.name.clone(), n.access.checked)).next().unwrap();
    assert_eq!(boxes(&mut ui).1, "No filter");
    let take = |ui: &mut Ui| {
        let mut left = 0;
        while let Some(e) = ui.poll() {
            let typed = filters.event(ui, &e);
            left += usize::from(!bar.event(ui, &e, Some(&filters)) && !typed);
        }
        ui.layout();
        left
    };
    for (column, text) in [(0, "an"), (1, "<>50")] {
        ui.focus_on(filters.field(column));
        text.chars().for_each(|c| _ = ui.type_char(c));
        take(&mut ui);
    }
    let some = rows(&ui, id);
    assert_eq!(some, [1, 4, 7, 10]);
    let (check, told, on) = boxes(&mut ui);
    assert_eq!((&*told, on), ("(Name contains \"an\") and (Hours <> 50.0)", Some(Checked::On)));
    // left out, and taken again
    uui_testkit::click(&mut ui, check);
    take(&mut ui);
    assert_eq!((grid(&ui, id).rows(), grid(&ui, id).is_filtering(), boxes(&mut ui).1), (12, false, told));
    uui_testkit::click(&mut ui, check);
    take(&mut ui);
    assert_eq!(rows(&ui, id), some);
    // the button is of the app
    uui_testkit::click(&mut ui, bar.button().unwrap());
    assert_eq!(take(&mut ui), 1);
    // taken away, with the texts of the fields
    let clear = ui.access().iter().find(|n| n.access.name == "Clear the filters").map(|n| n.id).unwrap();
    uui_testkit::click(&mut ui, clear);
    take(&mut ui);
    assert_eq!((grid(&ui, id).rows(), boxes(&mut ui).1), (12, "No filter".into()));
    assert_eq!(ui.get::<TextField>(filters.field(0).unwrap()).unwrap().value(), "");
    assert_accessible(&mut ui);
}

#[test]
fn filters_are_told_in_words() {
    let mut g = Grid::new(columns(), People(12));
    let words = Words::default();
    let of = |g: &mut Grid, f: Filter| {
        g.set_column_filter(0, Some(f));
        g.filter_text(&words)
    };
    let texts = |all: &[&str]| all.iter().map(|t| CellValue::from(t.to_string())).collect::<Vec<_>>();
    assert_eq!(of(&mut g, Filter::Column(0, Test::OneOf(texts(&["a", "b"])))), "(Name is one of \"a\", \"b\")");
    assert_eq!(of(&mut g, Filter::Column(0, Test::OneOf(texts(&["a", "b", "c", "d", "e"])))), "(Name is one of \"a\", \"b\", \"c\", 2 more)");
    assert_eq!(of(&mut g, Filter::Column(0, Test::Blank).not()), "not (Name is blank)");
    assert_eq!(of(&mut g, Filter::Any(vec![Filter::Column(0, Test::StartsWith("x".into())), Filter::Column(0, Test::Blank)])), "((Name starts with \"x\") or (Name is blank))");
    // a column that is not there
    assert_eq!(of(&mut g, Filter::Column(99, Test::Blank)), "");
}

#[test]
fn the_fields_go_along_with_their_columns() {
    let mut c: Vec<GridColumn> = (0..9).map(|i| GridColumn::new(&format!("C{i}")).width(90)).collect();
    c[0].fixed = Some(Fixed::Start);
    let (mut ui, id) = screen(Grid::new(c, People(40)));
    let filters = FilterRow::new(&mut ui, id);
    ui.layout();
    let last = filters.field(8).unwrap();
    assert!(ui.rect(last)[0] > ui.rect(id)[2], "out of view");
    ui.focus_on(filters.field(0));
    for _ in 0..8 {
        ui.key(Key::Tab, Mods::default());
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
    }
    assert_eq!(ui.focus(), Some(last));
    let (r, under) = (ui.rect(last), header(&mut ui, "C8").0);
    assert!(r[0] >= under[0] && r[2] <= under[2] && r[2] > r[0], "{r:?} under {under:?}");
    let first = ui.rect(filters.field(0).unwrap());
    assert!(first[0] >= ui.rect(id)[0] && first[2] < ui.rect(id)[0] + 92, "it stays");
}

#[test]
fn what_is_searched_is_marked() {
    let (mut ui, id) = screen(Grid::new(columns(), People(6)));
    ui.get_mut::<Grid>(id).unwrap().search("eli");
    assert_eq!(rows(&ui, id), [2]);
    let shot = shot_ui(&mut ui, SIZE);
    let mark = ui.env.style.color(ColorRole::Selection);
    assert!(shot.pixels.contains(&mark));
    assert_partial_repaint(&mut ui, SIZE);
    // numbers as they are written
    ui.get_mut::<Grid>(id).unwrap().search("91.9");
    assert_eq!(rows(&ui, id), [1]);
    ui.get_mut::<Grid>(id).unwrap().search("nobody");
    assert_eq!((grid(&ui, id).rows(), grid(&ui, id).current()), (0, None));
    ui.focus_on(Some(id));
    for key in [Key::Down, Key::Up, Key::Enter, Key::PageDown, Key::End, Key::Enter] {
        press(&mut ui, key);
        shot_ui(&mut ui, SIZE);
    }
    ui.get_mut::<Grid>(id).unwrap().search("");
    assert_eq!(grid(&ui, id).rows(), 6);
    assert!(!shot_ui(&mut ui, SIZE).pixels.contains(&mark) || grid(&ui, id).current().is_some());
}

#[test]
fn an_app_may_arrange_the_rows_itself() {
    let (mut ui, id) = screen(Grid::new(columns(), People(6)).arranged_by_app());
    click(&mut ui, "Name", Mods::default());
    assert_eq!((sorts(&ui, id), rows(&ui, id), told(&mut ui)), (vec![(0, true)], (0..6).collect(), vec![6]));
    assert_eq!(header(&mut ui, "Name").1, Some(true));
}

#[test]
fn other_rows_in_the_source() {
    let (mut ui, id) = screen(Grid::new(columns(), People(6)).sorted(0, true));
    ui.get_mut::<Grid>(id).unwrap().set_source(People(3));
    assert_eq!(rows(&ui, id), [1, 0, 2]);
    ui.get_mut::<Grid>(id).unwrap().columns_mut().clear();
    ui.get_mut::<Grid>(id).unwrap().refresh();
    shot_ui(&mut ui, SIZE);
    assert_eq!((sorts(&ui, id).len(), rows(&ui, id)), (0, vec![0, 1, 2]));
}

/// How long a million rows take, for `cargo test --release -- --ignored --nocapture`.
#[test]
#[ignore = "a measure"]
fn how_long_a_million_takes() {
    struct Many;
    impl GridSource for Many {
        fn rows(&self) -> usize {
            1_000_000
        }
        fn value(&self, row: usize, column: usize) -> CellValue<'_> {
            let n = (row as u32).wrapping_mul(2_654_435_761) >> 8;
            match column {
                0 => i64::from(n).into(),
                1 => ["Ana Lima", "Bruno Reis", "Clara Dias", "Davi Melo", "Elisa Prado"][n as usize % 5].into(),
                2 => format!("Customer {n}").into(),
                _ => format!("{:x} {row}", n.wrapping_mul(2_654_435_761)).into(),
            }
        }
    }
    for column in 0..4 {
        let mut grid = Grid::new(["Number", "Few names", "Names that start alike", "Other names"].map(GridColumn::new).into(), Many);
        let start = std::time::Instant::now();
        grid.set_sorts(&[Sort { column, ascending: true }]);
        let (mut ui, id) = screen(grid);
        let mut clock = 0;
        while ui.get::<Grid>(id).unwrap().is_arranging() {
            clock += 1;
            ui.tick(clock);
            ui.layout();
        }
        println!("{}: sorted in {} ms", ui.get::<Grid>(id).unwrap().columns()[column].title, start.elapsed().as_millis());
        let start = std::time::Instant::now();
        ui.get_mut::<Grid>(id).unwrap().set_filter(Some(Filter::Column(column, Test::Contains("77".into()))));
        ui.layout();
        while ui.get::<Grid>(id).unwrap().is_arranging() {
            clock += 1;
            ui.tick(clock);
            ui.layout();
        }
        println!("  {} rows found in {} ms", ui.get::<Grid>(id).unwrap().rows(), start.elapsed().as_millis());
    }
}
