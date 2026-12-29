// SPDX-License-Identifier: MPL-2.0

//! What changes while the ribbon runs, menus that are asked for as they open, and what a host that shows the ribbon over a document of
//! somebody else is told.

mod common;

use std::cell::{Cell as Count, RefCell};
use std::rc::Rc;

use common::*;
use uui_controls::Icon;
use uui_core::*;
use uui_overlays::MenuEntry;
use uui_ribbon::*;
use uui_testkit::{assert_accessible, assert_partial_repaint};

const WIDE: (i32, i32) = (900, 420);
const PLACES: &str = "top=text,insert/table";

const ONE: u32 = 101;
const TWO: u32 = 102;
const THREE: u32 = 103;
const FOUR: u32 = 112;
const LIST: u32 = 104;
const BORDERS: u32 = 105;
const ROWS: u32 = 106;
const COLUMNS: u32 = 107;
const FILE: u32 = 108;
const FIELD: u32 = 109;
const GALLERY: u32 = 110;
const TABLE_SETTINGS: u32 = 111;

/// What the app of a test answers for its live menus, and how many times each was asked.
#[derive(Clone, Default)]
struct App {
    entries: Rc<RefCell<Option<Vec<MenuEntry>>>>,
    asked: Rc<Count<usize>>,
}

impl App {
    fn with(entries: Vec<MenuEntry>) -> App {
        App { entries: Rc::new(RefCell::new(Some(entries))), ..App::default() }
    }

    fn live(&self) -> AskMenu {
        let app = self.clone();
        Rc::new(move || {
            app.asked.set(app.asked.get() + 1);
            app.entries.borrow().clone()
        })
    }

    fn times(&self) -> usize {
        self.asked.replace(0)
    }
}

fn button(command: u32, label: &str) -> Tool {
    Tool::new(command, label, Icon::Copy, ToolKind::Button)
}

/// A letter with a tab that is only there in a table. All of its live menus are of `app`.
fn letter(app: &App) -> Vec<RibbonTab> {
    let text = vec![
        button(ONE, "One"),
        button(TWO, "Two"),
        Tool::separator(),
        button(THREE, "Three"),
        button(FOUR, "Four"),
        Tool::new(LIST, "List", Icon::Rows, ToolKind::Drop(Opens::Live(app.live()))),
        Tool::new(BORDERS, "Borders", Icon::Grid, ToolKind::Split(Opens::Live(app.live()))),
    ];
    let slots = vec![
        Cell::Rows(vec![vec![Tool::new(FIELD, "Field", Icon::More, ToolKind::Slot { tall: false, base: 60, step: 0, least: 0, most: 0, small: 44 })], vec![button(5, "Below")]]),
        Cell::Large(Tool::new(GALLERY, "Looks", Icon::More, ToolKind::Slot { tall: true, base: 20, step: 50, least: 2, most: 4, small: 90 })),
    ];
    let table = vec![button(ROWS, "Rows").medium(), button(COLUMNS, "Columns").medium()];
    vec![
        RibbonTab::live("File", FILE, app.live()).id("file"),
        RibbonTab::groups("Home", vec![RibbonGroup::columns("text", "Text", Icon::Font, text), RibbonGroup::cells("insert", "Insert", Icon::Paste, slots)]).id("home"),
        RibbonTab::groups("Table", vec![RibbonGroup::columns("table", "Cells", Icon::Grid, table).settings(TABLE_SETTINGS)]).id("table-tools").hidden(),
        RibbonTab::groups("View", vec![RibbonGroup::columns("show", "Show", Icon::Gear, vec![button(6, "Ruler").medium()])]).id("view"),
    ]
}

fn made(app: &App) -> Ribbon {
    Ribbon::new("Letter", letter(app)).arrangement(Arrangement::from_text(PLACES))
}

fn window(style: &str, app: &App) -> Window {
    Window::with(style, WIDE, made(app))
}

fn bars(style: &str, app: &App) -> Window {
    Window::with(style, WIDE, made(app).form_at_first(Form::Toolbars))
}

fn show_tab(w: &mut Window, id: &str, on: bool) {
    let tab = w.ribbon().tab_named(id).unwrap();
    Ribbon::set_tab_shown(&mut w.ui, w.nodes.ribbon, tab, on);
    w.ui.layout();
}

fn chosen(w: &Window) -> String {
    w.ribbon().tab_id(w.ribbon().tab()).unwrap().into()
}

fn asked(w: &Window) -> Option<Asked> {
    Ribbon::take_asked(&w.ui, w.nodes.ribbon)
}

fn closed(w: &mut Window) {
    Ribbon::host_closed(&mut w.ui, w.nodes.ribbon);
    w.ui.layout();
}

/// The state that the line `name` tells for what opens from it.
fn expanded(w: &mut Window, name: &str) -> Option<bool> {
    w.all(name).into_iter().find_map(|n| n.access.expanded)
}

fn has_tool(w: &mut Window, name: &str) -> bool {
    w.all(name).iter().any(|n| n.item.is_some())
}

#[test]
fn a_tab_that_is_there_only_sometimes_comes_and_goes_in_both_forms() {
    for style in THEMES {
        for toolbars in [false, true] {
            for open in [false, true] {
                let what = format!("{style}, toolbars {toolbars}, with a menu open {open}");
                let app = App::with(vec![MenuEntry::new(500, "Of the app")]);
                let mut w = if toolbars { bars(style, &app) } else { window(style, &app) };
                let mut kept = w.keep();
                assert!(!w.has("Table") && !has_tool(&mut w, "Rows"), "{what}");
                if open {
                    w.click("File");
                    assert_eq!(w.ui.layer_count(), 1, "{what}");
                }
                show_tab(&mut w, "table-tools", true);
                assert_eq!(w.ui.layer_count(), 0, "{what}: what is open closes");
                assert_eq!(expanded(&mut w, "File"), Some(false), "{what}");
                assert!(w.has("Table"), "{what}");
                assert_eq!((has_tool(&mut w, "Rows"), chosen(&w).as_str()), (toolbars, "home"), "{what}");
                w.same(&mut kept, &what);
                if open {
                    // its own menu, or that of another
                    w.click(if toolbars { "Table" } else { "List" });
                    assert_eq!(w.ui.layer_count(), 1, "{what}");
                }
                if toolbars {
                    assert_eq!(w.bar("Cells").rect[1], w.bar("Text").rect[1] + (w.bar("Text").rect[3] - w.bar("Text").rect[1]) + (w.bar("Cells").rect[1] - w.bar("Text").rect[3]));
                    assert!(w.bar("Cells").rect[1] > w.bar("Text").rect[1], "{what}: in its own row");
                } else {
                    let table = w.ribbon().tab_named("table-tools").unwrap();
                    Ribbon::set_tab(&mut w.ui, w.nodes.ribbon, table);
                    w.ui.settle();
                    w.ui.layout();
                    assert!(has_tool(&mut w, "Rows"), "{what}");
                }
                assert_accessible(&mut w.ui);
                show_tab(&mut w, "table-tools", false);
                w.ui.settle();
                assert_eq!((w.ui.layer_count(), chosen(&w).as_str()), (0, "home"), "{what}: the first normal one is chosen");
                assert!(!w.has("Table") && !has_tool(&mut w, "Rows") && has_tool(&mut w, "One"), "{what}");
                assert_eq!(w.text(), PLACES, "{what}: its toolbar keeps its place");
                w.same(&mut kept, &what);
                assert_eq!((w.commands(), asked(&w)), (vec![], None), "{what}: nothing is told");
            }
        }
    }
}

#[test]
fn the_focus_does_not_stay_on_what_goes() {
    let app = App::default();
    for toolbars in [false, true] {
        let mut w = if toolbars { bars("w10", &app) } else { window("w10", &app) };
        show_tab(&mut w, "table-tools", true);
        if !toolbars {
            Ribbon::set_tab(&mut w.ui, w.nodes.ribbon, 2);
            w.ui.layout();
        }
        w.focus("Rows");
        show_tab(&mut w, "table-tools", false);
        let strip = w.find("Home").id;
        assert_eq!(w.ui.focus(), Some(strip), "toolbars {toolbars}");
        // the focus of the app stays with it
        let document = w.document;
        w.ui.focus_on(Some(document));
        show_tab(&mut w, "table-tools", true);
        show_tab(&mut w, "table-tools", false);
        assert_eq!(w.ui.focus(), Some(document));
    }
}

#[test]
fn what_is_hidden_is_nowhere() {
    let app = App::default();
    let mut w = bars("w10", &app);
    let id = w.nodes.ribbon;
    Ribbon::set_tool_shown(&mut w.ui, id, TWO, false);
    Ribbon::set_tool_shown(&mut w.ui, id, ONE, false);
    w.ui.layout();
    assert!(!w.has("One") && !w.has("Two") && w.has("Three"));
    // the line that was before Three has nothing before it
    let bar = w.bar("Text").rect;
    let whole = w.find("Three").rect[0] - bar[0];
    assert!(whole < 24, "{whole}: no line is left at the start");
    w.click("Home");
    assert!(!w.has("Text"), "with two less it is in line");
    assert!(w.has("Three") && !w.has("One") && !w.has("Two"));
    w.key(Key::Escape);
    // with none in sight the group is not there, whatever it has at its corner
    show_tab(&mut w, "table-tools", true);
    assert!(!w.all("Cells").is_empty());
    for command in [ROWS, COLUMNS] {
        Ribbon::set_tool_shown(&mut w.ui, id, command, false);
    }
    w.ui.layout();
    assert_eq!(w.all("Cells"), []);
    w.click("Table");
    assert_eq!(w.ui.layer_count(), 0, "it has nothing to open");
    w.click("Toolbars");
    w.expand("Home");
    assert!(w.has("Insert") && !w.has("Cells") && !w.has("Table: "), "{:?}", w.names());
    w.key(Key::Escape);
    w.key(Key::Escape);
    for command in [ROWS, COLUMNS] {
        Ribbon::set_tool_shown(&mut w.ui, id, command, true);
    }
    Ribbon::set_group_shown(&mut w.ui, id, "insert", false);
    w.ui.layout();
    assert!(w.has("Rows") && !w.has("Below"));
    assert_eq!(w.text(), PLACES);
    // and with the ribbon
    Ribbon::set_form(&mut w.ui, id, Form::Ribbon);
    w.ui.layout();
    assert!(!w.has("Below") && !w.has("One") && w.has("Three"));
    let narrow = w.find("Three").rect;
    Ribbon::set_tool_shown(&mut w.ui, id, ONE, true);
    Ribbon::set_group_shown(&mut w.ui, id, "insert", true);
    w.ui.layout();
    assert!(w.has("Below") && w.has("One") && w.find("Three").rect != narrow);
    assert_accessible(&mut w.ui);
    // a row with nothing left is not there, and what is left is in the middle
    let below = w.find("Below").rect;
    Ribbon::set_tool_shown(&mut w.ui, id, FIELD, false);
    w.ui.layout();
    assert!(w.find("Below").rect[1] < below[1]);
    assert_partial_repaint(&mut w.ui, w.size);
}

#[test]
fn what_is_not_seen_changes_without_closing_what_is_open() {
    let app = App::with(vec![MenuEntry::new(500, "Of the app")]);
    let mut w = window("w10", &app);
    w.click("List");
    let id = w.nodes.ribbon;
    Ribbon::set_group_shown(&mut w.ui, id, "table", false);
    Ribbon::set_group_shown(&mut w.ui, id, "show", false);
    Ribbon::set_tool_shown(&mut w.ui, id, ROWS, false);
    w.ui.layout();
    assert_eq!(w.ui.layer_count(), 1);
    // the same again is no change
    show_tab(&mut w, "home", true);
    Ribbon::set_tool_shown(&mut w.ui, id, ONE, true);
    assert_eq!(w.ui.layer_count(), 1);
    // and a tab with no group in sight stays as high as the others
    let top = w.ui.rect(w.nodes.content)[1];
    w.key(Key::Escape);
    w.click("View");
    w.ui.settle();
    w.ui.layout();
    assert_eq!((chosen(&w).as_str(), w.ui.rect(w.nodes.content)[1], w.has("Ruler")), ("view", top, false));
}

#[test]
fn a_place_counts_the_toolbars_that_are_hidden() {
    let app = App::default();
    let groups = |ids: &[&str]| ids.iter().enumerate().map(|(i, id)| RibbonGroup::columns(id, id, Icon::Font, vec![button(200 + i as u32, &format!("{id} tool"))])).collect::<Vec<_>>();
    let ribbon = || {
        Ribbon::new("Letter", vec![RibbonTab::groups("Home", groups(&["a", "b", "c", "d", "e"]))])
            .arrangement(Arrangement::from_text("top=x,a,b/c/d,e"))
            .form_at_first(Form::Toolbars)
    };
    let mut w = Window::with("w10", WIDE, ribbon());
    let id = w.nodes.ribbon;
    let hide = |w: &mut Window, ids: &[&str]| {
        ids.iter().for_each(|b| Ribbon::set_group_shown(&mut w.ui, id, b, false));
        w.ui.layout();
    };
    let at = |w: &mut Window, bar: &str| Window::centre(w.find(&format!("Move {bar}")).rect);
    let carry = |w: &mut Window, bar: &str, to: (i32, i32)| {
        let from = at(w, bar);
        w.drag(from, to, Mods::default());
        w.release(to);
        w.text()
    };
    // the row of c is not seen: the second one that is has d
    hide(&mut w, &["c", "d"]);
    let e = at(&mut w, "e");
    assert_eq!(carry(&mut w, "b", (e.0 - 2, e.1)), "top=a/c/d,b,e");
    // after the last that is seen
    assert_eq!(carry(&mut w, "a", (800, e.1 - 24)), "top=a/c/d,b,e", "it is alone, and stays");
    let first = at(&mut w, "a");
    assert_eq!(carry(&mut w, "e", (first.0 - 2, first.1)), "top=e,a/c/d,b");
    // the arrows go past what is not seen
    let mut w = Window::with("w10", WIDE, ribbon());
    hide(&mut w, &["b", "c"]);
    let steps = |w: &mut Window, bar: &str, keys: &[Key]| {
        w.focus(&format!("Move {bar}"));
        w.key(Key::Enter);
        let mut seen = Vec::new();
        for k in keys {
            w.key(*k);
            seen.push(w.text());
        }
        w.key(Key::Enter);
        seen
    };
    assert_eq!(steps(&mut w, "a", &[Key::Right]), ["top=a,b/c/d,e"], "there is nothing after it");
    let seen = steps(&mut w, "a", &[Key::Down]);
    assert_eq!(seen, ["top=b/c/a,d,e"]);
    // what is told counts what is seen
    let told: Vec<String> = w.ui.access().into_iter().filter(|n| n.access.live.is_some()).map(|n| n.access.name).collect();
    assert_eq!(told, ["a: Top, row 1, place 1"]);
    let _ = app;
}

#[test]
fn a_live_menu_is_asked_for_only_as_it_opens() {
    let app = App::with(vec![MenuEntry::new(500, "First").enabled(false), MenuEntry::new(501, "Second").checked(true), MenuEntry::new(0, "Deeper").submenu(vec![MenuEntry::new(502, "Third").enabled(false)])]);
    for style in ["w9x", "macos", "material"] {
        for toolbars in [false, true] {
            let mut w = if toolbars { bars(style, &app) } else { window(style, &app) };
            let id = w.nodes.ribbon;
            app.times();
            // the state of the commands, and what is seen
            for (command, on) in [(ONE, false), (LIST, false), (LIST, true), (500, true)] {
                Ribbon::set_enabled(&mut w.ui, id, command, on);
                Ribbon::set_on(&mut w.ui, id, command, on);
                w.ui.layout();
            }
            show_tab(&mut w, "table-tools", true);
            // the pointer over all of it, with nothing open
            for y in (2..90).step_by(6) {
                for x in (2..WIDE.0).step_by(11) {
                    w.ui.pointer_move(x, y);
                }
            }
            w.ui.pointer_leave();
            uui_testkit::shot_ui(&mut w.ui, w.size);
            w.ui.access();
            assert_eq!(app.times(), 0, "{style}, toolbars {toolbars}");
            // each opening asks once, and shows what there is then
            for name in ["List", "File"] {
                w.click(name);
                assert_eq!((app.times(), w.ui.layer_count()), (1, 1), "{style} {name}, toolbars {toolbars}");
                assert_eq!(expanded(&mut w, name), Some(true));
                assert!(w.find("First").access.disabled, "{name}");
                assert_eq!(w.find("Second").access.checked, Some(Checked::On));
                // the ribbon has another state of the same number, and does not change what the app said
                for on in [false, true] {
                    Ribbon::set_enabled(&mut w.ui, id, 500, on);
                    Ribbon::set_on(&mut w.ui, id, 501, !on);
                    w.ui.layout();
                }
                assert!(w.find("First").access.disabled);
                assert_eq!(w.find("Second").access.checked, Some(Checked::On));
                w.expand("Deeper");
                Ribbon::set_enabled(&mut w.ui, id, 502, false);
                Ribbon::set_enabled(&mut w.ui, id, 502, true);
                assert!(w.find("Third").access.disabled, "nor what is in it");
                w.key(Key::Escape);
                w.commands();
                w.choose("Second");
                assert_eq!((w.commands(), w.ui.layer_count(), app.times()), (vec![501], 0, 0), "{style} {name}");
                assert_eq!(expanded(&mut w, name), Some(false));
            }
            // the arrow of a split tool
            let arrow = w.all("Borders").into_iter().rfind(|n| n.access.popup.is_some()).unwrap();
            let (x, y) = Window::centre(arrow.rect);
            w.click_at(x, y);
            assert_eq!((app.times(), w.ui.layer_count()), (1, 1));
            w.key(Key::Escape);
        }
    }
}

#[test]
fn the_menu_of_a_tab_does_not_ask_for_the_live_ones_in_it() {
    let app = App::with(vec![MenuEntry::new(500, "First").enabled(false), MenuEntry::new(501, "Second")]);
    let mut w = bars("w10", &app);
    w.click("Home");
    w.expand("Text");
    assert_eq!((w.ui.layer_count(), app.times()), (2, 0));
    w.expand("List");
    assert_eq!((w.ui.layer_count(), app.times()), (3, 1));
    let id = w.nodes.ribbon;
    Ribbon::set_enabled(&mut w.ui, id, 500, false);
    Ribbon::set_enabled(&mut w.ui, id, 500, true);
    assert!(w.find("First").access.disabled);
    w.expand("Borders");
    assert_eq!((w.ui.layer_count(), app.times()), (3, 1));
    // the button half first
    let n = w.all("Borders").into_iter().rfind(|n| n.access.role == Role::MenuItem && n.access.popup.is_none()).unwrap();
    w.commands();
    w.ui.access_do(n.id, n.item, AccessAction::Activate);
    w.ui.layout();
    assert_eq!((w.commands(), w.ui.layer_count()), (vec![BORDERS], 0));
}

#[test]
fn the_menus_of_the_bar_follow_the_pointer_and_the_arrows() {
    let app = App::with(vec![MenuEntry::new(500, "First")]);
    let mut w = bars("w10", &app);
    let (file, home) = (Window::centre(w.find("File").rect), Window::centre(w.find("Home").rect));
    w.click("Home");
    w.ui.pointer_move(home.0 + 2, home.1);
    assert_eq!(app.times(), 0);
    w.ui.pointer_move(file.0, file.1);
    w.ui.layout();
    assert_eq!((app.times(), w.has("First"), expanded(&mut w, "File")), (1, true, Some(true)));
    w.ui.pointer_move(file.0 + 2, file.1);
    assert_eq!(app.times(), 0, "it is open");
    w.key(Key::Right);
    assert!(expanded(&mut w, "Home") == Some(true) && !w.has("First"));
    w.key(Key::Left);
    assert!(expanded(&mut w, "File") == Some(true) && w.has("First"));
    assert_eq!(app.times(), 1);
    // when the app opens its own, passing over the title opens nothing, and a press does
    *app.entries.borrow_mut() = None;
    w.key(Key::Right);
    w.ui.pointer_move(file.0, file.1);
    w.ui.layout();
    assert_eq!((w.ui.layer_count(), asked(&w)), (0, None));
    w.click("File");
    let a = asked(&w).unwrap();
    assert_eq!((a.command, a.rect, a.on, a.keyboard), (FILE, w.find("File").rect, SurfaceKey::Strip, false));
    assert_eq!(expanded(&mut w, "File"), Some(true));
    closed(&mut w);
    assert_eq!(expanded(&mut w, "File"), Some(false));
    for key in [Key::Down, Key::Enter, Key::Up] {
        w.focus("File");
        w.key(key);
        let a = asked(&w).unwrap_or_else(|| panic!("{key:?}"));
        assert_eq!((a.command, a.keyboard), (FILE, true), "{key:?}");
        closed(&mut w);
    }
    let n = w.find("File");
    assert!(w.ui.access_do(n.id, n.item, AccessAction::Expand));
    assert_eq!(asked(&w).map(|a| a.command), Some(FILE));
    // one with nothing in it opens nothing
    closed(&mut w);
    *app.entries.borrow_mut() = Some(vec![]);
    w.click("File");
    assert_eq!((w.ui.layer_count(), asked(&w), expanded(&mut w, "File")), (0, None, Some(false)));
    // and it is a menu again when it has something
    *app.entries.borrow_mut() = Some(vec![MenuEntry::new(500, "First")]);
    w.click("File");
    assert!(w.has("First"));
}

#[test]
fn a_live_title_that_does_not_fit_opens_from_the_dots() {
    let app = App::with(vec![MenuEntry::new(500, "First")]);
    let mut tabs = letter(&app);
    let file = tabs.remove(0);
    tabs.push(file);
    let mut w = Window::with("w10", (130, 300), Ribbon::new("Letter", tabs).form_at_first(Form::Toolbars));
    assert!(!w.has("File"), "{:?}", w.names());
    w.click("More");
    w.choose("File");
    assert_eq!((w.has("First"), app.times()), (true, 1));
    w.key(Key::Escape);
    *app.entries.borrow_mut() = None;
    w.click("More");
    w.choose("File");
    let a = asked(&w).unwrap();
    assert_eq!((a.command, a.rect), (FILE, w.find("More").rect));
    closed(&mut w);
    assert_eq!(w.ui.layer_count(), 0);
}

#[test]
fn a_menu_of_the_app_is_asked_for_where_its_tool_is() {
    let app = App::default();
    for rtl in [false, true] {
        let mut w = window("winui", &app);
        if rtl {
            w.ui.set_direction(Direction::Rtl);
            w.ui.layout();
        }
        let mut kept = w.keep();
        // in the ribbon
        let place = w.find("List").rect;
        w.click("List");
        assert_eq!(asked(&w), Some(Asked { command: LIST, rect: place, on: SurfaceKey::Strip, keyboard: false }));
        assert_eq!((asked(&w), w.commands(), w.ui.layer_count()), (None, vec![], 0));
        assert_eq!(expanded(&mut w, "List"), Some(true));
        w.same(&mut kept, "it looks open");
        // pressed again it is closed, and nothing is asked
        w.click("List");
        assert_eq!((asked(&w), expanded(&mut w, "List")), (None, Some(false)));
        w.focus("List");
        w.key(Key::Enter);
        assert!(asked(&w).unwrap().keyboard);
        closed(&mut w);
        closed(&mut w);
        assert_eq!(expanded(&mut w, "List"), Some(false));
        w.ui.focus_on(None);
        w.same(&mut kept, "and closed again");
        // the arrow of a split tool
        let arrow = w.all("Borders").into_iter().rfind(|n| n.access.popup.is_some()).unwrap();
        let (x, y) = Window::centre(arrow.rect);
        w.click_at(x, y);
        let a = asked(&w).unwrap();
        assert_eq!((a.command, a.on.clone()), (BORDERS, SurfaceKey::Strip));
        assert!(a.rect[0] <= arrow.rect[0] && a.rect[2] >= arrow.rect[2] && a.rect[1] <= arrow.rect[1]);
        closed(&mut w);
        // a menu of the ribbon that opened since is not taken for it
        w.click("List");
        asked(&w);
        *app.entries.borrow_mut() = Some(vec![MenuEntry::new(500, "First")]);
        let (x, y) = Window::centre(arrow.rect);
        w.click_at(x, y);
        assert!(w.has("First"));
        closed(&mut w);
        let open = w.all("Borders").into_iter().rfind(|n| n.access.popup.is_some()).unwrap();
        assert_eq!((open.access.expanded, w.ui.layer_count()), (Some(true), 1));
        w.key(Key::Escape);
        *app.entries.borrow_mut() = None;
    }
}

#[test]
fn a_menu_of_the_app_is_asked_for_from_what_is_open() {
    let app = App::default();
    // in a group that is a button
    let mut w = Window::with("w10", (110, 300), made(&app));
    w.click("Text");
    let place = w.find("List").rect;
    w.click("List");
    let a = asked(&w).unwrap();
    assert_eq!((a.command, a.rect), (LIST, place));
    let SurfaceKey::Layer(layer) = a.on else { panic!("{a:?}") };
    w.ui.set_layer_room(Some([-500, -500, 1500, 1500]));
    w.ui.layout();
    assert_eq!((w.ui.popups()[0].root, w.ui.layer_count()), (Some(layer), 1), "the group stays open below it");
    closed(&mut w);
    assert_eq!((expanded(&mut w, "List"), w.ui.layer_count()), (Some(false), 1));
    // the layer that asked may be gone
    w.click("List");
    w.key(Key::Escape);
    closed(&mut w);

    // in a loose toolbar
    let mut w = bars("w10", &app);
    Ribbon::set_arrangement(&mut w.ui, w.nodes.ribbon, Arrangement::from_text("top=insert;loose=text@100,200,300"));
    w.ui.layout();
    w.click("List");
    assert_eq!(asked(&w).unwrap().on, SurfaceKey::Bar("text".into()));
    closed(&mut w);
    // in the menu of a tab: below its title, which looks open
    w.click("Home");
    w.expand("Text");
    app.times();
    let list = w.all("List").into_iter().rfind(|n| n.access.role == Role::MenuItem).unwrap();
    let (x, y) = Window::centre(list.rect);
    w.ui.pointer_move(x, y);
    w.ui.layout();
    assert_eq!((asked(&w), w.ui.layer_count()), (None, 2), "the pointer only passes");
    w.click_at(x, y);
    let title = w.find("Home").rect;
    assert_eq!((asked(&w), w.ui.layer_count()), (Some(Asked { command: LIST, rect: title, on: SurfaceKey::Strip, keyboard: false }), 0));
    assert_eq!((expanded(&mut w, "Home"), w.commands()), (Some(true), vec![]));
    closed(&mut w);
    assert_eq!(expanded(&mut w, "Home"), Some(false));
    // a split one keeps its button half, and has an entry that asks
    w.click("Home");
    w.expand("Text");
    w.expand("Borders");
    assert_eq!((w.ui.layer_count(), asked(&w)), (3, None));
    w.choose("More");
    assert_eq!((asked(&w).map(|a| a.command), w.ui.layer_count()), (Some(BORDERS), 0));
}

#[test]
fn a_toolbar_goes_only_where_it_may() {
    let app = App::default();
    let handle = |w: &mut Window| Window::centre(w.find("Move Text").rect);
    let start = "top=text,insert/table";
    // only at the top, and loose
    let ribbon = || made(&app).form_at_first(Form::Toolbars).docks(&[DockSide::Top]);
    let mut w = Window::with("w10", WIDE, ribbon());
    for to in [(4, 300), (896, 300), (400, 416)] {
        let from = handle(&mut w);
        w.drag(from, to, Mods::default());
        assert!(Ribbon::surfaces(&mut w.ui, w.nodes.ribbon).iter().all(|s| s.key != SurfaceKey::Line), "no line shows for it");
        w.release(to);
        assert!(w.text().starts_with("top=insert/table;loose=text@"), "{to:?}: {}", w.text());
        w.double_click("Move Text");
        assert_eq!(w.text(), start);
    }
    // the arrows leave it at the edge
    w.focus("Move Text");
    w.key(Key::Enter);
    for _ in 0..3 {
        w.key(Key::Down);
    }
    assert!(w.text().contains("loose=text@"), "{}", w.text());
    for key in [Key::Left, Key::Down, Key::Right] {
        for _ in 0..60 {
            w.key(key);
        }
        assert!(w.text().contains("loose=text@"), "{key:?}: {}", w.text());
    }
    let bar = w.bar("Text").rect;
    assert!(bar[2] <= WIDE.0 && bar[3] <= WIDE.1 && bar[2] > WIDE.0 - 40 && bar[3] > WIDE.1 - 40, "{bar:?}");
    w.key(Key::Escape);
    assert_eq!(w.text(), start);
    // what the app kept from before
    Ribbon::set_arrangement(&mut w.ui, w.nodes.ribbon, Arrangement::from_text("top=table;start=text;loose=insert@5,6,7"));
    assert_eq!(w.text(), "top=table/text;loose=insert@5,6,7");

    // nowhere but at the top
    let mut w = Window::with("w10", WIDE, ribbon().loose(false).arrangement(Arrangement::from_text("top=table;end=insert;loose=text@50,60,70")));
    assert_eq!(w.text(), "top=table/insert/text");
    let from = handle(&mut w);
    w.drag(from, (400, 300), Mods { ctrl: true, ..Mods::default() });
    w.release((400, 300));
    assert_eq!(w.text(), "top=table/insert/text", "it goes back");
    w.double_click("Move Text");
    w.focus("Move Text");
    w.key(Key::Enter);
    w.key(Key::Down);
    w.key(Key::Enter);
    assert_eq!(w.text(), "top=table/insert/text");
    let from = handle(&mut w);
    w.ui.pointer_down(from.0, from.1, 1, Button::Secondary, Mods::default());
    w.ui.layout();
    assert!(w.find("Let loose").access.disabled, "{:?}", w.names());
    w.key(Key::Escape);
    // and it still moves among the others
    let to = Window::centre(w.find("Move Insert").rect);
    let from = handle(&mut w);
    w.drag(from, (to.0 - 2, to.1), Mods::default());
    w.release((to.0 - 2, to.1));
    assert_eq!(w.text(), "top=table/text,insert");
}

// ----- a ribbon over a document of somebody else -----

/// A window with only the ribbon, which paints nothing where the document is.
struct Above {
    w: Window,
}

impl Above {
    fn new(style: &str, ribbon: Ribbon) -> Above {
        let mut w = Window::with(style, WIDE, ribbon.open_content());
        let document = w.document;
        w.ui.remove(document);
        w.ui.set_layer_room(Some([-600, -600, 1600, 1600]));
        w.ui.layout();
        Above { w }
    }

    fn over(&mut self, back: Rgb) -> Vec<u32> {
        let (width, height) = self.w.size;
        let mut pixels = vec![back; (width * height) as usize];
        self.w.ui.paint_window(&mut uui_render_soft::Pixels::new(&mut pixels, width, height));
        pixels
    }

    fn surfaces(&mut self) -> Vec<Surface> {
        Ribbon::surfaces(&mut self.w.ui, self.w.nodes.ribbon)
    }

    /// Nothing is painted out of the surfaces, and what they say to be opaque is.
    #[track_caller]
    fn check(&mut self, what: &str) -> Vec<Surface> {
        let surfaces = self.surfaces();
        let (black, white) = (self.over(0), self.over(0x00FF_FFFF));
        let width = self.w.size.0;
        for (i, (b, w)) in black.iter().zip(&white).enumerate() {
            let (x, y) = (i as i32 % width, i as i32 / width);
            let on = |r: Rect| shape::contains(r, x, y);
            if (*b, *w) != (0, 0x00FF_FFFF) {
                assert!(surfaces.iter().any(|s| on(s.rect)), "{what}: ({x}, {y}) is painted, and out of {surfaces:?}");
            }
            if b != w {
                assert!(!surfaces.iter().any(|s| on(s.solid)), "{what}: ({x}, {y}) is seen through, in {surfaces:?}");
            }
        }
        assert_eq!(surfaces[0].key, SurfaceKey::Strip, "{what}");
        let (top, tabs) = self.w.ribbon().heights();
        assert_eq!(surfaces[0].solid, [0, 0, width, top], "{what}");
        assert!(tabs > 0 && tabs <= top, "{what}: {tabs} of {top}");
        surfaces
    }
}

fn keys(surfaces: &[Surface]) -> Vec<SurfaceKey> {
    surfaces.iter().map(|s| s.key.clone()).collect()
}

fn bar_key(id: &str) -> SurfaceKey {
    SurfaceKey::Bar(id.into())
}

#[test]
fn nothing_is_painted_out_of_the_surfaces() {
    let app = App::with(vec![MenuEntry::new(500, "First")]);
    for style in THEMES {
        for scale in [Scale::ONE, Scale::ratio(5, 4), Scale::ratio(2, 1)] {
            let what = format!("{style} at {scale:?}");
            let mut a = Above::new(style, made(&app));
            let id = a.w.nodes.ribbon;
            a.w.ui.set_scale(scale);
            a.w.ui.layout();
            assert_eq!(keys(&a.check(&what)), [SurfaceKey::Strip]);
            // what is open is in a surface of its own
            a.w.click("List");
            a.check(&format!("{what}, a menu"));
            assert_eq!(a.w.ui.popups().len(), 1);
            a.w.key(Key::Escape);
            a.w.focus("One");
            a.check(&format!("{what}, with the focus"));

            Ribbon::set_form(&mut a.w.ui, id, Form::Toolbars);
            a.w.ui.settle();
            a.w.ui.layout();
            assert_eq!(keys(&a.check(&format!("{what}, toolbars"))), [SurfaceKey::Strip]);
            a.w.focus("Three");
            a.check(&format!("{what}, toolbars with the focus"));
            // loose ones, the last in front, one of them half out of the window
            Ribbon::set_arrangement(&mut a.w.ui, id, Arrangement::from_text("top=show;loose=text@300,120,200;loose=insert@860,200,300"));
            a.w.ui.layout();
            let loose = a.check(&format!("{what}, loose"));
            assert_eq!(keys(&loose), [SurfaceKey::Strip, bar_key("text"), bar_key("insert")]);
            for (s, name) in loose[1..].iter().zip(["Text", "Insert"]) {
                let bar = a.w.bar(name).rect;
                assert!(shape::intersect(s.rect, bar) == bar && !s.leaving, "{what}: {s:?} has all of {bar:?}");
                assert!(s.rect[3] - bar[3] <= a.w.ui.env.spill(), "{what}: and little more");
            }
            // a side has toolbars
            Ribbon::set_arrangement(&mut a.w.ui, id, Arrangement::from_text("bottom=text;end=show"));
            a.w.ui.layout();
            a.check(&format!("{what}, at the sides"));
        }
    }
}

#[test]
fn a_carried_toolbar_and_its_line_have_surfaces() {
    let app = App::default();
    for style in THEMES {
        let mut a = Above::new(style, made(&app).form_at_first(Form::Toolbars));
        let from = Window::centre(a.w.find("Move Text").rect);
        let to = (400, 260);
        a.w.drag(from, to, Mods::default());
        let s = a.check(&format!("{style}, carried"));
        assert_eq!(keys(&s), [SurfaceKey::Strip, bar_key("text")], "{style}");
        // near a side that has nothing, and near the others
        for (to, line) in [((3, 300), true), ((400, 260), false), ((800, from.1), true)] {
            a.w.ui.pointer_move(to.0, to.1);
            a.w.ui.layout();
            let s = a.check(&format!("{style}, carried to {to:?}"));
            assert_eq!(s.last().unwrap().key == SurfaceKey::Line, line, "{style}: {s:?}");
        }
        a.w.ui.pointer_move(400, 260);
        a.w.release((400, 260));
        assert_eq!(keys(&a.check(style)), [SurfaceKey::Strip, bar_key("text")]);
    }
}

#[test]
fn the_surfaces_hold_what_flies_from_one_form_to_the_other() {
    let app = App::default();
    let places = "top=show;bottom=insert;loose=text@300,200,260"; // the one of the foot goes over the document
    for style in ["w10", "winui", "macos", "ios", "material"] {
        let mut a = Above::new(style, made(&app).arrangement(Arrangement::from_text(places)));
        let id = a.w.nodes.ribbon;
        let mut time = 0;
        a.w.ui.tick(time);
        let (mut below, mut leaving) = (false, false);
        for form in [Form::Toolbars, Form::Ribbon] {
            Ribbon::set_form(&mut a.w.ui, id, form);
            a.w.ui.layout();
            let top = a.w.ribbon().heights().0;
            for _ in 0..45 {
                let s = a.check(&format!("{style} at {time}"));
                assert_eq!(a.w.ribbon().heights().0, top, "{style}: the content has its place from the first frame");
                below |= s[0].rect[3] > s[0].solid[3];
                leaving |= s.iter().any(|s| s.leaving);
                time += 16;
                a.w.ui.tick(time);
            }
            assert_eq!(keys(&a.surfaces()).len(), if form == Form::Toolbars { 2 } else { 1 }, "{style}");
        }
        // where nothing moves they are there at once
        assert!(below, "{style}");
        assert_eq!(leaving, style != "w10", "{style}");
    }
}

#[test]
fn surfaces_and_slots_are_as_the_window_is() {
    let app = App::default();
    let mut a = Above::new("w10", made(&app).form_at_first(Form::Toolbars));
    let id = a.w.nodes.ribbon;
    Ribbon::set_arrangement(&mut a.w.ui, id, Arrangement::from_text("top=text;loose=insert@40,200,300"));
    a.w.ui.layout();
    let before = (a.surfaces()[1].rect, Ribbon::slots(&mut a.w.ui, id));
    a.w.ui.set_direction(Direction::Rtl);
    a.w.ui.layout();
    a.check("from right to left");
    let over = |r: Rect| [WIDE.0 - r[2], r[1], WIDE.0 - r[0], r[3]];
    assert_eq!(a.surfaces()[1].rect, over(before.0));
    let slots = Ribbon::slots(&mut a.w.ui, id);
    assert_eq!(slots.len(), 2);
    for (now, before) in slots.iter().zip(&before.1) {
        assert_eq!(now.rect, over(before.rect));
    }
}

/// The slots as told, which are where assistive technology finds them.
#[track_caller]
fn slots(w: &mut Window) -> Vec<(u32, SurfaceKey, bool, usize)> {
    let told = Ribbon::slots(&mut w.ui, w.nodes.ribbon);
    for s in &told {
        let name = if s.command == FIELD { "Field" } else { "Looks" };
        let all: Vec<Rect> = w.all(name).into_iter().filter(|n| n.item.is_some() && n.access.role == Role::Group).map(|n| n.rect).collect();
        assert!(all.contains(&s.rect), "{s:?} is not in {all:?}");
    }
    told.into_iter().map(|s| (s.command, s.on, s.small, s.count)).collect()
}

#[test]
fn every_slot_in_sight_is_told_where_it_is() {
    let app = App::default();
    let mut w = window("w10", &app);
    let id = w.nodes.ribbon;
    assert_eq!(slots(&mut w), [(FIELD, SurfaceKey::Strip, false, 0), (GALLERY, SurfaceKey::Strip, false, 4)]);
    w.click("View");
    assert_eq!(slots(&mut w), []);
    w.click("Home");
    Ribbon::set_tool_shown(&mut w.ui, id, FIELD, false);
    assert_eq!(slots(&mut w), [(GALLERY, SurfaceKey::Strip, false, 4)]);
    Ribbon::set_tool_shown(&mut w.ui, id, FIELD, true);
    // docked, loose, and carried
    Ribbon::set_form(&mut w.ui, id, Form::Toolbars);
    let small = |on: SurfaceKey| [(FIELD, on.clone(), true, 0), (GALLERY, on, true, 2)];
    assert_eq!(slots(&mut w), small(SurfaceKey::Strip));
    let from = Window::centre(w.find("Move Insert").rect);
    w.drag(from, (400, 300), Mods::default());
    assert_eq!(slots(&mut w), small(bar_key("insert")));
    w.release((400, 300));
    assert_eq!(slots(&mut w), small(bar_key("insert")));
    // in the menu of the tab: there it is in front
    w.click("Home");
    w.expand("Looks");
    let now = slots(&mut w);
    assert_eq!((now.len(), &now[0]), (2, &(FIELD, bar_key("insert"), true, 0)));
    assert!(matches!(now[1], (GALLERY, SurfaceKey::Layer(_), false, 4)), "{now:?}");
    w.key(Key::Escape);
    w.key(Key::Escape);
    assert_eq!(slots(&mut w), small(bar_key("insert")));

    // in a group that is a button, and behind a »
    let mut w = Window::with("w10", (110, 300), made(&app));
    assert_eq!(slots(&mut w), []);
    w.click("Insert");
    let now = slots(&mut w);
    assert!(now.len() == 2 && now.iter().all(|s| matches!(s.1, SurfaceKey::Layer(_)) && !s.2), "{now:?}");
    w.key(Key::Escape);
    assert_eq!(slots(&mut w), []);
    let mut w = Window::with("w10", (110, 300), made(&app).arrangement(Arrangement::from_text("top=insert")).form_at_first(Form::Toolbars));
    w.click("Insert: More");
    let now = slots(&mut w);
    assert!(now.iter().any(|s| matches!(s.1, SurfaceKey::Layer(_)) && s.2), "{now:?}");
}

#[test]
fn a_line_of_assistive_technology_says_whose_it_is() {
    let app = App::with(vec![MenuEntry::new(500, "First"), MenuEntry::separator(), MenuEntry::new(501, "Second")]);
    let of = |w: &mut Window| {
        let id = w.nodes.ribbon;
        let lines = w.ui.access();
        lines.into_iter().filter_map(|n| Some((n.access.name.clone(), Ribbon::key_of(&w.ui, id, n.id, n.item)?))).collect::<Vec<_>>()
    };
    let tab = |id: &str| LineKey::Tab(id.into());
    let group = |id: &str| LineKey::Group(id.into());
    let mut w = window("w10", &app);
    show_tab(&mut w, "table-tools", true);
    let lines = of(&mut w);
    let has = |lines: &[(String, LineKey)], name: &str, key: LineKey| assert!(lines.contains(&(name.into(), key.clone())), "{name} is not {key:?} in {lines:?}");
    for (name, key) in [
        ("File", tab("file")),
        ("Home", tab("home")),
        ("Table", tab("table-tools")),
        ("View", tab("view")),
        ("Text", group("text")),
        ("One", LineKey::Command(ONE)),
        ("Field", LineKey::Command(FIELD)),
        ("Borders", LineKey::Command(BORDERS)),
        ("Borders", LineKey::Menu(BORDERS)),
    ] {
        has(&lines, name, key);
    }
    w.click("List");
    let lines = of(&mut w);
    has(&lines, "First", LineKey::Command(500));
    has(&lines, "Second", LineKey::Command(501));
    // over the toolbars, with a tab less before the last
    let mut w = bars("w10", &app);
    let lines = of(&mut w);
    has(&lines, "View", tab("view"));
    has(&lines, "Text", group("text"));
    has(&lines, "Two", LineKey::Command(TWO));
    assert!(lines.iter().all(|l| !l.0.starts_with("Move") && !l.0.contains("oolbar")), "{lines:?}");
    w.click("Home");
    w.expand("Text");
    let lines = of(&mut w);
    has(&lines, "List", LineKey::Command(LIST));
    // a group that is a button, and what it opens
    let mut w = Window::with("w10", (110, 300), made(&app));
    has(&of(&mut w), "Insert", group("insert"));
    w.click("Insert");
    let lines = of(&mut w);
    assert_eq!(lines.iter().filter(|l| **l == ("Insert".into(), group("insert"))).count(), 2, "{lines:?}");
    // the corner of a group
    let mut w = window("w10", &app);
    show_tab(&mut w, "table-tools", true);
    w.click("Table");
    has(&of(&mut w), "Cells: Settings…", LineKey::Command(TABLE_SETTINGS));
}

#[test]
fn texts_widths_and_colours_change_and_what_is_open_stays() {
    let app = App::with(vec![MenuEntry::new(500, "First")]);
    for style in ["w10", "material"] {
        for toolbars in [false, true] {
            let mut w = if toolbars { bars(style, &app) } else { window(style, &app) };
            let id = w.nodes.ribbon;
            let mut kept = w.keep();
            w.click("List");
            Ribbon::set_label(&mut w.ui, id, ONE, "Another", None);
            Ribbon::set_label(&mut w.ui, id, TWO, "Two", Some("The second of them"));
            let wider = SlotWidth { base: 90, step: 0, least: 0, most: 0, small: 70 };
            Ribbon::set_slot(&mut w.ui, id, FIELD, wider);
            Ribbon::set_slot(&mut w.ui, id, GALLERY, SlotWidth { base: 20, step: 50, least: 1, most: 3, small: 80 });
            w.ui.layout();
            assert_eq!(w.ui.layer_count(), 1);
            w.key(Key::Escape);
            assert!(w.has("Another") && !w.has("One"));
            assert_eq!(w.find("Two").access.description, "The second of them");
            let wide = |s: &SlotSeen| s.rect[2] - s.rect[0];
            let now: Vec<i32> = Ribbon::slots(&mut w.ui, id).iter().map(wide).collect();
            assert_eq!(now, if toolbars { [70, 80] } else { [90, 170] }, "{style}");
            w.same(&mut kept, &format!("{style}, toolbars {toolbars}"));
            // the same again is no change
            assert!(!w.ui.needs_paint());
            Ribbon::set_label(&mut w.ui, id, TWO, "Two", Some("The second of them"));
            Ribbon::set_slot(&mut w.ui, id, FIELD, wider);
            assert!(!w.ui.needs_paint());
            // a colour comes and goes
            let before = w.keep();
            Ribbon::set_swatch(&mut w.ui, id, ONE, 0x00C0_392B);
            assert_eq!(w.ribbon().swatch(ONE), Some(0x00C0_392B));
            w.same(&mut kept, "with a colour");
            Ribbon::set_swatch(&mut w.ui, id, ONE, None);
            assert_eq!(w.ribbon().swatch(ONE), None);
            w.same(&mut kept, "without it");
            drop(before);
            // the name goes with the command to the menu of the tab
            if toolbars {
                w.click("Home");
                w.expand("Text");
                assert!(w.all("Another").iter().any(|n| n.access.role == Role::MenuItem));
            }
        }
    }
}

#[test]
fn a_ribbon_with_live_menus_leaves_nothing() {
    let app = App::with(vec![MenuEntry::new(500, "First")]);
    for _ in 0..2 {
        let mut w = bars("w10", &app);
        w.click("Home");
        w.expand("Text");
        w.expand("Borders");
        show_tab(&mut w, "table-tools", true);
        w.click("File");
        *app.entries.borrow_mut() = None;
        w.key(Key::Escape);
        w.click("File");
        w.ui.remove(w.nodes.ribbon);
        w.ui.layout();
        assert_eq!((Ribbon::take_asked(&w.ui, w.nodes.ribbon), Ribbon::slots(&mut w.ui, w.nodes.ribbon)), (None, vec![]));
        Ribbon::host_closed(&mut w.ui, w.nodes.ribbon);
        drop(w);
        assert_eq!(Rc::strong_count(&app.entries), 1);
        *app.entries.borrow_mut() = Some(vec![MenuEntry::new(500, "First")]);
    }
}

#[test]
fn a_group_of_fields_opens_as_it_is_in_the_menu_of_its_tab() {
    let field = |command, label| Tool::new(command, label, Icon::More, ToolKind::Slot { tall: false, base: 90, step: 0, least: 0, most: 0, small: 70 });
    let fields = RibbonGroup::cells("spacing", "Spacing", Icon::Rows, vec![Cell::Rows(vec![vec![field(1, "Before")], vec![field(2, "After")]]), Cell::Rows(vec![vec![button(3, "Same")]])]);
    let one = RibbonGroup::cells("size", "Sizes", Icon::Rows, vec![Cell::Rows(vec![vec![field(4, "Height")], vec![button(5, "Fit")]])]);
    let ribbon = Ribbon::new("Letter", vec![RibbonTab::groups("Layout", vec![fields, one])]).arrangement(Arrangement::new()).form_at_first(Form::Toolbars);
    let mut w = Window::with("w10", WIDE, ribbon);
    w.click("Layout");
    assert!(!w.has("Before") && !w.has("Same") && w.has("Height") && w.has("Fit"), "{:?}", w.names());
    w.expand("Spacing");
    let seen = Ribbon::slots(&mut w.ui, w.nodes.ribbon);
    assert!(seen.len() == 2 && seen.iter().all(|s| matches!(s.on, SurfaceKey::Layer(_))), "both in one panel: {seen:?}");
    assert!(w.has("Same"));
}

#[test]
fn a_menu_of_the_app_opens_beside_its_entry_where_the_host_asks_for_it() {
    let app = App::default();
    let mut w = Window::with("w10", WIDE, made(&app).form_at_first(Form::Toolbars).menus_beside(true));
    w.ui.set_layer_room(Some([-500, -500, 1500, 1500]));
    let beside = |w: &Window| {
        let popups = w.ui.popups();
        let menus = popups.iter().filter_map(|p| Some((p.root?, w.ui.get::<uui_overlays::MenuPopup>(p.root?)?)));
        let mut open = menus.filter_map(|(id, m)| m.beside(&w.ui.env, w.ui.rect(id)).map(|(i, _)| Ribbon::key_of(&w.ui, w.nodes.ribbon, id, Some(i)).unwrap()));
        open.next()
    };
    w.click("Home");
    w.expand("Text");
    w.expand("List");
    assert_eq!((beside(&w), asked(&w)), (Some(LineKey::Command(LIST)), None));
    // a split tool has its button half first, and what the app has beside the entry for the rest
    w.expand("Borders");
    assert_eq!(beside(&w), None);
    w.expand("More");
    assert_eq!((beside(&w), asked(&w)), (Some(LineKey::Menu(BORDERS)), None));
    w.key(Key::Escape);
    assert_eq!(beside(&w), None);
}

#[test]
fn the_title_of_a_tab_has_the_colour_the_app_gives_it() {
    const COLOR: Rgb = 0x0080_2060;
    for style in THEMES {
        let app = App::default();
        let mut w = window(style, &app);
        show_tab(&mut w, "table-tools", true);
        let painted = |w: &mut Window| {
            let r = w.find("Table").rect;
            let shot = uui_testkit::shot_ui(&mut w.ui, WIDE);
            (r[1]..r[3]).flat_map(|y| (r[0]..r[2]).map(move |x| (x, y))).filter(|(x, y)| shot.at(*x, *y) == COLOR).count()
        };
        assert_eq!(painted(&mut w), 0, "{style}");
        let tab = w.ribbon().tab_named("table-tools").unwrap();
        w.ui.take_damage();
        Ribbon::set_tab_color(&mut w.ui, w.nodes.ribbon, tab, Some(COLOR));
        assert!(!w.ui.take_damage().is_empty(), "{style}: it is painted again");
        assert!(painted(&mut w) > 0, "{style}");
        Ribbon::set_tab_color(&mut w.ui, w.nodes.ribbon, tab, None);
        assert_eq!(painted(&mut w), 0, "{style}");
    }
}

#[test]
fn a_split_tool_has_names_of_its_own_in_the_menu_of_its_tab() {
    let live = |entries: Option<Vec<(u32, &'static str)>>| -> AskMenu { Rc::new(move || entries.as_ref().map(|e| e.iter().map(|(n, l)| MenuEntry::new(*n, l)).collect())) };
    let split = |n: u32, label: &str, ask: AskMenu| Tool::new(n, label, Icon::Grid, ToolKind::Split(Opens::Live(ask)));
    let group = RibbonGroup::columns(
        "font",
        "Font",
        Icon::Font,
        vec![
            split(1, "Bottom border", live(Some(vec![(500, "Bottom border"), (501, "Top border")]))).entry_name("Borders"),
            split(2, "Fill colour", live(None)).menu_name("Colours"),
            split(3, "Underline", live(Some(vec![(510, "Double"), (511, "Dots")]))),
            split(4, "Shading", live(None)),
        ],
    );
    let ribbon = Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![group])]).arrangement(Arrangement::new()).form_at_first(Form::Toolbars).menus_beside(true);
    let mut w = Window::with("w10", WIDE, ribbon);
    w.ui.set_layer_room(Some([-500, -500, 1500, 1500]));
    w.click("Home");
    assert!(w.has("Borders") && !w.has("Bottom border") && w.has("Fill colour"), "{:?}", w.names());
    let lines = |w: &mut Window| w.ui.access().into_iter().filter(|n| n.access.role == Role::MenuItem).map(|n| n.access.name).skip(5).collect::<Vec<_>>();
    w.expand("Borders");
    assert_eq!(lines(&mut w), ["Bottom border", "Top border"], "what the button does is not there twice");
    w.expand("Fill colour");
    assert_eq!(lines(&mut w), ["Fill colour", "Colours"]);
    w.expand("Underline");
    assert_eq!(lines(&mut w), ["Underline", "Double", "Dots"]);
    w.expand("Shading");
    assert_eq!(lines(&mut w), ["Shading", "More"]);
}

/// The mark below a chosen tab, in the themes that have one, is of the colour of its title.
#[test]
fn the_mark_of_a_tab_with_a_colour_has_it_too() {
    const COLOR: Rgb = 0x0080_2060;
    for style in ["material", "winui"] {
        let app = App::default();
        let mut w = window(style, &app);
        show_tab(&mut w, "table-tools", true);
        let tab = w.ribbon().tab_named("table-tools").unwrap();
        Ribbon::set_tab_color(&mut w.ui, w.nodes.ribbon, tab, Some(COLOR));
        // how many of the lowest rows of the tab have a run of this colour
        let marked = |w: &mut Window| {
            w.ui.settle();
            let r = w.find("Table").rect;
            let shot = uui_testkit::shot_ui(&mut w.ui, WIDE);
            (r[3] - 6..r[3] + 2).filter(|y| (r[0]..r[2]).filter(|x| shot.at(*x, *y) == COLOR).count() > 8).count()
        };
        assert_eq!(marked(&mut w), 0, "{style}: it is not the chosen one");
        Ribbon::set_tab(&mut w.ui, w.nodes.ribbon, tab);
        assert!(marked(&mut w) >= 2, "{style}");
        Ribbon::set_tab_color(&mut w.ui, w.nodes.ribbon, tab, None);
        assert_eq!(marked(&mut w), 0, "{style}");
    }
}
