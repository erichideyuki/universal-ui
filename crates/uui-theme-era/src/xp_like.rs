// SPDX-License-Identifier: MPL-2.0

//! The XP-like theme (`docs/tema-xp-like.md`): our own modern look that
//! recalls the period, with no colour, measure or bitmap of the original.
//!
//! Every colour comes from [`XP_PALETTE`] and every measure from
//! [`XP_MEASURES`]; the drawing is in the `paint` submodule.

use uui_theme::{
    CaptionAlign, CaptionButton, CaptionShape, ColorRef, ColorRole, Common, Drawn, Label, Metric, Part, Rect, Rgb, ScrollPart, Size, State, Style, Target, TextRole,
    TextStyle, Theme, rgb,
};

mod paint;

/// The colours of the theme, `0x00RRGGBB` (`tema-xp-like.md` §3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct XpPalette {
    pub blue_900: Rgb,
    pub blue_700: Rgb,
    pub blue_600: Rgb,
    pub blue_500: Rgb,
    pub blue_400: Rgb,
    pub blue_300: Rgb,
    pub blue_200: Rgb,
    pub blue_100: Rgb,
    pub blue_50: Rgb,
    pub cool_900: Rgb,
    pub cool_600: Rgb,
    pub cool_500: Rgb,
    pub cool_400: Rgb,
    pub cool_300: Rgb,
    pub cool_200: Rgb,
    pub cool_100: Rgb,
    pub cool_50: Rgb,
    pub white: Rgb,
    pub text_gray: Rgb,
    pub inactive_top: Rgb,
    pub inactive_bottom: Rgb,
    pub green_top: Rgb,
    pub green_bottom: Rgb,
    pub green_border: Rgb,
    pub red_top: Rgb,
    pub red_bottom: Rgb,
    pub red_border: Rgb,
    pub focus_orange: Rgb,
}

/// The palette of `tema-xp-like.md` §3.
pub const XP_PALETTE: XpPalette = XpPalette {
    blue_900: 0x1B3A73,
    blue_700: 0x2655AE,
    blue_600: 0x3166C4,
    blue_500: 0x4A7FD4,
    blue_400: 0x729DDF,
    blue_300: 0xA3C0EC,
    blue_200: 0xC4D6F3,
    blue_100: 0xDEE8F9,
    blue_50: 0xF0F5FD,
    cool_900: 0x1E2633,
    cool_600: 0x5E6A7D,
    cool_500: 0x8A95A6,
    cool_400: 0xA9B2C0,
    cool_300: 0xC7CED9,
    cool_200: 0xDCE1E8,
    cool_100: 0xECEFF3,
    cool_50: 0xF5F7FA,
    white: 0xFFFFFF,
    text_gray: 0x99A2AF,
    inactive_top: 0x9AB0D6,
    inactive_bottom: 0x8199C4,
    green_top: 0x66C25A,
    green_bottom: 0x3E9A47,
    green_border: 0x2F7A37,
    red_top: 0xDA5A4F,
    red_bottom: 0xB93D33,
    red_border: 0x93302A,
    focus_orange: 0xEF8F2C,
};

/// The measures of `tema-xp-like.md` §4 and §5, in pixels. The ones the
/// document does not give are in [`XpLike::size`] and listed in the ORIGEM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct XpMeasures {
    pub caption_height: i32,
    pub caption_button_width: i32,
    pub caption_button_height: i32,
    pub caption_button_gap: i32,
    pub caption_button_radius: i32,
    pub sizing_border: i32,
    pub fixed_border: i32,
    pub window_radius: i32,
    pub menu_bar: i32,
    pub scroll_bar: i32,
    pub button_height: i32,
    pub button_radius: i32,
    pub check_box: i32,
    pub check_radius: i32,
    pub mixed_square: i32,
    pub radio: i32,
    pub radio_dot: i32,
    pub field_radius: i32,
    pub field_inset: i32,
    pub progress_radius: i32,
    pub progress_fill_radius: i32,
    pub task_header_radius: i32,
    pub task_toggle: i32,
    pub group_radius: i32,
    pub focus_width: i32,
    pub menu_item_radius: i32,
    pub menu_item_margin: i32,
    pub separator_margin: i32,
}

/// The one table of measures of this theme.
pub const XP_MEASURES: XpMeasures = XpMeasures {
    caption_height: 28,
    caption_button_width: 22,
    caption_button_height: 20,
    caption_button_gap: 2,
    caption_button_radius: 4,
    sizing_border: 5,
    fixed_border: 3,
    window_radius: 6,
    menu_bar: 22,
    scroll_bar: 16,
    button_height: 24,
    button_radius: 3,
    check_box: 14,
    check_radius: 2,
    mixed_square: 6,
    radio: 14,
    radio_dot: 6,
    field_radius: 2,
    field_inset: 2,
    progress_radius: 3,
    progress_fill_radius: 2,
    task_header_radius: 5,
    task_toggle: 16,
    group_radius: 4,
    focus_width: 2,
    menu_item_radius: 3,
    menu_item_margin: 2,
    separator_margin: 4,
};

/// Public `COLOR_*` indices the theme paints with.
mod index {
    pub const ACTIVE_CAPTION: usize = 2;
    pub const INACTIVE_CAPTION: usize = 3;
    pub const MENU: usize = 4;
    pub const WINDOW: usize = 5;
    pub const MENU_TEXT: usize = 7;
    pub const WINDOW_TEXT: usize = 8;
    pub const CAPTION_TEXT: usize = 9;
    pub const HIGHLIGHT: usize = 13;
    pub const HIGHLIGHT_TEXT: usize = 14;
    pub const BTN_FACE: usize = 15;
    pub const BTN_SHADOW: usize = 16;
    pub const GRAY_TEXT: usize = 17;
    pub const BTN_TEXT: usize = 18;
    pub const INACTIVE_CAPTION_TEXT: usize = 19;
    pub const BTN_HIGHLIGHT: usize = 20;
    pub const DK_SHADOW_3D: usize = 21;
    pub const LIGHT_3D: usize = 22;
    pub const INFO_TEXT: usize = 23;
    pub const INFO_BK: usize = 24;
    pub const GRADIENT_ACTIVE_CAPTION: usize = 27;
    pub const GRADIENT_INACTIVE_CAPTION: usize = 28;
}

const fn bgr(c: Rgb) -> ColorRef {
    // the conversion is its own inverse
    rgb(c)
}

/// The default colour table of the theme (`COLORREF`, `COLOR_*` order, 0 to
/// 30), built from the palette.
pub const XP_COLORS: [ColorRef; 31] = {
    let p = XP_PALETTE;
    [
        bgr(p.cool_100),        // 0 scroll bar
        bgr(p.blue_700),        // 1 desktop
        bgr(p.blue_500),        // 2 active caption
        bgr(p.inactive_top),    // 3 inactive caption
        bgr(p.white),           // 4 menu
        bgr(p.white),           // 5 window
        bgr(p.cool_500),        // 6 window frame
        bgr(p.cool_900),        // 7 menu text
        bgr(p.cool_900),        // 8 window text
        bgr(p.white),           // 9 caption text
        bgr(p.blue_600),        // 10 active border
        bgr(p.inactive_top),    // 11 inactive border
        bgr(p.cool_200),        // 12 application workspace
        bgr(p.blue_600),        // 13 highlight
        bgr(p.white),           // 14 highlight text
        bgr(p.cool_50),         // 15 3d face
        bgr(p.cool_400),        // 16 3d shadow
        bgr(p.text_gray),       // 17 gray text
        bgr(p.cool_900),        // 18 button text
        bgr(p.blue_50),         // 19 inactive caption text
        bgr(p.white),           // 20 3d highlight
        bgr(p.cool_500),        // 21 3d dark shadow
        bgr(p.cool_100),        // 22 3d light
        bgr(p.cool_900),        // 23 tooltip text
        bgr(p.blue_50),         // 24 tooltip background
        bgr(p.cool_300),        // 25 reserved
        bgr(p.blue_700),        // 26 hot light
        bgr(p.blue_700),        // 27 gradient active caption
        bgr(p.inactive_bottom), // 28 gradient inactive caption
        bgr(p.blue_100),        // 29 menu highlight
        bgr(p.cool_50),         // 30 menu bar
    ]
};

/// The two drawing modes (`tema-xp-like.md` §2). Both have the same geometry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum XpMode {
    /// Soft corners and one colour per gradient row.
    #[default]
    Modern,
    /// Hard corners and gradients in bands of 4 pixels, for old hardware.
    Era,
}

/// The XP-like theme, for controls and for the window frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct XpLike {
    /// Drawing mode.
    pub mode: XpMode,
}

impl XpLike {
    /// The default look.
    pub const fn modern() -> XpLike {
        XpLike { mode: XpMode::Modern }
    }

    /// The look for old hardware.
    pub const fn era() -> XpLike {
        XpLike { mode: XpMode::Era }
    }
}

/// A colour of the consumer's table, or of the default one past its end.
fn sys(colors: &[ColorRef], i: usize) -> Rgb {
    rgb(colors.get(i).copied().unwrap_or(XP_COLORS[i]))
}

/// Whether a part of this kind moves its label down while pushed.
fn sinks(part: Part) -> bool {
    matches!(part, Part::PushButton | Part::Common(Common::Button(_) | Common::IconButton(_) | Common::Fab | Common::Chip | Common::Segment(_)))
}

impl Theme for XpLike {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        paint::draw(self.mode, t, part, r, state, colors)
    }

    fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        match part {
            Part::FieldFrame | Part::Common(Common::Field { .. }) => {
                let d = XP_MEASURES.field_inset;
                [r[0] + d, r[1] + d, r[2] - d, r[3] - d]
            }
            _ if sinks(part) && state.has(State::PUSHED) => [r[0], r[1] + 1, r[2], r[3] + 1],
            _ => r,
        }
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        let p = XP_PALETTE;
        let selected = state.has(State::SELECTED);
        let active = state.has(State::ACTIVE);
        let color = match part {
            Part::Caption | Part::Common(Common::WindowBack { .. }) => sys(colors, if active { index::CAPTION_TEXT } else { index::INACTIVE_CAPTION_TEXT }),
            Part::CaptionButton(b) | Part::Common(Common::CaptionButton(b, _)) => paint::caption_glyph_color(b, state),
            _ if state.has(State::DISABLED) => sys(colors, index::GRAY_TEXT),
            Part::MenuItem | Part::MenuPopup | Part::MenuCheck | Part::MenuArrow | Part::MenuBar => sys(colors, index::MENU_TEXT),
            Part::GroupBox => p.blue_700,
            Part::Common(Common::ListRow | Common::SideItem | Common::RailItem | Common::NavigationItem | Common::CalendarDay) if selected => {
                sys(colors, index::HIGHLIGHT_TEXT)
            }
            Part::Common(Common::ListRow) => sys(colors, index::WINDOW_TEXT),
            Part::Common(Common::Badge) => p.white,
            Part::Common(Common::ExpanderHeader | Common::TaskPaneHeader) => p.blue_900,
            Part::Common(Common::Tooltip) => sys(colors, index::INFO_TEXT),
            _ => sys(colors, index::BTN_TEXT),
        };
        Label { color: bgr(color), emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let m = XP_MEASURES;
        match part {
            Part::CheckBox => Some((m.check_box, m.check_box)),
            Part::RadioButton => Some((m.radio, m.radio)),
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => Some((m.caption_button_width, m.caption_button_height)),
            Part::Scroll { part: ScrollPart::ArrowStart | ScrollPart::ArrowEnd, .. } | Part::SizeGrip => Some((m.scroll_bar, m.scroll_bar)),
            // inside the field, as wide as a scroll bar
            Part::DropButton => Some((m.scroll_bar, 20)),
            _ => None,
        }
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        let m = XP_MEASURES;
        Some(match metric {
            Metric::CaptionHeight => m.caption_height,
            Metric::CaptionButtonWidth => m.caption_button_width,
            Metric::SizingBorder => m.sizing_border,
            Metric::FixedBorder => m.fixed_border,
            Metric::MenuHeight => m.menu_bar,
            Metric::ScrollWidth | Metric::ScrollHeight => m.scroll_bar,
            Metric::FieldInset => m.field_inset,
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        &XP_COLORS
    }
}

impl Style for XpLike {
    /// The switch is drawn as a check box in this period
    /// (`docs/temas.md` §3.1); a menu title is a menu item, and the drop-down
    /// list a raised card.
    fn draws(&self, part: Common) -> bool {
        !matches!(part, Common::Switch { .. } | Common::MenuTitle | Common::PopupList)
    }

    fn name(&self) -> &'static str {
        match self.mode {
            XpMode::Modern => "XP-like",
            XpMode::Era => "XP-like (era)",
        }
    }

    fn text(&self, role: TextRole) -> TextStyle {
        let (size, weight) = match role {
            TextRole::Body | TextRole::Button | TextRole::Menu => (12, 400),
            TextRole::Strong => (12, 700),
            TextRole::Small => (11, 400),
            TextRole::Title => (14, 700),
            TextRole::Headline => (20, 400),
            TextRole::Caption => (13, 700),
        };
        TextStyle { faces: &["Segoe UI", "Tahoma"], size, weight, line: size + 5, smooth: self.mode == XpMode::Modern }
    }

    fn size(&self, size: Size) -> i32 {
        let m = XP_MEASURES;
        match size {
            Size::Button | Size::IconButton | Size::Tab | Size::Segment | Size::SideItem => m.button_height,
            Size::ButtonPad => 10,
            Size::ButtonMin => 84,
            Size::Icon => 16,
            Size::Fab => 40,
            Size::Field | Size::StatusBar | Size::MenuItem | Size::Chip => 22,
            Size::FieldPad => 4,
            // the switch is a check box here
            Size::Check | Size::SwitchWidth | Size::SwitchHeight => m.check_box,
            Size::SliderThumb => 11,
            Size::SliderThumbHeight => 20,
            Size::SliderTrack => 22,
            Size::Progress => 16,
            Size::TabPad => 12,
            Size::Row => 18,
            Size::ColumnHeader => 20,
            Size::MenuSeparator => 7,
            // the border of the popup plus the margin around the selected item
            Size::MenuPad => 1 + m.menu_item_margin,
            Size::MenuLead => 24,
            Size::MenuBar => m.menu_bar,
            Size::ToolBar => 32,
            Size::RailItem | Size::NavigationBar => 48,
            Size::Rail => 68,
            Size::SideBar => 210,
            Size::ScrollBar => m.scroll_bar,
            Size::CardPad => 10,
            Size::Gap => 6,
            Size::Spacing => 12,
            Size::CalendarDay => 24,
            _ => m.button_height,
        }
    }

    fn color(&self, role: ColorRole) -> Rgb {
        let p = XP_PALETTE;
        match role {
            ColorRole::Window => p.cool_50,
            ColorRole::View | ColorRole::OnAccent | ColorRole::OnSelection | ColorRole::OnError => p.white,
            ColorRole::Text => p.cool_900,
            ColorRole::TextDim => p.cool_600,
            ColorRole::Placeholder | ColorRole::TextDisabled => p.text_gray,
            ColorRole::Accent | ColorRole::Selection => p.blue_600,
            ColorRole::Link => p.blue_700,
            ColorRole::Line => p.cool_200,
            ColorRole::Error => p.red_bottom,
            ColorRole::SideBar => p.blue_200,
            _ => p.cool_900,
        }
    }

    fn caption(&self) -> CaptionShape {
        let m = XP_MEASURES;
        CaptionShape {
            height: m.caption_height,
            order: &[CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close],
            width: m.caption_button_width,
            close_width: m.caption_button_width,
            button_height: m.caption_button_height,
            gap: m.caption_button_gap,
            align: CaptionAlign::Top,
            radius: m.window_radius,
            border: m.sizing_border,
            ..CaptionShape::BASE
        }
    }
}
