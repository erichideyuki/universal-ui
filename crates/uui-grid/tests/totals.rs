// SPDX-License-Identifier: MPL-2.0

//! Totals at the foot of the grid and in the lines of the groups.

use uui_core::*;
use uui_grid::*;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};

const SIZE: (i32, i32) = (640, 380);
const CITIES: [&str; 3] = ["Oslo", "Kyoto", "Recife"];

/// A number, a city, a year, hours that are not always there, and a day.
struct Work(usize);

fn hours(row: usize) -> Option<i64> {
    (row % 5 != 4).then_some((row as i64 * 7_919) % 1_000 - 200)
}

impl GridSource for Work {
    fn rows(&self) -> usize {
        self.0
    }
    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        assert!(row < self.0, "row {row} is not there");
        match column {
            0 => (row as i64).into(),
            1 => CITIES[row % 3].into(),
            2 => (2020 + (row / 3) as i32 % 4).into(),
            3 => hours(row).map_or(CellValue::Empty, |h| CellValue::Number(h, 1)),
            _ => Date::from_days(20_000 + (row as i32 * 37) % 500).into(),
        }
    }
}

fn columns() -> Vec<GridColumn> {
    vec![GridColumn::number("Number", 0).width(180), GridColumn::new("City").width(100), GridColumn::new("Year").width(80), GridColumn::number("Hours", 1).width(130), GridColumn::date("Day").width(120)]
}

fn screen(grid: Grid) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let id = ui.add(ui.root(), grid.named("Work").visible_rows(9));
    ui.layout();
    (ui, id)
}

fn grid(ui: &Ui, id: NodeId) -> &Grid {
    ui.get::<Grid>(id).unwrap()
}

fn change(ui: &mut Ui, id: NodeId, f: impl FnOnce(&mut Grid)) {
    f(ui.get_mut::<Grid>(id).unwrap());
    ui.layout();
    let mut clock = 0;
    while grid(ui, id).is_arranging() {
        clock += 16;
        ui.tick(clock);
        ui.layout();
        assert!(clock < 100_000);
    }
}

fn rows(ui: &mut Ui) -> Vec<String> {
    ui.access().iter().filter(|n| n.access.role == Role::Row).map(|n| n.access.name.clone()).collect()
}

fn all() -> Vec<Summary> {
    vec![Summary::new(3, SummaryKind::Sum), Summary::new(0, SummaryKind::Count), Summary::new(4, SummaryKind::Max).label("Last"), Summary::new(3, SummaryKind::Average)]
}

fn up(column: usize) -> Sort {
    Sort { column, ascending: true }
}

#[test]
fn the_foot_tells_of_the_rows_that_are_shown() {
    // hours of 0 to 4: -20.0, 71.9, 63.8, 55.7 and none
    let (mut ui, id) = screen(Grid::new(columns(), Work(5)).totals(all()));
    let foot = |ui: &mut Ui| rows(ui).pop().unwrap();
    assert_eq!(foot(&mut ui), "Number Count: 5, Hours Sum: 171.4, Hours Average: 42.85, Day Last: 2025-03-01");
    assert_eq!((grid(&ui, id).total(0), grid(&ui, id).total(3)), (CellValue::Number(1714, 1), CellValue::Number(4285, 2)));
    assert_accessible(&mut ui);
    assert_partial_repaint(&mut ui, SIZE);
    change(&mut ui, id, |g| g.set_filter(Some(Filter::Column(3, Test::More(60.into())))));
    assert!(foot(&mut ui).starts_with("Number Count: 2, Hours Sum: 135.7, Hours Average: 67.85"));
    change(&mut ui, id, |g| g.search("nothing like this"));
    assert_eq!(foot(&mut ui), "Number Count: 0, Hours Sum: 0.0");
    change(&mut ui, id, |g| { g.search(""); g.set_filter(None) });
    change(&mut ui, id, |g| g.set_source(Work(2)));
    assert!(foot(&mut ui).starts_with("Number Count: 2, Hours Sum: 51.9"));
    let high = ui.rect(id);
    change(&mut ui, id, |g| g.set_totals(vec![]));
    assert!(ui.rect(id)[3] < high[3] && rows(&mut ui).len() == 3);
}

#[test]
fn each_group_has_its_own() {
    let mut c = columns();
    // the hours start after the words
    c[0].width = 260;
    let (mut ui, id) = screen(Grid::new(c, Work(12)).group_summaries(all()).totals(all()).grouped(1, true).grouped(2, true));
    let sum = |takes: &dyn Fn(usize) -> bool| (0..12).filter(|r| takes(*r)).filter_map(hours).sum::<i64>();
    let g = grid(&ui, id);
    for (i, city) in CITIES.iter().enumerate() {
        assert_eq!(g.group_summary(&[(*city).into()], 0), CellValue::Number(sum(&|r| r % 3 == i), 1));
        assert_eq!(g.group_summary(&[(*city).into(), 2021.into()], 0), CellValue::Number(sum(&|r| r == 3 + i), if hours(3 + i).is_some() { 1 } else { 0 }));
    }
    assert_eq!((g.group_summary(&["Paris".into()], 0), g.group_summary(&["Oslo".into()], 9)), (CellValue::Empty, CellValue::Empty));
    // that of the first column is with the count; the others are cells
    let told = rows(&mut ui);
    assert!(told[1].starts_with("City: Kyoto (4, Number Count: 4), Hours Sum: ") && told[1].contains("Day Last: "), "{told:?}");
    let cells: Vec<Option<(u32, u32)>> = ui.access().iter().filter(|n| n.access.role == Role::Cell).map(|n| n.access.cell).take(3).collect();
    assert_eq!(cells, [Some((1, 1)), Some((1, 2)), Some((1, 3))]);
    assert_accessible(&mut ui);
    // one of a column that groups goes there too
    change(&mut ui, id, |g| g.set_group_summaries(vec![Summary::new(1, SummaryKind::Min).label("")]));
    assert_eq!(rows(&mut ui)[1], "City: Kyoto (4, City: Kyoto)");
    // the foot is of all, whatever is closed
    assert_eq!(grid(&ui, id).total(0), CellValue::Number(sum(&|_| true), 1));
    ui.focus_on(Some(id));
    for key in [Key::End, Key::Right, Key::Down, Key::PageDown, Key::Up, Key::Left] {
        press(&mut ui, key);
        assert_partial_repaint(&mut ui, SIZE);
    }
}

#[test]
fn many_rows_are_summed_in_pieces_as_a_plain_sum_has_them() {
    const MANY: usize = 60_000;
    let of = |rows: &mut dyn Iterator<Item = usize>| {
        let rows: Vec<usize> = rows.collect();
        let days: Vec<i32> = rows.iter().map(|r| 20_000 + (*r as i32 * 37) % 500).collect();
        (rows.len() as i64, rows.iter().filter_map(|r| hours(*r)).sum::<i64>(), days.iter().max().copied())
    };
    let day = |d: Option<i32>| d.map_or(CellValue::Empty, |d| Date::from_days(d).into());
    let (mut ui, id) = screen(Grid::new(columns(), Work(MANY)).group_summaries(all()).totals(all()));
    change(&mut ui, id, |g| g.set_groups(&[up(2), up(1)]));
    for filter in [None, Some(Filter::Column(0, Test::Less(40_001.into())))] {
        let takes = |r: usize| filter.is_none() || r < 40_001;
        change(&mut ui, id, |g| g.set_filter(filter.clone()));
        let g = grid(&ui, id);
        let (n, sum, last) = of(&mut (0..MANY).filter(|r| takes(*r)));
        assert_eq!([g.total(0), g.total(1), g.total(2)], [CellValue::Number(sum, 1), CellValue::Number(n, 0), day(last)]);
        for year in 0..4 {
            for (city, name) in CITIES.iter().enumerate() {
                let (n, sum, last) = of(&mut (0..MANY).filter(|r| takes(*r) && r / 3 % 4 == year && r % 3 == city));
                let path = [(2020 + year as i32).into(), (*name).into()];
                assert_eq!([0, 1, 2].map(|i| g.group_summary(&path, i)), [CellValue::Number(sum, 1), CellValue::Number(n, 0), day(last)]);
            }
            let (n, sum, last) = of(&mut (0..MANY).filter(|r| takes(*r) && r / 3 % 4 == year));
            assert_eq!([0, 1, 2].map(|i| g.group_summary(&[(2020 + year as i32).into()], i)), [CellValue::Number(sum, 1), CellValue::Number(n, 0), day(last)]);
        }
    }
    // another order alone does not read them again: they are there at once
    let before = grid(&ui, id).total(0).into_owned();
    ui.get_mut::<Grid>(id).unwrap().set_groups(&[]);
    assert_eq!(grid(&ui, id).total(0), before);
}

#[test]
fn totals_go_along_with_their_columns() {
    // wider than the window, with columns that stay
    let mut c = columns();
    c.iter_mut().for_each(|c| c.width *= 2);
    c[0].fixed = Some(Fixed::Start);
    c[4].fixed = Some(Fixed::End);
    c[0].width = 120;
    c[4].width = 120;
    let (mut ui, id) = screen(Grid::new(c, Work(60)).group_summaries(all()).totals(all()).group_panel(true));
    for groups in [&[][..], &[up(1)]] {
        change(&mut ui, id, |g| g.set_groups(groups));
        ui.focus_on(Some(id));
        for key in [Key::Right, Key::Right, Key::Right, Key::Right, Key::Down, Key::End, Key::Home] {
            press(&mut ui, key);
            assert_partial_repaint(&mut ui, SIZE);
            assert_accessible(&mut ui);
        }
        let r = ui.rect(id);
        // the bar for the columns, under the totals
        ui.pointer_down(r[0] + 40, r[3] - 6, 1, Button::Main, Mods::default());
        ui.pointer_move(r[0] + 160, r[3] - 6);
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
        ui.pointer_up(r[0] + 160, r[3] - 6);
        ui.wheel(r[0] + 60, r[1] + 120, 100);
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
    }
}

#[test]
fn a_column_is_made_as_wide_as_its_total() {
    let mut c = columns();
    c[3].width = 40;
    let (mut ui, id) = screen(Grid::new(c, Work(5)).totals(vec![Summary::new(3, SummaryKind::Sum).label("All the hours of the week")]));
    let r = ui.access().iter().find(|n| n.access.role == Role::ColumnHeader && n.access.name == "Hours").unwrap().rect;
    let y = (r[1] + r[3]) / 2;
    ui.pointer_down(r[2], y, 1, Button::Main, Mods::default());
    ui.pointer_up(r[2], y);
    ui.pointer_down(r[2], y, 2, Button::Main, Mods::default());
    ui.pointer_up(r[2], y);
    ui.layout();
    assert!(grid(&ui, id).columns()[3].width > 120, "{}", grid(&ui, id).columns()[3].width);
    // columns that go away, and one that never was
    change(&mut ui, id, |g| g.set_totals(vec![Summary::new(9, SummaryKind::Max), Summary::new(4, SummaryKind::Min)]));
    change(&mut ui, id, |g| { g.columns_mut().truncate(2); });
    shot_ui(&mut ui, SIZE);
    change(&mut ui, id, |g| g.refresh());
    shot_ui(&mut ui, SIZE);
}

#[test]
fn a_total_with_no_room_under_its_column_goes_with_the_words() {
    let mut c = columns();
    c[0].width = 60;
    let summaries = vec![Summary::new(2, SummaryKind::Max), Summary::new(4, SummaryKind::Max)];
    let (mut ui, id) = screen(Grid::new(c, Work(12)).group_summaries(summaries).grouped(1, true));
    // the year starts where the words are; the day does not
    let told = rows(&mut ui);
    assert!(told[1..].iter().all(|t| t.contains("(4, Year Max: 2023), Day Max: ")), "{told:?}");
    assert_partial_repaint(&mut ui, SIZE);
    change(&mut ui, id, |g| g.columns_mut()[0].width = 300);
    assert!(rows(&mut ui)[1].contains("(4), Year Max: 2023, Day Max: "));
}

/// How long a million rows take, for `cargo test --release -- --ignored --nocapture`.
#[test]
#[ignore = "a measure"]
fn how_long_a_million_takes() {
    let (mut ui, id) = screen(Grid::new(columns(), Work(1_000_000)));
    let mut timed = |what: &str, f: &dyn Fn(&mut Grid)| {
        let start = std::time::Instant::now();
        change(&mut ui, id, f);
        println!("{what}: {} ms", start.elapsed().as_millis());
    };
    timed("four totals", &|g| g.set_totals(all()));
    timed("in groups", &|g| g.set_groups(&[up(1)]));
    timed("no groups", &|g| g.set_groups(&[]));
    timed("four for each group", &|g| g.set_group_summaries(all()));
    timed("in groups", &|g| g.set_groups(&[up(1)]));
    timed("two levels", &|g| g.set_groups(&[up(1), up(2)]));
    timed("a group for each row", &|g| g.set_groups(&[up(0)]));
}
