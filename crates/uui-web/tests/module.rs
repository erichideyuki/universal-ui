// SPDX-License-Identifier: MPL-2.0

//! What a page does with the module: commands, menus, what it is told, and where each thing is.

mod common;

use common::*;
use uui_web::exports::*;

const FORMS: [&str; 5] = ["material", "w10", "w9x", "macos", "winui"];
const ESCAPE: u32 = 2;
const TAB: u32 = 3;
const DOWN: u32 = 7;
const ENTER: u32 = 0;

fn page(form: u8, look: &str) -> Page {
    Page::new(&letter(form, ""), look, 1 << 16)
}

#[test]
fn the_module_says_what_it_is() {
    assert_eq!(uui_abi(), 1);
    let names = names();
    assert_eq!((names.len(), names.contains(&"material".to_owned())), (15, true), "{names:?}");
    let mut p = page(0, "w10");
    let text = said(uui_tokens(p.id));
    assert!(text.lines().count() > 100 && text.lines().all(|l| l.contains(": ")), "{text}");
    // a token changes, and goes back
    assert!(p.token("uui.color.window: #123456") && !p.token("uui.color.window: large") && !p.token("no.such: 5"));
    assert!(said(uui_tokens(p.id)).contains("uui.color.window: #123456"));
    // and stays with another theme
    uui_look(p.id, 1 << 16, theme("w9x"), 0, -1);
    p.show();
    assert!(said(uui_tokens(p.id)).contains("uui.color.window: #123456"));
    p.same("another look");
    assert!(p.token("uui.color.window: "));
    assert!(!said(uui_tokens(p.id)).contains("#123456"));
}

#[test]
fn the_app_gives_its_family_to_a_theme_with_no_font_of_its_own() {
    let mut p = page(0, "material");
    let faces = |id| Json::read(&said(uui_font(id))).get("faces").list().iter().map(|f| f.text().to_owned()).collect::<Vec<_>>();
    let own = faces(p.id);
    assert_eq!(own[0], "Roboto");
    p.family("Inter, \"Open Sans\"");
    p.show();
    assert_eq!(faces(p.id), [vec!["Inter".to_owned(), "Open Sans".to_owned()], own.clone()].concat());
    p.same("another family");
    // the look of a system has the font of that system, and the family waits for a theme that takes it
    uui_look(p.id, 1 << 16, theme("winui"), 0, -1);
    p.show();
    assert!(faces(p.id)[0].starts_with("Segoe UI"), "{:?}", faces(p.id));
    uui_look(p.id, 1 << 16, theme("material-dense"), 1, -1);
    p.show();
    assert_eq!(faces(p.id)[0], "Inter");
    p.family("");
    assert_eq!(faces(p.id), own);
    let font = Json::read(&said(uui_font(p.id)));
    assert!(["size", "line", "weight"].iter().all(|k| font.get(k).number() > 0));
}

#[test]
fn a_command_is_told_after_it_turned_over() {
    for look in FORMS {
        for form in [0, 1] {
            let mut p = page(form, look);
            p.click("Bold");
            assert_eq!(p.told(), ["run 1"], "{look}");
            assert_eq!(p.find("Bold").get("checked").text(), "true");
            // the document did not take it: the app says so, and hears nothing of it
            p.state(&Tape::new(2).u8(33).u32(BOLD).u8(0)).unwrap();
            assert_eq!((p.find("Bold").get("checked").text(), p.told().len()), ("false", 0));
            p.click("Copy");
            p.click("Paste");
            p.click("Bold");
            assert_eq!(p.told(), ["run 2", "run 4", "run 1"]);
            p.same(look);
        }
        let mut p = page(0, look);
        // the button at the corner of a group
        let corner = p.lines().into_iter().find(|l| l.n() == Some(DIALOG)).unwrap().rect("rect");
        p.press(((corner[0] + corner[2]) / 2, (corner[1] + corner[3]) / 2));
        assert_eq!(p.told(), ["run 7"], "{look}");
    }
}

#[test]
fn a_menu_of_ours_opens_and_its_entry_is_picked() {
    for look in FORMS {
        for form in [0, 1] {
            let what = format!("{look}, form {form}");
            let mut p = page(form, look);
            for place in [FILE, FONTS, BORDERS_MENU] {
                p.answers(place, &entries());
                assert_eq!((p.open(), p.asked.take()), (0, vec![]), "{what}");
                match place {
                    FILE => p.click("File"),
                    FONTS => p.click("Fonts"),
                    _ => p.click_menu(BORDERS_MENU),
                }
                assert!(p.asked.take().iter().all(|a| *a == place), "{what}");
                assert_eq!((p.open(), p.kinds()), (1, vec!["strip", "menu"]), "{what}");
                assert!(p.find("Off").yes("disabled"), "{what}: it says itself how it is");
                assert_eq!(p.find("One").n(), Some(FIRST));
                p.same(&what);
                p.click("One");
                assert_eq!((p.open(), p.told()), (0, vec!["pick 0".to_owned()]), "{what}");
            }
            // one inside another
            p.click("Fonts");
            p.click("More of it");
            assert_eq!(p.kinds(), ["strip", "menu", "menu"], "{what}");
            assert_eq!(p.find("Inside").get("checked").text(), "true", "{what}");
            p.click("Inside");
            assert_eq!((p.open(), p.told()), (0, vec!["pick 3".to_owned()]), "{what}");
        }
    }
}

#[test]
fn a_menu_of_the_app_is_asked_for_where_its_tool_is() {
    for look in FORMS {
        for form in [0, 1] {
            let mut p = page(form, look);
            for (place, name) in [(FILE, "File"), (FONTS, "Fonts"), (BORDERS_MENU, "Borders")] {
                let what = format!("{look}, form {form}, {name}");
                let tool = if place == BORDERS_MENU { p.lines().into_iter().find(|l| l.n() == Some(place)).unwrap() } else { p.find(name) };
                if place == BORDERS_MENU { p.click_menu(place) } else { p.click(name) }
                assert_eq!((p.open(), p.kinds()), (0, vec!["strip"]), "{what}");
                let r = p.events[0].rect("rect");
                let own = tool.rect("rect");
                assert!(r[0] <= own[0] && r[2] >= own[2] - 1 && r[3] >= own[3] - 2, "{what}: {r:?} is not of {own:?}");
                assert_eq!(p.told(), [format!("open {} strip by key false", place - PLACE)], "{what}");
                let expanded = |p: &Page| p.lines().iter().any(|l| l.yes("expanded"));
                assert!(expanded(&p), "{what}: it looks open");
                p.host_closed();
                assert!(!expanded(&p), "{what}");
                p.same(&what);
            }
        }
    }
}

#[test]
fn the_same_command_has_a_menu_of_its_own_in_each_place() {
    let mut p = page(1, "w10");
    p.state(&Tape::new(2).u8(35).str("table").u8(1)).unwrap();
    let places: Vec<u32> = p.lines().iter().filter_map(Json::n).filter(|n| [BORDERS_MENU, BORDERS_IN_TABLE].contains(n)).collect();
    assert_eq!(places, [BORDERS_MENU, BORDERS_IN_TABLE]);
    for place in places {
        p.click_menu(place);
        assert_eq!(p.told(), [format!("open {} strip by key false", place - PLACE)]);
        p.host_closed();
    }
    // and in the ribbon
    p.state(&Tape::new(2).u8(41).u8(0).u8(40).str("table")).unwrap();
    p.click_menu(BORDERS_IN_TABLE);
    assert_eq!(p.told(), ["open 3 strip by key false"]);
    p.host_closed();
}

#[test]
fn the_keyboard_and_assistive_technology_open_menus_too() {
    let mut p = page(0, "w10");
    let at = |p: &Page, name: &str| p.lines().iter().position(|l| l.get("name").text() == name && *l.get("item") != Json::Null).unwrap();
    let line = at(&p, "Fonts");
    assert!(p.act(line, 5));
    assert_eq!(p.told(), ["open 1 strip by key true"]);
    p.host_closed();
    p.answers(FONTS, &entries());
    let line = at(&p, "Fonts");
    assert!(p.act(line, 5));
    assert_eq!((p.open(), p.told().len()), (1, 0));
    p.key(DOWN, 0);
    p.key(ESCAPE, 0);
    assert_eq!(p.open(), 0);
    // with Tab it goes from one part of the ribbon to the next, and out
    let mut stops = 0;
    while p.key(TAB, 0) != 0 {
        stops += 1;
        assert!(stops < 20 && p.lines().iter().any(|l| l.yes("focused")));
    }
    assert!(!p.lines().iter().any(|l| l.yes("focused")), "nothing has the focus once it went out");
    // a menu that is asked for with a key
    p.menus.borrow_mut().clear();
    let line = at(&p, "Fonts");
    p.act(line, 0);
    p.key(ENTER, 0);
    assert_eq!(p.told(), ["open 1 strip by key true"]);
}

/// A tape that is no menu is as no answer.
#[test]
fn what_is_no_menu_is_left_to_the_app() {
    let mut p = page(0, "w10");
    p.answers(FONTS, &Tape::new(3).u8(5));
    p.click("Fonts");
    assert_eq!((p.told(), p.open()), (vec!["open 1 strip by key false".to_owned()], 0));
    p.host_closed();
    // an empty one opens nothing, and is no news
    p.answers(FONTS, &Tape::new(3));
    p.click("Fonts");
    assert_eq!((p.told().len(), p.open()), (0, 0));
}

#[test]
fn what_the_user_changes_is_told_once() {
    for look in FORMS {
        let mut p = page(0, look);
        p.click("View");
        assert_eq!(p.told(), ["tab view"], "{look}");
        p.click("Home");
        assert_eq!(p.told(), ["tab home"], "{look}");
        // Ctrl+F1, from anywhere
        assert_eq!(p.key(101, 2), 1);
        assert_eq!((p.told(), p.frame.get("top").number() > 0), (vec!["form 1".to_owned()], true), "{look}");
        assert_eq!(p.key(101, 0), 0, "without Ctrl it is for the page");
        assert_eq!(p.key(101, 2), 1);
        assert_eq!(p.told(), ["form 0"], "{look}");
    }
}

#[test]
fn the_tab_that_takes_the_place_of_one_that_went_is_told() {
    let mut p = page(0, "w10");
    p.state(&Tape::new(2).u8(35).str("table").u8(1).u8(40).str("table")).unwrap();
    assert_eq!(p.told().len(), 0);
    p.state(&Tape::new(2).u8(35).str("table").u8(0)).unwrap();
    assert_eq!(p.told(), ["tab home"]);
    // unless it is the one that the app asks for
    p.state(&Tape::new(2).u8(35).str("table").u8(1).u8(40).str("table")).unwrap();
    p.state(&Tape::new(2).u8(35).str("table").u8(0).u8(40).str("view")).unwrap();
    assert_eq!(p.told().len(), 0);
    assert!(p.has("Ruler"));
    // and at first
    let hidden = Tape::new(1).ribbon(0, "b", "", "").tab("a", "A", 0, false).group("a/a", "A", 0).u8(6).tool(1, 0, 0, 1, "In a").tab("b", "B", 0, true).group("b/b", "B", 0).u8(6).tool(2, 0, 0, 1, "In b");
    let mut q = Page::new(&hidden, "w10", 1 << 16);
    q.wait(16);
    assert_eq!(q.told(), ["tab a"]);
}

#[test]
fn a_toolbar_that_is_dragged_is_a_surface_and_its_place_is_told_at_the_end() {
    for look in FORMS {
        let mut p = page(1, look);
        assert_eq!(p.keys(), ["strip"], "{look}");
        let name = p.lines().iter().map(|l| l.get("name").text().to_owned()).find(|n| n.starts_with("Move") && n.contains("Text")).unwrap();
        let r = p.find(&name).rect("rect");
        let from = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
        p.pointer(0, from);
        p.pointer(1, from);
        for i in 1..=10 {
            p.pointer(0, (from.0 + i * 20, from.1 + i * 25));
            p.same(&format!("{look}, step {i}"));
        }
        assert_eq!(p.keys(), ["strip", "bar:home/text"], "{look}");
        let bar = p.surface("bar:home/text").rect("rect");
        let slots = p.frame.get("slots").list();
        let field = slots.iter().find(|s| s.n() == Some(FIELD)).unwrap();
        assert_eq!((field.get("surface").text(), field.yes("small")), ("bar:home/text", true), "{look}");
        let at = field.rect("rect");
        assert!(at[0] >= bar[0] && at[1] >= bar[1] && at[2] <= bar[2] && at[3] <= bar[3], "{look}");
        assert_eq!(p.told().len(), 0, "{look}: nothing is told on the way");
        p.pointer(2, (from.0 + 200, from.1 + 250));
        let told = p.told();
        assert!(told.len() == 1 && told[0].starts_with("places top=home%2Flooks") && told[0].contains("loose=home%2Ftext@"), "{look}: {told:?}");
        // its lines are on it, and those of the others are not
        for l in p.lines() {
            let on = l.get("surface").text();
            let of = l.get("name").text();
            if l.get("group").text() == "home/text" || ["Bold", "Font", "Borders"].contains(&of) {
                assert_eq!(on, "bar:home/text", "{look}: {of}");
            } else {
                assert!(on == "strip" || !["Styles", "Home", "Looks"].contains(&of), "{look}: {of}");
            }
        }
        // what it opens is asked for from there
        p.click("Fonts");
        assert_eq!(p.told(), ["open 1 bar:home/text by key false"], "{look}");
        p.host_closed();
        p.same(look);
        // and the same text puts it there again
        let text = told[0].strip_prefix("places ").unwrap();
        let q = Page::new(&letter(1, text), look, 1 << 16);
        assert_eq!(q.keys(), ["strip", "bar:home/text"], "{look}");
        assert_eq!(q.surface("bar:home/text").rect("rect"), p.surface("bar:home/text").rect("rect"), "{look}");
    }
}

#[test]
fn every_line_says_where_it_is_and_what_it_is_of() {
    let mut p = page(0, "w10");
    let of = |p: &Page, name: &str| {
        let l = p.find(name);
        (l.get("surface").text().to_owned(), l.get("tab").text().to_owned(), l.get("group").text().to_owned(), l.n())
    };
    let strip = |tab: &str, group: &str, n| ("strip".to_owned(), tab.to_owned(), group.to_owned(), n);
    assert_eq!(of(&p, "File"), strip("file", "", None));
    assert_eq!(of(&p, "Home"), strip("home", "", None));
    assert_eq!(of(&p, "Text"), strip("", "home/text", None));
    assert_eq!(of(&p, "Bold"), strip("", "", Some(BOLD)));
    assert_eq!(of(&p, "Fonts"), strip("", "", Some(FONTS)));
    assert_eq!(of(&p, "Font"), strip("", "", Some(FIELD)));
    assert_eq!(of(&p, "Styles"), strip("", "", Some(LOOKS)));
    p.answers(FONTS, &entries());
    p.click("Fonts");
    let key = p.keys()[1].clone();
    assert!(key.starts_with("layer:"), "{key}");
    assert_eq!(of(&p, "One"), (key.clone(), String::new(), String::new(), Some(FIRST)));
    assert!(p.lines().iter().all(|l| p.keys().contains(&l.get("surface").text().to_owned())));
    // it is another one the next time
    p.key(ESCAPE, 0);
    p.click("Fonts");
    assert_ne!(p.keys()[1], key);
}

#[test]
fn slots_are_told_with_the_room_they_have() {
    for scale in [1 << 16, 5 << 14, 2 << 16] {
        let mut p = Page::new(&letter(0, ""), "w10", scale);
        for s in p.frame.get("slots").list() {
            let line = p.lines().into_iter().find(|l| l.n() == s.n()).unwrap();
            assert_eq!((line.rect("rect"), line.get("surface").text(), s.yes("small")), (s.rect("rect"), "strip", false));
        }
        let looks = |p: &Page| p.frame.get("slots").list().iter().find(|s| s.n() == Some(LOOKS)).unwrap().get("count").number();
        let before = looks(&p);
        assert!((2..=5).contains(&before));
        // as many as there are for a narrower one
        let mut least = before;
        for width in (300..=880).rev().step_by(20) {
            uui_size(p.id, width, 500);
            p.show();
            // where the group became a button it is nowhere
            if !p.frame.get("slots").list().iter().any(|s| s.n() == Some(LOOKS)) {
                break;
            }
            assert!(looks(&p) <= least, "{} and {least}", looks(&p));
            least = looks(&p);
        }
        assert_eq!(least, 2);
        p.same("narrow");
        // in a toolbar there is one size
        p.state(&Tape::new(2).u8(41).u8(1)).unwrap();
        assert!(p.frame.get("slots").list().iter().all(|s| s.yes("small")));
    }
}

/// A group that became a button opens as a panel, with a menu over it.
#[test]
fn panels_and_menus_close_by_themselves() {
    let narrow = |p: &mut Page| {
        uui_size(p.id, 230, 500);
        p.show();
    };
    let mut p = page(0, "w10");
    p.answers(FONTS, &entries());
    narrow(&mut p);
    let open = |p: &mut Page| {
        p.click("Text");
        assert_eq!((p.open(), p.kinds()), (2, vec!["strip", "panel"]));
        let slot = p.frame.get("slots").list().iter().find(|s| s.n() == Some(FIELD)).unwrap().get("surface").text().to_owned();
        assert_eq!(slot, p.keys()[1]);
        p.click("Fonts");
        assert_eq!((p.open(), p.kinds()), (3, vec!["strip", "panel", "menu"]));
    };
    open(&mut p);
    p.dismiss(1);
    assert_eq!((p.open(), p.kinds()), (2, vec!["strip", "panel"]), "the menu alone");
    p.click("Fonts");
    p.click("One");
    assert_eq!(p.told(), ["pick 0"]);
    p.dismiss(3);
    assert_eq!((p.open(), p.kinds()), (0, vec!["strip"]));
    open(&mut p);
    p.dismiss(2);
    assert_eq!((p.open(), p.kinds()), (0, vec!["strip"]), "the panel with what was opened from it");
    assert!(!p.lines().iter().any(|l| l.yes("expanded")), "and the button hears of it");
    p.dismiss(3);
    // a press outside of all is the page's, which says so
    open(&mut p);
    uui_blur(p.id);
    p.show();
    assert_eq!((p.open(), p.told().len()), (0, 0));
    p.same("closed");
}

#[test]
fn a_tip_is_a_surface_that_goes() {
    for look in FORMS {
        let mut p = Page::moving(&letter(0, ""), look);
        let r = p.find("Bold").rect("rect");
        p.pointer(0, ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2));
        p.wait(3000);
        assert_eq!(p.keys(), ["strip", "tip"], "{look}");
        let tip = p.surface("tip");
        assert_eq!((tip.get("kind").text(), tip.yes("light"), tip.yes("leaving")), ("tip", false, false));
        assert_eq!(p.open(), 0, "{look}: it is nothing open");
        p.same(look);
        p.pointer(3, (0, 0));
        p.wait(1000);
        assert_eq!(p.keys(), ["strip"], "{look}");
        assert_eq!(uui_tick(p.id, p.time, 1), 0, "{look}: and then nothing is to be painted");
    }
}

/// Of what only fades or slides no pixel is painted: the page moves the canvas.
#[test]
fn what_fades_is_not_painted_again() {
    let mut fades = 0;
    for look in names() {
        let mut p = Page::moving(&letter(0, ""), &look);
        p.answers(FONTS, &entries());
        p.click("Fonts");
        p.wait(1000);
        assert_eq!((p.open(), p.surfaces()[1].get("opacity").number()), (1, 255), "{look}");
        let key = p.keys()[1].clone();
        p.pointer(3, (0, 0));
        p.key(ESCAPE, 0);
        // on its way out it takes nothing, and has the key and the kind that it had
        let mut opacity = 256;
        for _ in 0..60 {
            assert_eq!(p.open(), 0, "{look}");
            let Some(menu) = p.surfaces().iter().find(|s| s.get("key").text() == key).cloned() else { break };
            assert!(menu.yes("leaving") && menu.get("kind").text() == "menu", "{look}: {menu:?}");
            let now = menu.get("opacity").number();
            assert!(now <= opacity, "{look}");
            // some get smaller too, which is another drawing
            fades += usize::from(now < opacity && p.painted == 0);
            opacity = now;
            p.wait(16);
        }
        assert_eq!(p.keys(), ["strip"], "{look}");
        p.same(&look);
    }
    assert!(fades > 10, "{fades}");
}

#[test]
fn the_ribbons_of_a_page_share_its_time() {
    let mut pages: Vec<Page> = (0..3).map(|_| page(0, "w10")).collect();
    for p in &pages {
        uui_moves(p.id, 1, 1);
    }
    assert_eq!((uui_request(2000.0), uui_request(2000.0)), (1, 0), "once for each picture");
    let mut seen = Vec::new();
    for turn in 1..=3 {
        let now = 2000.0 + f64::from(turn) * 16.0;
        if uui_picture(now) != 0 {
            loop {
                let id = uui_next();
                if id < 0 {
                    break;
                }
                seen.push(id as usize);
                uui_moves(id as usize, 0, 1);
            }
            uui_end(now + 2.0);
        }
        uui_request(now + 3.0);
    }
    seen.sort();
    assert_eq!(seen, pages.iter().map(|p| p.id).collect::<Vec<_>>());
    // one that is gone is not asked for, and its number serves again
    let gone = pages.remove(1).id;
    assert_eq!(page(0, "w10").id, gone);
}

fn off(op: u8, n: u32) -> Tape {
    Tape::new(2).u8(op).u32(n).u8(0)
}

/// The menus of the menu bar are made of what is in sight, also when one of them was open as that changed.
#[test]
fn a_menu_that_closes_as_things_are_hidden_leaves_no_old_one_behind() {
    let two = Tape::new(1)
        .ribbon(1, "a", "", "")
        .tab("a", "Aa", 0, false).group("a/a", "A", 0).u8(6).tool(1, 0, 0, 0, "One").tool(2, 0, 0, 0, "Two")
        .tab("b", "Bb", 0, false).group("b/g", "G", 0).u8(6).tool(5, 0, 0, 0, "Five").group("b/h", "H", 0).u8(6).tool(6, 0, 0, 0, "Six");
    let titles = |p: &mut Page, name: &str| {
        p.click(name);
        assert_eq!(p.kinds(), ["strip", "menu"]);
        let menu = p.keys()[1].clone();
        let all: Vec<String> = p.lines().iter().filter(|l| l.get("surface").text() == menu && l.n().is_some()).map(|l| l.get("name").text().to_owned()).collect();
        p.key(ESCAPE, 0);
        assert_eq!(p.open(), 0);
        all
    };
    for open in [false, true] {
        let mut p = Page::new(&two, "w10", 1 << 16);
        let change = |p: &mut Page, tape: Tape| {
            if open {
                p.click("Aa");
                assert_eq!(p.open(), 1);
            }
            p.state(&tape).unwrap();
            assert_eq!(p.open(), 0, "what was open closes");
        };
        change(&mut p, off(37, 6));
        assert_eq!(titles(&mut p, "Bb"), ["Five"], "{open}");
        change(&mut p, Tape::new(2).u8(37).u32(6).u8(1));
        assert_eq!(titles(&mut p, "Bb"), ["Five", "Six"], "{open}");
        change(&mut p, Tape::new(2).u8(36).str("b/h").u8(0));
        assert_eq!(titles(&mut p, "Bb"), ["Five"], "{open}");
        change(&mut p, off(37, 2));
        assert_eq!(titles(&mut p, "Aa"), ["One"], "{open}");
        change(&mut p, Tape::new(2).u8(37).u32(2).u8(1));
        assert_eq!(titles(&mut p, "Aa"), ["One", "Two"], "{open}");
        assert!(p.told().is_empty());
    }
}

/// When the tool with the keyboard cannot be used any more the keyboard goes to another, and is seen there; and back.
#[test]
fn the_focus_is_seen_where_it_goes_when_its_tool_is_disabled() {
    for look in names() {
        for form in [0, 1] {
            let what = format!("{look}, form {form}");
            let mut p = page(form, &look);
            let at = p.lines().iter().position(|l| l.n() == Some(COPY)).unwrap();
            assert!(p.act(at, 0), "{what}");
            let focused = |p: &Page| {
                let lines = p.lines();
                let of = lines.iter().find(|l| l.yes("focused")).unwrap_or_else(|| panic!("{what}: no focus"));
                let item = of.get("active").number();
                lines.iter().find(|l| l.get("node") == of.get("node") && *l.get("item") == Json::Number(item.into())).unwrap().get("name").text().to_owned()
            };
            assert_eq!(focused(&p), "Copy", "{what}");
            p.state(&off(32, COPY)).unwrap();
            assert_eq!(focused(&p), "Paste", "{what}");
            p.same(&format!("{what}: Copy off"));
            // another one, which only had it for a while
            p.state(&off(32, PASTE)).unwrap();
            assert_eq!(focused(&p), "Bold", "{what}");
            p.same(&format!("{what}: Paste off"));
            p.state(&Tape::new(2).u8(32).u32(PASTE).u8(1)).unwrap();
            assert_eq!(focused(&p), "Paste", "{what}");
            p.same(&format!("{what}: Paste on"));
            p.state(&Tape::new(2).u8(32).u32(COPY).u8(1)).unwrap();
            assert_eq!(focused(&p), "Copy", "{what}");
            p.same(&format!("{what}: Copy on"));
            // assistive technology does not take it to what has no keyboard
            let slot = p.lines().iter().position(|l| l.n() == Some(FIELD)).unwrap();
            assert!(!p.act(slot, 0), "{what}");
            assert_eq!(focused(&p), "Copy", "{what}");
            p.same(&format!("{what}: a slot"));
        }
    }
}

/// What is open hears that a command cannot be used, also in the lines that open a menu of the app.
#[test]
fn a_command_that_is_disabled_is_so_in_the_menus_that_are_open() {
    let mut p = page(1, "w10");
    let disabled = |p: &Page, name: &str, on_strip: bool| {
        p.lines().iter().filter(|l| l.get("name").text() == name && (l.get("surface").text() == "strip") == on_strip && l.n().is_some()).map(|l| l.yes("disabled")).collect::<Vec<bool>>()
    };
    let open = |p: &mut Page| {
        p.click("Home");
        let r = p.lines().iter().find(|l| l.get("name").text() == "Text" && l.get("role").text() == "menuitem").unwrap().rect("rect");
        p.press(((r[0] + r[2]) / 2, (r[1] + r[3]) / 2));
        assert_eq!(p.kinds(), ["strip", "menu", "menu"]);
    };
    open(&mut p);
    p.told();
    p.asked.take();
    p.state(&off(32, FONTS)).unwrap();
    assert_eq!(disabled(&p, "Fonts", false), [true]);
    let line = p.lines().iter().find(|l| l.get("name").text() == "Fonts" && l.get("surface").text() != "strip").unwrap().rect("rect");
    p.press(((line[0] + line[2]) / 2, (line[1] + line[3]) / 2));
    assert_eq!((p.told(), p.asked.take()), (vec![], vec![]), "it asks for nothing");
    p.state(&Tape::new(2).u8(32).u32(FONTS).u8(1)).unwrap();
    assert_eq!(disabled(&p, "Fonts", false), [false]);

    // a split tool, whose other half is in the menu too
    let hover = |p: &mut Page| {
        let line = p.lines().iter().find(|l| l.get("name").text() == "Borders" && l.get("surface").text() != "strip").unwrap().rect("rect");
        p.press(((line[0] + line[2]) / 2, (line[1] + line[3]) / 2));
        assert_eq!(p.kinds(), ["strip", "menu", "menu", "menu"]);
    };
    // the app opens its menu itself
    hover(&mut p);
    p.state(&off(32, BORDERS)).unwrap();
    assert_eq!((disabled(&p, "Borders", false), disabled(&p, "More", false)), (vec![true, true], vec![true]));
    p.state(&Tape::new(2).u8(32).u32(BORDERS).u8(1)).unwrap();
    assert_eq!((disabled(&p, "Borders", false), disabled(&p, "More", false)), (vec![false, false], vec![false]));
    p.dismiss(3);
    // and that is as the command is when it opens
    open(&mut p);
    p.answers(BORDERS_MENU, &entries());
    p.state(&Tape::new(2).u8(33).u32(BORDERS).u8(1)).unwrap();
    hover(&mut p);
    let inner = p.keys()[3].clone();
    let main = |p: &Page| p.lines().into_iter().find(|l| l.get("surface").text() == inner && l.n() == Some(BORDERS)).unwrap();
    assert_eq!(main(&p).get("checked").text(), "true");
    p.state(&Tape::new(2).u8(32).u32(BORDERS).u8(0).u8(33).u32(BORDERS).u8(0)).unwrap();
    assert_eq!(disabled(&p, "Borders", false), [true, true]);
    assert_eq!(main(&p).get("checked").text(), "false");
    // those of the app say themselves how they are
    assert_eq!((disabled(&p, "One", false), disabled(&p, "Off", false)), (vec![false], vec![true]));
    p.told();
    let r = main(&p).rect("rect");
    p.press(((r[0] + r[2]) / 2, (r[1] + r[3]) / 2));
    assert!(p.told().is_empty());
}

/// All toolbars hidden is told in a text of its own: an empty one says that nothing is told.
#[test]
fn a_ribbon_with_every_toolbar_hidden_comes_back_so() {
    let one = |places: &str| Page::new(&Tape::new(1).ribbon(1, "a", places, "").tab("a", "Aa", 0, false).group("a/g", "Group", 0).u8(6).tool(1, 0, 0, 0, "One"), "w10", 1 << 16);
    let mut p = one("");
    let r = p.lines().iter().find(|l| l.get("name").text().starts_with("Move")).unwrap().rect("rect");
    p.pointer(4, ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2));
    p.pointer(2, ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2));
    p.click("Hide Group");
    let told = p.told();
    assert_eq!(told, ["places none"]);
    assert!(!p.has("One"));
    let mut q = one("none");
    assert!(!q.has("One"));
    // no text gives the first arrangement, in a tape of the state too
    q.state(&Tape::new(2).u8(43).str("")).unwrap();
    assert!(q.has("One"));
    q.state(&Tape::new(2).u8(43).str("none")).unwrap();
    assert!(!q.has("One") && q.told().is_empty());
}

/// Only Ctrl+F1 is of the ribbon; with another key held too it is for the page.
#[test]
fn a_chord_that_has_more_than_ctrl_is_not_of_the_ribbon() {
    let mut p = page(0, "w10");
    for focused in [false, true] {
        if focused {
            let at = p.lines().iter().position(|l| l.n() == Some(COPY)).unwrap();
            assert!(p.act(at, 0));
        }
        for mods in [0, 1, 3, 4, 6, 8, 10, 15] {
            assert_eq!((p.key(101, mods), p.told().len()), (0, 0), "{mods}");
        }
        assert_eq!((p.key(101, 2), p.told()), (1, vec![format!("form {}", u8::from(!focused))]));
    }
}

/// A press on what the app has in a surface closes only what is over that surface. A slot that is beside a menu is owned by it.
#[test]
fn what_is_above_a_surface_closes_alone() {
    let mut p = page(1, "w10");
    p.click("Home");
    let menuitem = |p: &Page, name: &str| {
        let r = p.lines().iter().rfind(|l| l.get("name").text() == name && l.get("role").text() == "menuitem").unwrap_or_else(|| panic!("no {name}")).rect("rect");
        ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2)
    };
    p.press(menuitem(&p, "Text"));
    p.press(menuitem(&p, "Font"));
    let kinds = ["strip", "menu", "menu", "panel"];
    let on = p.frame.get("slots").list().iter().find(|s| s.n() == Some(FIELD)).unwrap().get("surface").text().to_owned();
    assert_eq!((p.kinds(), on == p.keys()[3]), (kinds.to_vec(), true));
    p.dismiss_above(3, 3);
    p.dismiss_above(1, 3);
    assert_eq!(p.kinds(), kinds, "nothing is over it");
    p.dismiss_above(1, 2);
    assert_eq!(p.kinds(), kinds, "and that is no menu");
    p.dismiss_above(3, 2);
    assert_eq!(p.kinds(), kinds[..3]);
    p.dismiss_above(3, 1);
    assert_eq!(p.kinds(), kinds[..2]);
    p.dismiss_above(3, 0);
    assert_eq!((p.kinds(), p.open()), (kinds[..1].to_vec(), 0));
    p.same("closed");
}

/// The button at the corner of a group has the tip and the shortcut that the app gives it.
#[test]
fn a_launcher_says_what_the_app_says() {
    let of = |form: u8, text: Option<(&str, &str)>| {
        let t = Tape::new(1).ribbon(form, "a", "", "").tab("a", "Aa", 0, false).group("a/g", "Group", DIALOG);
        let t = if let Some((name, shortcut)) = text { t.u8(11).str(name).str(shortcut) } else { t };
        Page::new(&t.u8(6).tool(1, 0, 0, 0, "One"), "w10", 1 << 16)
    };
    let line = |p: &Page| {
        let l = p.lines().into_iter().find(|l| l.n() == Some(DIALOG)).unwrap();
        assert_eq!(l.get("name").text(), "Group: Settings…");
        (l.get("description").text().to_owned(), l.get("shortcut").text().to_owned())
    };
    let says = |tip: &str, shortcut: &str| (tip.to_owned(), shortcut.to_owned());
    // how wide the tip is tells what it has: the letters of the tests all have a width
    let tip = |p: &mut Page| {
        let r = p.find("Group: Settings…").rect("rect");
        p.pointer(0, ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2));
        p.wait(3000);
        p.same("its tip");
        let r = p.surface("tip").rect("rect");
        r[2] - r[0]
    };
    let mut plain = of(0, None);
    assert_eq!(line(&plain), says("", ""));
    let mut keys = of(0, Some(("", "Ctrl+G")));
    assert_eq!(line(&keys), says("", "Ctrl+G"));
    let mut own = of(0, Some(("Tip", "Ctrl+D")));
    assert_eq!(line(&own), says("Tip", "Ctrl+D"));
    let widths = [tip(&mut own), tip(&mut plain), tip(&mut keys)];
    assert!(widths.is_sorted_by(|a, b| a < b), "{widths:?}");
    let mut p = of(1, Some(("Tip", "Ctrl+D")));
    p.click("Aa");
    assert_eq!(line(&p), says("", "Ctrl+D"), "in a menu it has its name and its shortcut");
    // it goes after a group with a launcher, and before what the group has
    for bad in [
        Tape::new(1).ribbon(0, "a", "", "").tab("a", "Aa", 0, false).u8(11).str("N").str(""),
        Tape::new(1).ribbon(0, "a", "", "").tab("a", "Aa", 0, false).group("a/g", "G", 0).u8(11).str("N").str(""),
        Tape::new(1).ribbon(0, "a", "", "").tab("a", "Aa", 0, false).group("a/g", "G", 7).u8(6).u8(11).str("N").str(""),
    ] {
        assert!(uui_web::tape::description(&bad.0, |_| std::rc::Rc::new(|| None)).is_err());
    }
}

#[test]
fn what_the_app_opens_beside_an_entry_is_asked_for_and_is_told_to_close() {
    const COLOURS: u32 = FIRST + 9;
    let mut p = page(0, "w10");
    p.answers(FONTS, &Tape::new(3).entry(FIRST, 1, "One").entry(COLOURS, 1 | 16, "Colours").entry(FIRST + 1, 1, "Two"));
    p.click("Fonts");
    p.told();
    let to = |p: &Page, name: &str| { let r = p.find(name).rect("rect"); ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2) };
    let at = to(&p, "Colours");
    p.pointer(0, at);
    let r = p.events[0].rect("rect");
    let menu = p.surfaces().last().unwrap().rect("rect");
    assert!(p.events[0].yes("beside") && menu[0] <= r[0] && r[2] <= menu[2] && r[2] - r[0] > 100 && r[1] <= at.1 && at.1 < r[3], "{r:?} {menu:?}");
    let opened = [format!("open {} layer:1 by key false", COLOURS - PLACE)];
    assert_eq!((p.told(), p.open()), (opened.to_vec(), 1), "the menu stays");
    p.pointer(0, (at.0 + 1, at.1));
    p.press(at);
    assert_eq!((p.told(), p.open()), (vec![], 1), "it is told once");
    // another entry
    let two = to(&p, "Two");
    p.pointer(0, two);
    assert_eq!(p.told(), [format!("shut {}", COLOURS)]);
    p.pointer(0, at);
    assert_eq!(p.told(), opened);
    // the app closed it: it may open again
    p.host_closed();
    assert_eq!((p.told(), p.open(), p.find("Colours").yes("expanded")), (vec![], 1, false));
    p.press(at);
    assert_eq!(p.told(), opened);
    // the menu goes with something else
    p.dismiss(3);
    assert_eq!((p.told(), p.open()), (vec![format!("shut {}", COLOURS)], 0));
    p.same("after it");
}

#[test]
fn the_rows_that_the_toolbars_need_in_a_window_are_not_told_as_places() {
    let mut p = page(1, "w10");
    p.told();
    let tall = p.frame.get("top").number();
    p.resize(260);
    assert!(p.frame.get("top").number() > tall, "in more rows");
    assert_eq!(p.told(), Vec::<String>::new());
}

#[test]
fn a_font_that_arrives_leaves_open_what_is_open() {
    for look in FORMS {
        let mut p = page(1, look);
        p.answers(FILE, &entries().entry(FIRST + 8, 1 | 16, "Beside"));
        p.click("File");
        p.click("More of it");
        assert_eq!((p.open(), p.kinds().len()), (1, 3), "{look}");
        p.told();
        uui_fonts(p.id);
        p.show();
        assert_eq!((p.open(), p.kinds().len(), p.told()), (1, 3, vec![]), "{look}");
        p.same(&format!("{look}, with the other font"));
        // also what the app has beside an entry
        p.click("Beside");
        assert_eq!(p.told().len(), 1, "{look}");
        uui_fonts(p.id);
        p.show();
        assert_eq!((p.open(), p.told()), (1, vec![]), "{look}");
        p.click("One");
        assert_eq!(p.open(), 0, "{look}");
    }
}

#[test]
fn from_right_to_left_all_of_it_is_turned_over() {
    for look in FORMS {
        for form in [0, 1] {
            let what = format!("{look}, form {form}");
            let mut p = page(form, look);
            p.answers(FILE, &entries().entry(FIRST + 8, 1 | 16, "Beside"));
            let turned = |r: [i32; 4]| [SIZE.0 - r[2], r[1], SIZE.0 - r[0], r[3]];
            let names = ["File", "View", "Bold", "Copy", "Paste"];
            let before = names.map(|n| turned(p.find(n).rect("rect")));
            let slots: Vec<_> = p.frame.get("slots").list().iter().map(|s| turned(s.rect("rect"))).collect();
            uui_look(p.id, 1 << 16, theme(look), 2, -1);
            p.show();
            p.same(&what);
            assert_eq!(names.map(|n| p.find(n).rect("rect")), before, "{what}");
            assert_eq!(p.frame.get("slots").list().iter().map(|s| s.rect("rect")).collect::<Vec<_>>(), slots, "{what}");
            // a menu goes from its title to the left, and what is beside an entry to the left of that
            let title = p.find("File").rect("rect");
            p.click("File");
            p.click("More of it");
            let (first, second) = (p.find("One").rect("rect"), p.find("Inside").rect("rect"));
            assert!((first[2] - title[2]).abs() < 12 && second[2] <= first[0] + 8, "{what}: {title:?} {first:?} {second:?}");
            p.same(&what);
            p.events.clear();
            p.click("Beside");
            let open = p.events.iter().find(|e| e.get("e").text() == "open").unwrap().rect("rect");
            let entry = p.find("Beside").rect("rect");
            assert!(open[0] <= entry[0] && open[2] >= entry[2], "{what}: {open:?} is of {entry:?}");
            // the pointer is where it seems to be
            p.click("One");
            assert_eq!(p.told().last().map(String::as_str), Some("pick 0"), "{what}");
        }
    }
}

#[test]
fn the_page_is_told_how_high_the_strip_may_get() {
    let mut p = page(1, "w10");
    let heights = |p: &Page| (p.frame.get("top").number(), p.frame.get("most").number());
    let (top, most) = heights(&p);
    assert_eq!(top, most, "its tab was not told to be one that comes and goes");
    let mut tape = letter(1, "");
    // the flags of the tab of the table
    let at = tape.0.windows(9).position(|w| w == b"\x05\0\0\0table").unwrap() + 9 + 4 + 5 + 4;
    assert_eq!(tape.0[at], 4);
    tape.0[at] |= 8;
    p = Page::new(&tape, "w10", 1 << 16);
    assert_eq!(heights(&p), (top, top), "at this width its toolbars go in the last row");
    let mut more = 0;
    for width in (200..700).step_by(20) {
        p.resize(width);
        let (low, most) = heights(&p);
        more += usize::from(most > low);
        p.state(&Tape::new(2).u8(35).str("table").u8(1)).unwrap();
        assert_eq!(heights(&p), (most, most), "{width}");
        p.state(&Tape::new(2).u8(35).str("table").u8(0)).unwrap();
        assert_eq!(heights(&p), (low, most), "{width}");
    }
    assert!(more > 0, "at some width they need a row of their own");
}

#[test]
fn a_menu_in_the_place_of_another_is_there_at_once() {
    for look in ["material", "winui", "macos", "ios"] {
        let mut p = Page::moving(&letter(1, ""), look);
        p.answers(FILE, &entries());
        p.click("File");
        p.wait(600);
        let menus = |p: &Page| p.surfaces().iter().filter(|s| s.get("kind").text() == "menu").map(|s| (s.yes("leaving"), s.get("opacity").number())).collect::<Vec<_>>();
        assert_eq!(menus(&p), [(false, 255)], "{look}");
        let home = p.find("Home").rect("rect");
        p.pointer(0, ((home[0] + home[2]) / 2, (home[1] + home[3]) / 2));
        assert_eq!(menus(&p), [(false, 255)], "{look}: only one of them, and not seen through");
        assert!(p.has("Text") || p.has("Bold"), "{look}: it is that of the other title");
        p.same(look);
    }
}
