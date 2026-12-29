// SPDX-License-Identifier: MPL-2.0

//! What the checks of the examples and the review of the component found, each with what proves it.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::*;
use uui_controls::Icon;
use uui_core::*;
use uui_navigation::{NavItem, SideBar};
use uui_overlays::{ItemPainter, ItemPlace, MenuEntry, PaintedItem};
use uui_ribbon::*;

const SIZE: (i32, i32) = (900, 420);
const START: &str = "top=clipboard,font,styles/paragraph,editing";

fn button(command: u32, name: &str) -> Tool {
    Tool::new(command, name, Icon::Gear, ToolKind::Button)
}

fn group(id: &str, tools: Vec<Tool>) -> RibbonGroup {
    RibbonGroup::columns(id, id, Icon::Gear, tools)
}

fn names(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("Item {i}")).collect()
}

fn choice(n: usize) -> Choice {
    let names = names(n);
    Choice::new(&names.iter().map(String::as_str).collect::<Vec<_>>())
}

fn cursor(w: &mut Window, (x, y): (i32, i32)) -> Cursor {
    w.ui.pointer_move(x, y);
    w.ui.cursor()
}

// ----- the checks of the examples -----

#[test]
fn the_halves_of_a_split_tool_are_told_apart() {
    for style in THEMES {
        for bars in [false, true] {
            let mut w = if bars { Window::bars(style, SIZE) } else { Window::new(style, SIZE) };
            let halves: Vec<Rect> = w.all("Paste").iter().filter(|n| n.access.role == Role::Button).map(|n| n.rect).collect();
            assert_eq!(halves.len(), 2, "{style}");
            assert!(shape::is_empty(shape::intersect(halves[0], halves[1])), "{style} {bars}: {halves:?}");
        }
    }
}

#[test]
fn what_moves_in_the_tabs_is_painted_where_it_is() {
    let mut w = Window::new("macos", SIZE);
    w.ui.set_scale(Scale::ratio(2, 1));
    w.ui.tick(0);
    let mut kept = w.keep();
    let mut time = 0;
    for tab in ["Insert", "View", "Home"] {
        w.click(tab);
        for _ in 0..20 {
            time += 16;
            w.ui.tick(time);
            w.same(&mut kept, tab);
        }
    }
}

#[test]
fn a_key_that_activates_a_tool_shows_on_it() {
    for style in ["material", "winui"] {
        let mut w = Window::new(style, SIZE);
        w.ui.tick(0);
        w.focus("Find");
        let mut kept = w.keep();
        w.key(Key::Enter);
        for step in 1..30 {
            w.ui.tick(step * 16);
            w.same(&mut kept, style);
        }
    }
}

#[test]
fn a_screen_that_comes_under_the_press_holds_nothing() {
    let mut w = Window::with("w9x", SIZE, Ribbon::new("Letter", tabs()).tab_at_first(1));
    let places = SideBar::new("File", vec![NavItem::new(Icon::Back, "Back"), NavItem::new(Icon::Info, "Information")]).selected(1);
    w.ui.add(w.nodes.screen(0).unwrap(), places);
    w.ui.layout();
    let file = w.find("File").rect;
    let mut kept = w.keep();
    w.ui.pointer_down(file[0] + 3, file[1] + 6, 1, Button::Main, Mods::default());
    w.ui.tick(100);
    w.same(&mut kept, "the press");
    w.ui.pointer_up(file[0] + 3, file[1] + 6);
    w.same(&mut kept, "the release");
}

#[test]
fn any_part_that_the_app_hides_leaves_a_right_picture() {
    for style in ["w10", "material"] {
        for bars in [false, true] {
            let parts = if bars { Window::bars(style, SIZE) } else { Window::new(style, SIZE) };
            let n = parts.ui.children(parts.nodes.ribbon).len();
            for i in 0..n {
                let mut w = if bars { Window::bars(style, SIZE) } else { Window::new(style, SIZE) };
                let id = w.ui.children(w.nodes.ribbon)[i];
                let mut kept = w.keep();
                w.ui.set_visible(id, false);
                w.same(&mut kept, &format!("{style} {bars}: part {i} hidden"));
                assert_eq!(w.ui.rect(id), [0; 4]);
                w.ui.set_visible(id, true);
                w.same(&mut kept, &format!("{style} {bars}: part {i} shown"));
            }
        }
    }
}

#[test]
fn the_pointer_and_the_keyboard_leave_nothing_around_a_check_or_a_tile() {
    let mut w = Window::with("material-dense", SIZE, Ribbon::new("Letter", tabs()).tab_at_first(3));
    let ruler = w.find("Ruler").rect;
    // with nothing that moves, only what the component asks for is painted
    w.ui.set_motion(Motion::Off);
    w.click("Ruler");
    let mut kept = w.keep();
    let mut time = 0;
    for point in [(ruler[0] + 10, ruler[1] + 10), (500, 300)] {
        w.ui.pointer_move(point.0, point.1);
        for _ in 0..30 {
            time += 16;
            w.ui.tick(time);
            w.same(&mut kept, "the check");
        }
    }
    let mut w = Window::new("winui", (1100, 500));
    w.expand("Style");
    w.key(Key::Home);
    let mut kept = w.keep();
    for key in [Key::Right, Key::Right, Key::Down, Key::Left] {
        w.key(key);
        w.ui.tick(5000);
        w.same(&mut kept, "the tiles");
    }
}

// ----- the review -----

#[test]
fn a_command_with_lists_of_other_lengths_does_not_break() {
    let tools = vec![
        Tool::new(1, "Long", Icon::Gear, ToolKind::Gallery(choice(12))),
        Tool::new(1, "Short", Icon::Gear, ToolKind::Box(choice(3))),
    ];
    let mut w = Window::with("w10", (1200, 400), Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![group("a", tools)])]));
    let id = w.nodes.ribbon;
    Ribbon::set_chosen(&mut w.ui, id, 1, Some(5));
    uui_testkit::shot_ui(&mut w.ui, w.size);
    assert_eq!(w.find("Short").access.value, None, "its list has no such name");
    Ribbon::set_chosen(&mut w.ui, id, 1, Some(99));
    assert_eq!(w.ribbon().chosen(1), Some(5), "there is no such item in any of the lists");
    // the box of another list opens a gallery too
    w.expand("Long");
    w.key(Key::Right);
    uui_testkit::shot_ui(&mut w.ui, w.size);
}

#[test]
fn hiding_over_the_first_of_a_locked_row_hides_only_it() {
    let mut w = Window::bars("w10", SIZE);
    let id = w.nodes.ribbon;
    Ribbon::set_locked(&mut w.ui, id, true);
    let at = Window::centre(w.find("Cut").rect);
    w.ui.pointer_down(at.0, at.1, 1, Button::Secondary, Mods::default());
    w.ui.layout();
    w.click("Hide Clipboard");
    assert_eq!(w.text(), "top=font,styles/paragraph,editing");
}

/// The loose toolbars are over the docked ones, in the order of the arrangement.
#[track_caller]
fn assert_stacked(w: &mut Window, loose: &[&str], docked: &[&str]) {
    let depth = |w: &mut Window, name: &str| {
        let id = w.bar(name).id;
        w.depth(id)
    };
    let under: Vec<usize> = docked.iter().map(|n| depth(w, n)).collect();
    let over: Vec<usize> = loose.iter().map(|n| depth(w, n)).collect();
    assert!(over.windows(2).all(|p| p[0] < p[1]), "{loose:?} at {over:?}");
    assert!(under.iter().all(|u| over.iter().all(|o| u < o)), "{docked:?} at {under:?}, {loose:?} at {over:?}");
}

#[test]
fn loose_toolbars_are_painted_and_pressed_over_the_docked_ones() {
    let mut w = Window::bars("w10", SIZE);
    let id = w.nodes.ribbon;
    w.double_click("Move Clipboard");
    assert_stacked(&mut w, &["Clipboard"], &["Font", "Styles", "Paragraph", "Editing"]);
    // the last of the arrangement is in front
    let loose = |x| Loose { x, y: 200, width: 200 };
    let a = Arrangement::new().top(&["paragraph", "editing"]).loose("styles", loose(100)).loose("font", loose(130)).loose("clipboard", loose(160));
    Ribbon::set_arrangement(&mut w.ui, id, a.clone());
    assert_stacked(&mut w, &["Styles", "Font", "Clipboard"], &["Paragraph", "Editing"]);
    Ribbon::set_arrangement(&mut w.ui, id, Arrangement::from_text(&a.to_text()));
    assert_stacked(&mut w, &["Styles", "Font", "Clipboard"], &["Paragraph", "Editing"]);
    // a drag taken back, of a docked one
    let from = Window::centre(w.find("Move Paragraph").rect);
    w.drag(from, (500, 300), Mods::default());
    w.key(Key::Escape);
    w.release((500, 300));
    assert_stacked(&mut w, &["Styles", "Font", "Clipboard"], &["Paragraph", "Editing"]);
    // a loose one docked with the arrows
    Ribbon::set_arrangement(&mut w.ui, id, Arrangement::new().top(&["paragraph"]).loose("styles", loose(100)).loose("font", Loose { x: 0, y: 200, width: 200 }));
    w.focus("Move Font");
    w.key(Key::Enter);
    w.key(Key::Left);
    w.key(Key::Enter);
    assert_eq!(w.text(), "top=paragraph;start=font;loose=styles@100,200,200");
    assert_stacked(&mut w, &["Styles"], &["Paragraph", "Font"]);
}

#[test]
fn a_locked_loose_one_neither_moves_nor_takes_another_shape() {
    let ribbon = Ribbon::new("Letter", tabs()).arrangement(Arrangement::new().loose("font", Loose { x: 100, y: 150, width: 400 })).form_at_first(Form::Toolbars).locked_at_first(true);
    let mut w = Window::with("w10", SIZE, ribbon);
    let before = w.text();
    let r = w.bar("Font").rect;
    w.drag((r[0] + 20, r[1] + 8), (500, 300), Mods::default());
    w.release((500, 300));
    w.drag((r[2] - 2, r[3] - 10), (r[0] + 90, r[3] - 10), Mods::default());
    w.release((r[0] + 90, r[3] - 10));
    assert_eq!((w.text(), w.bar("Font").rect), (before, r));
}

#[test]
fn a_locked_row_goes_from_side_to_side_where_the_theme_says() {
    for (style, fills) in [("w9x", true), ("w10", true), ("winui", false), ("macos", false), ("material", false)] {
        let mut w = Window::bars(style, SIZE);
        let id = w.nodes.ribbon;
        Ribbon::set_locked(&mut w.ui, id, true);
        let r = w.bar("Paragraph, Editing").rect;
        assert_eq!(r[2] - r[0] > SIZE.0 - 40, fills, "{style}: {r:?}");
    }
}

#[test]
fn over_the_tabs_the_menu_of_the_toolbars_works_when_all_tabs_open_their_ribbons() {
    let tabs: Vec<RibbonTab> = tabs().into_iter().map(|t| t.over_bars(OverBars::Open)).collect();
    let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", tabs).form_at_first(Form::Toolbars));
    w.ui.pointer_down(600, 10, 1, Button::Secondary, Mods::default());
    w.ui.layout();
    assert_eq!(w.ui.layer_count(), 1);
    w.click("Lock the toolbars");
    assert!(w.ribbon().is_locked());
}

#[test]
fn the_popup_of_a_group_with_a_gallery_fits_the_window() {
    for style in THEMES {
        for width in [600, 420, 300, 220] {
            // the others leave no room for it, not even closed
            let others = (0..30).map(|i| group(&format!("Filler {i}"), vec![button(i + 100, "Some long name of a tool").medium()]));
            let styles = group("Styles", vec![Tool::new(1, "Style", Icon::Theme, ToolKind::Gallery(choice(12)))]);
            let ribbon = Ribbon::new("Letter", vec![RibbonTab::groups("Home", [styles].into_iter().chain(others).collect())]);
            let mut w = Window::with(style, (width, 500), ribbon);
            w.expand("Styles");
            let popup = w.ui.access().into_iter().find(|n| n.access.role == Role::Dialog).unwrap_or_else(|| panic!("{style} {width}"));
            let tiles = w.ui.access().iter().filter(|n| n.access.role == Role::Radio && n.id == popup.id).count();
            assert!((1..=4).contains(&tiles), "{style} {width}: {tiles}");
            // its last part is inside it
            for n in w.ui.access().iter().filter(|n| n.id == popup.id) {
                assert!(n.rect[0] >= popup.rect[0] && n.rect[2] <= popup.rect[2], "{style} {width}: {:?} {:?} in {:?}", n.access.name, n.rect, popup.rect);
            }
        }
    }
}

#[test]
fn a_gallery_higher_than_the_window_scrolls() {
    for style in THEMES {
        let gallery = choice(40).action(MenuEntry::new(2, "At the foot"));
        let ribbon = Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![group("g", vec![Tool::new(1, "Style", Icon::Theme, ToolKind::Gallery(gallery))])])]);
        let mut w = Window::with(style, (420, 300), ribbon);
        w.expand("Style");
        let list = w.ui.access().into_iter().find(|n| n.access.role == Role::List).unwrap();
        assert!(list.rect[1] >= 0 && list.rect[3] <= 300, "{style}: {:?}", list.rect);
        let foot = w.find("At the foot").rect;
        assert!(foot[3] <= list.rect[3], "{style}: the actions stay in sight");
        assert!(!w.has("Item 39"), "{style}");
        let mut kept = w.keep();
        for _ in 0..40 {
            w.key(Key::Right);
        }
        w.ui.tick(100_000);
        w.same(&mut kept, style);
        w.key(Key::Home);
        w.ui.tick(200_000);
        for _ in 0..39 {
            w.key(Key::Right);
        }
        w.ui.tick(300_000);
        w.ui.layout();
        let last = w.find("Item 39").rect;
        assert!(last[3] <= foot[1], "{style}: {last:?} over {foot:?}");
        assert_eq!(w.find("At the foot").rect, foot);
        uui_testkit::assert_accessible(&mut w.ui);
        w.key(Key::Enter);
        assert_eq!(w.ribbon().chosen(1), Some(39), "{style}");
    }
}

#[test]
fn leaving_a_screen_by_a_change_gives_the_focus_to_the_tabs() {
    for cover in [Cover::Window, Cover::Below] {
        for change in 0..3 {
            let mut all = tabs();
            all[0] = RibbonTab::screen("File", cover);
            let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", all).tab_at_first(1));
            let id = w.nodes.ribbon;
            let page = w.ui.add(w.nodes.screen(0).unwrap(), uui_controls::Button::new("Open a letter"));
            Ribbon::visit(&mut w.ui, id, 0);
            assert_eq!(w.ui.focus(), Some(page));
            match change {
                0 => assert!(w.ctrl_f1()),
                1 => Ribbon::set_tab(&mut w.ui, id, 2),
                _ => Ribbon::set_form(&mut w.ui, id, Form::Toolbars),
            }
            w.ui.layout();
            let strip = w.ui.children(id)[4];
            assert_eq!(w.ui.focus(), Some(strip), "{cover:?} {change}");
        }
    }
}

#[test]
fn a_change_by_the_app_shows_in_what_is_open() {
    let over: Vec<RibbonTab> = tabs().into_iter().map(|t| t.over_bars(OverBars::Open)).collect();
    // the ribbon over the document
    let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", over).form_at_first(Form::Toolbars).arrangement(Arrangement::new()));
    let id = w.nodes.ribbon;
    w.click("Home");
    let mut kept = w.keep();
    Ribbon::set_on(&mut w.ui, id, BOLD, true);
    Ribbon::set_chosen(&mut w.ui, id, FONT, Some(1));
    w.same(&mut kept, "over the document");
    assert_eq!(w.find("Bold").access.checked, Some(Checked::On));
    // a group
    let mut w = Window::new("w10", (300, 420));
    let id = w.nodes.ribbon;
    w.expand("Font");
    let mut kept = w.keep();
    Ribbon::set_on(&mut w.ui, id, BOLD, true);
    w.same(&mut kept, "a group");
    // the checks of an open menu of a tab, and of its submenu
    let mut w = Window::bars("w10", SIZE);
    let id = w.nodes.ribbon;
    w.click("Home");
    w.expand("Font");
    let mut kept = w.keep();
    Ribbon::set_on(&mut w.ui, id, BOLD, true);
    Ribbon::set_enabled(&mut w.ui, id, ITALIC, false);
    w.same(&mut kept, "a menu");
    let bold = w.all("Bold").into_iter().rfind(|n| n.access.role == Role::MenuItem).unwrap();
    assert_eq!(bold.access.checked, Some(Checked::On));
    assert!(w.all("Italic").into_iter().rfind(|n| n.access.role == Role::MenuItem).unwrap().access.disabled);
    // a gallery over itself
    let mut w = Window::new("w10", (1100, 500));
    let id = w.nodes.ribbon;
    w.expand("Style");
    let mut kept = w.keep();
    Ribbon::set_chosen(&mut w.ui, id, STYLE, Some(3));
    w.same(&mut kept, "a gallery");
}

#[test]
fn the_entries_of_the_app_follow_the_state_of_their_commands() {
    let mut all = tabs();
    all[0] = RibbonTab::menu("File", vec![MenuEntry::new(900, "Keep a copy").checked(false).stays(), MenuEntry::new(CUT, "Cut it"), MenuEntry::new(901, "Off").enabled(false)]);
    let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", all).tab_at_first(1));
    let id = w.nodes.ribbon;
    assert!(!w.ribbon().is_enabled(901), "what only a menu has begins with the state of its entry");
    Ribbon::set_enabled(&mut w.ui, id, CUT, false);
    Ribbon::set_on(&mut w.ui, id, 900, true);
    w.click("File");
    assert!(w.find("Cut it").access.disabled);
    assert_eq!(w.find("Keep a copy").access.checked, Some(Checked::On));
    w.click("Keep a copy");
    assert!(!w.ribbon().is_on(900));
    w.key(Key::Escape);
    w.click("File");
    assert_eq!(w.find("Keep a copy").access.checked, Some(Checked::Off));
}

#[test]
fn the_key_of_the_form_is_heard_while_something_of_the_ribbon_is_open() {
    let ctrl = Mods { ctrl: true, ..Mods::default() };
    // by the app, with a menu of a tab open
    let mut w = Window::bars("w10", SIZE);
    let id = w.nodes.ribbon;
    w.click("Home");
    assert!(Ribbon::key(&mut w.ui, id, Key::Function(1), ctrl));
    w.ui.layout();
    assert_eq!((w.ribbon().form(), w.ui.layer_count()), (Form::Ribbon, 0));
    Ribbon::set_form(&mut w.ui, id, Form::Toolbars);
    assert_eq!(w.find("Home").access.expanded, Some(false), "the bar does not say it is still open");
    // by the keyboard, in the menu, in a submenu, in a list, in the menu of the toolbars
    type Open = fn(&mut Window);
    let opens: [(bool, Open); 8] = [
        (true, |w| w.click("Home")),
        (true, |w| {
            w.click("Home");
            w.expand("Font");
        }),
        (true, |w| w.click("Toolbars")),
        (true, |w| w.expand("Font")),
        (false, |w| w.expand("Font")),
        (false, |w| w.expand("Style")),
        (false, |w| w.expand("Paste")),
        (false, |w| {
            w.click("Insert");
            w.click("Table");
        }),
    ];
    for (i, (bars, open)) in opens.into_iter().enumerate() {
        let mut w = if bars { Window::bars("w10", (1100, 500)) } else { Window::new("w10", (1100, 500)) };
        let form = w.ribbon().form();
        open(&mut w);
        assert!(w.ui.layer_count() > 0, "{i}");
        w.ui.key(Key::Function(1), ctrl);
        w.ui.layout();
        assert_ne!(w.ribbon().form(), form, "{i}");
        assert_eq!(w.ui.layer_count(), 0, "{i}");
    }
}

#[test]
fn the_keyboard_stays_on_the_same_part_when_the_parts_change() {
    let mut w = Window::new("w10", SIZE);
    w.focus("Collapse into toolbars");
    w.key(Key::Enter);
    assert_eq!(w.ribbon().form(), Form::Toolbars);
    w.key(Key::Enter);
    assert_eq!(w.ribbon().form(), Form::Ribbon);
    // a toolbar that loses its handle
    let mut w = Window::bars("w10", SIZE);
    let id = w.nodes.ribbon;
    w.focus("Cut");
    Ribbon::set_locked(&mut w.ui, id, true);
    w.key(Key::Enter);
    assert_eq!(w.commands().last(), Some(&CUT));
}

#[test]
fn tab_comes_into_a_toolbar_at_its_first_tool_and_the_arrows_reach_the_handle() {
    let mut w = Window::bars("w10", SIZE);
    w.focus("Document");
    for _ in 0..6 {
        w.key(Key::Tab);
        let focus = w.ui.focus().unwrap();
        if focus == w.bar("Clipboard").id {
            break;
        }
    }
    w.ui.key(Key::Tab, Mods { shift: true, ..Mods::default() });
    w.ui.layout();
    w.key(Key::Tab);
    let bar = w.bar("Clipboard");
    let at = |w: &mut Window| {
        let i = w.bar("Clipboard").access.active_item.unwrap();
        w.ui.access().into_iter().find(|n| n.id == bar.id && n.item == Some(i)).unwrap().access.name
    };
    assert_eq!(w.ui.focus(), Some(bar.id));
    assert_eq!(at(&mut w), "Paste");
    w.key(Key::Left);
    assert_eq!(at(&mut w), "Move Clipboard");
}

#[test]
fn over_a_screen_below_the_tabs_every_way_of_using_a_title_leaves_it() {
    let mut all = tabs();
    all[0] = RibbonTab::screen("File", Cover::Below);
    for way in 0..5 {
        let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", all.clone()).form_at_first(Form::Toolbars));
        let id = w.nodes.ribbon;
        let strip = w.ui.children(id)[4];
        Ribbon::visit(&mut w.ui, id, 0);
        w.ui.focus_on(Some(strip));
        // the keyboard is on the second title
        w.key(Key::Home);
        w.key(Key::Right);
        assert_eq!(w.ribbon().screen(), Some(0), "the arrows stay");
        match way {
            0 => _ = w.key(Key::Enter),
            1 => _ = w.key(Key::Space),
            2 => _ = w.key(Key::Down),
            3 => w.activate("Insert"),
            _ => w.expand("Insert"),
        }
        assert_eq!(w.ribbon().screen(), None, "{way}");
        assert_eq!(w.ui.layer_count(), 1, "{way}: its menu");
    }
}

#[test]
fn the_arrows_move_over_the_tabs_without_leaving_a_screen_below_them() {
    let mut all = tabs();
    all[0] = RibbonTab::screen("File", Cover::Below);
    let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", all).tab_at_first(1));
    let id = w.nodes.ribbon;
    let strip = w.ui.children(id)[4];
    Ribbon::visit(&mut w.ui, id, 0);
    w.ui.focus_on(Some(strip));
    w.key(Key::Right);
    w.key(Key::Right);
    assert_eq!(w.ribbon().screen(), Some(0));
    w.key(Key::Enter);
    assert_eq!((w.ribbon().screen(), w.ribbon().tab()), (None, 2));
    // and then they choose as they did
    w.key(Key::Left);
    assert_eq!(w.ribbon().tab(), 1);
}

#[test]
fn a_tab_with_nothing_opens_nothing() {
    for form in [Form::Ribbon, Form::Toolbars] {
        let mut all = tabs();
        all.push(RibbonTab::groups("Nothing", vec![]));
        let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", all).tab_at_first(1).form_at_first(form));
        w.commands();
        w.click("Nothing");
        assert_eq!((w.ribbon().tab(), w.ui.layer_count()), (1, 0), "{form:?}");
        if form == Form::Ribbon {
            assert_eq!(w.find("Home").access.selected, Some(true));
            assert!(w.has("Bold"));
        }
    }
}

#[test]
fn a_choice_of_hundreds_in_a_menu_is_of_the_right_tool() {
    let tools = vec![
        Tool::new(1, "First", Icon::Gear, ToolKind::Box(choice(600).title(0, "All"))),
        Tool::new(2, "Second", Icon::Gear, ToolKind::Box(choice(600))),
    ];
    for (name, command, other) in [("First", 1, 2), ("Second", 2, 1)] {
        let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![group("a", tools.clone())])]).form_at_first(Form::Toolbars));
        w.click("Home");
        w.expand(name);
        w.key(Key::End);
        w.key(Key::Enter);
        assert_eq!((w.ribbon().chosen(command), w.ribbon().chosen(other)), (Some(599), None), "{name}");
    }
}

#[test]
fn an_action_that_stays_leaves_the_list_working() {
    let list = choice(3).action(MenuEntry::new(2, "Keep open").checked(false).stays());
    let tools = vec![Tool::new(1, "Box", Icon::Gear, ToolKind::Box(list))];
    let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![group("a", tools)])]));
    w.expand("Box");
    w.click("Keep open");
    assert_eq!(w.ui.layer_count(), 1);
    assert!(w.ribbon().is_on(2));
    w.click("Item 2");
    assert_eq!((w.ribbon().chosen(1), w.ui.layer_count()), (Some(2), 0));
}

#[test]
fn a_tab_that_is_not_in_sight_has_no_foot_over_the_buttons() {
    let mut all = tabs();
    for name in ["References", "Mailings", "Developer"] {
        all.push(RibbonTab::groups(name, vec![group(name, vec![button(200, name)])]));
    }
    // one with a menu keeps the bar one of tabs that are not menus
    let all: Vec<RibbonTab> = all.into_iter().map(|t| t.over_bars(OverBars::Open)).collect();
    let mut w = Window::with("w9x", (220, 300), Ribbon::new("Letter", all).form_at_first(Form::Toolbars).arrangement(Arrangement::new()));
    let ends = w.ui.children(w.nodes.ribbon)[5];
    let r = w.ui.rect(ends);
    w.click("More tabs");
    let row = |w: &mut Window| {
        let shot = uui_testkit::shot_ui(&mut w.ui, (220, 300));
        (r[0]..r[2]).map(|x| shot.at(x, r[3] - 3)).collect::<Vec<_>>()
    };
    let before = row(&mut w);
    w.click("Developer");
    assert_eq!(w.ui.layer_count(), 1);
    assert_eq!(row(&mut w), before);
}

#[test]
fn a_title_that_opens_its_ribbon_says_so_and_closes_it() {
    let mut all = tabs();
    all[1] = all[1].clone().over_bars(OverBars::Open);
    let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", all).form_at_first(Form::Toolbars));
    assert_eq!(w.find("Home").access.role, Role::MenuItem);
    assert_eq!((w.find("Home").access.popup, w.find("Home").access.expanded), (Some(Popup::Dialog), Some(false)));
    let shut = uui_testkit::shot_ui(&mut w.ui, SIZE);
    let r = w.find("Home").rect;
    w.click("Home");
    assert_eq!(w.ui.layer_count(), 1);
    assert_eq!(w.find("Home").access.expanded, Some(true));
    let open = uui_testkit::shot_ui(&mut w.ui, SIZE);
    assert_ne!(open.at(r[0] + 2, r[1] + 2), shut.at(r[0] + 2, r[1] + 2), "it looks open");
    w.click("Home");
    assert_eq!(w.ui.layer_count(), 0);
    w.expand("Home");
    assert_eq!(w.ui.layer_count(), 1);
    let home = w.find("Home");
    assert!(w.ui.access_do(home.id, home.item, AccessAction::Collapse));
    assert_eq!(w.ui.layer_count(), 0);
}

#[test]
fn what_the_app_says_ends_a_drag_or_a_carry() {
    let mut w = Window::bars("w10", SIZE);
    let id = w.nodes.ribbon;
    let from = Window::centre(w.find("Move Font").rect);
    w.drag(from, (500, 300), Mods::default());
    Ribbon::set_locked(&mut w.ui, id, true);
    w.ui.pointer_move(520, 320);
    w.release((520, 320));
    assert_eq!(w.text(), START);
    assert!(w.ribbon().is_locked());
    Ribbon::set_locked(&mut w.ui, id, false);
    w.focus("Move Font");
    w.key(Key::Enter);
    w.key(Key::Left);
    Ribbon::set_arrangement(&mut w.ui, id, Arrangement::new().top(&["font"]));
    w.key(Key::Escape);
    assert_eq!(w.text(), "top=font");
}

#[test]
fn assistive_technology_picks_a_toolbar_up_and_puts_it_down() {
    let mut w = Window::bars("w10", SIZE);
    w.focus("Move Font");
    w.activate("Move Font");
    w.key(Key::Left);
    assert_eq!(w.text(), "top=font,clipboard,styles/paragraph,editing");
    w.activate("Move Font");
    w.key(Key::Right);
    assert_eq!(w.text(), "top=font,clipboard,styles/paragraph,editing", "it is down");
    // and by the title of a loose one
    w.double_click("Move Font");
    let loose = w.text();
    w.activate("Move Font");
    w.key(Key::Right);
    assert_ne!(w.text(), loose);
}

#[test]
fn the_button_of_a_loose_one_is_not_taken_by_its_end_side() {
    for scale in [1, 2, 3] {
        let ribbon = Ribbon::new("Letter", tabs()).arrangement(Arrangement::new().loose("font", Loose { x: 40, y: 60, width: 200 })).form_at_first(Form::Toolbars);
        let mut w = Window::with("w9x", (1400, 900), ribbon);
        w.ui.set_scale(Scale::ratio(scale, 1));
        w.ui.resize(1400, 900);
        w.ui.layout();
        let close = w.find("Hide Font").rect;
        let bar = w.bar("Font").rect;
        let at = (close[2] - 1, (close[1] + close[3]) / 2);
        assert_eq!(cursor(&mut w, at), Cursor::Arrow, "{scale}");
        // the end side, below the title, takes the shapes: its cursor says so at every scale
        assert_eq!(cursor(&mut w, (bar[2] - 4 * scale as i32, bar[3] - 4)), Cursor::SizeHorizontal, "{scale}");
        w.click_at(at.0, at.1);
        assert_eq!(w.text(), "", "{scale}");
    }
}

#[test]
fn a_radio_leaves_the_popup_open_as_a_toggle_does() {
    let tabs: Vec<RibbonTab> = tabs().into_iter().map(|t| t.over_bars(OverBars::Open)).collect();
    let mut w = Window::with("w10", SIZE, Ribbon::new("Letter", tabs).form_at_first(Form::Toolbars).arrangement(Arrangement::new()));
    w.click("Home");
    w.click("Centre");
    assert_eq!((w.ribbon().is_on(CENTRE), w.ui.layer_count()), (true, 1));
}

/// Notes what it is asked to draw.
#[derive(Default)]
struct Told(RefCell<Vec<(ItemPlace, usize, String)>>);

impl ItemPainter for Told {
    fn paint(&self, _: &mut Paint<'_>, item: &PaintedItem<'_>) -> bool {
        self.0.borrow_mut().push((item.place, item.index, item.name.into()));
        false
    }
}

#[test]
fn the_painter_of_the_app_is_told_of_tiles_boxes_and_rows() {
    let told = Rc::new(Told::default());
    let list = choice(5).chosen(1).title(0, "All").painter(told.clone(), 24, 60);
    let tools = vec![Tool::new(1, "Style", Icon::Theme, ToolKind::Gallery(list.clone())), Tool::new(2, "Box", Icon::Theme, ToolKind::Box(list))];
    let mut w = Window::with("w10", (1200, 500), Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![group("a", tools)])]));
    uui_testkit::shot_ui(&mut w.ui, w.size);
    let seen = |place| {
        let mut of: Vec<(usize, String)> = told.0.borrow().iter().filter(|t| t.0 == place).map(|t| (t.1, t.2.clone())).collect();
        of.sort();
        of.dedup();
        of
    };
    let all: Vec<(usize, String)> = names(5).into_iter().enumerate().collect();
    assert_eq!(seen(ItemPlace::Tile), all);
    assert_eq!(seen(ItemPlace::Box), [all[1].clone()]);
    w.expand("Box");
    uui_testkit::shot_ui(&mut w.ui, w.size);
    // the headings are not of the app, and the numbers are those of the names
    assert_eq!(seen(ItemPlace::Row), all);
}

#[test]
fn a_change_by_the_app_leaves_its_own_layers_open() {
    let mut w = Window::bars("w10", SIZE);
    let id = w.nodes.ribbon;
    let popover = uui_overlays::Popover::new("Of the app");
    w.ui.open_layer(Box::new(popover), uui_overlays::Popover::layer([100, 100, 200, 120]), None);
    Ribbon::set_locked(&mut w.ui, id, true);
    Ribbon::set_form(&mut w.ui, id, Form::Ribbon);
    assert_eq!(w.ui.layer_count(), 1);
}
