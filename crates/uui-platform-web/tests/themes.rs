// SPDX-License-Identifier: MPL-2.0

//! The themes by name.

use uui_core::{ColorRole, Scale};
use uui_platform_web::themes::{Choice, THEMES, make, with_accent};

fn accent(index: usize, scheme: usize, dark: bool) -> u32 {
    make(&Choice { style: index, frame: index, scheme, dark, scale: Scale::ONE, ..Choice::default() }).0.color(ColorRole::Accent)
}

#[test]
fn every_name_is_there_once() {
    for (i, t) in THEMES.iter().enumerate() {
        assert!(THEMES[..i].iter().all(|o| o.id != t.id && o.name != t.name), "{}", t.id);
    }
}

#[test]
fn a_theme_without_an_accent_of_the_app_is_the_first_of_its_schemes() {
    for (i, t) in THEMES.iter().enumerate() {
        for dark in [false, true] {
            let (own, first) = (with_accent(i, dark, None), make(&Choice { style: i, frame: i, dark, ..Choice::default() }).0);
            for role in [ColorRole::Accent, ColorRole::Window, ColorRole::Text] {
                assert_eq!(own.color(role), first.color(role), "{} {role:?}", t.id);
            }
        }
    }
}

#[test]
fn a_theme_takes_the_accent_of_the_app() {
    for (i, t) in THEMES.iter().enumerate() {
        let with = |c| with_accent(i, false, Some(c)).color(ColorRole::Accent);
        match t.id {
            // the nearest of the palettes computed beforehand
            id if id.starts_with("material") => (0..t.schemes.len()).for_each(|s| assert_eq!(with(accent(i, s, false)), accent(i, s, false), "{id} {s}")),
            "macos" | "ios" | "winui" => assert_ne!(with(0x0080_2020), with(0x0020_8020), "{}", t.id),
            _ => assert_eq!(with(0x0080_2020), with(0x0020_8020), "{}", t.id),
        }
    }
}

#[test]
fn a_scheme_that_is_not_there_is_the_last() {
    for (i, t) in THEMES.iter().enumerate().filter(|(_, t)| !t.schemes.is_empty()) {
        assert_eq!(accent(i, 99, false), accent(i, t.schemes.len() - 1, false), "{}", t.id);
        assert_ne!(accent(i, 0, false), accent(i, 1, false), "{}", t.id);
    }
}
