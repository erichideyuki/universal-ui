// SPDX-License-Identifier: MPL-2.0

//! What a list, a tree and a table tell assistive technology, and what they do
//! when it asks.

use uui_controls::ListItem;
use uui_core::*;
use uui_lists::*;
use uui_testkit::{Plain, assert_accessible, press, ui};

/// Below a scroll bar's worth of rows, so that some are out of view.
const SIZE: (i32, i32) = (260, 120);

fn screen(widget: impl Widget) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().align(Align::Stretch));
    let root = ui.root();
    let id = ui.add(root, widget);
    ui.set_grow(id, 1);
    ui.layout();
    ui.focus_on(Some(id));
    assert_accessible(&mut ui);
    (ui, id)
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    core::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn named(ui: &mut Ui, role: Role, name: &str) -> AccessNode {
    ui.access().into_iter().find(|n| n.access.role == role && n.access.name == name).unwrap_or_else(|| panic!("no {role:?} {name}"))
}

fn focused(ui: &mut Ui) -> Option<String> {
    ui.access().into_iter().find(|n| n.focused && n.item.is_some()).map(|n| n.access.name)
}

fn table() -> Table {
    let rows = |t: Table| (0..30).fold(t, |t, i| t.row([format!("File {i:02}"), format!("{}", 100 - i), String::new()]));
    rows(Table::new(vec![Column::new("Name", 90), Column::new("Size", 60), Column::new("Kind", 60).sortable(false)]).named("Files").sorted(1, true).mode(SelectionMode::Multiple))
}

#[test]
fn a_list_tells_its_rows_and_takes_the_focus_without_choosing() {
    let rows = (0..40).map(|i| ListItem { secondary: Some(format!("From {i}")), ..ListItem::new(&format!("Message {i}")) });
    let (mut ui, id) = screen(List::new(rows).named("Messages").mode(SelectionMode::Multiple));
    let list = named(&mut ui, Role::List, "Messages").access;
    assert!(list.multiselect && list.vertical == Some(true));
    let row = named(&mut ui, Role::ListItem, "Message 1").access;
    assert_eq!((&*row.description, row.position, row.selected), ("From 1", Some((2, 40)), Some(false)));
    // a row that is not shown is reached by its index
    assert!(ui.access_do(id, Some(30), AccessAction::Reveal));
    assert_eq!(ui.get::<List>(id).unwrap().active(), Some(0), "only scrolls");
    assert!(ui.access().iter().any(|n| n.access.name == "Message 30"));
    assert!(ui.access_do(id, Some(20), AccessAction::Focus));
    assert_eq!(focused(&mut ui).as_deref(), Some("Message 20"));
    assert!(actions(&mut ui).is_empty() && ui.get::<List>(id).unwrap().selection().is_empty());
    assert!(ui.access_do(id, Some(20), AccessAction::Activate));
    assert_eq!(actions(&mut ui), [Action::Select(20)]);
    assert!(!ui.access_do(id, Some(40), AccessAction::Focus));
    assert_accessible(&mut ui);
}

#[test]
fn a_table_is_a_grid_of_rows_and_cells() {
    let (mut ui, id) = screen(table());
    let nodes = ui.access();
    let grid = nodes.iter().find(|n| n.access.role == Role::Grid).unwrap();
    assert_eq!((grid.access.cell, grid.access.multiselect), (Some((30, 3)), true));
    let depth = grid.depth;
    let first: Vec<(Role, usize)> = nodes.iter().skip_while(|n| n.item.is_none()).take(8).map(|n| (n.access.role, n.depth - depth)).collect();
    use Role::{Cell, ColumnHeader as Head, Row};
    assert_eq!(first, [(Row, 1), (Head, 2), (Head, 2), (Head, 2), (Row, 1), (Cell, 2), (Cell, 2), (Cell, 2)]);
    assert_eq!(named(&mut ui, Head, "Size").access.sorted, Some(true));
    assert_eq!(named(&mut ui, Head, "Name").access.sorted, None);
    // the sort puts the last row first; its empty cell is not told in its name
    let row = named(&mut ui, Row, "File 29, 71").access;
    assert_eq!((row.position, row.selected), (Some((1, 30)), Some(false)));
    assert_eq!(named(&mut ui, Cell, "71").access.cell, Some((1, 2)));
    assert_eq!(focused(&mut ui).as_deref(), Some("File 29, 71"));

    // a cell acts on its row, a header sorts
    let cell = named(&mut ui, Cell, "72").item;
    assert!(ui.access_do(id, cell, AccessAction::Activate));
    assert_eq!(actions(&mut ui), [Action::Select(28)]);
    let head = named(&mut ui, Head, "Name").item;
    assert!(ui.access_do(id, head, AccessAction::Focus));
    assert_eq!(focused(&mut ui).as_deref(), Some("Name"));
    assert!(ui.access_do(id, head, AccessAction::Activate));
    assert_eq!(actions(&mut ui), [Action::Value(0)]);
    assert_eq!(ui.get::<Table>(id).unwrap().sort(), Some((0, true)));

    // the current row moves without being chosen, and out of the header
    assert!(ui.access_do(id, Some(25), AccessAction::Focus));
    assert_eq!(focused(&mut ui).as_deref(), Some("File 25, 75"));
    assert!(actions(&mut ui).is_empty());
    assert_accessible(&mut ui);
}

#[test]
fn a_column_out_of_view_is_revealed() {
    let (mut ui, id) = screen(Table::new((0..6).map(|c| Column::new(&format!("Column {c}"), 100)).collect()).named("Wide").row((0..6).map(|c| format!("cell {c}"))));
    let last = |ui: &mut Ui| ui.access().into_iter().find(|n| n.access.name == "cell 5").map(|n| n.access.cell);
    assert_eq!(last(&mut ui), None);
    // one row, then six headers, then the cells
    assert!(ui.access_do(id, Some(1 + 6 + 5), AccessAction::Reveal));
    assert_eq!(last(&mut ui), Some(Some((1, 6))));
    assert_accessible(&mut ui);
}

#[test]
fn a_tree_tells_levels_and_opens_when_asked() {
    let work = TreeNode::new(11, "Work").child(TreeNode::new(111, "Reports"));
    let roots = vec![TreeNode::new(1, "Inbox").expanded(true).child(work), TreeNode::new(2, "Sent")];
    let (mut ui, id) = screen(Tree::new(roots).named("Folders"));
    assert_eq!(focused(&mut ui).as_deref(), Some("Inbox"), "the first line when nothing is chosen");
    let work = named(&mut ui, Role::TreeItem, "Work");
    assert_eq!((work.access.level, work.access.expanded), (Some(2), Some(false)));
    assert!(ui.access_do(id, work.item, AccessAction::Expand));
    assert!(ui.access_do(id, work.item, AccessAction::Expand), "it is open already");
    assert_eq!(actions(&mut ui), [Action::Open(true)]);
    assert_eq!(named(&mut ui, Role::TreeItem, "Reports").access.level, Some(3));
    assert!(ui.access_do(id, work.item, AccessAction::Collapse));
    let sent = named(&mut ui, Role::TreeItem, "Sent").item;
    assert!(!ui.access_do(id, sent, AccessAction::Expand), "a leaf");
    assert!(ui.access_do(id, sent, AccessAction::Focus));
    assert_eq!(actions(&mut ui), [Action::Open(false), Action::Select(2)]);
    assert_accessible(&mut ui);
}

#[test]
fn the_line_a_tree_tells_as_current_answers_the_keys() {
    let tree = || Tree::new(vec![TreeNode::new(1, "Inbox").child(TreeNode::new(11, "Work")), TreeNode::new(2, "Sent")]).named("Folders");
    let (mut ui, id) = screen(tree());
    assert_eq!(focused(&mut ui).as_deref(), Some("Inbox"));
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Left);
    assert_eq!(actions(&mut ui), [Action::Open(true), Action::Open(false)]);
    ui.type_char('*');
    assert_eq!(actions(&mut ui), [Action::Open(true)]);
    assert_eq!(ui.get::<Tree>(id).unwrap().selection(), None);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui), [Action::Select(1), Action::Click]);
    let (mut ui, _) = screen(Tree::new(Vec::new()).named("Empty"));
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Enter);
    ui.type_char('*');
    assert!(actions(&mut ui).is_empty());
}

#[test]
fn choosing_a_node_twice_does_not_fold_it() {
    let (mut ui, id) = screen(Tree::new(vec![TreeNode::new(1, "Work").expanded(true).child(TreeNode::new(11, "Reports"))]).named("Folders"));
    assert!(ui.access_do(id, Some(0), AccessAction::Focus));
    assert!(ui.access_do(id, Some(0), AccessAction::Activate) && ui.access_do(id, Some(0), AccessAction::Activate));
    assert_eq!(actions(&mut ui), [Action::Select(1)]);
    assert_eq!(named(&mut ui, Role::TreeItem, "Work").access.expanded, Some(true));
}
