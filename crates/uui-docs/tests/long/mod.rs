// SPDX-License-Identifier: MPL-2.0

//! Each component that scrolls, with much more in it than it shows: what the examples of the page, which are
//! short, do not try.

use uui_controls::{Icon, ListItem};
use uui_core::{Flex, NodeId, Scroll, Ui, UiEvent, Widget};
use uui_docs::Example;
use uui_grid::{CellValue, Fixed, Grid, GridColumn, GridSource};
use uui_inputs::{ComboBox, Select, TextArea};
use uui_lists::{Column, List, SelectionMode, Table, Tree, TreeNode};
use uui_navigation::{NavItem, SideBar, TaskGroup, TaskItem, TaskPane};
use uui_overlays::{MenuButton, MenuEntry};
use uui_view::prelude::*;

type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

const fn long(id: &'static str, size: (i32, i32), build: fn(&mut Ui, NodeId) -> Handler) -> Example {
    Example { id, area: "", title: "", note: "", desktop: false, size, code: "", build }
}

/// One component that takes the whole window.
fn one(ui: &mut Ui, at: NodeId, widget: impl Widget) -> Handler {
    let id = ui.add(at, widget);
    ui.set_grow(id, 1);
    Box::new(|_, _| {})
}

fn table() -> Table {
    let columns = ["Name", "Size", "Kind", "Changed", "Owner"].map(|t| Column::new(t, 110).sortable(true)).into();
    (0..60).fold(Table::new(columns).resizable(true).mode(SelectionMode::Multiple), |t, i| t.row([format!("File {i}"), format!("{}", i * 37 % 100), "Text".into(), format!("{} May", i % 31), "Ana".into()]))
}

struct Cells;

impl GridSource for Cells {
    fn rows(&self) -> usize {
        500
    }
    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        match column {
            1 => CellValue::Number((row * 3712) as i64, 2),
            2 => (!row.is_multiple_of(3)).into(),
            3 if row.is_multiple_of(7) => CellValue::Pending,
            _ => format!("Cell {row}/{column}").into(),
        }
    }
}

fn grid(sides: bool) -> Grid {
    let mut columns = vec![GridColumn::new("Name").width(90), GridColumn::number("Price", 2).width(90), GridColumn::check("On").width(50)];
    columns.extend((3..9).map(|i| GridColumn::new(&format!("Column {i}")).width(100)));
    if sides {
        (columns[0].fixed, columns[8].fixed) = (Some(Fixed::Start), Some(Fixed::End));
        columns[8].width = 70;
    }
    Grid::new(columns, Cells).named("Cells")
}

fn tree() -> Tree {
    let folder = |i: u32| (0..6).fold(TreeNode::new(i * 10, &format!("Folder {i}")).icon(Icon::Folder).expanded(!i.is_multiple_of(3)), |n, k| n.child(TreeNode::new(i * 10 + k + 1, &format!("Page {k}"))));
    Tree::new((0..12).map(folder).collect())
}

fn places() -> Vec<NavItem> {
    let group = |i: usize| {
        let folder = |k: usize| NavItem::new(Icon::Folder, &format!("Folder {i}.{k}")).level(1).count(&format!("{k}"));
        [NavItem::section(&format!("Group {i}")).expanded(true), folder(0).expanded(i.is_multiple_of(2)), folder(1).level(2), folder(2).level(2), folder(3).badge("2")]
    };
    (0..8).flat_map(group).collect()
}

fn story() -> String {
    (0..30).map(|i| format!("Line {i} of a text that is long enough to be cut in the middle at gypq.\n")).collect()
}

fn entries(n: u32) -> Vec<MenuEntry> {
    (1..n).map(|i| if i % 7 == 0 { MenuEntry::separator() } else { MenuEntry::new(i, &format!("Command {i}")).checked(i % 5 == 0).shortcut("F2") }).chain([MenuEntry::new(0, "More").submenu(vec![MenuEntry::new(99, "Last")])]).collect()
}

pub const LONG: &[Example] = &[
    long("long_table", (340, 400), |ui, at| one(ui, at, table())),
    long("long_bare_table", (300, 440), |ui, at| one(ui, at, table().frameless())),
    long("long_grid", (340, 400), |ui, at| one(ui, at, grid(false))),
    long("long_grid_sides", (360, 400), |ui, at| one(ui, at, grid(true))),
    long("long_tree", (260, 400), |ui, at| one(ui, at, tree())),
    long("long_side_bar", (260, 440), |ui, at| one(ui, at, SideBar::new("Places", places()).expanded().selected(2))),
    long("long_rail", (140, 460), |ui, at| one(ui, at, SideBar::new("Places", (0..14).map(|i| NavItem::new(Icon::Folder, &format!("Place {i}"))).collect()).rail().selected(1))),
    long("long_text_area", (300, 260), |ui, at| {
        let id = ui.add(at, TextArea::new("Story").text(&story()).rows(7).helper("As long as it takes"));
        ui.focus_on(Some(id));
        Box::new(|_, _| {})
    }),
    long("long_task_pane", (260, 400), |ui, at| {
        let group = |i: u32| TaskGroup::new(&format!("Tasks {i}"), (0..5).map(|k| TaskItem::new(i * 10 + k, &format!("Do {k}")).icon(Icon::Folder)).collect()).open(i != 2);
        one(ui, at, TaskPane::new("Tasks", (0..6).map(group).collect()))
    }),
    long("long_drops", (300, 420), |ui, at| {
        let items = || (0..40).map(|i| ListItem::new(&format!("Option {i}")));
        ui.add(at, Select::new("One", items()).selected(20).width(200));
        ui.add(at, ComboBox::new("Typed", items()).width(200));
        ui.add(at, MenuButton::new("Menu", entries(40)));
        Box::new(|_, _| {})
    }),
    long("long_boxes", (260, 420), |ui, at| {
        let line = |i: i32| div().p_2().command(i as u32 + 1).hover(|s| s.bg(rgb(0xDDEEFF))).child(text(&format!("Box {i}")));
        let id = (0..40).fold(div().flex_col().overflow_y_scroll().border_2().rounded_md().bg(rgb(0xFFFFFF)), |d, i| d.child(line(i))).build(ui, at);
        ui.set_grow(id, 1);
        Box::new(|_, _| {})
    }),
    // one inside the other
    long("long_nested", (340, 300), |ui, at| {
        let scroll = ui.add(at, Scroll::new());
        ui.set_grow(scroll, 1);
        let page = ui.add(scroll, Flex::column().pad(8).gap(12));
        ui.add(page, table().visible_rows(5));
        ui.add(page, TextArea::new("Story").text(&story()).rows(4));
        ui.add(page, tree().visible_rows(4));
        ui.add(page, List::new((0..30).map(|i| ListItem::new(&format!("Row {i}")))).visible_rows(4));
        (0..20).fold(div().h(70).overflow_y_scroll(), |d, i| d.child(text(&format!("Line {i}")))).build(ui, page);
        Box::new(|_, _| {})
    }),
];
