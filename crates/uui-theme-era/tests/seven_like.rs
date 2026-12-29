// SPDX-License-Identifier: MPL-2.0

//! Contract tests of the 7-like theme against `docs/tema-7-like.md`, and its
//! reference sheets.

use uui_scene::shape::{Brush, Corners, Smoothing, fill_round};
use uui_scene::{Rect, Rgb, Target};
use uui_testkit::{Shot, check, shot};
use uui_theme::{
    Bevel, BorderKind, ButtonKind, CaptionAlign, CaptionButton, CardKind, ColorRole, Common, Drawn, Edge, FieldKind, IconButtonKind, Metric, Part, Place, ScrollPart, Side, Sides, Size,
    State, Style, TextRole, Theme, Value, rgb,
};
use uui_theme_era::{Glass, SEVEN_LIKE_PALETTE, SevenLike};

use uui_testkit::every::{assert_last_header, assert_tiles_equal, every_part};

const DIR: &str = env!("CARGO_MANIFEST_DIR");
const N: State = State::NONE;
const GLASSES: [Glass; 3] = [Glass::Translucent, Glass::Opaque, Glass::Plain];

fn named(name: &str) -> Rgb {
    SEVEN_LIKE_PALETTE.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no colour {name}")).1
}

#[test]
fn palette_is_the_table_of_the_document() {
    let doc = std::fs::read_to_string(format!("{DIR}/../../docs/tema-7-like.md")).expect("specification");
    let section = doc.split("## 3. ").nth(1).expect("§3").split("**Cores do sistema").next().expect("table");
    let mut rows = Vec::new();
    for line in section.lines() {
        let cells: Vec<&str> = line.split('|').map(|c| c.trim().trim_matches('`')).collect();
        if cells.len() > 3 && cells[2].starts_with('#') {
            rows.push((cells[1].to_string(), u32::from_str_radix(&cells[2][1..], 16).expect("hex")));
        }
    }
    let ours: Vec<(String, Rgb)> = SEVEN_LIKE_PALETTE.iter().map(|(n, c)| (n.to_string(), *c)).collect();
    assert_eq!(ours, rows);
}

#[test]
fn system_colours_of_the_document() {
    let style = SevenLike::new(Glass::Opaque);
    let colors = style.default_colors();
    let table = [
        (15, "nevoa-50"),
        (5, "branco"),
        (8, "nevoa-900"),
        (18, "nevoa-900"),
        (13, "ceu-600"),
        (14, "branco"),
        (17, "cinza-texto"),
        (2, "vidro-200"),
        (27, "vidro-400"),
        (9, "nevoa-900"),
        (3, "fosco-alto"),
        (28, "fosco-baixo"),
        (19, "titulo-inativo"),
    ];
    for (index, name) in table {
        assert_eq!(rgb(colors[index]), named(name), "index {index}");
    }
}

/// Every measure with where it comes from (`ORIGEM-seven-like.md`): the
/// guide of the vendor for the 7 (L-7), the controls of the host at version 6
/// (H6), the MIT source of WPF's Aero theme (WPF), the bridge, or us.
const SIZES: &[(Size, i32, &str)] = &[
    (Size::Button, 23, "L-7"),
    (Size::ButtonMin, 75, "L-7"),
    (Size::ButtonPad, 10, "ours"),
    (Size::ButtonGap, 5, "ours"),
    (Size::ButtonIcon, 16, "Icon"),
    (Size::IconButton, 22, "H6"),
    (Size::IconButtonWidth, 23, "H6"),
    (Size::IconButtonIcon, 16, "Icon"),
    (Size::Icon, 16, "L-icons"),
    (Size::NavigationIcon, 16, "Icon"),
    (Size::Fab, 32, "ours"),
    (Size::FabPad, 10, "ButtonPad"),
    (Size::FabGap, 5, "ButtonGap"),
    (Size::Field, 23, "L-7"),
    (Size::Select, 23, "H6"),
    (Size::FieldPad, 6, "H6"),
    (Size::Check, 13, "WPF"),
    (Size::Radio, 13, "Check: the 12 of WPF is not in the middle of its cell"),
    (Size::CheckRow, 17, "L-7"),
    (Size::LabelGap, 5, "L-7"),
    (Size::SwitchWidth, 32, "ours"),
    (Size::SwitchHeight, 16, "ours"),
    (Size::SliderThumb, 11, "WPF"),
    (Size::SliderThumbHeight, 22, "WPF"),
    (Size::SliderTrack, 24, "L-7"),
    (Size::Progress, 15, "L-7"),
    (Size::ProgressRing, 22, "Button"),
    (Size::Loading, 22, "Button"),
    (Size::Tab, 22, "H6"),
    (Size::TabPad, 6, "H6, WPF"),
    (Size::Segment, 23, "Button"),
    (Size::Chip, 23, "Select"),
    (Size::Row, 19, "H6"),
    (Size::Row2, 0, "the component"),
    (Size::Row3, 0, "the component"),
    (Size::TreeRow, 18, "H6"),
    (Size::TableRow, 19, "H6"),
    (Size::ListInset, 0, "ours"),
    (Size::RowPad, 7, "Gap"),
    (Size::ColumnHeader, 22, "ours"),
    (Size::MenuItem, 22, "WPF"),
    (Size::MenuSeparator, 7, "ours"),
    (Size::MenuPad, 2, "ours"),
    (Size::MenuPadX, 2, "ours"),
    // the icon column of 30, its line and 6 before the label
    (Size::MenuLead, 37, "ours"),
    (Size::MenuBar, 20, "H6"),
    (Size::ToolBar, 32, "ours"),
    (Size::ToolGroupPad, 0, "ours"),
    (Size::ToolGroupGap, 0, "ours"),
    (Size::StatusBar, 23, "H6"),
    (Size::SideItem, 22, "ours"),
    (Size::SideSection, 22, "SideItem"),
    (Size::ExpanderHeader, 22, "SideItem"),
    (Size::SideInset, 0, "ours"),
    (Size::SideIndent, 16, "ours"),
    (Size::RailItem, 48, "ours"),
    (Size::Rail, 64, "ours"),
    (Size::SideBar, 200, "ours"),
    (Size::NavigationBar, 54, "ours"),
    (Size::ScrollBar, 17, "H6"),
    (Size::CardPad, 9, "L-7"),
    (Size::DialogPad, 11, "L-7"),
    (Size::Gap, 7, "L-7"),
    (Size::Spacing, 11, "L-7"),
    (Size::CalendarDay, 24, "ours"),
    (Size::CalendarDayWidth, 24, "ours"),
    (Size::Tool, 22, "ours"),
    (Size::ToolWidth, 22, "ours"),
    (Size::ToolIcon, 16, "ours"),
    (Size::ToolIconLarge, 28, "ours"),
    (Size::RibbonTitle, 17, "ours"),
    (Size::LooseTitle, 18, "ours"),
];

#[test]
fn sizes_and_their_sources() {
    let style = SevenLike::new(Glass::Opaque);
    let origin = include_str!("../ORIGEM-seven-like.md");
    let mut all = Size::ALL.to_vec();
    all.sort_by_key(|s| SIZES.iter().position(|t| t.0 == *s));
    assert_eq!(SIZES.iter().map(|s| s.0).collect::<Vec<_>>(), all, "every size, once");
    for (size, value, source) in SIZES {
        assert_eq!(style.size(*size), *value, "{size:?}, {source}");
        for tag in source.split(", ").filter(|t| ["L-7", "L-icons", "H6", "WPF"].contains(t)) {
            assert!(origin.contains(&format!("| {tag} |")), "{tag} is not in the ORIGEM");
        }
    }
}

#[test]
fn measures_of_the_frame() {
    let style = SevenLike::new(Glass::Opaque);
    let metrics = [
        (Metric::CaptionHeight, 30),
        (Metric::CaptionButtonWidth, 28),
        (Metric::SizingBorder, 6),
        (Metric::FixedBorder, 4),
        (Metric::MenuHeight, 20),
        (Metric::ScrollWidth, 17),
        (Metric::ScrollHeight, 17),
        (Metric::FieldInset, 2),
    ];
    for (m, v) in metrics {
        assert_eq!(style.metric(m), Some(v), "{m:?}");
    }
    let shape = style.caption();
    assert_eq!((shape.height, shape.width, shape.close_width, shape.button_height), (30, 28, 40, 20));
    assert_eq!((shape.border, shape.radius, shape.gap, shape.side), (6, 6, 0, Side::Right));
    assert_eq!(shape.order, [CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close]);
    assert_eq!(shape.align, CaptionAlign::Top);
    // the last button ends on the client line: 5 px from the outer edge of a border of 6
    assert_eq!(shape.border + shape.margin, 5);
    assert!(shape.icon && !shape.centre_title);
    // L-7f: 9 pt for everything, 12 pt for the main instruction
    for role in [TextRole::Body, TextRole::Button, TextRole::Menu, TextRole::Caption] {
        let text = style.text(role);
        assert_eq!((text.faces[0], text.size, text.weight, text.line), ("Segoe UI", 12, 400, 15), "{role:?}");
    }
    assert_eq!(style.text(TextRole::Title).size, 16);
    assert_eq!(style.preferred(Part::CheckBox), Some((13, 13)));
    assert_eq!(style.preferred(Part::DropButton), Some((17, 21)));
    assert_eq!(style.preferred(Part::CaptionButton(CaptionButton::Close)), Some((40, 20)));
    assert_eq!(style.preferred(Part::Scroll { part: ScrollPart::ArrowStart, vertical: true }), Some((16, 16)));
}

const WINDOW: Rect = [0, 0, 120, 90];

fn framed(glass: Glass, state: State, back: Rgb) -> Shot {
    let style = SevenLike::new(glass);
    shot(120, 90, back, |t| {
        let part = Part::Common(Common::WindowBack { caption: 30, border: 6 });
        assert_eq!(style.draw(t, part, WINDOW, state, style.default_colors()), Drawn::Done);
    })
}

#[test]
fn frame_gradient_lines_and_client() {
    let s = framed(Glass::Opaque, State::ACTIVE, 0xFF00FF);
    assert_eq!(s.at(60, 0), named("vidro-borda"));
    assert_eq!(s.at(60, 1), named("vidro-luz"));
    assert_eq!(s.at(60, 14), named("vidro-200"));
    assert_eq!(s.at(60, 15), named("vidro-300"));
    // the last row is under the outer line: the one above is one step from the end
    assert!((s.at(60, 88) & 0xFF).abs_diff(named("vidro-400") & 0xFF) <= 1, "foot of the gradient");
    assert_eq!(s.at(5, 50), named("vidro-linha"), "line round the client area");
    assert_eq!(s.at(60, 35), named("vidro-linha"));
    assert_eq!(s.at(6, 36), 0xFF00FF, "the client area is not painted");
    assert_eq!(s.at(113, 83), 0xFF00FF);
    assert_eq!(s.at(0, 0), 0xFF00FF, "outside the round corner");
    assert_eq!(s.at(0, 89), 0xFF00FF, "the four corners are round");

    let off = framed(Glass::Opaque, N, 0xFF00FF);
    assert_eq!(off.at(60, 0), named("fosco-borda"));
    assert_eq!(off.at(60, 1), named("branco"));
    assert_eq!(off.at(60, 14), named("fosco-alto"));
    assert_eq!(off.at(2, 15), named("fosco-meio"));
    assert_eq!(off.at(5, 50), named("fosco-borda"));

    let flat = framed(Glass::Plain, State::ACTIVE, 0xFF00FF);
    for y in [1, 14, 15, 30] {
        assert_eq!(flat.at(60, y), named("vidro-300"));
    }
    assert_eq!(framed(Glass::Plain, N, 0).at(2, 60), named("fosco-meio"));
}

#[test]
fn translucent_frame_shows_what_is_behind() {
    // through black and white the difference is what the frame lets through
    let through = |state, x, y| {
        let (a, b) = (framed(Glass::Translucent, state, 0x000000), framed(Glass::Translucent, state, 0xFFFFFF));
        255 - ((b.at(x, y) & 0xFF) - (a.at(x, y) & 0xFF))
    };
    let near = |got: u32, want: u32| assert!(got.abs_diff(want) <= 2, "alpha {got}, not {want}");
    near(through(State::ACTIVE, 60, 8), 168);
    near(through(State::ACTIVE, 2, 60), 148);
    near(through(N, 60, 8), 204);
    near(through(N, 2, 60), 204);
    assert_eq!(framed(Glass::Translucent, State::ACTIVE, 0x123456).at(60, 60), 0x123456, "client untouched");
}

#[test]
fn gloss_has_two_halves_only_with_effect() {
    let column = |glass| {
        let style = SevenLike::new(glass);
        shot(40, 24, 0, |t| {
            style.draw(t, Part::PushButton, [0, 0, 40, 24], N, style.default_colors());
        })
    };
    let step = |s: &Shot| (s.at(20, 11) & 0xFF).abs_diff(s.at(20, 12) & 0xFF);
    let gloss = column(Glass::Opaque);
    assert_eq!(gloss.at(20, 1), named("branco"));
    assert_eq!(gloss.at(20, 11), named("nevoa-50"));
    assert_eq!(gloss.at(20, 12), named("nevoa-100"));
    assert_eq!(gloss.at(20, 22), named("nevoa-200"));
    let flat = column(Glass::Plain);
    assert!(step(&flat) < step(&gloss));
    assert_eq!(flat.at(20, 1), named("branco"));
}

const STATES: [State; 10] = [N, State::HOT, State::PUSHED, State::CHECKED, State::MIXED, State::SELECTED, State::FOCUSED, State::DEFAULT, State::DISABLED, State::OPEN];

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
    matches!(part, Part::Common(Common::Button(_) | Common::IconButton(_) | Common::Fab | Common::Chip | Common::Segment(_) | Common::NavButton | Common::Tool { .. } | Common::LooseClose | Common::GalleryTile))
}

#[test]
fn every_part_is_drawn_inside_its_rectangle() {
    // but for the shadow of the raised card, in `scaled.rs`
    let raised = Part::Common(Common::Card(CardKind::Elevated));
    for glass in GLASSES {
        let style = SevenLike::new(glass);
        for part in every_part().into_iter().filter(|p| *p != raised && !floats(*p)) {
            if let Part::Common(c) = part
                && !style.draws(c)
            {
                assert!(c.is_rare() || matches!(c, Common::MenuTitle | Common::Select { .. } | Common::Combo { .. } | Common::ListFrame));
                continue;
            }
            for s in STATES {
                for s in [s, s.with(State::ACTIVE)] {
                    let painted = shot(72, 56, 0xFF00FF, |t| {
                        assert_eq!(style.draw(t, part, [8, 8, 64, 48], s, style.default_colors()), Drawn::Done, "{part:?}");
                    });
                    let d = if is_ringed(&style, part) && s.has(State::FOCUSED) { 3 } else { 0 };
                    for y in 0..56 {
                        for x in 0..72 {
                            assert!((8 - d..64 + d).contains(&x) && (8 - d..48 + d).contains(&y) || painted.at(x, y) == 0xFF00FF, "{part:?} {s:?} painted outside at {x},{y}");
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn labels_are_readable_on_what_is_painted() {
    let luma = |c: Rgb| ((c >> 16 & 0xFF) * 3 + (c >> 8 & 0xFF) * 6 + (c & 0xFF)) / 10;
    let parts = [
        Part::PushButton,
        Part::MenuItem,
        Part::Common(Common::ListRow),
        Part::Common(Common::SideItem),
        Part::Common(Common::Tab(Place::Only)),
        Part::Common(Common::Segment(Place::Only)),
        Part::Common(Common::Chip),
        Part::Common(Common::CalendarDay),
        Part::Common(Common::ColumnHeader(Place::Middle)),
        Part::Common(Common::NavButton),
        Part::Common(Common::Badge),
        Part::Common(Common::IconButton(IconButtonKind::Filled)),
        Part::Common(Common::Snackbar),
        Part::Common(Common::Tooltip),
    ];
    for glass in GLASSES {
        let style = SevenLike::new(glass);
        for part in parts {
            for s in [N, State::HOT, State::PUSHED, State::SELECTED, State::DEFAULT] {
                let painted = shot(60, 30, style.color(uui_theme::ColorRole::View), |t| {
                    style.draw(t, part, [0, 0, 60, 30], s, style.default_colors());
                });
                let ink = rgb(style.label(part, s, style.default_colors()).color);
                let contrast = luma(ink).abs_diff(luma(painted.at(30, 15)));
                assert!(contrast >= 90, "{glass:?} {part:?} {s:?}: contrast {contrast}");
            }
        }
    }
}

#[test]
fn what_is_chosen_looks_the_same_everywhere() {
    let items = [Common::ListRow, Common::SideItem, Common::RailItem, Common::NavigationItem, Common::CalendarDay, Common::Card(CardKind::Outlined)];
    for glass in GLASSES {
        let style = SevenLike::new(glass);
        let face = |part, s| {
            shot(60, 30, 0xFF00FF, |t| {
                style.draw(t, Part::Common(part), [0, 0, 60, 30], s, style.default_colors());
            })
            .at(30, 15)
        };
        for part in items {
            assert_eq!(face(part, State::SELECTED), named("ceu-200"), "{part:?}");
            assert_eq!(face(part, State::HOT), named("ceu-50"), "{part:?}");
            assert_eq!(rgb(style.label(Part::Common(part), State::SELECTED, style.default_colors()).color), named("nevoa-900"), "{part:?}");
        }
        // the mark that folds shows on both selections
        for s in [State::SELECTED, State::SELECTED.with(State::EMPHASIZED)] {
            let paint = |fold: bool| {
                shot(40, 20, 0xFF00FF, |t| {
                    style.draw(t, Part::Common(Common::SideItem), [0, 0, 40, 20], s, style.default_colors());
                    if fold {
                        style.draw(t, Part::Common(Common::TreeToggle), [10, 0, 30, 20], s, style.default_colors());
                    }
                })
            };
            let luma = |c: Rgb| ((c >> 16 & 0xFF) * 3 + (c >> 8 & 0xFF) * 6 + (c & 0xFF)) / 10;
            let (with, bare) = (paint(true), paint(false));
            let most = with.pixels.iter().zip(&bare.pixels).map(|(a, b)| luma(*a).abs_diff(luma(*b))).max();
            assert!(most > Some(120), "{s:?} {most:?}");
        }
    }
}

#[test]
fn clipped_tiles_equal_whole() {
    for glass in GLASSES {
        let style = SevenLike::new(glass);
        let paint = |t: &mut dyn Target| {
            backdrop(t, [0, 0, 760, 760]);
            window(t, &style, [20, 20, 400, 240], State::ACTIVE);
            for (i, part) in every_part().into_iter().enumerate() {
                let (x, y) = (i as i32 % 10 * 74 + 6, i as i32 / 10 * 40 + 250);
                style.draw(t, part, [x, y, x + 64, y + 30], State::FOCUSED.with(State::ACTIVE), style.default_colors());
            }
        };
        // translucency accumulates over itself, so each tile repaints its backdrop
        assert_tiles_equal((760, 760), (31, 23), &format!("{glass:?}"), paint);
    }
}

#[test]
fn edges_follow_the_measured_contract() {
    uui_testkit::every::assert_edges(&SevenLike::new(Glass::Opaque));
}

// ----- sheets -----

/// Small upper-case letters of 3 by 5 pixels, only so that the sheets read.
fn letter(c: char) -> u16 {
    let rows: [u16; 5] = match c.to_ascii_uppercase() {
        'A' => [2, 5, 7, 5, 5],
        'B' => [6, 5, 6, 5, 6],
        'C' => [3, 4, 4, 4, 3],
        'D' => [6, 5, 5, 5, 6],
        'E' => [7, 4, 6, 4, 7],
        'F' => [7, 4, 6, 4, 4],
        'G' => [3, 4, 5, 5, 3],
        'H' => [5, 5, 7, 5, 5],
        'I' => [7, 2, 2, 2, 7],
        'J' => [1, 1, 1, 5, 2],
        'K' => [5, 5, 6, 5, 5],
        'L' => [4, 4, 4, 4, 7],
        'M' => [5, 7, 7, 5, 5],
        'N' => [6, 5, 5, 5, 5],
        'O' => [2, 5, 5, 5, 2],
        'P' => [6, 5, 6, 4, 4],
        'Q' => [2, 5, 5, 6, 3],
        'R' => [6, 5, 6, 5, 5],
        'S' => [3, 4, 2, 1, 6],
        'T' => [7, 2, 2, 2, 2],
        'U' => [5, 5, 5, 5, 7],
        'V' => [5, 5, 5, 5, 2],
        'W' => [5, 5, 7, 7, 5],
        'X' => [5, 5, 2, 5, 5],
        'Y' => [5, 5, 2, 2, 2],
        'Z' => [7, 1, 2, 4, 7],
        '1' => [2, 6, 2, 2, 7],
        '2' => [6, 1, 2, 4, 7],
        '-' => [0, 0, 7, 0, 0],
        _ => [0; 5],
    };
    rows.iter().fold(0, |all, r| all << 3 | r)
}

/// Text with its left edge at `x`, centred on `y`.
fn text(t: &mut dyn Target, s: &str, x: i32, y: i32, color: Rgb) {
    for (i, c) in (0..).zip(s.chars()) {
        let bits = letter(c);
        for p in 0..15 {
            if bits >> (14 - p) & 1 == 1 {
                let (px, py) = (x + i * 4 + p % 3, y - 2 + p / 3);
                t.fill([px, py, px + 1, py + 1], color);
            }
        }
    }
}

fn draw(t: &mut dyn Target, style: &SevenLike, part: Part, r: Rect, s: State) {
    assert_eq!(style.draw(t, part, r, s, style.default_colors()), Drawn::Done);
}

/// A part with a centred label in its own colour.
fn labelled(t: &mut dyn Target, style: &SevenLike, part: Part, r: Rect, s: State, name: &str) {
    draw(t, style, part, r, s);
    let c = style.content(part, r, s);
    let w = name.len() as i32 * 4 - 1;
    text(t, name, (c[0] + c[2] - w) / 2, (c[1] + c[3]) / 2, rgb(style.label(part, s, style.default_colors()).color));
}

fn title(t: &mut dyn Target, style: &SevenLike, s: &str, y: i32) {
    text(t, s, 8, y, style.color(uui_theme::ColorRole::Text));
}

fn controls(t: &mut dyn Target, style: &SevenLike) {
    let c = style.default_colors();
    style.draw(t, Part::DialogFace, [0, 0, 760, 900], N, c);
    let states = [("normal", N), ("hot", State::HOT), ("pushed", State::PUSHED), ("focus", State::FOCUSED), ("default", State::DEFAULT), ("disabled", State::DISABLED)];
    for (i, (name, _)) in states.iter().enumerate() {
        text(t, name, 100 + i as i32 * 92, 8, style.color(uui_theme::ColorRole::Text));
    }
    let mut y = 18;
    let rows: [(&str, Part, State, i32, i32); 18] = [
        ("button", Part::PushButton, N, 75, 23),
        ("text button", Part::Common(Common::Button(ButtonKind::Text)), N, 75, 23),
        ("icon tonal", Part::Common(Common::IconButton(IconButtonKind::Tonal)), N, 23, 22),
        ("icon filled", Part::Common(Common::IconButton(IconButtonKind::Filled)), N, 23, 22),
        ("check", Part::CheckBox, N, 13, 13),
        ("checked", Part::CheckBox, State::CHECKED, 13, 13),
        ("mixed", Part::CheckBox, State::MIXED, 13, 13),
        ("radio", Part::RadioButton, N, 13, 13),
        ("radio on", Part::RadioButton, State::CHECKED, 13, 13),
        ("switch off", Part::Common(Common::Switch { position: 0 }), N, 26, 13),
        ("switch on", Part::Common(Common::Switch { position: 1000 }), N, 26, 13),
        ("chip", Part::Common(Common::Chip), N, 60, 23),
        ("chip on", Part::Common(Common::Chip), State::CHECKED, 60, 23),
        ("field", Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None }), N, 82, 23),
        ("search", Part::Common(Common::Field { kind: FieldKind::Search, notch: None }), N, 82, 23),
        ("list row", Part::Common(Common::ListRow), N, 82, 19),
        ("list sel", Part::Common(Common::ListRow), State::SELECTED, 82, 19),
        ("list strong", Part::Common(Common::ListRow), State::SELECTED.with(State::EMPHASIZED), 82, 19),
    ];
    for (name, part, base, w, h) in rows {
        title(t, style, name, y + h / 2);
        for (i, (_, s)) in states.iter().enumerate() {
            let x = 100 + i as i32 * 92;
            let small = w < 40;
            labelled(t, style, part, [x, y, x + w, y + h], base.with(*s), if small { "" } else { "label" });
        }
        y += h + 5;
    }
    // items of menus, panes and views
    for (name, part) in [("menu item", Part::MenuItem), ("side item", Part::Common(Common::SideItem)), ("day", Part::Common(Common::CalendarDay))] {
        title(t, style, name, y + 12);
        for (i, (label, s)) in [("normal", N), ("hot", State::HOT), ("selected", State::SELECTED), ("focus", State::FOCUSED), ("today", State::DEFAULT), ("disabled", State::DISABLED)].into_iter().enumerate() {
            let x = 100 + i as i32 * 92;
            labelled(t, style, part, [x, y, x + 82, y + 22], s, label);
        }
        y += 27;
    }
    // combo
    title(t, style, "combo", y + 11);
    for (i, (_, s)) in states.iter().enumerate() {
        let x = 100 + i as i32 * 92;
        draw(t, style, Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None }), [x, y, x + 82, y + 23], *s);
        draw(t, style, Part::DropButton, [x + 64, y + 1, x + 81, y + 22], *s);
    }
    y += 30;
    // tabs on their panel
    title(t, style, "tabs", y + 14);
    draw(t, style, Part::Common(Common::TabStrip), [100, y, 420, y + 22], N);
    draw(t, style, Part::Common(Common::TabPanel), [100, y + 22, 420, y + 55], N);
    for (i, (name, s)) in [("selected", State::SELECTED), ("normal", N), ("hot", State::HOT), ("focus", State::FOCUSED), ("disabled", State::DISABLED)].into_iter().enumerate() {
        let x = 102 + i as i32 * 60;
        labelled(t, style, Part::Common(Common::Tab(Place::Only)), [x, y, x + 60, y + 22], s, name);
    }
    for (i, (name, s)) in [("one", N), ("two", State::SELECTED), ("three", State::HOT), ("four", State::DISABLED)].into_iter().enumerate() {
        let x = 450 + i as i32 * 60;
        labelled(t, style, Part::Common(Common::Segment(Place::of(i, 4))), [x, y, x + 60, y + 23], s, name);
    }
    y += 62;
    // bars of progress and sliders
    title(t, style, "progress", y + 8);
    for (i, part) in [Common::Progress { value: 0 }, Common::Progress { value: 600 }, Common::ProgressBusy { clock: 960 }].into_iter().enumerate() {
        let x = 100 + i as i32 * 130;
        draw(t, style, Part::Common(part), [x, y, x + 120, y + 15], N);
    }
    for (i, part) in [Common::ProgressRing { value: 0 }, Common::ProgressRing { value: 650 }, Common::ProgressRingBusy { clock: 720 }].into_iter().enumerate() {
        let x = 500 + i as i32 * 40;
        draw(t, style, Part::Common(part), [x, y - 6, x + 28, y + 22], N);
    }
    draw(t, style, Part::Common(Common::Badge), [640, y, 664, y + 14], N);
    y += 28;
    title(t, style, "slider", y + 10);
    for (i, (_, s)) in states.iter().enumerate() {
        let x = 100 + i as i32 * 92;
        draw(t, style, Part::Common(Common::SliderTrack { value: 500 }), [x, y, x + 82, y + 24], *s);
        draw(t, style, Part::Common(Common::SliderThumb), [x + 36, y + 1, x + 47, y + 23], *s);
    }
    y += 28;
    // scroll bars: vertical ones side by side, then horizontal
    title(t, style, "scroll", y + 45);
    for (i, (_, s)) in [("normal", N), ("hot", State::HOT), ("pushed", State::PUSHED), ("disabled", State::DISABLED)].into_iter().enumerate() {
        let x = 100 + i as i32 * 30;
        let v = |part| Part::Scroll { part, vertical: true };
        draw(t, style, v(ScrollPart::Track), [x, y + 16, x + 17, y + 75], s);
        draw(t, style, v(ScrollPart::Thumb), [x, y + 22, x + 17, y + 54], s);
        draw(t, style, v(ScrollPart::ArrowStart), [x, y, x + 17, y + 16], s);
        draw(t, style, v(ScrollPart::ArrowEnd), [x, y + 75, x + 17, y + 91], s);
        let h = |part| Part::Scroll { part, vertical: false };
        let (x, y) = (230, y + i as i32 * 22);
        draw(t, style, h(ScrollPart::Track), [x + 16, y, x + 125, y + 17], s);
        draw(t, style, h(ScrollPart::Thumb), [x + 30, y, x + 80, y + 17], s);
        draw(t, style, h(ScrollPart::ArrowStart), [x, y, x + 16, y + 17], s);
        draw(t, style, h(ScrollPart::ArrowEnd), [x + 125, y, x + 141, y + 17], s);
    }
    draw(t, style, Part::SizeGrip, [372, y + 70, 388, y + 86], N);
    // group box, cards, tooltip, snackbar
    draw(t, style, Part::GroupBox, [400, y + 6, 500, y + 86], N);
    t.fill([408, y + 2, 440, y + 12], rgb(c[15]));
    text(t, "group", 414, y + 6, rgb(style.label(Part::GroupBox, N, c).color));
    for (i, (name, kind, s)) in
        [("filled", CardKind::Filled, N), ("raised", CardKind::Elevated, N), ("outlined", CardKind::Outlined, State::HOT), ("chosen", CardKind::Outlined, State::SELECTED)].into_iter().enumerate()
    {
        let x = 510 + (i as i32 % 2) * 76;
        let y = y + (i as i32 / 2) * 46;
        labelled(t, style, Part::Common(Common::Card(kind)), [x, y, x + 70, y + 40], s, name);
    }
    labelled(t, style, Part::Common(Common::Tooltip), [670, y, 750, y + 20], N, "tooltip");
    labelled(t, style, Part::Common(Common::Snackbar), [670, y + 26, 750, y + 56], N, "snackbar");
    labelled(t, style, Part::Common(Common::Fab), [670, y + 60, 702, y + 92], N, "fab");
    y += 100;
    // menu, pane and bars
    draw(t, style, Part::MenuBar, [8, y, 248, y + 20], N);
    labelled(t, style, Part::MenuItem, [10, y, 56, y + 19], State::SELECTED, "file");
    labelled(t, style, Part::MenuItem, [58, y, 104, y + 19], N, "edit");
    let m = [8, y + 20, 178, y + 119];
    draw(t, style, Part::MenuPopup, m, N);
    for (i, (name, s)) in [("open", N), ("selected", State::SELECTED), ("disabled", State::DISABLED), ("submenu", State::HOT)].into_iter().enumerate() {
        let y = m[1] + 2 + i as i32 * 22 + if i > 1 { 7 } else { 0 };
        draw(t, style, Part::MenuItem, [m[0] + 2, y, m[2] - 2, y + 22], s);
        let ink = rgb(style.label(Part::MenuItem, s, c).color);
        text(t, name, m[0] + 2 + 31 + 8, y + 11, ink);
        if i == 0 || i == 2 {
            draw(t, style, Part::MenuCheck, [m[0] + 2, y, m[0] + 33, y + 22], s);
        }
        if i == 3 {
            draw(t, style, Part::MenuArrow, [m[2] - 20, y, m[2] - 8, y + 22], s);
        }
    }
    draw(t, style, Part::MenuSeparator, [m[0] + 2, m[1] + 46, m[2] - 2, m[1] + 53], N);
    let p = [260, y, 400, y + 130];
    draw(t, style, Part::Common(Common::SideBar), p, N);
    labelled(t, style, Part::Common(Common::ExpanderHeader), [p[0] + 2, y + 2, p[2] - 4, y + 26], State::OPEN, "favourites");
    draw(t, style, Part::Common(Common::TreeToggle), [p[0] + 6, y + 8, p[0] + 18, y + 20], State::OPEN);
    for (i, (name, s)) in [("documents", State::SELECTED), ("pictures", State::HOT), ("music", N)].into_iter().enumerate() {
        let y = y + 28 + i as i32 * 23;
        labelled(t, style, Part::Common(Common::SideItem), [p[0] + 4, y, p[2] - 5, y + 22], s, name);
    }
    draw(t, style, Part::Common(Common::TreeToggle), [p[0] + 6, y + 102, p[0] + 18, y + 114], N);
    text(t, "closed", p[0] + 24, y + 108, rgb(c[18]));
    let right = [410, y, 750, y + 32];
    draw(t, style, Part::Common(Common::CommandBar), right, N);
    for (i, (name, s)) in [("organize", N), ("open", State::HOT), ("share", State::PUSHED), ("burn", State::SELECTED)].into_iter().enumerate() {
        let x = 414 + i as i32 * 62;
        labelled(t, style, Part::Common(Common::Button(ButtonKind::Text)), [x, y + 4, x + 60, y + 27], s, name);
    }
    for (i, (name, s)) in [("name", N), ("date", State::HOT), ("size", State::PUSHED)].into_iter().enumerate() {
        let x = 410 + i as i32 * 80;
        labelled(t, style, Part::Common(Common::ColumnHeader(Place::Middle)), [x, y + 40, x + 80, y + 62], s, name);
    }
    draw(t, style, Part::Common(Common::StatusBar), [410, y + 70, 750, y + 93], N);
    text(t, "3 items", 416, y + 81, rgb(c[18]));
    draw(t, style, Part::Common(Common::Divider), [410, y + 96, 750, y + 100], N);
    for (i, (name, s)) in [("edge", Bevel::Raised), ("sunken", Bevel::Sunken)].into_iter().enumerate() {
        let x = 410 + i as i32 * 60;
        draw(t, style, Part::Edge(Edge { outer: s, inner: Bevel::None, sides: Sides::ALL, fill: true }), [x, y + 104, x + 52, y + 126], N);
        text(t, name, x + 10, y + 115, rgb(c[18]));
    }
    draw(t, style, Part::FocusRect, [540, y + 104, 600, y + 126], N);
    draw(t, style, Part::Common(Common::Dialog { foot: 0 }), [610, y + 104, 750, y + 130], N);
    text(t, "dialog", 660, y + 117, rgb(c[18]));
    y += 140;
    // navigation row on the frame
    draw(t, style, Part::Common(Common::WindowBack { caption: 0, border: 0 }), [0, y, 760, y + 44], State::ACTIVE);
    fill_round(t, [0, y, 760, y + 44], Corners::NONE, Brush::Solid(SEVEN_LIKE_PALETTE[5].1), Smoothing::Hard);
    for (i, s) in [N, State::HOT, State::PUSHED, State::FOCUSED, State::DISABLED].into_iter().enumerate() {
        let x = 8 + i as i32 * 32;
        labelled(t, style, Part::Common(Common::NavButton), [x, y + 9, x + 26, y + 35], s, "-");
    }
    draw(t, style, Part::Common(Common::Breadcrumb), [180, y + 10, 520, y + 34], N);
    for (i, (name, s)) in [("computer", N), ("disk", State::HOT), ("folder", State::PUSHED)].into_iter().enumerate() {
        let x = 184 + i as i32 * 70;
        labelled(t, style, Part::Common(Common::BreadcrumbSegment), [x, y + 12, x + 64, y + 32], s, name);
    }
    labelled(t, style, Part::Common(Common::Field { kind: FieldKind::Search, notch: None }), [530, y + 10, 750, y + 34], N, "search");
}

#[test]
fn sheet_of_controls() {
    for (name, glass) in [("seven-like-controls", Glass::Opaque), ("seven-like-controls-plain", Glass::Plain)] {
        let style = SevenLike::new(glass);
        let image = shot(760, 1070, 0xFF00FF, |t| {
            t.fill([0, 0, 760, 1070], rgb(style.default_colors()[15]));
            controls(t, &style);
        });
        check(DIR, name, &image);
    }
}

/// Coloured stripes behind the windows, so that the glass can be seen.
fn backdrop(t: &mut dyn Target, r: Rect) {
    t.fill(r, 0x2A6FB0);
    let colors = [0x5B3F8C, 0xF2B134, 0xE4572E, 0x2BB3A3, 0x20242C, 0xF4F4F4];
    let mut x = r[0];
    let mut i = 0;
    while x < r[2] {
        t.fill([x, r[1], (x + 34).min(r[2]), r[3]], colors[i % colors.len()]);
        x += 67;
        i += 1;
    }
}

/// A window as the frame component would compose it.
fn window(t: &mut dyn Target, style: &SevenLike, r: Rect, s: State) {
    let shape = style.caption();
    let border = shape.border;
    draw(t, style, Part::Common(Common::WindowBack { caption: shape.height, border }), r, s);
    draw(t, style, Part::Caption, [r[0] + border, r[1] + border, r[2] - border, r[1] + border + shape.height], s);
    let ink = rgb(style.label(Part::Caption, s, style.default_colors()).color);
    // the window icon belongs to the application
    t.fill([r[0] + 10, r[1] + border + 8, r[0] + 24, r[1] + border + 22], 0x44AD4F);
    text(t, "window title", r[0] + 30, r[1] + border + shape.height / 2, ink);
    let width = 2 * shape.width + shape.close_width;
    let x = r[2] - border - shape.margin - width;
    let y = r[1] + border + (shape.height - shape.button_height) / 2;
    let bottom = y + shape.button_height;
    draw(t, style, Part::Common(Common::CaptionGroup), [x, y, x + width, bottom], s);
    let mut at = x;
    for (i, b) in shape.order.iter().enumerate() {
        let w = if *b == CaptionButton::Close { shape.close_width } else { shape.width };
        draw(t, style, Part::Common(Common::CaptionButton(*b, Place::of(i, shape.order.len()))), [at, y, at + w, bottom], s);
        at += w;
    }
    let client = [r[0] + border, r[1] + border + shape.height, r[2] - border, r[3] - border];
    t.fill(client, rgb(style.default_colors()[15]));
}

#[test]
fn sheet_of_windows() {
    let image = shot(760, 840, 0xFF00FF, |t| {
        backdrop(t, [0, 0, 760, 840]);
        for (row, glass) in GLASSES.into_iter().enumerate() {
            let style = SevenLike::new(glass);
            let y = 12 + row as i32 * 150;
            window(t, &style, [12, y, 374, y + 136], State::ACTIVE);
            window(t, &style, [386, y, 748, y + 136], N);
            for (x, s, name) in [(30, State::ACTIVE, ["translucent active", "opaque active", "plain active"]), (404, N, ["translucent inactive", "opaque inactive", "plain inactive"])] {
                text(t, name[row], x, y + 60, rgb(style.default_colors()[18]));
                draw(t, &style, Part::Common(Common::Button(ButtonKind::Outlined)), [x, y + 80, x + 75, y + 103], s);
                draw(t, &style, Part::Common(Common::Button(ButtonKind::Filled)), [x + 82, y + 80, x + 157, y + 103], s);
            }
        }
        // caption buttons in every state
        t.fill([0, 470, 760, 840], 0xD3D6DB);
        let states = [("normal", N), ("hot", State::HOT), ("pushed", State::PUSHED), ("disabled", State::DISABLED), ("focus", State::FOCUSED)];
        for (row, (glass, active)) in [(Glass::Opaque, State::ACTIVE), (Glass::Opaque, N), (Glass::Plain, State::ACTIVE), (Glass::Plain, N)].into_iter().enumerate() {
            let style = SevenLike::new(glass);
            let y = 490 + row as i32 * 34;
            for (i, (name, s)) in states.iter().enumerate() {
                let x = 16 + i as i32 * 148;
                if row == 0 {
                    text(t, name, x, 478, 0x1A2330);
                }
                let s = s.with(active);
                draw(t, &style, Part::Common(Common::WindowBack { caption: 30, border: 0 }), [x - 6, y - 5, x + 134, y + 25], active);
                let buttons = [(CaptionButton::Help, 28), (CaptionButton::Minimize, 28), (CaptionButton::Restore, 28), (CaptionButton::Close, 40)];
                let mut at = x;
                for (j, (b, w)) in buttons.into_iter().enumerate() {
                    draw(t, &style, Part::Common(Common::CaptionButton(b, Place::of(j, 4))), [at, y, at + w, y + 20], s);
                    at += w;
                }
            }
        }
        // the borders a personality asks for, and a lone button
        let style = SevenLike::new(Glass::Opaque);
        for (i, (kind, width)) in [(BorderKind::Sizing, 6), (BorderKind::Fixed, 4), (BorderKind::Dialog, 4), (BorderKind::Thin, 1)].into_iter().enumerate() {
            let x = 16 + i as i32 * 148;
            t.fill([x, 640, x + 130, 720], 0xFFFFFF);
            draw(t, &style, Part::WindowBorder { kind, width }, [x, 640, x + 130, 720], State::ACTIVE);
        }
        draw(t, &style, Part::CaptionButton(CaptionButton::Close), [620, 660, 660, 680], State::ACTIVE);
        draw(t, &style, Part::CaptionButton(CaptionButton::Maximize), [620, 690, 648, 710], State::ACTIVE);
        // the scrim dims what is behind a modal layer
        backdrop(t, [16, 740, 260, 820]);
        draw(t, &style, Part::Common(Common::Scrim), [138, 740, 260, 820], N);
    });
    check(DIR, "seven-like-windows", &image);
}

/// The option a drop-down list is on looks as a chosen row (§5), and not as
/// the item of a menu.
#[test]
fn an_option_is_selected_as_a_row() {
    let style = SevenLike::new(Glass::Opaque);
    let look = |part, s| {
        let image = shot(60, 20, 0xFF00FF, |t| draw(t, &style, part, [0, 0, 60, 20], s));
        (image, style.label(part, s, style.default_colors()).color)
    };
    let option = look(Part::MenuItem, State::HOT.with(State::EMPHASIZED));
    assert!(option == look(Part::Common(Common::ListRow), State::SELECTED));
    assert!(option != look(Part::MenuItem, State::HOT.with(State::SELECTED)));
}

/// The buttons of a number field are flat and set apart by lines, as the drop
/// button, and their arrows have its colour.
#[test]
fn spin_buttons_look_as_the_drop_button() {
    let style = SevenLike::new(Glass::Opaque);
    let r = [0, 0, 17, 10];
    let ink = |part| style.label(part, N, style.default_colors()).color;
    for s in [N, State::HOT, State::PUSHED, State::DISABLED] {
        let paint = |part| shot(17, 10, 0xFF00FF, |t| draw(t, &style, part, r, s));
        let drop = paint(Part::DropButton);
        for up in [true, false] {
            let part = Part::Common(Common::SpinButton { up });
            let spin = paint(part);
            // the line on the left, the face, and the line between the two
            assert_eq!((spin.at(0, 5), spin.at(2, 1)), (drop.at(0, 5), drop.at(2, 1)), "{s:?} {up}");
            assert_eq!(spin.at(9, 9), if up { spin.at(0, 5) } else { spin.at(2, 1) }, "{s:?} {up}");
            assert_eq!(ink(part), ink(Part::DropButton));
        }
    }
}

/// The last column header has nothing to be divided from, its title has the
/// weight of the theme, and without a surface of the reverse colour the action
/// of a snackbar has the colour of its message.
#[test]
fn headers_and_the_action_of_a_snackbar() {
    for mut theme in GLASSES.map(SevenLike::new) {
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
    let theme = SevenLike::new(Glass::Opaque);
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
    check(dir, "seven-like-tools", &uui_testkit::tools::sheet(&SevenLike::new(Glass::Opaque)));
    check(dir, "seven-like-tools-plain", &uui_testkit::tools::sheet(&SevenLike::new(Glass::Plain)));
}

/// The chosen tab and what it opens are one surface.
#[test]
fn the_tab_and_the_ribbon_are_one() {
    for glass in GLASSES {
        uui_testkit::tools::assert_seam(&SevenLike::new(glass));
    }
}
