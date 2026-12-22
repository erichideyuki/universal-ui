// SPDX-License-Identifier: MPL-2.0

//! The classic Windows looks (`Classic::w311`, `w9x`, `w10`) as a theme.
//!
//! The six control families and the two window frames follow `ubox-ui-era`
//! pixel for pixel with the default colour table (`tests/classic.rs` compares
//! them). They are written again over [`Target`] because `ubox_ui_era::Theme`
//! keeps the built-in palette for 3.11 and 9x, while this theme must paint with
//! the caller's colour table. `ORIGEM-classic.md` records where each value
//! comes from.

use ubox_ui_era::Palette;
use uui_theme::{
    ButtonKind, CaptionAlign, CaptionButton, CaptionShape, ColorRef, ColorRole, Common, Drawn, Label, Metric, Part,
    Rect, Rgb, ScrollPart, Size, State, Style, Target, TextRole, TextStyle, Theme, rgb,
};

mod common;
mod draw;
mod frame;

/// Indices of the colour table: the public `COLOR_*` numbers.
mod index {
    pub const SCROLLBAR: usize = 0;
    pub const ACTIVE_CAPTION: usize = 2;
    pub const INACTIVE_CAPTION: usize = 3;
    pub const MENU: usize = 4;
    pub const WINDOW: usize = 5;
    pub const WINDOW_FRAME: usize = 6;
    pub const MENU_TEXT: usize = 7;
    pub const WINDOW_TEXT: usize = 8;
    pub const CAPTION_TEXT: usize = 9;
    pub const ACTIVE_BORDER: usize = 10;
    pub const INACTIVE_BORDER: usize = 11;
    pub const HIGHLIGHT: usize = 13;
    pub const HIGHLIGHT_TEXT: usize = 14;
    pub const FACE: usize = 15;
    pub const SHADOW: usize = 16;
    pub const GRAY_TEXT: usize = 17;
    pub const BUTTON_TEXT: usize = 18;
    pub const INACTIVE_CAPTION_TEXT: usize = 19;
    pub const LIGHT: usize = 20;
    pub const DARK_SHADOW: usize = 21;
    pub const LIGHT_3D: usize = 22;
}

/// The 21 colours of an `ubox-ui-era` palette plus indices 21 to 24
/// (3DDKSHADOW, 3DLIGHT, INFOTEXT, INFOBK).
const fn table(base: Palette, light_3d: ColorRef) -> [ColorRef; 25] {
    let mut out = [0; 25];
    let base = *base.colors();
    let mut i = 0;
    while i < base.len() {
        out[i] = base[i];
        i += 1;
    }
    out[index::DARK_SHADOW] = 0x000000;
    out[index::LIGHT_3D] = light_3d;
    out[23] = base[index::WINDOW_TEXT];
    out[24] = base[index::WINDOW];
    out
}

static W311_COLORS: [ColorRef; 25] = table(Palette::W311, 0xC0C0C0);
static W9X_COLORS: [ColorRef; 25] = table(Palette::W9X, 0xDFDFDF);
static W10_COLORS: [ColorRef; 25] = table(Palette::W10, 0xF0F0F0);

/// The close-button red of the 10/11 frame, also the error colour.
const ERROR: Rgb = rgb(ubox_ui_era::CLOSE_HOVER);

/// Which classic look.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClassicEra {
    /// Windows 3.11.
    W311,
    /// Windows 95, 98 and ME.
    W9x,
    /// The flat look of Windows 10 and 11.
    W10,
}

/// The classic Windows looks, as controls theme and as frame theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Classic {
    era: ClassicEra,
}

/// The measures of one era, in the order of [`SIZES`].
const MEASURES: [[i32; 38]; 3] = [
    // 3.11
    [24, 12, 75, 24, 16, 40, 22, 4, 13, 13, 13, 11, 20, 22, 16, 21, 8, 21, 21, 18, 18, 18, 8, 3, 20, 20, 30, 20, 20, 54, 72, 180, 44, 17, 8, 6, 8, 22],
    // 9x
    [23, 12, 75, 24, 16, 40, 21, 4, 13, 13, 13, 11, 20, 22, 16, 21, 8, 21, 21, 18, 18, 18, 8, 3, 20, 19, 44, 20, 20, 54, 72, 180, 44, 16, 8, 6, 8, 22],
    // 10/11
    [32, 14, 75, 34, 16, 40, 32, 8, 13, 40, 20, 20, 20, 22, 4, 32, 12, 28, 28, 32, 28, 30, 9, 4, 30, 30, 44, 24, 36, 58, 72, 220, 56, 17, 16, 8, 12, 32],
];

/// The order of the columns of [`MEASURES`].
const SIZES: [Size; 38] = [
    Size::Button, Size::ButtonPad, Size::ButtonMin, Size::IconButton, Size::Icon, Size::Fab, Size::Field, Size::FieldPad,
    Size::Check, Size::SwitchWidth, Size::SwitchHeight, Size::SliderThumb, Size::SliderThumbHeight, Size::SliderTrack,
    Size::Progress, Size::Tab, Size::TabPad, Size::Segment, Size::Chip, Size::Row, Size::ColumnHeader, Size::MenuItem,
    Size::MenuSeparator, Size::MenuPad, Size::MenuLead, Size::MenuBar, Size::ToolBar, Size::StatusBar, Size::SideItem,
    Size::RailItem, Size::Rail, Size::SideBar, Size::NavigationBar, Size::ScrollBar, Size::CardPad, Size::Gap,
    Size::Spacing, Size::CalendarDay,
];

const CAPTIONS: [CaptionShape; 3] = [
    CaptionShape {
        height: 19,
        order: &[CaptionButton::Minimize, CaptionButton::Maximize],
        system_box: true,
        // 18 of the button and the black line beside it
        width: 19,
        close_width: 19,
        button_height: 18,
        centre_title: true,
        icon: false,
        ..CaptionShape::BASE
    },
    CaptionShape {
        height: 18,
        width: 16,
        // the 2 pixels before the close button are part of its box
        close_width: 18,
        button_height: 14,
        margin: 2,
        unified_margin: 2,
        align: CaptionAlign::Top,
        ..CaptionShape::BASE
    },
    CaptionShape {
        height: 30,
        width: 45,
        close_width: 45,
        button_height: 29,
        // docs/scaffold.md A9: as tall as the row, up to 48
        align: CaptionAlign::Stretch { most: 48 },
        gap: 1,
        border: 1,
        radius: 8,
        bottom_radius: 8,
        ..CaptionShape::BASE
    },
];

impl Classic {
    /// The look of Windows 3.11.
    pub const fn w311() -> Classic {
        Classic { era: ClassicEra::W311 }
    }

    /// The look of Windows 95, 98 and ME.
    pub const fn w9x() -> Classic {
        Classic { era: ClassicEra::W9x }
    }

    /// The flat look of Windows 10 and 11.
    pub const fn w10() -> Classic {
        Classic { era: ClassicEra::W10 }
    }

    /// Which look this is.
    pub const fn era(&self) -> ClassicEra {
        self.era
    }

    const fn flat(&self) -> bool {
        matches!(self.era, ClassicEra::W10)
    }

    fn table(&self) -> &'static [ColorRef; 25] {
        match self.era {
            ClassicEra::W311 => &W311_COLORS,
            ClassicEra::W9x => &W9X_COLORS,
            ClassicEra::W10 => &W10_COLORS,
        }
    }

    /// A colour of the caller's table, or of the default one past its end.
    fn raw(&self, colors: &[ColorRef], i: usize) -> ColorRef {
        colors.get(i).copied().unwrap_or(self.table()[i])
    }

    fn c(&self, colors: &[ColorRef], i: usize) -> Rgb {
        rgb(self.raw(colors, i))
    }
}

/// Selected, or a highlighted menu item or row.
fn lit(state: State) -> bool {
    !state.has(State::DISABLED) && (state.has(State::SELECTED) || state.has(State::HOT) || state.has(State::PUSHED))
}

impl Theme for Classic {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        if r[2] <= r[0] || r[3] <= r[1] {
            return Drawn::Done;
        }
        match part {
            Part::Common(c) if !self.draws(c) => return Drawn::NotDrawn,
            Part::Common(c) => self.common(t, c, r, state, colors),
            Part::WindowBorder { kind, width } => self.window_border(t, kind, width, r, state, colors),
            // the band is painted by `Common::WindowBack`
            Part::Caption => {}
            Part::CaptionButton(b) => self.caption_button(t, b, r, state, colors),
            _ => self.part(t, part, r, state, colors),
        }
        Drawn::Done
    }

    fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        match part {
            Part::FieldFrame | Part::Common(Common::Field { .. }) => {
                let d = if self.era == ClassicEra::W9x { 2 } else { 1 };
                [r[0] + d, r[1] + d, r[2] - d, r[3] - d]
            }
            Part::PushButton
            | Part::DropButton
            | Part::CaptionButton(_)
            | Part::Common(
                Common::Button(_)
                | Common::IconButton(_)
                | Common::Fab
                | Common::Chip
                | Common::Segment(_)
                | Common::ColumnHeader
                | Common::CaptionButton(..),
            ) if !self.flat() && state.has(State::PUSHED) && !state.has(State::DISABLED) => {
                [r[0] + 1, r[1] + 1, r[2] + 1, r[3] + 1]
            }
            _ => r,
        }
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        use index::*;
        let plain = |i: usize| Label { color: self.raw(colors, i), emboss: None };
        let active = state.has(State::ACTIVE);
        let caption = matches!(part, Part::Caption | Part::Common(Common::WindowBack { .. }));
        if caption {
            if self.flat() {
                return Label { color: frame::colors10(active).title, emboss: None };
            }
            return plain(if active { CAPTION_TEXT } else { INACTIVE_CAPTION_TEXT });
        }
        if state.has(State::DISABLED) {
            // 9x draws disabled text embossed
            let emboss = (self.era == ClassicEra::W9x).then(|| self.raw(colors, LIGHT));
            return Label { color: self.raw(colors, GRAY_TEXT), emboss };
        }
        let selected = state.has(State::SELECTED);
        // on the dark selection of 3.11 and 9x the text turns light; 10/11 selects with a light grey
        let on = |yes: bool, other: usize| plain(if yes && !self.flat() { HIGHLIGHT_TEXT } else { other });
        match part {
            Part::MenuItem | Part::MenuCheck | Part::MenuArrow => on(lit(state), MENU_TEXT),
            Part::Common(
                Common::ListRow
                | Common::SideItem
                | Common::RailItem
                | Common::NavigationItem
                | Common::CalendarDay
                | Common::Card(_),
            ) => on(selected, WINDOW_TEXT),
            Part::Common(Common::BreadcrumbSegment) => on(lit(state), WINDOW_TEXT),
            Part::Common(Common::Badge) => plain(HIGHLIGHT_TEXT),
            Part::Common(Common::Button(ButtonKind::Text)) if self.flat() => plain(HIGHLIGHT),
            Part::FieldFrame
            | Part::Common(
                Common::Field { .. }
                | Common::Breadcrumb
                | Common::Tooltip
                | Common::ExpanderBody
                | Common::TaskPaneBody,
            ) => plain(WINDOW_TEXT),
            Part::MenuPopup | Part::MenuBar => plain(MENU_TEXT),
            _ => plain(BUTTON_TEXT),
        }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let scroll = self.size(Size::ScrollBar);
        // 3.11 shares the outline between neighbours, so an arrow is one short
        let arrow = if self.era == ClassicEra::W311 { scroll - 1 } else { scroll };
        match part {
            Part::CheckBox => Some((13, 13)),
            Part::RadioButton => Some((12, 12)),
            Part::Scroll { part: ScrollPart::ArrowStart | ScrollPart::ArrowEnd, vertical } => {
                Some(if vertical { (scroll, arrow) } else { (arrow, scroll) })
            }
            Part::SizeGrip => Some((scroll, scroll)),
            Part::CaptionButton(_) => {
                let shape = self.caption();
                let width = if self.era == ClassicEra::W311 { 18 } else { shape.width };
                Some((width, shape.button_height))
            }
            _ => None,
        }
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        let i = self.era as usize;
        Some(match metric {
            Metric::CaptionHeight => [ubox_ui_era::CAPTION_HEIGHT, 18, 31][i],
            Metric::CaptionButtonWidth => [ubox_ui_era::CAPTION_BUTTON_WIDTH, 16, 45][i],
            Metric::SizingBorder => [ubox_ui_era::FRAME_WIDTH, 4, 8][i],
            Metric::FixedBorder => return (!self.flat()).then_some(4),
            Metric::MenuHeight => [ubox_ui_era::MENU_BAR_HEIGHT, 19, 30][i],
            Metric::ScrollWidth | Metric::ScrollHeight => self.size(Size::ScrollBar),
            Metric::FieldInset => [1, 2, 1][i],
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        self.table()
    }
}

impl Style for Classic {
    fn draws(&self, part: Common) -> bool {
        match part {
            // 3.11 and 9x have no switch: it is drawn as a check box
            Common::Switch { .. } => self.flat(),
            Common::NavButton
            | Common::Breadcrumb
            | Common::BreadcrumbSegment
            | Common::CommandBar
            | Common::TaskPane
            | Common::MenuTitle
            | Common::PopupList => false,
            _ => true,
        }
    }

    fn name(&self) -> &'static str {
        match self.era {
            ClassicEra::W311 => "Windows 3.11",
            ClassicEra::W9x => "Windows 9x",
            ClassicEra::W10 => "Windows 10/11",
        }
    }

    fn text(&self, role: TextRole) -> TextStyle {
        const W311: &[&str] = &["Microsoft Sans Serif", "MS Sans Serif", "Arial"];
        const W9X: &[&str] = &["Tahoma", "Microsoft Sans Serif", "MS Sans Serif", "Arial"];
        const W10: &[&str] = &["Segoe UI Variable Text", "Segoe UI"];
        let (faces, ui, small, title) = match self.era {
            ClassicEra::W311 => (W311, 12, 11, 13),
            ClassicEra::W9x => (W9X, 11, 11, 13),
            ClassicEra::W10 => (W10, 14, 12, 20),
        };
        let (size, weight) = match role {
            TextRole::Body | TextRole::Menu if self.era == ClassicEra::W311 => (ui, 700),
            TextRole::Button if self.era == ClassicEra::W311 => (ui, 700),
            TextRole::Body | TextRole::Menu | TextRole::Button => (ui, 400),
            TextRole::Strong => (ui, if self.flat() { 600 } else { 700 }),
            TextRole::Small => (small, 400),
            TextRole::Title => (title, if self.flat() { 600 } else { 700 }),
            TextRole::Headline => (if self.flat() { 28 } else { 18 }, if self.flat() { 600 } else { 700 }),
            // w11/01 §1.1: the 10/11 title is 12 px, regular
            TextRole::Caption if self.flat() => (12, 400),
            TextRole::Caption => (ui, 700),
        };
        TextStyle { faces, size, weight, line: size + size / 4 + 2, smooth: self.flat() }
    }

    fn size(&self, size: Size) -> i32 {
        let row = &MEASURES[self.era as usize];
        SIZES.iter().position(|s| *s == size).map_or(row[0], |i| row[i])
    }

    fn color(&self, role: ColorRole) -> Rgb {
        use index::*;
        let w311 = self.era == ClassicEra::W311;
        let i = match role {
            ColorRole::Window | ColorRole::SideBar => if w311 { WINDOW } else { FACE },
            ColorRole::View => WINDOW,
            ColorRole::Text => WINDOW_TEXT,
            ColorRole::TextDim => if self.flat() { GRAY_TEXT } else { WINDOW_TEXT },
            ColorRole::Placeholder | ColorRole::TextDisabled => GRAY_TEXT,
            ColorRole::Accent | ColorRole::Link | ColorRole::Selection => HIGHLIGHT,
            ColorRole::OnAccent | ColorRole::OnSelection | ColorRole::OnError => HIGHLIGHT_TEXT,
            ColorRole::Line => if w311 { WINDOW_FRAME } else { SHADOW },
            ColorRole::Error => return ERROR,
            _ => WINDOW_TEXT,
        };
        rgb(self.table()[i])
    }

    fn caption(&self) -> CaptionShape {
        CAPTIONS[self.era as usize]
    }
}
