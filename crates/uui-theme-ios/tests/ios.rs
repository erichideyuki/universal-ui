// SPDX-License-Identifier: MPL-2.0

//! Contract of the value tables against `ORIGEM.md`, coverage of every part,
//! partial painting, the marks at every scale and the reference sheets.

use uui_core::{Align, Env};
use uui_render_soft::Pixels;
use uui_scene::{Rect, Rgb, Scale, Target};
use uui_testkit::every::{assert_edges, assert_last_header, assert_reach, assert_tiles_equal, every_part};
use uui_testkit::marks::{MARGIN, SCALES, extent, part_shot, weight_centre};
use uui_testkit::{BlockText, Shot, check, shot};
use uui_theme::{
    Animation, ButtonKind, CaptionButton, CardKind, Change, ColorRole, Common, Corner, Curve, Drawn, Fade, FieldKind, GroupTitle, IconButtonKind, Mark, Move, Moving,
    ONE, Part, Place, ScrollPart, Side, Size, State, Style, TabLayout, TextRole, Theme, Token, Value, rgb,
};
use uui_theme_ios::{ACCENTS, Ios, cupertino as c, measures, motion};

const HOT: State = State::HOT;
const PUSHED: State = State::PUSHED;
const FOCUSED: State = State::FOCUSED;
const DISABLED: State = State::DISABLED;
const CHECKED: State = State::CHECKED;
const SELECTED: State = State::SELECTED;
const ACTIVE: State = State::ACTIVE;
const OPEN: State = State::OPEN;
const NONE: State = State::NONE;
/// A colour no part paints.
const KEY: Rgb = 0x00FF_00FF;
const OUTLINED: Common = Common::Field { kind: FieldKind::Outlined, notch: None };

fn light() -> Ios {
    Ios::new(false, Ios::ACCENT)
}

fn dark() -> Ios {
    Ios::new(true, Ios::ACCENT)
}

// ----- the tables -----

#[test]
fn colours_are_those_of_the_original() {
    // colors.dart
    let pair = |d: c::Dynamic| (d.light.rgb(), d.dark.rgb());
    assert_eq!(pair(c::SYSTEM_BLUE), (0x007AFF, 0x0A84FF));
    assert_eq!(pair(c::SYSTEM_GREEN), (0x34C759, 0x30D158));
    assert_eq!(pair(c::SYSTEM_RED), (0xFF3B30, 0xFF453A));
    assert_eq!(pair(c::SYSTEM_GROUPED_BACKGROUND), (0xF2F2F7, 0x000000));
    assert_eq!(pair(c::SECONDARY_SYSTEM_GROUPED_BACKGROUND), (0xFFFFFF, 0x1C1C1E));
    let (l, d) = (light(), dark());
    let row = |s: &Ios| [ColorRole::Window, ColorRole::Backdrop, ColorRole::View, ColorRole::Text, ColorRole::Accent, ColorRole::Error].map(|r| s.color(r));
    assert_eq!(row(&l), [0xF2F2F7, 0xF2F2F7, 0xFFFFFF, 0x000000, 0x007AFF, 0xFF3B30]);
    assert_eq!(row(&d), [0x000000, 0x000000, 0x1C1C1E, 0xFFFFFF, 0x0A84FF, 0xFF453A]);
    assert!(d.dark() && !l.dark());
}

#[test]
fn a_system_colour_takes_the_value_of_the_scheme() {
    for (name, colour) in ACCENTS {
        assert_eq!(Ios::new(false, colour.light.rgb()).color(ColorRole::Accent), colour.light.rgb(), "{name}");
        assert_eq!(Ios::new(true, colour.light.rgb()).color(ColorRole::Accent), colour.dark.rgb(), "{name}");
    }
    assert_eq!(Ios::new(true, 0x0012_3456).color(ColorRole::Accent), 0x0012_3456);
}

#[test]
fn measures_are_those_of_the_original() {
    let s = light();
    assert_eq!([Size::Button, Size::Row, Size::CheckRow, Size::IconButton, Size::MenuItem].map(|v| s.size(v)), [44; 5]);
    assert_eq!([Size::SwitchWidth, Size::SwitchHeight, Size::SliderThumb].map(|v| s.size(v)), [51, 31, 28]);
    assert_eq!([Size::NavigationBar, Size::ToolBar, Size::RowPad].map(|v| s.size(v)), [50, 44, 14]);
    assert_eq!([Corner::Button, Corner::Card, Corner::Dialog, Corner::Menu, Corner::Segment].map(|v| s.corner(v)), [12, 10, 14, 13, 9]);
    let font = |r| (s.text(r).size, s.text(r).weight, s.text(r).line);
    assert_eq!(
        [TextRole::Body, TextRole::Strong, TextRole::Small, TextRole::Headline].map(font),
        [(17, 400, 22), (17, 600, 22), (13, 400, 18), (34, 700, 41)]
    );
    assert_eq!([TextRole::Segment, TextRole::Tab, TextRole::Navigation].map(font), [(13, 500, 18), (13, 500, 18), (10, 500, 12)]);
    assert_eq!([Size::NavigationIcon, Size::ExpanderHeader].map(|v| s.size(v)), [30, 44]);
    assert_eq!((s.tabs(), s.pane_line(), s.own_side_bar()), (TabLayout::Segmented, 0, true));
    let frame = s.caption();
    assert_eq!((frame.side, frame.joins, frame.centre_title), (Side::Left, true, true));
}

#[test]
fn system_parts_take_the_colour_table() {
    let s = light();
    let mut colors = s.default_colors().to_vec();
    colors[15] = rgb(0x102030);
    let face = |colors: &[u32]| {
        shot(8, 8, 0, |t| {
            s.draw(t, Part::DialogFace, [0, 0, 8, 8], NONE, colors);
        })
        .at(4, 4)
    };
    assert_eq!(face(&colors), 0x102030);
    // a short table falls back to the default one
    assert_eq!(face(&[]), 0xF2F2F7);
}

// ----- every part -----

#[test]
fn every_part_is_done_in_every_state() {
    let states = [NONE, HOT, PUSHED, FOCUSED, DISABLED, CHECKED, SELECTED, OPEN, ACTIVE, State::DEFAULT, State::MIXED, State::ERROR];
    for s in [light(), dark()] {
        for part in every_part() {
            if matches!(part, Part::Common(c) if !s.draws(c)) {
                assert!(matches!(part, Part::Common(c) if c.is_rare() || matches!(c, Common::SpinButton { .. } | Common::Select { .. } | Common::Combo { .. } | Common::Mark(_))));
                continue;
            }
            for state in states {
                let mut pixels = vec![0; 64 * 48];
                let mut t = Pixels::new(&mut pixels, 64, 48);
                assert_eq!(s.draw(&mut t, part, [2, 2, 62, 46], state, s.default_colors()), Drawn::Done, "{part:?} {state:?}");
                // degenerate rectangles must not panic
                for r in [[5, 5, 5, 5], [5, 5, 6, 6], [5, 5, 40, 6], [40, 5, 41, 40]] {
                    s.draw(&mut t, part, r, state, s.default_colors());
                }
            }
        }
    }
}

#[test]
fn parts_stay_within_what_they_say() {
    for mut s in [light(), dark()] {
        assert_reach(&mut s);
        let (row, dialog) = (Part::Common(Common::ListRow), Part::Common(Common::Dialog { foot: 0 }));
        assert_eq!((s.reach(row), s.reach(dialog), s.reach(Part::PushButton)), (0, 0, c::FOCUS_RING));
        assert_eq!(s.reach(Part::MenuPopup), s.spill());
        assert!(s.set_token("uui.effect.shadow", Some(Value::Number(0))));
        assert_eq!((s.reach(Part::MenuPopup), s.spill()), (0, c::FOCUS_RING));
        assert_reach(&mut s);
    }
}

#[test]
fn parts_painted_in_tiles_are_the_same_at_every_scale() {
    let parts = every_part();
    let states = [NONE, HOT.with(SELECTED), SELECTED.with(FOCUSED), CHECKED.with(ACTIVE), PUSHED];
    for (i, scale) in SCALES.into_iter().enumerate() {
        let mut s = if i % 2 == 0 { light() } else { dark() };
        s.set_scale(scale);
        let (w, h, across) = (90, 60, 12);
        let rows = (parts.len() as i32 + across - 1) / across;
        let state = states[i % states.len()];
        assert_tiles_equal((w * across, h * rows), (53, 37), &format!("{scale:?}"), |t| {
            for (n, part) in parts.iter().enumerate() {
                let (x, y) = (n as i32 % across * w, n as i32 / across * h);
                s.draw(t, *part, [x + 14, y + 12, x + w - 14, y + h - 16], state, s.default_colors());
            }
        });
    }
}

#[test]
fn the_focus_ring_covers_nothing_of_a_control() {
    for scale in SCALES {
        for mut s in [light(), dark()] {
            s.set_scale(scale);
            let width = scale.px(c::FOCUS_RING);
            for part in [Part::PushButton, Part::FieldFrame, Part::Common(OUTLINED), Part::Common(Common::Chip), Part::Common(Common::Button(ButtonKind::Filled))] {
                let size = (scale.px(90), scale.px(44));
                let (rest, focused) = (part_shot(&s, part, size, NONE, KEY), part_shot(&s, part, size, FOCUSED, KEY));
                // rows and columns through the middle: clear of the round corners
                let (x, y) = (MARGIN + size.0 / 2, MARGIN + size.1 / 2);
                assert!((MARGIN..MARGIN + size.1).all(|y| rest.at(x, y) == focused.at(x, y)), "{part:?} {scale:?}");
                assert!((MARGIN..MARGIN + size.0).all(|x| rest.at(x, y) == focused.at(x, y)), "{part:?} {scale:?}");
                let e = extent(&focused, |c| c != KEY).unwrap();
                assert_eq!(e, [MARGIN - width, MARGIN - width, MARGIN + size.0 + width, MARGIN + size.1 + width], "{part:?} {scale:?}");
            }
        }
    }
}

#[test]
fn the_client_area_of_a_window_is_left_alone() {
    let s = dark();
    let out = shot(200, 120, KEY, |t| {
        s.draw(t, Part::Common(Common::WindowBack { caption: 36, border: 1 }), [0, 0, 200, 120], ACTIVE, s.default_colors());
    });
    // but for the contour in the round bottom corners
    let radius = s.caption().bottom_radius;
    let corner = |x, y| y >= 120 - radius && !(radius..200 - radius).contains(&x);
    assert!((37..119).all(|y| (1..199).all(|x| corner(x, y) || out.at(x, y) == KEY)));
    assert!((1..radius).any(|x| out.at(x, 119 - x) != KEY));
    // the top corner is rounded away, the contour is there
    assert_eq!(out.at(0, 0), KEY);
    assert_ne!(out.at(0, 60), KEY);
}

#[test]
fn edges_and_headers_follow_the_contract() {
    for s in [light(), dark()] {
        assert_edges(&s);
        assert_last_header(&s, true);
    }
}

// ----- what makes it iOS -----

/// A hairline is one pixel of the display at any scale.
#[test]
fn hairlines_are_one_pixel_at_every_scale() {
    for scale in SCALES {
        let mut s = light();
        s.set_scale(scale);
        let height = |part, size: (i32, i32), x: i32| {
            let out = part_shot(&s, part, size, NONE, KEY);
            (MARGIN..MARGIN + size.1).filter(|y| out.at(MARGIN + x, *y) == s.palette().line).count()
        };
        for h in [1, 2, 5] {
            assert_eq!(height(Part::Common(Common::Divider), (60, h), 30), 1, "{scale:?} {h}");
        }
        // the line between the header and the body of a group begins at the text
        let body = Part::Common(Common::ExpanderBody);
        assert_eq!((height(body, (200, 60), 100), height(body, (200, 60), 4)), (1, 0), "{scale:?}");
        // the bar at the bottom has its line at the top
        let bar = part_shot(&s, Part::Common(Common::NavigationBar), (60, 50), NONE, KEY);
        let column: Vec<_> = (0..3).map(|y| bar.at(MARGIN + 30, MARGIN + y)).collect();
        assert!(column[0] != column[1] && column[1] == column[2], "{scale:?}");
    }
}

/// The corner goes through the middle of the arc of the same radius and leaves
/// the straight side sooner.
#[test]
fn corners_are_continuous() {
    let s = light();
    let card = part_shot(&s, Part::Common(Common::Card(CardKind::Filled)), (200, 120), NONE, 0);
    let face = card.at(MARGIN + 100, MARGIN + 60);
    let corner = |y: i32| (0..100).find(|x| card.at(MARGIN + x, MARGIN + y) == face).unwrap();
    let r = s.corner(Corner::Card);
    assert!(corner(0) > r - 2, "{}", corner(0));
    // on the diagonal, 0.29 of the radius from the corner
    let on = (0..r).find(|d| card.at(MARGIN + d, MARGIN + d) == face).unwrap();
    assert!((on * 100 - r * 29).abs() <= 120, "{on}");
    // the four are the same, turned
    for y in 0..60 {
        for x in 0..100 {
            let v = card.at(MARGIN + x, MARGIN + y);
            assert_eq!([card.at(MARGIN + 199 - x, MARGIN + y), card.at(MARGIN + x, MARGIN + 119 - y), card.at(MARGIN + 199 - x, MARGIN + 119 - y)], [v; 3]);
        }
    }
}

#[test]
fn a_held_button_fades() {
    for s in [light(), dark()] {
        let back = s.color(ColorRole::Window);
        for kind in [ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined] {
            let part = Part::Common(Common::Button(kind));
            let face = |st| part_shot(&s, part, (90, 50), st, back).at(MARGIN + 45, MARGIN + 25);
            let part_of = |c: Rgb, i: u32| (c >> i & 255) as i32 - (back >> i & 255) as i32;
            for i in [0, 8, 16] {
                let (rest, held) = (part_of(face(NONE), i), part_of(face(PUSHED), i));
                assert!((held * 10 - rest * 4).abs() <= 25, "{kind:?} {rest} {held}");
            }
        }
    }
}

/// A button with its menu open is not one that fades.
#[test]
fn an_open_button_is_not_held() {
    let s = light();
    let part = Part::Common(Common::Button(ButtonKind::Outlined));
    assert!(part_shot(&s, part, (90, 44), OPEN, KEY) == part_shot(&s, part, (90, 44), OPEN.with(PUSHED), KEY));
    assert_eq!(s.label(part, OPEN, &[]).color, s.label(part, OPEN.with(PUSHED), &[]).color);
}

#[test]
fn the_switch_is_the_same_on_both_sides() {
    for scale in SCALES {
        let mut s = light();
        s.set_scale(scale);
        assert!(s.set_token("uui.effect.shadow", Some(Value::Number(0))));
        // the same track on both sides: the knob is the white part
        assert!(s.set_token("uui.color.accent", Some(Value::Color(0x0020_4060))));
        let (w, h) = (scale.px(51), scale.px(31));
        for state in [NONE, PUSHED] {
            let knob = |position| extent(&part_shot(&s, Part::Common(Common::Switch { position }), (w, h), state, 0), |c| c == measures::KNOB).unwrap();
            let (off, on) = (knob(0), knob(1000));
            let what = format!("{scale:?} {state:?} {off:?} {on:?}");
            assert!(((off[0] - MARGIN) - (MARGIN + w - on[2])).abs() <= 1, "{what}: sides");
            assert_eq!((off[1], off[3]), (on[1], on[3]), "{what}");
            assert_eq!(off[1] - MARGIN, MARGIN + h - off[3], "{what}: above and below");
            // 28 wide, and 7 more while it is held
            let longer = (off[2] - off[0]) - (off[3] - off[1]);
            let least = if state == PUSHED { scale.px(7) } else { 0 };
            assert!((longer - least).abs() <= 1, "{what}: {longer}");
        }
        let tracks = [0, 1000].map(|position| part_shot(&s, Part::Common(Common::Switch { position }), (w, h), NONE, 0));
        assert_eq!(tracks[1].at(MARGIN + scale.px(8), MARGIN + h / 2), 0x0020_4060);
        assert_ne!(tracks[0].at(MARGIN + w - scale.px(8), MARGIN + h / 2), 0x0020_4060);
    }
}

/// Green, as in the original, until the app has a colour of its own.
#[test]
fn a_switch_is_green_until_the_app_says_otherwise() {
    let on = |s: &Ios| part_shot(s, Part::Common(Common::Switch { position: 1000 }), (51, 31), NONE, 0).at(MARGIN + 10, MARGIN + 15);
    let mut s = Ios::new(false, c::SYSTEM_PURPLE.light.rgb());
    assert_eq!(on(&s), c::SYSTEM_GREEN.light.rgb());
    s.set_token("uui.color.accent", Some(Value::Color(0x0011_2233)));
    assert_eq!(on(&s), 0x0011_2233);
}

#[test]
fn a_slider_ends_its_colour_under_the_thumb() {
    let s = light();
    for value in [0, 250, 1000] {
        let out = part_shot(&s, Part::Common(Common::SliderTrack { value }), (228, 28), NONE, 0);
        let y = MARGIN + 13;
        let accent = (0..228).filter(|x| out.at(MARGIN + x, y) == Ios::ACCENT).count() as i32;
        // the two ends are round, as thick as the line
        assert_eq!(accent, 14 + 200 * i32::from(value) / 1000 - 2);
        assert!((1..13).all(|x| out.at(MARGIN + x, y) == Ios::ACCENT) && out.at(MARGIN, y) != 0);
        let rows = (0..28).filter(|y| out.at(MARGIN + 2, MARGIN + y) != 0).count();
        assert_eq!(rows, 2);
    }
}

#[test]
fn the_line_of_a_segment_is_on_its_left() {
    // the shadow of the chosen one reaches the border of its segment
    let s = scaled(light(), Scale::default());
    let edge = |place, st| part_shot(&s, Part::Common(Common::Segment(place)), (80, 32), st, KEY).at(MARGIN, MARGIN + 16) != KEY;
    assert_eq!([Place::Only, Place::First, Place::Middle, Place::Last].map(|p| edge(p, NONE)), [false, false, true, true]);
    assert!(!edge(Place::Middle, SELECTED));
    // nor after the chosen one
    assert!(!edge(Place::Middle, State::AFTER_SELECTED) && !edge(Place::Last, State::AFTER_SELECTED));
}

/// A card, a group, a list and an expander are white on the grouped background
/// and take the next one when they stand on a card.
#[test]
fn a_group_on_a_group_shows() {
    for (s, nested) in [(light(), 0x00F2_F2F7), (dark(), 0x002C_2C2E)] {
        let view = s.color(ColorRole::View);
        let cards = [CardKind::Outlined, CardKind::Elevated].map(|k| Part::Common(Common::Card(k)));
        let others = [Common::ListFrame, Common::ExpanderHeader, Common::ExpanderBody, Common::ColumnHeader(Place::First)].map(Part::Common);
        for part in cards.into_iter().chain(others).chain([Part::GroupBox]) {
            let middle = |state| part_shot(&s, part, (120, 60), state, KEY).at(MARGIN + 60, MARGIN + 30);
            assert_eq!((middle(NONE), middle(State::NESTED)), (view, nested), "{part:?}");
        }
        assert_ne!(view, nested);
        // the filled one has a colour of its own, and another on a card; a group in it shows too
        let filled = |state| part_shot(&s, Part::Common(Common::Card(CardKind::Filled)), (120, 60), state, KEY).at(MARGIN + 60, MARGIN + 30);
        let far = |a: Rgb, b: Rgb| (luma(a) - luma(b)).abs() >= 9;
        let (own, on_card) = (filled(NONE), filled(State::NESTED));
        assert!([view, nested, s.color(ColorRole::Window), on_card].into_iter().all(|c| far(own, c)), "{own:06X} {on_card:06X}");
    }
}

fn luma(c: Rgb) -> i32 {
    let (r, g, b) = ((c >> 16 & 255) as i32, (c >> 8 & 255) as i32, (c & 255) as i32);
    (r * 30 + g * 59 + b * 11) / 100
}

#[test]
fn labels_are_readable_on_what_is_painted() {
    let parts = [
        Part::PushButton,
        Part::MenuItem,
        Part::Common(Common::Button(ButtonKind::Filled)),
        Part::Common(Common::Button(ButtonKind::Tonal)),
        Part::Common(Common::Button(ButtonKind::Outlined)),
        Part::Common(Common::Button(ButtonKind::Text)),
        Part::Common(Common::Button(ButtonKind::Elevated)),
        Part::Common(Common::IconButton(IconButtonKind::Filled)),
        Part::Common(Common::IconButton(IconButtonKind::Tonal)),
        Part::Common(Common::Segment(Place::Middle)),
        Part::Common(Common::Tab(Place::Only)),
        Part::Common(Common::Chip),
        Part::Common(Common::ListRow),
        Part::Common(Common::SideItem),
        Part::Common(Common::RailItem),
        Part::Common(Common::CalendarDay),
        Part::Common(Common::Fab),
        Part::Common(Common::Badge),
        Part::Common(Common::Tooltip),
        Part::Common(Common::Snackbar),
        Part::Common(Common::ColumnHeader(Place::Middle)),
    ];
    for s in [light(), dark()] {
        for part in parts {
            // held, a button fades on purpose
            for state in [NONE, HOT, SELECTED, CHECKED, State::DEFAULT] {
                let back = s.color(ColorRole::Window);
                let out = part_shot(&s, part, (80, 44), state, back);
                let label = rgb(s.label(part, state, s.default_colors()).color);
                let under = out.at(MARGIN + 40, MARGIN + 22);
                // the system blue on its own tint is the closest pair there is
                assert!((luma(label) - luma(under)).abs() >= 60, "{part:?} {state:?} dark {}: {label:06X} on {under:06X}", s.dark());
            }
        }
    }
}

// ----- marks, at every scale -----

/// The shadow under a knob is not part of its place.
fn scaled(mut s: Ios, scale: Scale) -> Ios {
    s.set_scale(scale);
    assert!(s.set_token("uui.effect.shadow", Some(Value::Number(0))));
    s
}

/// The middle of what differs is the middle of the painted rectangle.
fn assert_middle(a: &Shot, b: &Shot, what: &str) {
    let (x, y) = weight_centre(a, b).expect(what);
    let (cx, cy) = (a.width * 32, a.height * 32);
    assert!((x - cx).abs() <= 2 && (y - cy).abs() <= 2, "{what}: middle at {x},{y} and not {cx},{cy} (1/64)");
}

#[test]
fn round_marks_are_in_the_middle() {
    let back = KEY;
    for scale in SCALES {
        for base in [light(), dark()] {
            let mut s = scaled(base, scale);
            // an accent of the app, so that the mark can be hidden in its face
            assert!(s.set_token("uui.color.accent", Some(Value::Color(0x0020_4060))));
            assert!(s.set_token("uui.color.on-accent", Some(Value::Color(0x00FF_FFFF))));
            let mut hidden = s.clone();
            assert!(hidden.set_token("uui.color.on-accent", Some(Value::Color(0x0020_4060))));
            let blank = |(w, h): (i32, i32)| shot(w + 2 * MARGIN, h + 2 * MARGIN, back, |_| ());
            let size = |v: i32| scale.px(v);
            let side = (size(s.size(Size::Radio)), size(s.size(Size::Radio)));
            for (part, state) in [(Part::RadioButton, CHECKED), (Part::CheckBox, State::MIXED)] {
                assert_middle(&part_shot(&hidden, part, side, state, back), &part_shot(&s, part, side, state, back), &format!("{part:?} {scale:?}"));
                assert_middle(&blank(side), &part_shot(&hidden, part, side, state, back), &format!("{part:?} box {scale:?}"));
            }
            let side = (size(measures::BUTTON_SIZE), size(measures::BUTTON_SIZE));
            for button in [CaptionButton::Close, CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Restore] {
                let part = Part::Common(Common::CaptionButton(button, Place::Only));
                assert_middle(&blank(side), &part_shot(&s, part, side, ACTIVE, back), &format!("{button:?} {scale:?}"));
            }
            let thumb = (size(28), size(28));
            for state in [NONE, HOT, PUSHED, FOCUSED] {
                assert_middle(&blank(thumb), &part_shot(&s, Part::Common(Common::SliderThumb), thumb, state, back), &format!("thumb {state:?} {scale:?}"));
            }
            for (part, (w, h)) in [(Part::DropButton, (24, 28)), (Part::Common(Common::ProgressRingBusy { clock: 0 }), (20, 20)), (Part::Common(Common::ProgressRing { value: 1000 }), (20, 20))] {
                let r = (size(w), size(h));
                let shot = part_shot(&s, part, r, NONE, back);
                if matches!(part, Part::Common(Common::ProgressRingBusy { .. })) {
                    // the ticks are not all as strong: their place, not their weight
                    let e = extent(&shot, |c| c != back).unwrap();
                    assert!((e[0] + e[2] - shot.width).abs() <= 1 && (e[1] + e[3] - shot.height).abs() <= 1, "{scale:?} {e:?}");
                } else {
                    assert_middle(&blank(r), &shot, &format!("{part:?} {scale:?}"));
                }
            }
        }
    }
}

#[test]
fn ticks_and_chevrons_have_equal_margins() {
    for scale in SCALES {
        let s = scaled(light(), scale);
        for side in [(scale.px(16), scale.px(16)), (15, 18), (18, 17)] {
            let marks = [(Part::Common(Common::TreeToggle), NONE), (Part::Common(Common::TreeToggle), OPEN), (Part::MenuArrow, NONE), (Part::MenuCheck, NONE)];
            for (part, state) in marks {
                let out = part_shot(&s, part, side, state, KEY);
                let e = extent(&out, |c| c != KEY).unwrap();
                let margins = [e[0], out.width - e[2], e[1], out.height - e[3]];
                assert!((margins[0] - margins[1]).abs() <= 1 && (margins[2] - margins[3]).abs() <= 1, "{part:?} {state:?} {scale:?}: {margins:?}");
            }
        }
    }
}

// ----- tokens -----

#[test]
fn tokens_reach_the_drawing() {
    let mut s = light();
    let middle = |s: &Ios, part, state| part_shot(s, part, (80, 44), state, 0).at(MARGIN + 40, MARGIN + 22);
    let (row, fill) = (Part::Common(Common::ListRow), Part::Common(Common::Button(ButtonKind::Filled)));
    assert_eq!(middle(&s, row, SELECTED), 0x00D1_D1D6);
    assert!(s.set_token("uui.color.accent", Some(Value::Color(0x0020_8040))));
    assert_eq!((middle(&s, fill, NONE), s.color(ColorRole::Link)), (0x0020_8040, 0x0020_8040));
    assert!(s.set_token("uui.color.selection", Some(Value::Color(0x0080_2020))));
    assert_eq!((middle(&s, row, SELECTED), middle(&s, fill, NONE)), (0x0080_2020, 0x0020_8040));
    assert!(s.set_token("uui.color.window", Some(Value::Color(0x0011_2233))));
    assert_eq!(middle(&s, Part::DialogFace, NONE), 0x0011_2233);
    assert!(s.set_token("uui.color.view", Some(Value::Color(0x0044_5566))));
    assert_eq!((middle(&s, Part::Common(OUTLINED), NONE), middle(&s, Part::GroupBox, NONE)), (0x0044_5566, 0x0044_5566));
    // a wrong kind changes nothing, and `None` gives the theme's value back
    assert!(!s.set_token("uui.color.window", Some(Value::Px(3))));
    for name in ["uui.color.accent", "uui.color.selection", "uui.color.window", "uui.color.view"] {
        assert!(s.set_token(name, None));
    }
    assert_eq!((s.palette(), s.default_colors()), (light().palette(), light().default_colors()));

    // every corner changes the drawing of its part
    let part = |c: Corner| {
        Part::Common(match c {
            Corner::Button => return Part::PushButton,
            Corner::IconButton => Common::IconButton(IconButtonKind::Tonal),
            Corner::Fab => Common::Fab,
            Corner::Field => OUTLINED,
            Corner::Chip => Common::Chip,
            Corner::Segment => Common::SegmentTrack,
            Corner::Check => return Part::CheckBox,
            Corner::Card => Common::Card(CardKind::Filled),
            Corner::Dialog => Common::Dialog { foot: 0 },
            Corner::Menu => return Part::MenuPopup,
            Corner::MenuItem => return Part::MenuItem,
            Corner::Row => Common::ListRow,
            Corner::SideItem => Common::SideItem,
            Corner::Tooltip => Common::Tooltip,
            Corner::Snackbar => Common::Snackbar,
            _ => unreachable!("{c:?}"),
        })
    };
    for c in Corner::ALL {
        let mut s = light();
        let look = |s: &Ios| part_shot(s, part(*c), (80, 44), SELECTED, KEY);
        let before = look(&s);
        assert!(s.set_token(&Token::Corner(*c).name(), Some(Value::Px(3))));
        assert!(before != look(&s), "{c:?}");
    }
    // a small button keeps the radius the app chose
    let mut s = light();
    let corner = |s: &Ios| part_shot(s, Part::PushButton, (80, 32), State::DEFAULT, 0).at(MARGIN + 4, MARGIN + 1);
    assert_eq!(corner(&s), 0);
    s.set_token("uui.corner.button", Some(Value::Px(2)));
    assert_eq!(corner(&s), Ios::ACCENT);
}

#[test]
fn hard_corners_have_no_mixed_colours() {
    let mut s = light();
    s.set_token("uui.effect.smooth", Some(Value::Number(0)));
    for size in [(80, 32), (80, 50)] {
        let out = part_shot(&s, Part::PushButton, size, State::DEFAULT, 0);
        assert!(out.pixels.iter().all(|p| [0, Ios::ACCENT].contains(p)));
    }
}

// ----- sheets -----

/// A painter of a sheet: a theme behind the same `Env` the components use.
struct Sheet<'a> {
    env: Env,
    t: &'a mut dyn Target,
}

impl Sheet<'_> {
    fn part(&mut self, part: Part, r: Rect, state: State) {
        self.env.part(self.t, part, r, state);
    }

    fn common(&mut self, c: Common, r: Rect, state: State) {
        self.part(Part::Common(c), r, state);
    }

    fn text(&mut self, part: Part, r: Rect, state: State, text: &str, align: Align) {
        self.env.label_text(self.t, TextRole::Button, part, state, text, r, align);
    }

    fn labelled(&mut self, part: Part, r: Rect, state: State, text: &str) {
        self.part(part, r, state);
        self.text(part, r, state, text, Align::Centre);
    }
}

const STATES: [State; 5] = [NONE, HOT, PUSHED, FOCUSED, DISABLED];

#[allow(clippy::too_many_lines)]
fn controls(s: &mut Sheet<'_>, theme: &Ios) {
    let window = theme.color(ColorRole::Window);
    s.t.fill([0, 0, 800, CONTROLS_HEIGHT], window);
    let mut y = 10;
    for (kind, h) in [(ButtonKind::Filled, 50), (ButtonKind::Tonal, 44), (ButtonKind::Outlined, 32), (ButtonKind::Text, 44), (ButtonKind::Elevated, 44)] {
        for (i, st) in STATES.into_iter().enumerate() {
            let x = 10 + i as i32 * 110;
            s.labelled(Part::Common(Common::Button(kind)), [x, y, x + 100, y + h], st, "Button");
        }
        s.labelled(Part::PushButton, [570, y, 670, y + h], State::DEFAULT, "Default");
        s.labelled(Part::Common(Common::Button(kind)), [690, y, 790, y + h], CHECKED, "On");
        y += h + 12;
    }
    let kinds = [IconButtonKind::Standard, IconButtonKind::Filled, IconButtonKind::Tonal, IconButtonKind::Outlined];
    for (k, kind) in kinds.into_iter().enumerate() {
        for (i, st) in [NONE, HOT, PUSHED, CHECKED].into_iter().enumerate() {
            let x = 10 + i as i32 * 48 + k as i32 * 196;
            let part = Part::Common(Common::IconButton(kind));
            s.part(part, [x, y, x + 44, y + 44], st);
            let ink = s.env.label(part, st);
            s.t.fill([x + 14, y + 20, x + 30, y + 24], ink);
        }
    }
    y += 54;
    // off, hot, pushed, focused, disabled; on the same; mixed
    for (row, part) in [Part::CheckBox, Part::RadioButton].into_iter().enumerate() {
        for (i, st) in STATES.into_iter().enumerate() {
            for (j, on) in [NONE, CHECKED].into_iter().enumerate() {
                let (x, y) = (12 + i as i32 * 26 + j as i32 * 140, y + 6 + row as i32 * 28);
                s.part(part, [x, y, x + 14, y + 14], st.with(on));
            }
        }
    }
    s.part(Part::CheckBox, [292, y + 6, 306, y + 20], State::MIXED);
    s.part(Part::CheckBox, [318, y + 6, 332, y + 20], State::MIXED.with(DISABLED));
    for (i, (position, st)) in [(0, NONE), (0, PUSHED), (500, NONE), (1000, NONE), (1000, PUSHED), (1000, FOCUSED), (1000, DISABLED)].into_iter().enumerate() {
        let x = 350 + i as i32 * 62;
        s.common(Common::Switch { position }, [x, y + 4, x + 51, y + 35], st);
    }
    y += 58;
    for (i, (value, st)) in [(0, NONE), (400, NONE), (700, PUSHED), (500, FOCUSED), (1000, DISABLED)].into_iter().enumerate() {
        let x = 14 + i as i32 * 156;
        s.common(Common::SliderTrack { value }, [x, y, x + 140, y + 28], st);
        let left = x + 112 * i32::from(value) / 1000;
        s.common(Common::SliderThumb, [left, y, left + 28, y + 28], st);
    }
    y += 44;
    for (i, value) in [0, 650].into_iter().enumerate() {
        let x = 14 + i as i32 * 120;
        s.common(Common::Progress { value }, [x, y + 8, x + 110, y + 12], NONE);
    }
    s.common(Common::ProgressBusy { clock: 800 }, [254, y + 8, 364, y + 12], NONE);
    for i in 0..3 {
        let x = 390 + i * 50;
        s.common(Common::ProgressRingBusy { clock: i as u32 * 640 }, [x, y - 4, x + 28, y + 24], NONE);
        s.common(Common::ProgressRing { value: 300 * i as u16 + 100 }, [x + 160, y - 4, x + 188, y + 24], NONE);
    }
    s.common(Common::Badge, [720, y, 742, y + 20], NONE);
    s.text(Part::Common(Common::Badge), [720, y, 742, y + 20], NONE, "8", Align::Centre);
    s.common(Common::Badge, [756, y + 5, 766, y + 15], NONE);
    y += 40;
    for (i, st) in [NONE, FOCUSED, State::ERROR, DISABLED].into_iter().enumerate() {
        let x = 10 + i as i32 * 150;
        for (kind, y, text) in [(FieldKind::Outlined, y, "Field"), (FieldKind::Search, y + 46, "Search")] {
            let kind = Common::Field { kind, notch: None };
            s.common(kind, [x, y, x + 138, y + 36], st);
            s.text(Part::Common(kind), [x + 8, y, x + 138, y + 36], st, text, Align::Start);
        }
    }
    s.part(Part::FieldFrame, [620, y, 780, y + 36], NONE);
    s.text(Part::FieldFrame, [628, y, 740, y + 36], NONE, "Choice", Align::Start);
    s.part(Part::DropButton, [750, y + 4, 774, y + 32], NONE);
    s.common(Common::Breadcrumb, [620, y + 46, 780, y + 82], NONE);
    s.labelled(Part::Common(Common::BreadcrumbSegment), [626, y + 50, 690, y + 78], HOT, "Path");
    y += 96;
    for (column, selected) in [0, 1, 2].into_iter().enumerate() {
        let x0 = 10 + column as i32 * 262;
        s.common(Common::SegmentTrack, [x0, y, x0 + 252, y + 32], NONE);
        s.common(Common::Mark(Mark::Segment), [x0 + selected * 84, y, x0 + selected * 84 + 84, y + 32], NONE);
        for i in 0..3 {
            let st = NONE.when(i == selected, SELECTED).when(i == selected + 1, State::AFTER_SELECTED).when(column == 0 && i == 2, HOT).when(column == 1 && i == 2, PUSHED);
            let r = [x0 + i * 84, y, x0 + i * 84 + 84, y + 32];
            let part = Part::Common(Common::Segment(Place::of(i as usize, 3)));
            s.part(part, r, st);
            s.env.label_text(s.t, TextRole::Segment, part, st, "Day", r, Align::Centre);
        }
    }
    y += 44;
    for (i, st) in [NONE, HOT, PUSHED, FOCUSED, CHECKED, DISABLED].into_iter().enumerate() {
        let x = 10 + i as i32 * 84;
        s.labelled(Part::Common(Common::Chip), [x, y, x + 74, y + 32], st, "Chip");
    }
    s.common(Common::Fab, [540, y - 4, 596, y + 52], NONE);
    s.common(Common::NavButton, [616, y, 648, y + 32], NONE);
    s.common(Common::NavButton, [664, y, 696, y + 32], PUSHED);
    y += 64;
    // an inset group with hairlines from the text on, a side bar, a tab bar
    s.common(Common::ListFrame, [10, y, 260, y + 176], NONE);
    for (i, st) in [NONE, HOT, SELECTED, NONE].into_iter().enumerate() {
        // the rows are clipped by the group in a list; here they are inside it
        let r = [10, y + i as i32 * 44, 260, y + 44 + i as i32 * 44];
        if i != 0 && i != 3 {
            s.common(Common::ListRow, r, st);
        }
        s.text(Part::Common(Common::ListRow), [30, r[1], r[2], r[3]], st, "Settings", Align::Start);
        s.part(Part::MenuArrow, [234, r[1] + 16, 246, r[1] + 28], NONE);
        if i < 3 {
            s.common(Common::Divider, [30, r[3] - 1, 260, r[3]], NONE);
        }
    }
    s.common(Common::SideBar, [276, y, 516, y + 192], NONE);
    for (i, st) in [SELECTED, HOT, NONE, FOCUSED].into_iter().enumerate() {
        let r = [284, y + 8 + i as i32 * 44, 508, y + 52 + i as i32 * 44];
        s.common(Common::SideItem, r, st);
        let icon = theme.side_icon(Common::SideItem, st.when(i < 3, ACTIVE)).unwrap();
        s.t.fill([294, r[1] + 11, 316, r[1] + 33], icon);
        s.env.label_text(s.t, theme.side_text(st), Part::Common(Common::SideItem), st, "Side item", [328, r[1], r[2], r[3]], Align::Start);
    }
    s.common(Common::NavigationBar, [532, y, 790, y + 50], NONE);
    for (i, st) in [SELECTED, HOT, NONE].into_iter().enumerate() {
        let r = [532 + i as i32 * 86, y, 618 + i as i32 * 86, y + 50];
        s.common(Common::NavigationItem, r, st);
        let part = Part::Common(Common::NavigationItem);
        let ink = s.env.label(part, st);
        s.t.fill([r[0] + 28, y + 3, r[0] + 58, y + 33], ink);
        s.env.label_text(s.t, TextRole::Navigation, part, st, "Tab", [r[0], y + 35, r[2], y + 47], Align::Centre);
    }
    s.common(Common::CommandBar, [532, y + 58, 790, y + 88], NONE);
    s.common(Common::StatusBar, [532, y + 96, 790, y + 124], NONE);
    s.text(Part::Common(Common::StatusBar), [540, y + 96, 790, y + 124], NONE, "Status", Align::Start);
    for (i, st) in [NONE, HOT].into_iter().enumerate() {
        let r = [532 + i as i32 * 129, y + 132, 661 + i as i32 * 129, y + 164];
        let part = Part::Common(Common::ColumnHeader(if i == 0 { Place::First } else { Place::Last }));
        s.part(part, r, st);
        s.text(part, [r[0] + 12, r[1], r[2], r[3]], st, "Column", Align::Start);
    }
    y += 212;
    // a menu
    s.part(Part::MenuPopup, [24, y, 274, y + 228], NONE);
    let mut row = y;
    for (i, st) in [NONE, HOT, SELECTED.with(HOT), DISABLED, NONE].into_iter().enumerate() {
        if i == 3 {
            s.part(Part::MenuSeparator, [24, row, 274, row + 8], NONE);
            row += 8;
        }
        let r = [24, row, 274, row + 44];
        if i != 0 && i != 4 {
            s.part(Part::MenuItem, r, st);
        }
        s.text(Part::MenuItem, [r[0] + 32, r[1], r[2], r[3]], st, "Menu item", Align::Start);
        if i % 2 == 0 {
            s.part(Part::MenuCheck, [32, row + 14, 48, row + 30], st);
            s.part(Part::MenuArrow, [250, row + 16, 262, row + 28], st);
        }
        row += 44;
    }
    // an alert: the actions side by side under a hairline
    let d = [306, y, 576, y + 126];
    s.common(Common::Scrim, [290, y - 10, 592, y + 142], NONE);
    s.common(Common::Dialog { foot: 0 }, d, NONE);
    s.env.label_text(s.t, TextRole::Title, Part::Common(Common::Dialog { foot: 0 }), NONE, "Delete it?", [d[0], y + 18, d[2], y + 40], Align::Centre);
    s.env.label_text(s.t, TextRole::Small, Part::Common(Common::Dialog { foot: 0 }), NONE, "It is not coming back.", [d[0], y + 42, d[2], y + 62], Align::Centre);
    s.common(Common::Divider, [d[0], y + 80, d[2], y + 81], NONE);
    s.common(Common::Divider, [441, y + 81, 442, d[3]], NONE);
    for (r, text) in [([d[0], y + 81, 441, d[3]], "Cancel"), ([442, y + 81, d[2], d[3]], "OK")] {
        s.text(Part::Common(Common::Button(ButtonKind::Text)), r, NONE, text, Align::Centre);
    }
    for (i, kind) in [CardKind::Elevated, CardKind::Outlined].into_iter().enumerate() {
        let x = 612 + i as i32 * 92;
        s.common(Common::Card(kind), [x, y, x + 80, y + 60], NONE);
        s.common(Common::Card(CardKind::Filled), [x + 10, y + 10, x + 70, y + 50], State::NESTED);
    }
    s.common(Common::ExpanderHeader, [612, y + 72, 784, y + 116], OPEN);
    s.text(Part::Common(Common::ExpanderHeader), [628, y + 72, 784, y + 116], OPEN, "Panel", Align::Start);
    s.common(Common::TreeToggle, [756, y + 88, 768, y + 100], OPEN);
    s.common(Common::ExpanderBody, [612, y + 116, 784, y + 146], NONE);
    s.labelled(Part::Common(Common::Tooltip), [306, y + 160, 406, y + 190], NONE, "Tooltip");
    s.labelled(Part::Common(Common::Snackbar), [430, y + 156, 590, y + 200], NONE, "Snackbar");
    for (i, st) in [NONE, HOT, SELECTED, State::DEFAULT, FOCUSED].into_iter().enumerate() {
        let x = 300 + i as i32 * 46;
        s.labelled(Part::Common(Common::CalendarDay), [x, y + 206, x + 44, y + 250], st, "7");
    }
    s.t.fill([612, y + 160, 712, y + 250], theme.color(ColorRole::View));
    for (i, st) in [NONE, HOT].into_iter().enumerate() {
        let x = 620 + i as i32 * 24;
        s.part(Part::Scroll { part: ScrollPart::Thumb, vertical: true }, [x, y + 166, x + 14, y + 220], st);
    }
    s.part(Part::Scroll { part: ScrollPart::Thumb, vertical: false }, [616, y + 234, 706, y + 248], NONE);
    s.part(Part::SizeGrip, [690, y + 170, 704, y + 184], NONE);
    s.part(Part::MenuBar, [530, y + 212, 604, y + 244], NONE);
    s.labelled(Part::Common(Common::MenuTitle), [534, y + 212, 600, y + 244], OPEN, "File");
    s.labelled(Part::Common(Common::RailItem), [724, y + 160, 790, y + 216], SELECTED, "Rail");
}

const CONTROLS_HEIGHT: i32 = 1160;

/// A small window with a grouped list: the frame, the large title and a group.
#[allow(clippy::too_many_arguments)]
fn window(s: &mut Sheet<'_>, theme: &Ios, r: Rect, caption: i32, border: i32, state: State, buttons: [State; 3], title: &str) {
    let back = Common::WindowBack { caption, border };
    s.common(back, r, state);
    let shape = theme.caption();
    let top = r[1] + border;
    let margin = if caption > shape.height { shape.unified_margin } else { shape.margin };
    let y = top + (caption - shape.button_height) / 2;
    for (i, (button, extra)) in shape.order.iter().zip(buttons).enumerate() {
        let x = r[0] + margin + i as i32 * (shape.width + shape.gap);
        s.common(Common::CaptionButton(*button, Place::of(i, 3)), [x, y, x + shape.width, y + shape.button_height], state.with(extra));
    }
    let client = [r[0] + border, top + caption, r[2] - border, r[3] - border];
    s.t.fill(client, theme.color(ColorRole::Window));
    s.env.label_text(s.t, TextRole::Strong, Part::Common(back), state, title, [client[0], top, client[2], client[1]], Align::Centre);
    s.env.label_text(s.t, TextRole::Headline, Part::DialogFace, NONE, "Settings", [client[0] + 20, client[1], client[2], client[1] + 48], Align::Start);
    let group = [client[0] + 20, client[1] + 56, client[2] - 20, client[1] + 56 + 88];
    s.part(Part::GroupBox, group, NONE);
    for (i, text) in ["Sound", "Display"].into_iter().enumerate() {
        let y = group[1] + i as i32 * 44;
        s.text(Part::Common(Common::ListRow), [group[0] + 20, y, group[2], y + 44], NONE, text, Align::Start);
        s.common(Common::Switch { position: 1000 * (1 - i as u16) }, [group[2] - 71, y + 6, group[2] - 20, y + 37], NONE);
    }
    s.common(Common::Divider, [group[0] + 20, group[1] + 43, group[2], group[1] + 44], NONE);
}

const FRAMES_HEIGHT: i32 = 680;

fn frames_sheet(t: &mut dyn Target) {
    t.fill([0, 0, 760, FRAMES_HEIGHT], 0x5A7A9A);
    for (column, theme) in [light(), dark()].iter().enumerate() {
        let mut s = Sheet { env: env(theme), t: &mut *t };
        let x = 14 + column as i32 * 376;
        let at = |y: i32, h: i32| [x, y, x + 356, y + h];
        window(&mut s, theme, at(14, 210), 36, 1, ACTIVE, [NONE, HOT, PUSHED], "Active");
        window(&mut s, theme, at(236, 210), 36, 1, NONE, [NONE, NONE, DISABLED], "Inactive");
        window(&mut s, theme, at(458, 210), 56, 0, ACTIVE, [NONE; 3], "Maximized");
    }
}

fn env(theme: &Ios) -> Env {
    Env::new(Box::new(theme.clone()), Box::new(theme.clone()), Box::<BlockText>::default())
}

#[test]
fn control_sheets() {
    for (name, theme) in [("controls-light", light()), ("controls-dark", dark())] {
        let image = assert_tiles_equal((800, CONTROLS_HEIGHT), (53, 37), name, |t| controls(&mut Sheet { env: env(&theme), t }, &theme));
        check(env!("CARGO_MANIFEST_DIR"), name, &image);
    }
}

#[test]
fn window_sheet() {
    let image = assert_tiles_equal((760, FRAMES_HEIGHT), (53, 37), "windows", frames_sheet);
    check(env!("CARGO_MANIFEST_DIR"), "windows", &image);
}

/// A translucent face over a shadow would show the parts of the shadow.
#[test]
fn a_face_is_even_from_side_to_side() {
    for s in [light(), dark()] {
        for part in [Common::Button(ButtonKind::Elevated), Common::Fab, Common::Card(CardKind::Elevated)] {
            for state in [NONE, HOT, PUSHED, DISABLED] {
                let out = part_shot(&s, Part::Common(part), (100, 50), state, s.color(ColorRole::Window));
                let y = MARGIN + 25;
                assert!((2..98).all(|x| out.at(MARGIN + x, y) == out.at(MARGIN + 50, y)), "{part:?} {state:?}");
            }
        }
    }
}

/// The title of a group is above it, so the group fills its rectangle.
#[test]
fn a_group_is_the_whole_rectangle() {
    let s = light();
    assert_eq!(s.group_title(), GroupTitle::Above { text: TextRole::Small, indent: 16 });
    assert_eq!((s.list_corner(), s.expander_icon(NONE)), (Corner::Card, Some(Ios::ACCENT)));
    let out = part_shot(&s, Part::GroupBox, (200, 160), NONE, KEY);
    assert_eq!(extent(&out, |c| c != KEY), Some([MARGIN, MARGIN, MARGIN + 200, MARGIN + 160]));
}

/// Black does not show as a shadow over a dark view: a line tells the surface.
#[test]
fn a_raised_surface_shows_over_a_view() {
    let mut flat = light();
    assert!(flat.set_token("uui.effect.shadow", Some(Value::Number(0))));
    for s in [dark(), flat] {
        let view = s.color(ColorRole::View);
        for part in [Common::Card(CardKind::Elevated), Common::Button(ButtonKind::Elevated)].map(Part::Common) {
            for state in [NONE, HOT] {
                let out = part_shot(&s, part, (120, 60), state, view);
                let (x, y) = (MARGIN + 60, MARGIN + 30);
                for (x, y) in [(x, MARGIN), (x, MARGIN + 59), (MARGIN, y), (MARGIN + 119, y)] {
                    assert!((luma(out.at(x, y)) - luma(view)).abs() >= 25, "{part:?} {state:?} dark {}", s.dark());
                }
            }
        }
    }
    // in the light scheme the shadow does it, with no line
    let s = light();
    let out = part_shot(&s, Part::Common(Common::Card(CardKind::Elevated)), (120, 60), NONE, 0x00FF_FFFF);
    assert_eq!(out.at(MARGIN + 60, MARGIN), 0x00FF_FFFF);
    assert_ne!(out.at(MARGIN + 60, MARGIN + 61), 0x00FF_FFFF);
}

/// They stand beside text of 17 in a line of 22, and not beside that of a
/// desktop as in the original.
#[test]
fn a_check_box_is_as_tall_as_a_line_of_text() {
    let s = light();
    assert_eq!([Size::Check, Size::Radio].map(|v| s.size(v)), [s.text(TextRole::Body).line; 2]);
    assert_eq!(s.corner(Corner::Check), 6);
}

/// The border of a radio button out of use shows less than that of one in use.
#[test]
fn a_disabled_radio_button_is_the_weaker_one() {
    let s = light();
    let side = [NONE, DISABLED].map(|st| luma(part_shot(&s, Part::RadioButton, (22, 22), st, 0x00FF_FFFF).at(MARGIN + 11, MARGIN)));
    assert!(side[0] < side[1] && side[1] < 255, "{side:?}");
}

/// The press goes under the dot of a radio button and over the tick of a box.
#[test]
fn a_press_leaves_the_dot_alone() {
    for s in [light(), dark()] {
        let mark = c::CHECK_MARK.get(s.dark()).rgb();
        let middle = |part, st: State| part_shot(&s, part, (22, 22), st, 0).at(MARGIN + 11, MARGIN + 11);
        assert_eq!(middle(Part::RadioButton, CHECKED.with(PUSHED)), mark);
        assert_eq!(middle(Part::CheckBox, State::MIXED), mark);
        // the white of the dark scheme is nearly the colour of the mark
        assert_ne!(middle(Part::CheckBox, State::MIXED.with(PUSHED)), mark);
    }
}

/// The pointer changes one layer of the face, which is painted once.
#[test]
fn the_pointer_is_a_layer_over_the_face() {
    for s in [light(), dark()] {
        let ink = if s.dark() { 0x00FF_FFFF } else { 0 };
        let parts = [
            Common::Button(ButtonKind::Filled),
            Common::Button(ButtonKind::Tonal),
            Common::IconButton(IconButtonKind::Outlined),
            Common::Chip,
            Common::Fab,
            Common::Switch { position: 0 },
            Common::Switch { position: 1000 },
        ];
        for part in parts.map(Part::Common) {
            let at = |st| part_shot(&s, part, (56, 32), st, s.color(ColorRole::Window)).at(MARGIN + 28, MARGIN + 4);
            let (rest, hot) = (at(NONE), at(HOT));
            let want = uui_scene::shape::mix(rest, ink, measures::HOT_ALPHA);
            for i in [0, 8, 16] {
                assert!(((want >> i & 255) as i32 - (hot >> i & 255) as i32).abs() <= 1, "{part:?} {want:06X} {hot:06X}");
            }
            assert_ne!(rest, hot, "{part:?}");
        }
    }
}

/// A high status bar does not make the grip bigger.
#[test]
fn the_size_grip_keeps_to_the_corner() {
    for scale in SCALES {
        let mut s = light();
        s.set_scale(scale);
        let side = scale.px(28);
        let e = extent(&part_shot(&s, Part::SizeGrip, (side, side), NONE, KEY), |c| c != KEY).unwrap();
        let (corner, grip) = (MARGIN + side - scale.px(3), scale.px(14));
        assert!(e[0] >= corner - grip && e[1] >= corner - grip && e[2] <= corner && e[3] <= corner, "{scale:?} {e:?}");
        assert_eq!((e[2], e[2] - e[0]), (e[3], e[3] - e[1]), "{scale:?}");
        assert!((e[2] - e[0]) * 3 >= grip * 2, "{scale:?} {e:?}");
    }
}

// ----- movement -----

/// Every movement of a part starts as the look of the state it leaves, ends as
/// that of the state it goes to, and stays in its place on the way.
#[test]
fn a_part_moves_from_one_look_to_the_other() {
    let bits = [HOT, PUSHED, FOCUSED, CHECKED, State::MIXED, SELECTED, OPEN, State::AFTER_SELECTED, State::EMPHASIZED, State::NEAR, State::ERROR];
    let mut seen = 0;
    for (mut s, scale) in [(light(), Scale::ONE), (dark(), Scale::ratio(3, 2))] {
        s.set_scale(scale);
        let parts = every_part().into_iter().chain([Part::Common(Common::Mark(Mark::Segment))]);
        for part in parts.filter(|p| !matches!(p, Part::Common(c) if !s.draws(*c))) {
            let d = scale.px(s.reach(part)) + 2;
            let (w, h) = (d + scale.px(60), d + scale.px(32));
            for bit in bits {
                let moves = |animation| [true, false].iter().any(|on| s.moves(Change { animation, part, state: bit, on: *on }).is_some());
                let (color, shape) = (moves(Animation::State), moves(Animation::Shape));
                if !color && !shape {
                    continue;
                }
                seen += 1;
                for rest in [NONE, HOT, ACTIVE, CHECKED, DISABLED, OPEN, PUSHED].into_iter().filter(|r| *r != bit && *r != CHECKED.with(State::MIXED).without(bit)) {
                    // what the pointer shows on a segment is gone at once when it is pressed
                    if rest == HOT && bit == PUSHED && matches!(part, Part::Common(Common::Segment(_) | Common::Tab(_))) {
                        continue;
                    }
                    let at = |state: State, share: i32| {
                        let fade = Fade::rest(state);
                        let fade = if color { fade.with(bit, false, share) } else { fade };
                        let fade = if shape { fade.with(bit, true, share) } else { fade };
                        shot(w + d, h + d, KEY, |t| s.draw_moving(t, part, [d, d, w, h], &Moving { fade, inks: &[] }))
                    };
                    let still = |state| shot(w + d, h + d, KEY, |t| _ = s.draw(t, part, [d, d, w, h], state, s.default_colors()));
                    let (off, on) = (rest, rest.with(bit));
                    for to in [off, on] {
                        assert!(at(to, 0).pixels == still(off).pixels, "{part:?} {bit:?} from {off:?}");
                        assert!(at(to, ONE).pixels == still(on).pixels, "{part:?} {bit:?} to {on:?}");
                    }
                    let Some(e) = extent(&at(on, ONE / 3), |c| c != KEY) else { continue };
                    let out = (d - e[0]).max(d - e[1]).max(e[2] - w).max(e[3] - h);
                    assert!(out <= d - 2, "{part:?} {bit:?}: {out} pixels out on the way");
                }
            }
        }
    }
    assert!(seen > 40, "{seen}");
}

#[test]
fn the_fitted_curves_are_those_of_the_original() {
    // cubics of curves.dart, one after the other
    type Path<'a> = &'a [[f64; 6]];
    let cubic = |path: Path<'_>, t: f64| {
        let mut from = (0.0, 0.0);
        for c in path {
            if t < c[4] {
                let at = |a: f64, b: f64, c: f64, d: f64, u: f64| {
                    let v = 1.0 - u;
                    v * v * v * a + 3.0 * u * v * v * b + 3.0 * u * u * v * c + u * u * u * d
                };
                let (mut low, mut high) = (0.0, 1.0);
                for _ in 0..50 {
                    let m = (low + high) / 2.0;
                    if at(from.0, c[0], c[2], c[4], m) < t { low = m } else { high = m }
                }
                return at(from.1, c[1], c[3], c[5], low);
            }
            from = (c[4], c[5]);
        }
        1.0
    };
    let emphasized: Path<'_> = &[[0.05, 0.0, 0.133333, 0.06, 0.166666, 0.4], [0.208333, 0.82, 0.25, 1.0, 1.0, 1.0]];
    let ease_out: Path<'_> = &[[0.215, 0.61, 0.355, 1.0, 1.0, 1.0]];
    let ease_in: Path<'_> = &[[0.42, 0.0, 1.0, 1.0, 1.0, 1.0]];
    // spring_simulation.dart, `withDurationAndBounce`
    let turn = std::f64::consts::TAU;
    let open = |t: f64| {
        let own = turn / 0.337;
        let (decay, swing) = (0.8 * own, 0.6 * own);
        (1.0 - (-decay * t).exp() * ((swing * t).cos() + decay / swing * (swing * t).sin())).min(1.0)
    };
    let close = |t: f64| {
        let own = turn / 0.409;
        1.0 - (-own * t).exp() * (1.0 + own * t)
    };
    let near = |m: Move, by: f64, what: &str, want: &dyn Fn(f64) -> f64| {
        assert!(matches!(m.curve, Curve::Path(_)));
        for ms in 0..m.ms {
            let far = (f64::from(m.at(ms)) / f64::from(ONE) - want(f64::from(ms) / 1000.0)).abs();
            assert!(far < by, "{what} at {ms}: {far}");
        }
    };
    near(motion::PRESS, 0.013, "press", &|t| 1.0 - (1.0 - cubic(emphasized, t / 0.12)).powi(2));
    near(motion::RELEASE, 0.003, "release", &|t| cubic(ease_out, t / 0.18).powi(2));
    near(motion::MENU_OPEN.0, 0.005, "menu", &open);
    near(motion::MENU_OPEN.1, 0.009, "menu opacity", &|t| cubic(ease_in, open(t)));
    // these end where nothing is seen any more, a little before the end of the spring
    near(motion::MENU_CLOSE.0, 0.032, "menu closing", &close);
    near(motion::MENU_CLOSE.1, 0.007, "menu opacity closing", &|t| 1.0 - cubic(ease_in, 1.0 - close(t)));
}

#[test]
fn what_the_original_changes_at_once_does_so_here() {
    let s = light();
    let asks = |animation, part, state, on| s.moves(Change { animation, part, state, on });
    // a menu, the focus and a row under the finger
    for on in [true, false] {
        assert_eq!(asks(Animation::State, Part::MenuItem, HOT, on), None);
        assert_eq!(asks(Animation::State, Part::MenuItem, SELECTED, on), None);
        assert_eq!(asks(Animation::State, Part::PushButton, FOCUSED, on), None);
        assert_eq!(asks(Animation::State, Part::PushButton, DISABLED, on), None);
    }
    let row = Part::Common(Common::ListRow);
    assert_eq!((asks(Animation::State, row, PUSHED, true), asks(Animation::State, row, PUSHED, false)), (None, Some(motion::RELEASE)));
    // and the springs are those of the files
    assert_eq!(asks(Animation::Selection, Part::Common(Common::Mark(Mark::Segment)), NONE, true), Some(Move::spring(1000, 504)));
    assert!((380..=420).contains(&motion::SHEET.length()), "{}", motion::SHEET.length());
}

#[test]
fn the_thumb_is_smaller_while_it_is_held() {
    let s = light();
    let mark = Part::Common(Common::Mark(Mark::Segment));
    let width = |share: i32| {
        let fade = Fade::rest(PUSHED).with(PUSHED, true, share);
        let image = shot(120, 48, KEY, |t| s.draw_moving(t, mark, [10, 8, 110, 40], &Moving { fade, inks: &[] }));
        let e = extent(&image, |c| c == measures::LIGHT.segment_on).unwrap();
        assert!((e[0] - 10 - (110 - e[2])).abs() <= 0, "{e:?} is not in the middle");
        e[2] - e[0]
    };
    let whole = width(0);
    assert_eq!((whole - width(ONE / 2), whole - width(ONE)), (2, 4));
    let moves = |on| s.moves(Change { animation: Animation::Shape, part: mark, state: PUSHED, on });
    assert_eq!((moves(true), moves(false)), (Some(motion::SEGMENT), Some(motion::SEGMENT)));
}

#[test]
fn a_press_on_another_segment_shows_no_box() {
    let s = light();
    let part = Part::Common(Common::Segment(Place::First));
    let image = |state: State, fade: Fade| shot(120, 48, KEY, |t| {
        s.draw_moving(t, part, [10, 8, 110, 40], &Moving { fade: fade.to(state), inks: &[] });
    });
    let held = HOT.with(PUSHED);
    let still = image(NONE, Fade::rest(NONE));
    for share in [0, ONE / 3, ONE] {
        assert!(image(held, Fade::rest(held).with(PUSHED, false, share)).pixels == still.pixels, "{share}");
    }
}

#[test]
fn a_month_takes_longer_than_a_page() {
    let s = light();
    let asks = |part| s.moves(Change { animation: Animation::Scroll, part, state: NONE, on: true });
    assert_eq!(asks(Part::Common(Common::CalendarDay)), Some(motion::EXPAND));
    assert_eq!(asks(Part::Common(Common::ListRow)), Some(motion::SCROLL_PAGE));
}

#[test]
fn a_panel_that_closes_keeps_its_corners() {
    for mut s in [light(), dark()] {
        for scale in SCALES {
            s.set_scale(scale);
            let (w, head) = (scale.px(120), scale.px(44));
            let whole = scale.px(52);
            for body in 0..=whole {
                let foot = 4 + head + body;
                let image = shot(w + 8, foot + 4, KEY, |t| {
                    let mut part = |p, r, state| {
                        s.draw_moving(t, Part::Common(p), r, &Moving { fade: Fade::rest(state), inks: &[] });
                    };
                    if body > 0 {
                        part(Common::ExpanderBody, [4, 4 + head, 4 + w, foot], NONE);
                    }
                    // as the component asks it
                    let open = body >= scale.px(s.corner(Corner::Card)) * 3 / 2;
                    part(Common::ExpanderHeader, [4, 4, 4 + w, 4 + head], NONE.when(open, State::MIXED));
                });
                // both feet are round, and nothing of the window shows above them
                assert_eq!([image.at(4, foot - 1), image.at(3 + w, foot - 1)], [KEY; 2], "{scale:?} {body}");
                let round = 2 * scale.px(s.corner(Corner::Card));
                assert!((4 + round..foot - round).all(|y| image.at(4, y) != KEY && image.at(3 + w, y) != KEY), "{scale:?} {body}");
                // each row is at most as wide as the one above it, down to the foot
                let width = |y| (4..4 + w).filter(|x| image.at(*x, y) != KEY).count();
                assert!((4 + head / 2..foot - 1).all(|y| width(y) >= width(y + 1)), "{scale:?} {body}");
            }
        }
    }
}

#[test]
fn the_thumb_of_a_switch_gets_longer() {
    let s = light();
    let part = Part::Common(Common::Switch { position: 0 });
    let length = |share: i32| {
        let fade = Fade::rest(PUSHED).with(PUSHED, true, share);
        let image = shot(71, 51, KEY, |t| s.draw_moving(t, part, [10, 10, 61, 41], &Moving { fade, inks: &[] }));
        (0..71).filter(|x| image.at(*x, 25) == measures::KNOB).count() as i32
    };
    let (round, long) = (length(0), length(ONE));
    assert!((long - round - c::THUMB_EXTENSION).abs() <= 1, "{round} {long}");
    assert!((length(ONE / 2) - (round + long) / 2).abs() <= 1);
}

/// The measures of the ribbon and of the movable toolbars (`docs/ribbon.md` §3).
#[test]
fn measures_of_the_tools() {
    let theme = light();
    let sizes = [Size::Tool, Size::ToolWidth, Size::ToolIcon, Size::ToolIconLarge, Size::RibbonTitle, Size::LooseTitle].map(|s| theme.size(s));
    assert_eq!(sizes, [32, 32, 19, 28, 17, 22]);
    assert_eq!(
        theme.tools(),
        uui_theme::ToolShape { tabs: uui_theme::RibbonTabs::Alone, turn: uui_theme::TabTurn { go: uui_theme::Distance::Share(333), come: uui_theme::Distance::Share(1000), fades: false, covers: true }, bar_pad: [7, 3, 7, 3], dock_pad: [8, 3, 8, 8], bar_gap: 8, separator: [7, 28], panel_margin: [8, 4, 8, 8], loose_pad: [7, 3, 7, 7], loose_ends: 8, locked_fills: false, ..uui_theme::ToolShape::BASE }
    );
}

#[test]
fn the_tools_in_every_state() {
    let dir = env!("CARGO_MANIFEST_DIR");
    check(dir, "tools-light", &uui_testkit::tools::sheet(&light()));
    check(dir, "tools-dark", &uui_testkit::tools::sheet(&dark()));
}

/// No accent in a drawing: what stands out has the colour of its lines.
#[test]
fn a_drawing_has_no_accent() {
    for theme in [light(), dark()] {
        for state in [State::NONE, State::CHECKED, State::DISABLED] {
            let inks = theme.drawing(Common::Tool { place: Place::Only, column: false }, state);
            assert_eq!((inks.accent, inks.paper, inks.bright), (inks.line, None, None), "{state:?}");
        }
    }
}
