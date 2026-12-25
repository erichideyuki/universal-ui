// SPDX-License-Identifier: MPL-2.0

//! Lists, tables and trees in a window from right to left.

#[path = "../../uui-controls/tests/walk/mod.rs"]
mod walk;

use uui_controls::{Icon, ListItem};
use uui_core::*;
use uui_lists::*;
use uui_testkit::{Plain, ui};

const SIZE: (i32, i32) = (260, 200);

fn screen(widget: impl Widget) -> Ui {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(8).align(Align::Stretch));
    ui.add(ui.root(), widget);
    ui
}

#[test]
fn turned_over_twice_they_are_the_same() {
    let names = || (0..30).map(|i| ListItem { secondary: Some(format!("From {i}")), icon: Some(Icon::Reply), ..ListItem::new(&format!("Message \u{5D0}{i}")) });
    walk::walk("list", SIZE, 120, || screen(List::new(names()).mode(SelectionMode::Multiple).separators()), |_| {});
    let table = || {
        let columns = vec![Column::new("Name", 90), Column::new("Size", 60).align(Align::End), Column::new("Kind", 160).sortable(false)];
        (0..30).fold(Table::new(columns).resizable(true).sorted(1, true), |t, i| t.row([format!("File {i:02}"), format!("{}", 100 - i), "x".into()]))
    };
    walk::walk("table", SIZE, 160, || screen(table()), |_| {});
    let tree = || {
        let branch = |n: u32| (1..4).fold(TreeNode::new(n, &format!("Branch {n}")).icon(Icon::Folder).expanded(n.is_multiple_of(20)), |b, i| b.child(TreeNode::new(n + i, "Leaf")));
        Tree::new((1..8).map(|n| branch(n * 10).child(branch(n * 100))).collect())
    };
    walk::walk("tree", SIZE, 160, || screen(tree()), |_| {});
}
