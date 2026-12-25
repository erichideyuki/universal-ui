// SPDX-License-Identifier: MPL-2.0

//! What opens over a window from right to left.

#[path = "../../uui-controls/tests/walk/mod.rs"]
mod walk;

use std::cell::RefCell;
use std::rc::Rc;

use uui_controls::{Button, Icon, Label, ListItem};
use uui_core::*;
use uui_overlays::*;
use uui_testkit::{BlockText, Call, Calls, Plain, shot, ui};

const SIZE: (i32, i32) = (420, 300);

fn entries() -> Vec<MenuEntry> {
    let inner = |n| vec![MenuEntry::new(n, "a.txt"), MenuEntry::new(n + 1, "b.txt").submenu(vec![MenuEntry::new(n + 2, "deep")])];
    vec![
        MenuEntry::new(1, "New").icon(Icon::File).shortcut("Ctrl+N"),
        MenuEntry::separator(),
        MenuEntry::new(3, "Wrap lines").checked(true),
        MenuEntry::new(5, "Recent").submenu(inner(50)),
        MenuEntry::new(6, "\u{5D0}\u{5D1} (12)").submenu(inner(60)),
    ]
}

fn page() -> Ui {
    let mut ui = ui(Box::new(Plain::default()), Box::new(Plain::default()), SIZE, Flex::column().pad(10).gap(8).align(Align::Start));
    let root = ui.root();
    ui.add(root, MenuButton::new("File", entries()));
    ui.add(root, MenuButton::overflow("More", entries()));
    ui
}

#[test]
fn turned_over_twice_they_are_the_same() {
    walk::walk("menus", SIZE, 250, page, |_| {});
    walk::walk("list", SIZE, 60, page, |ui| {
        let items = (0..20).map(|i| ListItem { icon: Some(Icon::Reply), ..ListItem::new(&format!("Option {i}")) });
        ui.open_layer(Box::new(PopupList::new(items).selected(Some(2)).max_rows(5)), Layer { modal: true, light: false, ..Dialog::layer() }, None);
    });
    walk::walk("drawer", SIZE, 40, page, |ui| {
        let drawer = Drawer::new("Places").show(ui);
        ui.add(drawer, Label::new("Inside"));
    });
    walk::walk("message", SIZE, 40, page, |ui| _ = Snackbar::new("Moved to the bin").action(9, "Undo").timeout(None).show(ui));
}

const SHAPES: [DialogShape; 6] = [DialogShape::WindowsClassic, DialogShape::Windows, DialogShape::Macos, DialogShape::Gnome, DialogShape::Kde, DialogShape::Ios];
const TEXT: &str = "\u{5D0}\u{5D1}\u{5D2} \u{5D3}\u{5D4}\u{5D5} (12) \u{5D6}\u{5D7} the file (notes.txt), which was changed, and all of its older copies too\nNo way back.";

fn dialog(ui: &mut Ui, shape: DialogShape) {
    let made = Dialog::new("Delete?", TEXT).shape(shape).icon(Icon::Warning);
    let made = made.button(1, "Delete", ButtonRole::Destructive).button(2, "Keep", ButtonRole::Affirmative).button(3, "Cancel", ButtonRole::Cancel);
    let nodes = made.show(ui);
    ui.add(nodes.body, Button::new("More"));
}

#[test]
fn every_dialog() {
    for shape in SHAPES {
        walk::walk(&format!("{shape:?}"), SIZE, 25, page, |ui| dialog(ui, shape));
    }
}

/// A line of the message is one of its paragraph, as in a label.
#[test]
fn the_lines_of_a_message_know_their_paragraph() {
    for direction in [Direction::Ltr, Direction::Rtl] {
        let log: Rc<RefCell<Vec<Call>>> = Rc::default();
        let engine = Calls { engine: BlockText::default(), log: Rc::clone(&log) };
        let mut ui = Ui::new(Env::new(Box::new(Plain::default()), Box::new(Plain::default()), Box::new(engine)), Flex::column());
        ui.set_direction(direction);
        ui.resize(SIZE.0, SIZE.1);
        dialog(&mut ui, DialogShape::Windows);
        ui.layout();
        log.take();
        shot(SIZE.0, SIZE.1, 0, |t| ui.paint(t));
        let drawn: Vec<String> = log.take().into_iter().filter_map(|c| if let Call::Draw(_, s, _) = c { Some(s) } else { None }).collect();
        let message = ui.access().iter().find(|n| n.access.name == TEXT).unwrap().rect;
        let lines = ui.env.wrap(TextRole::Body, TEXT, message[2] - message[0]);
        assert!(lines.len() > 2);
        for &(from, to) in &lines {
            shot(SIZE.0, 40, 0, |t| ui.env.draw_text(t, TextRole::Body, Run::line(TEXT, (from, to)), [0, 0, message[2] - message[0], 20], Align::Start, 0));
            let Some(Call::Draw(_, want, _)) = log.take().pop() else { panic!("nothing drawn") };
            assert!(drawn.contains(&want), "{want} is not in {drawn:?}");
        }
    }
}
