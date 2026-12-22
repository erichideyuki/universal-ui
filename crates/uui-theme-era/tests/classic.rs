// SPDX-License-Identifier: MPL-2.0

//! The classic looks against their sources (`ubox-ui-era`, w311/29, w11/01,
//! the mockup), and the reference sheets.

use ubox_ui_era as era;
use uui_testkit::{Shot, check, shot};
use uui_theme::*;
use uui_theme_era::Classic;

use uui_testkit::every::{assert_tiles_equal, every_part};

const BACK: Rgb = 0x00FF_C080;

fn looks() -> [(Classic, era::EraVisual, &'static str); 3] {
    [
        (Classic::w311(), era::EraVisual::W311, "w311"),
        (Classic::w9x(), era::EraVisual::W9x, "w9x"),
        (Classic::w10(), era::EraVisual::W10, "w10"),
    ]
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
        // 3DDKSHADOW, INFOTEXT, INFOBK: black, window text, window
        assert_eq!((table[21], table[23], table[24]), (0, table[8], table[5]), "{name}");
    }
    // the mockup's 9x "lt" for 3DLIGHT
    assert_eq!(Classic::w9x().default_colors()[22], 0x00DF_DFDF);
}

#[test]
fn control_families_match_ubox_ui_era() {
    let (w, h) = (48, 30);
    let r = [3, 4, 45, 27];
    let boxed = [5, 5, 18, 18];
    for (theme, visual, name) in looks() {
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
            let expected = reference(w, h, |c| other.radio(c, boxed, checked, pushed));
            let got = mine(&theme, w, h, Part::RadioButton, boxed, State::NONE.when(checked, State::CHECKED).when(pushed, State::PUSHED));
            same(&got, &expected, &format!("{name} radio {bits}"));
        }
        same(&mine(&theme, w, h, Part::GroupBox, r, State::NONE), &reference(w, h, |c| other.group(c, r)), &format!("{name} group"));
        for focused in [false, true] {
            let got = mine(&theme, w, h, Part::FieldFrame, r, State::NONE.when(focused, State::FOCUSED));
            same(&got, &reference(w, h, |c| other.field_frame(c, r, focused)), &format!("{name} field {focused}"));
            let got = mine(&theme, w, h, Part::DropButton, r, State::NONE.when(focused, State::PUSHED));
            same(&got, &reference(w, h, |c| other.drop_button(c, r, focused)), &format!("{name} drop {focused}"));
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
                same(&got, &expected, &format!("frame 3.11 {active} {pressed:?} {menu}"));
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

#[test]
fn w10_caption_glyph_scales_with_the_button() {
    let theme = Classic::w10();
    // the box of the glyph and the thickness of its left side
    let glyph = |w: i32, h: i32| {
        let part = Part::Common(Common::CaptionButton(CaptionButton::Maximize, Place::Middle));
        let s = mine(&theme, w, h, part, [0, 0, w, h], State::ACTIVE);
        let inked: Vec<i32> = (0..w).filter(|x| s.at(*x, h / 2) != BACK).collect();
        (inked[0], inked[inked.len() - 1] + 1 - inked[0], inked.len() as i32 / 2)
    };
    assert_eq!(glyph(45, 29), (17, 10, 1));
    assert_eq!(glyph(74, 48), (28, 17, 2));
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
    let kinds = [ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined, ButtonKind::Text, ButtonKind::Elevated].map(Common::Button);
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
    for (theme, line) in [(Classic::w311(), 0x000000), (Classic::w9x(), 0xFFFFFF), (Classic::w10(), rgb(Classic::w10().default_colors()[16]))] {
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

#[test]
fn measures_and_caption_shapes() {
    // docs: the mockup temas.js CLASSIC, w311 and w11; 17 px bars from w311/29;
    // the 10/11 caption from w11/01
    let table = [
        (Size::Button, [24, 23, 32]),
        (Size::ButtonMin, [75, 75, 75]),
        (Size::Field, [22, 21, 32]),
        (Size::Check, [13, 13, 13]),
        (Size::Row, [18, 18, 32]),
        (Size::ToolBar, [30, 44, 44]),
        (Size::MenuBar, [20, 19, 30]),
        (Size::ScrollBar, [17, 16, 17]),
    ];
    for (size, values) in table {
        for ((theme, _, name), value) in looks().iter().zip(values) {
            assert_eq!(theme.size(size), value, "{name} {size:?}");
        }
    }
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
        assert_eq!(theme.draws(Common::Switch { position: 0 }), theme == Classic::w10(), "{name}");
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
                // only floating surfaces paint outside their rectangle
                let floating = matches!(
                    part,
                    Part::MenuPopup | Part::Common(Common::Dialog | Common::Tooltip | Common::Snackbar | Common::Card(_))
                );
                if !floating {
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
        Common::Tab,
        Common::Segment(Place::Middle),
        Common::Chip,
        Common::Badge,
        Common::ListRow,
        Common::SideItem,
        Common::RailItem,
        Common::NavigationItem,
        Common::ColumnHeader,
        Common::Card(CardKind::Filled),
        Common::Tooltip,
        Common::Dialog,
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
    theme: Classic,
    t: &'a mut dyn Target,
}

impl Sheet<'_> {
    fn part(&mut self, part: Part, r: Rect, s: State) {
        let (part, s) = match part {
            Part::Common(c) if !self.theme.draws(c) => nearest(part, s).unwrap(),
            _ => (part, s),
        };
        draw(&self.theme, self.t, part, r, s);
    }

    fn labelled(&mut self, part: Part, r: Rect, s: State, text: &str) {
        self.part(part, r, s);
        let look = self.theme.label(part, s, self.theme.default_colors());
        let c = self.theme.content(part, r, s);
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
    let theme = sheet.theme;
    let height = theme.size(Size::Button);
    let mut y = 8;
    let at = |col: usize, y: i32, w: i32, h: i32| {
        let x = 10 + col as i32 * 124;
        [x, y, x + w, y + h]
    };
    // buttons
    for kind in [ButtonKind::Outlined, ButtonKind::Filled, ButtonKind::Text] {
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
        let r = [r[0] + 30, y + 2, r[0] + 70, y + 2 + theme.size(Size::Chip)];
        sheet.labelled(Part::Common(Common::Chip), r, if s == State::SELECTED { State::CHECKED } else { s }, "Chip");
        let r = [r[2] + 4, r[1], r[2] + 44, r[3]];
        sheet.labelled(Part::Common(Common::Segment(Place::Only)), r, s, "Seg");
    }
    y += theme.size(Size::IconButton) + 8;
    // check, radio, switch, unchecked and checked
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
            sheet.part(part, [x, y, x + 13, y + 13], s);
            if s.has(State::FOCUSED) {
                // the component puts the dots around the label
                sheet.part(Part::FocusRect, [x - 2, y - 2, x + 15, y + 15], State::NONE);
            }
            x += 19;
        }
        let (w, h) = (theme.size(Size::SwitchWidth), theme.size(Size::SwitchHeight));
        for (k, position) in [0, 1000].into_iter().enumerate() {
            let x = at(i, y, 0, 0)[0] + k as i32 * (w + 8);
            sheet.part(Part::Common(Common::Switch { position }), [x, y + 20, x + w, y + 20 + h], s.without(State::CHECKED));
        }
    }
    y += 26 + theme.size(Size::SwitchHeight);
    // fields and drop button
    for (i, s) in [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::ERROR, State::DISABLED].into_iter().enumerate() {
        let r = at(i, y, 112, theme.size(Size::Field));
        let part = Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None });
        sheet.part(part, r, s);
        let ink = rgb(theme.label(part, s, theme.default_colors()).color);
        words(sheet.t, r[0] + 5, (r[1] + r[3]) / 2, "Text", ink);
        let inset = theme.content(part, r, s)[0] - r[0];
        sheet.part(Part::DropButton, [r[2] - 18 - inset, r[1] + inset, r[2] - inset, r[3] - inset], s);
    }
    y += theme.size(Size::Field) + 10;
    // slider, progress, rings
    for (i, s) in [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::NONE, State::DISABLED].into_iter().enumerate() {
        let track = at(i, y, 112, theme.size(Size::SliderTrack));
        sheet.part(Part::Common(Common::SliderTrack { value: 400 }), track, s);
        let (w, h) = (theme.size(Size::SliderThumb), theme.size(Size::SliderThumbHeight));
        let (x, cy) = (track[0] + 40, (track[1] + track[3]) / 2);
        sheet.part(Part::Common(Common::SliderThumb), [x, cy - h / 2, x + w, cy - h / 2 + h], s);
        let bar = at(i, y + 28, 112, theme.size(Size::Progress));
        let part = if i == 4 { Common::ProgressBusy { phase: 128 } } else { Common::Progress { value: 650 } };
        sheet.part(Part::Common(part), bar, s);
        let x = at(i, y + 48, 0, 0)[0];
        sheet.part(Part::Common(Common::ProgressRing { value: 700 }), [x, y + 48, x + 28, y + 76], s);
        sheet.part(Part::Common(Common::ProgressRingBusy { phase: 40 }), [x + 34, y + 48, x + 62, y + 76], s);
        sheet.part(Part::Common(Common::Badge), [x + 68, y + 52, x + 86, y + 68], s);
        sheet.part(Part::Common(Common::TreeToggle), [x + 90, y + 50, x + 100, y + 70], s);
        sheet.part(Part::Common(Common::TreeToggle), [x + 102, y + 50, x + 112, y + 70], s.with(State::OPEN));
    }
    y += 84;
    // tabs over their panel
    sheet.part(Part::Common(Common::TabStrip), [10, y, 750, y + theme.size(Size::Tab)], State::NONE);
    sheet.part(Part::Common(Common::TabPanel), [10, y + theme.size(Size::Tab), 750, y + theme.size(Size::Tab) + 22], State::NONE);
    for (i, s) in COLUMNS.into_iter().enumerate() {
        let x = 12 + i as i32 * 70;
        sheet.labelled(Part::Common(Common::Tab), [x, y, x + 66, y + theme.size(Size::Tab)], s, "Tab");
    }
    y += theme.size(Size::Tab) + 30;
    // rows: list, side, rail, header, calendar
    for (part, h) in [
        (Common::ListRow, theme.size(Size::Row)),
        (Common::SideItem, theme.size(Size::SideItem)),
        (Common::RailItem, 34),
        (Common::ColumnHeader, theme.size(Size::ColumnHeader)),
        (Common::CalendarDay, 24),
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
        sheet.labelled(Part::MenuItem, [x, y + 1, x + 48, y + bar - 1], s, "Menu");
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
    sheet.labelled(Part::Common(Common::Dialog), [390, y, 500, y + 70], State::NONE, "Dialog");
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
    sheet.part(Part::Common(Common::Divider), [170, y + 4, 178, y + 26], State::NONE);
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
            sheet.part(part(ScrollPart::Thumb), [x + 60, y, x + 100, y + thick], State::NONE);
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
        let image = shot(760, 900, back, |t| controls(&mut Sheet { theme, t }));
        check(env!("CARGO_MANIFEST_DIR"), &format!("classic-{name}-controls"), &image);
    }
}

/// One window with its title and caption buttons.
fn window(sheet: &mut Sheet<'_>, r: Rect, active: State, states: [State; 3], restore: bool) {
    let theme = sheet.theme;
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
            let mut sheet = Sheet { theme, t };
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
