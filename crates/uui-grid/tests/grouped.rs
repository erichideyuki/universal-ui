// SPDX-License-Identifier: MPL-2.0

//! The rows in groups: dragging, keys, what opens and closes, what is told, and the work in pieces.

use uui_core::*;
use uui_grid::*;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};

const SIZE: (i32, i32) = (560, 420);
const CITIES: [&str; 4] = ["Oslo", "Kyoto", "oslo", ""];

/// A name, a city, a year and a number.
struct People(usize);

impl GridSource for People {
    fn rows(&self) -> usize {
        self.0
    }
    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        assert!(row < self.0, "row {row} is not there");
        match column {
            0 => format!("Name {row}").into(),
            1 => match CITIES[row % 4] {
                "" => CellValue::Empty,
                city => city.into(),
            },
            2 => (2020 + (row / 4) as i32 % 3).into(),
            _ => CellValue::Number((row as i64 * 7_919) % 1_000, 1),
        }
    }
}

fn columns() -> Vec<GridColumn> {
    vec![GridColumn::new("Name").width(120), GridColumn::new("City").width(100), GridColumn::new("Year").width(90), GridColumn::number("Hours", 1).width(90)]
}

fn screen(grid: Grid) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let id = ui.add(ui.root(), grid.named("People").visible_rows(12));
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

fn columns_of(ui: &Ui, id: NodeId) -> Vec<(usize, bool)> {
    grid(ui, id).groups().iter().map(|g| (g.column, g.ascending)).collect()
}

fn at(ui: &mut Ui, role: Role, name: &str) -> (i32, i32) {
    let all = ui.access();
    let r = all.iter().find(|n| n.access.role == role && n.access.name.starts_with(name)).unwrap_or_else(|| panic!("no {role:?} {name}")).rect;
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn headers(ui: &mut Ui) -> Vec<String> {
    ui.access().iter().filter(|n| n.access.role == Role::ColumnHeader).map(|n| n.access.name.clone()).collect()
}

/// The rows in view, as a screen reader has them; those of a group with a mark for open or closed.
fn lines(ui: &mut Ui) -> Vec<String> {
    ui.access().iter().filter(|n| n.access.role == Role::Row && n.access.position.is_some()).map(|n| {
        let mark = match n.access.expanded {
            Some(true) => "- ",
            Some(false) => "+ ",
            None => "",
        };
        format!("{}{mark}{}", " ".repeat(n.access.level.unwrap_or(1) as usize - 1), n.access.name)
    }).collect()
}

fn drag(ui: &mut Ui, from: (i32, i32), to: (i32, i32)) {
    ui.pointer_down(from.0, from.1, 1, Button::Main, Mods::default());
    for i in 1..=4 {
        ui.pointer_move(from.0 + (to.0 - from.0) * i / 4, from.1 + (to.1 - from.1) * i / 4);
        ui.layout();
        assert_partial_repaint(ui, SIZE);
    }
    ui.pointer_up(to.0, to.1);
    ui.layout();
    assert_partial_repaint(ui, SIZE);
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    std::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

const CTRL: Mods = Mods { shift: false, ctrl: true, alt: false, meta: false };

#[test]
fn a_header_is_dragged_to_group_and_out_again() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).group_panel(true));
    let strip = at(&mut ui, Role::ToolBar, "Grouping");
    let city = at(&mut ui, Role::ColumnHeader, "City");
    drag(&mut ui, city, strip);
    assert_eq!((columns_of(&ui, id), grid(&ui, id).sorts().len()), (vec![(1, true)], 0), "a drag does not sort");
    assert_eq!(headers(&mut ui), ["Name", "Year", "Hours"]);
    // no value first, and without case
    assert_eq!(lines(&mut ui), ["+ City: (Blank) (2)", "+ City: Kyoto (2)", "+ City: Oslo (4)"]);
    assert_eq!(actions(&mut ui), [Action::Value(8)]);
    assert_accessible(&mut ui);
    // inside of it, and then outside: before the middle of the other
    let year = at(&mut ui, Role::ColumnHeader, "Year");
    drag(&mut ui, year, (strip.0 + 200, strip.1));
    assert_eq!(columns_of(&ui, id), [(1, true), (2, true)]);
    let (city, year) = (at(&mut ui, Role::Button, "City"), at(&mut ui, Role::Button, "Year"));
    assert!(city.0 < year.0);
    drag(&mut ui, year, (city.0 - 30, city.1));
    assert_eq!(columns_of(&ui, id), [(2, true), (1, true)]);
    assert_eq!(lines(&mut ui), ["+ Year: 2020 (4)", "+ Year: 2021 (4)"]);
    // out of the strip
    let year = at(&mut ui, Role::Button, "Year");
    drag(&mut ui, year, (year.0, year.1 + 40));
    assert_eq!(columns_of(&ui, id), [(1, true)]);
    // out of the grid nothing happens, and a drag that is not to the strip neither
    let city = at(&mut ui, Role::Button, "City");
    drag(&mut ui, city, (city.0, SIZE.1 + 50));
    let year = at(&mut ui, Role::ColumnHeader, "Year");
    drag(&mut ui, year, (year.0, year.1 + 30));
    assert_eq!((columns_of(&ui, id), grid(&ui, id).sorts().len()), (vec![(1, true)], 0));
}

#[test]
fn a_drag_can_be_given_up() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).group_panel(true));
    let quiet = shot_ui(&mut ui, SIZE);
    let (city, strip) = (at(&mut ui, Role::ColumnHeader, "City"), at(&mut ui, Role::ToolBar, "Grouping"));
    ui.pointer_down(city.0, city.1, 1, Button::Main, Mods::default());
    ui.pointer_move(strip.0, strip.1);
    assert!(shot_ui(&mut ui, SIZE) != quiet);
    assert!(ui.key(Key::Escape, Mods::default()));
    ui.pointer_up(strip.0, strip.1);
    ui.layout();
    assert_eq!((columns_of(&ui, id), grid(&ui, id).sorts().len()), (vec![], 0));
    // a small move is still a press
    ui.pointer_down(city.0, city.1, 1, Button::Main, Mods::default());
    ui.pointer_move(city.0 + 2, city.1 + 1);
    ui.pointer_up(city.0 + 2, city.1 + 1);
    assert_eq!(grid(&ui, id).sorts().len(), 1);
    // a column that does not group, and a grid without the strip
    let mut some = columns();
    some[1].groupable = false;
    for g in [Grid::new(some, People(8)).group_panel(true), Grid::new(columns(), People(8))] {
        let (mut ui, id) = screen(g);
        let city = at(&mut ui, Role::ColumnHeader, "City");
        drag(&mut ui, city, strip);
        ui.focus_on(Some(id));
        // the press left the keyboard on that header
        ui.key(Key::Letter('g'), CTRL);
        assert_eq!(columns_of(&ui, id), []);
    }
}

#[test]
fn a_press_in_the_strip_turns_the_groups_over_and_the_mark_takes_them_away() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).group_panel(true).grouped(1, true).grouped(2, true));
    let r = ui.access().iter().find(|n| n.access.role == Role::Button && n.access.name == "City").unwrap().rect;
    let click = |ui: &mut Ui, x: i32| {
        ui.pointer_down(x, (r[1] + r[3]) / 2, 1, Button::Main, Mods::default());
        ui.pointer_up(x, (r[1] + r[3]) / 2);
        ui.layout();
    };
    click(&mut ui, r[0] + 10);
    assert_eq!(columns_of(&ui, id), [(1, false), (2, true)]);
    assert_eq!(lines(&mut ui)[0], "+ City: Oslo (4)");
    assert_partial_repaint(&mut ui, SIZE);
    click(&mut ui, r[2] - 10);
    assert_eq!(columns_of(&ui, id), [(2, true)]);
}

#[test]
fn groups_open_and_close() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).grouped(1, true).grouped(2, false).sorted(3, false));
    let (x, y) = at(&mut ui, Role::Row, "City: Oslo");
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
    // the second press of a double click
    ui.pointer_down(x, y, 2, Button::Main, Mods::default());
    ui.pointer_up(x, y);
    ui.layout();
    assert_eq!(lines(&mut ui), ["+ City: (Blank) (2)", "+ City: Kyoto (2)", "- City: Oslo (4)", " + Year: 2021 (2)", " + Year: 2020 (2)"]);
    assert_eq!(actions(&mut ui), [Action::Open(true)]);
    assert_partial_repaint(&mut ui, SIZE);
    change(&mut ui, id, |g| g.set_expanded(&["OSLO".into(), 2021.into()], true));
    // 6 and 4: 514 and 676 tenths
    assert_eq!(lines(&mut ui)[3..], [" - Year: 2021 (2)", "  Name 4, 67.6", "  Name 6, 51.4", " + Year: 2020 (2)"]);
    assert!(grid(&ui, id).is_expanded(&["Oslo".into()]) && !grid(&ui, id).is_expanded(&["Kyoto".into()]));
    assert_eq!((grid(&ui, id).rows(), grid(&ui, id).lines_count(), grid(&ui, id).row_at(4), grid(&ui, id).row_at(3)), (8, 7, Some(4), None));
    assert_eq!((grid(&ui, id).place_of(6), grid(&ui, id).place_of(0)), (Some(5), None));
    assert_accessible(&mut ui);
    // they stay so with another order, another filter and other rows
    change(&mut ui, id, |g| g.set_sorts(&[Sort { column: 1, ascending: false }]));
    assert_eq!(lines(&mut ui)[..3], ["- City: Oslo (4)", " - Year: 2021 (2)", "  Name 4, 67.6"].map(|l| l.to_string()));
    change(&mut ui, id, |g| g.set_filter(Some(Filter::Column(1, Test::Contains("yo".into())))));
    assert_eq!(lines(&mut ui), ["+ City: Kyoto (2)"]);
    change(&mut ui, id, |g| g.set_filter(None));
    change(&mut ui, id, |g| g.set_source(People(4)));
    assert_eq!(lines(&mut ui)[..2], ["- City: Oslo (2)", " + Year: 2020 (2)"].map(|l| l.to_string()));
    change(&mut ui, id, |g| g.set_source(People(8)));
    assert_eq!(lines(&mut ui)[1], " - Year: 2021 (2)");
    // with the outer one still the same, and then not
    change(&mut ui, id, |g| g.set_groups(&[Sort { column: 1, ascending: true }, Sort { column: 0, ascending: true }]));
    assert_eq!(lines(&mut ui)[2..4], ["- City: Oslo (4)", " + Name: Name 0 (1)"].map(|l| l.to_string()));
    change(&mut ui, id, |g| g.expand_all());
    assert_eq!(grid(&ui, id).lines_count(), 3 + 8 + 8);
    change(&mut ui, id, |g| g.set_expanded(&["Kyoto".into()], false));
    assert_eq!(grid(&ui, id).lines_count(), 3 + 6 + 6);
    change(&mut ui, id, |g| g.collapse_all());
    assert_eq!(lines(&mut ui).len(), 3);
    change(&mut ui, id, |g| g.set_groups(&[]));
    assert_eq!((lines(&mut ui).len(), headers(&mut ui).len()), (8, 4));
}

#[test]
fn the_keyboard_goes_through_the_groups() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).group_panel(true));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Right);
    assert!(ui.key(Key::Letter('g'), CTRL));
    ui.layout();
    assert_eq!((columns_of(&ui, id), headers(&mut ui)), (vec![(1, true)], vec!["Name".into(), "Year".into(), "Hours".into()]));
    actions(&mut ui);
    let focused = |ui: &mut Ui| {
        let all = ui.access();
        let active = all.iter().find(|n| n.focused).and_then(|n| n.access.active_item);
        all.iter().find(|n| n.item.is_some() && n.item == active).map(|n| n.access.name.clone()).unwrap()
    };
    press(&mut ui, Key::Down);
    assert_eq!((focused(&mut ui), grid(&ui, id).current()), ("City: (Blank) (2)".into(), None));
    // to the group, into it, to its first row, and back out
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Right);
    assert_eq!(lines(&mut ui)[1..4], ["- City: Kyoto (2)", " Name 1, 2020, 791.9", " Name 5, 2021, 595.0"].map(|l| l.to_string()).map(|l| l.replace("791.9", "91.9").replace("595.0", "59.5")));
    press(&mut ui, Key::Right);
    assert_eq!((focused(&mut ui), grid(&ui, id).current()), ("Name 1".into(), Some((1, 0))));
    press(&mut ui, Key::Up);
    assert_eq!(focused(&mut ui), "City: Kyoto (2)");
    press(&mut ui, Key::Left);
    assert_eq!((lines(&mut ui).len(), focused(&mut ui)), (3, "City: Kyoto (2)".into()));
    // Enter and Space do both
    press(&mut ui, Key::Enter);
    press(&mut ui, Key::Space);
    assert_eq!(actions(&mut ui).iter().filter(|a| matches!(a, Action::Open(_))).count(), 4);
    // the strip: a second column, to the front, turned over, and taken out
    change(&mut ui, id, |g| g.set_groups(&[Sort { column: 1, ascending: true }, Sort { column: 2, ascending: true }]));
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Up);
    assert_eq!(focused(&mut ui), "City");
    press(&mut ui, Key::Right);
    assert_eq!(focused(&mut ui), "Year");
    assert!(ui.key(Key::Left, CTRL));
    assert_eq!((columns_of(&ui, id), focused(&mut ui)), (vec![(2, true), (1, true)], "Year".into()));
    press(&mut ui, Key::Enter);
    assert_eq!(columns_of(&ui, id), [(2, false), (1, true)]);
    press(&mut ui, Key::Delete);
    assert_eq!((columns_of(&ui, id), focused(&mut ui)), (vec![(1, true)], "City".into()));
    assert_accessible(&mut ui);
    press(&mut ui, Key::Delete);
    assert_eq!((columns_of(&ui, id), focused(&mut ui)), (vec![], "City".into()));
    assert_eq!(headers(&mut ui).len(), 4);
}

#[test]
fn the_current_row_waits_in_its_group() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).grouped(1, true).expanded(true));
    change(&mut ui, id, |g| g.set_current(5, 0));
    assert_eq!(grid(&ui, id).current(), Some((5, 0)));
    let chosen = |ui: &mut Ui| ui.access().iter().filter(|n| n.access.selected == Some(true)).map(|n| n.access.name.clone()).collect::<Vec<_>>();
    change(&mut ui, id, |g| g.set_expanded(&["Kyoto".into()], false));
    assert_eq!((grid(&ui, id).current(), chosen(&mut ui).len()), (None, 0));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Right);
    assert_eq!(chosen(&mut ui), ["Name 5, 2021, 59.5"], "the keyboard was on the line of the group, and it opened");
    // and with another order of all
    change(&mut ui, id, |g| g.collapse_all());
    change(&mut ui, id, |g| g.set_sorts(&[Sort { column: 0, ascending: false }]));
    change(&mut ui, id, |g| g.set_groups(&[]));
    assert_eq!(chosen(&mut ui), ["Name 5, Kyoto, 2021, 59.5"]);
}

#[test]
fn assistive_technology_opens_a_group() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).group_panel(true).grouped(1, true));
    let item = |ui: &mut Ui, role: Role, name: &str| ui.access().iter().find(|n| n.access.role == role && n.access.name.starts_with(name)).unwrap().item;
    let oslo = item(&mut ui, Role::Row, "City: Oslo");
    for (action, count) in [(AccessAction::Expand, 7), (AccessAction::Expand, 7), (AccessAction::Collapse, 3), (AccessAction::Activate, 7)] {
        assert!(ui.access_do(id, oslo, action));
        assert_eq!(lines(&mut ui).len(), count, "{action:?}");
    }
    let city = item(&mut ui, Role::Button, "City");
    assert!(ui.access_do(id, city, AccessAction::Focus) && ui.access_do(id, city, AccessAction::Activate));
    assert_eq!(columns_of(&ui, id), [(1, false)]);
}

#[test]
fn many_rows_are_grouped_in_pieces() {
    const MANY: usize = 100_000;
    let (mut ui, id) = screen(Grid::new(columns(), People(MANY)).group_panel(true));
    let run = |ui: &mut Ui| {
        ui.layout();
        let mut clock = 0;
        while grid(ui, id).is_arranging() {
            clock += 16;
            ui.tick(clock);
            ui.layout();
            assert!(clock < 100_000);
        }
    };
    // the same as a plain look at all the rows
    let check = |ui: &Ui, by: &[usize], rest: &dyn Fn(usize) -> usize, takes: &dyn Fn(usize) -> bool| {
        let source = People(MANY);
        let key = |row: usize, column: usize| match (column, source.value(row, column)) {
            (1, CellValue::Text(t)) => t.to_lowercase(),
            (1, _) => String::new(),
            (_, CellValue::Number(n, _)) => n.to_string(),
            _ => panic!(),
        };
        let mut all: Vec<(Vec<String>, usize, usize)> = (0..MANY).filter(|r| takes(*r)).map(|r| (by.iter().map(|c| key(r, *c)).collect(), rest(r), r)).collect();
        all.sort();
        let mut want = Vec::new();
        for (i, (path, _, row)) in all.iter().enumerate() {
            let same = if i == 0 { 0 } else { path.iter().zip(&all[i - 1].0).take_while(|(a, b)| a == b).count() };
            want.extend((same..path.len()).map(|_| None));
            want.push(Some(*row));
        }
        let g = grid(ui, id);
        assert_eq!(g.lines_count(), want.len());
        assert!((0..want.len()).all(|p| g.row_at(p) == want[p]));
    };
    let year = |row: usize| 2020 + row / 4 % 3;
    let (every, as_it_is) = (|_: usize| true, |_: usize| 0);
    change(&mut ui, id, |g| g.expand_all());
    change(&mut ui, id, |g| g.set_groups(&[Sort { column: 1, ascending: true }]));
    assert!(grid(&ui, id).is_arranging());
    assert_eq!((headers(&mut ui).len(), grid(&ui, id).row_at(3)), (4, Some(3)), "what was there stays until all is done");
    run(&mut ui);
    check(&ui, &[1], &as_it_is, &every);
    change(&mut ui, id, |g| g.set_groups(&[Sort { column: 2, ascending: true }, Sort { column: 1, ascending: true }]));
    run(&mut ui);
    check(&ui, &[2, 1], &as_it_is, &every);
    change(&mut ui, id, |g| g.set_sorts(&[Sort { column: 3, ascending: true }]));
    run(&mut ui);
    let hours = |row: usize| row * 7_919 % 1_000;
    check(&ui, &[2, 1], &hours, &every);
    change(&mut ui, id, |g| g.set_filter(Some(Filter::Column(2, Test::Is(2021.into())))));
    run(&mut ui);
    check(&ui, &[2, 1], &hours, &|r| year(r) == 2021);
    // one that nobody has: groups of nothing
    change(&mut ui, id, |g| g.search("nobody"));
    run(&mut ui);
    assert_eq!((grid(&ui, id).lines_count(), headers(&mut ui).len()), (0, 2));
    shot_ui(&mut ui, SIZE);
    change(&mut ui, id, |g| g.search(""));
    change(&mut ui, id, |g| g.set_filter(None));
    run(&mut ui);
    // over again the other way
    change(&mut ui, id, |g| g.set_groups(&[Sort { column: 1, ascending: true }]));
    change(&mut ui, id, |g| g.set_sorts(&[]));
    run(&mut ui);
    change(&mut ui, id, |g| g.set_groups(&[Sort { column: 1, ascending: false }]));
    run(&mut ui);
    let g = grid(&ui, id);
    assert_eq!((g.lines_count(), g.row_at(1), g.row_at(2), g.row_at(MANY / 2 + 2)), (MANY + 3, Some(0), Some(2), Some(1)));
}

#[test]
fn the_rows_of_an_app_are_grouped_as_they_come() {
    // in the order of the years, as a server would give them
    let rows: Vec<Vec<CellValue<'static>>> = [2021, 2021, 2020, 2022, 2022].iter().enumerate().map(|(i, y)| vec![format!("Name {i}").into(), CellValue::Empty, (*y).into()]).collect();
    let (mut ui, id) = screen(Grid::new(columns(), rows).arranged_by_app().grouped(2, true));
    assert_eq!(lines(&mut ui), ["+ Year: 2021 (2)", "+ Year: 2020 (1)", "+ Year: 2022 (2)"]);
    change(&mut ui, id, |g| g.set_expanded(&[2020.into()], true));
    assert_eq!(lines(&mut ui)[1..3], ["- Year: 2020 (1)", " Name 2"].map(|l| l.to_string()));
}

#[test]
fn nothing_breaks_with_odd_columns() {
    // all of them group, one stays at each side, and a narrow window
    let mut some = columns();
    some[0].fixed = Some(Fixed::Start);
    some[3].fixed = Some(Fixed::End);
    let all: Vec<Sort> = (0..4).map(|column| Sort { column, ascending: true }).collect();
    let (mut ui, id) = screen(Grid::new(some, People(40)).group_panel(true).expanded(true));
    let filters = FilterRow::new(&mut ui, id);
    for groups in [&all[1..3], &all[..1], &all[3..], &all[..], &all[..0]] {
        change(&mut ui, id, |g| g.set_groups(groups));
        assert_eq!(headers(&mut ui).len(), (4 - groups.len()).max(1));
        assert_accessible(&mut ui);
        ui.focus_on(Some(id));
        for key in [Key::End, Key::Home, Key::Right, Key::PageDown, Key::Left, Key::Left, Key::Left, Key::Down, Key::Up, Key::Enter] {
            press(&mut ui, key);
            assert_partial_repaint(&mut ui, SIZE);
        }
        ui.wheel(100, 200, 90);
        ui.layout();
        assert_partial_repaint(&mut ui, SIZE);
    }
    change(&mut ui, id, |g| g.set_groups(&all[..1]));
    assert!(ui.access().iter().filter(|n| n.access.role == Role::TextField).count() == 3, "that of the column goes with it");
    assert!(filters.field(0).is_some());
    // a column that is taken out
    change(&mut ui, id, |g| { g.columns_mut().remove(3); });
    shot_ui(&mut ui, SIZE);
    change(&mut ui, id, |g| { g.columns_mut().clear(); g.refresh(); });
    shot_ui(&mut ui, SIZE);
    assert_eq!(columns_of(&ui, id), []);
}

#[test]
fn a_width_is_the_same_after_it_is_dragged_back() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).grouped(1, true).expanded(true));
    let r = ui.access().iter().find(|n| n.access.role == Role::ColumnHeader && n.access.name == "Name").unwrap().rect;
    let y = (r[1] + r[3]) / 2;
    ui.pointer_down(r[2], y, 1, Button::Main, Mods::default());
    ui.pointer_move(r[2] + 30, y);
    ui.layout();
    assert_eq!(grid(&ui, id).columns()[0].width, 150);
    ui.pointer_move(r[2], y);
    ui.pointer_up(r[2], y);
    ui.layout();
    assert_eq!(grid(&ui, id).columns()[0].width, 120);
}

#[test]
fn the_bar_does_not_go_back_to_where_it_was_before_the_groups() {
    let (mut ui, id) = screen(Grid::new(columns(), People(2_000)).group_panel(true));
    let high = ui.rect(id);
    ui.wheel(100, 200, 20_000);
    ui.layout();
    let (city, strip) = (at(&mut ui, Role::ColumnHeader, "City"), at(&mut ui, Role::ToolBar, "Grouping"));
    drag(&mut ui, city, strip);
    assert_eq!((lines(&mut ui).len(), ui.rect(id)), (3, high), "it is as high as it was");
    change(&mut ui, id, |g| g.expand_all());
    assert_eq!(lines(&mut ui)[0], "- City: (Blank) (500)");
    // the group around the rows in view closes
    ui.wheel(100, 200, 9_000);
    ui.layout();
    ui.focus_on(Some(id));
    let row = at(&mut ui, Role::Row, "Name");
    ui.pointer_down(row.0, row.1, 1, Button::Main, Mods::default());
    ui.pointer_up(row.0, row.1);
    change(&mut ui, id, |g| g.collapse_all());
    assert_eq!(lines(&mut ui).len(), 3);
}

/// How long a million rows take, for `cargo test --release -- --ignored --nocapture`.
#[test]
#[ignore = "a measure"]
fn how_long_a_million_takes() {
    let (mut ui, id) = screen(Grid::new(columns(), People(1_000_000)));
    let mut clock = 0;
    let by = |list: &[usize]| list.iter().map(|c| Sort { column: *c, ascending: true }).collect::<Vec<_>>();
    // the last one is a group for each row
    for list in [&[1][..], &[2, 1], &[3, 2, 1], &[0]] {
        change(&mut ui, id, |g| g.set_groups(&[]));
        let start = std::time::Instant::now();
        change(&mut ui, id, |g| g.set_groups(&by(list)));
        while grid(&ui, id).is_arranging() {
            clock += 1;
            ui.tick(clock);
            ui.layout();
        }
        let made = start.elapsed().as_millis();
        let start = std::time::Instant::now();
        change(&mut ui, id, |g| g.expand_all());
        println!("by {list:?}: {made} ms; all opened in {} us, {} lines", start.elapsed().as_micros(), grid(&ui, id).lines_count());
        change(&mut ui, id, |g| g.collapse_all());
    }
}

/// The mark that takes a column out of the panel is a button of its own, for the keyboard and for assistive technology.
#[test]
fn the_mark_of_a_group_is_a_button() {
    let (mut ui, id) = screen(Grid::new(columns(), People(8)).group_panel(true).grouped(1, true).grouped(2, true));
    let marks = |ui: &mut Ui| ui.access().into_iter().filter(|n| n.access.name == "Remove").map(|n| (n.item.unwrap(), n.access.description, n.rect)).collect::<Vec<_>>();
    let at = |ui: &mut Ui| ui.access().into_iter().find(|n| n.id == id && n.item.is_none()).unwrap().access.active_item;
    let two = marks(&mut ui);
    assert_eq!(two.iter().map(|m| m.1.as_str()).collect::<Vec<_>>(), ["City", "Year"]);
    ui.focus_on(Some(id));
    assert!(ui.access_do(id, Some(two[1].0), AccessAction::Focus));
    assert_eq!(at(&mut ui), Some(two[1].0));
    // back to the column, and to the mark again
    press(&mut ui, Key::Left);
    assert_eq!(at(&mut ui), Some(3));
    press(&mut ui, Key::Tab);
    assert_eq!(at(&mut ui), Some(two[1].0));
    assert_partial_repaint(&mut ui, SIZE);
    press(&mut ui, Key::Space);
    assert_eq!(columns_of(&ui, id), [(1, true)]);
    let one = marks(&mut ui);
    assert!(ui.access_do(id, Some(one[0].0), AccessAction::Activate));
    assert!(grid(&ui, id).groups().is_empty());
}

/// The pointer on the mark lights the mark, and not the column.
#[test]
fn the_mark_of_a_group_has_its_own_states() {
    let (mut ui, _) = screen(Grid::new(columns(), People(8)).group_panel(true).grouped(1, true));
    let r = ui.access().into_iter().find(|n| n.access.name == "Remove").unwrap().rect;
    let rest = shot_ui(&mut ui, SIZE);
    ui.pointer_move(r[2] - 12, (r[1] + r[3]) / 2);
    let hot = shot_ui(&mut ui, SIZE);
    let differs = |from: i32, to: i32| (r[1] + 4..r[3] - 4).any(|y| (from..to).any(|x| rest.at(x, y) != hot.at(x, y)));
    assert!(differs(r[0] + 1, r[2] - 5) && !differs(r[0] - 30, r[0] - 8));
}
