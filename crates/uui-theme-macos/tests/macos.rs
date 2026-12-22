// SPDX-License-Identifier: MPL-2.0

//! Contract of the value tables against `docs/temas.md`, coverage of every
//! part, partial painting and the reference sheets.

use uui_render_soft::Pixels;
use uui_scene::{Rect, Rgb, Target};
use uui_testkit::{BlockText, check, shot};
use uui_theme::{
    Bevel, BorderKind, ButtonKind, CaptionAlign, CaptionButton, CardKind, ColorRole, Common, Drawn, Edge, FieldKind,
    IconButtonKind, Part, Place, ScrollPart, Side, Sides, Size, State, Style, TextRole, Theme, rgb,
};
use uui_theme_macos::{ACCENT_DARK, Macos, measures};

use uui_core::{Align, Env};

use uui_testkit::every::{assert_tiles_equal, every_part};

const HOT: State = State::HOT;
const PUSHED: State = State::PUSHED;
const FOCUSED: State = State::FOCUSED;
const DISABLED: State = State::DISABLED;
const CHECKED: State = State::CHECKED;
const SELECTED: State = State::SELECTED;
const ACTIVE: State = State::ACTIVE;
const OPEN: State = State::OPEN;
const NONE: State = State::NONE;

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
    assert!(c.centre_title && c.unified && c.group_hover && !c.icon && !c.system_box);
    assert!(light().own_side_bar());
}

#[test]
fn measures_follow_the_document() {
    let s = light();
    assert_eq!(s.size(Size::Button), 24);
    assert_eq!(s.size(Size::Field), 24);
    assert_eq!(s.size(Size::SideItem), 32);
    assert_eq!(s.size(Size::ToolBar), 52);
    assert_eq!(measures::CONTROL_RADIUS, 6);
    assert_eq!(measures::CAPSULE_FROM, 28);
    assert_eq!(measures::ITEM_RADIUS, 8);
    assert_eq!(s.text(TextRole::Body).size, 13);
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
    assert_eq!((measures::LIGHT.window, measures::DARK.window), (0xECECEC, 0x2B2B2D));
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
    assert_eq!(face.at(4, 4), 0xECECEC);
}

#[test]
fn every_part_is_done_in_every_state() {
    let states = [NONE, HOT, PUSHED, FOCUSED, DISABLED, CHECKED, SELECTED, OPEN, ACTIVE, State::DEFAULT, State::MIXED, State::ERROR];
    for s in [light(), dark()] {
        for part in every_part() {
            // drawn as a raised card
            if part == Part::Common(Common::PopupList) {
                assert!(!s.draws(Common::PopupList));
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
fn only_elevated_surfaces_paint_outside() {
    let s = light();
    let elevated = |p: Part| {
        matches!(p, Part::MenuPopup | Part::Common(Common::Tooltip | Common::Dialog | Common::Snackbar | Common::Card(CardKind::Elevated)))
    };
    for part in every_part() {
        for state in [NONE, HOT, PUSHED, FOCUSED, SELECTED, CHECKED] {
            let out = shot(160, 120, 0x00FF_00FF, |t| {
                s.draw(t, part, [50, 45, 110, 75], state, s.default_colors());
            });
            if elevated(part) {
                continue;
            }
            for y in 0..120 {
                for x in 0..160 {
                    if !(50..110).contains(&x) || !(45..75).contains(&y) {
                        assert_eq!(out.at(x, y), 0x00FF_00FF, "{part:?} {state:?} painted ({x}, {y})");
                    }
                }
            }
        }
    }
}

#[test]
fn the_client_area_of_a_window_is_left_alone() {
    let s = dark();
    let out = shot(200, 120, 0x00FF_00FF, |t| {
        s.draw(t, Part::Common(Common::WindowBack { caption: 32, border: 1 }), [0, 0, 200, 120], ACTIVE, s.default_colors());
    });
    for y in 33..119 {
        for x in 1..199 {
            assert_eq!(out.at(x, y), 0x00FF_00FF, "({x}, {y})");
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
        for kind in [CardKind::Filled, CardKind::Elevated, CardKind::Outlined] {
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
        Part::Common(Common::Button(ButtonKind::Text)),
        Part::Common(Common::Segment(Place::Middle)),
        Part::Common(Common::Tab),
        Part::Common(Common::Chip),
        Part::Common(Common::ListRow),
        Part::Common(Common::SideItem),
        Part::Common(Common::CalendarDay),
        Part::Common(Common::Fab),
        Part::Common(Common::Badge),
    ];
    for s in [light(), dark()] {
        for part in parts {
            for state in [NONE, HOT, PUSHED, SELECTED, CHECKED, State::DEFAULT] {
                let back = s.color(ColorRole::Window);
                let out = shot(60, 24, back, |t| {
                    s.draw(t, part, [0, 0, 60, 24], state, s.default_colors());
                });
                let label = rgb(s.label(part, state, s.default_colors()).color);
                let under = out.at(30, 12);
                // link-coloured text is thinner in contrast than black or white
                let link = part == Part::Common(Common::Button(ButtonKind::Text)) || (part == Part::Common(Common::CalendarDay) && state == State::DEFAULT);
                let least = if link { 50 } else { 90 };
                assert!((luma(label) - luma(under)).abs() >= least, "{part:?} {state:?} dark {}: {label:06X} on {under:06X}", s.dark());
            }
        }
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

fn controls(s: &mut Sheet<'_>, theme: &Macos) {
    let c = theme.color(ColorRole::Window);
    s.t.fill([0, 0, 760, 1000], c);
    let mut y = 6;
    // buttons: rest, hot, pushed, focused, disabled; then the default button
    for kind in [ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Text] {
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
    s.common(Common::ProgressBusy { phase: 90 }, [338, y + 8, 438, y + 14], NONE);
    for (i, v) in [0, 300, 750, 1000].into_iter().enumerate() {
        let x = 450 + i as i32 * 36;
        s.common(Common::ProgressRing { value: v }, [x, y, x + 24, y + 24], NONE);
    }
    s.common(Common::ProgressRingBusy { phase: 40 }, [600, y, 624, y + 24], NONE);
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
        for i in 0..3 {
            let st = NONE.when(i == sel, SELECTED).when(row == 1 && i == 2, HOT);
            let r = [x0 + i * 80, y, x0 + i * 80 + 80, y + 24];
            s.labelled(Part::Common(Common::Segment(Place::of(i as usize, 3))), r, st, "Seg");
        }
    }
    s.common(Common::TabStrip, [510, y, 750, y + 24], NONE);
    for i in 0..3 {
        let r = [516 + i * 76, y, 590 + i * 76, y + 24];
        s.labelled(Part::Common(Common::Tab), r, [SELECTED, HOT, DISABLED][i as usize], "Tab");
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
    s.common(Common::ColumnHeader, [8, y, 138, y + 24], NONE);
    s.text(Part::Common(Common::ColumnHeader), [14, y, 138, y + 24], NONE, "Name", Align::Start);
    s.common(Common::ColumnHeader, [138, y, 258, y + 24], HOT);
    s.text(Part::Common(Common::ColumnHeader), [144, y, 258, y + 24], HOT, "Size", Align::Start);
    for (i, st) in [NONE, HOT, SELECTED, SELECTED.with(FOCUSED), FOCUSED, DISABLED, SELECTED.with(DISABLED)].into_iter().enumerate().take(4) {
        let r = [8, y + 28 + i as i32 * 26, 258, y + 54 + i as i32 * 26];
        s.common(Common::ListRow, r, st);
        s.text(Part::Common(Common::ListRow), [r[0] + 8, r[1], r[2], r[3]], st, "List row", Align::Start);
    }
    s.common(Common::SideBar, [268, y, 448, y + 132], NONE);
    for (i, st) in [NONE, HOT, SELECTED, FOCUSED].into_iter().enumerate() {
        let r = [268, y + 2 + i as i32 * 32, 448, y + 34 + i as i32 * 32];
        s.common(Common::SideItem, r, st);
        s.t.fill([290, r[1] + 9, 304, r[1] + 23], theme.color(ColorRole::Accent));
        s.text(Part::Common(Common::SideItem), [312, r[1], r[2], r[3]], st, "Side item", Align::Start);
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
    s.common(Common::Dialog, [140, y + 8, 360, y + 88], NONE);
    s.text(Part::Common(Common::Dialog), [160, y + 16, 340, y + 40], NONE, "Dialog", Align::Start);
    s.labelled(Part::Common(Common::Button(ButtonKind::Tonal)), [168, y + 52, 244, y + 76], NONE, "Cancel");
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
