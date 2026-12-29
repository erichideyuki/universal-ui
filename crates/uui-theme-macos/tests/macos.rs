// SPDX-License-Identifier: MPL-2.0

//! Contract of the value tables against `docs/temas.md`, coverage of every
//! part, partial painting and the reference sheets.

use uui_render_soft::Pixels;
use uui_scene::{Rect, Rgb, Scale, Target, shape};
use uui_testkit::marks::{MARGIN, SCALES, extent, part_shot, weight_centre};
use uui_testkit::{BlockText, Shot, check, shot};
use uui_theme::{
    Animation, Bevel, BorderKind, ButtonForm, ButtonKind, ButtonSize, CaptionAlign, CaptionButton, CardKind, Change, ColorRole, Common, Corner, Drawn, Edge, Fade, FieldKind,
    IconButtonKind, IconButtonWidth, Joint, Mark, Moving, ONE, Part, Place, ScrollPart, Side, Sides, Size, State, Style, TextRole, Theme, Token, Value, rgb,
};
use uui_theme_macos::{ACCENT_DARK, Macos, measures, motion};

use uui_core::{Align, Env};

use uui_testkit::every::{assert_last_header, assert_reach, assert_tiles_equal, every_part};

const HOT: State = State::HOT;
const PUSHED: State = State::PUSHED;
const FOCUSED: State = State::FOCUSED;
const DISABLED: State = State::DISABLED;
const CHECKED: State = State::CHECKED;
const SELECTED: State = State::SELECTED;
const ACTIVE: State = State::ACTIVE;
const OPEN: State = State::OPEN;
const EMPHASIZED: State = State::EMPHASIZED;
const NONE: State = State::NONE;
/// A colour no part paints.
const KEY: Rgb = 0x00FF_00FF;

fn light() -> Macos {
    Macos::new(false, Macos::ACCENT)
}

fn dark() -> Macos {
    Macos::new(true, ACCENT_DARK)
}

// ----- the tables -----

#[test]
fn traffic_lights_follow_the_document() {
    // docs/temas.md §3.2: discs of 14, step 23, the measured colours
    assert_eq!(measures::LIGHT_SIZE, 14);
    assert_eq!(measures::LIGHT_SIZE + measures::LIGHT_GAP, 23);
    assert_eq!([measures::RED.0, measures::YELLOW.0, measures::GREEN.0], [0xFF5A5F, 0xFCC800, 0x33C95A]);
}

#[test]
fn caption_shape_is_the_mac_frame() {
    let c = light().caption();
    assert_eq!((c.height, c.radius, c.side), (32, 16, Side::Left));
    assert_eq!(c.order, [CaptionButton::Close, CaptionButton::Minimize, CaptionButton::Maximize]);
    assert_eq!((c.width, c.close_width, c.button_height, c.gap), (14, 14, 14, 9));
    // same margin above and left in the separate bar; 26 to the centre in the unified one
    assert_eq!(c.margin, (32 - 14) / 2);
    assert_eq!(c.unified_margin + c.width / 2, 26);
    assert_eq!(c.align, CaptionAlign::Centre);
    assert!(c.centre_title && c.group_hover && !c.icon && !c.system_box);
    assert!(light().own_side_bar());
}

#[test]
fn measures_follow_the_document() {
    let s = light();
    assert_eq!(s.size(Size::Button), 24);
    assert_eq!(s.size(Size::Field), 24);
    assert_eq!([Size::SideItem, Size::SideSection, Size::SideInset, Size::SideIndent].map(|v| s.size(v)), [28, 28, 8, 16]);
    assert_eq!([Size::Row, Size::Row2, Size::Row3, Size::ListInset, Size::RowPad].map(|v| s.size(v)), [26, 48, 62, 8, 8]);
    assert_eq!([Size::TreeRow, Size::TableRow, Size::Select, Size::Radio].map(|v| s.size(v)), [26, 26, 24, 14]);
    // the capsule of the document: 36 around buttons of 28
    assert_eq!(s.size(Size::IconButton) + 2 * s.size(Size::ToolGroupPad), 36);
    assert_eq!(s.size(Size::ToolGroupGap), 8);
    assert_eq!(s.size(Size::ToolBar), 52);
    assert_eq!(measures::CAPSULE_FROM, 28);
    assert_eq!([Corner::Button, Corner::Field, Corner::SideItem, Corner::Row].map(|c| s.corner(c)), [6, 6, 8, 8]);
    // the text styles of the Human Interface Guidelines: size and line
    let font = |r| (s.text(r).size, s.text(r).line);
    assert_eq!([TextRole::Body, TextRole::Small, TextRole::Title, TextRole::Headline].map(font), [(13, 16), (11, 14), (17, 22), (22, 26)]);
    assert_eq!(s.text(TextRole::Caption).weight, 600);
    assert_eq!(s.text(TextRole::Body).faces, ["-apple-system", "Helvetica Neue", "Segoe UI"]);
    assert_eq!(s.preferred(Part::Scroll { part: ScrollPart::ArrowStart, vertical: true }), None);
}

#[test]
fn palettes_and_accent() {
    for (s, p) in [(light(), measures::LIGHT), (dark(), measures::DARK)] {
        assert_eq!(s.color(ColorRole::Window), p.window);
        assert_eq!(s.color(ColorRole::SideBar), p.side_bar);
        assert_eq!(rgb(s.default_colors()[15]), p.window);
        assert_eq!(rgb(s.default_colors()[5]), p.view);
    }
    assert_eq!((measures::LIGHT.window, measures::DARK.window), (0xF5F5F5, 0x2B2B2D));
    assert_eq!(i32::from(measures::LIGHT.contour_alpha), 255 * 20 / 100);
    let purple = Macos::new(false, 0x8040C0);
    assert_eq!(purple.color(ColorRole::Accent), 0x8040C0);
    assert_eq!(rgb(purple.default_colors()[13]), 0x8040C0);
    assert_eq!(Macos::ACCENT, 0x007AFF);
    assert!(dark().dark() && !light().dark());
}

#[test]
fn system_parts_take_the_colour_table() {
    let s = light();
    let mut colors = s.default_colors().to_vec();
    colors[15] = rgb(0x102030);
    let face = shot(8, 8, 0, |t| {
        s.draw(t, Part::DialogFace, [0, 0, 8, 8], NONE, &colors);
    });
    assert_eq!(face.at(4, 4), 0x102030);
    // a short table falls back to the default one
    let face = shot(8, 8, 0, |t| {
        s.draw(t, Part::DialogFace, [0, 0, 8, 8], NONE, &[]);
    });
    assert_eq!(face.at(4, 4), 0xF5F5F5);
}

#[test]
fn every_part_is_done_in_every_state() {
    let states = [NONE, HOT, PUSHED, FOCUSED, DISABLED, CHECKED, SELECTED, OPEN, ACTIVE, State::DEFAULT, State::MIXED, State::ERROR];
    for s in [light(), dark()] {
        for part in every_part() {
            if matches!(part, Part::Common(c) if !s.draws(c)) {
                assert!(matches!(part, Part::Common(c) if c.is_rare() || matches!(c, Common::SpinButton { .. } | Common::Select { .. } | Common::Combo { .. } | Common::ListFrame | Common::Mark(_))));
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
fn only_elevated_surfaces_and_the_focus_ring_paint_outside() {
    let s = light();
    let ringed = |p: Part| {
        matches!(
            p,
            Part::PushButton | Part::CheckBox | Part::RadioButton | Part::FieldFrame
                | Part::Common(Common::Button(_) | Common::JoinedButton { .. } | Common::IconButton(_) | Common::Fab | Common::Switch { .. } | Common::SliderThumb | Common::Field { .. })
                | Part::Common(Common::Chip | Common::Segment(_) | Common::Tab(_) | Common::Card(_) | Common::NavButton | Common::Breadcrumb)
                | Part::Common(Common::Tool { .. } | Common::ToolBox | Common::LooseClose | Common::GalleryTile)
        )
    };
    let elevated = |p: Part| {
        matches!(p, Part::MenuPopup | Part::Common(Common::Button(ButtonKind::Elevated) | Common::JoinedButton { kind: ButtonKind::Elevated, .. } | Common::Tooltip | Common::Dialog { .. } | Common::Snackbar | Common::PopupList | Common::Card(CardKind::Elevated)))
            // the bars of the ribbon have a shadow
            || matches!(p, Part::Common(Common::MovableBar { .. } | Common::LooseBar { .. } | Common::Gallery { open: true } | Common::Ribbon { over: true }))
    };
    for part in every_part() {
        for state in [NONE, HOT, PUSHED, FOCUSED, SELECTED, CHECKED] {
            let out = shot(160, 120, 0x00FF_00FF, |t| {
                s.draw(t, part, [50, 45, 110, 75], state, s.default_colors());
            });
            if elevated(part) {
                continue;
            }
            let d = if ringed(part) && state == FOCUSED { measures::FOCUS_RING } else { 0 };
            for y in 0..120 {
                for x in 0..160 {
                    if !(50 - d..110 + d).contains(&x) || !(45 - d..75 + d).contains(&y) {
                        assert_eq!(out.at(x, y), 0x00FF_00FF, "{part:?} {state:?} painted ({x}, {y})");
                    }
                }
            }
        }
    }
}

/// Only what floats has the reach of a shadow, so a hover repaints little more
/// than the control.
#[test]
fn parts_stay_within_what_they_say() {
    for mut s in [light(), dark()] {
        assert_reach(&mut s);
        for part in [Part::PushButton, Part::Common(Common::Button(ButtonKind::Filled)), Part::Common(Common::IconButton(IconButtonKind::Standard))] {
            assert_eq!(s.reach(part), measures::FOCUS_RING);
        }
        assert_eq!(s.reach(Part::Common(Common::ListRow)), 0);
        assert_eq!(s.reach(Part::Common(Common::Dialog { foot: 0 })), s.spill());
        assert!(s.set_token("uui.effect.shadow", Some(Value::Number(0))));
        assert_eq!(s.reach(Part::Common(Common::Dialog { foot: 0 })), 0);
    }
}

#[test]
fn the_focus_ring_covers_nothing_of_a_control() {
    for scale in SCALES {
        for mut s in [light(), dark()] {
            s.set_scale(scale);
            let width = scale.px(measures::FOCUS_RING);
            let field = Common::Field { kind: FieldKind::Outlined, notch: None };
            for part in [Part::PushButton, Part::FieldFrame, Part::Common(field), Part::Common(Common::Chip), Part::Common(Common::Button(ButtonKind::Filled))] {
                let size = (scale.px(60), scale.px(24));
                let (rest, focused) = (part_shot(&s, part, size, NONE, 0x00F5_F5F5), part_shot(&s, part, size, FOCUSED, 0x00F5_F5F5));
                // rows and columns through the middle: clear of the round corners
                let (x, y) = (MARGIN + size.0 / 2, MARGIN + size.1 / 2);
                assert!((MARGIN..MARGIN + size.1).all(|y| rest.at(x, y) == focused.at(x, y)), "{part:?} {scale:?}");
                assert!((MARGIN..MARGIN + size.0).all(|x| rest.at(x, y) == focused.at(x, y)), "{part:?} {scale:?}");
                let e = extent(&focused, |c| c != 0x00F5_F5F5).unwrap();
                assert_eq!(e, [MARGIN - width, MARGIN - width, MARGIN + size.0 + width, MARGIN + size.1 + width], "{part:?} {scale:?}");
            }
        }
    }
}

#[test]
fn the_accent_reads_as_text() {
    // relative luminance with the exponent of sRGB, 0 to 1
    let luminance = |c: Rgb| {
        let line = |s: u32| {
            let v = f64::from(c >> s & 0xFF) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * line(16) + 0.7152 * line(8) + 0.0722 * line(0)
    };
    for accent in [Macos::ACCENT, ACCENT_DARK, 0x00FF_CC00, 0x0080_40C0] {
        for dark in [false, true] {
            let s = Macos::new(dark, accent);
            let (a, b) = (luminance(s.color(ColorRole::Link)) + 0.05, luminance(s.color(ColorRole::Window)) + 0.05);
            assert!(a.max(b) / a.min(b) > 4.45, "{accent:06X} dark {dark}: {}", a.max(b) / a.min(b));
            let today = s.label(Part::Common(Common::CalendarDay), State::DEFAULT, s.default_colors()).color;
            assert_eq!(rgb(today), s.color(ColorRole::Link));
        }
    }
}

#[test]
fn the_client_area_of_a_window_is_left_alone() {
    let s = dark();
    let out = shot(200, 120, 0x00FF_00FF, |t| {
        s.draw(t, Part::Common(Common::WindowBack { caption: 32, border: 1 }), [0, 0, 200, 120], ACTIVE, s.default_colors());
    });
    let radius = s.caption().bottom_radius;
    for y in 33..119 {
        for x in 1..199 {
            // the contour goes round the bottom corners
            let corner = y >= 120 - radius && !(radius..200 - radius).contains(&x);
            assert!(corner || out.at(x, y) == 0x00FF_00FF, "({x}, {y})");
        }
    }
    // the top corner is rounded away, the contour is there
    assert_eq!(out.at(0, 0), 0x00FF_00FF);
    assert_ne!(out.at(0, 60), 0x00FF_00FF);
}

#[test]
fn edges_follow_the_measured_contract() {
    uui_testkit::every::assert_edges(&light());
}

#[test]
fn cards_take_the_view_colour() {
    // docs/temas.md §3.3: the content stands out from the window
    for (s, p) in [(light(), measures::LIGHT), (dark(), measures::DARK)] {
        for kind in [CardKind::Elevated, CardKind::Outlined] {
            let image = shot(60, 40, p.window, |t| {
                s.draw(t, Part::Common(Common::Card(kind)), [0, 0, 60, 40], NONE, s.default_colors());
            });
            assert_eq!(image.at(30, 20), p.view, "{kind:?}");
        }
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
        Part::Common(Common::Button(ButtonKind::Elevated)),
        Part::Common(Common::Button(ButtonKind::Text)),
        Part::Common(Common::Segment(Place::Middle)),
        Part::Common(Common::Tab(Place::Only)),
        Part::Common(Common::Chip),
        Part::Common(Common::ListRow),
        Part::Common(Common::SideItem),
        Part::Common(Common::CalendarDay),
        Part::Common(Common::Fab),
        Part::Common(Common::Badge),
    ];
    for s in [light(), dark()] {
        for part in parts {
            for state in [NONE, HOT, PUSHED, SELECTED, SELECTED.with(EMPHASIZED), CHECKED, State::DEFAULT] {
                let back = s.color(ColorRole::Window);
                let out = shot(60, 24, back, |t| {
                    s.draw(t, part, [0, 0, 60, 24], state, s.default_colors());
                });
                let label = rgb(s.label(part, state, s.default_colors()).color);
                let under = out.at(30, 12);
                // the accent as text is thinner in contrast than black or white
                let link = matches!(part, Part::Common(Common::Button(ButtonKind::Text | ButtonKind::Tonal | ButtonKind::Elevated) | Common::Chip | Common::SideItem)) || (part == Part::Common(Common::CalendarDay) && state == State::DEFAULT);
                let least = if link { 50 } else { 90 };
                assert!((luma(label) - luma(under)).abs() >= least, "{part:?} {state:?} dark {}: {label:06X} on {under:06X}", s.dark());
            }
        }
    }
}

// ----- marks, at every scale -----

fn scaled(mut s: Macos, scale: Scale) -> Macos {
    s.set_scale(scale);
    // the shadow under a knob is not part of its place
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
    let back = 0x00F5_F5F5;
    for scale in SCALES {
        for base in [light(), dark()] {
            let s = scaled(base, scale);
            let blank = |(w, h): (i32, i32)| shot(w + 2 * MARGIN, h + 2 * MARGIN, back, |_| ());
            let size = |v: i32| scale.px(v);
            // the dot and the dash alone: against the same with the mark in the colour of the face
            let mut hidden = s.clone();
            assert!(hidden.set_token("uui.color.on-accent", Some(Value::Color(s.color(ColorRole::Accent)))));
            let side = (size(s.size(Size::Radio)), size(s.size(Size::Radio)));
            for (part, state) in [(Part::RadioButton, CHECKED), (Part::CheckBox, State::MIXED)] {
                assert_middle(&part_shot(&hidden, part, side, state, back), &part_shot(&s, part, side, state, back), &format!("{part:?} {scale:?}"));
                assert_middle(&blank(side), &part_shot(&s, part, side, NONE, back), &format!("{part:?} box {scale:?}"));
            }
            // the glyphs of the lights appear under the pointer
            let side = (size(measures::LIGHT_SIZE), size(measures::LIGHT_SIZE));
            for button in [CaptionButton::Close, CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Restore] {
                let part = Part::Common(Common::CaptionButton(button, Place::Only));
                let rest = part_shot(&s, part, side, ACTIVE, back);
                assert_middle(&blank(side), &rest, &format!("{button:?} {scale:?}"));
                assert_middle(&rest, &part_shot(&s, part, side, ACTIVE.with(HOT), back), &format!("{button:?} glyph {scale:?}"));
            }
            let thumb = (size(s.size(Size::SliderThumb)), size(s.size(Size::SliderThumbHeight)));
            for state in [NONE, HOT, PUSHED, FOCUSED] {
                assert_middle(&blank(thumb), &part_shot(&s, Part::Common(Common::SliderThumb), thumb, state, back), &format!("thumb {state:?} {scale:?}"));
            }
            let (w, h) = s.preferred(Part::DropButton).unwrap();
            let drop = (size(w), size(h));
            assert_middle(&blank(drop), &part_shot(&s, Part::DropButton, drop, NONE, back), &format!("drop arrows {scale:?}"));
            // full, so that it is the same on both sides
            let track = (size(120), size(s.size(Size::SliderTrack)));
            assert_middle(&blank(track), &part_shot(&s, Part::Common(Common::SliderTrack { value: 1000 }), track, NONE, back), &format!("slider track {scale:?}"));
        }
    }
}

#[test]
fn ticks_and_chevrons_have_equal_margins() {
    let back = 0x00F5_F5F5;
    for scale in SCALES {
        let s = scaled(light(), scale);
        let mut hidden = s.clone();
        hidden.set_token("uui.color.on-accent", Some(Value::Color(Macos::ACCENT)));
        let check = |a: &Shot, b: &Shot, what: &str| {
            let changed = Shot { pixels: a.pixels.iter().zip(&b.pixels).map(|(a, b)| u32::from(a != b)).collect(), ..a.clone() };
            let e = extent(&changed, |c| c != 0).expect(what);
            let margins = [e[0], a.width - e[2], e[1], a.height - e[3]];
            assert!((margins[0] - margins[1]).abs() <= 1 && (margins[2] - margins[3]).abs() <= 1, "{what} {scale:?}: {margins:?}");
        };
        let side = (scale.px(14), scale.px(14));
        check(&part_shot(&hidden, Part::CheckBox, side, CHECKED, back), &part_shot(&s, Part::CheckBox, side, CHECKED, back), "tick");
        // a box of any parity
        for side in [(scale.px(14), scale.px(14)), (15, 18), (16, 17)] {
            let blank = shot(side.0 + 2 * MARGIN, side.1 + 2 * MARGIN, back, |_| ());
            for (part, state) in [(Common::TreeToggle, NONE), (Common::TreeToggle, OPEN)].map(|(c, s)| (Part::Common(c), s)).into_iter().chain([(Part::MenuArrow, NONE), (Part::MenuCheck, NONE)]) {
                check(&blank, &part_shot(&s, part, side, state, back), &format!("{part:?} {state:?}"));
            }
        }
    }
}

#[test]
fn the_switch_is_the_same_on_both_sides() {
    for scale in SCALES {
        let s = scaled(light(), scale);
        let (w, h) = (scale.px(s.size(Size::SwitchWidth)), scale.px(s.size(Size::SwitchHeight)));
        // the shade of the pushed handle is nowhere else
        let handle = |position| {
            let part = Part::Common(Common::Switch { position });
            extent(&part_shot(&s, part, (w, h), PUSHED, 0), |c| c == shape::mix(measures::KNOB, 0, 15)).unwrap()
        };
        let (off, on) = (handle(0), handle(1000));
        assert_eq!(off[0] - MARGIN, MARGIN + w - on[2], "{scale:?}: sides");
        assert_eq!((off[1], off[3]), (on[1], on[3]));
        assert_eq!(off[1] - MARGIN, MARGIN + h - off[3], "{scale:?}: above and below");
        assert_eq!(off[2] - off[0], off[3] - off[1], "{scale:?}: round");
    }
}

#[test]
fn lines_and_corners_grow_with_the_scale() {
    let s = scaled(light(), Scale::ratio(2, 1));
    let field = Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None });
    let out = part_shot(&s, field, (100, 48), NONE, 0);
    let line = measures::LIGHT.field_line;
    assert_eq!([0, 1, 2].map(|x| out.at(MARGIN + x, MARGIN + 24) == line), [true, true, false]);
    let one = part_shot(&light(), field, (100, 24), NONE, 0);
    let cut = |o: &Shot| (0..40).take_while(|x| o.at(MARGIN + x, MARGIN) != line).count();
    assert!(cut(&out) > cut(&one) + 3, "{} and {}", cut(&out), cut(&one));
}

#[test]
fn parts_painted_in_tiles_are_the_same_at_every_scale() {
    let parts = every_part();
    let states = [NONE, HOT.with(SELECTED), SELECTED.with(EMPHASIZED).with(FOCUSED), CHECKED.with(ACTIVE)];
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

// ----- selection, tokens and shadows -----

#[test]
fn only_the_list_in_use_has_the_accent() {
    for s in [light(), dark()] {
        let row = Part::Common(Common::ListRow);
        let face = |st| part_shot(&s, row, (100, 26), st, 0).at(MARGIN + 50, MARGIN + 13);
        let label = |st| rgb(s.label(row, st, s.default_colors()).color);
        let strong = SELECTED.with(EMPHASIZED);
        assert_eq!((face(strong), label(strong)), (s.color(ColorRole::Accent), s.color(ColorRole::OnAccent)));
        assert_eq!((face(SELECTED), label(SELECTED)), (s.palette().side_selected, s.color(ColorRole::Text)));
        assert_ne!(face(strong.with(DISABLED)), s.color(ColorRole::Accent));
        // the corners are rounded
        assert_eq!(part_shot(&s, row, (100, 26), strong, 0).at(MARGIN, MARGIN), 0);
    }
}

#[test]
fn a_side_bar_item_fills_what_it_receives() {
    let s = light();
    let item = Part::Common(Common::SideItem);
    let quiet = s.palette().side_selected;
    let out = part_shot(&s, item, (200, 28), SELECTED.with(ACTIVE), 0);
    assert_eq!([out.at(MARGIN, MARGIN + 14), out.at(MARGIN + 199, MARGIN + 14)], [quiet, quiet]);
    assert_eq!(s.side_icon(Common::SideItem, ACTIVE), Some(Macos::ACCENT));
    assert_eq!(s.side_icon(Common::SideItem, NONE), Some(s.color(ColorRole::TextDim)));
    assert_eq!((s.side_text(SELECTED), s.side_text(HOT)), (TextRole::Strong, TextRole::Body));
}

#[test]
fn a_tool_bar_shows_what_is_behind() {
    let out = part_shot(&light(), Part::Common(Common::ToolBar), (60, 40), NONE, 0x0012_3456);
    assert!(out.pixels.iter().all(|p| *p == 0x0012_3456));
}

#[test]
fn tokens_reach_the_drawing() {
    let mut s = light();
    let paint = |s: &Macos, part, state| part_shot(s, part, (60, 24), state, 0);
    let middle = |s: &Macos, part, state| paint(s, part, state).at(MARGIN + 30, MARGIN + 12);
    let (row, fill) = (Part::Common(Common::ListRow), Part::Common(Common::Button(ButtonKind::Filled)));
    let green = Value::Color(0x0020_8040);
    assert!(s.set_token("uui.color.accent", Some(green)));
    assert_eq!(middle(&s, fill, NONE), 0x0020_8040);
    assert_eq!(middle(&s, row, SELECTED.with(EMPHASIZED)), 0x0020_8040);
    assert_eq!(middle(&s, Part::MenuItem, HOT), 0x0020_8040);
    assert_eq!(s.color(ColorRole::Selection), 0x0020_8040);
    assert_ne!(s.color(ColorRole::Link), light().color(ColorRole::Link), "it follows the accent");
    // the selection may also differ from the accent
    assert!(s.set_token("uui.color.selection", Some(Value::Color(0x0080_2020))));
    assert_eq!((middle(&s, row, SELECTED.with(EMPHASIZED)), middle(&s, fill, NONE)), (0x0080_2020, 0x0020_8040));
    assert!(s.set_token("uui.color.window", Some(Value::Color(0x0011_2233))));
    assert_eq!(middle(&s, Part::DialogFace, NONE), 0x0011_2233);
    assert_eq!(middle(&s, Part::Common(Common::WindowBack { caption: 30, border: 1 }), ACTIVE), 0x0011_2233);
    // a wrong kind changes nothing, and `None` gives the theme's value back
    assert!(!s.set_token("uui.color.window", Some(Value::Px(3))));
    for name in ["uui.color.accent", "uui.color.selection", "uui.color.window"] {
        assert!(s.set_token(name, None));
    }
    assert_eq!((s.palette(), s.default_colors()), (light().palette(), light().default_colors()));

    // every corner changes the drawing of its part
    let part = |c: Corner| {
        Part::Common(match c {
            Corner::Button => return Part::PushButton,
            Corner::IconButton => Common::IconButton(IconButtonKind::Tonal),
            Corner::Fab => Common::Fab,
            Corner::Field => Common::Field { kind: FieldKind::Outlined, notch: None },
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
        let look = |s: &Macos| part_shot(s, part(*c), (60, 24), SELECTED, 0x00F5_F5F5);
        let before = look(&s);
        assert!(s.set_token(&Token::Corner(*c).name(), Some(Value::Px(0))));
        assert!(before != look(&s), "{c:?}");
    }
    // a button as high as a capsule keeps the radius the app chose
    let mut s = light();
    s.set_token("uui.corner.button", Some(Value::Px(2)));
    assert_ne!(part_shot(&s, Part::PushButton, (80, 32), NONE, 0).at(MARGIN + 3, MARGIN + 1), 0);
    // the size of a mark
    s.set_token("uui.size.radio", Some(Value::Px(20)));
    assert_eq!(s.preferred(Part::RadioButton), Some((20, 20)));
    let e = extent(&part_shot(&s, Part::RadioButton, (20, 20), CHECKED, 0), |c| c != 0);
    assert_eq!(e, Some([MARGIN, MARGIN, MARGIN + 20, MARGIN + 20]));
}

#[test]
fn shadows_are_those_of_the_shape_and_can_be_dropped() {
    for scale in SCALES {
        for (part, (blur, dy, alpha), corner) in [
            (Part::MenuPopup, measures::MENU_SHADOW, Corner::Menu),
            (Part::Common(Common::Dialog { foot: 0 }), measures::DIALOG_SHADOW, Corner::Dialog),
            (Part::Common(Common::Tooltip), measures::CARD_SHADOW, Corner::Tooltip),
        ] {
            let mut s = light();
            s.set_scale(scale);
            let r = [130, 110, 330, 250];
            let with = shot(460, 390, 0x00F5_F5F5, |t| {
                s.draw(t, part, r, NONE, s.default_colors());
            });
            let radius = scale.px(s.corner(corner));
            s.set_token("uui.effect.shadow", Some(Value::Number(0)));
            let whole = shot(460, 390, 0x00F5_F5F5, |t| {
                shape::shadow(t, r, radius, scale.px(blur), scale.px(dy), alpha);
                s.draw(t, part, r, NONE, s.default_colors());
            });
            assert!(with == whole, "{part:?} {scale:?}");
            assert_eq!(s.spill(), measures::FOCUS_RING);
            let none = shot(460, 390, 0x00F5_F5F5, |t| {
                s.draw(t, part, r, NONE, s.default_colors());
            });
            assert_eq!(extent(&none, |c| c != 0x00F5_F5F5), Some(r), "{part:?} {scale:?}");
        }
    }
}

#[test]
fn hard_corners_have_no_mixed_colours() {
    let mut s = light();
    s.set_token("uui.effect.smooth", Some(Value::Number(0)));
    let out = part_shot(&s, Part::PushButton, (60, 24), State::DEFAULT, 0);
    assert!(out.pixels.iter().all(|p| [0, Macos::ACCENT].contains(p)));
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

fn controls(s: &mut Sheet<'_>, theme: &Macos) {
    let c = theme.color(ColorRole::Window);
    s.t.fill([0, 0, 760, 1000], c);
    let mut y = 6;
    // buttons: rest, hot, pushed, focused, disabled; then the default button
    for kind in [ButtonKind::Standard, ButtonKind::Elevated, ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Text] {
        for (i, st) in STATES.into_iter().enumerate() {
            let x = 8 + i as i32 * 90;
            s.labelled(Part::Common(Common::Button(kind)), [x, y, x + 80, y + 24], st, "Button");
        }
        s.labelled(Part::PushButton, [470, y, 550, y + 24], State::DEFAULT, "Default");
        s.labelled(Part::PushButton, [560, y, 640, y + 24], State::DEFAULT.with(FOCUSED), "Focus");
        s.labelled(Part::Common(Common::Button(ButtonKind::Outlined)), [650, y, 750, y + 32], CHECKED, "Large");
        y += 34;
    }
    // icon buttons of the four kinds, the FAB and a tool group
    let kinds = [IconButtonKind::Standard, IconButtonKind::Filled, IconButtonKind::Tonal, IconButtonKind::Outlined];
    for (k, kind) in kinds.into_iter().enumerate() {
        for (i, st) in [NONE, HOT, PUSHED, FOCUSED, DISABLED, CHECKED].into_iter().enumerate() {
            let x = 8 + i as i32 * 32 + k as i32 * 186;
            let part = Part::Common(Common::IconButton(kind));
            s.part(part, [x, y, x + 28, y + 28], st);
            let ink = s.env.label(part, st);
            s.t.fill([x + 10, y + 13, x + 18, y + 15], ink);
        }
    }
    y += 34;
    for (i, st) in STATES.into_iter().enumerate() {
        let x = 8 + i as i32 * 60;
        s.labelled(Part::Common(Common::Fab), [x, y, x + 48, y + 36], st, "+");
    }
    s.common(Common::ToolGroup, [320, y, 440, y + 36], NONE);
    for (i, st) in [HOT, NONE, CHECKED].into_iter().enumerate() {
        let x = 326 + i as i32 * 38;
        s.common(Common::IconButton(IconButtonKind::Standard), [x, y + 3, x + 30, y + 33], st);
        s.t.fill([x + 10, y + 16, x + 20, y + 19], theme.palette().tool_icon);
    }
    for (i, st) in [NONE, HOT, PUSHED, FOCUSED, DISABLED].into_iter().enumerate() {
        let x = 460 + i as i32 * 36;
        s.common(Common::NavButton, [x, y + 3, x + 30, y + 33], st);
    }
    s.common(Common::Badge, [650, y + 4, 668, y + 20], NONE);
    s.text(Part::Common(Common::Badge), [650, y + 4, 668, y + 20], NONE, "8", Align::Centre);
    s.common(Common::Badge, [676, y + 8, 684, y + 16], NONE);
    y += 42;
    // check boxes and radios: off, hot, pushed, focused, disabled; on the same; mixed
    for (row, part) in [Part::CheckBox, Part::RadioButton].into_iter().enumerate() {
        let y = y + row as i32 * 22;
        for (i, st) in STATES.into_iter().enumerate() {
            for (j, on) in [NONE, CHECKED].into_iter().enumerate() {
                let x = 8 + i as i32 * 24 + j as i32 * 140;
                s.part(part, [x, y, x + 14, y + 14], st.with(on));
            }
        }
    }
    s.part(Part::CheckBox, [290, y, 304, y + 14], State::MIXED);
    s.part(Part::CheckBox, [312, y, 326, y + 14], State::MIXED.with(DISABLED));
    // switches
    for (i, (p, st)) in [(0, NONE), (0, FOCUSED), (500, PUSHED), (1000, NONE), (1000, HOT), (1000, FOCUSED), (0, DISABLED), (1000, DISABLED)].into_iter().enumerate() {
        let x = 344 + i as i32 * 40;
        s.common(Common::Switch { position: p }, [x, y, x + 32, y + 18], st);
    }
    for (i, st) in STATES.into_iter().enumerate() {
        let x = 344 + i as i32 * 82;
        s.common(Common::SliderTrack { value: 500 }, [x, y + 22, x + 72, y + 42], st);
        s.common(Common::SliderThumb, [x + 26, y + 22, x + 46, y + 42], st);
    }
    y += 50;
    // progress
    s.common(Common::Progress { value: 0 }, [8, y + 8, 108, y + 14], NONE);
    s.common(Common::Progress { value: 650 }, [118, y + 8, 218, y + 14], NONE);
    s.common(Common::Progress { value: 650 }, [228, y + 8, 328, y + 14], DISABLED);
    s.common(Common::ProgressBusy { clock: 720 }, [338, y + 8, 438, y + 14], NONE);
    for (i, v) in [0, 300, 750, 1000].into_iter().enumerate() {
        let x = 450 + i as i32 * 36;
        s.common(Common::ProgressRing { value: v }, [x, y, x + 24, y + 24], NONE);
    }
    s.common(Common::ProgressRingBusy { clock: 320 }, [600, y, 624, y + 24], NONE);
    s.common(Common::Divider, [640, y, 750, y + 24], NONE);
    y += 32;
    // fields
    for (i, st) in [NONE, FOCUSED, State::ERROR, DISABLED].into_iter().enumerate() {
        let x = 8 + i as i32 * 130;
        let kind = Common::Field { kind: FieldKind::Outlined, notch: None };
        s.common(kind, [x, y, x + 120, y + 24], st);
        s.text(Part::Common(kind), [x + 7, y, x + 120, y + 24], st, "Field", Align::Start);
        let kind = Common::Field { kind: FieldKind::Search, notch: None };
        s.common(kind, [x, y + 30, x + 120, y + 58], st);
        s.text(Part::Common(kind), [x + 24, y + 30, x + 120, y + 58], st, "Search", Align::Start);
    }
    for (i, st) in [NONE, DISABLED].into_iter().enumerate() {
        let x = 540 + i as i32 * 110;
        s.part(Part::FieldFrame, [x, y, x + 100, y + 24], st);
        s.part(Part::DropButton, [x + 78, y + 1, x + 96, y + 23], st);
        s.text(Part::FieldFrame, [x + 7, y, x + 70, y + 24], st, "Choice", Align::Start);
    }
    s.common(Common::Breadcrumb, [540, y + 30, 750, y + 54], NONE);
    for (i, st) in [NONE, HOT, FOCUSED].into_iter().enumerate() {
        let x = 546 + i as i32 * 66;
        s.labelled(Part::Common(Common::BreadcrumbSegment), [x, y + 32, x + 60, y + 52], st, "Path");
    }
    y += 66;
    // segments, tabs, chips
    for (row, sel) in [(0, 0), (1, 1)] {
        let x0 = 8 + row * 250;
        s.common(Common::SegmentTrack, [x0, y, x0 + 240, y + 24], NONE);
        s.common(Common::Mark(Mark::Segment), [x0 + sel * 80, y, x0 + sel * 80 + 80, y + 24], NONE);
        for i in 0..3 {
            let st = NONE.when(i == sel, SELECTED).when(row == 1 && i == 2, HOT);
            let r = [x0 + i * 80, y, x0 + i * 80 + 80, y + 24];
            s.labelled(Part::Common(Common::Segment(Place::of(i as usize, 3))), r, st, "Seg");
        }
    }
    s.common(Common::TabStrip, [510, y, 750, y + 24], NONE);
    s.common(Common::Mark(Mark::Segment), [516, y, 590, y + 24], NONE);
    for i in 0..3 {
        let r = [516 + i * 76, y, 590 + i * 76, y + 24];
        s.labelled(Part::Common(Common::Tab(Place::Only)), r, [SELECTED, HOT, DISABLED][i as usize], "Tab");
    }
    y += 30;
    for (i, st) in [NONE, HOT, FOCUSED, CHECKED, CHECKED.with(HOT), DISABLED].into_iter().enumerate() {
        let x = 8 + i as i32 * 70;
        s.labelled(Part::Common(Common::Chip), [x, y, x + 62, y + 24], st, "Chip");
    }
    s.common(Common::TabPanel, [440, y, 750, y + 24], NONE);
    y += 32;
    // list, column headers, side bar, rail, navigation bar
    s.t.fill([8, y, 258, y + 132], theme.color(ColorRole::View));
    s.common(Common::ColumnHeader(Place::Middle), [8, y, 138, y + 24], NONE);
    s.text(Part::Common(Common::ColumnHeader(Place::Middle)), [14, y, 138, y + 24], NONE, "Name", Align::Start);
    s.common(Common::ColumnHeader(Place::Middle), [138, y, 258, y + 24], HOT);
    s.text(Part::Common(Common::ColumnHeader(Place::Middle)), [144, y, 258, y + 24], HOT, "Size", Align::Start);
    for (i, st) in [NONE, HOT, SELECTED, SELECTED.with(EMPHASIZED)].into_iter().enumerate() {
        let r = [16, y + 28 + i as i32 * 26, 250, y + 54 + i as i32 * 26];
        s.common(Common::ListRow, r, st);
        s.text(Part::Common(Common::ListRow), [r[0] + 8, r[1], r[2], r[3]], st, "List row", Align::Start);
    }
    s.common(Common::SideBar, [268, y, 448, y + 132], NONE);
    for (i, st) in [NONE, HOT, SELECTED, FOCUSED].into_iter().enumerate() {
        let r = [276, y + 8 + i as i32 * 28, 440, y + 36 + i as i32 * 28];
        s.common(Common::SideItem, r, st);
        let icon = theme.side_icon(Common::SideItem, st.when(i > 0, ACTIVE)).unwrap();
        s.t.fill([284, r[1] + 6, 300, r[1] + 22], icon);
        s.env.label_text(s.t, theme.side_text(st), Part::Common(Common::SideItem), st, "Side item", [308, r[1], r[2], r[3]], Align::Start);
    }
    for (i, st) in [SELECTED, HOT].into_iter().enumerate() {
        let r = [456, y + i as i32 * 54, 530, y + 52 + i as i32 * 54];
        s.common(Common::RailItem, r, st);
        s.text(Part::Common(Common::RailItem), r, st, "Rail", Align::Centre);
    }
    s.common(Common::NavigationBar, [540, y, 750, y + 56], NONE);
    for (i, st) in [SELECTED, HOT, NONE].into_iter().enumerate() {
        let r = [544 + i as i32 * 68, y + 4, 608 + i as i32 * 68, y + 52];
        s.common(Common::NavigationItem, r, st);
        s.text(Part::Common(Common::NavigationItem), r, st, "Item", Align::Centre);
    }
    s.common(Common::ToolBar, [540, y + 62, 750, y + 96], NONE);
    s.common(Common::CommandBar, [540, y + 97, 750, y + 108], NONE);
    s.common(Common::StatusBar, [540, y + 110, 750, y + 132], NONE);
    s.text(Part::Common(Common::StatusBar), [548, y + 110, 750, y + 132], NONE, "Status", Align::Start);
    y += 144;
    // menus: bar with an open title, popup with every item state
    s.part(Part::MenuBar, [8, y, 290, y + 24], NONE);
    for (i, st) in [NONE, OPEN, NONE, DISABLED].into_iter().enumerate() {
        let r = [12 + i as i32 * 60, y, 68 + i as i32 * 60, y + 24];
        s.labelled(Part::MenuItem, r, st, "Menu");
    }
    let top = y + 34;
    s.part(Part::MenuPopup, [30, top, 230, top + 132], NONE);
    let mut row = top + 5;
    for (i, st) in [NONE, HOT, NONE, DISABLED, NONE].into_iter().enumerate() {
        if i == 2 {
            s.part(Part::MenuSeparator, [35, row, 225, row + 11], NONE);
            row += 11;
        }
        let r = [35, row, 225, row + 22];
        s.part(Part::MenuItem, r, st);
        s.text(Part::MenuItem, [57, row, 225, row + 22], st, "Menu item", Align::Start);
        if i < 2 || i == 3 {
            s.part(Part::MenuCheck, [40, row + 5, 52, row + 17], st);
        }
        if i != 3 && i > 0 {
            s.part(Part::MenuArrow, [210, row + 6, 220, row + 16], st);
        }
        row += 22;
    }
    // cards, group box, expander
    for (i, kind) in [CardKind::Filled, CardKind::Elevated, CardKind::Outlined].into_iter().enumerate() {
        let x = 310 + i as i32 * 92;
        s.common(Common::Card(kind), [x, y, x + 80, y + 56], if i == 2 { HOT } else { NONE });
    }
    s.part(Part::GroupBox, [590, y, 750, y + 56], NONE);
    s.common(Common::ExpanderHeader, [310, y + 66, 450, y + 92], OPEN);
    s.text(Part::Common(Common::ExpanderHeader), [320, y + 66, 450, y + 92], OPEN, "Panel", Align::Start);
    s.common(Common::ExpanderBody, [310, y + 92, 450, y + 130], NONE);
    s.common(Common::ExpanderHeader, [310, y + 138, 450, y + 164], FOCUSED);
    s.common(Common::TreeToggle, [430, y + 72, 444, y + 86], OPEN);
    s.common(Common::TreeToggle, [430, y + 144, 444, y + 158], NONE);
    s.common(Common::TaskPane, [458, y + 66, 580, y + 164], NONE);
    s.labelled(Part::Common(Common::TaskPaneHeader), [464, y + 70, 574, y + 94], HOT, "Tasks");
    s.common(Common::TaskPaneBody, [464, y + 96, 574, y + 158], NONE);
    // calendar
    for (i, st) in [NONE, HOT, SELECTED, State::DEFAULT, FOCUSED, DISABLED].into_iter().enumerate() {
        let x = 590 + (i as i32 % 3) * 32;
        let r = [x, y + 66 + (i as i32 / 3) * 32, x + 28, y + 94 + (i as i32 / 3) * 32];
        s.labelled(Part::Common(Common::CalendarDay), r, st, "7");
    }
    y += 176;
    // floating surfaces
    s.labelled(Part::Common(Common::Tooltip), [16, y + 8, 116, y + 30], NONE, "Tooltip");
    s.common(Common::Dialog { foot: 0 }, [140, y + 8, 360, y + 88], NONE);
    s.text(Part::Common(Common::Dialog { foot: 0 }), [160, y + 16, 340, y + 40], NONE, "Dialog", Align::Start);
    s.labelled(Part::Common(Common::Button(ButtonKind::Standard)), [168, y + 52, 244, y + 76], NONE, "Cancel");
    s.labelled(Part::PushButton, [252, y + 52, 340, y + 76], State::DEFAULT, "OK");
    s.labelled(Part::Common(Common::Snackbar), [382, y + 30, 540, y + 66], NONE, "Snackbar");
    // scroll bars, grip, focus, edge, frame border, scrim
    s.t.fill([560, y, 640, y + 90], theme.color(ColorRole::View));
    s.part(Part::Scroll { part: ScrollPart::Track, vertical: true }, [560, y, 574, y + 90], NONE);
    s.part(Part::Scroll { part: ScrollPart::Thumb, vertical: true }, [560, y + 10, 574, y + 50], NONE);
    s.part(Part::Scroll { part: ScrollPart::Track, vertical: true }, [578, y, 592, y + 90], NONE);
    s.part(Part::Scroll { part: ScrollPart::Thumb, vertical: true }, [578, y + 30, 592, y + 80], PUSHED);
    s.part(Part::Scroll { part: ScrollPart::Track, vertical: false }, [596, y + 76, 640, y + 90], NONE);
    s.part(Part::Scroll { part: ScrollPart::Thumb, vertical: false }, [600, y + 76, 630, y + 90], HOT);
    s.part(Part::Scroll { part: ScrollPart::ArrowStart, vertical: true }, [600, y, 614, y + 14], NONE);
    s.part(Part::Scroll { part: ScrollPart::ArrowEnd, vertical: false }, [618, y, 632, y + 14], NONE);
    s.part(Part::SizeGrip, [622, y + 56, 636, y + 70], NONE);
    s.part(Part::FocusRect, [650, y + 4, 700, y + 28], NONE);
    let edge = Edge { outer: Bevel::Sunken, inner: Bevel::None, sides: Sides::ALL, fill: true };
    s.part(Part::Edge(edge), [710, y + 4, 750, y + 28], NONE);
    s.part(Part::WindowBorder { kind: BorderKind::Sizing, width: 3 }, [650, y + 36, 700, y + 66], NONE);
    s.common(Common::Scrim, [710, y + 36, 750, y + 66], NONE);
}

const CONTROLS_HEIGHT: i32 = 906;

fn controls_sheet(theme: &Macos, t: &mut dyn Target) {
    let env = Env::new(Box::new(theme.clone()), Box::new(theme.clone()), Box::<BlockText>::default());
    controls(&mut Sheet { env, t }, theme);
}

/// One small window: the frame, its title and the three lights.
#[allow(clippy::too_many_arguments)]
fn window(s: &mut Sheet<'_>, theme: &Macos, r: Rect, caption: i32, border: i32, state: State, buttons: [State; 3], title: &str) {
    s.common(Common::WindowBack { caption, border }, r, state);
    s.part(Part::Caption, [r[0] + border, r[1] + border, r[2] - border, r[1] + border + caption], state);
    let shape = theme.caption();
    let top = r[1] + border;
    let margin = if caption > shape.height { shape.unified_margin } else { shape.margin };
    let y = top + (caption - shape.button_height) / 2;
    s.common(Common::CaptionGroup, [r[0] + margin, y, r[0] + margin + 60, y + 14], state);
    for (i, (button, extra)) in shape.order.iter().zip(buttons).enumerate() {
        let x = r[0] + margin + i as i32 * (shape.width + shape.gap);
        s.common(Common::CaptionButton(*button, Place::of(i, 3)), [x, y, x + shape.width, y + shape.button_height], state.with(extra));
    }
    let band = [r[0] + border, top, r[2] - border, top + caption];
    s.text(Part::Common(Common::WindowBack { caption, border }), band, state, title, Align::Centre);
    s.t.fill([r[0] + border, top + caption, r[2] - border, r[3] - border], theme.color(ColorRole::Window));
    s.labelled(Part::PushButton, [r[2] - 96, r[3] - 36, r[2] - 16, r[3] - 12], state.without(ACTIVE).with(State::DEFAULT), "OK");
}

const FRAMES_HEIGHT: i32 = 496;

fn frames_sheet(t: &mut dyn Target) {
    t.fill([0, 0, 760, FRAMES_HEIGHT], 0x5A7A9A);
    for (column, theme) in [light(), dark()].iter().enumerate() {
        let env = Env::new(Box::new(theme.clone()), Box::new(theme.clone()), Box::<BlockText>::default());
        let mut s = Sheet { env, t: &mut *t };
        let x = 14 + column as i32 * 376;
        let at = |row: i32, h: i32| [x, row, x + 356, row + h];
        window(&mut s, theme, at(14, 100), 32, 1, ACTIVE, [NONE; 3], "Active window");
        window(&mut s, theme, at(124, 100), 32, 1, NONE, [NONE; 3], "Inactive window");
        window(&mut s, theme, at(234, 80), 32, 1, ACTIVE, [HOT; 3], "Pointer on lights");
        // pressed close, disabled minimize, restore in place of maximize
        window(&mut s, theme, at(324, 80), 56, 1, ACTIVE, [PUSHED.with(HOT), DISABLED, HOT], "Unified, 56");
        window(&mut s, theme, at(414, 70), 32, 0, ACTIVE, [NONE; 3], "Maximized");
        for (i, b) in [CaptionButton::Restore, CaptionButton::Help].into_iter().enumerate() {
            let bx = x + 280 + i as i32 * 24;
            s.common(Common::CaptionButton(b, Place::Only), [bx, 423, bx + 14, 437], ACTIVE.with(HOT));
        }
    }
}

#[test]
fn control_sheets() {
    for (name, theme) in [("controls-light", light()), ("controls-dark", dark())] {
        let image = assert_tiles_equal((760, CONTROLS_HEIGHT), (53, 37), name, |t| controls_sheet(&theme, t));
        check(env!("CARGO_MANIFEST_DIR"), name, &image);
    }
}

#[test]
fn window_sheet() {
    let image = assert_tiles_equal((760, FRAMES_HEIGHT), (53, 37), "windows", frames_sheet);
    check(env!("CARGO_MANIFEST_DIR"), "windows", &image);
}

/// The last column header has nothing to be divided from, its title has the
/// weight of the theme, and without a surface of the reverse colour the action
/// of a snackbar has the colour of its message.
#[test]
fn headers_and_the_action_of_a_snackbar() {
    for mut theme in [light(), dark()] {
        assert_last_header(&theme, true);
        assert_eq!(theme.header_text(), TextRole::Strong);
        for text in [None, Some(Value::Color(0x0012_3456))] {
            assert!(theme.set_token("uui.color.text", text));
            let message = theme.label(Part::Common(Common::Snackbar), State::ACTIVE, theme.default_colors()).color;
            assert_eq!(theme.color(ColorRole::InverseLink), rgb(message), "{} {text:?}", theme.name());
        }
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
fn what_answers_the_hand_is_there_at_once() {
    let s = light();
    let asks = |part, state, on| s.moves(Change { animation: Animation::State, part, state, on });
    for part in [Part::PushButton, Part::CheckBox, Part::Common(Common::IconButton(IconButtonKind::Standard))] {
        assert_eq!(asks(part, PUSHED, true), None, "{part:?}");
        assert!(asks(part, PUSHED, false).is_some_and(|m| m.length() <= 200), "{part:?}");
    }
    for on in [true, false] {
        for part in [Part::MenuItem, Part::Common(Common::ListRow), Part::Common(Common::SideItem)] {
            assert_eq!([HOT, PUSHED, SELECTED].map(|b| asks(part, b, on)), [None; 3], "{part:?}");
        }
    }
    // a menu is there at once, and goes little by little
    assert!(s.passage(Part::MenuPopup, true).is_none());
    assert!(s.passage(Part::MenuPopup, false).fade.is_some());
    // nothing here keeps anybody waiting
    let how = [motion::RELEASE, motion::HOVER, motion::FOCUS, motion::MARK, motion::SWITCH, motion::PILL, motion::EXPAND, motion::SCROLL, motion::PROGRESS, motion::MENU_CLOSE];
    assert!(how.iter().chain([&motion::SHEET.0, &motion::SHEET.1, &motion::SIDE.0, &motion::SIDE.1]).all(|m| m.length() <= 250));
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

/// The sizes of the system, `docs/temas.md` §3.2: 24, 28 and 36 with the label of 13 points, and nothing higher.
#[test]
fn buttons_have_the_sizes_of_the_system() {
    let mut s = Macos::default();
    let all = ButtonSize::ALL.map(|z| s.button(Some(z)));
    assert_eq!(all.map(|m| m.height), [20, 24, 28, 36, 36]);
    assert!(all.iter().all(|m| m.text == TextRole::Button && m.icon <= 16));
    assert_eq!(s.button(None), s.button(Some(ButtonSize::Small)));
    for z in ButtonSize::ALL {
        for w in [IconButtonWidth::Narrow, IconButtonWidth::Default, IconButtonWidth::Wide] {
            let m = s.icon_button(Some(z), w);
            assert!(m.height <= 36 && m.width >= m.height, "{z:?} {w:?}");
        }
    }
    // one the app made higher takes the others with it
    s.set_token("uui.size.button", Some(Value::Px(48)));
    assert_eq!(ButtonSize::ALL.map(|z| s.button(Some(z)).height), [40, 48, 56, 72, 72]);
}

/// A split button is the whole one with a line in it.
#[test]
fn a_split_button_is_one_piece() {
    for s in [Macos::default(), Macos::new(true, ACCENT_DARK)] {
        for kind in [ButtonKind::Standard, ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined, ButtonKind::Elevated] {
            for h in [24, 36] {
                let paint = |t: &mut dyn Target, part, r| _ = s.draw(t, Part::Common(part), r, State::NONE, s.default_colors());
                let whole = shot(140, 60, 0x0080_8080, |t| paint(t, Common::Button(kind), [10, 10, 130, 10 + h]));
                let form = ButtonForm { size: None, square: false, toggle: false };
                let half = |place| Common::JoinedButton { kind, form, place, joint: Joint::Split };
                let two = shot(140, 60, 0x0080_8080, |t| {
                    paint(t, half(Place::First), [10, 10, 100, 10 + h]);
                    paint(t, half(Place::Last), [100, 10, 130, 10 + h]);
                });
                let apart: Vec<i32> = (0..140 * 60).filter(|i| whole.pixels[*i as usize] != two.pixels[*i as usize]).map(|i| i % 140).collect();
                assert!(!apart.is_empty() && apart.iter().all(|x| *x == 100), "{kind:?} {h}: {apart:?}");
            }
        }
    }
}

/// The measures of the ribbon and of the movable toolbars (`docs/ribbon.md` §3).
#[test]
fn measures_of_the_tools() {
    let theme = light();
    let sizes = [Size::Tool, Size::ToolWidth, Size::ToolIcon, Size::ToolIconLarge, Size::RibbonTitle, Size::LooseTitle].map(|s| theme.size(s));
    assert_eq!(sizes, [24, 24, 16, 28, 17, 20]);
    assert_eq!(
        theme.tools(),
        uui_theme::ToolShape { tabs: uui_theme::RibbonTabs::Alone, turn: uui_theme::TabTurn { fades: true, ..uui_theme::TabTurn::NONE }, bar_pad: [4, 2, 4, 2], dock_pad: [8, 3, 8, 7], bar_gap: 6, separator: [7, 14], loose_pad: [5, 1, 5, 5], loose_ends: 5,
            groups_in_menu: true, locked_fills: false, ..uui_theme::ToolShape::BASE }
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
