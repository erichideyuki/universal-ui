// SPDX-License-Identifier: MPL-2.0

//! The classic looks against their sources (`ubox-ui-era`, w311/29, w11/01,
//! the mockup), and the reference sheets.

use ubox_ui_era as era;
use uui_scene::mid;
use uui_testkit::{Shot, check, shot};
use uui_theme::*;
use uui_theme_era::Classic;

use uui_testkit::every::{assert_last_header, assert_reach, assert_tiles_equal, every_part};
use uui_testkit::marks::{MARGIN, SCALES, extent, part_shot};

const BACK: Rgb = 0x00FF_C080;

fn looks() -> [(Classic, era::EraVisual, &'static str); 3] {
    [
        (Classic::w311(), era::EraVisual::W311, "w311"),
        (Classic::w9x(), era::EraVisual::W9x, "w9x"),
        (Classic::w10(), era::EraVisual::W10, "w10"),
    ]
}

/// The flat look with square corners and whole pixels, as `ubox-ui-era` has it.
fn plain(mut theme: Classic) -> Classic {
    for c in Corner::ALL {
        assert!(theme.set_token(&Token::Corner(*c).name(), Some(Value::Px(0))));
    }
    assert!(theme.set_token("uui.effect.smooth", Some(Value::Number(0))));
    theme
}

fn scaled(mut theme: Classic, scale: Scale) -> Classic {
    theme.set_scale(scale);
    theme
}

fn draw(theme: &Classic, t: &mut dyn Target, part: Part, r: Rect, s: State) -> Drawn {
    theme.draw(t, part, r, s, theme.default_colors())
}

fn mine(theme: &Classic, w: i32, h: i32, part: Part, r: Rect, s: State) -> Shot {
    shot(w, h, BACK, |t| {
        draw(theme, t, part, r, s);
    })
}

fn reference(w: i32, h: i32, f: impl FnOnce(&mut era::Canvas<'_>)) -> Shot {
    let mut pixels = vec![BACK; (w * h) as usize];
    f(&mut era::Canvas::new(&mut pixels, w, h));
    Shot { width: w, height: h, pixels }
}

/// The image with a rectangle blanked.
fn without(mut s: Shot, r: Rect) -> Shot {
    for y in r[1]..r[3] {
        for x in r[0]..r[2] {
            s.pixels[(y * s.width + x) as usize] = 0;
        }
    }
    s
}

fn same(a: &Shot, b: &Shot, what: &str) {
    let differing: Vec<(i32, i32)> = (0..a.pixels.len())
        .filter(|i| a.pixels[*i] != b.pixels[*i])
        .map(|i| (i as i32 % a.width, i as i32 / a.width))
        .take(8)
        .collect();
    assert!(differing.is_empty(), "{what}: differs at {differing:?}");
}

#[test]
fn default_tables_are_the_era_palettes() {
    let palettes = [era::Palette::W311, era::Palette::W9X, era::Palette::W10];
    for ((theme, _, name), palette) in looks().iter().zip(palettes) {
        let table = theme.default_colors();
        assert_eq!(table.len(), 25, "{name}");
        assert_eq!(&table[..21], palette.colors(), "{name}");
        // 3DDKSHADOW, INFOTEXT, INFOBK: black (in 10/11, what the host has), window text, window
        let dark = if *name == "w10" { 0x0069_6969 } else { 0 };
        assert_eq!((table[21], table[23], table[24]), (dark, table[8], table[5]), "{name}");
    }
    // the mockup's 9x "lt" for 3DLIGHT
    assert_eq!(Classic::w9x().default_colors()[22], 0x00DF_DFDF);
    // GetSysColor on the host
    assert_eq!(Classic::w10().default_colors()[22], 0x00E3_E3E3);
}

#[test]
fn control_families_match_ubox_ui_era() {
    let (w, h) = (48, 30);
    let r = [3, 4, 45, 27];
    let boxed = [5, 5, 18, 18];
    // 10/11 is not here: `ubox-ui-era` has a first draft of it, in colours of the
    // system table, and this theme follows the version 6 controls measured on a
    // host (`w10_controls_have_the_colours_read_on_the_host`)
    for (theme, visual, name) in looks().into_iter().take(2) {
        let theme = plain(theme);
        let other = era::Theme::new(visual, era::Palette::W311);
        for bits in 0..8 {
            let (pushed, is_default, focused) = (bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            let s = State::NONE.when(pushed, State::PUSHED).when(is_default, State::DEFAULT).when(focused, State::FOCUSED);
            let expected = reference(w, h, |c| {
                other.push(c, r, era::PushState { pushed, is_default, focused }, 0x0080_C0FF);
            });
            // 3.11 shows what is behind through the corners; the reference
            // fills them with the colour it is given, the same as the canvas
            same(&mine(&theme, w, h, Part::PushButton, r, s), &expected, &format!("{name} push {bits}"));
        }
        for (check_state, s) in [
            (era::CheckState::Unchecked, State::NONE),
            (era::CheckState::Checked, State::CHECKED),
            (era::CheckState::Indeterminate, State::MIXED),
        ] {
            for pushed in [false, true] {
                let expected = reference(w, h, |c| other.checkbox(c, boxed, check_state, pushed));
                let got = mine(&theme, w, h, Part::CheckBox, boxed, s.when(pushed, State::PUSHED));
                same(&got, &expected, &format!("{name} check {check_state:?} {pushed}"));
            }
        }
        for bits in 0..4 {
            let (checked, pushed) = (bits & 1 != 0, bits & 2 != 0);
            // the reference has only a circle of 12
            let round = [5, 5, 17, 17];
            let expected = reference(w, h, |c| other.radio(c, round, checked, pushed));
            let got = mine(&theme, w, h, Part::RadioButton, round, State::NONE.when(checked, State::CHECKED).when(pushed, State::PUSHED));
            same(&got, &expected, &format!("{name} radio {bits}"));
        }
        same(&mine(&theme, w, h, Part::GroupBox, r, State::NONE), &reference(w, h, |c| other.group(c, r)), &format!("{name} group"));
        for focused in [false, true] {
            let got = mine(&theme, w, h, Part::FieldFrame, r, State::NONE.when(focused, State::FOCUSED));
            same(&got, &reference(w, h, |c| other.field_frame(c, r, focused)), &format!("{name} field {focused}"));
            // the arrow of the reference is half a pixel off its button; ours is
            // not, so the place of both is left out
            let got = mine(&theme, w, h, Part::DropButton, r, State::NONE.when(focused, State::PUSHED));
            let arrow = [18, 12, 30, 19];
            same(&without(got, arrow), &without(reference(w, h, |c| other.drop_button(c, r, focused)), arrow), &format!("{name} drop {focused}"));
        }
    }
}

#[test]
fn w311_frame_matches_ubox_ui_era() {
    let (w, h) = (220, 120);
    let theme = Classic::w311();
    let style = era::Frame311Style { menu_bar: false, ..era::Frame311Style::default() };
    let l = era::Frame311Layout::new(w, h, style, era::Frame311WindowState::Normal);
    let (sm, min, max) = (l.system_menu.unwrap(), l.minimize.unwrap(), l.maximize.unwrap());
    for active in [true, false] {
        for pressed in [None, Some(era::Frame311Button::Minimize), Some(era::Frame311Button::Maximize)] {
            for menu in [false, true] {
                let state = era::Frame311State { active, pressed, system_menu_selected: menu, menu_selected: None };
                let expected = reference(w, h, |c| {
                    era::paint_311(&era::Palette::W311, c, &l, state);
                });
                let window = State::NONE.when(active, State::ACTIVE);
                let got = shot(w, h, BACK, |t| {
                    draw(&theme, t, Part::Common(Common::WindowBack { caption: 19, border: 4 }), [0, 0, w, h], window);
                    let buttons = [
                        (CaptionButton::SystemMenu, Place::Only, [sm[0], sm[1], sm[2] + 1, sm[3]], menu),
                        (CaptionButton::Minimize, Place::First, [min[0] - 1, min[1], min[2], min[3]], pressed == Some(era::Frame311Button::Minimize)),
                        (CaptionButton::Maximize, Place::Last, max, pressed == Some(era::Frame311Button::Maximize)),
                    ];
                    for (b, place, r, pushed) in buttons {
                        draw(&theme, t, Part::Common(Common::CaptionButton(b, place)), r, window.when(pushed, State::PUSHED));
                    }
                });
                // the arrows of the reference are half a pixel off; ours are not
                let arrow = |r: Rect| [r[0] + 4, r[1] + 6, r[0] + 15, r[1] + 14];
                let bare = |s| without(without(s, arrow(min)), arrow(max));
                same(&bare(got), &bare(expected), &format!("frame 3.11 {active} {pressed:?} {menu}"));
            }
        }
    }
}

#[test]
fn w10_frame_matches_bridge_w11_01() {
    let metrics = era::Frame10Metrics::for_dpi(96).unwrap();
    let (w, h) = (320, 120);
    let l = era::Frame10Layout::new(w, h, metrics, era::Frame10WindowState::Normal, false);
    let theme = Classic::w10();
    // hover, press and rest of each button, active and inactive
    for active in [true, false] {
        for button in 0..3 {
            for (hover, pressed) in [(false, false), (true, false), (false, true)] {
                if pressed && !active {
                    continue;
                }
                let mut state = era::Frame10State { active, ..era::Frame10State::default() };
                state.buttons[button] = era::Frame10ButtonState { hover: if hover { 255 } else { 0 }, pressed };
                let expected = reference(w, h, |c| {
                    era::paint_10(c, &l, &era::Frame10Style::default(), &state);
                });
                let window = State::NONE.when(active, State::ACTIVE);
                let got = shot(w, h, BACK, |t| {
                    draw(&theme, t, Part::Common(Common::WindowBack { caption: 30, border: 1 }), l.visible, window);
                    let names = [CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close];
                    for (i, b) in names.into_iter().enumerate() {
                        let s = window.when(i == button && hover, State::HOT).when(i == button && pressed, State::PUSHED);
                        draw(&theme, t, Part::Common(Common::CaptionButton(b, Place::of(i, 3))), l.buttons[i], s);
                    }
                });
                same(&got, &expected, &format!("frame 10 {active} {button} {hover} {pressed}"));
            }
        }
    }
    // a maximized window has no border and no rounded corner
    let shot = mine(&theme, 60, 60, Part::Common(Common::WindowBack { caption: 23, border: 0 }), [0, 0, 60, 60], State::ACTIVE);
    assert_eq!((shot.at(0, 0), shot.at(59, 22), shot.at(0, 23)), (0xF3F3F3, 0xF3F3F3, BACK));
}

/// w11/01 §1.3 and §2: the glyph and its line follow the scale, and not the
/// height of the button, which is as tall as the row in a unified bar.
#[test]
fn w10_caption_glyph_follows_the_scale_and_not_the_button() {
    for (percent, side, line) in [(100, 10, 1), (125, 12, 1), (150, 15, 1), (175, 15, 1), (200, 20, 2), (300, 30, 3)] {
        let scale = Scale::ratio(percent, 100);
        let theme = scaled(Classic::w10(), scale);
        let shape = theme.caption().scaled(scale);
        let CaptionAlign::Stretch { most } = shape.align else { panic!("the buttons fill the row") };
        for h in [shape.button_height, most] {
            let size = |button| {
                let part = Part::Common(Common::CaptionButton(button, Place::Middle));
                let s = mine(&theme, shape.width, h, part, [0, 0, shape.width, h], State::ACTIVE);
                let e = extent(&s, |c| c != BACK).unwrap();
                let (x, y) = (mid(0, shape.width, side), mid(0, h, e[3] - e[1]));
                assert_eq!((e[0], e[1]), (x, y), "{button:?} in the middle at {percent} %, {h} high");
                (e[2] - e[0], e[3] - e[1])
            };
            assert_eq!(size(CaptionButton::Minimize), (side, line), "{percent} %, {h} high");
            for button in [CaptionButton::Maximize, CaptionButton::Restore, CaptionButton::Close] {
                assert_eq!(size(button), (side, side), "{button:?} at {percent} %, {h} high");
            }
        }
    }
}

/// The buttons of a number field have the face of the drop button in 3.11 and
/// 9x; those of 10/11 have a face of their own.
#[test]
fn spin_buttons_are_drawn_as_the_drop_button() {
    for (theme, lines) in [(Classic::w311(), 1), (Classic::w9x(), 0)] {
        for state in [State::NONE, State::PUSHED] {
            for up in [true, false] {
                // the black line on the left, and the one between the two; the
                // border of the field is the rest of the outline of 3.11
                let below = if up { lines } else { 0 };
                let grown = [2, 2 - lines, 19 + lines, 15 + lines - below];
                let paint = |part, r| mine(&theme, 21, 17, part, r, state);
                let spin = paint(Part::Common(Common::SpinButton { up }), [2, 2, 19, 15]);
                let drop = paint(Part::DropButton, grown);
                // the bevel, clear of the arrow
                for y in 2..15 {
                    for x in 2..19 {
                        if !(5..16).contains(&x) || !(5..12).contains(&y) {
                            assert_eq!(spin.at(x, y), drop.at(x, y), "{} {state:?} {up} {x},{y}", theme.name());
                        }
                    }
                }
            }
        }
        let spin = Part::Common(Common::SpinButton { up: true });
        assert_ne!(theme.content(spin, [0, 0, 9, 9], State::PUSHED), [0, 0, 9, 9]);
    }
}

#[test]
fn parts_stay_within_what_they_say() {
    for mut theme in [Classic::w311(), Classic::w9x(), Classic::w10()] {
        assert_reach(&mut theme);
        assert_eq!(theme.reach(Part::PushButton), 0);
    }
}

#[test]
fn edges_follow_the_measured_contract() {
    for (theme, _, _) in looks() {
        uui_testkit::every::assert_edges(&theme);
    }
    uui_testkit::every::assert_edge_colours(&Classic::w9x());
}

#[test]
fn focus_shows_on_the_default_button() {
    let kinds = [ButtonKind::Standard, ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined, ButtonKind::Text, ButtonKind::Elevated].map(Common::Button);
    let icons = [IconButtonKind::Standard, IconButtonKind::Filled, IconButtonKind::Tonal, IconButtonKind::Outlined].map(Common::IconButton);
    for (theme, _, name) in looks() {
        for part in kinds.into_iter().chain(icons).chain([Common::Fab]) {
            let paint = |s| mine(&theme, 60, 30, Part::Common(part), [0, 0, 60, 30], s);
            let focused = paint(State::DEFAULT.with(State::FOCUSED));
            assert_ne!(paint(State::DEFAULT), focused, "{name} {part:?}");
            assert_ne!(paint(State::DEFAULT), paint(State::FOCUSED), "{name} {part:?}: a default button is not a focused one");
        }
    }
}

#[test]
fn the_tab_strip_closes_the_top_of_the_panel() {
    for (theme, line) in [(Classic::w311(), 0x000000), (Classic::w9x(), 0xFFFFFF), (Classic::w10(), 0xE5E5E5)] {
        let s = shot(40, 40, BACK, |t| {
            draw(&theme, t, Part::Common(Common::TabPanel), [0, 19, 40, 40], State::NONE);
            draw(&theme, t, Part::Common(Common::TabStrip), [0, 0, 40, 20], State::NONE);
        });
        assert!((0..40).all(|x| s.at(x, 19) == line), "{theme:?}");
    }
}

#[test]
fn w311_scroll_bar_follows_t20() {
    let theme = Classic::w311();
    let vertical = |part| Part::Scroll { part, vertical: true };
    assert_eq!(theme.size(Size::ScrollBar), 17);
    assert_eq!(theme.preferred(vertical(ScrollPart::ArrowStart)), Some((17, 16)));
    // a 100 pixel bar as the common ScrollBar lays it out
    let paint = |first: State, last: State| {
        shot(17, 100, BACK, |t| {
            draw(&theme, t, vertical(ScrollPart::Track), [0, 16, 17, 84], State::NONE);
            draw(&theme, t, vertical(ScrollPart::Thumb), [0, 16, 17, 33], State::NONE);
            draw(&theme, t, vertical(ScrollPart::ArrowStart), [0, 0, 17, 16], first);
            draw(&theme, t, vertical(ScrollPart::ArrowEnd), [0, 84, 17, 100], last);
        })
    };
    let s = paint(State::NONE, State::NONE);
    let (black, white, shadow, face) = (0, 0xFFFFFF, 0x808080, 0xC0C0C0);
    // the outline, shared with the thumb at row 16
    assert_eq!((s.at(0, 0), s.at(16, 8), s.at(8, 16), s.at(8, 17)), (black, black, black, white));
    // interior (1, 1) to (15, 15): highlight, shadow and face
    assert_eq!((s.at(1, 1), s.at(14, 1), s.at(1, 14)), (white, white, white));
    assert_eq!((s.at(15, 1), s.at(14, 2), s.at(1, 15), s.at(2, 14)), (shadow, shadow, shadow, shadow));
    assert_eq!(s.at(3, 3), face);
    // the up glyph: rows 4 to 10 of the interior, column 7
    let glyph = |x: i32, y: i32| s.at(1 + x, 1 + y) == black;
    assert!(glyph(7, 4) && !glyph(6, 4) && !glyph(8, 4));
    assert!(glyph(4, 7) && glyph(10, 7) && !glyph(3, 7) && !glyph(11, 7));
    assert!(glyph(6, 10) && glyph(8, 10) && !glyph(5, 10));
    // the down glyph on the lower arrow, whose interior starts at row 84
    assert_eq!((s.at(8, 84 + 10), s.at(7, 84 + 10), s.at(5, 84 + 7)), (black, face, black));
    // pressed: one shadow line on the top and left, glyph moved by one
    let p = paint(State::PUSHED, State::NONE);
    assert_eq!((p.at(1, 1), p.at(1, 8), p.at(15, 8), p.at(9, 6), p.at(8, 5)), (shadow, shadow, face, black, face));
    // the track is COLOR_SCROLLBAR, inverted while pressed (T-16)
    assert_eq!(s.at(8, 50), face);
    let held = mine(&theme, 17, 40, vertical(ScrollPart::Track), [0, 0, 17, 40], State::PUSHED);
    assert_eq!((held.at(8, 20), held.at(0, 20)), (0x3F3F3F, black));
}

#[test]
fn caller_colours_are_honoured() {
    for (theme, _, name) in looks() {
        let mut colors = theme.default_colors().to_vec();
        colors[15] = 0x0000_00FF; // face: red, as a COLORREF
        for part in [Part::PushButton, Part::DialogFace, Part::DropButton] {
            if part == Part::DialogFace && theme == Classic::w311() {
                continue; // 3.11 dialogs take the window colour
            }
            if part == Part::DropButton && theme == Classic::w10() {
                continue; // no face at rest
            }
            let s = shot(30, 30, BACK, |t| {
                theme.draw(t, part, [0, 0, 30, 30], State::NONE, &colors);
            });
            assert!(s.pixels.contains(&0xFF0000), "{name} {part:?}");
        }
        assert_eq!(theme.label(Part::PushButton, State::NONE, &[0; 25]).color, 0, "{name}");
        // past the end of the table the default one is used
        assert_eq!(theme.label(Part::Caption, State::ACTIVE, &[0; 3]).color & 0xFF, if theme == Classic::w10() { 0 } else { 0xFF }, "{name}");
    }
}

/// Every measure in 3.11, 9x and 10/11 with the tag of its source, as in
/// `ORIGEM-classic.md`; empty where the look has no value of its own.
#[rustfmt::skip]
const MEASURES: &[(Size, [&str; 3])] = &[
    (Size::Button, ["24 ours", "23 L-99", "23 L-7"]),
    (Size::ButtonGap, ["4 ours", "4 ours", "5 ours"]),
    (Size::ButtonPad, ["12 ours", "12 ours", "10 ours"]),
    (Size::ButtonMin, ["75 ours", "75 L-99", "75 L-7"]),
    (Size::IconButton, ["24 ours", "22 H5", "22 H6"]),
    (Size::IconButtonWidth, ["", "23 H5", "23 H6"]),
    (Size::Icon, ["16 ours", "16 L-99", "16 H6"]),
    (Size::Fab, ["40 ours", "40 ours", "32 ours"]),
    (Size::Field, ["22 ours", "23 L-99", "23 L-7"]),
    (Size::Select, ["", "21 H5", "23 L-7"]),
    (Size::FieldPad, ["4 ours", "3 H5", "6 H6"]),
    (Size::Check, ["13 ours", "13 H5", "13 H6"]),
    (Size::Radio, ["", "13 WPF", "13 H6"]),
    (Size::CheckRow, ["16 ours", "16 L-99", "17 L-7"]),
    (Size::LabelGap, ["5 ours", "5 L-99", "5 H6"]),
    (Size::SwitchWidth, ["28 ours", "28 ours", "32 ours"]),
    (Size::SwitchHeight, ["14 ours", "14 ours", "16 ours"]),
    (Size::SliderThumb, ["11 ours", "11 H5", "11 H6"]),
    (Size::SliderThumbHeight, ["21 ours", "21 WPF", "22 H6"]),
    (Size::SliderTrack, ["23 ours", "23 H5", "24 L-7"]),
    (Size::Progress, ["16 ours", "16 ours", "15 L-7"]),
    (Size::Tab, ["21 ours", "20 H5", "22 H6"]),
    (Size::TabPad, ["8 ours", "6 H5", "6 H6"]),
    (Size::Segment, ["24 ours", "23 ours", "23 ours"]),
    (Size::Chip, ["22 ours", "21 ours", "23 ours"]),
    (Size::Row, ["18 ours", "17 H5", "19 H6"]),
    (Size::TreeRow, ["", "16 H5", "18 H6"]),
    (Size::ListInset, ["", "", ""]),
    (Size::RowPad, ["", "", ""]),
    (Size::ColumnHeader, ["18 ours", "17 H5", "24 H6"]),
    (Size::MenuItem, ["18 ours", "17 WPF", "22 H6"]),
    (Size::MenuSeparator, ["9 ours", "9 WPF", "9 H6"]),
    (Size::MenuPad, ["3 ours", "4 WPF", "2 H6"]),
    (Size::MenuPadX, ["", "", ""]),
    (Size::MenuLead, ["20 ours", "20 ours", "28 H6"]),
    (Size::MenuBar, ["19 B-w311", "19 ours", "20 H6"]),
    (Size::ToolBar, ["30 ours", "23 L-99", "28 H6"]),
    (Size::StatusBar, ["20 ours", "20 H5", "23 H6"]),
    (Size::SideItem, ["20 ours", "20 ours", "22 ours"]),
    (Size::SideInset, ["", "", ""]),
    (Size::SideIndent, ["", "19 H5", "19 H6"]),
    (Size::RailItem, ["54 ours", "54 ours", "48 ours"]),
    (Size::Rail, ["72 ours", "72 ours", "64 ours"]),
    (Size::SideBar, ["180 ours", "180 ours", "200 ours"]),
    (Size::NavigationBar, ["44 ours", "44 ours", "48 ours"]),
    (Size::ScrollBar, ["17 B-w311", "16 ours", "17 H6"]),
    (Size::CardPad, ["8 ours", "14 L-99", "9 L-7"]),
    (Size::DialogPad, ["11 ours", "11 L-99", "11 L-7"]),
    (Size::Gap, ["6 ours", "6 L-99", "7 L-7"]),
    (Size::Spacing, ["8 ours", "11 L-99", "11 L-7"]),
    (Size::CalendarDay, ["22 ours", "15 H5", "15 H6"]),
    (Size::CalendarDayWidth, ["", "23 H5", "31 H6"]),
    (Size::Tool, ["22 C-w97", "22 C-w97", "22 ours"]),
    (Size::ToolWidth, ["23 C-w97", "23 C-w97", "22 ours"]),
    (Size::ToolIcon, ["16 C-w97", "16 C-w97", "16 ours"]),
    (Size::ToolIconLarge, ["28 ours", "28 ours", "28 ours"]),
    (Size::RibbonTitle, ["17 ours", "17 ours", "17 ours"]),
    (Size::LooseTitle, ["18 C-w97", "15 C-w97", "18 ours"]),
];

#[test]
fn measures_have_a_source() {
    for size in Size::ALL {
        let row = MEASURES.iter().find(|m| m.0 == *size).map_or([""; 3], |m| m.1);
        for ((theme, _, name), want) in looks().iter().zip(row) {
            let got = theme.source(*size).map_or(String::new(), |tag| format!("{} {tag}", theme.size(*size)));
            assert_eq!(got, want, "{name} {size:?}");
        }
    }
}

#[test]
fn our_own_measures_are_listed() {
    let text = include_str!("../ORIGEM-classic.md");
    let section = text.split("## Measures without a source").nth(1).unwrap().split("\n## ").next().unwrap();
    for ((theme, _, _), look) in looks().iter().zip(["- 3.11: ", "- 9x: ", "- 10/11: "]) {
        let item = section.split(look).nth(1).unwrap().split("\n- ").next().unwrap();
        let mut listed: Vec<String> = item.split('`').skip(1).step_by(2).map(String::from).collect();
        let mut ours: Vec<String> = Size::ALL.iter().filter(|s| theme.source(**s) == Some("ours")).map(|s| s.name().into()).collect();
        listed.sort();
        ours.sort();
        assert_eq!(listed, ours, "{look}");
    }
}

#[test]
fn fonts_and_corners() {
    let text = |theme: Classic, role| {
        let t = theme.text(role);
        (t.faces[0], t.size, t.line, t.weight)
    };
    // L-7f and B-w95d: MS Sans Serif, 11 px, 13 high
    assert_eq!(text(Classic::w9x(), TextRole::Body), ("MS Sans Serif", 11, 13, 400));
    assert_eq!(text(Classic::w9x(), TextRole::Caption), ("MS Sans Serif", 11, 13, 700));
    // H6: 9 pt, in the status bar and the menus too; w11/01 for the caption
    for role in [TextRole::Body, TextRole::Small, TextRole::Menu, TextRole::Button] {
        assert_eq!(text(Classic::w10(), role), ("Segoe UI", 12, 15, 400));
    }
    assert_eq!(text(Classic::w10(), TextRole::Title), ("Segoe UI", 16, 21, 400));
    assert_eq!(text(Classic::w10(), TextRole::Caption), ("Segoe UI", 12, 16, 400));
    for corner in Corner::ALL {
        assert_eq!((Classic::w311().corner(*corner), Classic::w9x().corner(*corner)), (0, 0));
    }
    // no surface has the 8 of WinUI
    assert!(Corner::ALL.iter().all(|c| Classic::w10().corner(*c) <= 4));
    assert_eq!([Corner::Button, Corner::Check, Corner::Field, Corner::MenuItem].map(|c| Classic::w10().corner(c)), [4, 3, 2, 0]);
}

#[test]
fn caption_shapes() {
    let w311 = Classic::w311().caption();
    assert!(w311.system_box && w311.centre_title && !w311.order.contains(&CaptionButton::Close));
    assert_eq!((w311.height, w311.width, w311.button_height, w311.border), (19, 19, 18, 4));
    let w9x = Classic::w9x().caption();
    assert_eq!((w9x.height, w9x.width, w9x.close_width, w9x.button_height), (18, 16, 18, 14));
    let w10 = Classic::w10().caption();
    // docs/scaffold.md A9
    assert_eq!(w10.align, CaptionAlign::Stretch { most: 48 });
    assert_eq!((w10.height, w10.width, w10.button_height, w10.gap, w10.border, w10.radius), (30, 45, 29, 1, 1, 8));
    assert_eq!(Classic::w10().metric(Metric::CaptionHeight), Some(31));
    // the title bar of the older ones is never merged with the app
    assert_eq!((w311.joins, w9x.joins, w10.joins), (false, false, true));
}

const STATES: [State; 9] = [
    State::NONE,
    State::HOT,
    State::PUSHED,
    State::FOCUSED,
    State::SELECTED,
    State::CHECKED,
    State::DISABLED,
    State::OPEN,
    State::ERROR,
];

#[test]
fn every_part_is_drawn_or_has_a_nearest() {
    for (theme, _, name) in looks() {
        for part in every_part() {
            let drawn = matches!(part, Part::Common(c) if theme.draws(c)) || !matches!(part, Part::Common(_));
            if drawn {
                shot(64, 64, BACK, |t| assert_eq!(draw(&theme, t, part, [8, 8, 48, 40], State::NONE), Drawn::Done, "{name} {part:?}"));
            } else {
                assert!(nearest(part, State::NONE).is_some(), "{name} {part:?}");
            }
        }
        assert_eq!(theme.draws(Common::MenuTitle), theme == Classic::w10(), "{name}");
    }
}

/// Free pixels of `room` on each side of what is painted in `ink` inside it.
fn margins(s: &Shot, room: Rect, ink: Rgb) -> [i32; 4] {
    let pixels = (room[1]..room[3]).flat_map(|y| (room[0]..room[2]).map(move |x| s.at(x, y))).collect();
    let inside = Shot { width: room[2] - room[0], height: room[3] - room[1], pixels };
    let r = extent(&inside, |c| c == ink).expect("a mark");
    [r[0], r[1], inside.width - r[2], inside.height - r[3]]
}

#[test]
fn marks_are_in_the_exact_middle() {
    const INK: Rgb = 0x0012_3456;
    for scale in SCALES {
        for (theme, _, name) in looks() {
            // whole pixels, so that an edge is an edge
            let theme = scaled(plain(theme), scale);
            let mut colors = theme.default_colors().to_vec();
            // window frame, window text, menu text, button text and highlight
            for i in [6, 7, 8, 13, 18] {
                colors[i] = rgb(INK);
            }
            let s = scale.stroke(1);
            let mut filled = colors.clone();
            filled.swap(13, 14);
            let check = |part: Part, (w, h): (i32, i32), state: State, border: i32| {
                // the marks of 10/11 are in the colour on the accent
                let colors = if matches!(part, Part::CheckBox | Part::RadioButton) && theme.era() == uui_theme_era::ClassicEra::W10 { &filled } else { &colors };
                let image = shot(w, h, BACK, |t| {
                    theme.draw(t, part, [0, 0, w, h], state, colors);
                });
                let d = border * s;
                let m = margins(&image, [d, d, w - d, h - d], INK);
                assert_eq!((m[0], m[1]), (m[2], m[3]), "{name} {part:?} {state:?} {w}x{h} at {scale:?}");
            };
            let mark = scale.px(theme.size(Size::Check));
            for side in [mark, mark + 1, scale.px(12), scale.px(16)] {
                check(Part::CheckBox, (side, side), State::CHECKED, 2);
                check(Part::RadioButton, (side, side), State::CHECKED, (side / 5 + s - 1) / s);
            }
            for (w, h) in [(17, 17), (16, 18), (15, 20), (18, 23)] {
                let r = (scale.px(w), scale.px(h));
                check(Part::DropButton, r, State::NONE, 3);
                check(Part::MenuArrow, r, State::NONE, 0);
                check(Part::MenuCheck, r, State::NONE, 0);
                if theme.era() == uui_theme_era::ClassicEra::W10 {
                    check(Part::Common(Common::TreeToggle), r, State::OPEN, 0);
                    continue;
                }
                // the sign is in the exact middle of its box, and the box within
                // half a pixel of that of its row
                let image = shot(r.0, r.1, BACK, |t| {
                    theme.draw(t, Part::Common(Common::TreeToggle), [0, 0, r.0, r.1], State::NONE, &colors);
                });
                let b = extent(&image, |c| c != BACK).unwrap();
                let m = margins(&image, [b[0] + s, b[1] + s, b[2] - s, b[3] - s], INK);
                assert_eq!((m[0], m[1]), (m[2], m[3]), "{name} tree sign at {scale:?}");
                assert!((b[0] + b[2] - r.0).abs() <= 1 && (b[1] + b[3] - r.1).abs() <= 1, "{name} tree box at {scale:?}");
            }
            // the arrows of the scroll bars, between their own lines
            for vertical in [false, true] {
                for part in [ScrollPart::ArrowStart, ScrollPart::ArrowEnd] {
                    let part = Part::Scroll { part, vertical };
                    let (w, h) = theme.preferred(part).unwrap();
                    let (w, h) = (scale.px(w), scale.px(h));
                    if theme.era() == uui_theme_era::ClassicEra::W10 {
                        // beside the line that keeps the bar off its content
                        let image = mine(&theme, w, h, part, [0, 0, w, h], State::NEAR);
                        let (x, y) = if vertical { (s, 0) } else { (0, s) };
                        let r = extent(&image, |c| c == 0x858585).unwrap();
                        assert_eq!((r[0] - x, r[1] - y), (w - r[2], h - r[3]), "{part:?} at {scale:?}");
                        let thumb = Part::Scroll { part: ScrollPart::Thumb, vertical };
                        for state in [State::NONE, State::NEAR] {
                            let bar = extent(&mine(&theme, w, h, thumb, [0, 0, w, h], state), |c| c == 0x858585).unwrap();
                            assert_eq!((bar[0] - x, bar[1] - y), (w - bar[2], h - bar[3]), "{thumb:?} {state:?} at {scale:?}");
                        }
                        continue;
                    }
                    if theme.era() != uui_theme_era::ClassicEra::W311 {
                        check(part, (w, h), State::NONE, 2);
                        continue;
                    }
                    // one side has no line: the track draws it
                    let image = shot(w, h, BACK, |t| {
                        theme.draw(t, part, [0, 0, w, h], State::NONE, &colors);
                    });
                    let room = match part {
                        Part::Scroll { part: ScrollPart::ArrowStart, vertical: true } => [s, s, w - s, h],
                        Part::Scroll { part: ScrollPart::ArrowStart, .. } => [s, s, w, h - s],
                        Part::Scroll { vertical: true, .. } => [s, 0, w - s, h - s],
                        _ => [0, s, w - s, h - s],
                    };
                    let m = margins(&image, room, INK);
                    assert_eq!((m[0], m[1]), (m[2], m[3]), "{name} {part:?} at {scale:?}");
                }
            }
            // the frame of 10/11 is measured, with its glyph half a pixel off
            if theme != scaled(plain(Classic::w10()), scale) {
                let shape = theme.caption().scaled(scale);
                for button in [CaptionButton::Maximize, CaptionButton::Restore, CaptionButton::Close, CaptionButton::Help] {
                    check(Part::CaptionButton(button), (shape.button_height + scale.px(2), shape.button_height), State::NONE, 0);
                    check(Part::CaptionButton(button), (shape.button_height + 1, shape.button_height), State::NONE, 0);
                }
            }
        }
    }
}

#[test]
fn round_marks_share_one_centre() {
    use uui_testkit::marks::weight_centre;
    for scale in SCALES {
        let theme = scaled(Classic::w10(), scale);
        let side = scale.px(20);
        let paint = |part, size, s| part_shot(&theme, part, size, s, BACK);
        let middle = |w: i32, h: i32| ((2 * MARGIN + w) * 32, (2 * MARGIN + h) * 32);
        let near = |a: (i32, i32), b: (i32, i32)| (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1;
        let blank = shot(side + 2 * MARGIN, side + 2 * MARGIN, BACK, |_| {});
        for s in [State::NONE, State::CHECKED, State::CHECKED.with(State::HOT)] {
            let ring = weight_centre(&blank, &paint(Part::RadioButton, (side, side), s)).unwrap();
            assert!(near(ring, middle(side, side)), "{s:?} {ring:?} at {scale:?}");
        }
        let thumb = weight_centre(&blank, &paint(Part::Common(Common::SliderThumb), (side, side), State::NONE)).unwrap();
        assert!(near(thumb, middle(side, side)), "{thumb:?} at {scale:?}");
        // a state does not change the mark of a check box; with the mark in the
        // colour of the box only the box is left
        let mut bare = theme.clone();
        let accent = theme.color(ColorRole::Accent);
        assert!(bare.set_token("uui.color.on-accent", Some(Value::Color(accent))));
        let without = |s: State| part_shot(&bare, Part::CheckBox, (side, side), s.with(State::CHECKED), BACK);
        let tick = |s: State| weight_centre(&without(s), &paint(Part::CheckBox, (side, side), s.with(State::CHECKED)));
        assert!(near(tick(State::NONE).unwrap(), tick(State::HOT).unwrap()), "{scale:?}");
        // the tick between its own ends
        let on = paint(Part::CheckBox, (side, side), State::CHECKED);
        let off = without(State::NONE);
        let mut only = on.clone();
        only.pixels.iter_mut().zip(&off.pixels).for_each(|(a, b)| *a = u32::from(a != b));
        let r = extent(&only, |c| c == 1).unwrap();
        let all = 2 * MARGIN + side;
        assert!((r[0] + r[2] - all).abs() <= 1 && (r[1] + r[3] - all).abs() <= 1, "{r:?} in {all} at {scale:?}");
    }
}

#[test]
fn the_groove_of_a_slider_shares_the_middle_of_its_thumb() {
    for scale in SCALES {
        for (theme, _, name) in looks() {
            let theme = scaled(plain(theme), scale);
            let (w, h) = (scale.px(60), scale.px(theme.size(Size::SliderTrack)));
            let ends = |part: Part, w: i32, h: i32| {
                let r = extent(&part_shot(&theme, part, (w, h), State::NONE, BACK), |c| c != BACK).unwrap();
                (r[1] - MARGIN, r[3] - MARGIN)
            };
            let groove = ends(Part::Common(Common::SliderTrack { value: 0 }), w, h);
            assert_eq!(groove.0 + groove.1, h, "{name} at {scale:?}");
        }
    }
}

#[test]
fn w10_marks_what_is_chosen_with_a_fill_and_a_line() {
    let theme = Classic::w10();
    let look = |part, s| {
        let image = part_shot(&theme, Part::Common(part), (81, 40), s, BACK);
        // the two sides are equal: there is no bar at the start
        let at = |x| image.at(MARGIN + x, MARGIN + 20);
        assert!((0..40).all(|x| at(x) == at(80 - x)), "{part:?}");
        (at(40), at(0))
    };
    let (on, idle) = ((0xCCE8FF, 0x0078D4), (0xD9D9D9, 0x949494));
    // the navigation has a quiet grey, and a mark of the accent at the start (docs/looks.md)
    for part in [Common::SideItem, Common::RailItem, Common::NavigationItem] {
        let image = part_shot(&theme, Part::Common(part), (81, 40), State::SELECTED, BACK);
        let at = |x, y| image.at(MARGIN + x, MARGIN + y);
        assert_eq!([at(1, 20), at(1, 4), at(40, 20), at(80, 20)], [0x0078D4, 0xE2E2E2, 0xE2E2E2, 0xE2E2E2], "{part:?}");
    }
    // a list that does not have the focus turns grey
    for part in [Common::ListRow, Common::CalendarDay] {
        assert_eq!(look(part, State::SELECTED), idle, "{part:?}");
        assert_eq!(look(part, State::SELECTED.with(State::EMPHASIZED)), on, "{part:?}");
    }
}

/// The table "Colours read on the host" of `ORIGEM-classic.md`: the middle of
/// the part and the middle of its top line.
#[test]
fn w10_controls_have_the_colours_read_on_the_host() {
    let c = Part::Common;
    let bar = |part| Part::Scroll { part, vertical: true };
    let button = [(State::NONE, 0xFDFDFD, 0xD0D0D0), (State::HOT, 0xE0EEF9, 0x0078D4), (State::PUSHED, 0xCCE4F7, 0x005499), (State::DEFAULT, 0xFDFDFD, 0x0078D4), (State::DISABLED, 0xF9F9F9, 0xE9E9E9)];
    let mark = [(State::NONE, 0xF3F3F3, 0x626262), (State::HOT, 0xEAEAEA, 0x626262), (State::PUSHED, 0xE2E2E2, 0xC3C3C3), (State::DISABLED, 0xF9F9F9, 0xC3C3C3)];
    let tool = [(State::HOT, 0xE5F3FF, 0xCCE8FF), (State::PUSHED, 0xCCE8FF, 0x99D1FF), (State::CHECKED, 0xCCE8FF, 0x99D1FF)];
    let head = [(State::NONE, 0xFFFFFF, 0xFFFFFF), (State::HOT, 0xD9EBF9, 0xD9EBF9), (State::PUSHED, 0xBCDCF4, 0xBCDCF4)];
    let tab = [(State::SELECTED, 0xF9F9F9, 0xE5E5E5)];
    let thumb = [(State::NONE, 0x007AD9, 0x007AD9), (State::HOT, 0x171717, 0x171717), (State::PUSHED, 0xCCCCCC, 0xCCCCCC)];
    // the corner of the frame that `check` reads is one of the quiet sides
    let text = [(State::NONE, 0xFFFFFF, 0xECECEC), (State::FOCUSED, 0xFFFFFF, 0xECECEC), (State::DISABLED, 0xF0F0F0, 0xECECEC)];
    let field = [(State::NONE, 0xFFFFFF, 0x8D8D8D), (State::FOCUSED, 0xFFFFFF, 0x0078D4), (State::DISABLED, 0xF0F0F0, 0xC8C8C8)];
    let one = |face, line| [(State::NONE, face, line)];
    let mut listed = Vec::new();
    let mut check = |part: Part, inset: i32, cases: &[(State, Rgb, Rgb)]| {
        for (s, face, line) in cases {
            let image = mine(&Classic::w10(), 60, 30, part, [0, 0, 60, 30], *s);
            assert_eq!((image.at(30, 14), image.at(30, inset)), (*face, *line), "{part:?} {s:?}");
            listed.extend([*face, *line]);
        }
    };
    check(Part::PushButton, 1, &button);
    check(Part::CheckBox, 0, &mark);
    check(c(Common::IconButton(IconButtonKind::Standard)), 0, &tool);
    check(c(Common::ColumnHeader(Place::Last)), 0, &head);
    check(c(Common::Tab(Place::Only)), 0, &tab);
    check(c(Common::SliderThumb), 0, &thumb);
    check(c(Common::Field { kind: FieldKind::Outlined, notch: None }), 0, &text);
    check(c(Common::Combo { kind: FieldKind::Outlined, notch: None }), 0, &field);
    check(c(Common::ListFrame), 0, &field);
    let list = [(State::NONE, 0xFDFDFD, 0xD2D2D2), (State::HOT, 0xE5F1FB, 0x0078D4), (State::OPEN, 0xCCE4F7, 0x005FB7), (State::DISABLED, 0xFAFAFA, 0xEAEAEA)];
    check(c(Common::Select { kind: FieldKind::Outlined, notch: None }), 0, &list);
    check(c(Common::TabPanel), 0, &one(0xF9F9F9, 0xE5E5E5));
    check(c(Common::Tooltip), 0, &one(0xF9F9F9, 0xE5E5E5));
    check(c(Common::StatusBar), 0, &one(0xF0F0F0, 0xD7D7D7));
    check(c(Common::Progress { value: 0 }), 0, &one(0xE6E6E6, 0xBCBCBC));
    check(c(Common::Progress { value: 1000 }), 1, &one(0x0F7B0F, 0x0F7B0F));
    check(Part::MenuItem, 0, &[(State::HOT, 0x95CDFB, 0x95CDFB)]);
    check(bar(ScrollPart::Track), 0, &one(0xF0F0F0, 0xF0F0F0));
    let text = include_str!("../ORIGEM-classic.md");
    for color in listed {
        assert!(text.contains(&format!("{color:06x}")), "{color:06x} is not in ORIGEM");
    }
}

/// At rest a thumb 2 wide and no arrows; with the pointer over any part of the
/// bar, 6 wide and arrows. Measured on the host (`ORIGEM-classic.md`).
#[test]
fn w10_scroll_bar_opens_with_the_pointer_over_it() {
    let theme = Classic::w10();
    let part = |part, state| mine(&theme, 17, 17, Part::Scroll { part, vertical: true }, [0, 0, 17, 17], state);
    let wide = |state| (0..17).filter(|x| part(ScrollPart::Thumb, state).at(*x, 8) == 0x858585).count();
    assert_eq!((wide(State::NONE), wide(State::NEAR)), (2, 6));
    for arrow in [ScrollPart::ArrowStart, ScrollPart::ArrowEnd] {
        assert_eq!(part(arrow, State::NONE).pixels, part(ScrollPart::Track, State::NONE).pixels);
        assert_ne!(part(arrow, State::NEAR).pixels, part(ScrollPart::Track, State::NEAR).pixels);
    }
    // the older bars do not change with the pointer
    for theme in [Classic::w9x(), Classic::w311()] {
        let part = |state| mine(&theme, 17, 17, Part::Scroll { part: ScrollPart::Thumb, vertical: true }, [0, 0, 17, 17], state);
        assert_eq!(part(State::NONE).pixels, part(State::NEAR).pixels);
    }
}

/// One line between two tabs, and one at each end of the row.
#[test]
fn w10_tabs_share_the_line_between_them() {
    let theme = Classic::w10();
    for chosen in 0..3 {
        let image = shot(90, 21, BACK, |t| {
            for i in 0..3 {
                let state = State::NONE.when(i == chosen, State::SELECTED).when(i == chosen + 1, State::AFTER_SELECTED);
                let x = i as i32 * 30;
                draw(&theme, t, Part::Common(Common::Tab(Place::of(i, 3))), [x, 0, x + 30, 21], state);
            }
        });
        let lines: Vec<i32> = (0..90).filter(|x| image.at(*x, 12) == 0xE5E5E5).collect();
        let after = |i: i32| if i as usize == chosen + 1 { 30 * i - 1 } else { 30 * i };
        assert_eq!(lines, [0, after(1), after(2), 89], "{chosen}");
    }
}

/// On a white pane and on the window, the four edges are seen.
#[test]
fn a_filled_card_is_a_whole_box() {
    for theme in [Classic::w9x(), Classic::w10()] {
        for back in [ColorRole::View, ColorRole::Window] {
            let back = theme.color(back);
            let s = part_shot(&theme, Part::Common(Common::Card(CardKind::Filled)), (40, 30), State::NONE, back);
            let (w, h) = (2 * MARGIN + 40, 2 * MARGIN + 30);
            let inside = s.at(w / 2, h / 2);
            for (x, y) in [(MARGIN, h / 2), (w / 2, MARGIN), (MARGIN + 38, h / 2), (w / 2, MARGIN + 28)] {
                let line = (0..2).map(|d| s.at(if x > w / 2 { x + d } else { x }, if y > h / 2 { y + d } else { y }));
                assert!(line.clone().any(|c| luma(back) - luma(c) >= 18 || luma(inside) - luma(c) >= 30), "{} {x},{y}", theme.name());
            }
        }
    }
}

#[test]
fn a_badge_shows_on_a_chosen_item() {
    for (theme, _, name) in looks() {
        let image = shot(60, 30, BACK, |t| {
            draw(&theme, t, Part::Common(Common::SideItem), [0, 0, 60, 30], State::SELECTED);
            draw(&theme, t, Part::Common(Common::Badge), [20, 8, 40, 22], State::NONE);
        });
        let beside = image.at(17, 15);
        assert!((20..40).any(|x| image.at(x, 15) != beside), "{name}");
    }
}

#[test]
fn an_error_can_be_read_on_a_window() {
    for (theme, _, name) in looks() {
        let (error, window) = (theme.color(ColorRole::Error), theme.color(ColorRole::Window));
        assert!((luma(error) - luma(window)).abs() > 110, "{name}");
    }
}

#[test]
fn bevels_grow_by_whole_pixels() {
    let parts = [
        Part::PushButton,
        Part::GroupBox,
        Part::FieldFrame,
        Part::Edge(Edge { outer: Bevel::Raised, inner: Bevel::Sunken, sides: Sides::ALL, fill: true }),
        Part::MenuPopup,
        Part::WindowBorder { kind: BorderKind::Fixed, width: 4 },
        Part::Common(Common::ColumnHeader(Place::Middle)),
        Part::Common(Common::TabPanel),
        Part::Common(Common::Tab(Place::Only)),
        Part::Common(Common::StatusBar),
        Part::Common(Common::IconButton(IconButtonKind::Standard)),
        Part::Common(Common::Dialog { foot: 0 }),
    ];
    let grow = |part: Part, n: i32| match part {
        Part::WindowBorder { kind, width } => Part::WindowBorder { kind, width: width * n },
        other => other,
    };
    for (theme, _, name) in &looks()[..2] {
        for n in [2, 3] {
            let big = scaled(theme.clone(), Scale::ratio(n as u32, 1));
            for part in parts {
                for s in [State::NONE, State::PUSHED, State::DEFAULT, State::SELECTED] {
                    let one = mine(theme, 40, 30, part, [4, 4, 34, 24], s);
                    let want = shot(40 * n, 30 * n, BACK, |t| {
                        for (i, p) in one.pixels.iter().enumerate() {
                            let (x, y) = (i as i32 % 40 * n, i as i32 / 40 * n);
                            t.fill([x, y, x + n, y + n], *p);
                        }
                    });
                    same(&mine(&big, 40 * n, 30 * n, grow(part, n), [4 * n, 4 * n, 34 * n, 24 * n], s), &want, &format!("{name} {part:?} {s:?} x{n}"));
                }
            }
        }
    }
}

#[test]
fn tokens_change_the_drawing() {
    let has = |theme: &Classic, part: Part, s: State, color: Rgb| mine(theme, 60, 30, part, [2, 2, 58, 28], s).pixels.contains(&color);
    const NEW: Rgb = 0x0021_4365;
    let with = |theme: &Classic, name: &str| {
        let mut theme = theme.clone();
        assert!(theme.set_token(name, Some(Value::Color(NEW))));
        theme
    };
    for (theme, _, name) in looks() {
        let accent = with(&theme, "uui.color.accent");
        for (part, s) in [
            (Common::Progress { value: 500 }, State::NONE),
            (Common::Badge, State::NONE),
            (Common::ProgressRing { value: 500 }, State::NONE),
            (Common::CalendarDay, State::DEFAULT),
        ] {
            assert!(has(&accent, Part::Common(part), s, NEW), "{name} {part:?}");
        }
        assert!(!has(&accent, Part::Common(Common::ListRow), State::SELECTED, NEW) || theme == Classic::w10(), "{name}: the accent is not the selection");
        let selection = with(&theme, "uui.color.selection");
        for part in [Part::Common(Common::ListRow), Part::Common(Common::SideItem), Part::MenuItem] {
            assert!(has(&selection, part, State::SELECTED, NEW), "{name} {part:?}");
            let on = with(&selection, "uui.color.on-selection");
            assert_eq!(rgb(on.label(part, State::SELECTED, on.default_colors()).color), NEW, "{name} {part:?}");
        }
        for (token, part) in [
            ("uui.color.line", Part::Common(Common::Divider)),
            ("uui.color.window", Part::DialogFace),
            ("uui.color.side-bar", Part::Common(Common::SideBar)),
            ("uui.color.view", Part::Common(Common::Tooltip)),
        ] {
            assert!(has(&with(&theme, token), part, State::NONE, NEW), "{name} {token}");
        }
        assert!(has(&with(&theme, "uui.color.error"), Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None }), State::ERROR, NEW));
        let text = with(&theme, "uui.color.text");
        assert_eq!(rgb(text.label(Part::PushButton, State::NONE, text.default_colors()).color), NEW, "{name}");
        // and back
        let mut undone = accent.clone();
        assert!(undone.set_token("uui.color.accent", None));
        assert_eq!(undone, theme, "{name}");
        let mut wide = theme.clone();
        assert!(wide.set_token("uui.size.check", Some(Value::Px(30))));
        assert_eq!(wide.preferred(Part::CheckBox), Some((30, 30)), "{name}");
    }
    let mut round = Classic::w10();
    assert!(round.set_token("uui.corner.button", Some(Value::Px(12))));
    let r = [0, 0, 40, 32];
    assert_ne!(mine(&round, 40, 32, Part::PushButton, r, State::NONE), mine(&Classic::w10(), 40, 32, Part::PushButton, r, State::NONE));
    for theme in [Classic::w311(), Classic::w10()] {
        let mut flat = theme.clone();
        assert!(flat.set_token("uui.effect.shadow", Some(Value::Number(0))));
        let below = |t: &Classic| mine(t, 40, 40, Part::MenuPopup, [4, 4, 30, 30], State::NONE).at(17, 30);
        assert_eq!(below(&flat), BACK);
        assert_ne!(below(&theme), BACK);
    }
}

#[test]
fn every_scale_paints_in_tiles_and_within_the_spill() {
    for scale in SCALES {
        for (theme, _, name) in looks() {
            let theme = scaled(theme, scale);
            let spill = scale.px(theme.spill());
            let (w, h) = (scale.px(60), scale.px(36));
            let r = [spill + 1, spill + 1, spill + 1 + w, spill + 1 + h];
            let size = (w + 2 * spill + 2, h + 2 * spill + 2);
            for part in every_part() {
                if matches!(part, Part::Common(c) if !theme.draws(c)) {
                    continue;
                }
                for s in [State::ACTIVE, State::ACTIVE.with(State::SELECTED).with(State::CHECKED).with(State::FOCUSED), State::ACTIVE.with(State::HOT)] {
                    let whole = assert_tiles_equal(size, (37, 29), &format!("{name} {part:?} {s:?} at {scale:?}"), |t| {
                        draw(&theme, t, part, r, s);
                    });
                    let edge = (0..size.0).flat_map(|x| [(x, 0), (x, size.1 - 1)]).chain((0..size.1).flat_map(|y| [(0, y), (size.0 - 1, y)]));
                    for (x, y) in edge {
                        assert_eq!(whole.at(x, y), uui_testkit::every::BACK, "{name} {part:?} at {scale:?} leaves its spill");
                    }
                }
            }
        }
    }
}

#[test]
fn clipped_tiles_equal_the_whole() {
    let (w, h) = (80, 56);
    let r = [9, 7, 71, 47];
    for (theme, _, name) in looks() {
        for part in every_part() {
            for s in STATES.map(|s| s.with(State::ACTIVE)) {
                if matches!(part, Part::Common(c) if !theme.draws(c)) {
                    continue;
                }
                let whole = assert_tiles_equal((w, h), (11, 13), &format!("{name} {part:?} {s:?}"), |t| {
                    draw(&theme, t, part, r, s);
                });
                // only floating surfaces paint outside their rectangle, and the focus of the buttons of 10/11
                let floating = matches!(
                    part,
                    Part::MenuPopup | Part::Common(Common::Dialog { .. } | Common::Tooltip | Common::Snackbar | Common::Card(_) | Common::LooseBar { .. } | Common::Gallery { open: true } | Common::Ribbon { over: true })
                )
                    // the line around the field of a box of 3.11 and 9x is outside it
                    || part == Part::Common(Common::ToolBox) && theme.reach(part) == 1 && (s.has(State::HOT) || s.has(State::OPEN) || s.has(State::PUSHED));
                if !floating && (theme.reach(part) == 0 || !s.has(State::FOCUSED)) {
                    let outside = (0..w * h).any(|i| {
                        let (x, y) = (i % w, i / w);
                        !(x >= r[0] && x < r[2] && y >= r[1] && y < r[3]) && whole.at(x, y) != uui_testkit::every::BACK
                    });
                    assert!(!outside, "{name} {part:?} paints outside");
                }
            }
        }
    }
}

fn luma(c: Rgb) -> i32 {
    (((c >> 16 & 0xFF) * 3 + (c >> 8 & 0xFF) * 6 + (c & 0xFF)) / 10) as i32
}

#[test]
fn labels_are_readable_on_their_parts() {
    let text = [
        Common::Button(ButtonKind::Filled),
        Common::Button(ButtonKind::Outlined),
        Common::Button(ButtonKind::Text),
        Common::Fab,
        Common::IconButton(IconButtonKind::Standard),
        Common::Tab(Place::Only),
        Common::Segment(Place::Middle),
        Common::Chip,
        Common::Badge,
        Common::ListRow,
        Common::SideItem,
        Common::RailItem,
        Common::NavigationItem,
        Common::ColumnHeader(Place::Middle),
        Common::Card(CardKind::Filled),
        Common::Tooltip,
        Common::Dialog { foot: 0 },
        Common::Snackbar,
        Common::ExpanderHeader,
        Common::Field { kind: FieldKind::Outlined, notch: None },
        Common::StatusBar,
        Common::CalendarDay,
        Common::TaskPaneHeader,
        Common::TaskPaneBody,
    ];
    for (theme, _, name) in looks() {
        for part in text.map(Part::Common).into_iter().chain([Part::MenuItem, Part::PushButton]) {
            for s in [State::NONE, State::HOT, State::PUSHED, State::SELECTED, State::CHECKED] {
                // a menu item needs the popup under it
                let got = shot(60, 40, BACK, |t| {
                    if part == Part::MenuItem {
                        draw(&theme, t, Part::MenuPopup, [0, 0, 60, 40], State::NONE);
                    }
                    draw(&theme, t, part, [4, 4, 56, 36], s);
                });
                // a text button and a tool button at rest show what is behind
                let back = got.at(14, 14);
                let back = if back == BACK { theme.color(ColorRole::Window) } else { back };
                let ink = rgb(theme.label(part, s, theme.default_colors()).color);
                assert!((luma(ink) - luma(back)).abs() > 70, "{name} {part:?} {s:?}: {ink:06X} on {back:06X}");
            }
        }
    }
}

/// The colours an app gives for a dark window.
fn dark() -> Classic {
    let mut theme = Classic::w10();
    for (name, color) in [("window", 0x20_2020), ("side-bar", 0x20_2020), ("view", 0x2B_2B2B), ("text", 0xFF_FFFF), ("text-disabled", 0x80_8080), ("line", 0x50_5050)] {
        assert!(theme.set_token(&format!("uui.color.{name}"), Some(Value::Color(color))));
    }
    theme
}

/// With dark colours, from tokens or from the table of the caller, every
/// control still stands out from the window and its text can be read.
#[test]
fn w10_follows_dark_colours() {
    let c = Part::Common;
    let mut table = Classic::w10().default_colors().to_vec();
    for (i, color) in [(4, 0x20_2020), (5, 0x2B_2B2B), (7, 0xFF_FFFF), (8, 0xFF_FFFF), (15, 0x20_2020), (18, 0xFF_FFFF)] {
        table[i] = color;
    }
    let (tuned, plain) = (dark(), Classic::w10());
    let states = [State::NONE, State::HOT, State::PUSHED, State::SELECTED, State::SELECTED.with(State::EMPHASIZED), State::CHECKED, State::OPEN];
    for (theme, colors) in [(&tuned, tuned.default_colors()), (&plain, table.as_slice())] {
        let back = 0x20_2020;
        let paint = |part, s| {
            shot(60, 30, back, |t| {
                theme.draw(t, part, [4, 2, 56, 28], s, colors);
            })
        };
        // what has a line or a face at rest
        for part in [
            Part::PushButton,
            Part::CheckBox,
            Part::RadioButton,
            Part::GroupBox,
            c(Common::Chip),
            c(Common::Segment(Place::Only)),
            c(Common::Switch { position: 0 }),
            c(Common::Field { kind: FieldKind::Outlined, notch: None }),
            c(Common::Select { kind: FieldKind::Outlined, notch: None }),
            c(Common::Card(CardKind::Filled)),
            c(Common::Progress { value: 0 }),
            c(Common::SliderTrack { value: 500 }),
        ] {
            let image = paint(part, State::NONE);
            let most = image.pixels.iter().map(|p| (luma(*p) - luma(back)).abs()).max().unwrap();
            assert!(most >= 20, "{part:?} is lost on a dark window: {most}");
        }
        for part in [
            Part::PushButton,
            Part::MenuItem,
            c(Common::Button(ButtonKind::Text)),
            c(Common::IconButton(IconButtonKind::Standard)),
            c(Common::Chip),
            c(Common::Tab(Place::Only)),
            c(Common::ListRow),
            c(Common::SideItem),
            c(Common::CalendarDay),
            c(Common::ColumnHeader(Place::Only)),
            c(Common::Card(CardKind::Filled)),
            c(Common::Select { kind: FieldKind::Outlined, notch: None }),
        ] {
            for s in states {
                let (face, ink) = (paint(part, s).at(30, 8), rgb(theme.label(part, s, colors).color));
                assert!((luma(ink) - luma(face)).abs() > 100, "{part:?} {s:?}: {ink:06X} on {face:06X}");
            }
        }
        // the frame has its own dark colours, w11/01 §4.0
        let title = c(Common::WindowBack { caption: 20, border: 1 });
        assert_eq!((paint(title, State::ACTIVE).at(30, 12), rgb(theme.label(title, State::ACTIVE, colors).color)), (0x20_2020, 0xFF_FFFF));
        assert!(paint(Part::CaptionButton(CaptionButton::Close), State::ACTIVE).pixels.contains(&0xFF_FFFF));
    }
    assert!(luma(tuned.color(ColorRole::Link)) > 140 && luma(tuned.color(ColorRole::Error)) > 90);
}

/// A light colour of the app for the contents washes the accent, and the
/// default colours give what was read on the host.
#[test]
fn w10_washes_go_towards_the_contents() {
    let row = |theme: &Classic| mine(theme, 40, 20, Part::Common(Common::ListRow), [0, 0, 40, 20], State::HOT).at(20, 10);
    let mut cream = Classic::w10();
    assert!(cream.set_token("uui.color.view", Some(Value::Color(0xFF_F4D8))));
    assert_eq!(row(&Classic::w10()), 0xE5F3FF);
    let got = row(&cream);
    assert!(got >> 16 > (got & 0xFF), "{got:06X} is not a shade of the cream");
}

// ----- sheets -----

/// Blocks for letters: the sheets have no font.
fn words(t: &mut dyn Target, x: i32, y: i32, text: &str, color: Rgb) {
    for (i, c) in text.chars().enumerate() {
        if c != ' ' {
            let x = x + i as i32 * 5;
            t.fill([x, y - 3, x + 4, y + 3], color);
        }
    }
}

struct Sheet<'a> {
    /// At its scale; the places on the sheet are in logical pixels.
    theme: Classic,
    t: &'a mut dyn Target,
}

impl Sheet<'_> {
    fn part(&mut self, part: Part, r: Rect, s: State) {
        let (part, s) = match part {
            Part::Common(c) if !self.theme.draws(c) => nearest(part, s).unwrap(),
            _ => (part, s),
        };
        let r = self.at(r);
        draw(&self.theme, self.t, part, r, s);
    }

    fn at(&self, r: Rect) -> Rect {
        r.map(|v| self.theme.tuning().scale.px(v))
    }

    fn labelled(&mut self, part: Part, r: Rect, s: State, text: &str) {
        self.part(part, r, s);
        let look = self.theme.label(part, s, self.theme.default_colors());
        let c = self.theme.content(part, self.at(r), s);
        let x = (c[0] + c[2] - text.len() as i32 * 5) / 2;
        let y = (c[1] + c[3]) / 2;
        if let Some(light) = look.emboss {
            words(self.t, x + 1, y + 1, text, rgb(light));
        }
        words(self.t, x, y, text, rgb(look.color));
    }
}

const COLUMNS: [State; 6] = [
    State::NONE,
    State::HOT,
    State::PUSHED,
    State::FOCUSED,
    State::SELECTED,
    State::DISABLED,
];

fn controls(sheet: &mut Sheet<'_>) {
    let theme = sheet.theme.clone();
    let height = theme.size(Size::Button);
    let mut y = 8;
    let at = |col: usize, y: i32, w: i32, h: i32| {
        let x = 10 + col as i32 * 124;
        [x, y, x + w, y + h]
    };
    // buttons
    for kind in [ButtonKind::Standard, ButtonKind::Elevated, ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined, ButtonKind::Text] {
        for (i, s) in COLUMNS.into_iter().enumerate() {
            let s = if s == State::SELECTED { State::DEFAULT } else { s };
            sheet.labelled(Part::Common(Common::Button(kind)), at(i, y, 90, height), s, "Button");
        }
        y += height + 6;
    }
    // tool buttons, chips, segments
    for (i, s) in COLUMNS.into_iter().enumerate() {
        let b = theme.size(Size::IconButton);
        let r = at(i, y, b, b);
        sheet.labelled(Part::Common(Common::IconButton(IconButtonKind::Standard)), r, s, "I");
        let r = [r[0] + b + 4, y + 2, r[0] + b + 40, y + 2 + theme.size(Size::Chip)];
        sheet.labelled(Part::Common(Common::Chip), r, if s == State::SELECTED { State::CHECKED } else { s }, "Chip");
        let r = [r[2] + 3, r[1], r[2] + 37, r[3]];
        sheet.labelled(Part::Common(Common::Segment(Place::Only)), r, s, "Seg");
    }
    y += theme.size(Size::IconButton) + 8;
    // check, radio, switch, unchecked and checked
    let side = theme.size(Size::Check);
    for (i, s) in COLUMNS.into_iter().enumerate() {
        let s = if s == State::SELECTED { State::CHECKED } else { s };
        let mut x = at(i, y, 0, 0)[0];
        for (part, s) in [
            (Part::CheckBox, s),
            (Part::CheckBox, s.with(State::CHECKED)),
            (Part::CheckBox, s.with(State::MIXED)),
            (Part::RadioButton, s),
            (Part::RadioButton, s.with(State::CHECKED)),
        ] {
            sheet.part(part, [x, y, x + side, y + side], s);
            if s.has(State::FOCUSED) {
                // the component puts the dots around the label
                sheet.part(Part::FocusRect, [x - 2, y - 2, x + side + 2, y + side + 2], State::NONE);
            }
            x += side + 4;
        }
        let (w, h) = (theme.size(Size::SwitchWidth), theme.size(Size::SwitchHeight));
        for (k, position) in [0, 1000].into_iter().enumerate() {
            let x = at(i, y, 0, 0)[0] + k as i32 * (w + 8);
            sheet.part(Part::Common(Common::Switch { position }), [x, y + side + 7, x + w, y + side + 7 + h], s.without(State::CHECKED));
        }
    }
    y += side + 13 + theme.size(Size::SwitchHeight);
    // fields and drop button
    for (i, s) in [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::ERROR, State::DISABLED].into_iter().enumerate() {
        let mut r = at(i, y, 112, theme.size(Size::Field));
        let flat = theme.era() == uui_theme_era::ClassicEra::W10;
        let mut part = Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None });
        if flat {
            // a number, and then a combo box in what is left
            let number = [r[0], r[1], r[0] + 54, r[3]];
            sheet.part(part, number, s);
            let half = (r[3] - r[1] - 2) / 2;
            for up in [true, false] {
                let y = if up { r[1] + 1 } else { r[3] - 1 - half };
                sheet.part(Part::Common(Common::SpinButton { up }), [number[2] - 18, y, number[2] - 1, y + half], s);
            }
            part = Part::Common(Common::Combo { kind: FieldKind::Outlined, notch: None });
            r[0] += 58;
        }
        sheet.part(part, r, s);
        let ink = rgb(theme.label(part, s, theme.default_colors()).color);
        let b = sheet.at(r);
        words(sheet.t, b[0] + 5, (b[1] + b[3]) / 2, "Text", ink);
        let inset = if flat { 1 } else { theme.content(part, r, s)[0] - r[0] };
        let width = if flat { 16 } else { 18 };
        sheet.part(Part::DropButton, [r[2] - width - inset, r[1] + inset, r[2] - inset, r[3] - inset], s);
    }
    y += theme.size(Size::Field) + 10;
    // slider, progress, rings
    for (i, s) in [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::NONE, State::DISABLED].into_iter().enumerate() {
        let track = at(i, y, 112, theme.size(Size::SliderTrack));
        sheet.part(Part::Common(Common::SliderTrack { value: 400 }), track, s);
        let (w, h) = (theme.size(Size::SliderThumb), theme.size(Size::SliderThumbHeight));
        let (x, top) = (track[0] + 40, (track[1] + track[3] - h).div_euclid(2));
        sheet.part(Part::Common(Common::SliderThumb), [x, top, x + w, top + h], s);
        let bar = at(i, y + 34, 112, theme.size(Size::Progress));
        let part = if i == 4 { Common::ProgressBusy { clock: 1024 } } else { Common::Progress { value: 650 } };
        sheet.part(Part::Common(part), bar, s);
        let x = at(i, y + 48, 0, 0)[0];
        sheet.part(Part::Common(Common::ProgressRing { value: 700 }), [x, y + 54, x + 28, y + 82], s);
        sheet.part(Part::Common(Common::ProgressRingBusy { clock: 320 }), [x + 34, y + 54, x + 62, y + 82], s);
        sheet.part(Part::Common(Common::Badge), [x + 68, y + 58, x + 86, y + 74], s);
        sheet.part(Part::Common(Common::TreeToggle), [x + 88, y + 56, x + 99, y + 76], s);
        sheet.part(Part::Common(Common::TreeToggle), [x + 101, y + 56, x + 112, y + 76], s.with(State::OPEN));
    }
    y += 90;
    // tabs over their panel
    sheet.part(Part::Common(Common::TabStrip), [10, y, 750, y + theme.size(Size::Tab)], State::NONE);
    sheet.part(Part::Common(Common::TabPanel), [10, y + theme.size(Size::Tab), 750, y + theme.size(Size::Tab) + 22], State::NONE);
    for (i, s) in COLUMNS.into_iter().enumerate() {
        let x = 12 + i as i32 * 70;
        sheet.labelled(Part::Common(Common::Tab(Place::Only)), [x, y, x + 66, y + theme.size(Size::Tab)], s, "Tab");
    }
    y += theme.size(Size::Tab) + 30;
    // rows: list, side, rail, header, calendar
    for (part, h) in [
        (Common::ListRow, theme.size(Size::Row)),
        (Common::SideItem, theme.size(Size::SideItem)),
        (Common::RailItem, 34),
        (Common::ColumnHeader(Place::Middle), theme.size(Size::ColumnHeader)),
        (Common::CalendarDay, theme.size(Size::CalendarDay)),
        (Common::ExpanderHeader, theme.size(Size::ColumnHeader) + 4),
        (Common::TaskPaneHeader, theme.size(Size::ColumnHeader) + 4),
    ] {
        for (i, s) in COLUMNS.into_iter().enumerate() {
            sheet.labelled(Part::Common(part), at(i, y, 112, h), s, "Item");
        }
        y += h + 4;
    }
    // menu bar, popup and floating surfaces
    let bar = theme.size(Size::MenuBar);
    sheet.part(Part::MenuBar, [10, y, 374, y + bar], State::NONE);
    for (i, s) in [State::NONE, State::HOT, State::SELECTED, State::DISABLED].into_iter().enumerate() {
        let x = 14 + i as i32 * 52;
        let (part, s) = if theme.draws(Common::MenuTitle) {
            (Part::Common(Common::MenuTitle), if s == State::SELECTED { State::OPEN } else { s })
        } else {
            (Part::MenuItem, s)
        };
        sheet.labelled(part, [x, y + 1, x + 48, y + bar - 1], s, "Menu");
    }
    let item = theme.size(Size::MenuItem);
    let top = y + bar + 4;
    let popup = [14, top, 164, top + 4 * item + theme.size(Size::MenuSeparator) + 8];
    sheet.part(Part::MenuPopup, popup, State::NONE);
    let mut iy = top + 4;
    for (i, s) in [State::NONE, State::SELECTED, State::DISABLED, State::NONE].into_iter().enumerate() {
        if i == 3 {
            sheet.part(Part::MenuSeparator, [18, iy, 160, iy + theme.size(Size::MenuSeparator)], State::NONE);
            iy += theme.size(Size::MenuSeparator);
        }
        sheet.labelled(Part::MenuItem, [18, iy, 160, iy + item], s, "Item");
        sheet.part(Part::MenuCheck, [20, iy, 34, iy + item], s);
        sheet.part(Part::MenuArrow, [146, iy, 158, iy + item], s);
        iy += item;
    }
    sheet.labelled(Part::Common(Common::Tooltip), [180, top, 270, top + 24], State::NONE, "Tooltip");
    sheet.labelled(Part::Common(Common::Snackbar), [180, top + 34, 370, top + 68], State::NONE, "Snackbar");
    sheet.labelled(Part::Common(Common::Dialog { foot: 0 }), [390, y, 500, y + 70], State::NONE, "Dialog");
    for (i, (kind, s)) in [(CardKind::Filled, State::NONE), (CardKind::Elevated, State::NONE), (CardKind::Outlined, State::SELECTED)].into_iter().enumerate() {
        let x = 510 + i as i32 * 80;
        sheet.labelled(Part::Common(Common::Card(kind)), [x, y, x + 72, y + 70], s, "Card");
    }
    sheet.part(Part::GroupBox, [390, y + 80, 500, y + 130], State::NONE);
    sheet.part(Part::Common(Common::ExpanderBody), [510, y + 80, 590, y + 130], State::NONE);
    sheet.part(Part::Common(Common::TaskPaneBody), [600, y + 80, 660, y + 130], State::NONE);
    sheet.part(Part::Edge(Edge { outer: Bevel::Sunken, inner: Bevel::Raised, sides: Sides::ALL, fill: true }), [670, y + 80, 705, y + 130], State::NONE);
    sheet.part(Part::Edge(Edge { outer: Bevel::Raised, inner: Bevel::Raised, sides: Sides::ALL, fill: true }), [712, y + 80, 747, y + 130], State::NONE);
    y += 140.max(popup[3] - y + 10);
    // bars and dividers
    sheet.part(Part::Common(Common::ToolBar), [10, y, 250, y + theme.size(Size::ToolBar)], State::NONE);
    for (i, s) in [State::NONE, State::HOT, State::PUSHED, State::CHECKED].into_iter().enumerate() {
        let x = 20 + i as i32 * 36;
        let b = theme.size(Size::IconButton).min(theme.size(Size::ToolBar) - 4);
        sheet.labelled(Part::Common(Common::IconButton(IconButtonKind::Standard)), [x, y + 2, x + b, y + 2 + b], s, "I");
    }
    sheet.part(Part::Common(Common::Divider), [170, y + 2, 178, y + 20], State::NONE);
    sheet.labelled(Part::Common(Common::StatusBar), [260, y, 500, y + theme.size(Size::StatusBar)], State::NONE, "Status");
    sheet.labelled(Part::Common(Common::NavigationBar), [510, y, 750, y + 34], State::NONE, "Navigation");
    sheet.part(Part::Common(Common::Divider), [260, y + 34, 500, y + 40], State::NONE);
    y += theme.size(Size::ToolBar) + 10;
    // scroll bars: normal, pressed arrow and track, disabled
    let thick = theme.size(Size::ScrollBar);
    let arrow = theme.preferred(Part::Scroll { part: ScrollPart::ArrowStart, vertical: false }).unwrap().0;
    for (i, (arrow_state, track_state)) in [(State::NONE, State::NONE), (State::PUSHED, State::PUSHED), (State::DISABLED, State::DISABLED)].into_iter().enumerate() {
        let x = 10 + i as i32 * 250;
        let part = |part| Part::Scroll { part, vertical: false };
        sheet.part(part(ScrollPart::Track), [x + arrow, y, x + 220 - arrow, y + thick], track_state);
        if track_state != State::DISABLED {
            sheet.part(part(ScrollPart::Thumb), [x + 60, y, x + 100, y + thick], State::NONE.when(i == 1, State::NEAR));
        }
        sheet.part(part(ScrollPart::ArrowStart), [x, y, x + arrow, y + thick], arrow_state);
        sheet.part(part(ScrollPart::ArrowEnd), [x + 220 - arrow, y, x + 220, y + thick], arrow_state);
        sheet.part(Part::SizeGrip, [x + 222, y, x + 222 + thick, y + thick], State::NONE);
    }
}

#[test]
fn control_sheets() {
    for (theme, _, name) in looks() {
        let back = theme.color(ColorRole::Window);
        let image = shot(760, 830, back, |t| controls(&mut Sheet { theme: theme.clone(), t }));
        check(env!("CARGO_MANIFEST_DIR"), &format!("classic-{name}-controls"), &image);
        if theme == Classic::w10() {
            for percent in [150, 200] {
                let theme = scaled(theme.clone(), Scale::ratio(percent, 100));
                let k = theme.tuning().scale;
                let image = shot(k.px(760), k.px(830), back, |t| controls(&mut Sheet { theme: theme.clone(), t }));
                check(env!("CARGO_MANIFEST_DIR"), &format!("classic-{name}-controls-{percent}"), &image);
            }
        }
    }
}

/// One window with its title and caption buttons.
fn window(sheet: &mut Sheet<'_>, r: Rect, active: State, states: [State; 3], restore: bool) {
    let theme = sheet.theme.clone();
    let shape = theme.caption();
    let back = Common::WindowBack { caption: shape.height, border: shape.border };
    sheet.part(Part::Common(back), r, active);
    let band = [r[0] + shape.border, r[1] + shape.border, r[2] - shape.border, r[1] + shape.border + shape.height];
    sheet.t.fill([band[0], band[3], band[2], r[3] - shape.border], theme.color(ColorRole::Window));
    sheet.part(Part::Caption, band, active);
    let ink = rgb(theme.label(Part::Caption, active, theme.default_colors()).color);
    let title = "Window title";
    let middle = (band[1] + band[3]) / 2;
    let x = if shape.centre_title {
        (r[0] + r[2] - title.len() as i32 * 5) / 2
    } else {
        band[0] + if shape.icon { 22 } else { 6 }
    };
    words(sheet.t, x, middle, title, ink);
    let top = match shape.align {
        CaptionAlign::Centre | CaptionAlign::Top => band[1] + (shape.height - shape.button_height) / 2,
        _ => band[1],
    };
    let mut order: Vec<CaptionButton> = shape.order.to_vec();
    if restore && let Some(b) = order.iter_mut().find(|b| **b == CaptionButton::Maximize) {
        *b = CaptionButton::Restore;
    }
    let n = order.len();
    let mut right = band[2] - shape.margin;
    for (i, b) in order.into_iter().enumerate().rev() {
        let w = if b == CaptionButton::Close { shape.close_width } else { shape.width };
        let part = Part::Common(Common::CaptionButton(b, Place::of(i, n)));
        sheet.part(part, [right - w, top, right, top + shape.button_height], active.with(states[i]));
        right -= w + shape.gap;
    }
    if shape.system_box {
        let part = Part::Common(Common::CaptionButton(CaptionButton::SystemMenu, Place::Only));
        sheet.part(part, [band[0], top, band[0] + shape.width, top + shape.button_height], active.with(states[0]));
    }
}

#[test]
fn window_sheets() {
    for (theme, _, name) in looks() {
        let image = shot(760, 440, 0x005A7A9A, |t| {
            let mut sheet = Sheet { theme: theme.clone(), t };
            let cases = [
                [State::NONE; 3],
                [State::HOT, State::NONE, State::NONE],
                [State::NONE, State::HOT, State::NONE],
                [State::NONE, State::NONE, State::HOT],
                [State::PUSHED, State::NONE, State::NONE],
                [State::NONE, State::PUSHED, State::NONE],
                [State::NONE, State::NONE, State::PUSHED],
                [State::DISABLED; 3],
            ];
            for (i, states) in cases.into_iter().enumerate() {
                let (col, row) = (i as i32 % 2, i as i32 / 2);
                let (x, y) = (12 + col * 376, 10 + row * 72);
                window(&mut sheet, [x, y, x + 360, y + 62], State::ACTIVE, states, false);
            }
            window(&mut sheet, [12, 298, 372, 360], State::NONE, [State::NONE; 3], false);
            window(&mut sheet, [388, 298, 748, 360], State::NONE, [State::HOT; 3], true);
            window(&mut sheet, [12, 370, 372, 432], State::ACTIVE, [State::NONE; 3], true);
            // the borders a personality asks for
            for (i, kind) in [BorderKind::Sizing, BorderKind::Fixed, BorderKind::Dialog, BorderKind::Thin].into_iter().enumerate() {
                let x = 388 + i as i32 * 92;
                let width = if kind == BorderKind::Thin { 1 } else { theme.caption().border.max(4) };
                sheet.t.fill([x, 370, x + 84, 432], theme.color(ColorRole::Window));
                sheet.part(Part::WindowBorder { kind, width }, [x, 370, x + 84, 432], State::ACTIVE);
            }
        });
        check(env!("CARGO_MANIFEST_DIR"), &format!("classic-{name}-windows"), &image);
    }
}

/// The last column header has nothing to be divided from, its title has the
/// weight of the theme, and without a surface of the reverse colour the action
/// of a snackbar has the colour of its message.
#[test]
fn headers_and_the_action_of_a_snackbar() {
    for mut theme in [Classic::w311(), Classic::w9x(), Classic::w10()] {
        // the bevel of 3.11 and 9x is whole in every one
        assert_last_header(&theme, theme == Classic::w10());
        assert_eq!(theme.header_text(), TextRole::Body);
        for text in [None, Some(Value::Color(0x0012_3456))] {
            assert!(theme.set_token("uui.color.text", text));
            let message = theme.label(Part::Common(Common::Snackbar), State::ACTIVE, theme.default_colors()).color;
            assert_eq!(theme.color(ColorRole::InverseLink), rgb(message), "{} {text:?}", theme.name());
        }
    }
}

/// The text box of version 6: light sides, and a line at the foot that is twice
/// as thick with the focus. The line keeps out of the way of a combo box.
#[test]
fn w10_text_box_has_its_line_at_the_foot() {
    for (num, den) in [(1, 1), (3, 2), (2, 1)] {
        let mut theme = Classic::w10();
        theme.set_scale(Scale::ratio(num, den));
        let (one, w, h) = (Scale::ratio(num, den).stroke(1), 60 * num as i32 / den as i32, 23 * num as i32 / den as i32);
        for (state, foot, lines) in [(State::NONE, 0x838383, 1), (State::HOT, 0x838383, 1), (State::FOCUSED, 0x0067C0, 2), (State::DISABLED, 0xEDEDED, 1)] {
            let thick = one * lines;
            let out = mine(&theme, w, h, Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None }), [0, 0, w, h], state);
            let column: Vec<Rgb> = (0..h).map(|y| out.at(w / 2, y)).collect();
            assert!(column[..one as usize].iter().all(|p| *p == 0xECECEC), "{state:?}");
            assert!(column[(h - thick) as usize..].iter().all(|p| *p == foot), "{state:?} {column:06X?}");
            assert_ne!(column[(h - thick - 1) as usize], foot);
            // nothing inside goes over the line
            let part = Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None });
            assert_eq!(theme.content(part, [0, 0, w, h], state), [one, one, w - one, h - thick]);
            assert_eq!(out.at(0, h / 2), 0xECECEC);
            assert_eq!(out.at(w - 1, h / 2), 0xECECEC);
        }
    }
}

/// The ring of 3.11 and 9x is twelve blocks: the same on both sides, one more for each twelfth, and a turn that ends where it began.
#[test]
fn a_ring_is_twelve_blocks() {
    for theme in [Classic::w311(), Classic::w9x()] {
        for side in [22, 23, 24, 33, 48, 96] {
            let ring = |part| mine(&theme, side, side, Part::Common(part), [0, 0, side, side], State::NONE);
            let accent = theme.color(ColorRole::Accent);
            let lit = |s: &Shot| s.pixels.iter().filter(|p| **p == accent).count();
            let full = ring(Common::ProgressRing { value: 1000 });
            for (x, y) in (0..side).flat_map(|y| (0..side).map(move |x| (x, y))) {
                let p = full.at(x, y);
                assert!(p == BACK || p == accent);
                assert_eq!([full.at(side - 1 - x, y), full.at(x, side - 1 - y), full.at(y, x)], [p; 3], "{side}: {x},{y}");
            }
            let steps: Vec<usize> = (0..=12).map(|n| lit(&ring(Common::ProgressRing { value: (n * 1000 / 12) as u16 }))).collect();
            assert!(steps[0] == 0 && steps.windows(2).all(|w| w[0] < w[1]) && steps[12] == lit(&full), "{side}: {steps:?}");
            // begun and not yet done are seen
            assert!(lit(&ring(Common::ProgressRing { value: 1 })) > 0 && lit(&ring(Common::ProgressRing { value: 999 })) < steps[12]);
            let busy = |clock| ring(Common::ProgressRingBusy { clock }).pixels;
            assert!(busy(50) == busy(1250) && busy(50) != busy(150));
        }
    }
}

/// The measures of the ribbon and of the movable toolbars (`docs/ribbon.md` §3).
#[test]
fn measures_of_the_tools() {
    let old = uui_theme::ToolShape {
        bar_pad: [4, 2, 2, 2],
        dock_pad: [0; 4],
        bar_gap: 0,
        gap: 0,
        handle: [6, 22, 3],
        separator: [6, 22],
        arrow: 11,
        box_end: 4,
        loose_border: 4,
        loose_pad: [2, 3, 2, 2],
        loose_close: [16, 16],
        gallery_pad: 3,
        menus_in_bar: true,
        solid_arrow: true,
        ..uui_theme::ToolShape::BASE
    };
    assert_eq!(Classic::w311().tools(), old);
    assert_eq!(Classic::w9x().tools(), uui_theme::ToolShape { loose_close: [11, 13], ..old });
    assert_eq!(Classic::w10().tools(), uui_theme::ToolShape { dock_pad: [2; 4], ..uui_theme::ToolShape::BASE });
}

#[test]
fn the_tools_in_every_state() {
    let dir = env!("CARGO_MANIFEST_DIR");
    for (theme, _, name) in looks() {
        check(dir, &format!("classic-{name}-tools"), &uui_testkit::tools::sheet(&theme));
    }
    check(dir, "classic-w10-tools-dark", &uui_testkit::tools::sheet(&dark()));
}

/// The chosen tab and what it opens are one surface.
#[test]
fn the_tab_and_the_ribbon_are_one() {
    for (theme, _, _) in looks() {
        uui_testkit::tools::assert_seam(&theme);
    }
    uui_testkit::tools::assert_seam(&dark());
}

/// White, face, shade, black and navy.
const INKS: [(u32, char); 5] = [(0x00FF_FFFF, 'w'), (0x00C0_C0C0, 'f'), (0x0080_8080, 's'), (0, 'k'), (0x0000_0080, 'n')];

/// Paints parts of 3.11 or 9x over the face, and reads `r` as letters.
fn relief(theme: &Classic, parts: &[(Common, Rect, State)], size: (i32, i32), r: Rect) -> Vec<String> {
    let image = shot(size.0, size.1, 0x00C0_C0C0, |t| {
        for (part, at, s) in parts {
            draw(theme, t, Part::Common(*part), *at, *s);
        }
    });
    uui_testkit::tools::letters(&image, r, &INKS)
}

const TOOL: Common = Common::Tool { place: Place::Only, column: false };

/// The relief of 3.11 and 9x as it was measured on the two captures of Word 97 (`docs/ribbon.md` §3), pixel by pixel.
#[test]
fn the_bar_and_its_handle_are_as_measured() {
    for theme in [Classic::w311(), Classic::w9x()] {
        // a bar of 26 with its handle of 6 by 22, 3 after its own line
        let parts = [(Common::MovableBar { whole: false }, [0, 0, 16, 26], State::NONE), (Common::ToolHandle, [4, 2, 10, 24], State::NONE)];
        let mut want = vec!["wwwwwwwwwwwwwwws"];
        want.push("wffffffffffffffs");
        // the light goes on over the face at the top, and the shade at the bottom
        want.push("wfffwwswwsfffffs");
        want.extend(["wfffwfswfsfffffs"; 20]);
        want.push("wfffwsswssfffffs");
        want.push("wffffffffffffffs");
        want.push("ssssssssssssssss");
        assert_eq!(relief(&theme, &parts, (16, 26), [0, 0, 16, 26]), want, "{:?}", theme.era());
    }
}

#[test]
fn a_tool_is_flat_and_sunken_over_a_pattern_when_on() {
    for theme in [Classic::w311(), Classic::w9x()] {
        let tool = |s| relief(&theme, &[(TOOL, [0, 0, 23, 22], s)], (23, 22), [0, 0, 23, 22]);
        assert_eq!(tool(State::NONE), ["fffffffffffffffffffffff"; 22]);
        // on: the light wins the corners it shares, and light and face take turns
        let mut want = vec!["ssssssssssssssssssssssw"];
        for _ in 0..10 {
            want.push("sfwfwfwfwfwfwfwfwfwfwfw");
            want.push("swfwfwfwfwfwfwfwfwfwfww");
        }
        want.push("wwwwwwwwwwwwwwwwwwwwwww");
        assert_eq!(tool(State::CHECKED), want);
        assert_eq!(tool(State::SELECTED), want);
        // held: the same lines, with nothing inside
        let mut held = vec!["ssssssssssssssssssssssw"];
        held.extend(["sfffffffffffffffffffffw"; 20]);
        held.push("wwwwwwwwwwwwwwwwwwwwwww");
        assert_eq!(tool(State::PUSHED), held);
        // under the pointer, ours: raised by one, the shade winning the corners
        let mut hot = vec!["wwwwwwwwwwwwwwwwwwwwwws"];
        hot.extend(["wfffffffffffffffffffffs"; 20]);
        hot.push("sssssssssssssssssssssss");
        assert_eq!(tool(State::HOT), hot);
        // what is held or on moves its contents 1 down and 1 to the end
        for s in [State::PUSHED, State::CHECKED] {
            assert_eq!(theme.content(Part::Common(TOOL), [0, 0, 23, 22], s), [1, 1, 24, 23]);
        }
        assert_eq!(theme.content(Part::Common(TOOL), [0, 0, 23, 22], State::HOT), [0, 0, 23, 22]);
    }
}

#[test]
fn the_separator_and_the_box_are_as_measured() {
    for theme in [Classic::w311(), Classic::w9x()] {
        // shade and light, with 2 on each side
        let got = relief(&theme, &[(Common::ToolSeparator, [0, 0, 6, 22], State::NONE)], (6, 22), [0, 0, 6, 22]);
        assert_eq!(got, ["ffswff"; 22]);
        // a white field of 15, 3 from the top, and in it an arrow of 5 by 3 in a face of 9
        let got = relief(&theme, &[(Common::ToolBox, [0, 0, 16, 22], State::NONE)], (16, 22), [0, 0, 16, 22]);
        let mut want = vec!["ffffffffffffffff"; 3];
        want.push("wwwwwwwwwwwwwwww");
        want.extend(["wwwwwwfffffffffw"; 5]);
        want.push("wwwwwwffkkkkkffw");
        want.push("wwwwwwfffkkkfffw");
        want.push("wwwwwwffffkffffw");
        want.extend(["wwwwwwfffffffffw"; 5]);
        want.push("wwwwwwwwwwwwwwww");
        want.extend(["ffffffffffffffff"; 4]);
        assert_eq!(got, want);
        assert_eq!(theme.content(Part::Common(Common::ToolBox), [0, 0, 80, 22], State::NONE), [3, 3, 69, 18]);
        // disabled, ours: a white line where the field ends, and the face in it
        let got = relief(&theme, &[(Common::ToolBox, [0, 0, 16, 22], State::DISABLED)], (16, 22), [0, 0, 16, 22]);
        assert_eq!([got[2].as_str(), got[3].as_str(), got[4].as_str(), got[17].as_str(), got[18].as_str()], ["ffffffffffffffff", "wwwwwwwwwwwwwwww", "wffffffffffffffw", "wwwwwwwwwwwwwwww", "ffffffffffffffff"]);
    }
}

#[test]
fn the_frames_of_a_loose_bar_are_as_measured() {
    let title = |theme: &Classic| theme.size(Size::LooseTitle);
    let paint = |theme: &Classic, r| relief(theme, &[(Common::LooseBar { title: title(theme) }, [0, 0, 60, 50], State::NONE)], (60, 50), r);
    // 9x: face and black outside, light and shade inside
    let theme = Classic::w9x();
    assert_eq!(paint(&theme, [0, 0, 8, 5]), ["ffffffff", "fwwwwwww", "fwffffff", "fwffffff", "fwffnnnn"]);
    assert_eq!(paint(&theme, [52, 0, 60, 5]), ["fffffffk", "wwwwwwsk", "ffffffsk", "ffffffsk", "nnnnffsk"]);
    assert_eq!(paint(&theme, [0, 47, 8, 50]), ["fwffffff", "fsssssss", "kkkkkkkk"]);
    // 3.11: black, face of 2 and black, with the marks at 22 from the corners
    let theme = Classic::w311();
    let top = paint(&theme, [0, 0, 26, 5]);
    assert_eq!(top, ["kkkkkkkkkkkkkkkkkkkkkkkkkk", "kfffffffffffffffffffffkfff", "kfffffffffffffffffffffkfff", "kffkkkkkkkkkkkkkkkkkkkkkkk", "kffknnnnnnnnnnnnnnnnnnnnnn"]);
    // the mark is just past the title, which ends at 22
    assert_eq!(paint(&theme, [0, 21, 5, 24]), ["kffkn", "kkkkf", "kffkf"]);
    // the other two corners have theirs too
    assert_eq!(paint(&theme, [37, 46, 38, 50]), ["k", "k", "k", "k"]);
    assert_eq!(paint(&theme, [55, 27, 60, 28]), ["fkkkk"]);
}

/// Every pixel the old systems paint in a ribbon is one of the sixteen colours, on a screen of any number of them.
#[test]
fn the_tools_of_the_old_systems_have_the_sixteen_colours() {
    const SIXTEEN: [u32; 16] = [0, 0x80_0000, 0x00_8000, 0x80_8000, 0x00_0080, 0x80_0080, 0x00_8080, 0xC0_C0C0, 0x80_8080, 0xFF_0000, 0x00_FF00, 0xFF_FF00, 0x00_00FF, 0xFF_00FF, 0x00_FFFF, 0xFF_FFFF];
    let tools = |p: &Part| {
        matches!(p, Part::Common(Common::Ribbon { .. } | Common::Tool { .. } | Common::ToolBox | Common::ToolSeparator | Common::ToolHandle | Common::ToolDock { .. } | Common::MovableBar { .. } | Common::LooseBar { .. } | Common::LooseClose | Common::Gallery { .. } | Common::GalleryTile))
    };
    for mut theme in [Classic::w311(), Classic::w9x()] {
        for screen in [ScreenColors::C256, ScreenColors::C16] {
            theme.set_screen(screen);
            for part in every_part().into_iter().filter(tools) {
                for s in STATES {
                    let image = shot(64, 48, 0x00C0_C0C0, |t| _ = draw(&theme, t, part, [4, 4, 60, 44], s));
                    assert!(image.pixels.iter().all(|c| SIXTEEN.contains(c)), "{part:?} {s:?}");
                }
            }
            let inks = theme.drawing(TOOL, State::NONE);
            assert_eq!((inks.line, inks.accent, inks.fill, inks.paper, inks.bright), (0, 0x00_0080, Some(0x00_FFFF), Some(0xFF_FFFF), Some(0xFF_FF00)));
        }
    }
    let inks = Classic::w10().drawing(TOOL, State::NONE);
    assert_eq!((inks.paper, inks.bright), (None, None));
}
