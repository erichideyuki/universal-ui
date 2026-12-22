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

use uui_testkit::every::{assert_tiles_equal, every_part};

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

#[test]
fn measures_are_the_ones_of_the_document() {
    let m = XP_MEASURES;
    // §4
    assert_eq!((m.caption_height, m.caption_button_width, m.caption_button_height, m.caption_button_gap), (28, 22, 20, 2));
    assert_eq!((m.sizing_border, m.fixed_border, m.window_radius, m.menu_bar, m.scroll_bar), (5, 3, 6, 22, 16));
    assert_eq!((m.button_height, m.button_radius, m.check_box, m.check_radius, m.radio), (24, 3, 14, 2, 14));
    assert_eq!((m.field_radius, m.field_inset, m.progress_radius, m.progress_fill_radius), (2, 2, 3, 2));
    assert_eq!((m.task_header_radius, m.focus_width), (5, 2));
    // §5
    assert_eq!((m.mixed_square, m.radio_dot, m.task_toggle, m.group_radius), (6, 6, 16, 4));
    assert_eq!((m.caption_button_radius, m.menu_item_radius, m.menu_item_margin, m.separator_margin), (4, 3, 2, 4));
}

#[test]
fn the_theme_answers_with_those_measures() {
    let x = XpLike::modern();
    assert_eq!(x.metric(Metric::CaptionHeight), Some(28));
    assert_eq!(x.metric(Metric::SizingBorder), Some(5));
    assert_eq!(x.metric(Metric::FixedBorder), Some(3));
    assert_eq!(x.metric(Metric::MenuHeight), Some(22));
    assert_eq!(x.metric(Metric::ScrollWidth), Some(16));
    assert_eq!(x.metric(Metric::FieldInset), Some(2));
    assert_eq!(x.size(Size::Button), 24);
    assert_eq!(x.size(Size::ScrollBar), 16);
    assert_eq!(x.preferred(Part::CheckBox), Some((14, 14)));
    assert_eq!(x.preferred(Part::Scroll { part: ScrollPart::ArrowStart, vertical: true }), Some((16, 16)));
    let c = x.caption();
    assert_eq!((c.height, c.width, c.close_width, c.button_height, c.gap, c.border, c.radius, c.margin), (28, 22, 22, 20, 2, 5, 6, 0));
    assert_eq!(c.order, [CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close]);
    assert_eq!(c.align, CaptionAlign::Top);
    assert_eq!(x.text(TextRole::Body).faces, ["Segoe UI", "Tahoma"]);
    assert!(x.text(TextRole::Body).smooth && !XpLike::era().text(TextRole::Body).smooth);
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
            labelled(x, t, part, [col(i), y, col(i) + 84, y + 24], s.with(extra), "Button");
        }
        y += 28;
    }
    // check box and radio: off, checked, mixed
    for (part, extra) in [(Part::CheckBox, State::NONE), (Part::CheckBox, State::CHECKED), (Part::CheckBox, State::MIXED), (Part::RadioButton, State::NONE), (Part::RadioButton, State::CHECKED), (c(Common::Switch { position: 1000 }), State::NONE)] {
        for (i, s) in STATES.iter().enumerate() {
            let s = s.with(extra);
            paint(x, t, part, [col(i), y, col(i) + 14, y + 14], s);
            label(x, t, part, [col(i) + 20, y, col(i) + 84, y + 14], s, "Option", false);
            if s.has(State::FOCUSED) {
                paint(x, t, Part::FocusRect, [col(i) + 17, y - 2, col(i) + 60, y + 16], State::NONE);
            }
        }
        y += 19;
    }
    y += 4;
    // fields, combo and error
    for (i, s) in STATES.iter().enumerate() {
        let r = [col(i), y, col(i) + 84, y + 22];
        let field = c(Common::Field { kind: FieldKind::Outlined, notch: None });
        paint(x, t, field, r, *s);
        label(x, t, field, inset(r, 4), *s, "Text", false);
        let r = [col(i), y + 26, col(i) + 84, y + 48];
        paint(x, t, field, r, *s);
        label(x, t, field, inset(r, 4), *s, "Combo", false);
        paint(x, t, Part::DropButton, [r[2] - 17, r[1] + 1, r[2] - 1, r[3] - 1], *s);
    }
    let r = [col(6), y, col(6) + 84, y + 22];
    paint(x, t, c(Common::Field { kind: FieldKind::Outlined, notch: None }), r, State::ERROR);
    paint(x, t, Part::FieldFrame, [col(6), y + 26, col(6) + 84, y + 48], State::NONE);
    y += 54;
    // scroll bars, one per state
    for (i, s) in STATES.iter().enumerate() {
        let (x0, x1) = (col(i), col(i) + 90);
        let part = |part| Part::Scroll { part, vertical: false };
        paint(x, t, part(ScrollPart::ArrowStart), [x0, y, x0 + 16, y + 16], *s);
        paint(x, t, part(ScrollPart::Track), [x0 + 16, y, x1 - 16, y + 16], *s);
        paint(x, t, part(ScrollPart::Thumb), [x0 + 24, y, x0 + 56, y + 16], *s);
        paint(x, t, part(ScrollPart::ArrowEnd), [x1 - 16, y, x1, y + 16], *s);
        // slider under it
        let slider = [x0, y + 20, x1, y + 42];
        paint(x, t, c(Common::SliderTrack { value: 400 }), slider, *s);
        paint(x, t, c(Common::SliderThumb), [x0 + 30, y + 21, x0 + 41, y + 41], *s);
    }
    let v = |part| Part::Scroll { part, vertical: true };
    let vx = col(6) + 4;
    paint(x, t, v(ScrollPart::ArrowStart), [vx, y - 4, vx + 16, y + 12], State::NONE);
    paint(x, t, v(ScrollPart::Track), [vx, y + 12, vx + 16, y + 50], State::NONE);
    paint(x, t, v(ScrollPart::Thumb), [vx, y + 16, vx + 16, y + 42], State::NONE);
    paint(x, t, v(ScrollPart::ArrowEnd), [vx, y + 50, vx + 16, y + 66], State::NONE);
    paint(x, t, Part::SizeGrip, [vx + 30, y + 46, vx + 46, y + 62], State::NONE);
    y += 50;
    // progress
    for (i, value) in [0u16, 30, 620, 1000].into_iter().enumerate() {
        paint(x, t, c(Common::Progress { value }), [col(i), y, col(i) + 84, y + 16], State::NONE);
    }
    paint(x, t, c(Common::ProgressBusy { phase: 100 }), [col(4), y, col(4) + 84, y + 16], State::NONE);
    paint(x, t, c(Common::ProgressRing { value: 700 }), [col(5), y - 2, col(5) + 28, y + 26], State::NONE);
    paint(x, t, c(Common::ProgressRingBusy { phase: 30 }), [col(5) + 40, y - 2, col(5) + 68, y + 26], State::NONE);
    for (i, b) in [1, 2].into_iter().enumerate() {
        let r = [col(6) + 60 + i as i32 * 30, y + 1, col(6) + 70 + i as i32 * 30 + b * 6, y + 15];
        labelled(x, t, c(Common::Badge), r, State::NONE, if b == 1 { "3" } else { "12" });
    }
    y += 30;
    // tabs over their panel, segments, chips, column headers
    for (i, s) in [State::SELECTED, State::NONE, State::HOT, State::PUSHED, State::DISABLED, State(State::SELECTED.0 | State::FOCUSED.0)].into_iter().enumerate() {
        labelled(x, t, c(Common::Tab), [8 + i as i32 * 62, y, 8 + i as i32 * 62 + 62, y + 24], s, "Tab");
    }
    paint(x, t, c(Common::TabPanel), [8, y + 24, 392, y + 44], State::NONE);
    for (i, (s, place)) in [(State::NONE, Place::First), (State::SELECTED, Place::Middle), (State::HOT, Place::Middle), (State::DISABLED, Place::Last)].into_iter().enumerate() {
        labelled(x, t, c(Common::Segment(place)), [404 + i as i32 * 46, y, 450 + i as i32 * 46, y + 24], s, "Seg");
    }
    for (i, s) in [State::NONE, State::CHECKED, State(State::HOT.0), State::DISABLED].into_iter().enumerate() {
        labelled(x, t, c(Common::Chip), [596 + i as i32 * 40, y + 2, 632 + i as i32 * 40, y + 24], s, "Chip");
    }
    y += 52;
    // menus
    paint(x, t, Part::MenuBar, [8, y, 190, y + 22], State::NONE);
    for (i, s) in [State::NONE, State::SELECTED, State::HOT].into_iter().enumerate() {
        labelled(x, t, Part::MenuItem, [10 + i as i32 * 50, y + 1, 56 + i as i32 * 50, y + 21], s, "Menu");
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
    paint(x, t, c(Common::Card(CardKind::Filled)), [198, y, 334, y + 140], State::NONE);
    for (i, s) in [State::NONE, State::HOT, State::SELECTED, State::FOCUSED, State(State::SELECTED.0 | State::FOCUSED.0), State::DISABLED, State(State::SELECTED.0 | State::DISABLED.0)].into_iter().enumerate() {
        let r = [200, y + 2 + i as i32 * 19, 332, y + 20 + i as i32 * 19];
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
        let r = [514, y + 6 + i as i32 * 26, 614, y + 30 + i as i32 * 26];
        labelled(x, t, c(Common::SideItem), r, s, "Side item");
    }
    // calendar days
    for (i, s) in [State::NONE, State::HOT, State::SELECTED, State::DEFAULT, State(State::DEFAULT.0 | State::SELECTED.0), State::FOCUSED, State::DISABLED].into_iter().enumerate() {
        let (cx, cy) = (628 + (i as i32 % 4) * 28, y + (i as i32 / 4) * 28);
        labelled(x, t, c(Common::CalendarDay), [cx, cy, cx + 24, cy + 24], s, "8");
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
        labelled(x, t, c(Common::ColumnHeader), [8 + i as i32 * 70, y, 78 + i as i32 * 70, y + 20], s, "Name");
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
    paint(x, t, c(Common::Dialog), [596, y, 752, y + 52], State::NONE);
    labelled(x, t, c(Common::Fab), [604, y + 8, 644, y + 44], State::NONE, "+");
    labelled(x, t, c(Common::IconButton(IconButtonKind::Standard)), [652, y + 14, 676, y + 38], State::HOT, "i");
    labelled(x, t, c(Common::IconButton(IconButtonKind::Standard)), [680, y + 14, 704, y + 38], State::CHECKED, "i");
    paint(x, t, c(Common::NavButton), [710, y + 12, 738, y + 40], State::NONE);
    y += 60;
    // bands
    paint(x, t, c(Common::ToolBar), [8, y, 250, y + 32], State::NONE);
    for (i, s) in [State::NONE, State::HOT, State::PUSHED, State::CHECKED, State::FOCUSED].into_iter().enumerate() {
        labelled(x, t, c(Common::IconButton(IconButtonKind::Standard)), [12 + i as i32 * 28, y + 4, 36 + i as i32 * 28, y + 28], s, "a");
    }
    paint(x, t, c(Common::StatusBar), [258, y + 6, 500, y + 28], State::NONE);
    label(x, t, c(Common::StatusBar), [264, y + 6, 500, y + 28], State::NONE, "7 objects", false);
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
    t.fill([band[0] + 2, band[1] + 6, band[0] + 18, band[1] + 22], x.color(ColorRole::View));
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
    window(x, t, [8, 8, 372, 150], 5, true, "Active window - Documents", &normal);
    window(x, t, [388, 8, 752, 150], 5, false, "Inactive window - notes.txt", &normal);
    let menu_y = 8 + 5 + 28;
    paint(x, t, Part::MenuBar, [13, menu_y, 367, menu_y + 22], n);
    for (i, (word, s)) in [("File", State::SELECTED), ("Edit", n), ("View", State::HOT), ("Help", State::DISABLED)].into_iter().enumerate() {
        labelled(x, t, Part::MenuItem, [15 + i as i32 * 44, menu_y + 1, 57 + i as i32 * 44, menu_y + 21], s, word);
    }
    // fixed dialog frame with help, maximized with restore
    window(x, t, [8, 160, 372, 250], 3, true, "Dialog, fixed border", &[(B::Help, n), (B::Close, n)]);
    window(x, t, [388, 160, 752, 250], 0, true, "Maximized", &[(B::Minimize, n), (B::Restore, n), (B::Close, n)]);
    // the frame of a personality: border, then caption, then buttons
    for (i, active) in [true, false].into_iter().enumerate() {
        let a = n.when(active, State::ACTIVE);
        let r = [8 + i as i32 * 380, 262, 372 + i as i32 * 380, 330];
        t.fill(inset(r, 5), x.color(ColorRole::View));
        paint(x, t, Part::WindowBorder { kind: BorderKind::Sizing, width: 5 }, r, a);
        let band = [r[0] + 5, r[1] + 5, r[2] - 5, r[1] + 33];
        paint(x, t, Part::Caption, band, a);
        label(x, t, Part::Caption, [band[0] + 6, band[1], band[2], band[3]], a, "Border and caption parts", false);
        paint(x, t, Part::CaptionButton(B::Close), [band[2] - 22, band[1] + 4, band[2], band[1] + 24], a);
    }
    // every button in every state: normal, hot, pushed, disabled, focused
    for (row, active) in [true, false].into_iter().enumerate() {
        let a = n.when(active, State::ACTIVE);
        let y = 340 + row as i32 * 40;
        paint(x, t, Part::Caption, [8, y, 752, y + 28], a);
        let mut left = 16;
        for button in [B::Minimize, B::Maximize, B::Restore, B::Help, B::Close] {
            for s in [n, State::HOT, State::PUSHED, State::DISABLED] {
                paint(x, t, Part::CaptionButton(button), [left, y + 4, left + 22, y + 24], s.with(a));
                left += 24;
            }
            left += 40;
        }
    }
    // the same frame enlarged four times, to look at the corner and glyphs
    let small = shot(96, 40, 0x506070, |t| window(x, t, [2, 2, 140, 90], 5, true, "", &normal));
    let corner = shot(96, 40, 0x506070, |t| window(x, t, [-44, 2, 94, 90], 5, true, "", &normal));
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

#[test]
fn every_part_paints_inside_its_rectangle_in_every_state() {
    let bits = [State::NONE, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED, State::CHECKED, State::SELECTED, State::OPEN, State::DEFAULT, State::MIXED, State::ERROR, State::ACTIVE];
    let parts = every_part();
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
                    for y in 0..80 {
                        for px in 0..100 {
                            let inside = px >= r[0] && px < r[2] && y >= r[1] && y < r[3];
                            assert!(inside || image.at(px, y) == BACK, "{part:?} {s:?} painted ({px}, {y}) outside {r:?}");
                        }
                    }
                }
            }
        }
    }
}
