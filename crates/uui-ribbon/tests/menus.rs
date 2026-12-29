// SPDX-License-Identifier: MPL-2.0

//! What is in the menus that are made of the ribbon, what it tells the app, and what it leaves behind.

mod common;

use std::rc::Rc;

use common::*;
use uui_core::*;
use uui_overlays::{ItemPainter, PaintedItem};
use uui_ribbon::*;

const SIZE: (i32, i32) = (900, 420);

fn open(w: &mut Window, name: &str) {
    let n = w.all(name).into_iter().rfind(|n| n.access.role == Role::MenuItem).unwrap_or_else(|| panic!("{name}: {:?}", w.names()));
    assert!(w.ui.access_do(n.id, n.item, AccessAction::Expand), "{name}");
    w.ui.layout();
}

fn choose(w: &mut Window, name: &str) {
    let n = w.all(name).into_iter().rfind(|n| n.access.role != Role::Group).unwrap_or_else(|| panic!("{name}: {:?}", w.names()));
    assert!(w.ui.access_do(n.id, n.item, AccessAction::Activate), "{name}");
    w.ui.layout();
}

#[test]
fn a_menu_of_a_tab_has_the_boxes_galleries_and_components() {
    let mut w = Window::bars("w10", SIZE);
    w.commands();
    w.click("Home");
    open(&mut w, "Style");
    choose(&mut w, "Heading 1");
    assert_eq!((w.ribbon().chosen(STYLE), w.commands(), w.ui.layer_count()), (Some(4), vec![STYLE], 0));
    // an action at the foot of the list
    w.click("Home");
    open(&mut w, "Style");
    choose(&mut w, "New style from the text…");
    assert_eq!((w.commands(), w.ui.layer_count()), (vec![NEWSTYLE], 0));
    // a list with a heading: the number is that of the name
    w.click("Home");
    open(&mut w, "Font");
    open(&mut w, "Font");
    choose(&mut w, "Cambria");
    assert_eq!((w.ribbon().chosen(FONT), w.commands()), (Some(1), vec![FONT]));
    // the settings of a large group are at the end of its submenu, and those of a small one in line
    w.click("Home");
    assert!(w.has("Styles: Settings…"));
    open(&mut w, "Font");
    choose(&mut w, "Font: Settings…");
    assert_eq!((w.commands(), w.ui.layer_count()), (vec![FONT_SETTINGS], 0));
    // a component of the app: what it tells that is no command stays in
    w.click("Insert");
    open(&mut w, "Table");
    w.click("Done");
    assert_eq!((w.commands(), w.ui.layer_count()), (vec![], 2));
}

#[test]
fn what_happens_to_the_ribbon_is_told() {
    let mut w = Window::new("w10", SIZE);
    let told = |w: &mut Window| {
        let mut out = Vec::new();
        while let Some(e) = w.ui.poll() {
            if let Action::Command(c) = e.action
                && c >= Ribbon::CHANGED
            {
                assert!(w.nodes.is_from(e.source));
                out.push(c);
            }
        }
        out
    };
    w.click("Insert");
    assert_eq!(told(&mut w), [Ribbon::CHANGED]);
    w.click("Collapse into toolbars");
    assert_eq!(told(&mut w), [Ribbon::CHANGED]);
    w.click("Toolbars");
    w.click("Lock the toolbars");
    assert_eq!(told(&mut w), [Ribbon::CHANGED]);
    let strip = w.find("Home").id;
    w.ui.focus_on(Some(strip));
    w.click("Show the ribbon");
    told(&mut w);
    w.click("File");
    assert_eq!(told(&mut w), [Ribbon::VISITED]);
    w.key(Key::Escape);
    assert!(told(&mut w).contains(&Ribbon::LEFT));
}

struct Nothing;

impl ItemPainter for Nothing {
    fn paint(&self, _: &mut Paint<'_>, _: &PaintedItem<'_>) -> bool {
        false
    }
}

#[test]
fn nothing_is_left_of_a_ribbon_that_is_taken_out() {
    let painter: Rc<dyn ItemPainter> = Rc::new(Nothing);
    for _ in 0..3 {
        let styles = styles().painter(painter.clone(), 30, 66);
        let tabs = vec![RibbonTab::groups("Home", vec![RibbonGroup::columns("styles", "Styles", uui_controls::Icon::Theme, vec![Tool::new(STYLE, "Style", uui_controls::Icon::Theme, ToolKind::Gallery(styles))])])];
        let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", tabs));
        uui_testkit::shot_ui(&mut w.ui, w.size);
        w.click("Collapse into toolbars");
        w.click("Home");
        open(&mut w, "Style");
        uui_testkit::shot_ui(&mut w.ui, w.size);
        w.ui.remove(w.nodes.ribbon);
        w.ui.layout();
        uui_testkit::shot_ui(&mut w.ui, w.size);
        // the tree is gone, or what it keeps of the closed layers
        drop(w);
        assert_eq!(Rc::strong_count(&painter), 1);
    }
}
