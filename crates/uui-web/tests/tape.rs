// SPDX-License-Identifier: MPL-2.0

//! The tape: what each thing in it does, and what is refused.

mod common;

use common::*;
use uui_core::Rgb;
use uui_ribbon::{Form, SlotWidth};
use uui_web::exports::*;
use uui_web::tape::{self, Change, MenuPlace};

fn new(tape: &[u8]) -> i32 {
    give(tape);
    let id = uui_new(900, 500, 1 << 16, theme("w10"), 0, -1);
    if id >= 0 {
        uui_free(id as usize);
    }
    id
}

fn why(tape: &[u8]) -> String {
    assert_eq!(new(tape), -1);
    said(uui_error())
}

/// A tape with every op of a description.
fn all() -> Tape {
    Tape::new(1)
        .u8(1).str("Letter").u8(1).u8(1).str("view").str("top=view%2Fshow").str("top=home%2Ftext").u8(1 | 8).u8(0)
        .u8(2).str("more").str("Mais")
        .u8(3).str("file").str("File").u32(FILE).u8(0)
        .u8(3).str("home").str("Home").u32(0).u8(4)
        .u8(4).str("home/text").str("Text").u32(ICON).u32(DIALOG).u8(4)
        .u8(5).u8(8).u32(PASTE).u8(4).u32(BORDERS_MENU).u8(2).u32(ICON + 1).str("Paste").str("Paste it").str("Ctrl+V").u8(1 | 2).i32(0x0012_3456)
        .u8(6).u8(8).u32(BOLD).u8(1).u32(0).u8(0).u32(ICON + 2).str("Bold").str("").str("").u8(2 | 4).i32(-1).u8(10)
        .u8(9).u32(FIELD).str("Font").u8(1).all(&[10, 20, 1, 3, 40]).u8(4)
        .u8(7).u8(8).u32(FONTS).u8(3).u32(FONTS).u8(1).u32(0).str("Fonts").str("").str("").u8(1).i32(-1)
        .u8(3).str("view").str("View").u32(0).u8(0)
        .u8(4).str("view/show").str("Show").u32(0).u32(0).u8(0)
        .u8(6).u8(8).u32(RULER).u8(2).u32(0).u8(1).u32(ICON).str("Ruler").str("").str("").u8(1).i32(-1)
}

#[test]
fn a_ribbon_is_as_its_tape_says() {
    let asked = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let d = tape::description(&all().0, |place| {
        asked.borrow_mut().push(place);
        std::rc::Rc::new(|| None)
    })
    .unwrap();
    // each menu is of its place, and is not asked for yet
    asked.borrow_mut().sort();
    assert_eq!(*asked.borrow(), [FILE, FONTS, BORDERS_MENU]);
    assert_eq!((d.words.more.as_str(), d.tab.as_deref(), d.places.unwrap().to_text().as_str()), ("Mais", Some("view"), "top=view%2Fshow"));
    assert_eq!(d.menus, [MenuPlace { command: PASTE, place: BORDERS_MENU, tab: 1, group: "home/text".into() }]);
    let r = &d.ribbon;
    assert_eq!((r.form(), r.is_locked(), r.tab_id(r.tab())), (Form::Toolbars, true, Some("view")));
    assert_eq!(r.arrangement_now().to_text(), "top=home%2Ftext");
    assert_eq!((r.is_on(PASTE), r.is_on(BOLD), r.is_on(RULER)), (true, true, false));
    assert_eq!((r.is_enabled(PASTE), r.is_enabled(BOLD), r.is_enabled(RULER)), (true, false, true));
    assert_eq!((r.swatch(PASTE), r.swatch(BOLD)), (Some(0x0012_3456 as Rgb), None));
    assert!(new(&all().0) >= 0);
}

#[test]
fn what_a_tape_says_is_seen_and_heard() {
    let mut p = Page::new(&letter(0, ""), "w10", 1 << 16);
    for name in ["File", "Home", "View", "Text", "Paste", "Bold", "Copy", "Borders", "Font", "Fonts", "Looks", "Styles"] {
        assert!(p.has(name), "{name}");
    }
    assert!(!p.has("Table") && !p.has("Ruler"));
    // a tip that is not the name, a shortcut, on, disabled and hidden, in a tape of its own
    let tape = Tape::new(1)
        .ribbon(0, "", "", "")
        .tab("home", "Home", 0, false)
        .group("home/a", "A", 0)
        .u8(6)
        .u8(8).u32(1).u8(1).u32(0).u8(0).u32(ICON).str("Bold").str("Makes it bold").str("Ctrl+B").u8(1 | 2).i32(-1)
        .u8(8).u32(2).u8(0).u32(0).u8(0).u32(ICON).str("Off").str("").str("").u8(0).i32(-1)
        .u8(8).u32(3).u8(0).u32(0).u8(0).u32(ICON).str("Gone").str("").str("").u8(1 | 4).i32(-1);
    let q = Page::new(&tape, "w10", 1 << 16);
    let bold = q.find("Bold");
    assert_eq!((bold.get("description").text(), bold.get("shortcut").text(), bold.get("checked").text()), ("Makes it bold", "Ctrl+B", "true"));
    assert!(q.find("Off").yes("disabled") && !bold.yes("disabled") && !q.has("Gone"));
    drop(q);
    p.click("View");
    assert!(p.has("Ruler"));
}

#[test]
fn every_change_is_read() {
    let tape = Tape::new(2)
        .u8(32).u32(1).u8(0).u8(33).u32(PLACE).u8(1).u8(34).u32(2).i32(0x0001_0203).u8(34).u32(2).i32(-1)
        .u8(35).str("table").u8(1).u8(36).str("home/text").u8(0).u8(37).u32(FIELD).u8(0)
        .u8(38).u32(3).str("Negrito").str("").u8(38).u32(3).str("a").str("b")
        .u8(39).u32(FIELD).all(&[1, 2, 3, 4, 5]).u8(40).str("view").u8(41).u8(1).u8(42).u8(1).u8(43).str("top=a")
        .u8(44).str("table").i32(0x0070_2050).u8(44).str("table").i32(-1);
    let want = [
        Change::Enabled(1, false), Change::On(PLACE, true), Change::Swatch(2, Some(0x0001_0203)), Change::Swatch(2, None),
        Change::ShowTab("table", true), Change::ShowGroup("home/text", false), Change::ShowTool(FIELD, false),
        Change::Label(3, "Negrito", None), Change::Label(3, "a", Some("b")),
        Change::Slot(FIELD, SlotWidth { base: 1, step: 2, least: 3, most: 4, small: 5 }), Change::Tab("view"), Change::Form(Form::Toolbars),
        Change::Lock(true), Change::Places("top=a"),
        Change::TabColor("table", Some(0x0070_2050)), Change::TabColor("table", None),
    ];
    assert_eq!(tape::changes(&tape.0).unwrap(), want);
    // the one written out in the contract
    assert_eq!(tape::changes(&[1, 0, 2, 0x21, 5, 0, 0, 0, 1]).unwrap(), [Change::On(5, true)]);
    assert_eq!(tape::changes(&Tape::new(2).0).unwrap(), []);
}

#[test]
fn every_change_is_done() {
    let mut p = Page::new(&letter(0, ""), "w10", 1 << 16);
    let line = |p: &Page, n: u32| p.lines().into_iter().find(|l| l.n() == Some(n));
    let field = line(&p, FIELD).unwrap().rect("rect");
    p.state(&Tape::new(2).u8(32).u32(COPY).u8(0).u8(33).u32(BOLD).u8(1).u8(38).u32(PASTE).str("Colar").str("Cola tudo")).unwrap();
    assert!(p.find("Copy").yes("disabled"));
    assert_eq!(p.find("Bold").get("checked").text(), "true");
    assert_eq!(p.find("Colar").get("description").text(), "Cola tudo");
    p.state(&Tape::new(2).u8(39).u32(FIELD).all(&[200, 0, 0, 0, 100])).unwrap();
    let wide = line(&p, FIELD).unwrap().rect("rect");
    assert_eq!((field[2] - field[0], wide[2] - wide[0]), (120, 200));
    p.state(&Tape::new(2).u8(37).u32(FIELD).u8(0).u8(36).str("home/looks").u8(0)).unwrap();
    assert!(line(&p, FIELD).is_none() && line(&p, LOOKS).is_none() && p.frame.get("slots").list().is_empty());
    p.state(&Tape::new(2).u8(35).str("table").u8(1).u8(40).str("table")).unwrap();
    assert!(p.has("Rows") && !p.has("Bold"));
    p.state(&Tape::new(2).u8(41).u8(1).u8(43).str("top=home%2Ftext,view%2Fshow").u8(42).u8(1)).unwrap();
    assert!(p.has("Bold") && p.has("Ruler") && !p.has("Rows"));
    // it is what the app asked for, so it is no news
    assert_eq!(p.told(), Vec::<String>::new());
    // what this ribbon does not have changes nothing
    p.state(&Tape::new(2).u8(32).u32(99).u8(0).u8(35).str("no").u8(1).u8(36).str("no").u8(1).u8(37).u32(98).u8(0).u8(40).str("no").u8(38).u32(97).str("a").str("")).unwrap();
    assert_eq!(p.told(), ["tab table"], "but it hears that the tab is another");
}

#[test]
fn a_colour_is_seen_and_goes() {
    let mut p = Page::new(&letter(0, ""), "w10", 1 << 16);
    let bar = |p: &Page| {
        let r = p.find("Bold").rect("rect");
        (r[1]..r[3]).flat_map(|y| (r[0]..r[2]).map(move |x| (x, y))).filter(|(x, y)| p.seen(*x, *y, 0) == [0xFF, 0, 0x80]).count()
    };
    assert_eq!(bar(&p), 0);
    p.state(&Tape::new(2).u8(34).u32(BOLD).i32(0x00FF_0080)).unwrap();
    assert!(bar(&p) > 10);
    p.state(&Tape::new(2).u8(34).u32(BOLD).i32(-1)).unwrap();
    assert_eq!(bar(&p), 0);
}

#[test]
fn a_menu_is_as_its_tape_says() {
    let menu = tape::menu(&entries().0).unwrap();
    let of = |e: &uui_overlays::MenuEntry| (e.command, e.label.clone(), e.enabled, e.checked);
    assert_eq!(menu.iter().map(of).collect::<Vec<_>>(), [
        (FIRST, "One".into(), true, None), (0, String::new(), menu[1].enabled, None), (FIRST + 1, "Off".into(), false, None), (FIRST + 2, "More of it".into(), true, None),
    ]);
    assert!(menu[1].separator);
    let beside = tape::menu(&Tape::new(3).entry(FIRST, 1 | 16, "Colours").0).unwrap();
    assert!(beside[0].beside && beside[0].live.as_ref().is_some_and(|l| (l.0)().is_none()) && !menu[3].beside);
    assert_eq!(menu[3].submenu.iter().map(of).collect::<Vec<_>>(), [(FIRST + 3, "Inside".into(), true, Some(true))]);
    let one = tape::menu(&Tape::new(3).u8(64).u32(FIRST).u8(1 | 2).u32(ICON + 7).i32(0x00AA_BBCC).str("Red").str("Ctrl+R").0).unwrap();
    assert_eq!((one[0].glyph, one[0].swatch, one[0].shortcut.as_deref(), one[0].checked), (char::from_u32(ICON + 7), Some(0x00AA_BBCC), Some("Ctrl+R"), Some(false)));
}

/// Where each op of a tape begins, for these three.
fn cut(tape: &Tape, read: impl Fn(&[u8]) -> Result<(), String>) {
    let mut whole = 0;
    for len in 0..tape.0.len() {
        whole += usize::from(read(&tape.0[..len]).is_ok());
    }
    // a tape that ends between two ops is a shorter one, and there are few of those
    assert!(whole < tape.0.len() / 8, "{whole} of {} pass", tape.0.len());
    assert!(read(&tape.0).is_ok());
    // and what is left over is refused
    for more in [0, 200] {
        let mut long = tape.0.clone();
        long.push(more);
        assert!(read(&long).unwrap_err().contains("no op"));
    }
}

#[test]
fn a_tape_that_ends_early_or_late_is_refused() {
    cut(&all(), |t| tape::description(t, |_| std::rc::Rc::new(|| None)).map(|_| ()));
    cut(&entries(), |t| tape::menu(t).map(|_| ()));
    let changes = Tape::new(2).u8(32).u32(1).u8(0).u8(38).u32(3).str("Bold").str("tip").u8(39).u32(FIELD).all(&[1, 2, 3, 4, 5]).u8(43).str("top=a");
    cut(&changes, |t| tape::changes(t).map(|_| ()));
}

#[test]
fn what_is_not_right_is_refused_with_a_message() {
    let one = || Tape::new(1).ribbon(0, "", "", "").tab("a", "A", 0, false).group("a/b", "B", 0);
    let bad = [
        (Tape(vec![2, 0, 1]), "version 2"),
        (Tape::new(2), "kind 2"),
        (Tape::new(1), "begins with op 1"),
        (Tape::new(1).ribbon(0, "", "", ""), "no tab"),
        (Tape::new(1).ribbon(2, "", "", ""), "no form 2"),
        (Tape::new(1).u8(1).str("").u8(0).u8(0).str("").str("").str("").u8(0).u8(1), "set of sides"),
        (Tape::new(1).u8(1).str("").u8(0).u8(0).str("").str("").str("").u8(17).u8(1), "set of sides"),
        (one().ribbon(0, "", "", ""), "no op 1"),
        (one().tab("a", "Again", 0, false), "tab a is there twice"),
        (one().group("a/b", "Again", 0), "group a/b is there twice"),
        (Tape::new(1).ribbon(0, "", "", "").group("a/b", "B", 0), "no tab that has groups"),
        (Tape::new(1).ribbon(0, "", "", "").tab("a", "A", FILE, false).group("a/b", "B", 0), "no tab that has groups"),
        (Tape::new(1).ribbon(0, "", "", "").tab("a", "A", 7, false), "0x7 is not the number of a place"),
        (Tape::new(1).ribbon(0, "", "", "").tab("a", "A", 0, false).u8(6), "in no group"),
        (one().tool(1, 0, 0, 0, "Loose"), "in no cell"),
        (one().u8(10), "in no cell"),
        (one().u8(7), "in no cell of rows"),
        (one().u8(5), "nothing in it"),
        (one().u8(5).u8(6), "nothing in it"),
        (one().u8(6).tool(0, 0, 0, 0, "None"), "no number"),
        (one().u8(6).tool(0xFFF0_0000, 0, 0, 0, "Ours"), "0xfff00000 is not the number"),
        (one().u8(6).tool(1, 5, 0, 0, "Kind"), "no kind of tool 5"),
        (one().u8(6).tool(1, 0, 0, 3, "Size"), "no size of tool 3"),
        (one().u8(6).tool(1, 4, 0, 0, "Split"), "no place"),
        (one().u8(6).u8(8).u32(1).u8(0).u32(0).u8(0).u32(65), "0x41 is not the number of an icon"),
        (one().u8(6).slot(3, "Slot", false, [0; 5]), "0x3 is not the number of a place"),
        (one().u8(6).u8(8).u32(1).u8(0).u32(0).u8(0).u32(0).u32(1).u8(0xFF), "not UTF-8"),
        (one().u8(6).u8(8).u32(1).u8(0).u32(0).u8(0).u32(0).u32(u32::MAX), "ends in the middle of op 8"),
        (one().u8(77), "no op 77"),
    ];
    for (tape, message) in bad {
        let why = why(&tape.0);
        assert!(why.contains(message), "{why:?} does not say {message:?}");
    }
    // a menu that is no menu
    let mut deep = Tape::new(3);
    for i in 0..5000 {
        deep = deep.entry(FIRST + i, 1 | 8, "Deeper");
    }
    for (tape, message) in [
        (deep, "one inside the other"), (Tape::new(3).entry(1, 1, "Command"), "not the number of an entry"), (Tape::new(3).entry(FIRST, 9, "Open"), "no end"), (Tape::new(3).u8(66), "no op 66"),
    ] {
        let why = tape::menu(&tape.0).unwrap_err();
        assert!(why.contains(message), "{why:?} does not say {message:?}");
    }
}

#[test]
fn a_refused_change_does_nothing() {
    let mut p = Page::new(&letter(0, ""), "w10", 1 << 16);
    let before = p.lines();
    let bold = Tape::new(2).u8(33).u32(BOLD).u8(1);
    for tape in [bold.clone().u8(99), bold.clone().u8(33).u32(BOLD), bold.clone().u8(32).u32(0).u8(1), Tape(vec![9, 0, 2]), Tape::new(1)] {
        assert!(!p.state(&tape).unwrap_err().is_empty());
        assert_eq!(p.lines(), before);
    }
    p.state(&bold).unwrap();
    assert_ne!(p.lines(), before);
}

#[test]
fn a_number_that_is_no_ribbon_does_nothing() {
    let nobody = 77;
    give(&Tape::new(2).0);
    assert_eq!((uui_state(nobody), uui_tick(nobody, 5, 1), uui_wake(nobody), uui_layers(nobody), uui_key(nobody, 0, 0)), (0, 0, -1, 0, 0));
    assert_eq!((uui_frame(nobody), uui_events(nobody), uui_access(nobody), uui_tokens(nobody), uui_token(nobody)), (0, 0, 0, 0, 0));
    uui_paint(nobody, 0, 1);
    uui_pointer(nobody, 1, 0, 0, 1, 0);
    uui_moves(nobody, 1, 1);
    assert_eq!((uui_request(1.0), uui_next()), (0, -1));
    uui_free(nobody);
    // nor one of a surface
    let p = Page::new(&letter(0, ""), "w10", 1 << 16);
    uui_paint(p.id, 99, 1);
    assert_eq!(uui_do(p.id, 9999, 1, 0), 0);
}

#[test]
fn a_tab_has_a_colour_and_a_group_says_how_much_it_is_kept() {
    let tools = |t: Tape, from: u32| (0..6).fold(t.u8(6), |t, i| t.tool(from + i, 0, 0, 1, &format!("Command {}", from + i)));
    let made = |keep: [u8; 2]| {
        let t = Tape::new(1).ribbon(0, "", "", "").tab("home", "Home", 0, false).u8(12).i32(0x0070_2050);
        tools(tools(t.group("home/a", "First", 0).u8(13).u8(keep[0]), 1).group("home/b", "Second", 0).u8(13).u8(keep[1]), 11)
    };
    for (keep, open) in [([5, 5], 1), ([1, 9], 11), ([9, 1], 1)] {
        let mut p = Page::new(&made(keep), "w10", 1 << 16);
        // down to where one of them closes
        let numbers = |p: &Page| p.lines().iter().filter_map(Json::n).collect::<Vec<u32>>();
        let width = (100..900).rev().step_by(10).find(|w| { p.resize(*w); numbers(&p).len() < 12 }).unwrap();
        let there = numbers(&p);
        assert!(there.contains(&open), "{keep:?}, {width}: {there:?}");
        assert!(!there.contains(&(12 - open)), "{keep:?}, {width}: {there:?}");
    }
    for (bad, why_) in [(Tape::new(1).ribbon(0, "", "", "").u8(12).i32(1), "op 12"), (Tape::new(1).ribbon(0, "", "", "").tab("a", "A", 0, false).u8(13).u8(1), "op 13")] {
        assert!(why(&bad.0).contains(why_), "{}", why(&bad.0));
    }
}
