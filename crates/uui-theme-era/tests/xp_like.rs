// SPDX-License-Identifier: MPL-2.0

//! XP-like: the tables against `docs/tema-xp-like.md`, the reference sheets
//! and the contract of painting inside the rectangle and under a clip.
//!
//! Text is drawn as one block per character (spaces empty), in the colour the
//! theme answers for the label of that state.

use uui_scene::shape::inset;
use uui_testkit::{Shot, check, shot};
use uui_theme::*;
use uui_theme_era::{XP_COLORS, XP_MEASURES, XP_PALETTE, XpLike};

use uui_testkit::every::{assert_last_header, assert_tiles_equal, every_part};

const DOC: &str = include_str!("../../../docs/tema-xp-like.md");

#[test]
fn palette_is_the_one_of_the_document() {
    let p = XP_PALETTE;
    // the names are the rows of the table in §3
    let rows = [
        ("azul-900", p.blue_900),
        ("azul-700", p.blue_700),
        ("azul-600", p.blue_600),
        ("azul-500", p.blue_500),
        ("azul-400", p.blue_400),
        ("azul-300", p.blue_300),
        ("azul-200", p.blue_200),
        ("azul-100", p.blue_100),
        ("azul-50", p.blue_50),
        ("frio-900", p.cool_900),
        ("frio-600", p.cool_600),
        ("frio-500", p.cool_500),
        ("frio-400", p.cool_400),
        ("frio-300", p.cool_300),
        ("frio-200", p.cool_200),
        ("frio-100", p.cool_100),
        ("frio-50", p.cool_50),
        ("branco", p.white),
        ("cinza-texto", p.text_gray),
        ("inativo-alto", p.inactive_top),
        ("inativo-baixo", p.inactive_bottom),
        ("verde-alto", p.green_top),
        ("verde-baixo", p.green_bottom),
        ("verde-borda", p.green_border),
        ("vermelho-alto", p.red_top),
        ("vermelho-baixo", p.red_bottom),
        ("vermelho-borda", p.red_border),
        ("laranja-foco", p.focus_orange),
    ];
    let listed = DOC.lines().filter(|l| l.starts_with("| `") && l.contains("| `#")).count();
    assert_eq!(listed, rows.len(), "rows in the document");
    for (name, value) in rows {
        let row = format!("| `{name}` | `#{value:06X}` |");
        assert!(DOC.contains(&row), "document has no row {row}");
    }
}

/// Every measure with where it comes from (`ORIGEM-xp-like.md`): the bridge
/// (B-*), the 1999 book of the vendor (L-99), the version 5 controls of the
/// host, whose layout agrees with the one measured on XP (H5), or us.
const SIZES: &[(Size, i32, &str)] = &[
    (Size::Button, 23, "B-ps, L-99"),
    (Size::ButtonMin, 75, "B-ps, L-99"),
    (Size::ButtonPad, 10, "ours"),
    (Size::ButtonGap, 4, "ours"),
    (Size::ButtonIcon, 16, "Icon"),
    (Size::IconButton, 22, "B-tool"),
    (Size::IconButtonWidth, 23, "B-tool"),
    (Size::IconButtonIcon, 16, "Icon"),
    (Size::Icon, 16, "B-tool"),
    (Size::NavigationIcon, 16, "Icon"),
    (Size::Fab, 40, "ours"),
    (Size::FabPad, 10, "ButtonPad"),
    (Size::FabGap, 4, "ButtonGap"),
    (Size::Field, 23, "L-w32"),
    (Size::Select, 21, "B-combo, B-wp"),
    (Size::FieldPad, 3, "B-edit"),
    (Size::Check, 13, "H5"),
    (Size::Radio, 13, "Check: the 12 of H5 is not in the middle of its cell"),
    (Size::CheckRow, 16, "L-99"),
    (Size::LabelGap, 5, "L-99"),
    (Size::SwitchWidth, 32, "ours"),
    (Size::SwitchHeight, 16, "ours"),
    (Size::SliderThumb, 11, "B-tb"),
    (Size::SliderThumbHeight, 22, "B-tb"),
    (Size::SliderTrack, 24, "B-tb"),
    (Size::Progress, 16, "ours: the program chooses"),
    (Size::ProgressRing, 22, "Button"),
    (Size::Loading, 22, "Button"),
    (Size::Tab, 20, "B-tab"),
    (Size::TabPad, 6, "B-tab"),
    (Size::Segment, 23, "Button"),
    (Size::Chip, 21, "Select"),
    (Size::Row, 17, "H5"),
    (Size::Row2, 0, "the component"),
    (Size::Row3, 0, "the component"),
    (Size::TreeRow, 16, "B-tv"),
    (Size::TableRow, 17, "H5"),
    (Size::ListInset, 0, "ours"),
    (Size::RowPad, 6, "Gap"),
    (Size::ColumnHeader, 17, "H5"),
    (Size::MenuItem, 22, "ours"),
    (Size::MenuSeparator, 7, "ours"),
    (Size::MenuPad, 3, "ours"),
    (Size::MenuPadX, 3, "ours"),
    (Size::MenuLead, 24, "ours"),
    (Size::MenuBar, 20, "B-xp50, B-xp47"),
    (Size::ToolBar, 23, "L-99"),
    (Size::ToolGroupPad, 0, "ours"),
    (Size::ToolGroupGap, 0, "ours"),
    (Size::StatusBar, 23, "B-sb"),
    (Size::SideItem, 23, "Button"),
    (Size::SideSection, 23, "SideItem"),
    (Size::ExpanderHeader, 23, "SideItem"),
    (Size::SideInset, 0, "ours"),
    (Size::SideIndent, 19, "B-tv"),
    (Size::RailItem, 48, "ours"),
    (Size::Rail, 68, "ours"),
    (Size::SideBar, 210, "ours"),
    (Size::NavigationBar, 48, "ours"),
    (Size::ScrollBar, 17, "B-xp50"),
    (Size::CardPad, 14, "L-99"),
    (Size::DialogPad, 11, "L-99"),
    (Size::Gap, 6, "L-99"),
    (Size::Spacing, 11, "L-99"),
    (Size::CalendarDay, 15, "B-date"),
    (Size::CalendarDayWidth, 23, "B-date"),
    (Size::Tool, 22, "ours"),
    (Size::ToolWidth, 22, "ours"),
    (Size::ToolIcon, 16, "ours"),
    (Size::ToolIconLarge, 28, "ours"),
    (Size::RibbonTitle, 17, "ours"),
    (Size::LooseTitle, 18, "ours"),
];

#[test]
fn sizes_and_their_sources() {
    let x = XpLike::modern();
    let origin = include_str!("../ORIGEM-xp-like.md");
    assert_eq!(SIZES.iter().map(|s| s.0).collect::<Vec<_>>(), sorted(), "every size, once");
    for (size, value, source) in SIZES {
        assert_eq!(x.size(*size), *value, "{size:?}, {source}");
        for tag in source.split(", ").filter(|t| t.starts_with("B-") || t.starts_with("L-") || t.starts_with('H')) {
            assert!(origin.contains(&format!("| {tag} |")), "{tag} is not in the ORIGEM");
        }
    }
}

/// The sizes in the order of the table above.
fn sorted() -> Vec<Size> {
    let mut all = Size::ALL.to_vec();
    all.sort_by_key(|s| SIZES.iter().position(|t| t.0 == *s));
    all
}

#[test]
fn measures_of_the_frame_and_of_the_drawing() {
    let m = XP_MEASURES;
    // B-xp47: a top of 30 is a border of 4 and a title of 26; B-combo: the fixed border
    assert_eq!((m.caption_height, m.sizing_border, m.fixed_border), (26, 4, 3));
    // B-tb; B-tab
    assert_eq!((m.slider_groove, m.tab_rise), (4, 2));
    // ours
    assert_eq!((m.caption_button_width, m.caption_button_height, m.caption_button_gap, m.caption_button_radius), (22, 20, 2, 4));
    assert_eq!((m.window_radius, m.button_radius, m.group_radius, m.task_header_radius), (6, 3, 4, 5));
    assert_eq!((m.progress_radius, m.progress_fill_radius, m.focus_width, m.separator_margin, m.field_inset), (3, 2, 2, 4, 2));
    assert_eq!((m.mixed_square, m.radio_dot, m.tick, m.arrow), (6, 5, 7, 4));
}

#[test]
fn the_theme_answers_with_those_measures() {
    let x = XpLike::modern();
    let metrics = [
        (Metric::CaptionHeight, 26),
        (Metric::SizingBorder, 4),
        (Metric::FixedBorder, 3),
        (Metric::MenuHeight, 20),
        (Metric::ScrollWidth, 17),
        (Metric::FieldInset, 2),
    ];
    for (m, v) in metrics {
        assert_eq!(x.metric(m), Some(v), "{m:?}");
    }
    assert_eq!(x.preferred(Part::CheckBox), Some((13, 13)));
    assert_eq!(x.preferred(Part::RadioButton), Some((13, 13)));
    assert_eq!(x.preferred(Part::DropButton), Some((17, 19)));
    assert_eq!(x.preferred(Part::Scroll { part: ScrollPart::ArrowStart, vertical: true }), Some((17, 17)));
    let c = x.caption();
    assert_eq!((c.height, c.width, c.close_width, c.button_height, c.gap, c.border, c.radius, c.margin), (26, 22, 22, 20, 2, 4, 6, 0));
    assert_eq!(c.order, [CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close]);
    assert_eq!(c.align, CaptionAlign::Top);
    // B-xp50
    let (body, title) = (x.text(TextRole::Body), x.text(TextRole::Caption));
    assert_eq!((body.faces[0], body.size, body.weight, body.line), ("Tahoma", 11, 400, 13));
    assert_eq!((title.faces[0], title.size, title.weight, title.line), ("Trebuchet MS", 13, 700, 18));
    assert!(body.smooth && !XpLike::era().text(TextRole::Body).smooth);
}

#[test]
fn system_colours_come_from_the_table_of_the_consumer() {
    let x = XpLike::modern();
    let p = XP_PALETTE;
    let d = x.default_colors();
    assert_eq!(d.len(), 31);
    for (i, c) in [(15, p.cool_50), (5, p.white), (8, p.cool_900), (18, p.cool_900), (13, p.blue_600), (14, p.white), (17, p.text_gray), (2, p.blue_500), (27, p.blue_700), (3, p.inactive_top), (28, p.inactive_bottom)] {
        assert_eq!(rgb(d[i]), c, "index {i}");
    }
    let mut mine = XP_COLORS;
    mine[15] = 0x0000_00FF; // red, as COLORREF
    let face = |colors: &[ColorRef]| shot(4, 4, 0, |t| _ = x.draw(t, Part::DialogFace, [0, 0, 4, 4], State::NONE, colors)).at(1, 1);
    assert_eq!(face(&mine), 0xFF0000);
    // a short table falls back to the default one
    assert_eq!(face(&mine[..3]), p.cool_50);
}

/// What the component tree does: the nearest part when the theme has none.
fn paint(x: &XpLike, t: &mut dyn Target, part: Part, r: Rect, s: State) {
    let (part, s) = match part {
        Part::Common(c) if !x.draws(c) => nearest(part, s).expect("a nearest part"),
        _ => (part, s),
    };
    assert_eq!(x.draw(t, part, r, s, &XP_COLORS), Drawn::Done, "{part:?}");
}

fn label(x: &XpLike, t: &mut dyn Target, part: Part, r: Rect, s: State, text: &str, centre: bool) {
    let (part, s) = match part {
        Part::Common(c) if !x.draws(c) => nearest(part, s).expect("a nearest part"),
        _ => (part, s),
    };
    let r = x.content(part, r, s);
    let color = rgb(x.label(part, s, &XP_COLORS).color);
    let width = text.chars().count() as i32 * 6;
    let left = if centre { r[0] + (r[2] - r[0] - width) / 2 } else { r[0] };
    words(t, left, (r[1] + r[3]) / 2 - 4, text, color);
}

fn words(t: &mut dyn Target, x: i32, y: i32, text: &str, color: Rgb) {
    for (i, ch) in text.chars().enumerate() {
        if ch != ' ' {
            let x = x + i as i32 * 6;
            let top = if ch.is_lowercase() { y + 2 } else { y };
            t.fill([x, top, x + 5, y + 8], color);
        }
    }
}

fn labelled(x: &XpLike, t: &mut dyn Target, part: Part, r: Rect, s: State, text: &str) {
    paint(x, t, part, r, s);
    label(x, t, part, r, s, text, true);
}

/// Every state a control shows, in the order of the columns of the sheet.
const STATES: [State; 6] = [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED, State(State::FOCUSED.0 | State::HOT.0)];

#[allow(clippy::too_many_lines)]
fn controls(x: &XpLike, t: &mut dyn Target) {
    let face = x.color(ColorRole::Window);
    t.fill([0, 0, W, H], face);
    let col = |i: usize| 8 + i as i32 * 96;
    let c = |v| Part::Common(v);
    let mut y = 8;
    // push buttons: normal, default, text, tonal selected (toggle)
    for (part, extra) in [(Part::PushButton, State::NONE), (Part::PushButton, State::DEFAULT), (c(Common::Button(ButtonKind::Text)), State::NONE), (c(Common::Button(ButtonKind::Tonal)), State::SELECTED)] {
        for (i, s) in STATES.iter().enumerate() {
            labelled(x, t, part, [col(i), y, col(i) + 75, y + 23], s.with(extra), "Button");
        }
        y += 28;
    }
    // check box and radio: off, checked, mixed
    for (part, extra) in [(Part::CheckBox, State::NONE), (Part::CheckBox, State::CHECKED), (Part::CheckBox, State::MIXED), (Part::RadioButton, State::NONE), (Part::RadioButton, State::CHECKED), (c(Common::Switch { position: 1000 }), State::NONE)] {
        for (i, s) in STATES.iter().enumerate() {
            let s = s.with(extra);
            paint(x, t, part, [col(i), y, col(i) + 13, y + 13], s);
            label(x, t, part, [col(i) + 18, y, col(i) + 84, y + 13], s, "Option", false);
            if s.has(State::FOCUSED) {
                paint(x, t, Part::FocusRect, [col(i) + 15, y - 2, col(i) + 58, y + 15], State::NONE);
            }
        }
        y += 19;
    }
    y += 4;
    // fields, combo and error
    for (i, s) in STATES.iter().enumerate() {
        let r = [col(i), y, col(i) + 84, y + 23];
        let field = c(Common::Field { kind: FieldKind::Outlined, notch: None });
        paint(x, t, field, r, *s);
        label(x, t, field, inset(r, 4), *s, "Text", false);
        let r = [col(i), y + 26, col(i) + 84, y + 47];
        paint(x, t, field, r, *s);
        label(x, t, field, inset(r, 4), *s, "Combo", false);
        paint(x, t, Part::DropButton, [r[2] - 18, r[1] + 1, r[2] - 1, r[3] - 1], *s);
    }
    let r = [col(6), y, col(6) + 84, y + 23];
    paint(x, t, c(Common::Field { kind: FieldKind::Outlined, notch: None }), r, State::ERROR);
    paint(x, t, Part::FieldFrame, [col(6), y + 26, col(6) + 84, y + 48], State::NONE);
    y += 54;
    // scroll bars, one per state
    for (i, s) in STATES.iter().enumerate() {
        let (x0, x1) = (col(i), col(i) + 90);
        let part = |part| Part::Scroll { part, vertical: false };
        paint(x, t, part(ScrollPart::ArrowStart), [x0, y, x0 + 17, y + 17], *s);
        paint(x, t, part(ScrollPart::Track), [x0 + 17, y, x1 - 17, y + 17], *s);
        paint(x, t, part(ScrollPart::Thumb), [x0 + 24, y, x0 + 56, y + 17], *s);
        paint(x, t, part(ScrollPart::ArrowEnd), [x1 - 17, y, x1, y + 17], *s);
        // slider under it
        let slider = [x0, y + 20, x1, y + 44];
        paint(x, t, c(Common::SliderTrack { value: 400 }), slider, *s);
        paint(x, t, c(Common::SliderThumb), [x0 + 30, y + 21, x0 + 41, y + 43], *s);
    }
    let v = |part| Part::Scroll { part, vertical: true };
    let vx = col(6) + 4;
    paint(x, t, v(ScrollPart::ArrowStart), [vx, y - 5, vx + 17, y + 12], State::NONE);
    paint(x, t, v(ScrollPart::Track), [vx, y + 12, vx + 17, y + 50], State::NONE);
    paint(x, t, v(ScrollPart::Thumb), [vx, y + 16, vx + 17, y + 42], State::NONE);
    paint(x, t, v(ScrollPart::ArrowEnd), [vx, y + 50, vx + 17, y + 67], State::NONE);
    paint(x, t, Part::SizeGrip, [vx + 30, y + 46, vx + 46, y + 62], State::NONE);
    y += 50;
    // progress
    for (i, value) in [0u16, 30, 620, 1000].into_iter().enumerate() {
        paint(x, t, c(Common::Progress { value }), [col(i), y, col(i) + 84, y + 16], State::NONE);
    }
    paint(x, t, c(Common::ProgressBusy { clock: 800 }), [col(4), y, col(4) + 84, y + 16], State::NONE);
    paint(x, t, c(Common::ProgressRing { value: 700 }), [col(5), y - 2, col(5) + 28, y + 26], State::NONE);
    paint(x, t, c(Common::ProgressRingBusy { clock: 240 }), [col(5) + 40, y - 2, col(5) + 68, y + 26], State::NONE);
    for (i, b) in [1, 2].into_iter().enumerate() {
        let r = [col(6) + 60 + i as i32 * 30, y + 1, col(6) + 70 + i as i32 * 30 + b * 6, y + 15];
        labelled(x, t, c(Common::Badge), r, State::NONE, if b == 1 { "3" } else { "12" });
    }
    y += 30;
    // tabs over their panel, segments, chips, column headers
    for (i, s) in [State::SELECTED, State::NONE, State::HOT, State::PUSHED, State::DISABLED, State(State::SELECTED.0 | State::FOCUSED.0)].into_iter().enumerate() {
        labelled(x, t, c(Common::Tab(Place::Only)), [8 + i as i32 * 62, y + 4, 8 + i as i32 * 62 + 62, y + 24], s, "Tab");
    }
    paint(x, t, c(Common::TabPanel), [8, y + 24, 392, y + 44], State::NONE);
    for (i, (s, place)) in [(State::NONE, Place::First), (State::SELECTED, Place::Middle), (State::HOT, Place::Middle), (State::DISABLED, Place::Last)].into_iter().enumerate() {
        labelled(x, t, c(Common::Segment(place)), [404 + i as i32 * 46, y, 450 + i as i32 * 46, y + 23], s, "Seg");
    }
    for (i, s) in [State::NONE, State::CHECKED, State(State::HOT.0), State::DISABLED].into_iter().enumerate() {
        labelled(x, t, c(Common::Chip), [596 + i as i32 * 40, y + 2, 632 + i as i32 * 40, y + 23], s, "Chip");
    }
    y += 52;
    // menus
    paint(x, t, Part::MenuBar, [8, y, 190, y + 20], State::NONE);
    for (i, s) in [State::NONE, State::SELECTED, State::HOT].into_iter().enumerate() {
        labelled(x, t, Part::MenuItem, [10 + i as i32 * 50, y, 56 + i as i32 * 50, y + 20], s, "Menu");
    }
    let popup = [8, y + 24, 190, y + 24 + 116];
    paint(x, t, Part::MenuPopup, popup, State::NONE);
    let mut my = y + 27;
    for (s, mark) in [(State::NONE, None), (State::SELECTED, Some(Part::MenuArrow)), (State::NONE, Some(Part::MenuCheck)), (State::DISABLED, Some(Part::MenuCheck)), (State(State::DISABLED.0 | State::SELECTED.0), Some(Part::MenuArrow))] {
        let r = [11, my, 187, my + 22];
        paint(x, t, Part::MenuItem, r, s);
        label(x, t, Part::MenuItem, [r[0] + 24, r[1], r[2], r[3]], s, "Menu item", false);
        if let Some(mark) = mark {
            let at = if mark == Part::MenuArrow { [r[2] - 16, r[1], r[2] - 4, r[3]] } else { [r[0], r[1], r[0] + 24, r[3]] };
            paint(x, t, mark, at, s);
        }
        my += 22;
        if mark == Some(Part::MenuCheck) && !s.has(State::DISABLED) {
            paint(x, t, Part::MenuSeparator, [11, my - 4, 187, my + 3], State::NONE);
        }
    }
    // list rows and tree
    paint(x, t, c(Common::Card(CardKind::Outlined)), [198, y, 334, y + 140], State::NONE);
    for (i, s) in [State::NONE, State::HOT, State::SELECTED, State::FOCUSED, State(State::SELECTED.0 | State::FOCUSED.0), State::DISABLED, State(State::SELECTED.0 | State::DISABLED.0)].into_iter().enumerate() {
        let r = [200, y + 2 + i as i32 * 19, 332, y + 19 + i as i32 * 19];
        paint(x, t, c(Common::ListRow), r, s);
        paint(x, t, c(Common::TreeToggle), [r[0] + 2, r[1], r[0] + 14, r[3]], if i % 2 == 0 { s.with(State::OPEN) } else { s });
        label(x, t, c(Common::ListRow), [r[0] + 18, r[1], r[2], r[3]], s, "List row", false);
    }
    // task pane
    paint(x, t, c(Common::TaskPane), [342, y, 500, y + 140], State::NONE);
    labelled(x, t, c(Common::TaskPaneHeader), [350, y + 8, 492, y + 33], State::OPEN, "Tasks");
    paint(x, t, c(Common::TaskPaneBody), [350, y + 33, 492, y + 78], State::NONE);
    words(t, 362, y + 44, "Open folder", x.color(ColorRole::Link));
    words(t, 362, y + 60, "Copy file", x.color(ColorRole::Link));
    labelled(x, t, c(Common::TaskPaneHeader), [350, y + 86, 492, y + 111], State::HOT, "Details");
    labelled(x, t, c(Common::TaskPaneHeader), [350, y + 114, 492, y + 136], State::DISABLED, "Other");
    // side bar
    paint(x, t, c(Common::SideBar), [508, y, 620, y + 140], State::NONE);
    for (i, s) in [State::NONE, State::HOT, State::SELECTED, State::PUSHED, State::DISABLED].into_iter().enumerate() {
        let r = [514, y + 6 + i as i32 * 26, 614, y + 29 + i as i32 * 26];
        labelled(x, t, c(Common::SideItem), r, s, "Side item");
    }
    // calendar days
    for (i, s) in [State::NONE, State::HOT, State::SELECTED, State::DEFAULT, State(State::DEFAULT.0 | State::SELECTED.0), State::FOCUSED, State::DISABLED].into_iter().enumerate() {
        let (cx, cy) = (628 + (i as i32 % 4) * 28, y + (i as i32 / 4) * 28);
        labelled(x, t, c(Common::CalendarDay), [cx, cy, cx + 23, cy + 15], s, "8");
    }
    paint(x, t, c(Common::Tooltip), [628, y + 60, 748, y + 82], State::NONE);
    label(x, t, c(Common::Tooltip), [628, y + 60, 748, y + 82], State::NONE, "Tooltip text", true);
    paint(x, t, c(Common::Snackbar), [628, y + 88, 748, y + 118], State::NONE);
    label(x, t, c(Common::Snackbar), [628, y + 88, 748, y + 118], State::NONE, "Item deleted", true);
    paint(x, t, c(Common::Divider), [628, y + 124, 748, y + 132], State::NONE);
    paint(x, t, c(Common::Divider), [740, y + 120, 748, y + 140], State::NONE);
    y += 148;
    // headers, group box, cards
    for (i, s) in [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED].into_iter().enumerate() {
        labelled(x, t, c(Common::ColumnHeader(Place::Middle)), [8 + i as i32 * 70, y, 78 + i as i32 * 70, y + 17], s, "Name");
    }
    for (i, s) in [State::OPEN, State::NONE, State::HOT, State::DISABLED].into_iter().enumerate() {
        let x0 = 368 + i as i32 * 97;
        labelled(x, t, c(Common::ExpanderHeader), [x0, y, x0 + 90, y + 24], s, "Expander");
        if s.has(State::OPEN) {
            paint(x, t, c(Common::ExpanderBody), [x0, y + 24, x0 + 90, y + 44], State::NONE);
        }
    }
    y += 52;
    for (i, s) in [State::NONE, State::DISABLED].into_iter().enumerate() {
        let x0 = 8 + i as i32 * 100;
        paint(x, t, Part::GroupBox, [x0, y + 5, x0 + 90, y + 50], s);
        t.fill([x0 + 6, y, x0 + 46, y + 10], face);
        label(x, t, Part::GroupBox, [x0 + 8, y, x0 + 46, y + 10], s, "Group", false);
    }
    let cards = [(CardKind::Filled, State::NONE), (CardKind::Elevated, State::NONE), (CardKind::Outlined, State::NONE), (CardKind::Filled, State::HOT), (CardKind::Filled, State::SELECTED), (CardKind::Filled, State::FOCUSED)];
    for (i, (kind, s)) in cards.into_iter().enumerate() {
        let x0 = 214 + i as i32 * 62;
        labelled(x, t, c(Common::Card(kind)), [x0, y + 4, x0 + 54, y + 50], s, "Card");
    }
    paint(x, t, c(Common::Dialog { foot: 0 }), [596, y, 752, y + 52], State::NONE);
    labelled(x, t, c(Common::Fab), [604, y + 8, 644, y + 44], State::NONE, "+");
    labelled(x, t, c(Common::IconButton(IconButtonKind::Standard)), [652, y + 14, 675, y + 36], State::HOT, "i");
    labelled(x, t, c(Common::IconButton(IconButtonKind::Standard)), [680, y + 14, 703, y + 36], State::CHECKED, "i");
    paint(x, t, c(Common::NavButton), [710, y + 12, 738, y + 40], State::NONE);
    y += 60;
    // bands
    paint(x, t, c(Common::ToolBar), [8, y, 250, y + 23], State::NONE);
    for (i, s) in [State::NONE, State::HOT, State::PUSHED, State::CHECKED, State::FOCUSED].into_iter().enumerate() {
        labelled(x, t, c(Common::IconButton(IconButtonKind::Standard)), [12 + i as i32 * 28, y, 35 + i as i32 * 28, y + 22], s, "a");
    }
    paint(x, t, c(Common::StatusBar), [258, y + 6, 500, y + 29], State::NONE);
    label(x, t, c(Common::StatusBar), [264, y + 6, 500, y + 29], State::NONE, "7 objects", false);
    paint(x, t, c(Common::Breadcrumb), [508, y + 4, 752, y + 28], State::NONE);
    for (i, s) in [State::NONE, State::HOT, State::PUSHED].into_iter().enumerate() {
        labelled(x, t, c(Common::BreadcrumbSegment), [511 + i as i32 * 60, y + 6, 567 + i as i32 * 60, y + 26], s, "Folder");
    }
    y += 38;
    paint(x, t, c(Common::NavigationBar), [8, y, 250, y + 40], State::NONE);
    for (i, s) in [State::SELECTED, State::NONE, State::HOT].into_iter().enumerate() {
        labelled(x, t, c(Common::NavigationItem), [14 + i as i32 * 78, y + 4, 86 + i as i32 * 78, y + 36], s, "Item");
    }
    for (i, e) in [(Bevel::Raised, Bevel::Raised), (Bevel::Sunken, Bevel::Sunken), (Bevel::Sunken, Bevel::Raised), (Bevel::Raised, Bevel::Sunken)].into_iter().enumerate() {
        let edge = Edge { outer: e.0, inner: e.1, sides: Sides::ALL, fill: true };
        paint(x, t, Part::Edge(edge), [262 + i as i32 * 50, y + 6, 302 + i as i32 * 50, y + 34], State::NONE);
    }
}

const W: i32 = 760;
const H: i32 = 770;

/// One window painted the way a frame does: back, title, buttons.
#[allow(clippy::too_many_arguments)]
fn window(x: &XpLike, t: &mut dyn Target, r: Rect, border: i32, active: bool, title: &str, buttons: &[(CaptionButton, State)]) {
    let caption = x.caption();
    let a = State::NONE.when(active, State::ACTIVE);
    paint(x, t, Part::Common(Common::WindowBack { caption: caption.height, border }), r, a);
    let band = [r[0] + border, r[1] + border, r[2] - border, r[1] + border + caption.height];
    paint(x, t, Part::Caption, band, a);
    label(x, t, Part::Caption, [band[0] + 22, band[1], band[2], band[3]], a, title, false);
    // the window icon is the consumer's
    t.fill([band[0] + 2, band[1] + 5, band[0] + 18, band[1] + 21], x.color(ColorRole::View));
    let mut right = band[2];
    for (b, s) in buttons.iter().rev() {
        let top = band[1] + (caption.height - caption.button_height) / 2;
        paint(x, t, Part::Common(Common::CaptionButton(*b, Place::Middle)), [right - caption.width, top, right, top + caption.button_height], s.with(a));
        right -= caption.width + caption.gap;
    }
    t.fill([r[0] + border, band[3], r[2] - border, r[3] - border], x.color(ColorRole::Window));
}

fn windows(x: &XpLike, t: &mut dyn Target) {
    use CaptionButton as B;
    let n = State::NONE;
    // what is behind the windows shows through the rounded corners
    t.fill([0, 0, W, 420], 0x506070);
    let normal = [(B::Minimize, n), (B::Maximize, n), (B::Close, n)];
    window(x, t, [8, 8, 372, 150], 4, true, "Active window - Documents", &normal);
    window(x, t, [388, 8, 752, 150], 4, false, "Inactive window - notes.txt", &normal);
    let menu_y = 8 + 4 + 26;
    paint(x, t, Part::MenuBar, [12, menu_y, 368, menu_y + 20], n);
    for (i, (word, s)) in [("File", State::SELECTED), ("Edit", n), ("View", State::HOT), ("Help", State::DISABLED)].into_iter().enumerate() {
        labelled(x, t, Part::MenuItem, [15 + i as i32 * 44, menu_y, 57 + i as i32 * 44, menu_y + 20], s, word);
    }
    // fixed dialog frame with help, maximized with restore
    window(x, t, [8, 160, 372, 250], 3, true, "Dialog, fixed border", &[(B::Help, n), (B::Close, n)]);
    window(x, t, [388, 160, 752, 250], 0, true, "Maximized", &[(B::Minimize, n), (B::Restore, n), (B::Close, n)]);
    // the frame of a personality: border, then caption, then buttons
    for (i, active) in [true, false].into_iter().enumerate() {
        let a = n.when(active, State::ACTIVE);
        let r = [8 + i as i32 * 380, 262, 372 + i as i32 * 380, 330];
        t.fill(inset(r, 4), x.color(ColorRole::View));
        paint(x, t, Part::WindowBorder { kind: BorderKind::Sizing, width: 4 }, r, a);
        let band = [r[0] + 4, r[1] + 4, r[2] - 4, r[1] + 30];
        paint(x, t, Part::Caption, band, a);
        label(x, t, Part::Caption, [band[0] + 6, band[1], band[2], band[3]], a, "Border and caption parts", false);
        paint(x, t, Part::CaptionButton(B::Close), [band[2] - 22, band[1] + 3, band[2], band[1] + 23], a);
    }
    // every button in every state: normal, hot, pushed, disabled, focused
    for (row, active) in [true, false].into_iter().enumerate() {
        let a = n.when(active, State::ACTIVE);
        let y = 340 + row as i32 * 40;
        paint(x, t, Part::Caption, [8, y, 752, y + 26], a);
        let mut left = 16;
        for button in [B::Minimize, B::Maximize, B::Restore, B::Help, B::Close] {
            for s in [n, State::HOT, State::PUSHED, State::DISABLED] {
                paint(x, t, Part::CaptionButton(button), [left, y + 3, left + 22, y + 23], s.with(a));
                left += 24;
            }
            left += 40;
        }
    }
    // the same frame enlarged four times, to look at the corner and glyphs
    let small = shot(96, 40, 0x506070, |t| window(x, t, [2, 2, 140, 90], 4, true, "", &normal));
    let corner = shot(96, 40, 0x506070, |t| window(x, t, [-44, 2, 94, 90], 4, true, "", &normal));
    t.fill([0, 420, W, 600], 0x506070);
    for (i, s) in [small, corner].into_iter().enumerate() {
        for y in 0..40 {
            for px in 0..94 {
                let (dx, dy) = (4 + i as i32 * 380 + px * 4, 430 + y * 4);
                t.fill([dx, dy, dx + 4, dy + 4], s.at(px, y));
            }
        }
    }
}

fn sheet(x: XpLike, f: fn(&XpLike, &mut dyn Target), h: i32) -> Shot {
    assert_tiles_equal((W, h), (41, 29), "sheet", |t| f(&x, t))
}

#[test]
fn edges_follow_the_measured_contract() {
    uui_testkit::every::assert_edges(&XpLike::modern());
    uui_testkit::every::assert_edge_colours(&XpLike::modern());
}

#[test]
fn sheet_of_controls() {
    let dir = env!("CARGO_MANIFEST_DIR");
    check(dir, "xp_like_controls", &sheet(XpLike::modern(), controls, H));
    check(dir, "xp_like_controls_era", &sheet(XpLike::era(), controls, H));
}

#[test]
fn sheet_of_windows() {
    let dir = env!("CARGO_MANIFEST_DIR");
    check(dir, "xp_like_window", &sheet(XpLike::modern(), windows, 600));
    check(dir, "xp_like_window_era", &sheet(XpLike::era(), windows, 600));
}

/// The parts of a ribbon that float, with a shadow outside them.
fn floats(part: Part) -> bool {
    matches!(part, Part::Common(Common::LooseBar { .. } | Common::Gallery { open: true } | Common::Ribbon { over: true }))
}

/// The parts whose focus is an outline around them, which goes 3 pixels out.
fn is_ringed(style: &dyn Style, mut part: Part) -> bool {
    // one that the theme does not draw is another one
    while let Part::Common(c) = part
        && !style.draws(c)
        && let Some((other, _)) = uui_theme::nearest(part, State::NONE)
    {
        part = other;
    }
    matches!(part, Part::Common(Common::Button(_) | Common::IconButton(_) | Common::Fab | Common::Chip | Common::Segment(_) | Common::NavButton | Common::Tool { .. } | Common::LooseClose | Common::GalleryTile | Common::ToolBox))
}

#[test]
fn every_part_paints_inside_its_rectangle_in_every_state() {
    let bits = [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED, State::CHECKED, State::SELECTED, State::OPEN, State::DEFAULT, State::MIXED, State::ERROR, State::ACTIVE];
    // but for the shadow of the raised card, in `scaled.rs`
    let raised = Part::Common(Common::Card(CardKind::Elevated));
    let parts: Vec<Part> = every_part().into_iter().filter(|p| *p != raised && !floats(*p)).collect();
    const BACK: Rgb = 0x00AB_CDEF;
    for theme in [XpLike::modern(), XpLike::era()] {
        for &part in &parts {
            for &s in &bits {
                for r in [[20, 20, 80, 48], [20, 20, 34, 34], [20, 20, 22, 22]] {
                    let image = shot(100, 80, BACK, |t| {
                        if let Part::Common(c) = part
                            && !theme.draws(c)
                        {
                            assert!(nearest(part, s).is_some(), "{part:?} has no drawing and no nearest");
                        }
                        paint(&theme, t, part, r, s);
                    });
                    let d = if is_ringed(&theme, part) && s.has(State::FOCUSED) { 3 } else { 0 };
                    for y in 0..80 {
                        for px in 0..100 {
                            let inside = px >= r[0] - d && px < r[2] + d && y >= r[1] - d && y < r[3] + d;
                            assert!(inside || image.at(px, y) == BACK, "{part:?} {s:?} painted ({px}, {y}) outside {r:?}");
                        }
                    }
                }
            }
        }
    }
}

/// The option a drop-down list is on looks as the selected row of a list, and
/// not as the item of a menu.
#[test]
fn an_option_is_selected_as_a_row() {
    let theme = XpLike::modern();
    let look = |part, s| {
        let image = shot(60, 20, 0xFF00FF, |t| paint(&theme, t, part, [0, 0, 60, 20], s));
        (image, theme.label(part, s, theme.default_colors()).color)
    };
    let row = Part::Common(Common::ListRow);
    let option = look(Part::MenuItem, State::HOT.with(State::EMPHASIZED));
    assert!(option == look(row, State::SELECTED));
    assert!(option != look(Part::MenuItem, State::HOT.with(State::SELECTED)));
}

/// The buttons of a number field have the face and the line of the drop
/// button, one more line between them, and arrows of its colour.
#[test]
fn spin_buttons_look_as_the_drop_button() {
    let theme = XpLike::modern();
    let r = [0, 0, 17, 10];
    let ink = |part| theme.label(part, State::NONE, theme.default_colors()).color;
    for s in [State::NONE, State::HOT, State::PUSHED, State::DISABLED] {
        let drop = shot(17, 10, 0xFF00FF, |t| paint(&theme, t, Part::DropButton, r, s));
        for up in [true, false] {
            let part = Part::Common(Common::SpinButton { up });
            let spin = shot(17, 10, 0xFF00FF, |t| paint(&theme, t, part, r, s));
            for y in 0..9 {
                assert_eq!([0, 1, 16].map(|x| spin.at(x, y)), [0, 1, 16].map(|x| drop.at(x, y)), "{s:?} {up} row {y}");
            }
            assert_eq!(spin.at(8, 9), if up { drop.at(0, 5) } else { drop.at(8, 9) }, "{s:?} {up}");
            assert_eq!(ink(part), ink(Part::DropButton));
        }
    }
}

/// The last column header has nothing to be divided from, its title has the
/// weight of the theme, and without a surface of the reverse colour the action
/// of a snackbar has the colour of its message.
#[test]
fn headers_and_the_action_of_a_snackbar() {
    for mut theme in [XpLike::modern(), XpLike::era()] {
        assert_last_header(&theme, true);
        assert_eq!(theme.header_text(), TextRole::Body);
        for text in [None, Some(Value::Color(0x0012_3456))] {
            assert!(theme.set_token("uui.color.text", text));
            let message = theme.label(Part::Common(Common::Snackbar), State::ACTIVE, theme.default_colors()).color;
            assert_eq!(theme.color(ColorRole::InverseLink), rgb(message), "{} {text:?}", theme.name());
        }
    }
}

/// The measures of the ribbon and of the movable toolbars (`docs/ribbon.md` §3).
#[test]
fn measures_of_the_tools() {
    let theme = XpLike::modern();
    let sizes = [Size::Tool, Size::ToolWidth, Size::ToolIcon, Size::ToolIconLarge, Size::RibbonTitle, Size::LooseTitle].map(|s| theme.size(s));
    assert_eq!(sizes, [22, 22, 16, 28, 17, 18]);
    assert_eq!(
        theme.tools(),
        uui_theme::ToolShape { dock_pad: [4, 2, 4, 2], solid_arrow: true, ..uui_theme::ToolShape::BASE }
    );
}

#[test]
fn the_tools_in_every_state() {
    let dir = env!("CARGO_MANIFEST_DIR");
    check(dir, "xp_like_tools", &uui_testkit::tools::sheet(&XpLike::modern()));
    check(dir, "xp_like_tools_era", &uui_testkit::tools::sheet(&XpLike::era()));
}

/// The chosen tab and what it opens are one surface.
#[test]
fn the_tab_and_the_ribbon_are_one() {
    uui_testkit::tools::assert_seam(&XpLike::modern());
    uui_testkit::tools::assert_seam(&XpLike::era());
}
