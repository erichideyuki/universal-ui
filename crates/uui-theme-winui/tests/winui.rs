// SPDX-License-Identifier: MPL-2.0

//! The ported tables against `ORIGEM.md`, coverage of every part, the middle of
//! every mark at every scale, partial painting and the reference sheets.

use uui_core::{Align, Env, corner_clips};
use uui_render_soft::Pixels;
use uui_scene::{Rect, Rgb, Scale, Target, shape};
use uui_testkit::every::{assert_last_header, assert_reach, assert_tiles_equal, every_part};
use uui_testkit::marks::{MARGIN, SCALES, extent, part_shot, weight_centre};
use uui_testkit::{BlockText, Shot, check, shot};
use uui_theme::{
    Animation, Bevel, BorderKind, ButtonKind, CaptionAlign, CaptionButton, CardKind, Change, ColorRole, Common, Corner, Drawn, Edge, Fade, FieldKind, GroupTitle,
    IconButtonKind, Mark, Move, Moving, ONE, Part, Passage, Place, ScrollPart, Side, Sides, Size, State, Style, TextRole, Theme, Token, Value, rgb,
};
use uui_theme_winui::{ACCENT, WinUi, measures, resources};

const HOT: State = State::HOT;
const PUSHED: State = State::PUSHED;
const FOCUSED: State = State::FOCUSED;
const DISABLED: State = State::DISABLED;
const CHECKED: State = State::CHECKED;
const SELECTED: State = State::SELECTED;
const ACTIVE: State = State::ACTIVE;
const OPEN: State = State::OPEN;
const NONE: State = State::NONE;
const FIELD: Part = Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None });

fn light() -> WinUi {
    WinUi::new(false, ACCENT)
}

fn dark() -> WinUi {
    WinUi::new(true, ACCENT)
}

/// What `0xAARRGGBB` gives over `under`.
fn over(under: Rgb, c: u32) -> Rgb {
    shape::mix(under, c & 0x00FF_FFFF, (c >> 24) as u8)
}

fn near(a: Rgb, b: Rgb) -> bool {
    [0, 8, 16].iter().all(|s| ((a >> s & 255) as i32 - (b >> s & 255) as i32).abs() <= 1)
}

// ----- the tables -----

/// `ORIGEM.md` has the name and both values of every ported colour, and no
/// other.
#[test]
fn the_colour_table_is_the_one_in_origem() {
    let origem = include_str!("../ORIGEM.md");
    let rows = origem.lines().filter(|l| l.contains("Color") && l.split('|').count() == 5 && l.split('|').nth(2).is_some_and(|c| c.trim().len() == 8));
    assert_eq!(rows.count(), resources::NAMES.len());
    for (name, light, dark) in resources::NAMES {
        let row = format!("| {name} | {light:08X} | {dark:08X} |");
        assert!(origem.contains(&row), "{row}");
    }
}

/// Some of the values that make it WinUI, written again from the source.
#[test]
fn the_colours_are_those_of_the_source() {
    let (l, d) = (resources::LIGHT, resources::DARK);
    assert_eq!((l.base, d.base), (0xFFF3_F3F3, 0xFF20_2020));
    assert_eq!((l.layer, d.layer), (0x80FF_FFFF, 0x4C3A_3A3A));
    assert_eq!((l.control, l.control_hot, l.control_pushed), (0xB3FF_FFFF, 0x80F9_F9F9, 0x4DF9_F9F9));
    assert_eq!((d.control, d.control_hot, d.control_pushed), (0x0FFF_FFFF, 0x15FF_FFFF, 0x08FF_FFFF));
    assert_eq!((l.focus_outer, l.focus_inner), (0xE400_0000, 0xB3FF_FFFF));
    // the shades the host gives the default accent
    let (light, dark) = (light(), dark());
    assert_eq!((light.color(ColorRole::Accent), dark.color(ColorRole::Accent)), (0x0067C0, 0x4CC2FF));
    assert_eq!((light.color(ColorRole::Link), dark.color(ColorRole::Link)), (0x003E92, 0x99EBFF));
    assert_eq!((light.color(ColorRole::OnAccent), dark.color(ColorRole::OnAccent)), (0x00FF_FFFF, 0));
    assert_eq!((light.color(ColorRole::View), dark.color(ColorRole::View)), (0x00F9_F9F9, 0x0028_2828));
    assert_eq!(light.color(ColorRole::Selection), ACCENT);
}

/// Our rule for the shades, on the default accent, has the luma of the real ones.
#[test]
fn shades_of_any_accent_follow_those_of_the_default() {
    // one step away, so that the table is not used
    let (made, real) = (measures::shades(ACCENT + 1), measures::ACCENT_SHADES);
    for (a, b) in [
        (made.light1, real.light1), (made.light2, real.light2), (made.light3, real.light3),
        (made.dark1, real.dark1), (made.dark2, real.dark2), (made.dark3, real.dark3),
    ] {
        assert!((luma(a) - luma(b)).abs() <= 3, "{a:06X} {b:06X}");
    }
}

#[test]
fn caption_shape_is_the_windows_11_frame() {
    let c = light().caption();
    assert_eq!((c.height, c.width, c.close_width, c.button_height, c.gap), (32, 46, 46, 32, 0));
    assert_eq!((c.radius, c.bottom_radius, c.border, c.side), (8, 8, 1, Side::Right));
    assert_eq!(c.align, CaptionAlign::Stretch { most: 48 });
    assert!(c.icon && c.joins && !c.centre_title && !c.group_hover && !c.system_box);
}

#[test]
fn measures_follow_the_source() {
    let s = light();
    let sizes = [
        (Size::Button, 32), (Size::Field, 32), (Size::Select, 32), (Size::Check, 20), (Size::Radio, 20), (Size::SwitchWidth, 40),
        (Size::SwitchHeight, 20), (Size::SliderThumb, 22), (Size::SliderTrack, 32), (Size::Progress, 3), (Size::Tab, 32), (Size::Row, 40),
        (Size::TreeRow, 32), (Size::MenuItem, 33), (Size::MenuBar, 40), (Size::ToolBar, 48), (Size::SideItem, 40), (Size::ScrollBar, 12),
        (Size::IconButton, 36), (Size::IconButtonWidth, 40), (Size::DialogPad, 24), (Size::Gap, 8), (Size::CalendarDay, 40),
    ];
    for (size, want) in sizes {
        assert_eq!(s.size(size), want, "{size:?}");
    }
    let corners = [Corner::Button, Corner::Field, Corner::Check, Corner::Row, Corner::MenuItem, Corner::Tooltip, Corner::Card, Corner::Menu, Corner::Dialog];
    assert_eq!(corners.map(|c| s.corner(c)), [4, 4, 4, 4, 4, 4, 8, 8, 8]);
    let font = |r| (s.text(r).size, s.text(r).line, s.text(r).weight);
    assert_eq!(font(TextRole::Body), (14, 20, 400));
    assert_eq!(font(TextRole::Strong), (14, 20, 600));
    assert_eq!(font(TextRole::Small), (12, 16, 400));
    assert_eq!(font(TextRole::Tab), (12, 16, 400));
    assert_eq!(font(TextRole::Segment), (14, 20, 400));
    assert_eq!(font(TextRole::Title), (20, 28, 600));
    assert_eq!(font(TextRole::Headline), (28, 36, 600));
    assert_eq!(s.text(TextRole::Body).faces, ["Segoe UI Variable Text", "Segoe UI Variable", "Segoe UI"]);
    assert!(!s.list_check() && !light().dark() && dark().dark());
    assert_eq!((s.name(), WinUi::default().color(ColorRole::Accent)), ("WinUI 3", s.color(ColorRole::Accent)));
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
    assert_eq!(face(&[]), 0xF3F3F3);
}

#[test]
fn every_part_is_done_in_every_state() {
    let states = [NONE, HOT, PUSHED, FOCUSED, DISABLED, CHECKED, SELECTED, OPEN, ACTIVE, State::DEFAULT, State::MIXED, State::ERROR];
    for s in [light(), dark()] {
        for part in every_part() {
            if matches!(part, Part::Common(c) if c.is_rare()) {
                continue;
            }
            // the marks of tabs and segments are in their items
            if let Part::Common(Common::Mark(mark)) = part {
                assert_eq!(s.draws(Common::Mark(mark)), s.slides(mark));
                if !s.slides(mark) {
                    continue;
                }
            }
            assert!(!matches!(part, Part::Common(c) if !s.draws(c)));
            for state in states {
                let mut pixels = vec![0; 64 * 48];
                let mut t = Pixels::new(&mut pixels, 64, 48);
                assert_eq!(s.draw(&mut t, part, [2, 2, 62, 46], state, s.default_colors()), Drawn::Done, "{part:?} {state:?}");
                // degenerate rectangles must not panic
                for r in [[5, 5, 5, 5], [5, 5, 6, 6], [5, 5, 40, 6], [40, 5, 41, 40], [5, 5, 9, 8]] {
                    s.draw(&mut t, part, r, state, s.default_colors());
                    s.draw(&mut t, part, r, state.with(CHECKED).with(FOCUSED), s.default_colors());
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
        for part in [Part::PushButton, Part::CheckBox, Part::Common(Common::IconButton(IconButtonKind::Standard))] {
            assert_eq!(s.reach(part), measures::FOCUS_REACH);
        }
        for part in [FIELD, Part::MenuItem, Part::Common(Common::ListRow), Part::Common(Common::SideItem), Part::Common(Common::Tab(Place::Only))] {
            assert_eq!(s.reach(part), 0);
        }
        assert_eq!(s.reach(Part::Common(Common::Dialog { foot: 0 })), s.spill());
        assert!(s.set_token("uui.effect.shadow", Some(Value::Number(0))));
        assert_eq!((s.reach(Part::Common(Common::Dialog { foot: 0 })), s.spill()), (0, measures::FOCUS_REACH));
    }
}

#[test]
fn the_client_area_of_a_window_is_left_alone() {
    for (caption, border) in [(32, 1), (0, 1), (32, 0), (0, 0)] {
        let s = dark();
        let out = shot(200, 120, 0x00FF_00FF, |t| {
            s.draw(t, Part::Common(Common::WindowBack { caption, border }), [0, 0, 200, 120], ACTIVE, s.default_colors());
        });
        for y in caption + border..120 - border {
            for x in border..200 - border {
                // the curve of the line in the corners of a window with no band
                let corner = !(8..112).contains(&y) && !(8..192).contains(&x);
                assert!(corner || out.at(x, y) == 0x00FF_00FF, "({x}, {y})");
            }
        }
        assert_eq!(out.at(0, 0) == 0x00FF_00FF, border > 0 || caption == 0, "{caption} {border}");
        assert_eq!(out.at(0, 60) == 0x00FF_00FF, border == 0);
    }
}

#[test]
fn edges_follow_the_measured_contract() {
    uui_testkit::every::assert_edges(&light());
}

fn luma(c: Rgb) -> i32 {
    let (r, g, b) = ((c >> 16 & 255) as i32, (c >> 8 & 255) as i32, (c & 255) as i32);
    (r * 30 + g * 59 + b * 11) / 100
}

#[test]
fn labels_are_readable_on_what_is_painted() {
    let common = [
        Common::Button(ButtonKind::Filled), Common::Button(ButtonKind::Tonal), Common::Button(ButtonKind::Outlined), Common::Button(ButtonKind::Text),
        Common::Button(ButtonKind::Elevated), Common::IconButton(IconButtonKind::Standard), Common::IconButton(IconButtonKind::Filled),
        Common::IconButton(IconButtonKind::Tonal), Common::Segment(Place::Middle), Common::Tab(Place::Only), Common::Chip, Common::ListRow, Common::SideItem,
        Common::RailItem, Common::NavigationItem, Common::CalendarDay, Common::Fab, Common::Badge, Common::MenuTitle, Common::BreadcrumbSegment,
        Common::ColumnHeader(Place::First), Common::StatusBar, Common::Tooltip, Common::Snackbar, Common::Dialog { foot: 0 }, Common::ExpanderHeader,
    ];
    let parts = [Part::PushButton, Part::MenuItem].into_iter().chain(common.map(Part::Common));
    for part in parts {
        for s in [light(), dark()] {
            for state in [NONE, HOT, PUSHED, SELECTED, SELECTED.with(HOT), CHECKED, CHECKED.with(PUSHED), State::DEFAULT, State::DEFAULT.with(SELECTED), OPEN] {
                let out = part_shot(&s, part, (60, 32), state, s.color(ColorRole::Window));
                let label = rgb(s.label(part, state, s.default_colors()).color);
                let under = out.at(MARGIN + 30, MARGIN + 12);
                // a pressed label fades in the original too: 0.45 of black, or 0.7 and 0.5 of the text on the accent
                let least = if state.has(PUSHED) { 60 } else { 100 };
                assert!((luma(label) - luma(under)).abs() >= least, "{part:?} {state:?} dark {}: {label:06X} on {under:06X}", s.dark());
            }
        }
    }
}

// ----- what makes it WinUI -----

/// The faces are translucent: the same button is right over any surface.
#[test]
fn a_button_is_translucent() {
    for s in [light(), dark()] {
        let c = *s.resources();
        for back in [s.color(ColorRole::Window), s.color(ColorRole::View), 0x0040_80C0] {
            for (state, face) in [(NONE, c.control), (HOT, c.control_hot), (PUSHED, c.control_pushed), (DISABLED, c.control_disabled)] {
                let at = part_shot(&s, Part::PushButton, (60, 32), state, back).at(MARGIN + 30, MARGIN + 16);
                assert!(near(at, over(back, face)), "{state:?}: {at:06X}");
            }
        }
    }
}

/// The line of a button is darker at the foot in the light scheme and lighter at
/// the top in the dark one; pressed or disabled it is flat.
#[test]
fn the_elevation_border_is_a_gradient() {
    for s in [light(), dark()] {
        let (c, back) = (*s.resources(), s.color(ColorRole::Window));
        let ends = |state| {
            let out = part_shot(&s, Part::PushButton, (60, 32), state, back);
            (out.at(MARGIN + 30, MARGIN), out.at(MARGIN + 30, MARGIN + 31))
        };
        let (plain, strong) = (over(back, c.stroke), over(back, c.stroke_strong_end));
        assert_eq!(ends(NONE), if s.dark() { (strong, plain) } else { (plain, strong) });
        assert_eq!((ends(PUSHED), ends(DISABLED)), ((plain, plain), (plain, plain)));
        // the accent button has its own, dark at the foot in both
        let out = part_shot(&s, Part::PushButton, (60, 32), State::DEFAULT, back);
        assert_eq!(out.at(MARGIN + 30, MARGIN + 31), over(s.color(ColorRole::Accent), c.accent_stroke_end));
    }
}

/// One strong line at the foot of a field, which in use is the accent, 2 thick.
#[test]
fn a_field_has_its_line_at_the_foot() {
    for scale in SCALES {
        for mut s in [light(), dark()] {
            s.set_scale(scale);
            let (back, h) = (s.color(ColorRole::View), scale.px(32));
            let column = |state| {
                let out = part_shot(&s, FIELD, (scale.px(80), h), state, back);
                (0..h).map(|y| out.at(MARGIN + scale.px(40), MARGIN + y)).collect::<Vec<_>>()
            };
            let (c, accent) = (*s.resources(), s.color(ColorRole::Accent));
            assert_eq!(*column(NONE).last().unwrap(), over(back, c.strong_stroke), "{scale:?}");
            let used = column(FOCUSED);
            let lines = used.iter().rev().take_while(|p| **p == accent).count() as i32;
            assert_eq!(lines, scale.stroke(2), "{scale:?}");
            assert!(near(used[h as usize / 2], over(back, c.control_input)));
            assert_eq!(*column(DISABLED).last().unwrap(), over(back, c.stroke));
            assert_eq!(*column(FOCUSED.with(State::ERROR)).last().unwrap(), c.critical & 0x00FF_FFFF);
        }
    }
}

/// How wide the mark is in the middle row, in pixels: what is not the colour
/// of the face, which is that of the pixel `from` the left.
fn mark_width(s: &WinUi, part: Part, (w, h): (i32, i32), state: State, from: i32) -> i32 {
    let out = part_shot(s, part, (w, h), state, s.color(ColorRole::Window));
    let at = |x: i32| out.at(MARGIN + x, MARGIN + h / 2);
    (from..w - 2).filter(|x| at(*x) != at(from)).count() as i32
}

#[test]
fn the_dots_and_knobs_grow_and_shrink() {
    for s in [light(), dark()] {
        let mut s = s;
        s.set_token("uui.effect.shadow", Some(Value::Number(0)));
        let dots = [NONE, HOT, PUSHED].map(|st| mark_width(&s, Part::RadioButton, (20, 20), CHECKED.with(st), 2));
        assert_eq!(dots, measures::RADIO_DOT);
        let switch = Part::Common(Common::Switch { position: 1000 });
        assert_eq!([NONE, HOT, PUSHED].map(|st| mark_width(&s, switch, (40, 20), st, 3)), [12, 14, 17]);
        // the dot of the slider: 10.3, 14 and 8.5, by the pixels it fills
        let dots = [NONE, HOT, PUSHED].map(|st| {
            let out = part_shot(&s, Part::Common(Common::SliderThumb), (22, 22), st, 0x00FF_FFFF);
            let middle = out.at(MARGIN + 11, MARGIN + 11);
            out.pixels.iter().filter(|p| **p == middle).count()
        });
        assert!(dots[1] > dots[0] && dots[0] > dots[2], "{dots:?}");
    }
}

/// The focus rectangle: 2 and 1, outside a control, covering nothing of it.
#[test]
fn the_focus_rectangle_covers_nothing_of_a_control() {
    for scale in SCALES {
        for mut s in [light(), dark()] {
            s.set_scale(scale);
            let (width, back) = (scale.px(measures::FOCUS_REACH), s.color(ColorRole::Window));
            for part in [Part::PushButton, Part::Common(Common::Chip), Part::Common(Common::Button(ButtonKind::Filled))] {
                let size = (scale.px(60), scale.px(32));
                let (rest, focused) = (part_shot(&s, part, size, NONE, back), part_shot(&s, part, size, FOCUSED, back));
                let (x, y) = (MARGIN + size.0 / 2, MARGIN + size.1 / 2);
                assert!((MARGIN..MARGIN + size.1).all(|y| rest.at(x, y) == focused.at(x, y)), "{part:?} {scale:?}");
                assert!((MARGIN..MARGIN + size.0).all(|x| rest.at(x, y) == focused.at(x, y)), "{part:?} {scale:?}");
                let e = extent(&focused, |c| c != back).unwrap();
                assert_eq!(e, [MARGIN - width, MARGIN - width, MARGIN + size.0 + width, MARGIN + size.1 + width], "{part:?} {scale:?}");
                assert_eq!(focused.at(x, MARGIN - width), over(back, s.resources().focus_outer));
                assert_eq!(focused.at(x, MARGIN - 1), over(back, s.resources().focus_inner));
            }
        }
    }
}

#[test]
fn a_selected_row_has_the_pill() {
    for s in [light(), dark()] {
        let (back, accent) = (s.color(ColorRole::View), s.color(ColorRole::Accent));
        for (part, item) in [(Common::ListRow, Common::ListRow), (Common::Mark(Mark::Side), Common::SideItem)].map(|(a, b)| (Part::Common(a), Part::Common(b))) {
            let pill = |state| extent(&part_shot(&s, part, (120, 40), state, back), |c| c == accent);
            assert_eq!(extent(&part_shot(&s, item, (120, 40), NONE, back), |c| c == accent), None);
            // 3 by 16, whose ends are round
            let e = pill(SELECTED).unwrap();
            assert_eq!((e[0], e[2]), (MARGIN, MARGIN + 3), "{part:?}");
            assert!(e[3] - e[1] <= 16 && e[3] - e[1] >= 14 && e[1] + e[3] == 2 * MARGIN + 40, "{e:?}");
            // only that of a list is shorter while pressed
            let pushed = pill(SELECTED.with(PUSHED)).unwrap();
            assert_eq!(pushed[3] - pushed[1] <= 10, part == Part::Common(Common::ListRow), "{pushed:?}");
            let label = |st| rgb(s.label(item, st, s.default_colors()).color);
            assert_eq!(label(SELECTED), s.color(ColorRole::Text));
        }
        // the current value of a list that drops
        assert!(extent(&part_shot(&s, Part::MenuItem, (120, 33), CHECKED, back), |c| c == accent).is_some());
    }
}

/// The buttons stand at the foot of a dialog, on the colour of the window.
#[test]
fn a_dialog_has_its_strip() {
    for s in [light(), dark()] {
        let out = part_shot(&s, Part::Common(Common::Dialog { foot: 80 }), (300, 200), ACTIVE, 0);
        let c = s.resources();
        let base = s.color(ColorRole::Window);
        let line = over(base, c.card_stroke);
        assert_eq!(out.at(MARGIN + 20, MARGIN + 190), base);
        assert_eq!(out.at(MARGIN + 20, MARGIN + 200 - 80), line);
        assert_eq!(out.at(MARGIN + 20, MARGIN + 200 - 82), over(base, c.layer_alt));
        // buttons under each other have a taller one, and a dialog without
        // buttons has none
        let tall = part_shot(&s, Part::Common(Common::Dialog { foot: 160 }), (300, 200), ACTIVE, 0);
        assert_eq!(tall.at(MARGIN + 20, MARGIN + 200 - 160), line);
        let none = part_shot(&s, Part::Common(Common::Dialog { foot: 0 }), (300, 200), ACTIVE, 0);
        assert!((2..198).all(|y| none.at(MARGIN + 20, MARGIN + y) == over(base, c.layer_alt)));
    }
}

/// The line between two tabs goes away beside the selected one, and there is
/// none before the first.
#[test]
fn the_line_between_tabs_goes_beside_the_selected_one() {
    for s in [light(), dark()] {
        let back = s.color(ColorRole::Window);
        let line = |place, state| part_shot(&s, Part::Common(Common::Tab(place)), (78, 32), state, back).at(MARGIN, MARGIN + 16) != back;
        assert!(line(Place::Middle, NONE) && line(Place::Last, NONE) && line(Place::Middle, DISABLED));
        assert!(!line(Place::First, NONE) && !line(Place::Only, NONE));
        assert!(!line(Place::Middle, State::AFTER_SELECTED));
        assert!(!line(Place::Middle, SELECTED) && !line(Place::Middle, HOT));
    }
}

/// A list to choose from is a button: its face, its border and the focus
/// rectangle around it, with no line at the foot.
#[test]
fn a_select_is_a_button() {
    for s in [light(), dark()] {
        let back = s.color(ColorRole::Window);
        let paint = |part, state| part_shot(&s, part, (120, 32), state, back);
        let select = Part::Common(Common::Select { kind: FieldKind::Outlined, notch: None });
        let button = Part::Common(Common::Button(ButtonKind::Standard));
        for state in [NONE, HOT, PUSHED, FOCUSED, DISABLED, OPEN] {
            assert_eq!(paint(select, state).pixels, paint(button, state).pixels, "{state:?}");
            assert_eq!(s.label(select, state, s.default_colors()).color, s.label(button, state, s.default_colors()).color, "{state:?}");
        }
        assert_eq!(s.reach(select), measures::FOCUS_REACH);
        assert_eq!(paint(select, State::ERROR).at(MARGIN, MARGIN + 16), s.color(ColorRole::Error));
        // the frame of a list has the same quiet line on the four sides
        let frame = paint(Part::Common(Common::ListFrame), NONE);
        let sides = [(60, 0), (60, 31), (0, 16), (119, 16)].map(|(x, y)| frame.at(MARGIN + x, MARGIN + y));
        assert_eq!(sides, [over(back, s.resources().card_stroke); 4]);
        assert_eq!(frame.at(MARGIN + 60, MARGIN + 16), s.color(ColorRole::View));
    }
}

/// While its list or menu is open a button is not pressed, even if the component
/// says so: the face of the rest, and for a bare one that of the pointer.
#[test]
fn an_open_button_is_not_pressed() {
    for s in [light(), dark()] {
        let back = s.color(ColorRole::Window);
        let paint = |part, state| part_shot(&s, part, (60, 32), state, back).pixels;
        let label = |part, state| s.label(part, state, s.default_colors()).color;
        let select = Common::Select { kind: FieldKind::Outlined, notch: None };
        for (part, like) in [(Common::Button(ButtonKind::Tonal), NONE), (select, NONE), (Common::IconButton(IconButtonKind::Standard), HOT), (Common::NavButton, HOT)] {
            let part = Part::Common(part);
            assert_eq!(paint(part, OPEN.with(PUSHED)), paint(part, like), "{part:?}");
            assert_eq!(label(part, OPEN.with(PUSHED)), label(part, NONE), "{part:?}");
        }
        // an open section of a task pane has no look of its own
        let header = Part::Common(Common::TaskPaneHeader);
        assert_eq!(paint(header, OPEN), paint(header, NONE));
        assert!(paint(header, OPEN.with(HOT)) != paint(header, OPEN));
    }
}

/// `CheckBoxCheckBackgroundStrokeUncheckedPressed` and that of the radio button
/// are the disabled line; `ToggleSwitchStrokeOffPressed` is not.
#[test]
fn the_line_of_a_pressed_box_is_weaker() {
    for s in [light(), dark()] {
        let (back, c) = (s.color(ColorRole::Window), *s.resources());
        let edge = |part, state| part_shot(&s, part, (20, 20), state, back).at(MARGIN + 10, MARGIN);
        for part in [Part::CheckBox, Part::RadioButton] {
            assert!(near(edge(part, NONE), over(back, c.strong_stroke)), "{part:?}");
            assert!(near(edge(part, PUSHED), over(back, c.strong_stroke_disabled)), "{part:?}");
        }
        let track = part_shot(&s, Part::Common(Common::Switch { position: 0 }), (40, 20), PUSHED, back);
        assert!(near(track.at(MARGIN + 20, MARGIN), over(back, c.strong_stroke)));
    }
}

/// `CircleElevationBorderBrush`: one colour above the middle, another below 0.7,
/// and in between a gradient.
#[test]
fn the_line_of_a_knob_is_a_gradient() {
    let mut s = light();
    s.set_scale(Scale::ratio(3, 1));
    let out = part_shot(&s, Part::Common(Common::Switch { position: 1000 }), (120, 60), NONE, 0x00F3_F3F3);
    let mut flat = s.clone();
    flat.set_token("uui.effect.shadow", Some(Value::Number(0)));
    let flat = part_shot(&flat, Part::Common(Common::Switch { position: 1000 }), (120, 60), NONE, 0x00F3_F3F3);
    // the knob goes from 12 to 48; along its right side, by row
    let differs = |y: i32| (MARGIN + 60..MARGIN + 120).any(|x| out.at(x, MARGIN + y) != flat.at(x, MARGIN + y));
    assert!((0..30).all(|y| !differs(y)) && differs(35) && differs(46));
    let foot = |y: i32| (MARGIN + 60..MARGIN + 120).map(|x| luma(flat.at(x, MARGIN + y)) - luma(out.at(x, MARGIN + y))).max().unwrap();
    assert!(foot(32) < foot(35) && foot(35) < foot(39), "{} {} {}", foot(32), foot(35), foot(39));
}

/// The text and the ring of the days, by `CalendarViewBaseItemChrome.cpp`.
#[test]
fn days_follow_the_source() {
    let day = Part::Common(Common::CalendarDay);
    for s in [light(), dark()] {
        let label = |state| rgb(s.label(day, state, s.default_colors()).color);
        let shades = s.shades();
        assert_eq!(label(SELECTED), if s.dark() { shades.light3 } else { shades.dark2 });
        assert_eq!(label(SELECTED.with(PUSHED)), if s.dark() { shades.light2 } else { shades.dark1 });
        assert_eq!((label(HOT), label(PUSHED)), (s.color(ColorRole::Text), s.color(ColorRole::TextDim)));
        // today keeps its text while pressed
        assert_eq!(label(State::DEFAULT.with(PUSHED)), s.color(ColorRole::OnAccent));
        // the ring goes away while pressed
        let back = s.color(ColorRole::Window);
        let top = |state| part_shot(&s, day, (40, 40), state, back).at(MARGIN + 20, MARGIN + 1);
        assert_eq!(top(SELECTED), s.color(ColorRole::Accent));
        assert!((luma(top(SELECTED.with(PUSHED))) - luma(back)).abs() < 20);
    }
}

/// An item of the bar at the bottom that is selected has only its mark, and a
/// segment that is selected and pressed the text of the pointer.
#[test]
fn selected_items_of_a_top_bar_have_no_layer() {
    for s in [light(), dark()] {
        let back = s.color(ColorRole::Window);
        let paint = |state| part_shot(&s, Part::Common(Common::NavigationItem), (80, 56), state, back);
        assert_eq!(paint(SELECTED.with(HOT)).pixels, paint(SELECTED).pixels);
        assert!(paint(HOT).pixels != paint(NONE).pixels);
        let label = |state| rgb(s.label(Part::Common(Common::Segment(Place::First)), state, s.default_colors()).color);
        assert_eq!(label(SELECTED.with(PUSHED)), s.color(ColorRole::TextDim));
        assert!(near(label(PUSHED), over(back, s.resources().text_tertiary)));
    }
}

/// The line of the strip, that around the selected tab and that of the panel are
/// one, `TabViewBorderBrush`; the token of the lines changes them.
#[test]
fn the_lines_of_tabs_are_one() {
    for mut s in [light(), dark()] {
        let lines = |s: &WinUi| {
            let at = |part, x, y| part_shot(s, Part::Common(part), (80, 32), SELECTED, s.color(ColorRole::Window)).at(MARGIN + x, MARGIN + y);
            [at(Common::TabStrip, 40, 31), at(Common::Tab(Place::First), 40, 0), at(Common::TabPanel, 40, 0)]
        };
        assert_eq!(lines(&s), [over(s.resources().tertiary & 0x00FF_FFFF, s.resources().card_stroke); 3]);
        assert!(s.set_token("uui.color.line", Some(Value::Color(0x0011_2233))));
        assert_eq!(lines(&s), [0x0011_2233; 3]);
    }
}

/// The optical size of the type ramp: small at 12, text at 14, display from 20.
#[test]
fn the_faces_follow_the_type_ramp() {
    let s = light();
    for (role, face) in [(TextRole::Small, "Small"), (TextRole::Tab, "Small"), (TextRole::Body, "Text"), (TextRole::Strong, "Text"), (TextRole::Title, "Display"), (TextRole::Headline, "Display")] {
        let faces = s.text(role).faces;
        assert_eq!(faces[0].strip_prefix("Segoe UI Variable "), Some(face), "{role:?}");
        assert_eq!(faces.last(), Some(&"Segoe UI"));
    }
}

#[test]
fn a_group_and_an_expander_follow_the_source() {
    for s in [light(), dark()] {
        assert_eq!(s.group_title(), GroupTitle::Above { text: TextRole::Body, indent: 0 });
        assert_eq!(s.expander_icon(NONE), Some(s.color(ColorRole::Text)));
        assert_eq!(s.expander_icon(DISABLED), Some(s.color(ColorRole::TextDisabled)));
        assert_eq!(s.size(Size::ExpanderHeader), 48);
    }
}

#[test]
fn the_close_button_is_red_and_follows_the_corner() {
    let s = light();
    let paint = |place, state| part_shot(&s, Part::Common(Common::CaptionButton(CaptionButton::Close, place)), (46, 32), state, 0x00FF_FFFF);
    let last = paint(Place::Last, ACTIVE.with(HOT));
    assert_eq!(last.at(MARGIN + 2, MARGIN + 2), 0x00C4_2B1C);
    assert_eq!(last.at(MARGIN + 45, MARGIN), 0x00FF_FFFF, "the corner of the window");
    assert_eq!(paint(Place::Middle, ACTIVE.with(HOT)).at(MARGIN + 45, MARGIN), 0x00C4_2B1C);
    // at rest it stands on whatever is behind
    assert_eq!(paint(Place::Last, ACTIVE).at(MARGIN + 2, MARGIN + 2), 0x00FF_FFFF);
}

#[test]
fn the_scroll_thumb_is_thin_until_it_is_used() {
    for scale in SCALES {
        let mut s = light();
        s.set_scale(scale);
        let thumb = Part::Scroll { part: ScrollPart::Thumb, vertical: true };
        let wide = |st| {
            let e = extent(&part_shot(&s, thumb, (scale.px(12), scale.px(60)), st, 0x00FF_FFFF), |c| c != 0x00FF_FFFF).unwrap();
            (e[0] - MARGIN, e[2] - MARGIN)
        };
        assert_eq!(wide(NONE).1 - wide(NONE).0, scale.px(2));
        let (from, to) = wide(PUSHED);
        assert_eq!(from, scale.px(12) - to, "{scale:?}: in the middle");
        // the pointer over the bar opens it, wherever in it
        assert_eq!(wide(State::NEAR), (from, to));
        let track = Part::Scroll { part: ScrollPart::Track, vertical: true };
        let shown = |st| extent(&part_shot(&s, track, (scale.px(12), scale.px(60)), st, 0x00FF_FFFF), |c| c != 0x00FF_FFFF).is_some();
        assert_eq!((shown(NONE), shown(State::NEAR)), (false, true));
    }
}

/// A translucent line is so in a large shape too, whose rows come in longer runs.
#[test]
fn the_line_of_a_large_thumb_is_translucent() {
    let mut s = light();
    s.set_scale(Scale::ratio(6, 1));
    let shot = part_shot(&s, Part::Common(Common::SliderThumb), (140, 140), NONE, s.color(ColorRole::Window));
    // away from the dot, which is the accent
    let darkest = (0..shot.width * 40).map(|i| luma(shot.at(i % shot.width, i / shot.width))).min();
    assert!(darkest > Some(150), "{darkest:?}");
}

// ----- movement -----

fn moving_shot(s: &WinUi, part: Part, size: (i32, i32), fade: Fade, back: Rgb) -> Shot {
    shot(size.0 + 2 * MARGIN, size.1 + 2 * MARGIN, back, |t| s.draw_moving(t, part, [MARGIN, MARGIN, MARGIN + size.0, MARGIN + size.1], &Moving { fade, inks: &[] }))
}

/// Every bit of the state, at the end of its way and at the start, paints what is painted at rest.
#[test]
fn a_movement_starts_and_ends_in_what_is_at_rest() {
    let bits = [HOT, PUSHED, DISABLED, CHECKED, State::MIXED, SELECTED, OPEN, State::NEAR];
    for (mut s, scale) in [(light(), Scale::ONE), (dark(), Scale::ONE), (light(), Scale::ratio(3, 2)), (dark(), Scale::ratio(5, 4))] {
        s.set_scale(scale);
        let back = s.color(ColorRole::Window);
        for part in every_part().into_iter().filter(|p| !matches!(p, Part::Common(c) if !s.draws(*c))) {
            // other shapes, or a square, for what is one
            let size = (scale.px(48), scale.px(if matches!(part, Part::Scroll { .. }) { 12 } else { 32 }));
            for bit in bits {
                for with in [NONE, HOT, CHECKED, SELECTED].into_iter().filter(|w| *w != bit) {
                    let (on, off) = (with.with(bit), with);
                    let (at, end) = (|state, fade| (part_shot(&s, part, size, state, back).pixels, moving_shot(&s, part, size, fade, back).pixels), ONE);
                    let there = |on: bool, state: State, share: i32| {
                        let moves = |shape| s.moves(Change { animation: if shape { Animation::Shape } else { Animation::State }, part, state: bit, on }).is_some();
                        let fade = Fade::rest(state);
                        [false, true].into_iter().filter(|shape| moves(*shape)).fold(fade, |f, shape| f.with(bit, shape, share))
                    };
                    let (rest, moved) = at(on, there(true, on, end));
                    assert!(rest == moved, "{part:?} {bit:?} with {with:?} at {scale:?}: it does not end in what is at rest");
                    let (rest, moved) = at(off, there(false, off, 0));
                    assert!(rest == moved, "{part:?} without {bit:?}, {with:?} at {scale:?}: it does not end in what is at rest");
                }
            }
        }
    }
}

/// `BrushTransition` of 83 ms in the buttons and none in the rows, the times of the switch, and two answers for the mark that
/// stretches.
#[test]
fn the_times_are_those_of_the_source() {
    let s = light();
    let ask = |animation, part, state, on| s.moves(Change { animation, part, state, on });
    let button = Part::Common(Common::Button(ButtonKind::Filled));
    for bit in [HOT, PUSHED, DISABLED] {
        assert_eq!(ask(Animation::State, button, bit, true), Some(Move::linear(83)));
        for still in [FIELD, Part::MenuItem, Part::CheckBox, Part::RadioButton, Part::Common(Common::ListRow), Part::Common(Common::SideItem)] {
            assert_eq!(ask(Animation::State, still, bit, true), None, "{still:?}");
        }
    }
    let switch = Part::Common(Common::Switch { position: 0 });
    assert_eq!(ask(Animation::Toggle, switch, NONE, true), Some(Move::bezier(367, [100, 900, 200, 1000])));
    assert_eq!(ask(Animation::Shape, switch, PUSHED, true), Some(Move::bezier(83, [0, 0, 0, 1000])));
    assert_eq!(ask(Animation::Toggle, Part::CheckBox, CHECKED, true).map(|m| m.length()), Some(317));
    let thumb = Part::Scroll { part: ScrollPart::Thumb, vertical: true };
    assert_eq!([true, false].map(|on| ask(Animation::Shape, thumb, State::NEAR, on).map(|m| (m.delay, m.ms))), [Some((400, 167)), Some((500, 167))]);
    let mark = Part::Common(Common::Mark(Mark::Side));
    let [front, back] = [true, false].map(|on| ask(Animation::Selection, mark, NONE, on).unwrap());
    assert!(front.length() == 200 && back.delay == 200 && back.length() == 600);
    let (open, shut) = (s.passage(Part::MenuPopup, true), s.passage(Part::MenuPopup, false));
    assert!(open.grow.is_some_and(|g| g.how.ms == 250) && open.fade.is_none() && shut == Passage { fade: Some(Move::linear(83)), ..Passage::NONE });
}

/// Between two items the mark is one, from its place in the first to its place in the second.
#[test]
fn the_mark_of_a_side_bar_stretches() {
    let s = light();
    let (back, accent) = (s.color(ColorRole::Window), s.color(ColorRole::Accent));
    let pill = |h| extent(&part_shot(&s, Part::Common(Common::Mark(Mark::Side)), (120, h), NONE, back), |c| c == accent).unwrap();
    let (one, three) = (pill(40), pill(120));
    assert_eq!((three[1], three[3]), (one[1], one[3] + 80));
}

#[test]
fn a_check_mark_is_drawn_from_its_start() {
    let s = light();
    let paint = |share| moving_shot(&s, Part::CheckBox, (20, 20), Fade::rest(CHECKED).with(CHECKED, false, share), 0xFF00FF);
    // the last column that the mark has reached
    let empty = paint(0);
    let right = |share| {
        let now = paint(share);
        (0..now.width).rev().find(|x| (0..now.height).any(|y| now.at(*x, y) != empty.at(*x, y))).unwrap_or(0)
    };
    let steps = [0, ONE / 4, ONE / 2, ONE * 3 / 4, ONE].map(right);
    assert!(steps[0] == 0 && steps.windows(2).all(|w| w[0] < w[1]), "{steps:?}");
}

// ----- marks, at every scale -----

fn scaled(mut s: WinUi, scale: Scale) -> WinUi {
    s.set_scale(scale);
    // the darker foot of a border is not part of its place
    assert!(s.set_token("uui.effect.shadow", Some(Value::Number(0))));
    s
}

/// The middle of what differs is the middle of the painted rectangle.
fn assert_middle(a: &Shot, b: &Shot, what: &str) {
    let (x, y) = weight_centre(a, b).expect(what);
    let (cx, cy) = (a.width * 32, a.height * 32);
    assert!((x - cx).abs() <= 2 && (y - cy).abs() <= 2, "{what}: middle at {x},{y} and not {cx},{cy} (1/64)");
}

fn blank((w, h): (i32, i32), back: Rgb) -> Shot {
    shot(w + 2 * MARGIN, h + 2 * MARGIN, back, |_| ())
}

#[test]
fn round_marks_are_in_the_middle() {
    for scale in SCALES {
        for base in [light(), dark()] {
            let s = scaled(base, scale);
            let back = s.color(ColorRole::Window);
            let size = |v: Size| scale.px(s.size(v));
            // the dash alone: against the same with the mark in the colour of the face
            let mut hidden = s.clone();
            assert!(hidden.set_token("uui.color.on-accent", Some(Value::Color(s.color(ColorRole::Accent)))));
            let side = (size(Size::Radio), size(Size::Radio));
            assert_middle(
                &part_shot(&hidden, Part::CheckBox, side, State::MIXED, back),
                &part_shot(&s, Part::CheckBox, side, State::MIXED, back),
                &format!("dash {scale:?}"),
            );
            for state in [NONE, HOT, PUSHED, CHECKED, CHECKED.with(HOT), CHECKED.with(PUSHED), CHECKED.with(DISABLED), FOCUSED] {
                assert_middle(&blank(side, back), &part_shot(&s, Part::RadioButton, side, state, back), &format!("radio {state:?} {scale:?}"));
                if !state.has(CHECKED) {
                    assert_middle(&blank(side, back), &part_shot(&s, Part::CheckBox, side, state, back), &format!("box {state:?} {scale:?}"));
                }
            }
            let thumb = (size(Size::SliderThumb), size(Size::SliderThumbHeight));
            for state in [NONE, HOT, PUSHED, FOCUSED, DISABLED] {
                assert_middle(&blank(thumb, back), &part_shot(&s, Part::Common(Common::SliderThumb), thumb, state, back), &format!("thumb {state:?} {scale:?}"));
            }
            // full, so that it is the same on both sides
            for (part, h) in [(Common::SliderTrack { value: 1000 }, size(Size::SliderTrack)), (Common::Progress { value: 1000 }, size(Size::Progress))] {
                let track = (scale.px(120), h);
                assert_middle(&blank(track, back), &part_shot(&s, Part::Common(part), track, NONE, back), &format!("{part:?} {scale:?}"));
            }
            let ring = (scale.px(32), scale.px(32));
            assert_middle(&blank(ring, back), &part_shot(&s, Part::Common(Common::ProgressRing { value: 1000 }), ring, NONE, back), &format!("ring {scale:?}"));
        }
    }
}

/// Room to the left and right and above and below what differs, in pixels.
fn margins(a: &Shot, b: &Shot, what: &str) -> [i32; 4] {
    let changed = Shot { pixels: a.pixels.iter().zip(&b.pixels).map(|(a, b)| u32::from(a != b)).collect(), ..a.clone() };
    let e = extent(&changed, |c| c != 0).expect(what);
    [e[0], a.width - e[2], e[1], a.height - e[3]]
}

#[test]
fn ticks_and_chevrons_have_equal_margins() {
    let back = 0x00F3_F3F3;
    for scale in SCALES {
        let s = scaled(light(), scale);
        let mut hidden = s.clone();
        hidden.set_token("uui.color.on-accent", Some(Value::Color(s.color(ColorRole::Accent))));
        let check = |a: &Shot, b: &Shot, what: &str| {
            let m = margins(a, b, what);
            assert!((m[0] - m[1]).abs() <= 1 && (m[2] - m[3]).abs() <= 1, "{what} {scale:?}: {m:?}");
        };
        let side = (scale.px(20), scale.px(20));
        check(&part_shot(&hidden, Part::CheckBox, side, CHECKED, back), &part_shot(&s, Part::CheckBox, side, CHECKED, back), "tick");
        // a box of any parity
        for side in [(scale.px(20), scale.px(20)), (15, 18), (16, 17), (scale.px(36), scale.px(28))] {
            let toggles = [(Common::TreeToggle, NONE), (Common::TreeToggle, OPEN), (Common::SpinButton { up: true }, NONE), (Common::SpinButton { up: false }, NONE)];
            for (part, state) in toggles.map(|(c, s)| (Part::Common(c), s)).into_iter().chain([(Part::MenuArrow, NONE), (Part::MenuCheck, NONE), (Part::DropButton, NONE)]) {
                check(&blank(side, back), &part_shot(&s, part, side, state, back), &format!("{part:?} {state:?} {side:?}"));
            }
        }
    }
}

#[test]
fn caption_glyphs_are_exactly_in_the_middle() {
    for scale in SCALES {
        let s = scaled(light(), scale);
        // in the bar of its own, and stretched in a row of 56
        for h in [32, 48] {
            let size = (scale.px(46), scale.px(h));
            for button in [CaptionButton::Close, CaptionButton::Maximize] {
                let part = Part::Common(Common::CaptionButton(button, Place::Middle));
                assert_middle(&blank(size, 0x00F3_F3F3), &part_shot(&s, part, size, ACTIVE, 0x00F3_F3F3), &format!("{button:?} {h} {scale:?}"));
            }
            for button in [CaptionButton::Minimize, CaptionButton::Restore, CaptionButton::Help] {
                let part = Part::Common(Common::CaptionButton(button, Place::Middle));
                let m = margins(&blank(size, 0x00F3_F3F3), &part_shot(&s, part, size, ACTIVE, 0x00F3_F3F3), "glyph");
                assert!((m[0] - m[1]).abs() <= 1 && (m[2] - m[3]).abs() <= 1, "{button:?} {scale:?}: {m:?}");
            }
        }
    }
}

#[test]
fn the_switch_is_the_same_on_both_sides() {
    for scale in SCALES {
        let s = scaled(light(), scale);
        let (w, h) = (scale.px(40), scale.px(20));
        for state in [NONE, HOT, PUSHED] {
            // the line of the knob on the accent is mixed: 1 less all around
            let d = scale.stroke(1);
            let out = part_shot(&s, Part::Common(Common::Switch { position: 1000 }), (w, h), state, s.color(ColorRole::Window));
            let on = shape::inset(extent(&out, |c| c == 0x00FF_FFFF).unwrap(), -d);
            let out = part_shot(&s, Part::Common(Common::Switch { position: 0 }), (w, h), state, s.color(ColorRole::Window));
            let ink = out.at(MARGIN + h / 2, MARGIN + h / 2);
            let off = extent(&out, |c| c == ink).unwrap();
            assert!((off[0] - MARGIN - (MARGIN + w - on[2])).abs() <= 1, "{state:?} {scale:?}: {off:?} {on:?}");
            assert_eq!((off[1] - MARGIN, on[1] - MARGIN), (MARGIN + h - off[3], MARGIN + h - on[3]), "{state:?} {scale:?}");
        }
    }
}

#[test]
fn lines_and_corners_grow_with_the_scale() {
    let s = scaled(light(), Scale::ratio(2, 1));
    let back = 0x00F3_F3F3;
    let line = over(back, s.resources().stroke);
    let out = part_shot(&s, FIELD, (100, 64), NONE, back);
    assert_eq!([0, 1, 2].map(|x| out.at(MARGIN + x, MARGIN + 32) == line), [true, true, false]);
    let one = part_shot(&light(), FIELD, (100, 32), NONE, back);
    let cut = |o: &Shot| (0..40).take_while(|x| o.at(MARGIN + x, MARGIN) != line).count();
    assert!(cut(&out) > cut(&one) + 2, "{} and {}", cut(&out), cut(&one));
}

#[test]
fn parts_painted_in_tiles_are_the_same_at_every_scale() {
    let parts = every_part();
    let states = [NONE, HOT.with(SELECTED), SELECTED.with(FOCUSED), CHECKED.with(ACTIVE), State::DEFAULT.with(FOCUSED)];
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

// ----- tokens and shadows -----

#[test]
fn tokens_reach_the_drawing() {
    let mut s = light();
    let middle = |s: &WinUi, part, state| part_shot(s, part, (60, 32), state, 0).at(MARGIN + 30, MARGIN + 12);
    let fill = Part::Common(Common::Button(ButtonKind::Filled));
    let green = 0x0020_8040;
    assert!(s.set_token("uui.color.accent", Some(Value::Color(green))));
    assert_eq!(middle(&s, fill, NONE), green);
    assert_eq!(middle(&s, Part::CheckBox, CHECKED.with(DISABLED)), middle(&light(), Part::CheckBox, CHECKED.with(DISABLED)));
    assert_eq!(s.color(ColorRole::Selection), green);
    assert_eq!(s.color(ColorRole::Link), measures::shades(green).dark1, "it follows the accent");
    assert!(extent(&part_shot(&s, Part::Common(Common::ListRow), (60, 40), SELECTED, 0), |c| c == green).is_some());
    assert!(s.set_token("uui.color.selection", Some(Value::Color(0x0080_2020))));
    assert_eq!(rgb(s.default_colors()[13]), 0x0080_2020);
    for (name, part, state) in [
        ("uui.color.window", Part::DialogFace, NONE),
        ("uui.color.window", Part::Common(Common::WindowBack { caption: 30, border: 1 }), ACTIVE),
        ("uui.color.side-bar", Part::Common(Common::SideBar), NONE),
        ("uui.color.view", Part::Common(Common::Card(CardKind::Pane)), NONE),
        ("uui.color.line", Part::Common(Common::StatusBar), NONE),
        ("uui.color.error", FIELD, State::ERROR),
    ] {
        let mut s = light();
        let c = 0x0011_2233;
        assert!(s.set_token(name, Some(Value::Color(c))));
        assert!(extent(&part_shot(&s, part, (60, 32), state, 0), |p| p == c).is_some(), "{name}");
    }
    // the text roles are those of the labels
    for (name, part, state) in [
        ("uui.color.text", Part::PushButton, NONE),
        ("uui.color.text-dim", Part::Common(Common::StatusBar), NONE),
        ("uui.color.text-disabled", Part::PushButton, DISABLED),
        ("uui.color.on-accent", fill, NONE),
        ("uui.color.on-accent", fill, PUSHED),
        ("uui.color.link", Part::Common(Common::Button(ButtonKind::Text)), NONE),
    ] {
        let mut s = light();
        assert!(s.set_token(name, Some(Value::Color(0x0011_2233))));
        assert_eq!(rgb(s.label(part, state, s.default_colors()).color), 0x0011_2233, "{name}");
    }
    // a wrong kind changes nothing, and `None` gives the theme's value back
    assert!(!s.set_token("uui.color.window", Some(Value::Px(3))));
    for name in ["uui.color.accent", "uui.color.selection"] {
        assert!(s.set_token(name, None));
    }
    assert_eq!((s.resources(), s.default_colors()), (light().resources(), light().default_colors()));

    // every corner changes the drawing of its part
    let part = |c: Corner| {
        Part::Common(match c {
            Corner::Button => return Part::PushButton,
            Corner::IconButton => Common::IconButton(IconButtonKind::Tonal),
            Corner::Fab => Common::Fab,
            Corner::Field => return FIELD,
            Corner::Chip => Common::Chip,
            Corner::Segment => Common::Segment(Place::First),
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
        let look = |s: &WinUi| part_shot(s, part(*c), (60, 32), SELECTED.with(FOCUSED), 0x00F3_F3F3);
        let before = look(&s);
        assert!(s.set_token(&Token::Corner(*c).name(), Some(Value::Px(0))));
        assert!(before != look(&s), "{c:?}");
    }
    // the sizes of the marks
    s.set_token("uui.size.radio", Some(Value::Px(28)));
    assert_eq!(s.preferred(Part::RadioButton), Some((28, 28)));
    assert_eq!(extent(&part_shot(&s, Part::RadioButton, (28, 28), CHECKED, 0), |c| c != 0), Some([MARGIN, MARGIN, MARGIN + 28, MARGIN + 28]));
    assert!(mark_width(&s, Part::RadioButton, (28, 28), CHECKED, 3) > 14, "the dot grows with it");
}

#[test]
fn shadows_are_those_of_the_shape_and_can_be_dropped() {
    for scale in SCALES {
        for (part, (blur, dy, alpha), corner) in [
            (Part::MenuPopup, measures::MENU_SHADOW, Corner::Menu),
            (Part::Common(Common::Dialog { foot: 0 }), measures::DIALOG_SHADOW, Corner::Dialog),
            (Part::Common(Common::Tooltip), measures::TIP_SHADOW, Corner::Tooltip),
        ] {
            let mut s = light();
            s.set_scale(scale);
            let back = 0x00F3_F3F3;
            let r = [160, 130, 420, 400];
            let with = shot(580, 560, back, |t| {
                s.draw(t, part, r, NONE, s.default_colors());
            });
            let radius = scale.px(s.corner(corner));
            s.set_token("uui.effect.shadow", Some(Value::Number(0)));
            let whole = shot(580, 560, back, |t| {
                shape::shadow(t, r, radius, scale.px(blur), scale.px(dy), alpha[0]);
                s.draw(t, part, r, NONE, s.default_colors());
            });
            assert!(with == whole, "{part:?} {scale:?}");
            let none = shot(580, 560, back, |t| {
                s.draw(t, part, r, NONE, s.default_colors());
            });
            assert_eq!(extent(&none, |c| c != back), Some(r), "{part:?} {scale:?}");
        }
    }
}

#[test]
fn hard_corners_have_no_mixed_colours() {
    let mut s = light();
    s.set_token("uui.effect.smooth", Some(Value::Number(0)));
    let out = part_shot(&s, Part::Common(Common::ListRow), (60, 40), HOT, 0x00FF_FFFF);
    let layer = over(0x00FF_FFFF, s.resources().subtle_hot);
    assert!(out.pixels.iter().all(|p| [0x00FF_FFFF, layer].contains(p)));
}

#[test]
fn headers_and_the_action_of_a_snackbar() {
    for theme in [light(), dark()] {
        assert_last_header(&theme, true);
        assert_eq!(theme.header_text(), TextRole::Small);
        // a snackbar is not the reverse of the window: its action is a link
        let face = part_shot(&theme, Part::Common(Common::Snackbar), (80, 40), ACTIVE, 0).at(MARGIN + 40, MARGIN + 20);
        assert_eq!(theme.color(ColorRole::InverseLink), theme.color(ColorRole::Link));
        assert!((luma(theme.color(ColorRole::InverseLink)) - luma(face)).abs() >= 90);
    }
}

// ----- sheets -----

/// A painter of a sheet: a theme behind the same `Env` the components use.
struct Sheet<'a> {
    env: Env,
    t: &'a mut dyn Target,
}

impl<'a> Sheet<'a> {
    fn new(theme: &WinUi, t: &'a mut dyn Target) -> Sheet<'a> {
        Sheet { env: Env::new(Box::new(theme.clone()), Box::new(theme.clone()), Box::<BlockText>::default()), t }
    }

    fn part(&mut self, part: Part, r: Rect, state: State) {
        self.env.part(self.t, part, r, state);
    }

    fn common(&mut self, c: Common, r: Rect, state: State) {
        self.part(Part::Common(c), r, state);
        // as the components do
        let mark = match c {
            Common::SideItem => Mark::Side,
            Common::RailItem => Mark::Rail,
            Common::NavigationItem => Mark::Navigation,
            _ => return,
        };
        if state.has(SELECTED) {
            self.part(Part::Common(Common::Mark(mark)), r, state);
        }
    }

    fn text(&mut self, part: Part, r: Rect, state: State, text: &str, align: Align) {
        self.env.label_text(self.t, TextRole::Button, part, state, text, r, align);
    }

    fn labelled(&mut self, part: Part, r: Rect, state: State, text: &str) {
        self.part(part, r, state);
        self.text(part, r, state, text, Align::Centre);
    }

    /// Something in place of an icon, in the colour of the label.
    fn icon(&mut self, part: Part, r: Rect, state: State) {
        let ink = self.env.label(part, state);
        let b = shape::centred(r, 12, 12);
        self.t.fill([b[0], b[1], b[2], b[1] + 2], ink);
        self.t.fill([b[0], b[1] + 5, b[2], b[1] + 7], ink);
        self.t.fill([b[0], b[1] + 10, b[2], b[1] + 12], ink);
    }
}

const STATES: [State; 5] = [NONE, HOT, PUSHED, FOCUSED, DISABLED];
const WIDTH: i32 = 860;
const CONTROLS_HEIGHT: i32 = 1010;

fn controls(s: &mut Sheet<'_>, theme: &WinUi) {
    s.t.fill([0, 0, WIDTH, CONTROLS_HEIGHT], theme.color(ColorRole::Window));
    // the first half stands on a pane
    s.common(Common::Card(CardKind::Pane), [8, 8, WIDTH - 8, 470], NONE);
    let mut y = 20;
    for (row, part) in [Part::Common(Common::Button(ButtonKind::Tonal)), Part::Common(Common::Button(ButtonKind::Filled)), Part::Common(Common::Button(ButtonKind::Text))]
        .into_iter()
        .enumerate()
    {
        for (i, st) in STATES.into_iter().enumerate() {
            let x = 20 + i as i32 * 92;
            s.labelled(part, [x, y, x + 80, y + 32], st, "Button");
        }
        let more = [
            [(Part::Common(Common::Button(ButtonKind::Tonal)), CHECKED, "Toggled"), (Part::Common(Common::Button(ButtonKind::Tonal)), OPEN, "Open")],
            [(Part::PushButton, State::DEFAULT, "Default"), (Part::PushButton, State::DEFAULT.with(FOCUSED), "Focus")],
            [(Part::Common(Common::Chip), NONE, "Chip"), (Part::Common(Common::Chip), CHECKED, "Chip")],
        ][row];
        for (i, (part, st, text)) in more.into_iter().enumerate() {
            let x = 490 + i as i32 * 92;
            s.labelled(part, [x, y, x + 80, y + 32], st, text);
        }
        y += 42;
    }
    s.common(Common::Fab, [690, 24, 738, 72], NONE);
    s.icon(Part::Common(Common::Fab), [690, 24, 738, 72], NONE);
    s.common(Common::Fab, [760, 24, 808, 72], FOCUSED);
    s.common(Common::Badge, [690, 90, 706, 106], NONE);
    s.text(Part::Common(Common::Badge), [690, 90, 706, 106], NONE, "8", Align::Centre);
    s.common(Common::Badge, [720, 96, 726, 102], NONE);
    s.common(Common::Badge, [740, 90, 756, 106], DISABLED);
    for (k, kind) in [IconButtonKind::Standard, IconButtonKind::Filled, IconButtonKind::Tonal].into_iter().enumerate() {
        for (i, st) in [NONE, HOT, PUSHED, FOCUSED, DISABLED, CHECKED].into_iter().enumerate() {
            let x = 20 + i as i32 * 44 + k as i32 * 278;
            let part = Part::Common(Common::IconButton(kind));
            s.part(part, [x, y, x + 40, y + 36], st);
            s.icon(part, [x, y, x + 40, y + 36], st);
        }
    }
    y += 50;
    for (row, part) in [Part::CheckBox, Part::RadioButton].into_iter().enumerate() {
        let y = y + row as i32 * 32;
        for (i, st) in STATES.into_iter().enumerate() {
            for (j, on) in [NONE, CHECKED].into_iter().enumerate() {
                let x = 22 + i as i32 * 32 + j as i32 * 170;
                s.part(part, [x, y, x + 20, y + 20], st.with(on));
            }
        }
    }
    for (i, st) in STATES.into_iter().enumerate() {
        let x = 372 + i as i32 * 32;
        s.part(Part::CheckBox, [x, y, x + 20, y + 20], st.with(State::MIXED));
    }
    for (i, st) in STATES.into_iter().enumerate() {
        let x = 550 + i as i32 * 54;
        s.common(Common::Switch { position: 0 }, [x, y, x + 40, y + 20], st);
        s.common(Common::Switch { position: 1000 }, [x, y + 32, x + 40, y + 52], st);
    }
    y += 64;
    for (i, st) in STATES.into_iter().enumerate() {
        let x = 20 + i as i32 * 164;
        s.common(Common::SliderTrack { value: 500 }, [x, y, x + 150, y + 32], st.without(FOCUSED));
        s.common(Common::SliderThumb, [x + 64, y + 5, x + 86, y + 27], st);
    }
    y += 44;
    for (i, (part, st)) in [
        (Common::Progress { value: 0 }, NONE),
        (Common::Progress { value: 650 }, NONE),
        (Common::Progress { value: 650 }, DISABLED),
        (Common::ProgressBusy { clock: 720 }, NONE),
        (Common::ProgressBusy { clock: 1280 }, NONE),
    ]
    .into_iter()
    .enumerate()
    {
        let x = 20 + i as i32 * 110;
        s.common(part, [x, y + 14, x + 100, y + 17], st);
    }
    for (i, part) in [
        Common::ProgressRing { value: 0 },
        Common::ProgressRing { value: 300 },
        Common::ProgressRing { value: 750 },
        Common::ProgressRing { value: 1000 },
        Common::ProgressRingBusy { clock: 320 },
        Common::ProgressRingBusy { clock: 1024 },
    ]
    .into_iter()
    .enumerate()
    {
        let x = 580 + i as i32 * 42;
        s.common(part, [x, y, x + 32, y + 32], NONE);
    }
    y += 46;
    for (i, (st, text)) in [(NONE, "Rest"), (HOT, "Hot"), (FOCUSED, "In use"), (State::ERROR, "Error"), (DISABLED, "Disabled")].into_iter().enumerate() {
        let x = 20 + i as i32 * 164;
        s.part(FIELD, [x, y, x + 150, y + 32], st);
        s.text(FIELD, [x + 11, y, x + 150, y + 32], st, text, Align::Start);
        let y = y + 42;
        let part = if i == 4 { FIELD } else { Part::Common(Common::Select { kind: FieldKind::Outlined, notch: None }) };
        s.part(part, [x, y, x + 150, y + 32], st);
        s.text(part, [x + 11, y, x + 110, y + 32], st, "Choice", Align::Start);
        if i == 4 {
            s.common(Common::SpinButton { up: true }, [x + 116, y + 1, x + 149, y + 16], HOT);
            s.common(Common::SpinButton { up: false }, [x + 116, y + 16, x + 149, y + 31], NONE);
        } else {
            s.part(Part::DropButton, [x + 112, y + 2, x + 148, y + 30], st.without(FOCUSED));
        }
    }
    y += 86;
    assert!(y <= 470, "{y}");
    y = 482;
    // tabs with their panel, segments
    s.common(Common::TabPanel, [8, y + 31, 420, y + 70], NONE);
    s.common(Common::TabStrip, [8, y, 420, y + 32], NONE);
    for (i, st) in [NONE, SELECTED, State::AFTER_SELECTED, NONE, HOT].into_iter().enumerate() {
        let x = 16 + i as i32 * 78;
        let r = [x, y, x + 78, y + 32];
        s.common(Common::Tab(Place::of(i, 5)), r, st);
        s.env.label_text(s.t, TextRole::Tab, Part::Common(Common::Tab(Place::of(i, 5))), st, "Tab", r, Align::Centre);
    }
    for (i, st) in [SELECTED, HOT, PUSHED, FOCUSED, DISABLED].into_iter().enumerate() {
        let x = 440 + i as i32 * 82;
        s.labelled(Part::Common(Common::Segment(Place::of(i, 5))), [x, y, x + 78, y + 40], st, "Segment");
    }
    for (i, st) in [NONE, HOT, PUSHED, FOCUSED].into_iter().enumerate() {
        let x = 440 + i as i32 * 70;
        s.labelled(Part::Common(Common::BreadcrumbSegment), [x, y + 44, x + 56, y + 68], st, "Path");
        s.common(Common::TreeToggle, [x + 57, y + 50, x + 69, y + 62], if i == 3 { OPEN } else { NONE });
    }
    y += 82;
    // a list, a side bar, a rail
    s.common(Common::ListFrame, [7, y - 1, 219, y + 241], NONE);
    s.common(Common::ColumnHeader(Place::First), [8, y, 118, y + 32], NONE);
    s.text(Part::Common(Common::ColumnHeader(Place::First)), [20, y, 118, y + 32], NONE, "Name", Align::Start);
    s.common(Common::ColumnHeader(Place::Last), [118, y, 218, y + 32], HOT);
    s.text(Part::Common(Common::ColumnHeader(Place::Last)), [130, y, 218, y + 32], HOT, "Size", Align::Start);
    for (i, st) in [NONE, HOT, SELECTED, SELECTED.with(PUSHED), FOCUSED].into_iter().enumerate() {
        let r = [12, y + 36 + i as i32 * 40, 214, y + 76 + i as i32 * 40];
        s.common(Common::ListRow, r, st);
        s.text(Part::Common(Common::ListRow), [r[0] + 12, r[1], r[2], r[3]], st, "List row", Align::Start);
    }
    s.common(Common::SideBar, [226, y, 416, y + 240], NONE);
    for (i, st) in [NONE, HOT, SELECTED, SELECTED.with(HOT), PUSHED, FOCUSED].into_iter().enumerate() {
        let r = [230, y + i as i32 * 40, 412, y + 40 + i as i32 * 40];
        let part = Part::Common(Common::SideItem);
        s.part(part, r, st);
        s.icon(part, [r[0] + 8, r[1], r[0] + 32, r[3]], st);
        s.text(part, [r[0] + 44, r[1], r[2], r[3]], st, "Side item", Align::Start);
    }
    for (i, st) in [SELECTED, HOT, NONE].into_iter().enumerate() {
        let r = [424, y + i as i32 * 60, 496, y + 58 + i as i32 * 60];
        s.common(Common::RailItem, r, st);
        s.icon(Part::Common(Common::RailItem), [r[0], r[1], r[2], r[1] + 36], st);
        s.text(Part::Common(Common::RailItem), [r[0], r[1] + 32, r[2], r[3]], st, "Rail", Align::Centre);
    }
    s.common(Common::NavigationBar, [424, y + 184, 640, y + 240], NONE);
    for (i, st) in [SELECTED, HOT, NONE].into_iter().enumerate() {
        let r = [424 + i as i32 * 72, y + 185, 496 + i as i32 * 72, y + 240];
        s.common(Common::NavigationItem, r, st);
        s.text(Part::Common(Common::NavigationItem), r, st, "Item", Align::Centre);
    }
    // cards, expander, calendar
    for (i, (kind, st)) in [(CardKind::Filled, NONE), (CardKind::Outlined, HOT), (CardKind::Elevated, NONE)].into_iter().enumerate() {
        let x = 508 + i as i32 * 78;
        s.common(Common::Card(kind), [x, y, x + 66, y + 48], st);
    }
    s.common(Common::ExpanderHeader, [508, y + 62, 640, y + 102], OPEN.with(HOT));
    s.text(Part::Common(Common::ExpanderHeader), [524, y + 62, 640, y + 102], OPEN, "Expander", Align::Start);
    s.part(Part::MenuArrow, [608, y + 74, 624, y + 90], NONE);
    s.common(Common::ExpanderBody, [508, y + 102, 640, y + 130], NONE);
    s.common(Common::ExpanderHeader, [508, y + 138, 640, y + 176], FOCUSED);
    s.common(Common::Card(CardKind::Elevated), [656, y + 62, 792, y + 240], NONE);
    let days = [NONE, HOT, PUSHED, SELECTED, State::DEFAULT, State::DEFAULT.with(SELECTED), SELECTED.with(HOT), FOCUSED, DISABLED, State::DEFAULT.with(HOT)];
    for (i, st) in days.into_iter().enumerate() {
        let (x, top) = (664 + i as i32 % 3 * 40, y + 68 + i as i32 / 3 * 40);
        s.labelled(Part::Common(Common::CalendarDay), [x, top, x + 40, top + 40], st, "7");
    }
    // scroll bars
    s.t.fill([804, y, 852, y + 240], theme.color(ColorRole::View));
    for (x, st) in [(806, NONE), (820, State::NEAR), (836, DISABLED)] {
        s.part(Part::Scroll { part: ScrollPart::Track, vertical: true }, [x, y, x + 12, y + 200], st);
        s.part(Part::Scroll { part: ScrollPart::Thumb, vertical: true }, [x, y + 30, x + 12, y + 110], st);
    }
    s.part(Part::Scroll { part: ScrollPart::Thumb, vertical: false }, [804, y + 228, 840, y + 240], NONE);
    s.part(Part::Scroll { part: ScrollPart::ArrowStart, vertical: true }, [808, y + 206, 820, y + 218], NONE);
    s.part(Part::Scroll { part: ScrollPart::ArrowEnd, vertical: false }, [824, y + 206, 836, y + 218], NONE);
    s.part(Part::SizeGrip, [840, y + 228, 852, y + 240], NONE);
    y += 250;
    // the menu bar, an open menu and a list that drops
    s.part(Part::MenuBar, [8, y, 260, y + 40], NONE);
    for (i, st) in [NONE, HOT, OPEN, DISABLED].into_iter().enumerate() {
        let r = [12 + i as i32 * 60, y, 68 + i as i32 * 60, y + 40];
        s.labelled(Part::Common(Common::MenuTitle), r, st, "Menu");
    }
    s.part(Part::MenuPopup, [14, y + 40, 214, y + 146], NONE);
    let mut row = y + 42;
    for (i, st) in [NONE, SELECTED.with(HOT), DISABLED].into_iter().enumerate() {
        let r = [18, row, 210, row + 33];
        s.part(Part::MenuItem, r, st);
        s.text(Part::MenuItem, [57, row, 210, row + 33], st, "Menu item", Align::Start);
        s.part([Part::MenuCheck, Part::MenuArrow, Part::MenuCheck][i], if i == 1 { [190, row + 10, 202, row + 22] } else { [30, row + 10, 42, row + 22] }, st);
        row += 33;
        if i == 0 {
            s.part(Part::MenuSeparator, [14, row, 214, row + 3], NONE);
            row += 3;
        }
    }
    s.common(Common::PopupList, [244, y + 44, 404, y + 147], NONE);
    for (i, st) in [NONE, CHECKED, HOT].into_iter().enumerate() {
        let r = [248, y + 46 + i as i32 * 33, 400, y + 79 + i as i32 * 33];
        s.part(Part::MenuItem, r, st);
        s.text(Part::MenuItem, [260, r[1], r[2], r[3]], st, "Option", Align::Start);
    }
    // what floats
    s.common(Common::Dialog { foot: 80 }, [450, y + 6, 700, y + 146], NONE);
    s.text(Part::Common(Common::Dialog { foot: 0 }), [474, y + 20, 700, y + 48], NONE, "Dialog", Align::Start);
    s.labelled(Part::PushButton, [474, y + 90, 571, y + 122], State::DEFAULT, "Save");
    s.labelled(Part::PushButton, [579, y + 90, 676, y + 122], NONE, "Cancel");
    s.labelled(Part::Common(Common::Tooltip), [750, y + 6, 840, y + 38], NONE, "Tooltip");
    s.common(Common::Snackbar, [744, y + 60, 848, y + 108], NONE);
    s.text(Part::Common(Common::Snackbar), [756, y + 60, 848, y + 108], NONE, "Message", Align::Start);
    s.part(Part::FocusRect, [270, y + 6, 310, y + 30], NONE);
    let edge = Edge { outer: Bevel::Sunken, inner: Bevel::None, sides: Sides::ALL, fill: true };
    s.part(Part::Edge(edge), [320, y + 6, 360, y + 30], NONE);
    s.part(Part::WindowBorder { kind: BorderKind::Sizing, width: 3 }, [370, y + 6, 410, y + 30], NONE);
    s.common(Common::StatusBar, [8, CONTROLS_HEIGHT - 28, WIDTH - 8, CONTROLS_HEIGHT - 4], NONE);
    s.text(Part::Common(Common::StatusBar), [16, CONTROLS_HEIGHT - 28, 200, CONTROLS_HEIGHT - 4], NONE, "Status", Align::Start);
}

/// One window: the frame, the title and the three buttons. A row taller than
/// the bar has the contents under it.
#[allow(clippy::too_many_arguments)]
fn window(s: &mut Sheet<'_>, theme: &WinUi, r: Rect, row: i32, border: i32, state: State, buttons: [State; 3], title: &str) {
    let shape = theme.caption();
    let unified = row > shape.height;
    let caption = if unified { 0 } else { row };
    s.common(Common::WindowBack { caption, border }, r, state);
    let inner = shape::inset(r, border);
    let top = inner[1];
    // the contents reach the top of the window in a unified bar, and the host
    // cuts the corners
    let below = if unified { top } else { top + row };
    let round = if border > 0 { shape.radius - border } else { 0 };
    let corners = shape::Corners { tl: if unified { round } else { 0 }, tr: if unified { round } else { 0 }, br: round, bl: round };
    let old = s.t.clip();
    for clip in corner_clips([inner[0], below, inner[2], inner[3]], corners, true) {
        s.t.set_clip(shape::intersect(old, clip));
        s.common(Common::SideBar, [inner[0], below, inner[0] + 120, inner[3]], state);
        s.t.fill([inner[0] + 120, below, inner[2], inner[3]], theme.color(ColorRole::View));
    }
    s.t.set_clip(old);
    let h = if unified { row.min(48) } else { shape.button_height };
    for (i, (button, extra)) in shape.order.iter().zip(buttons).enumerate() {
        let button = if border == 0 && i == 1 { CaptionButton::Restore } else { *button };
        let x = inner[2] - (3 - i as i32) * shape.width;
        s.common(Common::CaptionButton(button, Place::of(i, 3)), [x, top, x + shape.width, top + h], state.with(extra));
    }
    let band = [inner[0] + if unified { 132 } else { 16 }, top, inner[2] - 140, top + row];
    s.env.label_text(s.t, TextRole::Caption, Part::Common(Common::WindowBack { caption, border }), state, title, band, Align::Start);
    for (i, st) in [SELECTED, NONE].into_iter().enumerate() {
        let q = [inner[0] + 4, top + row + 4 + i as i32 * 40, inner[0] + 116, top + row + 44 + i as i32 * 40];
        if q[3] < inner[3] {
            s.common(Common::SideItem, q, st);
            s.text(Part::Common(Common::SideItem), [q[0] + 12, q[1], q[2], q[3]], st, "Item", Align::Start);
        }
    }
    s.labelled(Part::PushButton, [inner[2] - 92, inner[3] - 44, inner[2] - 12, inner[3] - 12], State::DEFAULT, "OK");
}

const FRAMES_HEIGHT: i32 = 640;

fn frames_sheet(t: &mut dyn Target) {
    t.fill([0, 0, WIDTH, FRAMES_HEIGHT], 0x5A7A9A);
    for (column, theme) in [light(), dark()].iter().enumerate() {
        let mut s = Sheet::new(theme, &mut *t);
        let x = 14 + column as i32 * 426;
        let at = |row: i32, h: i32| [x, row, x + 406, row + h];
        window(&mut s, theme, at(14, 128), 32, 1, ACTIVE, [NONE; 3], "Active window");
        window(&mut s, theme, at(156, 90), 32, 1, NONE, [NONE; 3], "Inactive window");
        window(&mut s, theme, at(260, 90), 32, 1, ACTIVE, [NONE, NONE, HOT], "Pointer on close");
        window(&mut s, theme, at(364, 150), 56, 1, ACTIVE, [HOT, DISABLED, PUSHED], "Unified, 56");
        window(&mut s, theme, at(528, 98), 32, 0, ACTIVE, [NONE, PUSHED, NONE], "Maximized");
        s.common(Common::CaptionButton(CaptionButton::Help, Place::Only), [x + 200, 528, x + 246, 560], ACTIVE);
    }
}

#[test]
fn control_sheets() {
    for (name, theme) in [("controls-light", light()), ("controls-dark", dark())] {
        let image = assert_tiles_equal((WIDTH, CONTROLS_HEIGHT), (53, 37), name, |t| controls(&mut Sheet::new(&theme, t), &theme));
        check(env!("CARGO_MANIFEST_DIR"), name, &image);
    }
}

#[test]
fn window_sheet() {
    let image = assert_tiles_equal((WIDTH, FRAMES_HEIGHT), (53, 37), "windows", frames_sheet);
    check(env!("CARGO_MANIFEST_DIR"), "windows", &image);
}

/// The marks at 100, 125, 150, 175 and 200 %, one row each.
fn scales_sheet(t: &mut dyn Target) {
    t.fill([0, 0, WIDTH, 760], 0x00F3_F3F3);
    t.fill([0, 380, WIDTH, 760], 0x0020_2020);
    let c = Part::Common;
    let marks = [
        (Part::CheckBox, NONE, 20, 20),
        (Part::CheckBox, CHECKED, 20, 20),
        (Part::CheckBox, State::MIXED, 20, 20),
        (Part::RadioButton, NONE, 20, 20),
        (Part::RadioButton, CHECKED, 20, 20),
        (Part::RadioButton, CHECKED.with(HOT), 20, 20),
        (Part::RadioButton, CHECKED.with(FOCUSED), 20, 20),
        (c(Common::Switch { position: 0 }), NONE, 40, 20),
        (c(Common::Switch { position: 1000 }), HOT, 40, 20),
        (c(Common::SliderThumb), NONE, 22, 22),
        (Part::DropButton, NONE, 20, 28),
        (Part::MenuCheck, NONE, 12, 12),
        (c(Common::CaptionButton(CaptionButton::Minimize, Place::First)), ACTIVE, 30, 32),
        (c(Common::CaptionButton(CaptionButton::Maximize, Place::Middle)), ACTIVE, 30, 32),
        (c(Common::CaptionButton(CaptionButton::Restore, Place::Middle)), ACTIVE, 30, 32),
        (c(Common::CaptionButton(CaptionButton::Close, Place::Last)), ACTIVE, 30, 32),
    ];
    for (half, mut theme) in [light(), dark()].into_iter().enumerate() {
        let mut y = 8 + half as i32 * 380;
        for scale in SCALES.into_iter().take(5) {
            theme.set_scale(scale);
            let mut x = 10;
            for (part, state, w, h) in marks {
                let (w, h) = (scale.px(w), scale.px(h));
                let top = y + (scale.px(40) - h) / 2;
                theme.draw(t, part, [x, top, x + w, top + h], state, theme.default_colors());
                x += w + 8;
            }
            y += scale.px(40) + 10;
        }
    }
}

#[test]
fn scale_sheet() {
    let image = assert_tiles_equal((WIDTH, 760), (53, 37), "scales", scales_sheet);
    check(env!("CARGO_MANIFEST_DIR"), "scales", &image);
}

/// The measures of the ribbon and of the movable toolbars (`docs/ribbon.md` §3).
#[test]
fn measures_of_the_tools() {
    let theme = light();
    let sizes = [Size::Tool, Size::ToolWidth, Size::ToolIcon, Size::ToolIconLarge, Size::RibbonTitle, Size::LooseTitle].map(|s| theme.size(s));
    assert_eq!(sizes, [26, 26, 16, 28, 17, 20]);
    assert_eq!(
        theme.tools(),
        uui_theme::ToolShape { tabs: uui_theme::RibbonTabs::Marked, tabs_height: 36, dock_pad: [8, 1, 8, 5], bar_gap: 5, separator: [7, 22], panel_margin: [8, 0, 8, 6], turn: uui_theme::TabTurn { go: uui_theme::Distance::Px(150), come: uui_theme::Distance::Px(200), fades: false, covers: false }, loose_ends: 4, locked_fills: false, ..uui_theme::ToolShape::BASE }
    );
}

#[test]
fn the_tools_in_every_state() {
    let dir = env!("CARGO_MANIFEST_DIR");
    check(dir, "winui-tools-light", &uui_testkit::tools::sheet(&light()));
    check(dir, "winui-tools-dark", &uui_testkit::tools::sheet(&dark()));
}
