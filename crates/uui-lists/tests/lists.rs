// SPDX-License-Identifier: MPL-2.0

//! Behaviour of lists, tables and trees through `Ui`, with the plain theme.

use uui_controls::Icon;
use uui_core::*;
use uui_lists::*;
use uui_testkit::{Plain, assert_partial_repaint, check, press, shot_ui, ui};

struct Page;

impl Widget for Page {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        max
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        let color = cx.color(ColorRole::Window);
        cx.target.fill(cx.rect, color);
    }
}

fn screen(widget: impl Widget, size: (i32, i32)) -> (Ui, NodeId) {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), size, Page);
    let holder = ui.add(ui.root(), Flex::column().pad(10));
    let id = ui.add(holder, widget);
    ui.layout();
    ui.focus_on(Some(id));
    (ui, id)
}

fn actions(ui: &mut Ui) -> Vec<Action> {
    core::iter::from_fn(|| ui.poll()).map(|e| e.action).collect()
}

fn centre(ui: &mut Ui, name: &str) -> (i32, i32) {
    // the row of the headers has their names joined
    let r = ui.access().iter().find(|n| n.access.name == name || n.access.role != Role::Row && n.access.name.starts_with(name)).unwrap_or_else(|| panic!("no item {name}")).rect;
    ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
}

fn press_at(ui: &mut Ui, (x, y): (i32, i32), count: u8, mods: Mods) {
    ui.pointer_down(x, y, count, Button::Main, mods);
    ui.pointer_up(x, y);
}

const CTRL: Mods = Mods { ctrl: true, shift: false, alt: false, meta: false };
const SHIFT: Mods = Mods { shift: true, ctrl: false, alt: false, meta: false };

fn names(n: usize) -> impl Iterator<Item = ListItem> {
    (0..n).map(|i| ListItem::new(&format!("Item {i:04}")))
}

fn chosen(ui: &Ui, id: NodeId) -> Vec<usize> {
    ui.get::<List>(id).unwrap().selection().iter().copied().collect()
}

#[test]
fn single_selection_follows_the_focus() {
    let (mut ui, id) = screen(List::new(["Apple", "Banana", "Cherry"]), (200, 200));
    assert!(chosen(&ui, id).is_empty());
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    assert_eq!(chosen(&ui, id), [2], "stops at the end");
    assert_eq!(actions(&mut ui), [Action::Select(1), Action::Select(2)]);
    press(&mut ui, Key::Home);
    ui.type_char('c');
    assert_eq!(chosen(&ui, id), [2]);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui).last(), Some(&Action::Click));
}

#[test]
fn multiple_selection_keyboard_and_mouse() {
    let (mut ui, id) = screen(List::new(names(6)).mode(SelectionMode::Multiple), (200, 200));
    press(&mut ui, Key::Space);
    press(&mut ui, Key::Down);
    assert_eq!(chosen(&ui, id), [0], "arrows only move the focus");
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Space);
    assert_eq!(chosen(&ui, id), [0, 2]);
    ui.key(Key::Down, SHIFT);
    ui.key(Key::Down, SHIFT);
    assert_eq!(chosen(&ui, id), [2, 3, 4]);
    ui.key(Key::Letter('a'), CTRL);
    assert_eq!(chosen(&ui, id).len(), 6);
    let at = centre(&mut ui, "Item 0001");
    press_at(&mut ui, at, 1, Mods::default());
    assert_eq!(chosen(&ui, id), [1]);
    let at = centre(&mut ui, "Item 0004");
    press_at(&mut ui, at, 1, SHIFT);
    assert_eq!(chosen(&ui, id), [1, 2, 3, 4]);
    let at = centre(&mut ui, "Item 0002");
    press_at(&mut ui, at, 1, CTRL);
    assert_eq!(chosen(&ui, id), [1, 3, 4]);
    actions(&mut ui);
    press_at(&mut ui, at, 2, Mods::default());
    assert_eq!(actions(&mut ui), [Action::Select(2), Action::Click]);
}

#[test]
fn a_long_list_paints_and_exposes_only_what_shows() {
    let (mut ui, id) = screen(List::new(names(10_000)), (200, 200));
    let exposed = ui.access().len();
    assert!(exposed < 15, "{exposed}");
    press(&mut ui, Key::End);
    let nodes = ui.access();
    let last = nodes.iter().find(|n| n.access.name == "Item 9999").expect("revealed");
    assert_eq!(last.access.position, Some((10_000, 10_000)));
    assert!(last.rect[3] <= ui.rect(id)[3]);
    ui.wheel(50, 50, -44);
    assert!(ui.access().iter().any(|n| n.access.name == "Item 9990"));
}

#[test]
fn disabled_rows_and_disabled_list() {
    let items = [ListItem::new("On"), ListItem::new("Off").enabled(false)];
    let (mut ui, id) = screen(List::new(items), (200, 120));
    let at = centre(&mut ui, "Off");
    press_at(&mut ui, at, 1, Mods::default());
    press(&mut ui, Key::Down);
    assert!(chosen(&ui, id).is_empty());
    ui.set_enabled(id, false);
    let at = centre(&mut ui, "On");
    press_at(&mut ui, at, 1, Mods::default());
    ui.activate_item(id, 0);
    assert!(chosen(&ui, id).is_empty() && actions(&mut ui).is_empty());
}

#[test]
fn a_range_skips_disabled_rows() {
    let items = [ListItem::new("A"), ListItem::new("B").enabled(false), ListItem::new("C")];
    let (mut ui, id) = screen(List::new(items).mode(SelectionMode::Multiple), (200, 160));
    press(&mut ui, Key::Space);
    ui.key(Key::Down, SHIFT);
    ui.key(Key::Down, SHIFT);
    assert_eq!(chosen(&ui, id), [0, 2]);
    let at = centre(&mut ui, "C");
    press_at(&mut ui, at, 1, SHIFT);
    assert_eq!(chosen(&ui, id), [0, 2]);
}

#[test]
fn list_in_a_scroll_area_is_revealed() {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), (200, 100), Scroll::new());
    let holder = ui.add(ui.root(), Flex::column().pad(10));
    let id = ui.add(holder, List::new(names(8)));
    ui.layout();
    ui.focus_on(Some(id));
    press(&mut ui, Key::End);
    let r = ui.access().iter().find(|n| n.access.name == "Item 0007").unwrap().rect;
    assert!(r[1] >= 0 && r[3] <= 100, "{r:?}");
}

fn table() -> Table {
    Table::new(vec![Column::new("Name", 90), Column::new("Size", 60).align(Align::End), Column::new("Kind", 70).sortable(false)])
        .row(["beta", "100", "Text"])
        .row(["Alpha", "9", "Image"])
        .row(["gamma", "20", "Text"])
        .resizable(true)
}

fn order(ui: &Ui, id: NodeId) -> Vec<usize> {
    ui.get::<Table>(id).unwrap().order().to_vec()
}

#[test]
fn table_sorts_from_the_header() {
    let (mut ui, id) = screen(table(), (260, 160));
    let at = centre(&mut ui, "Name");
    press_at(&mut ui, at, 1, Mods::default());
    assert_eq!(order(&ui, id), [1, 0, 2], "ignores case");
    press_at(&mut ui, at, 1, Mods::default());
    assert_eq!(order(&ui, id), [2, 0, 1]);
    let at = centre(&mut ui, "Size");
    press_at(&mut ui, at, 1, Mods::default());
    assert_eq!(order(&ui, id), [1, 2, 0], "numbers as numbers");
    assert_eq!(actions(&mut ui), [Action::Value(0), Action::Value(0), Action::Value(1)]);
    let at = centre(&mut ui, "Kind");
    press_at(&mut ui, at, 1, Mods::default());
    assert!(actions(&mut ui).is_empty());
    let size = ui.access().into_iter().find(|n| n.access.name == "Size").unwrap();
    assert_eq!((size.access.role, size.access.sorted), (Role::ColumnHeader, Some(true)));
}

#[test]
fn table_keyboard_rows_and_header() {
    let (mut ui, id) = screen(table().sorted(0, true), (260, 160));
    press(&mut ui, Key::Down);
    assert_eq!(actions(&mut ui), [Action::Select(0)], "data index of the second line");
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Right);
    press(&mut ui, Key::Enter);
    assert_eq!(ui.get::<Table>(id).unwrap().sort(), Some((1, true)));
    ui.key(Key::Right, SHIFT);
    assert_eq!(ui.get::<Table>(id).unwrap().columns()[1].width, 68);
    actions(&mut ui);
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Enter);
    assert_eq!(actions(&mut ui).last(), Some(&Action::Click));
}

#[test]
fn table_column_drag_and_sideways_scroll() {
    let (mut ui, id) = screen(table(), (180, 160));
    let header = ui.access().into_iter().find(|n| n.access.name == "Name").unwrap().rect;
    let (x, y) = (header[2], (header[1] + header[3]) / 2);
    ui.pointer_move(x, y);
    assert_eq!(ui.cursor(), Cursor::SizeHorizontal);
    ui.pointer_down(x, y, 1, Button::Main, Mods::default());
    ui.pointer_move(x + 30, y);
    ui.pointer_up(x + 30, y);
    assert_eq!(ui.get::<Table>(id).unwrap().columns()[0].width, 120);
    assert_eq!(order(&ui, id), [0, 1, 2], "a drag does not sort");
    // the columns no longer fit: arrows move sideways
    let before = ui.access().into_iter().find(|n| n.access.name == "Name").unwrap().rect[2];
    press(&mut ui, Key::Right);
    let after = ui.access().into_iter().find(|n| n.access.name == "Name").unwrap().rect[2];
    assert!(after < before);
}

fn nodes() -> Vec<TreeNode> {
    vec![
        TreeNode::new(1, "Inbox").icon(Icon::Inbox).expanded(true).child(TreeNode::new(11, "Work").child(TreeNode::new(111, "Reports"))).child(TreeNode::new(12, "Home")),
        TreeNode::new(2, "Sent"),
        TreeNode::new(3, "Archive").child(TreeNode::new(31, "2025")),
    ]
}

#[test]
fn tree_keyboard() {
    let (mut ui, id) = screen(Tree::new(nodes()), (220, 250));
    let chosen = |ui: &Ui| ui.get::<Tree>(id).unwrap().selection();
    press(&mut ui, Key::Down);
    press(&mut ui, Key::Down);
    assert_eq!(chosen(&ui), Some(11));
    press(&mut ui, Key::Right);
    assert_eq!(actions(&mut ui).last(), Some(&Action::Open(true)));
    assert_eq!(ui.get::<Tree>(id).unwrap().toggled(), Some(11));
    press(&mut ui, Key::Right);
    assert_eq!(chosen(&ui), Some(111));
    press(&mut ui, Key::Left);
    assert_eq!(chosen(&ui), Some(11), "to the parent");
    press(&mut ui, Key::Left);
    assert_eq!(actions(&mut ui).last(), Some(&Action::Open(false)));
    ui.type_char('a');
    assert_eq!(chosen(&ui), Some(3));
    ui.type_char('*');
    assert!(ui.access().iter().any(|n| n.access.name == "2025"));
}

#[test]
fn tree_mouse_and_access() {
    let (mut ui, id) = screen(Tree::new(nodes()).selected(12), (220, 250));
    let row = ui.access().into_iter().find(|n| n.access.name == "Inbox").unwrap();
    assert_eq!(row.access.expanded, Some(true));
    // the expand mark is the square at the start of the row
    press_at(&mut ui, (row.rect[0] + 10, row.rect[1] + 5), 1, Mods::default());
    let tree = ui.get::<Tree>(id).unwrap();
    assert_eq!(tree.selection(), Some(1), "collapsing takes the selection from inside");
    assert!(!ui.access().iter().any(|n| n.access.name == "Home"));
    let at = centre(&mut ui, "Archive");
    actions(&mut ui);
    press_at(&mut ui, at, 2, Mods::default());
    assert_eq!(actions(&mut ui), [Action::Select(3), Action::Open(true), Action::Click]);
    let child = ui.access().into_iter().find(|n| n.access.name == "2025").unwrap();
    assert_eq!((child.access.role, child.access.position), (Role::TreeItem, Some((1, 1))));
}

fn mail() -> List {
    let items = [
        ListItem::new("Ada Lovelace").secondary("Notes on the engine").icon(Icon::Inbox),
        ListItem::new("Grace Hopper").secondary("The compiler works").icon(Icon::Star),
        ListItem::new("Disabled row").secondary("Cannot be chosen").icon(Icon::Trash).enabled(false),
        ListItem::new("Alan Turing").secondary("A question").icon(Icon::Inbox),
    ];
    List::new(items).mode(SelectionMode::Multiple).visible_rows(3)
}

#[test]
fn partial_repaint() {
    let (mut ui, _) = screen(mail(), (260, 140));
    press(&mut ui, Key::Down);
    ui.wheel(50, 50, 17);
    assert_partial_repaint(&mut ui, (260, 140));
    let (mut ui, _) = screen(table().sorted(1, false).visible_rows(2), (200, 110));
    assert_partial_repaint(&mut ui, (200, 110));
    let (mut ui, _) = screen(Tree::new(nodes()).selected(11).visible_rows(3), (220, 100));
    assert_partial_repaint(&mut ui, (220, 100));
}

#[test]
fn sheet() {
    let mut tiles = Vec::new();

    let (mut ui, _) = screen(mail(), (250, 190));
    press(&mut ui, Key::Space);
    press(&mut ui, Key::Down);
    ui.key(Key::Down, SHIFT);
    let at = centre(&mut ui, "Ada");
    ui.pointer_move(at.0, at.1);
    tiles.push((0, 0, shot_ui(&mut ui, (250, 190))));

    let (mut ui, _) = screen(table().sorted(0, true).visible_rows(5), (250, 190));
    press(&mut ui, Key::Down);
    tiles.push((255, 0, shot_ui(&mut ui, (250, 190))));

    let (mut ui, _) = screen(Tree::new(nodes()).selected(11).visible_rows(6), (250, 190));
    press(&mut ui, Key::Right);
    tiles.push((510, 0, shot_ui(&mut ui, (250, 190))));

    // scrolled, narrower than its columns and with more rows than fit
    let mut wide = table().visible_rows(2);
    wide.set_rows((0..20).map(|i| vec![format!("file {i}"), format!("{}", i * 7), "Text".into()]).collect());
    let (mut ui, _) = screen(wide, (170, 120));
    press(&mut ui, Key::Up);
    press(&mut ui, Key::Right);
    tiles.push((0, 195, shot_ui(&mut ui, (170, 120))));

    let (mut ui, id) = screen(List::new(names(40)).selected(1).visible_rows(4), (250, 120));
    ui.set_enabled(id, false);
    tiles.push((255, 195, shot_ui(&mut ui, (250, 120))));

    // three lines, inset, with lines between the rows and no frame
    let note = |title: &str, day: &str| ListItem::new(title).strong().trailing(day).secondary("Milk and bread").tertiary(Some(Icon::Folder), "Home");
    let notes = List::new([note("Shopping", "9:41"), note("Trip", "Monday"), note("A title too long for its line", "12/01")]).frameless().separators();
    let (mut ui, _) = screen(notes, (250, 120));
    ui.set_token("uui.size.list-inset", Some(Value::Px(8)));
    ui.set_token("uui.size.row-3", Some(Value::Px(50)));
    tiles.push((510, 195, shot_ui(&mut ui, (250, 120))));

    let mut sheet = uui_testkit::Shot { width: 760, height: 320, pixels: vec![0x00A0_B0A0; 760 * 320] };
    for (x, y, part) in tiles {
        for row in 0..part.height {
            for col in 0..part.width {
                sheet.pixels[((y + row) * sheet.width + x + col) as usize] = part.at(col, row);
            }
        }
    }
    check(env!("CARGO_MANIFEST_DIR"), "lists", &sheet);
}

#[test]
fn typing_skips_disabled_rows() {
    let (mut ui, id) = screen(List::new([ListItem::new("Ann"), ListItem::new("Bea").enabled(false), ListItem::new("Bob")]), (200, 150));
    ui.focus_on(Some(id));
    ui.type_char('b');
    assert_eq!(chosen(&ui, id), [2]);
}

#[test]
fn a_long_tree_exposes_only_what_shows() {
    let root = (1..500).fold(TreeNode::new(0, "Root").expanded(true), |n, i| n.child(TreeNode::new(i, "Node")));
    let (mut ui, id) = screen(Tree::new(vec![root]).visible_rows(4), (200, 200));
    ui.focus_on(Some(id));
    press(&mut ui, Key::End);
    assert_eq!(ui.get::<Tree>(id).unwrap().selection(), Some(499));
    let shown = ui.access().iter().filter(|n| n.access.role == Role::TreeItem).count();
    assert!(shown <= 6, "{shown}");
}

#[test]
fn a_sort_is_a_total_order() {
    let cells = ["10", "9", "9a", "", " 2", "-3", "abc", "ABC", "1b", "99999999999999999999", "007"];
    let sorted = |cells: &[&str], up| {
        let mut t = Table::new(vec![Column::new("A", 60)]).sorted(0, up);
        t.set_rows(cells.iter().map(|c| vec![(*c).into()]).collect());
        t.order().iter().map(|i| cells[*i].to_lowercase()).collect::<Vec<_>>()
    };
    // the same cells in any order give the same table
    let all = sorted(&cells, true);
    assert_eq!(all[..4], ["-3", " 2", "007", "9"]);
    for turn in 0..cells.len() {
        let mut c = cells;
        c.rotate_left(turn);
        assert_eq!(sorted(&c, true), all);
        c.reverse();
        assert_eq!(sorted(&c, true), all);
        let mut down = sorted(&c, false);
        down.reverse();
        assert_eq!(down, all);
    }
}

#[test]
fn a_row_goes_to_its_place() {
    let cells = ["b", "10", "a", "B", "9", "a", "", "10"];
    for ascending in [true, false] {
        let one_by_one = cells.iter().fold(Table::new(vec![Column::new("A", 60)]).sorted(0, ascending), |t, c| t.row([*c]));
        let mut at_once = Table::new(vec![Column::new("A", 60)]).sorted(0, ascending);
        at_once.set_rows(cells.iter().map(|c| vec![(*c).into()]).collect());
        assert_eq!(one_by_one.order(), at_once.order());
    }
}

#[test]
fn a_range_does_not_start_in_rows_that_are_gone() {
    let (mut ui, id) = screen(List::new(names(20)).mode(SelectionMode::Multiple), (200, 200));
    press(&mut ui, Key::End);
    ui.get_mut::<List>(id).unwrap().set_items(names(3));
    ui.key(Key::Down, SHIFT);
    assert_eq!(chosen(&ui, id), [0]);

    let (mut ui, id) = screen(Table::new(vec![Column::new("A", 60)]).mode(SelectionMode::Multiple), (200, 200));
    let rows = |n: usize| (0..n).map(|i| vec![i.to_string()]).collect::<Vec<_>>();
    ui.get_mut::<Table>(id).unwrap().set_rows(rows(20));
    press(&mut ui, Key::End);
    ui.get_mut::<Table>(id).unwrap().set_rows(rows(3));
    ui.key(Key::Down, SHIFT);
    assert_eq!(ui.get::<Table>(id).unwrap().selection().iter().copied().collect::<Vec<_>>(), [0]);
}

/// Lists, trees and tables ask for the frame of a list, in the corner the theme
/// gives it; a theme without one gets the frame of a field and the view.
#[test]
fn lists_trees_and_tables_have_a_frame_of_their_own() {
    let size = (200, 120);
    let build = |style: Box<dyn Style>, kind: usize| {
        let mut ui = uui_testkit::ui(style, Box::new(Plain::default()), size, Flex::column().align(Align::Stretch));
        let root = ui.root();
        match kind {
            0 => ui.add(root, List::new(names(3))),
            1 => ui.add(root, Tree::new(nodes())),
            _ => ui.add(root, table()),
        };
        ui.set_token("uui.corner.card", Some(Value::Px(12)));
        shot_ui(&mut ui, size)
    };
    for kind in 0..3 {
        let look = uui_testkit::Recorder::default();
        build(Box::new(look.clone()), kind);
        assert_eq!(look.painted(|c| c == Common::ListFrame).len(), 1, "{kind}");
        assert!(look.painted(|c| matches!(c, Common::Field { .. })).is_empty(), "{kind}");
    }
    // the rows stay off the corners of that frame: its card is rounder
    let look = uui_testkit::Recorder::default();
    let round = build(Box::new(look), 2);
    let plain = build(Box::<Plain>::default(), 2);
    assert_ne!(round.at(3, 2), plain.at(3, 2));
}

#[test]
fn a_button_in_a_row_does_not_choose_it() {
    let items = || (0..3u32).map(|i| ListItem::new(&format!("Item {i}")).action(Icon::More, "More", 10 + i));
    let (mut ui, id) = screen(List::new(items()), (300, 300));
    let r = ui.rect(id);
    let row = (r[3] - r[1]) / 3;
    let middle = |i: i32| r[1] + row * i + row / 2;
    press_at(&mut ui, (r[2] - 14, middle(1)), 1, Mods::default());
    assert_eq!((actions(&mut ui), chosen(&ui, id)), (vec![Action::Command(11)], vec![]));
    // gone from it before the button of the mouse goes up
    ui.pointer_down(r[2] - 14, middle(1), 1, Button::Main, Mods::default());
    ui.pointer_up(r[0] + 10, middle(1));
    assert_eq!((actions(&mut ui), chosen(&ui, id)), (vec![], vec![]));
    press_at(&mut ui, (r[0] + 10, middle(2)), 1, Mods::default());
    assert_eq!((actions(&mut ui), chosen(&ui, id)), (vec![Action::Select(2)], vec![2]));
    // the arrow to the end goes to it, and back
    for key in [Key::Right, Key::Enter, Key::Left, Key::Enter, Key::Right, Key::Up, Key::Space] {
        assert!(press(&mut ui, key), "{key:?}");
    }
    assert_eq!(actions(&mut ui), [Action::Command(12), Action::Click, Action::Select(1)]);
    // assistive technology finds it after its row
    let (names, all): (Vec<_>, Vec<_>) = ui.access().iter().filter(|n| n.access.role == Role::Button || n.access.role == Role::Row).map(|n| (n.access.name.clone(), n.access.role)).unzip();
    assert_eq!((names.len(), all[1]), (6, Role::Button), "{names:?}");
}

#[test]
fn the_focus_goes_back_from_a_button_to_its_row() {
    let (mut ui, id) = screen(List::new([ListItem::new("Ana").action(Icon::More, "More", 1), ListItem::new("Bia")]), (300, 300));
    ui.focus_on(Some(id));
    for back in ["letter", "home"] {
        press(&mut ui, Key::Home);
        press(&mut ui, Key::Right);
        ui.tick(5000);
        shot_ui(&mut ui, (300, 300));
        ui.take_damage();
        assert!(if back == "home" { press(&mut ui, Key::Home) } else { ui.type_char('a') });
        assert!(!ui.take_damage().is_empty(), "{back}: the ring of the button stays there");
    }
}

#[test]
fn marks_say_how_many_can_be_chosen() {
    let days = ["Monday", "Tuesday", "Wednesday"];
    for (mark, end) in [(RowMark::Check, false), (RowMark::Switch, true)] {
        let (mut ui, id) = screen(List::new(days).marks(mark, end), (300, 300));
        for name in ["Monday", "Wednesday", "Monday"] {
            let at = centre(&mut ui, name);
            press_at(&mut ui, at, 1, Mods::default());
        }
        assert_eq!(chosen(&ui, id), [2], "{mark:?}");
    }
    let (mut ui, id) = screen(List::new(days).marks(RowMark::Radio, false), (300, 300));
    for name in ["Monday", "Wednesday", "Wednesday"] {
        let at = centre(&mut ui, name);
        press_at(&mut ui, at, 1, Mods::default());
    }
    assert_eq!(chosen(&ui, id), [2]);
}

#[test]
fn a_segmented_list_and_words_over_a_row_keep_the_partial_paint() {
    let item = |i| ListItem::new(&format!("Item {i}")).overline("Over").person("Ana Lima").secondary("Below").action(Icon::More, "More", i);
    let (mut ui, id) = screen(List::new((0..20).map(item)).segmented().visible_rows(4), (300, 300));
    let r = ui.rect(id);
    ui.pointer_move(r[0] + 40, r[1] + 40);
    assert_partial_repaint(&mut ui, (300, 300));
    ui.pointer_move(r[2] - 20, r[1] + 40);
    assert_partial_repaint(&mut ui, (300, 300));
    press(&mut ui, Key::Down);
    assert_partial_repaint(&mut ui, (300, 300));
    press(&mut ui, Key::Right);
    assert_partial_repaint(&mut ui, (300, 300));
}
