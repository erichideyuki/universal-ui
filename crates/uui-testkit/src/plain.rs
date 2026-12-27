// SPDX-License-Identifier: MPL-2.0

//! A plain theme for the tests of components: boxes and lines, every state
//! visible. It evokes no system.

use uui_core::shape::{Brush, Corners, Smoothing, blend, fill_round, inset, stroke_round};
use uui_core::*;

/// The theme. `Size`s are all different from each other where a component
/// could mix them up.
#[derive(Clone, Debug, Default)]
pub struct Plain(Tuning);

const TEXT: Rgb = 0x202020;
const LINE: Rgb = 0x909090;
const ACCENT: Rgb = 0x3060C0;

fn face(s: State) -> Rgb {
    let on = s.has(State::SELECTED) || s.has(State::CHECKED) || s.has(State::DEFAULT);
    match () {
        () if s.has(State::DISABLED) => 0xE8E8E8,
        () if s.has(State::PUSHED) => 0xB0B0B0,
        () if on => ACCENT,
        () if s.has(State::HOT) => 0xD0E0FF,
        () => 0xFFFFFF,
    }
}

impl Plain {
    /// Paints a part whose state may be on its way. A pressed one has corners
    /// `round` larger. What `hides` has does not show.
    pub(crate) fn paint(&self, t: &mut dyn Target, part: Part, r: Rect, fade: &Fade, round: i32, hides: State) {
        let face = fade.mix(|s| face(s.without(hides)));
        let corner = Corners::all(self.0.scale.px(self.corner(Corner::Button) + fade.measure(|s| if s.has(State::PUSHED) { round } else { 0 }).max(0)));
        let boxed = |t: &mut dyn Target, face| {
            fill_round(t, r, corner, Brush::Solid(face), Smoothing::Smooth);
            stroke_round(t, r, corner, 1, LINE, Smoothing::Smooth);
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
            Part::Common(Common::ListRow | Common::SideItem | Common::RailItem | Common::Tab(_) | Common::BreadcrumbSegment | Common::IconButton(_)) | Part::MenuItem => {
                if face != 0xFFFFFF {
                    t.fill(r, face);
                }
            }
            // what is behind it has to show
            Part::Common(Common::Segment(_)) if hides != State::NONE => {
                if face != 0xFFFFFF {
                    t.fill(r, face);
                }
            }
            Part::Common(Common::Divider) | Part::MenuSeparator => {
                // also above the window, where the sides are negative
                let y = r[1] + (r[3] - r[1]) / 2;
                t.fill([r[0], y, r[2], y + 1], LINE);
            },
            _ => boxed(t, face),
        }
        let ring = fade.number(|s| if s.has(State::FOCUSED) { 2 } else { 0 });
        if ring > 0 {
            stroke_round(t, r, corner, ring, 0xE08020, Smoothing::Smooth);
        }
    }
}

impl Theme for Plain {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, _: &[ColorRef]) -> Drawn {
        self.paint(t, part, r, &Fade::rest(s), 0, State::NONE);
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
        !part.is_rare() && !matches!(part, Common::MenuTitle | Common::PopupList | Common::Select { .. } | Common::Combo { .. } | Common::ListFrame | Common::SpinButton { .. })
    }

    fn name(&self) -> &'static str {
        "Plain"
    }

    fn tuning(&self) -> &Tuning {
        &self.0
    }

    fn tuning_mut(&mut self) -> &mut Tuning {
        &mut self.0
    }

    fn own_corner(&self, _: Corner) -> i32 {
        3
    }

    fn own_text(&self, role: TextRole) -> TextStyle {
        let (size, weight) = match role {
            TextRole::Body | TextRole::Chip | TextRole::Row | TextRole::Menu => (12, 400),
            TextRole::Strong | TextRole::RowStrong | TextRole::Button | TextRole::ButtonMedium | TextRole::FabMedium | TextRole::ButtonLarge | TextRole::ButtonXLarge | TextRole::Caption | TextRole::Tab | TextRole::Segment => (12, 600),
            TextRole::Small | TextRole::RowDetail | TextRole::RowNote | TextRole::Navigation => (10, 400),
            TextRole::Title => (16, 600),
            TextRole::Headline => (22, 400),
        };
        TextStyle { faces: &["sans-serif"], size, weight, line: size + 6, smooth: true }
    }

    fn own_size(&self, size: Size) -> Option<i32> {
        Some(match size {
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
            Size::ButtonGap => 6,
            Size::Spacing => 16,
            Size::CalendarDay => 29,
            _ => return None,
        })
    }

    fn own_color(&self, role: ColorRole) -> Rgb {
        match role {
            ColorRole::Window => 0xF4F4F4,
            ColorRole::Backdrop => self.color(ColorRole::Window),
            ColorRole::View => 0xFFFFFF,
            ColorRole::Text | ColorRole::InverseLink => TEXT,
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
