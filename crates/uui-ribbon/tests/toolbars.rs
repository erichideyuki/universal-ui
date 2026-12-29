// SPDX-License-Identifier: MPL-2.0

//! Moving, locking, hiding and changing toolbars (`docs/ribbon.md` §1.6 and §1.7).

mod common;

use common::*;
use uui_core::*;
use uui_ribbon::*;
use uui_testkit::{assert_accessible, assert_partial_repaint};

const SIZE: (i32, i32) = (900, 420);
const LOOKS: [&str; 3] = ["w10", "macos", "material"];
const START: &str = "top=clipboard,font,styles/paragraph,editing";

/// The middle of the handle of a toolbar.
fn handle(w: &mut Window, bar: &str) -> (i32, i32) {
    Window::centre(w.find(&format!("Move {bar}")).rect)
}

fn drop_on(w: &mut Window, bar: &str, to: (i32, i32)) -> String {
    let from = handle(w, bar);
    w.drag(from, to, Mods::default());
    w.release(to);
    w.text()
}

#[test]
fn a_toolbar_is_carried_to_every_place() {
    for style in LOOKS {
        let mut w = Window::bars(style, SIZE);
        assert_eq!(w.text(), START);
        // before the first of its row
        let first = handle(&mut w, "Clipboard");
        assert_eq!(drop_on(&mut w, "Styles", (first.0, first.1)), "top=styles,clipboard,font/paragraph,editing", "{style}");
        // to the other row
        let paragraph = handle(&mut w, "Paragraph");
        let text = drop_on(&mut w, "Styles", (880, paragraph.1));
        assert_eq!(text, "top=clipboard,font/paragraph,editing,styles", "{style}");
        // each side
        assert_eq!(drop_on(&mut w, "Styles", (4, 300)), "top=clipboard,font/paragraph,editing;start=styles", "{style}");
        assert_eq!(drop_on(&mut w, "Styles", (896, 300)), "top=clipboard,font/paragraph,editing;end=styles", "{style}");
        assert_eq!(drop_on(&mut w, "Styles", (400, 416)), "top=clipboard,font/paragraph,editing;bottom=styles", "{style}");
        // loose over the document
        let text = drop_on(&mut w, "Styles", (400, 250));
        assert!(text.starts_with("top=clipboard,font/paragraph,editing;loose=styles@"), "{style}: {text}");
        assert_accessible(&mut w.ui);
        assert_partial_repaint(&mut w.ui, w.size);
        // two clicks on its title put it back where it was, and again let it go
        let title = Window::centre(w.find("Move Styles").rect);
        w.click_at(title.0, title.1);
        w.ui.pointer_down(title.0, title.1, 2, Button::Main, Mods::default());
        w.ui.pointer_up(title.0, title.1);
        w.ui.layout();
        assert_eq!(w.text(), "top=clipboard,font/paragraph,editing;bottom=styles", "{style}");
        w.double_click("Move Styles");
        assert_eq!(w.text(), text, "{style}");
    }
}

#[test]
fn while_it_is_carried_its_place_stays_and_escape_takes_it_back() {
    for style in LOOKS {
        let mut w = Window::bars(style, SIZE);
        let next = w.find("Move Styles").rect;
        let from = handle(&mut w, "Font");
        w.drag(from, (300, 300), Mods::default());
        assert_eq!(w.find("Move Styles").rect, next, "the gap of the carried one stays");
        assert!(w.find("Move Font").rect[1] > 200, "it is loose under the pointer");
        w.picture(&format!("{style}-drag"));
        assert_partial_repaint(&mut w.ui, w.size);
        assert!(w.key(Key::Escape), "{style}");
        w.release((300, 300));
        assert_eq!(w.text(), START);
        // a line shows where it will stay
        let styles = handle(&mut w, "Styles");
        let from = handle(&mut w, "Font");
        w.drag(from, (880, styles.1), Mods::default());
        w.picture(&format!("{style}-drag-line"));
        assert_partial_repaint(&mut w.ui, w.size);
        w.release((880, styles.1));
        assert_eq!(w.text(), "top=clipboard,styles,font/paragraph,editing");
        // to a side that has nothing: a band
        let from = handle(&mut w, "Font");
        w.drag(from, (4, 300), Mods::default());
        w.picture(&format!("{style}-drag-band"));
        w.release((4, 300));
        assert!(w.text().ends_with("start=font"));
        // Ctrl keeps it loose
        let from = handle(&mut w, "Clipboard");
        w.drag(from, (4, 200), Mods { ctrl: true, ..Mods::default() });
        w.release((4, 200));
        assert!(w.text().contains("loose=clipboard@"), "{}", w.text());
        // a press that does not move is not a drag
        let from = handle(&mut w, "Styles");
        let before = w.text();
        w.click_at(from.0, from.1);
        assert_eq!(w.text(), before);
    }
}

#[test]
fn a_loose_one_takes_other_shapes_and_stays_in_the_window() {
    let mut w = Window::bars("w9x", SIZE);
    let id = w.nodes.ribbon;
    Ribbon::set_arrangement(&mut w.ui, id, Arrangement::new().loose("font", Loose { x: 100, y: 150, width: 400 }));
    w.ui.layout();
    let wide = w.all("Font").into_iter().find(|n| n.access.role == Role::ToolBar).unwrap().rect;
    let edge = (wide[2] - 2, (wide[1] + wide[3]) / 2);
    w.drag(edge, (wide[0] + 90, edge.1), Mods::default());
    w.release((wide[0] + 90, edge.1));
    let narrow = w.all("Font").into_iter().find(|n| n.access.role == Role::ToolBar).unwrap().rect;
    assert!(narrow[2] < wide[2] && narrow[3] > wide[3], "{wide:?} {narrow:?}");
    w.picture("w9x-reshaped");
    assert_partial_repaint(&mut w.ui, w.size);
    // pushed into a smaller window, and back when there is room
    Ribbon::set_arrangement(&mut w.ui, id, Arrangement::new().loose("font", Loose { x: 700, y: 300, width: 100 }));
    w.ui.resize(400, 250);
    w.ui.layout();
    let pushed = w.ui.access().into_iter().find(|n| n.access.role == Role::ToolBar && n.access.name == "Font").unwrap().rect;
    assert!(pushed[2] <= 400 && pushed[3] <= 250, "{pushed:?}");
    w.ui.resize(1000, 600);
    w.ui.layout();
    let back = w.ui.access().into_iter().find(|n| n.access.role == Role::ToolBar && n.access.name == "Font").unwrap().rect;
    assert_eq!((back[0], back[1]), (700, 300));
    // its button hides it
    w.click("Hide Font");
    assert_eq!(w.text(), "");
}

#[test]
fn a_loose_one_is_in_one_row_or_in_rows_of_about_the_same_length() {
    for style in THEMES {
        let tools: Vec<Tool> = (0..7).map(|i| Tool::new(i + 1, &format!("Tool {i}"), uui_controls::Icon::Copy, ToolKind::Button)).collect();
        let ribbon = Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![RibbonGroup::rows("g", "Group", uui_controls::Icon::Copy, vec![tools])])]);
        let mut w = Window::with(style, SIZE, ribbon.form_at_first(Form::Toolbars).arrangement(Arrangement::new().top(&["g"])));
        let rows = |w: &mut Window| {
            let mut rows: Vec<(i32, usize)> = Vec::new();
            for i in 0..7 {
                let y = w.find(&format!("Tool {i}")).rect[1];
                match rows.last_mut().filter(|r| r.0 == y) {
                    Some(r) => r.1 += 1,
                    None => rows.push((y, 1)),
                }
            }
            rows.into_iter().map(|r| r.1).collect::<Vec<_>>()
        };
        // nobody gave it a shape
        let text = drop_on(&mut w, "Group", (300, 250));
        assert!(text.ends_with(",0"), "{style}: {text}");
        assert_eq!(rows(&mut w), [7], "{style}");
        let bar = w.bar("Group").rect;
        // its title and its button are clear of round corners
        let (title, close) = (w.find("Move Group").rect, w.find("Hide Group").rect);
        assert!(title[2] <= close[0], "{style}");
        if ["winui", "macos", "ios", "material"].contains(&style) {
            assert!(title[0] - bar[0] >= 5 && bar[2] - close[2] >= 5, "{style}: {title:?} and {close:?} in {bar:?}");
        }
        // the user drags its side, a little at a time
        let id = w.nodes.ribbon;
        let mut last = 1;
        for width in (20..bar[2] - bar[0]).rev() {
            Ribbon::set_arrangement(&mut w.ui, id, Arrangement::new().loose("g", Loose { x: 100, y: 150, width }));
            let now = rows(&mut w);
            assert!(now.len() >= last && now.iter().max().unwrap() - now.iter().min().unwrap() <= 1, "{style} {width}: {now:?}");
            last = now.len();
        }
        assert!(last > 3, "{style}");
    }
}

#[test]
fn the_keyboard_carries_it() {
    for style in LOOKS {
        let mut w = Window::bars(style, SIZE);
        w.focus("Move Font");
        w.key(Key::Enter);
        w.picture(&format!("{style}-carried"));
        assert_partial_repaint(&mut w.ui, w.size);
        w.key(Key::Left);
        assert_eq!(w.text(), "top=font,clipboard,styles/paragraph,editing", "{style}");
        assert!(w.names().iter().any(|n| n == "Font: Top, row 1, place 1"), "{:?}", w.names());
        w.key(Key::Down);
        assert_eq!(w.text(), "top=clipboard,styles/font,paragraph,editing", "{style}");
        w.key(Key::Escape);
        assert_eq!(w.text(), START);
        w.key(Key::Enter);
        for _ in 0..3 {
            w.key(Key::Down);
        }
        let text = w.text();
        assert!(text.contains("loose=font@"), "{style}: {text}");
        w.key(Key::Right);
        assert_ne!(w.text(), text);
        w.key(Key::Enter);
        let text = w.text();
        w.key(Key::Left);
        assert_eq!(w.text(), text, "it is put down: the arrows go among its tools");
        assert_accessible(&mut w.ui);
    }
}

#[test]
fn the_menu_of_the_toolbars_hides_shows_and_locks() {
    for style in LOOKS {
        let mut w = Window::bars(style, SIZE);
        w.click("Toolbars");
        assert_eq!(w.ui.layer_count(), 1);
        // by tab, and it stays open while they are ticked
        let home = w.all("Home").into_iter().find(|n| n.access.role == Role::MenuItem && n.access.popup.is_some() && n.id != w.ui.access()[1].id).expect("the tab in the menu");
        w.ui.access_do(home.id, home.item, AccessAction::Expand);
        w.ui.layout();
        let tick = |w: &mut Window| {
            let n = w.all("Font").into_iter().rfind(|n| n.access.role == Role::MenuItem).unwrap();
            w.ui.access_do(n.id, n.item, AccessAction::Activate);
            w.ui.layout();
        };
        tick(&mut w);
        assert_eq!(w.text(), "top=clipboard,styles/paragraph,editing", "{style}");
        assert_eq!(w.ui.layer_count(), 2, "{style}");
        tick(&mut w);
        assert_eq!(w.text(), START, "{style}: shown where it was");
        w.key(Key::Escape);
        w.key(Key::Escape);
        assert_eq!(w.ui.layer_count(), 0);
        // the right button knows over which toolbar it is, also in a locked row
        w.click("Toolbars");
        w.click("Lock the toolbars");
        assert!(w.ribbon().is_locked(), "{style}");
        assert!(!w.has("Move Font"));
        let at = Window::centre(w.find("Bold").rect);
        w.ui.pointer_down(at.0, at.1, 1, Button::Secondary, Mods::default());
        w.ui.layout();
        assert_eq!(w.ui.layer_count(), 1);
        w.click("Hide Font");
        assert_eq!(w.text(), "top=clipboard,styles/paragraph,editing");
        w.click("Toolbars");
        w.click("First arrangement");
        assert_eq!(w.text(), START);
        w.click("Toolbars");
        w.click("Show the ribbon");
        assert_eq!(w.ribbon().form(), Form::Ribbon);
        // and by the keys, from a toolbar
        w.click("Collapse into toolbars");
        w.click("Toolbars");
        w.click("Lock the toolbars");
        assert!(!w.ribbon().is_locked());
        w.focus("Cut");
        assert!(w.ui.key(Key::Function(10), Mods { shift: true, ..Mods::default() }));
        w.ui.layout();
        assert_eq!(w.ui.layer_count(), 1);
        w.click("Let loose");
        assert!(w.text().contains("loose="), "{}", w.text());
    }
}

#[test]
fn locked_toolbars_of_a_row_are_one() {
    for style in THEMES {
        let mut w = Window::bars(style, SIZE);
        let id = w.nodes.ribbon;
        let stops = w.ui.tab_order().len();
        w.focus("Find");
        Ribbon::set_locked(&mut w.ui, id, true);
        w.ui.layout();
        assert_eq!(w.text(), START);
        assert!(!w.has("Move Font") && w.has("Bold") && w.has("Find"), "{style}");
        // strip, buttons, a bar for each row and the document
        assert_eq!(w.ui.tab_order().len(), stops - 3, "{style}");
        // the focus went to the bar that the row is now
        let focus = w.ui.focus().expect("the focus stays in the ribbon");
        assert!(w.find("Find").id == focus, "{style}");
        w.picture(&format!("{style}-locked-focus"));
        assert_accessible(&mut w.ui);
        // hiding one of the row
        let bars: Vec<_> = w.ui.access().into_iter().filter(|n| n.access.role == Role::ToolBar && n.access.name.contains(", ")).collect();
        assert_eq!(bars.len(), 2, "{style}: {:?}", w.names());
        Ribbon::set_locked(&mut w.ui, id, false);
        w.ui.layout();
        assert!(w.has("Move Font"));
        assert_eq!(w.ui.tab_order().len(), stops);
    }
}

#[test]
fn hiding_the_focused_one_gives_the_focus_to_the_tabs() {
    let mut w = Window::bars("w10", SIZE);
    let id = w.nodes.ribbon;
    w.focus("Cut");
    let strip = w.find("Home").id;
    Ribbon::set_arrangement(&mut w.ui, id, Arrangement::new().top(&["font", "nothing"]));
    w.ui.layout();
    assert_eq!(w.text(), "top=font", "ids that are not there are left out");
    assert_eq!(w.ui.focus(), Some(strip));
}

#[test]
fn a_change_by_the_app_paints_only_its_tool() {
    for style in LOOKS {
        for bars in [false, true] {
            let mut w = if bars { Window::bars(style, SIZE) } else { Window::new(style, SIZE) };
            uui_testkit::shot_ui(&mut w.ui, w.size);
            w.ui.take_damage();
            let id = w.nodes.ribbon;
            let bold = w.find("Bold").rect;
            Ribbon::set_on(&mut w.ui, id, BOLD, true);
            w.ui.layout();
            let damage = w.ui.take_damage();
            assert!(!damage.is_empty(), "{style}");
            for r in &damage {
                assert!(r[0] >= bold[0] - 12 && r[2] <= bold[2] + 12 && r[1] >= bold[1] - 12 && r[3] <= bold[3] + 12, "{style} {bars}: {r:?} around {bold:?}");
            }
            assert_eq!(w.find("Bold").access.checked, Some(Checked::On));
            Ribbon::set_enabled(&mut w.ui, id, CUT, false);
            w.ui.layout();
            assert!(w.find("Cut").access.disabled);
            w.commands();
            w.click("Cut");
            assert!(w.commands().is_empty());
            // one of a set
            Ribbon::set_on(&mut w.ui, id, CENTRE, true);
            w.ui.layout();
            assert!(!w.ribbon().is_on(LEFT));
            assert_eq!(w.find("Left").access.checked, Some(Checked::Off));
            Ribbon::set_chosen(&mut w.ui, id, FONT, Some(1));
            w.ui.layout();
            assert_eq!(w.find("Font").access.value.as_deref(), Some("Cambria"));
        }
    }
}

#[test]
fn what_does_not_fit_goes_behind_the_chevrons() {
    for style in THEMES {
        let mut w = Window::bars(style, (270, 420));
        let id = w.nodes.ribbon;
        Ribbon::set_arrangement(&mut w.ui, id, Arrangement::new().top(&["font"]));
        w.ui.layout();
        assert_accessible(&mut w.ui);
        let more = w.ui.access().into_iter().find(|n| n.access.name.ends_with(": More")).unwrap_or_else(|| panic!("{style}: {:?}", w.names()));
        let (x, y) = Window::centre(more.rect);
        w.commands();
        w.click_at(x, y);
        assert_eq!(w.ui.layer_count(), 1, "{style}");
        w.picture(&format!("{style}-overflow"));
        assert_partial_repaint(&mut w.ui, w.size);
        assert_accessible(&mut w.ui);
        // a toggle keeps it open, a button closes it
        let nodes = w.ui.access();
        let popup = nodes.last().unwrap().id;
        let toggle = nodes.into_iter().find(|n| n.id == popup && n.access.checked.is_some()).unwrap_or_else(|| panic!("{style}: no toggle behind the chevrons"));
        let told = if toggle.access.name == "Bullets" { BULLETS } else if toggle.access.name == "Bold" { BOLD } else if toggle.access.name == "Italic" { ITALIC } else if toggle.access.name == "Underline" { UNDER } else if toggle.access.name == "Left" { LEFT } else if toggle.access.name == "Centre" { CENTRE } else { RIGHT };
        let (x, y) = Window::centre(toggle.rect);
        w.click_at(x, y);
        assert_eq!((w.commands(), w.ui.layer_count()), (vec![told], 1), "{style} {}", toggle.access.name);
        w.key(Key::Escape);
        assert_eq!(w.ui.layer_count(), 0);
    }
}

#[test]
fn tabs_that_do_not_fit_are_in_a_menu() {
    for style in THEMES {
        let mut tabs = tabs();
        for name in ["References", "Mailings", "Developer"] {
            tabs.push(RibbonTab::groups(name, vec![RibbonGroup::columns(name, name, uui_controls::Icon::Gear, vec![Tool::new(200, name, uui_controls::Icon::Gear, ToolKind::Button)])]));
        }
        let ribbon = Ribbon::new("Letter", tabs).tab_at_first(1);
        let mut w = Window::with(style, (260, 300), ribbon);
        assert!(w.has("Home"), "the chosen one stays");
        assert!(!w.has("Developer"), "{style}");
        assert_accessible(&mut w.ui);
        w.click("More tabs");
        assert_eq!(w.ui.layer_count(), 1, "{style}");
        w.click("Developer");
        assert_eq!((w.ribbon().tab(), w.ui.layer_count()), (6, 0), "{style}");
        assert!(w.has("Developer"));
        assert_partial_repaint(&mut w.ui, w.size);
    }
}

#[test]
fn each_tab_may_be_one_toolbar() {
    let ribbon = Ribbon::new("Letter", tabs()).bars(BarsPer::Tab).arrangement(Arrangement::new().top(&["home"]).start(&["insert"])).form_at_first(Form::Toolbars);
    let mut w = Window::with("w10", SIZE, ribbon);
    assert_eq!(w.text(), "top=home;start=insert");
    assert!(w.has("Move Home") && w.has("Move Insert") && !w.has("Move Font"));
    assert_accessible(&mut w.ui);
    w.click("Toolbars");
    w.click("View");
    assert_eq!(w.text(), "top=home,view;start=insert", "it fits in the row");
}

/// The first arrangement in the rows it needs.
fn flowing(style: &str, width: i32) -> Window {
    let first = Arrangement::new().top(&["clipboard", "font", "paragraph", "styles", "editing"]).top(&["show"]);
    Window::with(style, (width, 420), Ribbon::new("Letter", tabs()).arrangement(first).tab_at_first(1).form_at_first(Form::Toolbars).flow(true))
}

const FIRST: &str = "top=clipboard,font,paragraph,styles,editing/show";

fn rows(w: &mut Window) -> usize {
    w.ribbon().arrangement_now().rows(DockSide::Top).len()
}

fn mores(w: &mut Window) -> usize {
    w.names().iter().filter(|n| n.ends_with(": More")).count()
}

#[test]
fn the_first_arrangement_goes_on_in_other_rows_where_it_does_not_fit() {
    for style in THEMES {
        let mut w = flowing(style, 1400);
        assert_eq!((w.text().as_str(), mores(&mut w)), (FIRST, 0), "{style}");
        let mut before = 2;
        for width in (300..1400).rev().step_by(50) {
            w.ui.resize(width, 420);
            w.ui.layout();
            let n = rows(&mut w);
            assert!((before..=4).contains(&n), "{style} {width}: {}", w.text());
            before = n;
            assert!(width < 700 || mores(&mut w) == 0, "{style} {width}: every tool is in sight: {}", w.text());
            assert_eq!(w.ribbon().arrangement_kept().to_text(), FIRST, "{style}: the rows are of this window, and are not to be kept");
        }
        assert_eq!(before, 4, "{style}: and never more of them");
        w.ui.resize(1400, 420);
        w.ui.layout();
        assert_eq!(w.text(), FIRST, "{style}");
    }
    // one that is hidden takes no room and stays in its place
    let mut w = flowing("w10", 1400);
    Ribbon::set_group_shown(&mut w.ui, w.nodes.ribbon, "font", false);
    w.ui.layout();
    assert_eq!(w.text(), FIRST);
}

#[test]
fn a_toolbar_that_the_user_moves_ends_the_flow_and_does_not_squeeze_a_full_row() {
    let mut w = flowing("w10", 500);
    let flowed = w.text();
    assert_ne!(flowed, FIRST);
    // what the user did stands at every width
    let to = handle(&mut w, "Show");
    w.drag(to, (250, 330), Mods::default());
    w.release((250, 330));
    let kept = w.ribbon().arrangement_kept().to_text();
    assert!(kept.contains("loose=show@") && kept.starts_with(&flowed.replace("/show", "")), "{kept}");
    w.ui.resize(1400, 420);
    w.ui.layout();
    assert_eq!(w.text(), kept);
    w.ui.resize(500, 420);
    w.ui.layout();
    // over a row that has no room for it, it gets its own below, and the line says so
    let font = handle(&mut w, "Font");
    let title = Window::centre(w.find("Move Show").rect);
    w.drag(title, (font.0 + 40, font.1), Mods::default());
    w.release((font.0 + 40, font.1));
    let fits = w.text().contains(",show") || w.text().contains("show,");
    assert!(fits || w.text().contains("/show/"), "{}", w.text());
    assert_eq!(mores(&mut w), 0, "{}", w.text());
    let paragraph = handle(&mut w, "Paragraph");
    drop_on(&mut w, "Clipboard", (paragraph.0 + 40, paragraph.1));
    let text = drop_on(&mut w, "Font", (paragraph.0 + 40, paragraph.1));
    assert_eq!(mores(&mut w), 0, "{text}");
    // the menu gives the first one back, and it flows again
    w.click("Toolbars");
    w.click("First arrangement");
    assert_eq!(w.text(), flowed);
}

#[test]
fn a_ribbon_that_was_not_asked_to_flow_keeps_its_rows() {
    let first = Arrangement::new().top(&["clipboard", "font", "paragraph", "styles", "editing"]);
    let mut w = Window::with("w10", (500, 420), Ribbon::new("Letter", tabs()).arrangement(first).tab_at_first(1).form_at_first(Form::Toolbars));
    assert_eq!(rows(&mut w), 1);
    assert!(mores(&mut w) > 0);
    // and each toolbar shows its first tool while there is room for that
    assert!(w.has("Font") && w.has("Paste") && w.has("Bullets"), "{:?}", w.names());
}

#[test]
fn a_toolbar_that_is_let_go_where_it_was_was_not_moved() {
    for style in LOOKS {
        let mut w = flowing(style, 500);
        let flowed = w.text();
        assert_ne!(flowed, FIRST, "{style}");
        for bar in ["Editing", "Clipboard", "Font"] {
            // the hand slips a little, or thinks better of it
            for by in [(5, 0), (0, 6), (9, 3)] {
                let from = handle(&mut w, bar);
                drop_on(&mut w, bar, (from.0 + by.0, from.1 + by.1));
                assert_eq!((w.text(), w.ribbon().arrangement_kept().to_text()), (flowed.clone(), FIRST.into()), "{style}: {bar} by {by:?}");
            }
        }
        // by the keyboard too: there and back
        w.focus("Move Font");
        w.key(Key::Enter);
        w.key(Key::Down);
        assert_ne!(w.text(), flowed);
        w.key(Key::Up);
        w.key(Key::Enter);
        if w.text() == flowed {
            assert_eq!(w.ribbon().arrangement_kept().to_text(), FIRST, "{style}");
        }
        Ribbon::set_arrangement(&mut w.ui, w.nodes.ribbon, Arrangement::from_text(FIRST));
        w.ui.resize(1400, 420);
        w.ui.layout();
        assert_eq!(w.text(), FIRST, "{style}: it still flows");
        // and one that was moved is
        let to = handle(&mut w, "Show");
        drop_on(&mut w, "Clipboard", (to.0 + 100, to.1));
        assert_ne!(w.ribbon().arrangement_kept().to_text(), FIRST, "{style}");
    }
}

/// Toolbars of a tab that is only there in a table, after those of the first one.
fn in_a_table(style: &str, width: i32) -> Window {
    let cells = |id: &str, n: u32| RibbonGroup::columns(id, id, uui_controls::Icon::Grid, (n..n + 4).map(|i| Tool::new(i, &format!("Cell {i}"), uui_controls::Icon::Grid, ToolKind::Button)).collect());
    let mut all = tabs();
    all.push(RibbonTab::groups("Table", vec![cells("rows", 200), cells("sizes", 210)]).id("table").contextual().hidden());
    let first = Arrangement::new().top(&["clipboard", "font", "paragraph", "styles", "editing"]).top(&["rows", "sizes"]);
    Window::with(style, (width, 420), Ribbon::new("Letter", all).arrangement(first).tab_at_first(1).form_at_first(Form::Toolbars).flow(true))
}

#[test]
fn the_toolbars_of_what_is_chosen_go_on_after_the_others() {
    for style in THEMES {
        let mut told = 0;
        for width in (400..1800).step_by(100) {
            let mut w = in_a_table(style, width);
            let height = |w: &Window| w.ribbon().heights().0;
            let (before, most, first) = (height(&w), Ribbon::most_height(&mut w.ui, w.nodes.ribbon), w.text());
            let n = w.ribbon().tab_named("table").unwrap();
            Ribbon::set_tab_shown(&mut w.ui, w.nodes.ribbon, n, true);
            w.ui.layout();
            // it says beforehand how high it gets
            assert_eq!((height(&w), Ribbon::most_height(&mut w.ui, w.nodes.ribbon)), (most, most), "{style} {width}: {}", w.text());
            assert!(most >= before && w.has("Cell 200"), "{style} {width}");
            // the others stay where they are
            let others = first.split("/rows").next().unwrap();
            assert!(w.text().starts_with(others), "{style} {width}: {} is not {first}", w.text());
            told += usize::from(most == before);
            assert_eq!(w.ribbon().arrangement_kept().to_text(), "top=clipboard,font,paragraph,styles,editing/rows,sizes");
            Ribbon::set_tab_shown(&mut w.ui, w.nodes.ribbon, n, false);
            w.ui.layout();
            assert_eq!((w.text(), height(&w)), (first, before), "{style} {width}");
        }
        assert!(told > 0, "{style}: at some width there is room for them in the last row");
    }
    // with the groups in sight nothing comes
    let mut w = in_a_table("w10", 900);
    Ribbon::set_form(&mut w.ui, w.nodes.ribbon, Form::Ribbon);
    w.ui.layout();
    assert_eq!(Ribbon::most_height(&mut w.ui, w.nodes.ribbon), w.ribbon().heights().0);
}

#[test]
fn a_check_box_is_nearer_to_its_own_text() {
    let check = |n: u32, label: &str| Tool::new(n, label, ToolIcon::Glyph(' '), ToolKind::Check);
    let group = || RibbonGroup::columns("options", "Options", uui_controls::Icon::Grid, vec![check(1, "Header row"), check(2, "Total row"), check(3, "Banded")]);
    for style in THEMES {
        let mut w = Window::with(style, (900, 420), Ribbon::new("Letter", vec![RibbonTab::groups("Table", vec![group()])]).form_at_first(Form::Toolbars));
        let rects = ["Header row", "Total row", "Banded"].map(|n| w.find(n).rect);
        let own = w.ui.env.size(Size::LabelGap);
        for pair in rects.windows(2) {
            assert!(pair[1][0] - pair[0][2] > own, "{style}: {rects:?}, and {own} between a box and its text");
        }
        w.picture(&format!("{style}-checks"));
    }
}
