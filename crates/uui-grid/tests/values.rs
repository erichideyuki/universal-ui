// SPDX-License-Identifier: MPL-2.0

//! Choosing among the values of a column: the list, its keys, what comes of it, and what is told.

use uui_core::*;
use uui_grid::*;
use uui_testkit::{Plain, assert_accessible, assert_partial_repaint, press, shot_ui, ui};

const SIZE: (i32, i32) = (640, 520);
const CITIES: [&str; 6] = ["Oslo", "Kyoto", "São Paulo", "oslo", "", "Recife"];

/// A name, a city that may be missing in two ways, and a number.
struct People(usize);

impl GridSource for People {
    fn rows(&self) -> usize {
        self.0
    }
    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        assert!(row < self.0, "row {row} is not there");
        match (column, CITIES[row % 6]) {
            (0, _) => format!("Name {row}").into(),
            (1, "") if row.is_multiple_of(4) => CellValue::Empty,
            (1, city) => city.into(),
            _ => CellValue::Number((row as i64 * 7_919) % 5_000, 1),
        }
    }
}

fn columns() -> Vec<GridColumn> {
    vec![GridColumn::new("Name").width(160), GridColumn::new("City").width(140), GridColumn::number("Hours", 1).width(130)]
}

fn screen(grid: Grid) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    let id = ui.add(ui.root(), grid.named("People").visible_rows(8).value_lists(true));
    ui.layout();
    (ui, id)
}

fn grid(ui: &Ui, id: NodeId) -> &Grid {
    ui.get::<Grid>(id).unwrap()
}

fn rows(ui: &Ui, id: NodeId) -> Vec<usize> {
    let g = grid(ui, id);
    (0..g.rows()).map(|p| g.row_at(p).unwrap()).collect()
}

fn header(ui: &mut Ui, name: &str) -> AccessNode {
    ui.access().iter().find(|n| n.access.role == Role::ColumnHeader && n.access.name == name).cloned().unwrap()
}

fn click(ui: &mut Ui, x: i32, y: i32) {
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_up(x, y);
    ui.layout();
}

/// A press on the mark at the end of a header.
fn open(ui: &mut Ui, name: &str) {
    let r = header(ui, name).rect;
    click(ui, r[2] - 14, (r[1] + r[3]) / 2);
}

fn values(ui: &mut Ui) -> Vec<String> {
    ui.access().iter().filter(|n| n.access.role == Role::ListItem).map(|n| {
        let mark = match n.access.checked {
            Some(Checked::On) => "x ",
            Some(Checked::Off) => "- ",
            Some(Checked::Mixed) => "~ ",
            None => "",
        };
        format!("{mark}{} {}", n.access.name, n.access.value.clone().unwrap_or_default()).trim_end().into()
    }).collect()
}

fn press_on(ui: &mut Ui, role: Role, name: &str) {
    let r = ui.access().iter().find(|n| n.access.role == role && n.access.name == name).unwrap_or_else(|| panic!("no {name}")).rect;
    click(ui, r[0] + 20, (r[1] + r[3]) / 2);
}

fn type_in(ui: &mut Ui, text: &str) {
    text.chars().for_each(|c| _ = ui.type_char(c));
    ui.layout();
}

const ALT: Mods = Mods { shift: false, ctrl: false, alt: true, meta: false };

#[test]
fn values_are_ticked_and_taken() {
    let (mut ui, id) = screen(Grid::new(columns(), People(12)));
    open(&mut ui, "City");
    assert_eq!(grid(&ui, id).open_list(), Some(1));
    // two ways of nothing are one, and case does not count
    assert_eq!(values(&mut ui), ["x (Select all)", "x (Blank) 2", "x Kyoto 2", "x Oslo 4", "x Recife 2", "x São Paulo 2"]);
    assert!(grid(&ui, id).sorts().is_empty(), "the mark does not sort");
    assert_accessible(&mut ui);
    press_on(&mut ui, Role::ListItem, "Oslo");
    assert_eq!(values(&mut ui)[..4], ["~ (Select all)", "x (Blank) 2", "x Kyoto 2", "- Oslo 4"]);
    assert_partial_repaint(&mut ui, SIZE);
    assert_eq!(rows(&ui, id).len(), 12, "nothing yet");
    press_on(&mut ui, Role::Button, "OK");
    assert_eq!((rows(&ui, id), grid(&ui, id).open_list()), (vec![1, 2, 4, 5, 7, 8, 10, 11], None));
    assert_eq!(grid(&ui, id).value_filter(1), Some(&Filter::Column(1, Test::OneOf(vec!["Oslo".into()])).not()));
    assert_eq!(header(&mut ui, "City").access.description, "Filtered");
    // it opens as it was left
    open(&mut ui, "City");
    assert_eq!(values(&mut ui)[3], "- Oslo 4");
    press_on(&mut ui, Role::ListItem, "(Select all)");
    assert!(values(&mut ui).iter().all(|v| v.starts_with("x ")));
    press_on(&mut ui, Role::ListItem, "(Select all)");
    assert!(values(&mut ui).iter().all(|v| v.starts_with("- ")));
    press_on(&mut ui, Role::ListItem, "(Blank)");
    press_on(&mut ui, Role::Button, "OK");
    assert_eq!(rows(&ui, id), [4, 10]);
    // all of them is no filter
    open(&mut ui, "City");
    assert_eq!(values(&mut ui)[1..3], ["x (Blank) 2", "- Kyoto 2"]);
    press_on(&mut ui, Role::ListItem, "(Select all)");
    press_on(&mut ui, Role::Button, "OK");
    assert_eq!((rows(&ui, id).len(), grid(&ui, id).value_filter(1)), (12, None));
}

#[test]
fn what_is_looked_for_is_what_is_taken() {
    let (mut ui, id) = screen(Grid::new(columns(), People(12)));
    open(&mut ui, "City");
    // the keyboard is in the field at once
    type_in(&mut ui, "SAO");
    assert_eq!(values(&mut ui), ["x (Select all)", "x São Paulo 2"]);
    assert_partial_repaint(&mut ui, SIZE);
    press(&mut ui, Key::Enter);
    assert_eq!((rows(&ui, id), grid(&ui, id).open_list()), (vec![2, 8], None));
    open(&mut ui, "City");
    type_in(&mut ui, "o");
    press_on(&mut ui, Role::ListItem, "Kyoto");
    assert_eq!(values(&mut ui), ["~ (Select all)", "- Kyoto 2", "x Oslo 4", "x São Paulo 2"]);
    press_on(&mut ui, Role::Button, "OK");
    assert_eq!(rows(&ui, id), [0, 2, 3, 6, 8, 9]);
    // nothing is found, and what was there before comes back with the text away
    open(&mut ui, "City");
    type_in(&mut ui, "zzz");
    assert_eq!(values(&mut ui), Vec::<String>::new());
    shot_ui(&mut ui, SIZE);
    press(&mut ui, Key::Escape);
    assert_eq!(values(&mut ui), ["~ (Select all)", "- (Blank) 2", "- Kyoto 2", "x Oslo 4", "- Recife 2", "x São Paulo 2"]);
    press(&mut ui, Key::Escape);
    assert_eq!((grid(&ui, id).open_list(), rows(&ui, id).len()), (None, 6));
}

#[test]
fn only_the_values_that_the_other_filters_leave() {
    let (mut ui, id) = screen(Grid::new(columns(), People(12)));
    ui.get_mut::<Grid>(id).unwrap().set_filter(Some(Filter::Column(0, Test::OneOf(vec!["Name 0".into(), "Name 1".into(), "Name 7".into()]))));
    ui.get_mut::<Grid>(id).unwrap().set_value_filter(1, Some(Filter::Column(1, Test::StartsWith("K".into()))));
    ui.layout();
    open(&mut ui, "City");
    assert_eq!(values(&mut ui), ["~ (Select all)", "x Kyoto 2", "- Oslo 1"]);
    press_on(&mut ui, Role::Button, "Cancel");
    assert_eq!(rows(&ui, id), [1, 7]);
    // the lists of two columns go together
    open(&mut ui, "Name");
    assert_eq!(values(&mut ui), ["x (Select all)", "x Name 1 1", "x Name 7 1"]);
    // a press on another mark opens that one, and one beside it only closes
    open(&mut ui, "Hours");
    assert_eq!(grid(&ui, id).open_list(), Some(2));
    let r = ui.rect(id);
    click(&mut ui, r[0] + 30, r[3] - 30);
    assert_eq!((grid(&ui, id).open_list(), grid(&ui, id).current()), (None, None));
    open(&mut ui, "Hours");
    open(&mut ui, "Hours");
    assert_eq!(grid(&ui, id).open_list(), None);
}

#[test]
fn it_is_used_without_a_pointer() {
    let (mut ui, id) = screen(Grid::new(columns(), People(12)));
    ui.focus_on(Some(id));
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Right);
    assert!(ui.key(Key::Down, ALT));
    ui.layout();
    assert_eq!(grid(&ui, id).open_list(), Some(1));
    press(&mut ui, Key::Tab);
    press(&mut ui, Key::Space);
    press(&mut ui, Key::End);
    press(&mut ui, Key::Space);
    assert_eq!(values(&mut ui)[4..], ["- Recife 2", "x São Paulo 2"]);
    assert_partial_repaint(&mut ui, SIZE);
    press(&mut ui, Key::Enter);
    assert_eq!((rows(&ui, id), ui.focus()), (vec![2, 8], Some(id)));
    // and as assistive technology asks for it
    let mark = |ui: &mut Ui| ui.access().iter().find(|n| n.access.role == Role::Button && n.access.name == "Values of City").cloned().unwrap();
    let city = mark(&mut ui);
    assert_eq!((city.access.popup, city.access.expanded), (Some(Popup::Dialog), Some(false)));
    assert!(ui.access_do(id, city.item, AccessAction::Expand));
    assert_eq!(mark(&mut ui).access.expanded, Some(true));
    let list = ui.access().iter().find(|n| n.access.role == Role::ListItem && n.access.name == "Kyoto").map(|n| (n.id, n.item)).unwrap();
    assert!(ui.access_do(list.0, list.1, AccessAction::Activate));
    assert_eq!(values(&mut ui)[2], "x Kyoto 2");
    assert!(ui.access_do(id, city.item, AccessAction::Collapse));
    assert_eq!(grid(&ui, id).open_list(), None);
    assert!(ui.access_do(id, city.item, AccessAction::Activate));
    assert_eq!((grid(&ui, id).open_list(), grid(&ui, id).sorts().len()), (Some(1), 0));
}

#[test]
fn many_rows_and_many_values() {
    const MANY: usize = 100_000;
    let (mut ui, id) = screen(Grid::new(columns(), People(MANY)).totals(vec![Summary::new(0, SummaryKind::Count)]));
    let mut clock = 0;
    let mut run = |ui: &mut Ui| {
        let from = clock;
        while ui.next_wake().is_some_and(|w| w <= clock) || clock == from {
            clock += 16;
            ui.tick(clock);
            ui.layout();
            assert!(clock < from + 60_000);
        }
    };
    open(&mut ui, "Hours");
    assert!(values(&mut ui).is_empty());
    assert!(ui.access().iter().any(|n| n.access.role == Role::List && n.access.description == "Loading"));
    shot_ui(&mut ui, SIZE);
    run(&mut ui);
    assert_eq!(values(&mut ui)[..3], ["x (Select all)", "x 0.0 20", "x 0.1 20"]);
    press(&mut ui, Key::Tab);
    press(&mut ui, Key::End);
    assert_eq!(values(&mut ui).last().unwrap(), "+ 4000");
    press(&mut ui, Key::Space);
    let last = values(&mut ui);
    assert!(last.len() > 5 && last[..last.len() - 1].iter().all(|v| v.starts_with("x ")), "that line is no value: {last:?}");
    // one that has no line is found by its text
    ui.key(Key::Tab, Mods { shift: true, ..Mods::default() });
    type_in(&mut ui, "499.9");
    assert_eq!(values(&mut ui), ["x (Select all)", "x 499.9 20"]);
    press(&mut ui, Key::Enter);
    run(&mut ui);
    let got = rows(&ui, id);
    assert!(got.len() == 20 && got.iter().all(|r| r * 7_919 % 5_000 == 4_999), "{got:?}");
    assert_eq!(grid(&ui, id).total(0), CellValue::Number(20, 0));
    // all but some thousands
    open(&mut ui, "Hours");
    run(&mut ui);
    press_on(&mut ui, Role::ListItem, "(Select all)");
    press_on(&mut ui, Role::ListItem, "(Select all)");
    ui.key(Key::Tab, Mods { shift: true, ..Mods::default() });
    type_in(&mut ui, "1");
    press(&mut ui, Key::Enter);
    run(&mut ui);
    let written = |r: usize| { let n = r * 7_919 % 5_000; format!("{}.{}", n / 10, n % 10) };
    assert_eq!(rows(&ui, id), (0..MANY).filter(|r| written(*r).contains('1')).collect::<Vec<_>>());
    // the rows change while it is open
    open(&mut ui, "City");
    ui.get_mut::<Grid>(id).unwrap().set_source(People(3));
    ui.layout();
    run(&mut ui);
    assert!(grid(&ui, id).open_list().is_some());
    shot_ui(&mut ui, SIZE);
    ui.get_mut::<Grid>(id).unwrap().columns_mut().truncate(1);
    ui.get_mut::<Grid>(id).unwrap().refresh();
    ui.layout();
    shot_ui(&mut ui, SIZE);
}

#[test]
fn an_order_of_the_app_and_days() {
    let levels = ["low", "medium", "high"];
    let place = move |v: &CellValue<'_>| levels.iter().position(|l| CellValue::from(*l) == *v);
    let columns = vec![GridColumn::new("Level").ordered(move |a, b| place(a).cmp(&place(b))), GridColumn::date("Day"), GridColumn::check("Done"), GridColumn::new("Note").filterable(false)];
    let day = |n| CellValue::from(Date::from_days(n));
    let rows_of: Vec<Vec<CellValue<'static>>> = ["high", "low", "high", "medium"].iter().enumerate().map(|(i, l)| vec![(*l).into(), day(i as i32 / 2), (i == 1).into()]).collect();
    let (mut ui, id) = screen(Grid::new(columns, rows_of));
    open(&mut ui, "Level");
    assert_eq!(values(&mut ui)[1..], ["x low 1", "x medium 1", "x high 2"]);
    press_on(&mut ui, Role::ListItem, "high");
    press_on(&mut ui, Role::Button, "OK");
    assert_eq!(rows(&ui, id), [1, 3]);
    open(&mut ui, "Day");
    assert_eq!(values(&mut ui)[1..], ["x 1970-01-01 1", "x 1970-01-02 1"]);
    open(&mut ui, "Done");
    assert_eq!(values(&mut ui)[1..], ["x No 1", "x Yes 1"]);
    press(&mut ui, Key::Escape);
    // a column that does not filter has no mark: a press there sorts
    open(&mut ui, "Note");
    assert_eq!((grid(&ui, id).open_list(), grid(&ui, id).sorts().len()), (None, 1));
}
