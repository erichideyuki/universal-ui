// SPDX-License-Identifier: MPL-2.0

//! A plain theme for the tests of components: boxes and lines, every state
//! visible. It evokes no system.

use uui_core::shape::{Brush, Corners, Smoothing, blend, fill_round, inset, stroke_round};
use uui_core::*;

/// The theme. `Size`s are all different from each other where a component
/// could mix them up.
#[derive(Clone, Copy, Debug, Default)]
pub struct Plain;

const TEXT: Rgb = 0x202020;
const LINE: Rgb = 0x909090;
const ACCENT: Rgb = 0x3060C0;

impl Theme for Plain {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, _: &[ColorRef]) -> Drawn {
        let on = s.has(State::SELECTED) || s.has(State::CHECKED) || s.has(State::DEFAULT);
        let face = match () {
            () if s.has(State::DISABLED) => 0xE8E8E8,
            () if s.has(State::PUSHED) => 0xB0B0B0,
            () if on => ACCENT,
            () if s.has(State::HOT) => 0xD0E0FF,
            () => 0xFFFFFF,
        };
        let boxed = |t: &mut dyn Target, face| {
            fill_round(t, r, Corners::all(3), Brush::Solid(face), Smoothing::Smooth);
            stroke_round(t, r, Corners::all(3), 1, LINE, Smoothing::Smooth);
        };
        let filled = |v: u16| [r[0], r[1], r[0] + (r[2] - r[0]) * i32::from(v) / 1000, r[3]];
        match part {
            Part::Common(Common::Scrim) => blend(t, r, 0, 80),
            Part::Common(Common::Switch { position }) => {
                boxed(t, if position >= 500 { ACCENT } else { 0xFFFFFF });
                let side = r[3] - r[1];
                let x = r[0] + (r[2] - r[0] - side) * i32::from(position) / 1000;
                t.fill(inset([x, r[1], x + side, r[3]], 3), TEXT);
            }
            Part::Common(Common::SliderTrack { value } | Common::Progress { value } | Common::ProgressRing { value }) => {
                boxed(t, 0xE0E0E0);
                t.fill(inset(filled(value), 1), ACCENT);
            }
            Part::Common(Common::ListRow | Common::SideItem | Common::RailItem | Common::Tab | Common::BreadcrumbSegment | Common::IconButton(_)) | Part::MenuItem => {
                if face != 0xFFFFFF {
                    t.fill(r, face);
                }
            }
            Part::Common(Common::Divider) | Part::MenuSeparator => t.fill([r[0], (r[1] + r[3]) / 2, r[2], (r[1] + r[3]) / 2 + 1], LINE),
            _ => boxed(t, face),
        }
        if s.has(State::FOCUSED) {
            stroke_round(t, r, Corners::all(3), 2, 0xE08020, Smoothing::Smooth);
        }
        Drawn::Done
    }

    fn content(&self, _: Part, r: Rect, s: State) -> Rect {
        let d = i32::from(s.has(State::PUSHED));
        [r[0], r[1] + d, r[2], r[3] + d]
    }

    fn label(&self, _: Part, s: State, _: &[ColorRef]) -> Label {
        let on = s.has(State::SELECTED) || s.has(State::CHECKED) || s.has(State::DEFAULT);
        Label { color: if s.has(State::DISABLED) { 0xA0A0A0 } else if on { 0xFFFFFF } else { TEXT }, emboss: None }
    }

    fn preferred(&self, _: Part) -> Option<(i32, i32)> {
        None
    }

    fn metric(&self, _: Metric) -> Option<i32> {
        None
    }

    fn default_colors(&self) -> &[ColorRef] {
        &[]
    }
}

impl Style for Plain {
    fn draws(&self, part: Common) -> bool {
        !matches!(part, Common::MenuTitle | Common::PopupList)
    }

    fn name(&self) -> &'static str {
        "Plain"
    }

    fn text(&self, role: TextRole) -> TextStyle {
        let (size, weight) = match role {
            TextRole::Body | TextRole::Menu => (12, 400),
            TextRole::Strong | TextRole::Button | TextRole::Caption => (12, 600),
            TextRole::Small => (10, 400),
            TextRole::Title => (16, 600),
            TextRole::Headline => (22, 400),
        };
        TextStyle { faces: &["sans-serif"], size, weight, line: size + 6, smooth: true }
    }

    fn size(&self, size: Size) -> i32 {
        match size {
            Size::Button => 26,
            Size::ButtonPad => 12,
            Size::ButtonMin => 60,
            Size::IconButton => 28,
            Size::Icon => 16,
            Size::Fab => 48,
            Size::Field => 25,
            Size::FieldPad => 6,
            Size::Check => 14,
            Size::SwitchWidth => 36,
            Size::SwitchHeight => 18,
            Size::SliderThumb => 12,
            Size::SliderThumbHeight => 18,
            Size::SliderTrack => 6,
            Size::Progress => 10,
            Size::Tab => 27,
            Size::TabPad => 14,
            Size::Segment => 24,
            Size::Chip => 23,
            Size::Row => 22,
            Size::ColumnHeader => 21,
            Size::MenuItem => 20,
            Size::MenuSeparator => 7,
            Size::MenuPad => 3,
            Size::MenuLead => 22,
            Size::MenuBar => 24,
            Size::ToolBar => 40,
            Size::StatusBar => 19,
            Size::SideItem => 30,
            Size::RailItem => 52,
            Size::Rail => 76,
            Size::SideBar => 200,
            Size::NavigationBar => 60,
            Size::ScrollBar => 15,
            Size::CardPad => 13,
            Size::Gap => 8,
            Size::Spacing => 16,
            Size::CalendarDay => 29,
            _ => 20,
        }
    }

    fn color(&self, role: ColorRole) -> Rgb {
        match role {
            ColorRole::Window => 0xF4F4F4,
            ColorRole::View => 0xFFFFFF,
            ColorRole::Text => TEXT,
            ColorRole::TextDim => 0x606060,
            ColorRole::Placeholder | ColorRole::TextDisabled => 0xA0A0A0,
            ColorRole::Accent | ColorRole::Link | ColorRole::Selection => ACCENT,
            ColorRole::Line => LINE,
            ColorRole::Error => 0xC03030,
            ColorRole::SideBar => 0xE8E8EC,
            _ => 0xFFFFFF,
        }
    }

    fn caption(&self) -> CaptionShape {
        CaptionShape::BASE
    }
}
