// SPDX-License-Identifier: MPL-2.0

//! Groups of cells, icons of the app, tips of their own, and tools that open something and are on.

mod common;

use std::cell::RefCell;
use std::rc::Rc;

use common::{THEMES, Window, theme};
use uui_controls::Icon;
use uui_core::*;
use uui_overlays::{APP_ICONS, MenuEntry};
use uui_ribbon::*;
use uui_testkit::{BlockText, Call, Calls};

const SIZE: (i32, i32) = (900, 420);

fn button(command: u32, label: &str) -> Tool {
    Tool::new(command, label, Icon::Copy, ToolKind::Button)
}

fn one(style: &str, width: i32, group: RibbonGroup) -> Window {
    Window::with(style, (width, SIZE.1), Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![group])]))
}

fn mixed() -> RibbonGroup {
    RibbonGroup::cells(
        "clip",
        "Clipboard",
        Icon::Paste,
        vec![
            Cell::Large(button(1, "Paste")),
            Cell::Rows(vec![vec![button(2, "Cut").medium()], vec![button(3, "Copy it").medium()], vec![button(4, "Brush").medium()]]),
            Cell::Rows(vec![vec![button(5, "One"), button(6, "Two")], vec![button(7, "Three"), button(8, "Four")]]),
            Cell::Large(button(9, "Link")),
        ],
    )
}

#[test]
fn a_large_tool_is_beside_three_rows() {
    for style in THEMES {
        let mut w = one(style, SIZE.0, mixed());
        let mut r = |name: &str| w.find(name).rect;
        let (paste, cut, copy, brush) = (r("Paste"), r("Cut"), r("Copy it"), r("Brush"));
        let (first, two, three, link) = (r("One"), r("Two"), r("Three"), r("Link"));
        // the three rows are over each other, as wide as the widest, and inside the height of the large one
        assert!(paste[2] <= cut[0] && cut[3] <= copy[1] && copy[3] <= brush[1], "{style}");
        assert_eq!([cut[0], cut[2], copy[0], copy[2]], [copy[0], copy[2], brush[0], brush[2]], "{style}");
        assert!(paste[1] <= cut[1] && brush[3] <= paste[3], "{style}: {paste:?} {cut:?} {brush:?}");
        // the two rows are after them, with the same space before and after
        assert!(copy[2] <= first[0] && first[2] <= two[0] && first[3] <= three[1], "{style}");
        assert!(((first[1] - paste[1]) - (paste[3] - three[3])).abs() <= 2, "{style}");
        assert!(two[2] <= link[0] && (link[1], link[3]) == (paste[1], paste[3]), "{style}");
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        for (name, command) in [("Paste", 1), ("Copy it", 3), ("Four", 8), ("Link", 9)] {
            w.commands();
            w.click(name);
            assert_eq!(w.commands(), [command], "{style}");
        }
    }
}

#[test]
fn cells_give_way_and_nothing_is_lost() {
    let names = ["Paste", "Cut", "Copy it", "Brush", "One", "Two", "Three", "Four", "Link"];
    let mut last = i32::MAX;
    for width in (60..500).rev().step_by(4) {
        let mut w = one("w10", width, mixed());
        if !w.has("Paste") {
            w.click("Clipboard");
        }
        for name in names {
            assert!(w.has(name), "{width}: {name}");
        }
        let paste = w.find("Paste").rect;
        assert!(paste[3] - paste[1] <= last, "{width}");
        if w.ui.layer_count() == 0 {
            last = paste[3] - paste[1];
            assert!(w.find("Link").rect[2] <= width);
        }
    }
}

#[test]
fn a_toolbar_has_a_line_only_between_rows_of_several_tools() {
    let mut w = one("w9x", SIZE.0, mixed());
    w.click("Collapse into toolbars");
    let mut r = |name: &str| w.find(name).rect;
    let space = |a: Rect, b: Rect| b[0] - a[2];
    let usual = space(r("Paste"), r("Cut"));
    assert_eq!([space(r("Cut"), r("Copy it")), space(r("Copy it"), r("Brush")), space(r("Brush"), r("One")), space(r("Four"), r("Link"))], [usual; 4]);
    assert!(space(r("Two"), r("Three")) > usual);
    assert_eq!(r("Paste")[1], r("Link")[1]);
}

#[test]
fn more_than_three_rows_go_beside() {
    let rows = (1..=5).map(|i| vec![button(i, &format!("Tool {i}"))]).collect();
    let mut w = one("w10", SIZE.0, RibbonGroup::cells("g", "Group", Icon::Paste, vec![Cell::Rows(rows)]));
    let at: Vec<Rect> = (1..=5).map(|i| w.find(&format!("Tool {i}")).rect).collect();
    assert_eq!((at[0][0], at[1][0]), (at[2][0], at[2][0]));
    assert!(at[3][0] >= at[2][2] && at[3][0] == at[4][0] && at[3][1] < at[4][1]);
}

#[test]
fn an_icon_of_the_app_is_a_glyph_in_the_colour_of_the_label() {
    assert_eq!(APP_ICONS, "uui-app-icons");
    let (icon, entry) = ("\u{E012}", '\u{E013}');
    let glyph = icon.chars().next().unwrap();
    for style in THEMES {
        let log = Rc::new(RefCell::new(Vec::new()));
        let mut ui = Ui::new(Env::new(theme(style), theme(style), Box::new(Calls { engine: BlockText::default(), log: log.clone() })), Flex::column());
        ui.resize(SIZE.0, SIZE.1);
        let tools = vec![
            Tool::new(1, "Large", glyph, ToolKind::Button).large(),
            Tool::new(2, "Small", glyph, ToolKind::Button),
            Tool::new(3, "Dim", glyph, ToolKind::Button).enabled(false),
            Tool::new(4, "Menu", glyph, ToolKind::Drop(Opens::Menu(vec![MenuEntry::new(5, "Entry").glyph(entry)]))).medium(),
        ];
        let root = ui.root();
        let nodes = Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![RibbonGroup::columns("g", "Group", glyph, tools)])]).build(&mut ui, root);
        ui.set_grow(nodes.ribbon, 1);
        ui.layout();
        log.borrow_mut().clear();
        let shot = uui_testkit::shot_ui(&mut ui, SIZE);
        let drawn = |log: &Rc<RefCell<Vec<Call>>>, what: &str| log.take().iter().filter(|c| matches!(c, Call::Draw(_, t, _) if t == what)).count();
        assert_eq!(drawn(&log, icon), 4, "{style}");
        // a glyph of these tests is a block half as wide as its size, 7/10 as high, and in the middle of its place
        let part = Part::Common(Common::Tool { place: uui_core::Place::Only, column: false });
        let size = ui.env.size(Size::ToolIcon);
        for (name, state) in [("Small", State::NONE), ("Dim", State::DISABLED)] {
            let color = ui.env.label(part, State::ACTIVE.with(state));
            let r = ui.access().into_iter().find(|n| n.access.name == name).unwrap().rect;
            let of: Vec<(i32, i32)> = (r[1]..r[3]).flat_map(|y| (r[0]..r[2]).map(move |x| (x, y))).filter(|p| shot.at(p.0, p.1) == color).collect();
            let row = of.iter().filter(|p| p.1 == (r[1] + r[3]) / 2).count() as i32;
            assert_eq!(row, size / 2 - 1, "{style}: {name}");
            let (x, y) = Window::centre(r);
            assert_eq!(shot.at(x - 1, y), color, "{style}: {name} is not in the middle");
        }
        // in a menu
        let menu = ui.access().into_iter().find(|n| n.access.name == "Menu").unwrap();
        assert!(ui.access_do(menu.id, menu.item, AccessAction::Expand));
        ui.layout();
        uui_testkit::shot_ui(&mut ui, SIZE);
        assert_eq!(drawn(&log, &String::from(entry)), 1, "{style}");
    }
}

#[test]
fn a_tip_of_its_own_is_shown_also_where_the_label_is() {
    let tools = vec![
        button(1, "Paste").large().tip("Paste what was copied").shortcut("Ctrl+V"),
        button(2, "Cut").medium(),
        button(3, "Bold").tip("Heavy letters"),
        button(4, "Italic").shortcut("Ctrl+I"),
    ];
    let log = Rc::new(RefCell::new(Vec::new()));
    let mut ui = Ui::new(Env::new(theme("w10"), theme("w10"), Box::new(Calls { engine: BlockText::default(), log: log.clone() })), Flex::column());
    ui.resize(SIZE.0, SIZE.1);
    let root = ui.root();
    let nodes = Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![RibbonGroup::columns("g", "Group", Icon::Paste, tools)])]).build(&mut ui, root);
    ui.set_grow(nodes.ribbon, 1);
    let mut clock = 0;
    let mut tip = |name: &str| {
        let n = ui.access().into_iter().find(|n| n.access.name == name).unwrap();
        let (x, y) = Window::centre(n.rect);
        ui.pointer_move(x, SIZE.1 - 1);
        ui.pointer_move(x, y);
        clock += 3000;
        ui.tick(clock);
        clock += 3000;
        ui.tick(clock);
        log.borrow_mut().clear();
        uui_testkit::shot_ui(&mut ui, SIZE);
        // it is painted last, after the texts of the ribbon
        let last = log.borrow().iter().rev().find_map(|c| if let Call::Draw(_, text, _) = c { Some(text.clone()) } else { None });
        (last.unwrap(), n.access.description)
    };
    let none = tip("Cut").0;
    assert!(["Group", "Cut", "Home"].contains(&none.as_str()), "a tip that only says the label again: {none}");
    let of = |text: &str, description: &str| (String::from(text), String::from(description));
    assert_eq!(tip("Paste"), of("Paste what was copied (Ctrl+V)", "Paste what was copied"));
    assert_eq!(tip("Bold"), of("Heavy letters", "Heavy letters"));
    assert_eq!(tip("Italic"), of("Italic (Ctrl+I)", ""));
}

#[test]
fn a_tool_that_opens_something_shows_that_it_is_on() {
    let menu = || Opens::Menu(vec![MenuEntry::new(10, "Double")]);
    let group = || {
        let tools = vec![Tool::new(1, "Underline", Icon::Font, ToolKind::Split(menu())), Tool::new(2, "Case", Icon::Font, ToolKind::Drop(menu()))];
        RibbonGroup::rows("g", "Group", Icon::Paste, vec![tools])
    };
    for style in THEMES {
        for bars in [false, true] {
            let mut w = one(style, SIZE.0, group());
            if bars {
                w.click("Collapse into toolbars");
            }
            w.ui.pointer_move(0, SIZE.1 - 1);
            let mut kept = w.keep();
            let checked = |w: &mut Window, name: &str| w.all(name).iter().map(|n| n.access.checked).collect::<Vec<_>>();
            assert_eq!((checked(&mut w, "Underline"), checked(&mut w, "Case")), (vec![None, None], vec![None]));
            for (command, name) in [(1, "Underline"), (2, "Case")] {
                let r = w.find(name).rect;
                let before = uui_testkit::shot_ui(&mut w.ui, w.size);
                w.ui.take_damage();
                Ribbon::set_on(&mut w.ui, w.nodes.ribbon, command, true);
                w.same(&mut kept, style);
                let after = uui_testkit::shot_ui(&mut w.ui, w.size);
                let differs = (r[1]..r[3]).any(|y| (r[0]..r[2]).any(|x| before.at(x, y) != after.at(x, y)));
                assert!(differs, "{style}: {name} looks the same");
            }
            // only the half that does something is on
            assert_eq!((checked(&mut w, "Underline"), checked(&mut w, "Case")), (vec![Some(Checked::On), None], vec![Some(Checked::On)]));
            Ribbon::set_on(&mut w.ui, w.nodes.ribbon, 1, false);
            assert_eq!(checked(&mut w, "Underline"), [None, None]);
            // using it does not turn it over: the app says what it is
            w.commands();
            w.click("Underline");
            assert_eq!((w.commands(), w.ribbon().is_on(1)), (vec![1], false));
        }
    }
}

#[test]
fn the_text_of_a_large_tool_is_never_cut_and_a_split_one_stands_as_the_others() {
    let menu = || Opens::Menu(vec![MenuEntry::new(10, "Entry")]);
    let label = "Preenchimento da Forma";
    let large = |command, label: &str, kind| Cell::Large(Tool::new(command, label, Icon::Theme, kind).large());
    for style in THEMES {
        for scale in [100, 150] {
            let cells = vec![
                large(1, label, ToolKind::Button),
                large(2, label, ToolKind::Drop(menu())),
                large(3, label, ToolKind::Split(menu())),
                large(4, "Classifica\u{E7}\u{E3}o de Slides", ToolKind::Button),
                large(5, "Marca-d'\u{E1}gua", ToolKind::Split(menu())),
                large(6, "Novo", ToolKind::Split(menu())),
            ];
            let log = Rc::new(RefCell::new(Vec::new()));
            let mut ui = Ui::new(Env::new(theme(style), theme(style), Box::new(Calls { engine: BlockText::default(), log: log.clone() })), Flex::column());
            ui.set_scale(Scale::ratio(scale, 100));
            ui.resize(1600, SIZE.1);
            let root = ui.root();
            let nodes = Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![RibbonGroup::cells("g", "Group", Icon::Paste, cells)])]).build(&mut ui, root);
            ui.set_grow(nodes.ribbon, 1);
            ui.layout();
            log.borrow_mut().clear();
            let shot = uui_testkit::shot_ui(&mut ui, (1600, SIZE.1));
            let drawn: Vec<String> = log.borrow().iter().filter_map(|c| if let Call::Draw(_, text, _) = c { Some(text.clone()) } else { None }).collect();
            for line in ["Preenchimento", "da Forma", "Classifica\u{E7}\u{E3}o", "de Slides", "Marca-d'\u{E1}gua", "Novo"] {
                assert!(drawn.iter().any(|d| d == line), "{style} {scale}: {line} in {drawn:?}");
            }
            assert!(!drawn.iter().any(|d| d.contains('\u{2026}')), "{style} {scale}: {drawn:?}");
            // the icon, the lines of the text and the mark are at the same places, whatever the tool does
            let all: Vec<AccessNode> = ui.access().into_iter().filter(|n| n.access.name == label).collect();
            let (plain, drop, main, arrow) = (all[0].rect, all[1].rect, all[2].rect, all[3].rect);
            assert_eq!((main[1], arrow[3], main[2] - main[0]), (drop[1], drop[3], drop[2] - drop[0]), "{style} {scale}");
            let line = ui.env.line(TextRole::Body);
            for y in drop[1]..drop[3] {
                for x in 0..drop[2] - drop[0] {
                    assert_eq!(shot.at(main[0] + x, y), shot.at(drop[0] + x, y), "{style} {scale}: the split one at {x}, {}", y - drop[1]);
                    if y < main[3] + 2 * line - 1 {
                        assert_eq!(shot.at(plain[0] + x, y), shot.at(drop[0] + x, y), "{style} {scale}: the button at {x}, {}", y - drop[1]);
                    }
                }
            }
        }
    }
}

#[test]
fn large_tools_that_give_way_fill_their_columns() {
    let names = ["Cover page", "Blank page", "Page break", "Breaks", "Table", "Picture", "Link"];
    let large = |i: usize| Cell::Large(Tool::new(i as u32 + 1, names[i], Icon::Copy, ToolKind::Button).large());
    for style in THEMES {
        let mut forms = Vec::new();
        for width in (200..900).rev().step_by(3) {
            let groups = vec![
                RibbonGroup::cells("pages", "Pages", Icon::Copy, (0..4).map(large).collect()),
                RibbonGroup::cells("rest", "Rest", Icon::Copy, (4..6).map(large).chain([Cell::Rows(vec![vec![button(7, names[6]).medium()]])]).collect()),
            ];
            let mut w = Window::with(style, (width, SIZE.1), Ribbon::new("Letter", vec![RibbonTab::groups("Home", groups)]));
            if !w.has("Cover page") || !w.has("Link") {
                continue; // closed
            }
            let rects = names.map(|n| w.find(n).rect);
            let tool = w.ui.env.size(Size::Tool);
            let high = |r: Rect| r[3] - r[1] > tool;
            let mut columns: Vec<Vec<Rect>> = Vec::new();
            for r in rects {
                match columns.last_mut().filter(|c| c[0][0] == r[0]) {
                    Some(c) => c.push(r),
                    None => columns.push(vec![r]),
                }
            }
            forms.push(columns.iter().map(Vec::len).collect::<Vec<_>>());
            // the last tool of the app is alone at first, and one that was large never is
            for c in columns.iter().filter(|c| !high(c[0])) {
                assert!(c.len() > 1 || c[0] == rects[6], "{style} {width}: {columns:?}");
                assert!(c.windows(2).all(|p| p[1][1] - p[0][3] == c[1][1] - c[0][3]), "{style} {width}: the same space between them");
            }
            assert!(rects[6][2] <= width, "{style} {width}");
        }
        forms.dedup();
        assert_eq!(forms[..3], [vec![1; 7], vec![1, 1, 1, 1, 3], vec![1, 3, 3]], "{style}");
    }
}

#[test]
fn a_tool_without_an_icon_is_never_without_its_text() {
    let blank = |command, label, kind| Tool::new(command, label, ToolIcon::Glyph(' '), kind);
    let group = || {
        let rows = vec![vec![blank(1, "Header Row", ToolKind::Check)], vec![blank(2, "Total Row", ToolKind::Check)], vec![blank(3, "Text only", ToolKind::Button), button(4, "Icon")]];
        RibbonGroup::cells("options", "Options", Icon::Grid, vec![Cell::Rows(rows)])
    };
    for style in THEMES {
        for width in [900, 200] {
            let mut w = one(style, width, group());
            for form in [Form::Ribbon, Form::Toolbars] {
                Ribbon::set_form(&mut w.ui, w.nodes.ribbon, form);
                w.ui.layout();
                for name in ["Header Row", "Total Row", "Text only"] {
                    if form == Form::Toolbars && width == 200 && !w.has(name) {
                        continue; // behind the »
                    }
                    let r = w.find(name).rect;
                    let text = w.ui.env.width(TextRole::Body, name);
                    assert!(r[2] - r[0] >= text, "{style} {width} {form:?}: {name} is {r:?}, and its text {text}");
                }
            }
        }
    }
}

#[test]
fn one_tool_beside_a_full_column_is_on_its_first_line() {
    let rows = |names: &[(u32, &str)]| Cell::Rows(names.iter().map(|(n, name)| vec![button(*n, name).medium()]).collect());
    let y = |cells: Vec<Cell>, name: &str| one("w10", 900, RibbonGroup::cells("show", "Show", Icon::Gear, cells)).find(name).rect[1];
    let full = || rows(&[(1, "One"), (2, "Two"), (3, "Three")]);
    assert_eq!(y(vec![full(), rows(&[(4, "Alone")])], "Alone"), y(vec![full()], "One"));
    assert!(y(vec![rows(&[(4, "Alone")])], "Alone") > y(vec![full()], "One"), "with nothing beside it, it is in the middle");
    assert!(y(vec![full(), rows(&[(4, "Fourth"), (5, "Fifth")])], "Fourth") > y(vec![full()], "One"), "two have the same space around them");
    // also beside a large button, and on the line of the first of two
    let large = || Cell::Large(button(6, "Names"));
    assert_eq!(y(vec![large(), rows(&[(4, "Alone")])], "Alone"), y(vec![full()], "One"));
    let two = || rows(&[(1, "One"), (2, "Two")]);
    assert_eq!(y(vec![two(), rows(&[(4, "Alone")])], "Alone"), y(vec![two()], "One"));
}

#[test]
fn the_boxes_of_a_column_are_in_line_after_their_captions() {
    let field = |n, name: &str, caption: &str| Tool::new(n, name, Icon::Copy, ToolKind::Box(Choice::new(&["One", "Two"]).chosen(1).caption(caption).width(64)));
    for style in THEMES {
        let rows = vec![vec![field(1, "Indent left", "Left:")], vec![field(2, "Indent right", "To the right:")], vec![Tool::new(3, "Plain", Icon::Copy, ToolKind::Box(Choice::new(&["One"]).width(40)))]];
        let mut w = one(style, SIZE.0, RibbonGroup::cells("g", "Group", Icon::Paste, vec![Cell::Rows(rows)]));
        let (left, right, plain) = (w.find("Indent left").rect, w.find("Indent right").rect, w.find("Plain").rect);
        // each is one thing with its caption, as wide as the widest; one without a caption keeps its width
        assert_eq!((left[0], left[2]), (right[0], right[2]), "{style}");
        assert!(left[2] - left[0] > 64 + 40 && plain[2] - plain[0] < 60, "{style}: {left:?} {plain:?}");
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        // the list opens under the box, and not under what is before it
        w.click("Indent left");
        let (first, second) = (w.find("One").rect, w.find("Two").rect);
        assert!(first[0] > left[0] + 40 && first[1] >= left[3] - 2 && second[1] >= first[3], "{style}: {left:?} {first:?}");
        w.click("One");
        assert_eq!(w.ribbon().chosen(1), Some(0), "{style}");
        // in a toolbar too, and at a side only its button is left
        w.click("Collapse into toolbars");
        let bar = w.find("Indent left").rect;
        assert!(bar[2] - bar[0] > 64 + 20, "{style}");
    }
}

#[test]
fn a_box_with_arrows_goes_from_name_to_name() {
    let field = || Tool::new(1, "Before", Icon::Copy, ToolKind::Box(Choice::new(&["0 pt", "6 pt", "12 pt"]).chosen(1).caption("Before:").width(84).steps()));
    for style in THEMES {
        let mut w = one(style, SIZE.0, RibbonGroup::cells("g", "Group", Icon::Paste, vec![Cell::Rows(vec![vec![field()], vec![button(2, "Other")]])]));
        let node = w.find("Before");
        assert_eq!((node.access.role, node.access.value.as_deref(), node.access.popup), (Role::SpinButton, Some("6 pt"), None), "{style}");
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        let r = node.rect;
        let (x, middle) = (r[2] - 10, (r[1] + r[3]) / 2);
        for (y, now) in [(middle - 4, 2), (middle - 4, 2), (middle + 4, 1), (middle + 4, 0), (middle + 4, 0)] {
            w.click_at(x, y);
            assert_eq!((w.ribbon().chosen(1), w.ui.layer_count()), (Some(now), 0), "{style}");
        }
        // the rest of it takes the keyboard and changes nothing; the keys go up and down
        w.click_at(r[0] + 6, middle);
        w.click_at(x - 30, middle);
        assert_eq!((w.ribbon().chosen(1), w.ui.layer_count()), (Some(0), 0), "{style}");
        for (key, now) in [(Key::Up, 1), (Key::Up, 2), (Key::Up, 2), (Key::Down, 1)] {
            w.ui.key(key, Mods::default());
            assert_eq!(w.ribbon().chosen(1), Some(now), "{style}");
        }
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        // one that is not to be used does nothing
        Ribbon::set_enabled(&mut w.ui, w.nodes.ribbon, 1, false);
        w.click_at(x, middle - 4);
        assert_eq!(w.ribbon().chosen(1), Some(1), "{style}");
        // in a toolbar too
        Ribbon::set_enabled(&mut w.ui, w.nodes.ribbon, 1, true);
        w.click("Collapse into toolbars");
        let r = w.find("Before").rect;
        w.click_at(r[2] - 10, (r[1] + r[3]) / 2 - 4);
        assert_eq!(w.ribbon().chosen(1), Some(2), "{style}");
    }
}

#[test]
fn what_opens_only_what_cannot_be_used_does_not_open() {
    for style in THEMES {
        // closed, for there is no room
        let mut w = one(style, 60, mixed());
        assert!(!w.find("Clipboard").access.disabled, "{style}");
        let all = |w: &mut Window, on: bool| (1..=9).for_each(|c| Ribbon::set_enabled(&mut w.ui, w.nodes.ribbon, c, on));
        all(&mut w, false);
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        assert!(w.find("Clipboard").access.disabled, "{style}");
        w.click("Clipboard");
        assert_eq!(w.ui.layer_count(), 0, "{style}");
        // one of them is enough
        Ribbon::set_enabled(&mut w.ui, w.nodes.ribbon, 3, true);
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        w.click("Clipboard");
        assert_eq!(w.ui.layer_count(), 1, "{style}");

        // the same for what does not fit in a toolbar, and in the menu of the tab
        let mut w = one(style, 220, mixed());
        Ribbon::set_form(&mut w.ui, w.nodes.ribbon, Form::Toolbars);
        assert!(!w.find("Clipboard: More").access.disabled, "{style}");
        w.click("Home");
        assert!(!w.find("Clipboard").access.disabled, "{style}");
        w.ui.dismiss_light();
        all(&mut w, false);
        uui_testkit::assert_partial_repaint(&mut w.ui, w.size);
        assert!(w.find("Clipboard: More").access.disabled, "{style}");
        w.click("Home");
        assert!(w.find("Clipboard").access.disabled, "{style}");
    }
}

#[test]
fn the_more_of_a_locked_row_follows_the_tools_of_all_its_toolbars() {
    let group = |id: &str, from: u32| {
        let tools = (from..from + 4).map(|i| Tool::new(i, &format!("Tool {i}"), Icon::Font, ToolKind::Button)).collect();
        RibbonGroup::rows(id, id, Icon::Paste, vec![tools])
    };
    for style in THEMES {
        let ribbon = Ribbon::new("Letter", vec![RibbonTab::groups("Home", vec![group("a", 1), group("b", 11)])]).form_at_first(Form::Toolbars);
        let mut w = Window::with(style, (150, SIZE.1), ribbon);
        let id = w.nodes.ribbon;
        Ribbon::set_arrangement(&mut w.ui, id, Arrangement::new().top(&["a", "b"]));
        Ribbon::set_locked(&mut w.ui, id, true);
        for i in (1..5).chain(11..15) {
            Ribbon::set_enabled(&mut w.ui, id, i, false);
        }
        assert!(!w.has("Tool 14"), "{style}: it is behind the mark");
        w.ui.pointer_move(0, SIZE.1 - 1);
        let mut kept = w.keep();
        // one of the second toolbar, which is all behind it
        for on in [true, false] {
            let before = uui_testkit::shot_ui(&mut w.ui, w.size);
            w.ui.take_damage();
            Ribbon::set_enabled(&mut w.ui, id, 14, on);
            w.same(&mut kept, style);
            assert!(before != uui_testkit::shot_ui(&mut w.ui, w.size), "{style}: the mark looks the same");
        }
    }
}
