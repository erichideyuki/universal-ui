// SPDX-License-Identifier: MPL-2.0

//! The XP-like theme (`docs/tema-xp-like.md`): controls with the dimensions of
//! the original system and a drawing of our own, with no colour, shape or
//! bitmap of it.
//!
//! Every colour comes from [`XP_PALETTE`]; the measures are in
//! [`Style::own_size`] and in [`XP_MEASURES`], with their sources in
//! `ORIGEM-xp-like.md`. The drawing is in the `paint` submodule.

use uui_theme::{
    SplitLine,
    ButtonKind, IconButtonKind, CaptionAlign, CaptionButton, CaptionShape, CardKind, ColorRef, ColorRole, Common, Drawn, Label, Metric, Part, Rect, Rgb, ScrollPart, Size, State, Style, Target, TextRole,
    TextStyle, Theme, Token, ToolShape, Tuning, Corner, Effect, rgb,
};

/// The surface of the navigation: a neutral grey, as in 9x and 10/11 (Eric, 2026-12-28).
pub(crate) const SIDE: Rgb = 0xF3F3F3;

use crate::pixel::{CARD_REACH, accent, shade, system};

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
    /// What contents are on, and the lit side of a raised face.
    pub paper: Rgb,
    pub raise: Rgb,
    /// Words in the colour of the theme: a link and a heading.
    pub link: Rgb,
    pub heading: Rgb,
    /// Of the title of a window that is not in use.
    pub faint: Rgb,
    /// The surface of the navigation.
    pub side: Rgb,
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
    paper: 0xFFFFFF,
    raise: 0xFFFFFF,
    link: 0x2655AE,
    heading: 0x1B3A73,
    faint: 0xF0F5FD,
    side: SIDE,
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

/// The dark one. The original never had one: it is ours, with the same blues where something is chosen or in use.
pub const XP_DARK: XpPalette = XpPalette {
    blue_900: 0x0F2144,
    blue_700: 0x1F458C,
    blue_600: 0x3166C4,
    blue_500: 0x4A7FD4,
    blue_400: 0x5F8CD6,
    blue_300: 0x3B5788,
    blue_200: 0x2F4873,
    blue_100: 0x26385A,
    blue_50: 0x202B3C,
    cool_900: 0xE8ECF2,
    cool_600: 0xB4BDCA,
    cool_500: 0x6C7788,
    cool_400: 0x566072,
    cool_300: 0x465062,
    cool_200: 0x363F4D,
    cool_100: 0x2C333F,
    cool_50: 0x252B35,
    paper: 0x1B2029,
    raise: 0x434D5D,
    link: 0x8DB2F2,
    heading: 0xC3D8FA,
    faint: 0xB8C4D8,
    side: 0x20262F,
    text_gray: 0x737E8E,
    inactive_top: 0x4A5A78,
    inactive_bottom: 0x394761,
    ..XP_PALETTE
};

/// The measures of the frame and of the drawing (`tema-xp-like.md` §4 and
/// §5), in logical pixels. Those of the components are in
/// [`Style::own_size`].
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
    pub scroll_bar: i32,
    pub button_radius: i32,
    pub mixed_square: i32,
    pub radio_dot: i32,
    pub tick: i32,
    pub arrow: i32,
    pub field_inset: i32,
    pub slider_groove: i32,
    pub progress_radius: i32,
    pub progress_fill_radius: i32,
    pub tab_rise: i32,
    pub task_header_radius: i32,
    pub group_radius: i32,
    pub focus_width: i32,
    pub separator_margin: i32,
}

/// The one table of these measures.
pub const XP_MEASURES: XpMeasures = XpMeasures {
    caption_height: 26,
    caption_button_width: 22,
    caption_button_height: 20,
    caption_button_gap: 2,
    caption_button_radius: 4,
    sizing_border: 4,
    fixed_border: 3,
    window_radius: 6,
    scroll_bar: 17,
    button_radius: 3,
    mixed_square: 6,
    radio_dot: 5,
    tick: 7,
    arrow: 4,
    field_inset: 2,
    slider_groove: 4,
    progress_radius: 3,
    progress_fill_radius: 2,
    tab_rise: 2,
    task_header_radius: 5,
    group_radius: 4,
    focus_width: 2,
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
pub const XP_COLORS: [ColorRef; 31] = table(&XP_PALETTE);

/// That of the dark one.
const DARK_COLORS: [ColorRef; 31] = table(&XP_DARK);

/// The colour table of a palette.
const fn table(p: &XpPalette) -> [ColorRef; 31] {
    [
        bgr(p.cool_100),        // 0 scroll bar
        bgr(p.blue_700),        // 1 desktop
        bgr(p.blue_500),        // 2 active caption
        bgr(p.inactive_top),    // 3 inactive caption
        bgr(p.paper),           // 4 menu
        bgr(p.paper),           // 5 window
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
        bgr(p.faint),           // 19 inactive caption text
        bgr(p.raise),           // 20 3d highlight
        bgr(p.cool_500),        // 21 3d dark shadow
        bgr(p.cool_100),        // 22 3d light
        bgr(p.cool_900),        // 23 tooltip text
        bgr(p.blue_50),         // 24 tooltip background
        bgr(p.cool_300),        // 25 reserved
        bgr(p.link),            // 26 hot light
        bgr(p.blue_700),        // 27 gradient active caption
        bgr(p.inactive_bottom), // 28 gradient inactive caption
        bgr(p.blue_100),        // 29 menu highlight
        bgr(p.cool_50),         // 30 menu bar
    ]
}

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
#[derive(Clone, Debug, Default)]
pub struct XpLike {
    tune: Tuning,
    /// Drawing mode.
    pub mode: XpMode,
    dark: bool,
}

impl XpLike {
    /// The default look.
    pub const fn modern() -> XpLike {
        XpLike { tune: Tuning::NEW, mode: XpMode::Modern, dark: false }
    }

    /// The look for old hardware.
    pub const fn era() -> XpLike {
        XpLike { tune: Tuning::NEW, mode: XpMode::Era, dark: false }
    }

    /// The same with its dark colours, or with the light ones.
    pub const fn with_dark(mut self, dark: bool) -> XpLike {
        self.dark = dark;
        self
    }

    const fn base(&self) -> &'static [ColorRef; 31] {
        if self.dark { &DARK_COLORS } else { &XP_COLORS }
    }

    /// The app changed the accent, and the blues follow it.
    fn tinted(&self) -> bool {
        accent(&self.tune).is_some()
    }

    fn palette(&self) -> XpPalette {
        let p = if self.dark { XP_DARK } else { XP_PALETTE };
        let Some(a) = accent(&self.tune) else { return p };
        if self.dark {
            return XpPalette {
                blue_900: shade(a, -165),
                blue_700: shade(a, -70),
                blue_600: a,
                blue_500: shade(a, 32),
                blue_400: shade(a, 60),
                blue_300: shade(a, -100),
                blue_200: shade(a, -130),
                blue_100: shade(a, -165),
                blue_50: shade(a, -200),
                link: shade(a, 130),
                heading: shade(a, 185),
                inactive_top: shade(a, -120),
                inactive_bottom: shade(a, -150),
                ..p
            };
        }
        XpPalette {
            blue_900: shade(a, -110),
            blue_700: shade(a, -40),
            blue_600: a,
            blue_500: shade(a, 32),
            blue_400: shade(a, 80),
            blue_300: shade(a, 140),
            blue_200: shade(a, 182),
            blue_100: shade(a, 215),
            blue_50: shade(a, 238),
            link: shade(a, -40),
            heading: shade(a, -110),
            faint: shade(a, 238),
            inactive_top: shade(a, 128),
            inactive_bottom: shade(a, 96),
            ..p
        }
    }

    /// Entry `i` of the colour table, for a label.
    fn sys(&self, p: &XpPalette, colors: &[ColorRef], i: usize) -> Rgb {
        if self.tinted() { system(&self.tune, &table(p), self.base(), i) } else { system(&self.tune, colors, self.base(), i) }
    }
}

/// The room of the arrow of a box of a toolbar, from its end.
const BOX_ARROW: i32 = 18;

/// Whether a part of this kind moves its label down while pushed.
fn sinks(part: Part) -> bool {
    matches!(part, Part::PushButton | Part::Common(Common::Button(_) | Common::IconButton(_) | Common::Fab | Common::Chip | Common::Segment(_)))
}

impl XpLike {
    /// Whether the app gave the colour of what is chosen.
    fn app_selection(&self) -> bool {
        self.tune.get(Token::Color(ColorRole::Selection)).is_some()
    }
}

impl Theme for XpLike {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        paint::draw(self, t, part, r, state, colors)
    }

    fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        match part {
            Part::FieldFrame | Part::Common(Common::Field { .. }) => {
                let d = self.tune.scale.px(XP_MEASURES.field_inset);
                [r[0] + d, r[1] + d, r[2] - d, r[3] - d]
            }
            Part::Common(Common::TabPanel) => {
                let d = self.tune.scale.stroke(1);
                [r[0] + d, r[1] + d, r[2] - d, r[3] - d]
            }
            Part::Common(Common::ToolBox) => {
                let k = self.tune.scale;
                [r[0] + k.px(5), r[1], r[2] - k.px(BOX_ARROW), r[3]]
            }
            // the ones that are not the current one start lower
            Part::Common(Common::Tab(_)) if !state.has(State::SELECTED) => [r[0], r[1] + self.tune.scale.px(XP_MEASURES.tab_rise), r[2], r[3]],
            _ if sinks(part) && state.has(State::PUSHED) => {
                let d = self.tune.scale.stroke(1);
                [r[0], r[1] + d, r[2], r[3] + d]
            }
            _ => r,
        }
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        let p = self.palette();
        let sys = |i| self.sys(&p, colors, i);
        let selected = state.has(State::SELECTED);
        let active = state.has(State::ACTIVE);
        let color = match part {
            Part::Caption | Part::Common(Common::WindowBack { .. }) => sys(if active { index::CAPTION_TEXT } else { index::INACTIVE_CAPTION_TEXT }),
            Part::CaptionButton(b) | Part::Common(Common::CaptionButton(b, _)) => paint::caption_glyph_color(&p, b, state),
            _ if state.has(State::DISABLED) => sys(index::GRAY_TEXT),
            // the title of a loose toolbar and its cross
            Part::Common(Common::LooseBar { .. } | Common::LooseClose) => p.white,
            // the names of the groups
            Part::Common(Common::Ribbon { .. }) => p.cool_600,
            Part::Common(Common::ToolBox | Common::Gallery { .. }) => sys(index::WINDOW_TEXT),
            // on a light page
            Part::Common(Common::GalleryTile) => 0x1B1B1B,
            // an option of a drop-down list
            Part::MenuItem if state.has(State::EMPHASIZED) => sys(index::HIGHLIGHT_TEXT),
            Part::MenuItem | Part::MenuPopup | Part::MenuCheck | Part::MenuArrow | Part::MenuBar => sys(index::MENU_TEXT),
            Part::GroupBox => p.link,
            // the arrow of the drop button
            Part::DropButton | Part::Common(Common::SpinButton { .. }) => p.cool_600,
            Part::Common(Common::SideItem | Common::RailItem | Common::NavigationItem) if !self.app_selection() => sys(index::WINDOW_TEXT),
            Part::Common(Common::ListRow | Common::SideItem | Common::RailItem | Common::NavigationItem | Common::CalendarDay) if selected => {
                sys(index::HIGHLIGHT_TEXT)
            }
            Part::Common(Common::ListRow) => sys(index::WINDOW_TEXT),
            Part::Common(Common::Badge | Common::Button(ButtonKind::Filled) | Common::IconButton(IconButtonKind::Filled)) => p.white,
            Part::Common(Common::Button(ButtonKind::Text | ButtonKind::Elevated)) => p.link,
            Part::Common(Common::ExpanderHeader | Common::TaskPaneHeader) => p.heading,
            Part::Common(Common::Tooltip) => sys(index::INFO_TEXT),
            _ => sys(index::BTN_TEXT),
        };
        Label { color: bgr(color), emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let m = XP_MEASURES;
        match part {
            Part::CheckBox => Some((self.size(Size::Check), self.size(Size::Check))),
            Part::RadioButton => Some((self.size(Size::Radio), self.size(Size::Radio))),
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => Some((m.caption_button_width, m.caption_button_height)),
            Part::Scroll { part: ScrollPart::ArrowStart | ScrollPart::ArrowEnd, .. } | Part::SizeGrip => Some((self.size(Size::ScrollBar), self.size(Size::ScrollBar))),
            // inside the field, as wide as a scroll bar
            Part::DropButton => Some((self.size(Size::ScrollBar), self.size(Size::Select) - 2)),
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
            Metric::MenuHeight => self.size(Size::MenuBar),
            Metric::ScrollWidth | Metric::ScrollHeight => self.size(Size::ScrollBar),
            Metric::FieldInset => m.field_inset,
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        self.base()
    }
}

impl Style for XpLike {
    fn tuning(&self) -> &Tuning {
        &self.tune
    }

    fn tuning_mut(&mut self) -> &mut Tuning {
        &mut self.tune
    }

    fn dark(&self) -> bool {
        self.dark
    }

    fn own_corner(&self, corner: Corner) -> i32 {
        match corner {
            Corner::Check | Corner::Field | Corner::Tooltip => 2,
            // menus have to open fast, and rows touch each other
            Corner::Menu | Corner::Row => 0,
            _ => XP_MEASURES.button_radius,
        }
    }

    fn own_effect(&self, effect: Effect) -> i32 {
        i32::from(effect == Effect::Smooth && self.mode == XpMode::Modern)
    }

    /// The list of a combo box marks its value with the selection alone.
    /// One button with a line in it, as in WinUI 3 (Eric, 2026-12-28).
    fn split_line(&self, kind: ButtonKind, state: State) -> Option<SplitLine> {
        let on_accent = kind == ButtonKind::Filled && !state.has(State::DISABLED);
        let (color, alpha) = if on_accent { (0xFF_FFFF, 110) } else { (self.palette().cool_400, 255) };
        Some(SplitLine { color, alpha, inset: 1, mark: None })
    }

    fn list_check(&self) -> bool {
        false
    }

    fn side_icon(&self, _: Common, state: State) -> Option<Rgb> {
        (state.has(State::SELECTED) && !self.app_selection()).then(|| self.color(ColorRole::Accent))
    }

    fn spill(&self) -> i32 {
        CARD_REACH
    }

    fn reach(&self, part: Part) -> i32 {
        // the others have at most the shadow an app turns on
        match part {
            Part::Common(Common::Card(CardKind::Elevated) | Common::LooseBar { .. } | Common::Ribbon { over: true } | Common::Gallery { open: true }) => CARD_REACH,
            _ => 4,
        }
    }

    fn tools(&self) -> ToolShape {
        ToolShape { dock_pad: [4, 2, 4, 2], solid_arrow: true, ..ToolShape::BASE }
    }

    fn draws(&self, part: Common) -> bool {
        !part.is_rare() && !matches!(part, Common::MenuTitle | Common::Select { .. } | Common::Combo { .. } | Common::ListFrame)
    }

    fn name(&self) -> &'static str {
        match self.mode {
            XpMode::Modern => "XP-like",
            XpMode::Era => "XP-like (era)",
        }
    }

    fn own_text(&self, role: TextRole) -> TextStyle {
        let (size, weight, line) = match role {
            TextRole::Body | TextRole::Chip | TextRole::Row | TextRole::Button | TextRole::ButtonMedium | TextRole::FabMedium | TextRole::ButtonLarge | TextRole::ButtonXLarge | TextRole::Menu | TextRole::Small | TextRole::RowDetail | TextRole::RowNote | TextRole::Tab | TextRole::Segment | TextRole::Navigation => (11, 400, 13),
            TextRole::Strong | TextRole::RowStrong => (11, 700, 13),
            TextRole::Title => (14, 700, 17),
            TextRole::Headline => (20, 400, 24),
            TextRole::Caption => (13, 700, 18),
        };
        let faces: &[&str] = if role == TextRole::Caption { &["Trebuchet MS", "Tahoma", "Segoe UI"] } else { &["Tahoma", "Segoe UI"] };
        TextStyle { faces, size, weight, line, smooth: self.mode == XpMode::Modern }
    }

    /// No source gives it the weight of a title.
    fn header_text(&self) -> TextRole {
        TextRole::Body
    }

    /// The source of each one is in `ORIGEM-xp-like.md`.
    fn own_size(&self, size: Size) -> Option<i32> {
        Some(match size {
            Size::Button | Size::Field | Size::StatusBar | Size::ToolBar | Size::Segment | Size::SideItem => 23,
            Size::Tool | Size::ToolWidth => 22,
            Size::ToolIcon => 16,
            Size::ToolIconLarge => 28,
            Size::RibbonTitle => 17,
            Size::LooseTitle => 18,
            Size::ButtonPad => 10,
            Size::ButtonMin => 75,
            Size::IconButton => 22,
            Size::IconButtonWidth => 23,
            Size::Icon => 16,
            Size::Fab => 40,
            Size::Select | Size::Chip => 21,
            Size::FieldPad => 3,
            // the switch is a check box here
            Size::Check => 13,
            Size::SwitchWidth => 32,
            Size::SwitchHeight => 16,
            Size::CheckRow => 16,
            Size::ButtonGap => 4,
            Size::LabelGap => 5,
            Size::SliderThumb => 11,
            Size::SliderThumbHeight => 22,
            Size::SliderTrack => 24,
            Size::Progress => 16,
            Size::Tab => 20,
            Size::TabPad => 6,
            Size::Row | Size::ColumnHeader => 17,
            Size::TreeRow => 16,
            Size::SideIndent => 19,
            Size::MenuItem => 22,
            Size::MenuSeparator => 7,
            // the border of the popup and 2 around the selected item
            Size::MenuPad => 3,
            Size::MenuLead => 24,
            Size::MenuBar => 20,
            Size::RailItem | Size::NavigationBar => 48,
            Size::Rail => 68,
            Size::SideBar => 210,
            Size::ScrollBar => XP_MEASURES.scroll_bar,
            Size::CardPad => 14,
            Size::DialogPad | Size::Spacing => 11,
            Size::Gap => 6,
            Size::CalendarDay => 15,
            Size::CalendarDayWidth => 23,
            _ => return None,
        })
    }

    fn own_color(&self, role: ColorRole) -> Rgb {
        let p = self.palette();
        match role {
            ColorRole::Window => p.cool_50,
            ColorRole::View => p.paper,
            ColorRole::OnAccent | ColorRole::OnSelection | ColorRole::OnError => p.white,
            ColorRole::Text => p.cool_900,
            ColorRole::TextDim => p.cool_600,
            ColorRole::Placeholder | ColorRole::TextDisabled => p.text_gray,
            ColorRole::Accent | ColorRole::Selection => p.blue_600,
            ColorRole::Link => p.link,
            ColorRole::Line => p.cool_200,
            ColorRole::InverseLink => self.color(ColorRole::Text),
            ColorRole::Backdrop => self.color(ColorRole::Window),
            ColorRole::Error => if self.dark { 0xF08A80 } else { p.red_bottom },
            ColorRole::SideBar => p.side,
            _ => p.cool_900,
        }
    }

    fn caption(&self) -> CaptionShape {
        let m = XP_MEASURES;
        CaptionShape {
            height: m.caption_height,
            joins: false,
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
