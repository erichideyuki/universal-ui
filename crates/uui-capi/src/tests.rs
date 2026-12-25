// SPDX-License-Identifier: MPL-2.0

//! The interface as a caller sees it, on surfaces without a window.

use std::ptr::null_mut;

use super::*;
use crate::kinds::KINDS;
use crate::props;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

fn loose() -> u32 {
    let o = SurfaceOptions { size: size_of::<SurfaceOptions>() as u32, flags: 0, hwnd: 0, callback: None, user: null_mut() };
    let mut s = 0;
    assert_eq!(unsafe { uui_surface_create(&o, &mut s) }, 0);
    s
}

fn set(s: u32, c: u32, prop: u32, text: &str) -> i32 {
    unsafe { uui_set_text(s, c, prop, wide(text).as_ptr(), -1) }
}

fn get(s: u32, c: u32, prop: u32) -> String {
    let len = unsafe { uui_get_text(s, c, prop, null_mut(), 0) };
    assert!(len >= 0, "{len}");
    let mut out = vec![0u16; len as usize + 1];
    assert_eq!(unsafe { uui_get_text(s, c, prop, out.as_mut_ptr(), out.len() as i32) }, len);
    String::from_utf16(&out[..len as usize]).unwrap()
}

fn int(s: u32, c: u32, prop: u32) -> i32 {
    let mut v = 0;
    assert_eq!(unsafe { uui_get_int(s, c, prop, &mut v) }, 0);
    v
}

fn size(s: u32, c: u32) -> [i32; 2] {
    let mut v = [0; 2];
    assert_eq!(unsafe { uui_measure(s, c, 0, 0, &mut v) }, 0);
    v
}

#[test]
fn the_header_has_the_same_numbers() {
    let header = include_str!("../include/uui.h");
    let of = |name: &str| {
        let line = header.lines().find(|l| l.split_whitespace().nth(1) == Some(name)).unwrap_or_else(|| panic!("{name} is not in the header"));
        line.split_whitespace().nth(2).unwrap().trim_matches(['(', ')', 'u']).parse::<i64>().unwrap()
    };
    for (name, n) in props::NAMES {
        let own = if *n >= 100 { "SURFACE_" } else { "" };
        assert_eq!(of(&format!("UUI_{own}{name}")), i64::from(*n));
    }
    let lines = |start: &str| header.lines().filter(|l| l.starts_with(&format!("#define {start}"))).count();
    assert_eq!(lines("UUI_KIND_"), KINDS.len());
    for k in KINDS {
        let name: String = k.name.trim_end_matches('K').char_indices().flat_map(|(i, c)| (i > 0 && c.is_uppercase()).then_some('_').into_iter().chain([c.to_ascii_uppercase()])).collect();
        assert_eq!(of(&format!("UUI_KIND_{name}")), i64::from(k.id));
    }
    for (name, code) in [("ARGUMENT", Code::Argument), ("SURFACE", Code::Surface), ("COMPONENT", Code::Component), ("PROPERTY", Code::Property), ("BUSY", Code::Busy), ("BROKEN", Code::Broken)] {
        assert_eq!(of(&format!("UUI_E_{name}")), code as i64);
    }
    assert!(header.contains(&format!("#define UUI_VERSION {VERSION:#010x}u")));
    for (name, n) in [("DISABLED", items::DISABLED), ("SEPARATOR", items::SEPARATOR), ("CHECKABLE", items::CHECKABLE), ("CHECKED", items::CHECKED), ("EXPANDED", items::EXPANDED), ("STRONG", items::STRONG), ("NOT_SORTABLE", items::NOT_SORTABLE), ("ALIGN_END", items::ALIGN_END), ("ALIGN_CENTRE", items::ALIGN_CENTRE), ("SHOW_TEXT", items::SHOW_TEXT), ("FOLDS", items::FOLDS)] {
        assert_eq!(of(&format!("UUI_ITEM_{name}")), i64::from(n));
    }
}

#[test]
fn wrong_numbers_and_pointers_are_errors() {
    let s = loose();
    let c = uui_component_create(s, 0, 1).cast_unsigned();
    assert_eq!(uui_set_int(s + 1000, c, props::ENABLED, 1), Code::Surface as i32);
    assert_eq!(uui_set_int(s, c + 1000, props::ENABLED, 1), Code::Component as i32);
    assert_eq!(uui_set_int(s, c, 999, 1), Code::Property as i32);
    assert_eq!(uui_component_create(s, 0, 0), Code::Argument as i32);
    assert_eq!(uui_component_create(s, 77, 1), Code::Component as i32);
    assert_eq!(set(s, 0, props::THEME, "none of ours"), Code::Argument as i32);
    unsafe {
        assert_eq!(uui_get_int(s, c, props::ENABLED, null_mut()), Code::Argument as i32);
        assert_eq!(uui_measure(s, c, 0, 0, null_mut()), Code::Argument as i32);
        assert_eq!(uui_surface_create(std::ptr::null(), null_mut()), Code::Argument as i32);
        assert_eq!(uui_set_text(s, c, props::TEXT, std::ptr::null(), 5), Code::Argument as i32);
        // too little room: nothing is written
        assert_eq!(set(s, c, props::TEXT, "Save"), 0);
        let mut out = [7u16; 4];
        assert_eq!((uui_get_text(s, c, props::TEXT, out.as_mut_ptr(), 4), out), (4, [7; 4]));
    }
    // a surface is of its thread
    assert_eq!(std::thread::spawn(move || uui_color(s, 0)).join().unwrap(), Code::Surface as i32);
    // there is no window to give a message to
    let mut answer = 0;
    assert_eq!(unsafe { uui_surface_message(s, 0, 0, 0, 0, &mut answer) }, Code::Surface as i32);
    assert_eq!((uui_surface_destroy(s), uui_surface_destroy(s)), (0, Code::Surface as i32));
}

#[test]
fn every_kind_takes_every_property() {
    let lists = ["", "One\u{1E}Two\u{1F}b\u{1F}c\u{1F}d\u{1F}7\u{1F}1\u{1F}3\u{1F}28\u{1F}90\u{1E}Three", "\u{1E}\u{1E}", "x\u{1F}\u{1F}\u{1F}\u{1F}-9\u{1F}-1\u{1F}999\u{1F}-1\u{1F}-5"];
    let s = loose();
    for theme in ["winui", "w9x", "material"] {
        assert_eq!(set(s, 0, props::THEME, theme), 0);
        for k in KINDS {
            let c = uui_component_create(s, 0, k.id);
            assert!(c > 0, "{}", k.name);
            let c = c.cast_unsigned();
            for (name, prop) in props::NAMES.iter().filter(|p| p.1 < 100) {
                if *prop < 32 {
                    for text in lists.iter().chain(&["1\u{1F}2", "plain"]) {
                        assert_eq!(set(s, c, *prop, text), 0, "{} {name}", k.name);
                        get(s, c, *prop);
                    }
                } else {
                    for v in [-1, 0, 1, 2, 50, 1] {
                        assert_eq!(uui_set_int(s, c, *prop, v), 0, "{} {name} {v}", k.name);
                        int(s, c, *prop);
                    }
                }
                let [w, h] = size(s, c);
                assert!(w >= 0 && h >= 0, "{} {name}", k.name);
            }
            assert_eq!(uui_component_destroy(s, c), 0);
            assert_eq!(uui_component_destroy(s, c), Code::Component as i32);
        }
    }
    uui_surface_destroy(s);
}

#[test]
fn what_is_set_is_read_back() {
    let s = loose();
    let make = |kind: &str| uui_component_create(s, 0, KINDS.iter().find(|k| k.name == kind).unwrap().id).cast_unsigned();
    let field = make("TextFieldK");
    set(s, field, props::TEXT, "Olá 😀");
    set(s, field, props::SELECTION, "4\u{1F}6");
    set(s, field, props::LABEL, "Name");
    assert_eq!((get(s, field, props::TEXT), get(s, field, props::SELECTION).starts_with("6")), ("Olá 😀".into(), true));
    set(s, field, props::SELECTION, "4\u{1F}6");
    assert_eq!(get(s, field, props::SELECTION), "4\u{1F}6");
    let list = make("ListK");
    set(s, list, props::ITEMS, "a\u{1E}b\u{1E}c");
    uui_set_int(s, list, props::MULTIPLE, 1);
    set(s, list, props::SELECTION, "0\u{1F}2");
    // built again, it keeps what was chosen
    uui_set_int(s, list, props::SEPARATORS, 1);
    assert_eq!((get(s, list, props::SELECTION), int(s, list, props::SELECTED)), ("0\u{1F}2".into(), 0));
    let date = make("DateFieldK");
    assert_eq!(int(s, date, props::VALUE), crate::kinds::NO_DATE);
    uui_set_int(s, date, props::VALUE, 20_000);
    assert_eq!(int(s, date, props::VALUE), 20_000);
    let slider = make("SliderK");
    uui_set_int(s, slider, props::MAX, 10);
    uui_set_int(s, slider, props::VALUE, 99);
    assert_eq!(int(s, slider, props::VALUE), 10);
    uui_surface_destroy(s);
}

#[test]
fn a_slot_tells_the_room_of_a_card() {
    let s = loose();
    uui_set_int(s, 0, props::SCALE, 1500);
    let card = uui_component_create(s, 0, 36).cast_unsigned();
    let slot = uui_component_create(s, card, 41).cast_unsigned();
    let empty = size(s, card);
    uui_set_int(s, slot, props::WIDTH, 100);
    uui_set_int(s, slot, props::HEIGHT, 40);
    assert_eq!(size(s, card), [empty[0] + 150, empty[1] + 60]);
    // what goes with its parent is gone
    assert_eq!(uui_component_destroy(s, card), 0);
    assert_eq!(uui_set_int(s, slot, props::WIDTH, 1), Code::Component as i32);
    uui_surface_destroy(s);
}

#[test]
fn the_room_of_a_page_is_inside_the_frame_of_the_tabs() {
    let s = loose();
    let of = |kind: &str| KINDS.iter().find(|k| k.name == kind).unwrap().id;
    let tabs = uui_component_create(s, 0, of("TabsK")).cast_unsigned();
    let slot = uui_component_create(s, tabs, of("SlotK")).cast_unsigned();
    uui_set_int(s, slot, props::WIDTH, 300);
    // the lines at the two sides; the last one has none
    for (theme, line) in [("w9x", 2), ("w311", 1), ("w10", 1), ("xp-like", 1), ("7-like", 1), ("material", 0)] {
        assert_eq!(set(s, 0, props::THEME, theme), 0);
        assert_eq!(size(s, tabs)[0], 300 + 2 * line, "{theme}");
    }
    // with round corners, the square of the page also stays inside them
    for theme in ["winui", "macos", "ios"] {
        assert_eq!(set(s, 0, props::THEME, theme), 0);
        assert!((302..=312).contains(&size(s, tabs)[0]), "{theme}: {}", size(s, tabs)[0]);
    }
    uui_surface_destroy(s);
}

#[test]
fn a_surface_turns_over() {
    let s = loose();
    let row = uui_component_create(s, 0, KINDS.iter().find(|k| k.name == "RowK").unwrap().id).cast_unsigned();
    let [a, b] = ["ButtonK", "CheckBoxK"].map(|n| uui_component_create(s, row, KINDS.iter().find(|k| k.name == n).unwrap().id).cast_unsigned());
    with(s, true, |t| {
        t.ui().resize(400, 100);
        Ok(())
    })
    .unwrap();
    let place = |c| {
        let mut r = [0; 4];
        assert_eq!(unsafe { uui_rect(s, c, &mut r) }, 0);
        r
    };
    let before = [place(a), place(b)];
    assert!(int(s, 0, props::DIRECTION) == 2 && before[0][2] <= before[1][0]);
    assert_eq!(uui_set_int(s, 0, props::DIRECTION, 1), 0);
    assert_eq!([place(a), place(b)], before.map(|r| [400 - r[2], r[1], 400 - r[0], r[3]]));
    assert_eq!(int(s, 0, props::DIRECTION), 1);
    for n in [0, 2] {
        uui_set_int(s, 0, props::DIRECTION, n);
        assert_eq!(([place(a), place(b)], int(s, 0, props::DIRECTION)), (before, n));
    }
    uui_surface_destroy(s);
}

#[test]
fn a_loading_indicator_is_busy_until_it_has_a_value() {
    let style = || themes::make(themes::DEFAULT, false, None);
    let mut ui = uui_core::Ui::new(uui_core::Env::new(style(), style(), Box::new(text::Shared::new())), uui_core::Stack);
    let kind = KINDS.iter().find(|k| k.id == 42).unwrap();
    let mut p = props::Props::default();
    let root = ui.root();
    let node = (kind.add)(&mut ui, root, &p);
    let mut change = |prop, value| {
        p.set_int(prop, value);
        (kind.put)(&mut ui, node, prop, &p);
        ui.get::<uui_controls::LoadingIndicator>(node).unwrap().done()
    };
    assert_eq!(change(props::WIDTH, 96), None);
    assert_eq!(change(props::VALUE, 400), Some(400));
    assert_eq!(change(props::BUSY, 1), None);
    assert_eq!(change(props::VARIANT, 1), None);
    assert_eq!(change(props::BUSY, 0), Some(400));
}
