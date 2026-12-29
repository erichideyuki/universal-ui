// SPDX-License-Identifier: MPL-2.0

//! Every part a theme can be asked for, and the checks common to all themes.

use uui_theme::*;

use crate::marks::{SCALES, extent};
use crate::{Shot, shot};

/// What is behind the painted parts.
pub const BACK: Rgb = 0x00FF_00FF;

/// Every caption button.
pub const BUTTONS: [CaptionButton; 6] = [
    CaptionButton::SystemMenu,
    CaptionButton::Minimize,
    CaptionButton::Maximize,
    CaptionButton::Restore,
    CaptionButton::Close,
    CaptionButton::Help,
];

const PLACES: [Place; 4] = [Place::Only, Place::First, Place::Middle, Place::Last];

/// Every part of the common components, with some values of each. Without [`Common::Mark`],
/// which is only asked of a theme with [`Style::slides`].
pub fn every_common() -> Vec<Common> {
    use Common as C;
    let mut v = vec![
        C::Fab, C::ToolGroup, C::Switch { position: 0 }, C::Switch { position: 1000 }, C::SliderTrack { value: 400 }, C::SliderThumb,
        C::Progress { value: 600 }, C::ProgressBusy { clock: 800 }, C::ProgressRing { value: 700 }, C::ProgressRingBusy { clock: 240 },
        C::ProgressWave { value: 600, swing: 1000, clock: 800 }, C::ProgressRingWave { value: 700, swing: 1000, clock: 240 },
        C::Loading { contained: true, value: 400 }, C::LoadingBusy { contained: false, clock: 240 }, C::LoadingBusy { contained: true, clock: 800 },
        C::WindowBack { caption: 20, border: 4 }, C::CaptionGroup, C::TabStrip, C::TabPanel, C::ListFrame, C::SegmentTrack, C::Chip, C::Badge,
        C::ListRow, C::Divider, C::ToolBar, C::StatusBar, C::SideBar, C::SideItem, C::RailItem, C::NavigationBar,
        C::NavigationItem, C::Tooltip, C::Dialog { foot: 0 }, C::Dialog { foot: 12 }, C::Snackbar, C::Scrim, C::ExpanderHeader, C::ExpanderBody, C::TreeToggle, C::CalendarDay,
        C::TaskPane, C::TaskPaneHeader, C::TaskPaneBody, C::NavButton, C::Breadcrumb, C::BreadcrumbSegment, C::CommandBar,
        C::Ribbon { over: false }, C::Ribbon { over: true }, C::ToolBox, C::ToolSeparator, C::ToolHandle, C::MovableBar { whole: false }, C::MovableBar { whole: true }, C::LooseBar { title: 12 }, C::LooseClose, C::Gallery { open: false }, C::Gallery { open: true }, C::GalleryTile,
        C::MenuTitle, C::PopupList, C::SpinButton { up: true }, C::SpinButton { up: false },
    ];
    v.extend([ButtonKind::Standard, ButtonKind::Filled, ButtonKind::Tonal, ButtonKind::Outlined, ButtonKind::Text, ButtonKind::Elevated].map(C::Button));
    v.extend([IconButtonKind::Standard, IconButtonKind::Filled, IconButtonKind::Tonal, IconButtonKind::Outlined].map(C::IconButton));
    v.extend([(true, false, true), (false, true, false), (false, false, true)].map(|(elevated, person, toggle)| C::FormedChip(ChipForm { elevated, person, toggle })));
    v.extend([C::Avatar, C::RowDivider, C::GridRow]);
    v.extend(PLACES.map(C::GridHeader));
    v.extend([(Place::First, false), (Place::Middle, true), (Place::Only, true)].map(|(place, segmented)| C::FormedRow(RowForm { place, segmented })));
    v.extend([C::FabMenuClose(FabKind::Primary), C::FabMenuItem(FabKind::TertiaryContainer)]);
    for (kind, size, square, joint) in [(ButtonKind::Tonal, None, false, Joint::Group), (ButtonKind::Outlined, Some(ButtonSize::Large), true, Joint::Group), (ButtonKind::Filled, Some(ButtonSize::Medium), false, Joint::Split), (ButtonKind::Elevated, None, true, Joint::Split)] {
        v.extend([Place::First, Place::Middle, Place::Last].map(|place| C::JoinedButton { kind, form: ButtonForm { size, square, toggle: false }, place, joint }));
    }
    v.extend([(FabKind::Primary, FabSize::Regular), (FabKind::SecondaryContainer, FabSize::Medium), (FabKind::Tertiary, FabSize::Large)].map(|(kind, size)| C::FormedFab(kind, size)));
    for (size, square, toggle) in [(None, true, false), (Some(ButtonSize::XSmall), false, true), (Some(ButtonSize::Medium), false, false), (Some(ButtonSize::XLarge), true, true)] {
        let form = ButtonForm { size, square, toggle };
        v.extend([ButtonKind::Filled, ButtonKind::Outlined, ButtonKind::Elevated].map(|kind| C::FormedButton(kind, form)));
        v.extend([IconButtonKind::Standard, IconButtonKind::Filled, IconButtonKind::Outlined].map(|kind| C::FormedIconButton(kind, form)));
    }
    v.extend([CardKind::Filled, CardKind::Elevated, CardKind::Outlined, CardKind::Pane].map(C::Card));
    for kind in [FieldKind::Filled, FieldKind::Outlined, FieldKind::Search] {
        v.extend([None, Some((10, 20))].map(|notch| C::Field { kind, notch }));
        v.extend([None, Some((10, 20))].map(|notch| C::Select { kind, notch }));
        v.extend([None, Some((10, 20))].map(|notch| C::Combo { kind, notch }));
    }
    v.extend([MenuPart::Popup, MenuPart::Item, MenuPart::Separator, MenuPart::Check, MenuPart::Arrow].map(C::BaselineMenu));
    v.extend(DockSide::ALL.map(|side| C::ToolDock { side }));
    v.extend(PLACES.map(|place| C::Tool { place, column: false }));
    v.extend([Place::First, Place::Last].map(|place| C::Tool { place, column: true }));
    v.extend(PLACES.map(C::Tab));
    v.extend(PLACES.map(C::Segment));
    v.extend(PLACES.map(C::ColumnHeader));
    for button in BUTTONS {
        v.extend(PLACES.map(|place| C::CaptionButton(button, place)));
    }
    v
}

/// Every part, with the common ones.
pub fn every_part() -> Vec<Part> {
    use Part as P;
    let mut v = vec![
        P::DialogFace, P::PushButton, P::CheckBox, P::RadioButton, P::GroupBox, P::FieldFrame, P::DropButton, P::SizeGrip, P::FocusRect,
        P::Caption, P::MenuBar, P::MenuItem, P::MenuPopup, P::MenuSeparator, P::MenuCheck, P::MenuArrow,
    ];
    for (outer, inner) in [(Bevel::Raised, Bevel::Sunken), (Bevel::Sunken, Bevel::Raised)] {
        v.push(P::Edge(Edge { outer, inner, sides: Sides::ALL, fill: true }));
    }
    v.extend([BorderKind::Sizing, BorderKind::Fixed, BorderKind::Dialog, BorderKind::Thin].map(|kind| P::WindowBorder { kind, width: 4 }));
    for vertical in [false, true] {
        v.extend([ScrollPart::ArrowStart, ScrollPart::ArrowEnd, ScrollPart::Track, ScrollPart::Thumb].map(|part| P::Scroll { part, vertical }));
    }
    v.extend(BUTTONS.map(P::CaptionButton));
    v.extend(every_common().into_iter().map(P::Common));
    v
}

/// Paints whole and in clipped tiles and asserts that both are the same.
pub fn assert_tiles_equal(size: (i32, i32), tile: (i32, i32), what: &str, paint: impl Fn(&mut dyn Target)) -> Shot {
    let whole = shot(size.0, size.1, BACK, |t| paint(t));
    let tiles = shot(size.0, size.1, BACK, |t| {
        for y in (0..size.1).step_by(tile.1 as usize) {
            for x in (0..size.0).step_by(tile.0 as usize) {
                t.set_clip([x, y, x + tile.0, y + tile.1]);
                paint(t);
            }
        }
    });
    let differs = whole.pixels.iter().zip(&tiles.pixels).position(|(a, b)| a != b);
    assert_eq!(differs.map(|i| (i as i32 % size.0, i as i32 / size.0)), None, "{what}: tiles differ from the whole");
    whole
}

/// No part is painted farther from its rectangle than [`Style::reach`] says, in
/// any state and at any scale: the engine repaints no more than that.
pub fn assert_reach(style: &mut dyn Style) {
    let states = [
        State::ACTIVE, State::HOT, State::PUSHED, State::FOCUSED, State::SELECTED, State::CHECKED, State::DEFAULT, State::OPEN, State::ERROR, State::DISABLED,
        State::CHECKED.with(State::HOT).with(State::FOCUSED), State::NEAR, State::AFTER_SELECTED, State::NESTED,
    ];
    // those up to 2: each measure is rounded in another way
    for scale in SCALES.into_iter().take(5) {
        style.set_scale(scale);
        let mut parts = every_part();
        parts.extend(Mark::ALL.into_iter().filter(|m| style.slides(*m)).map(|m| Part::Common(Common::Mark(m))));
        for part in parts.into_iter().filter(|p| !matches!(p, Part::Common(c) if !style.draws(*c))) {
            let reach = scale.px(style.reach(part));
            assert!(reach <= scale.px(style.spill()), "{} {part:?}", style.name());
            // room to see what is painted past it
            let d = scale.px(style.spill()) + 4;
            let (w, h) = (d + scale.px(48), d + scale.px(32));
            for state in states {
                let image = shot(w + d, h + d, BACK, |t| {
                    style.draw(t, part, [d, d, w, h], state, style.default_colors());
                });
                let Some(e) = extent(&image, |c| c != BACK) else { continue };
                let out = (d - e[0]).max(d - e[1]).max(e[2] - w).max(e[3] - h);
                assert!(out <= reach, "{} {part:?} {state:?} at {scale:?}: {out} pixels out, and it says {reach}", style.name());
            }
        }
    }
}

/// The generic bevel: the bottom and right own the corners, and only the sides
/// asked move the next layer and the face in (`DrawEdge`, measured).
pub fn assert_edges(theme: &dyn Theme) {
    let paint = |sides, fill| {
        shot(12, 12, BACK, |t| {
            let edge = Edge { outer: Bevel::Raised, inner: Bevel::Raised, sides, fill };
            theme.draw(t, Part::Edge(edge), [2, 2, 10, 10], State::NONE, theme.default_colors());
        })
    };
    let line = paint(Sides::BOTTOM, false);
    for y in 0..12 {
        for x in 0..12 {
            assert_eq!(line.at(x, y) != BACK, (2..10).contains(&x) && (8..10).contains(&y), "bottom side alone at {x},{y}");
        }
    }
    let foot = paint(Sides::BOTTOM, true);
    assert_eq!((foot.at(2, 8), foot.at(2, 9)), (line.at(2, 8), line.at(2, 9)), "the face stops at the lines");
    assert_eq!((foot.at(2, 2), foot.at(9, 7)), (foot.at(5, 5), foot.at(5, 5)), "the face reaches the sides not drawn");
    let all = paint(Sides::ALL, false);
    assert_eq!((all.at(2, 9), all.at(9, 2)), (all.at(5, 9), all.at(5, 9)), "outer corners");
    assert_eq!((all.at(3, 8), all.at(8, 3)), (all.at(5, 8), all.at(5, 8)), "inner corners");
}

/// The four layers `DrawEdge` paints, for a theme that uses the system colours.
pub fn assert_edge_colours(theme: &dyn Theme) {
    // SHADOW, HIGHLIGHT, 3DDKSHADOW, 3DLIGHT
    let (shadow, highlight, dark, light) = (0x10_10_10, 0x20_20_20, 0x30_30_30, 0x40_40_40);
    let mut colors = theme.default_colors().to_vec();
    (colors[16], colors[20], colors[21], colors[22]) = (shadow, highlight, dark, light);
    for (bevel, want) in [(Bevel::Raised, [light, highlight, shadow, dark]), (Bevel::Sunken, [shadow, dark, light, highlight])] {
        let s = shot(10, 10, BACK, |t| {
            let edge = Edge { outer: bevel, inner: bevel, sides: Sides::ALL, fill: false };
            theme.draw(t, Part::Edge(edge), [0, 0, 10, 10], State::NONE, &colors);
        });
        assert_eq!([0, 1, 8, 9].map(|x| s.at(x, 5)), want, "{bevel:?}");
    }
}

/// The last column header is the others without the divider at its end; `line`
/// is false for a theme that draws no divider.
pub fn assert_last_header(theme: &dyn Theme, line: bool) {
    let r = [2, 2, 42, 26];
    let paint = |place, state| {
        shot(46, 30, BACK, |t| {
            theme.draw(t, Part::Common(Common::ColumnHeader(place)), r, state, theme.default_colors());
        })
    };
    for state in [State::NONE, State::HOT] {
        let (inner, last) = (paint(Place::Middle, state), paint(Place::Last, state));
        assert!(inner.pixels == paint(Place::First, state).pixels && last.pixels == paint(Place::Only, state).pixels);
        let differ: Vec<i32> = (0..46).filter(|x| (0..30).any(|y| inner.at(*x, y) != last.at(*x, y))).collect();
        assert_eq!(differ, if line { vec![r[2] - 1] } else { vec![] }, "{state:?}");
        if line {
            // the middle of the last column of pixels is the face beside it
            assert_eq!(last.at(r[2] - 1, 14), last.at(r[2] - 2, 14), "{state:?}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Common` and `Part` are `non_exhaustive`, so no `match` here could notice a
    /// new variant; their source does.
    #[test]
    fn a_spin_button_is_a_tool_button_until_a_theme_draws_it() {
        let spin = Part::Common(Common::SpinButton { up: true });
        let tool = Part::Common(Common::IconButton(IconButtonKind::Standard));
        assert_eq!(nearest(spin, State::PUSHED), Some((tool, State::PUSHED)));
    }

    #[test]
    fn the_lists_have_every_variant() {
        let variants = |source: &str, name: &str| -> Vec<String> {
            let body = source.split(&format!("pub enum {name} {{")).nth(1).unwrap().split("\n}").next().unwrap();
            let names = body.lines().filter_map(|l| l.strip_prefix("    ")).filter(|l| l.starts_with(char::is_uppercase));
            names.map(|l| l.chars().take_while(char::is_ascii_alphanumeric).collect()).collect()
        };
        let head = |debug: String| debug.chars().take_while(char::is_ascii_alphanumeric).collect::<String>();
        let commons: Vec<String> = every_common().iter().map(|c| head(format!("{c:?}"))).collect();
        let parts: Vec<String> = every_part().iter().map(|p| head(format!("{p:?}"))).collect();
        let style = variants(include_str!("../../uui-theme/src/style.rs"), "Common");
        let lib = variants(include_str!("../../uui-theme/src/lib.rs"), "Part");
        assert!(style.len() > 40 && lib.len() > 20, "{} {}", style.len(), lib.len());
        assert_eq!(style.iter().find(|v| !commons.contains(v) && *v != "Mark"), None);
        assert_eq!(lib.iter().find(|v| !parts.contains(v)), None);
    }
}
