// SPDX-License-Identifier: MPL-2.0

//! The 7-like theme (`docs/tema-7-like.md`): controls with the dimensions of
//! the original system and a design of our own, with a light sky-blue "glass"
//! frame and two-tone gloss buttons. Origin of every table is in
//! `ORIGEM-seven-like.md`; the drawing is in the `paint` submodule.
//!
//! [`Glass::Plain`] is also the "no effect" mode of the whole theme (§2): flat
//! frame and title buttons, one gradient where the gloss would be, 4 px bands
//! elsewhere and one-bit corners. All levels share the geometry.

use uui_scene::shape::inset;
use uui_scene::{Rect, Rgb, Target};
use uui_theme::{
    SplitLine,
    ButtonKind, CaptionAlign, CaptionButton, CaptionShape, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, Effect, IconButtonKind, Label, Metric, Part, ScrollPart, Side, Size, State, Style,
    TextRole, TextStyle, Theme, ToolShape, Tuning, rgb,
};

use crate::pixel::{CARD_REACH, accent, shade, system};

mod paint;

/// Declares the palette once: the fields, their colours and the named table.
macro_rules! palette {
    ($($id:ident $name:literal $value:literal)*) => {
        /// The colours, `0x00RRGGBB`.
        #[derive(Clone, Copy)]
        struct Palette { $($id: Rgb),* }
        const PALETTE: Palette = Palette { $($id: $value),* };
        /// The palette of `docs/tema-7-like.md` §3, by the names of the document.
        pub const SEVEN_LIKE_PALETTE: &[(&str, Rgb)] = &[$(($name, $value)),*];
    };
}

palette! {
    glass_edge "vidro-borda" 0x6A88AC
    glass_line "vidro-linha" 0x8BA6C6
    glass_light "vidro-luz" 0xE6F0FA
    glass_100 "vidro-100" 0xD2E3F5
    glass_200 "vidro-200" 0xBDD4EE
    glass_300 "vidro-300" 0xA8C5E7
    glass_400 "vidro-400" 0x95B6DE
    frost_top "fosco-alto" 0xE6EBF1
    frost_mid "fosco-meio" 0xDAE1E9
    frost_low "fosco-baixo" 0xCFD7E1
    frost_edge "fosco-borda" 0xA2AFBF
    title_off "titulo-inativo" 0x6E7A8A
    sky_800 "ceu-800" 0x174A8A
    sky_700 "ceu-700" 0x1F5FAF
    sky_600 "ceu-600" 0x2A74CC
    sky_500 "ceu-500" 0x4A90DE
    sky_400 "ceu-400" 0x74ABE8
    sky_300 "ceu-300" 0x9CC4EF
    sky_200 "ceu-200" 0xC6DDF7
    sky_100 "ceu-100" 0xDFECFB
    sky_50 "ceu-50" 0xF0F6FD
    mist_900 "nevoa-900" 0x1A2330
    mist_700 "nevoa-700" 0x4A5667
    mist_500 "nevoa-500" 0x8692A3
    mist_400 "nevoa-400" 0xA8B3C1
    mist_300 "nevoa-300" 0xC5CED9
    mist_200 "nevoa-200" 0xDCE2E9
    mist_100 "nevoa-100" 0xEBEFF4
    mist_50 "nevoa-50" 0xF6F8FA
    white "branco" 0xFFFFFF
    grey_text "cinza-texto" 0x9AA3AF
    paper "papel" 0xFFFFFF
    raise "relevo" 0xFFFFFF
    link "elo" 0x1F5FAF
    side "lateral" 0xF3F3F3
    green_shine "verde-brilho" 0x97DE9C
    green_high "verde-alto" 0x6CCB74
    green_mid "verde-medio" 0x44AD4F
    green_low "verde-baixo" 0x33943E
    red_shine "vermelho-brilho" 0xF0A39A
    red_light "vermelho-claro" 0xE66F66
    red_high "vermelho-alto" 0xD4483F
    red_low "vermelho-baixo" 0xB0322B
    red_edge "vermelho-borda" 0x7E221D
}

/// The dark one. The original never had one: it is ours, a smoked glass with the same blues where something is chosen.
const DARK: Palette = Palette {
    glass_edge: 0x0F1A28,
    glass_line: 0x47607E,
    glass_light: 0x6F8CAE,
    glass_100: 0x4E6A8C,
    glass_200: 0x3A5474,
    glass_300: 0x2E4664,
    glass_400: 0x243A56,
    frost_top: 0x3A424D,
    frost_mid: 0x323942,
    frost_low: 0x2A3038,
    frost_edge: 0x171B21,
    title_off: 0x9AA5B3,
    sky_800: 0x0E2F5C,
    sky_400: 0x4E82BE,
    sky_300: 0x3A6596,
    sky_200: 0x2E5077,
    sky_100: 0x273F5C,
    sky_50: 0x2A3A4E,
    mist_900: 0xE6EBF1,
    mist_700: 0xB7C0CC,
    mist_500: 0x6B7787,
    mist_400: 0x525D6C,
    mist_300: 0x434C59,
    mist_200: 0x3A434F,
    mist_100: 0x2C333C,
    mist_50: 0x252A32,
    grey_text: 0x75808E,
    paper: 0x1B1F25,
    raise: 0x556172,
    link: 0x8CC0F5,
    side: 0x20252C,
    ..PALETTE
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
    pub const BTN_FACE: usize = 15;
    pub const GRAY_TEXT: usize = 17;
    pub const BTN_TEXT: usize = 18;
    pub const INACTIVE_CAPTION_TEXT: usize = 19;
    pub const GRADIENT_ACTIVE_CAPTION: usize = 27;
    pub const GRADIENT_INACTIVE_CAPTION: usize = 28;
}

/// Default colour table, in `COLOR_*` order, as `COLORREF`.
const COLORS: [ColorRef; 31] = table(&PALETTE);

const DARK_COLORS: [ColorRef; 31] = table(&DARK);

const fn table(p: &Palette) -> [ColorRef; 31] {
    let table = [
        p.mist_100, p.sky_700, p.glass_200, p.frost_top, p.paper, p.paper, p.glass_edge, p.mist_900, p.mist_900, p.mist_900, p.glass_300, p.frost_mid, p.mist_300,
        p.sky_600, p.white, p.mist_50, p.mist_400, p.grey_text, p.mist_900, p.title_off, p.raise, p.mist_700, p.mist_200, p.mist_900, p.paper, p.paper, p.link,
        p.glass_400, p.frost_low, p.sky_100, p.mist_50,
    ];
    let mut out = [0; 31];
    let mut i = 0;
    while i < table.len() {
        // the swap of red and blue is its own inverse
        out[i] = rgb(table[i]);
        i += 1;
    }
    out
}

// Measures of the frame, in logical pixels (`docs/tema-7-like.md` §4). Those of
// the components are in `own_size`.
const TITLE: i32 = 30;
const CAPTION_WIDTH: i32 = 28;
const CLOSE_WIDTH: i32 = 40;
const CAPTION_BUTTON: i32 = 20;
const SIZING_BORDER: i32 = 6;
const FIXED_BORDER: i32 = 4;
const WINDOW_RADIUS: i32 = 6;
const FIELD_INSET: i32 = 2;
const TAB_RISE: i32 = 2;
const ICON_COLUMN: i32 = 30;
/// Our choice: from the line of the icon column to the label.
const MENU_LABEL_GAP: i32 = 6;

/// How much of the window behind the frame shows through (§2). Level 2, the
/// blurred glass, needs a GPU renderer and is not here.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Glass {
    /// Level 1: the frame gradient with per-pixel alpha over what is already
    /// painted behind the window. The consumer repaints the backdrop first.
    Translucent,
    /// Level 0: the same gradient, opaque.
    #[default]
    Opaque,
    /// No effect: flat colours, for the old-hardware floor.
    Plain,
}

/// The room of the arrow of a box of a toolbar, from its end.
const BOX_ARROW: i32 = 18;

/// The 7-like theme.
#[derive(Clone, Debug, Default)]
pub struct SevenLike {
    tune: Tuning,
    glass: Glass,
    dark: bool,
}

impl SevenLike {
    /// The theme at a glass level.
    pub const fn new(glass: Glass) -> SevenLike {
        SevenLike { tune: Tuning::NEW, glass, dark: false }
    }

    /// The same with its dark colours, or with the light ones.
    pub const fn with_dark(mut self, dark: bool) -> SevenLike {
        self.dark = dark;
        self
    }

    const fn base(&self) -> &'static [ColorRef; 31] {
        if self.dark { &DARK_COLORS } else { &COLORS }
    }

    /// The glass level.
    pub const fn glass(&self) -> Glass {
        self.glass
    }

    /// The app changed the accent, and the sky blues follow it.
    fn tinted(&self) -> bool {
        accent(&self.tune).is_some()
    }

    fn palette(&self) -> Palette {
        let p = if self.dark { DARK } else { PALETTE };
        let Some(a) = accent(&self.tune) else { return p };
        if self.dark {
            return Palette {
                sky_800: shade(a, -150),
                sky_700: shade(a, -45),
                sky_600: a,
                sky_500: shade(a, 50),
                sky_400: shade(a, -20),
                sky_300: shade(a, -75),
                sky_200: shade(a, -115),
                sky_100: shade(a, -155),
                sky_50: shade(a, -170),
                link: shade(a, 130),
                ..p
            };
        }
        Palette {
            sky_800: shade(a, -90),
            sky_700: shade(a, -45),
            sky_600: a,
            sky_500: shade(a, 50),
            sky_400: shade(a, 100),
            sky_300: shade(a, 145),
            sky_200: shade(a, 190),
            sky_100: shade(a, 220),
            sky_50: shade(a, 238),
            link: shade(a, -45),
            ..p
        }
    }
}

impl Theme for SevenLike {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
        paint::draw(self, t, part, r, s, colors)
    }

    fn content(&self, part: Part, r: Rect, s: State) -> Rect {
        let k = self.tune.scale;
        let down = if s.has(State::PUSHED) && !s.has(State::DISABLED) { k.stroke(1) } else { 0 };
        match part {
            Part::PushButton | Part::Common(Common::Button(_) | Common::Fab | Common::Chip) => [r[0], r[1] + down, r[2], r[3] + down],
            Part::FieldFrame | Part::Common(Common::Field { .. } | Common::Breadcrumb) => inset(r, k.px(FIELD_INSET)),
            Part::Common(Common::TabPanel) => inset(r, k.stroke(1)),
            Part::Common(Common::ToolBox) => [r[0] + k.px(5), r[1], r[2] - k.px(BOX_ARROW), r[3]],
            Part::Common(Common::Tab(_)) if !s.has(State::SELECTED) => [r[0], r[1] + k.px(TAB_RISE), r[2], r[3]],
            Part::WindowBorder { width, .. } => inset(r, width),
            Part::Common(Common::WindowBack { caption, border }) => [r[0] + border, r[1] + border + caption, r[2] - border, r[3] - border],
            _ => r,
        }
    }

    fn label(&self, part: Part, s: State, colors: &[ColorRef]) -> Label {
        let p = self.palette();
        let tinted = self.tinted().then(|| table(&p));
        let c = |i: usize| system(&self.tune, tinted.as_ref().map_or(colors, |t| t), self.base(), i);
        let disabled = s.has(State::DISABLED);
        let selected = s.has(State::SELECTED);
        let ink = match part {
            Part::Caption | Part::Common(Common::WindowBack { .. }) => c(if s.has(State::ACTIVE) { index::CAPTION_TEXT } else { index::INACTIVE_CAPTION_TEXT }),
            Part::CaptionButton(b) | Part::Common(Common::CaptionButton(b, _)) => paint::glyph_color(&p, b == CaptionButton::Close, s),
            Part::Common(Common::NavButton) => if disabled { p.mist_400 } else { p.white },
            _ if disabled => c(index::GRAY_TEXT),
            // the title of a loose toolbar and its cross
            Part::Common(Common::LooseBar { .. } | Common::LooseClose) => p.mist_900,
            // the names of the groups
            Part::Common(Common::Ribbon { .. }) => p.mist_700,
            Part::Common(Common::ToolBox | Common::Gallery { .. }) => c(index::WINDOW_TEXT),
            // on a light page
            Part::Common(Common::GalleryTile) => 0x1B1B1B,
            Part::Common(Common::ListRow | Common::CalendarDay | Common::SideItem | Common::RailItem | Common::NavigationItem | Common::Card(_)) if selected => {
                paint::solid_selection(self).unwrap_or(self.tune.color_or(ColorRole::OnSelection, p.mist_900))
            }
            Part::Common(Common::Button(ButtonKind::Filled) | Common::IconButton(IconButtonKind::Filled) | Common::Badge) => p.white,
            Part::Common(Common::Button(ButtonKind::Text | ButtonKind::Elevated)) => p.link,
            Part::Common(Common::ListRow | Common::Field { .. } | Common::CalendarDay | Common::Card(_) | Common::TabPanel) | Part::FieldFrame => c(index::WINDOW_TEXT),
            // an option of a drop-down list
            Part::MenuItem if s.has(State::EMPHASIZED) => paint::solid_selection(self).unwrap_or(self.tune.color_or(ColorRole::OnSelection, p.mist_900)),
            Part::GroupBox | Part::Common(Common::ExpanderHeader | Common::TaskPaneHeader) => p.link,
            Part::MenuItem | Part::MenuPopup | Part::MenuCheck | Part::MenuArrow | Part::MenuBar => c(index::MENU_TEXT),
            Part::Scroll { .. } | Part::DropButton | Part::Common(Common::TreeToggle | Common::SpinButton { .. }) => p.mist_700,
            _ => c(index::BTN_TEXT),
        };
        Label { color: rgb(ink), emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let button = |b: CaptionButton| (if b == CaptionButton::Close { CLOSE_WIDTH } else { CAPTION_WIDTH }, CAPTION_BUTTON);
        let (check, radio, scroll) = (self.size(Size::Check), self.size(Size::Radio), self.size(Size::ScrollBar));
        Some(match part {
            Part::CheckBox => (check, check),
            Part::RadioButton => (radio, radio),
            Part::CaptionButton(b) | Part::Common(Common::CaptionButton(b, _)) => button(b),
            Part::Scroll { part: ScrollPart::ArrowStart | ScrollPart::ArrowEnd, .. } => (scroll - 1, scroll - 1),
            Part::SizeGrip => (scroll, scroll),
            Part::DropButton => (scroll, self.size(Size::Select) - 2),
            _ => return None,
        })
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        Some(match metric {
            Metric::CaptionHeight => TITLE,
            Metric::CaptionButtonWidth => CAPTION_WIDTH,
            Metric::SizingBorder => SIZING_BORDER,
            Metric::FixedBorder => FIXED_BORDER,
            Metric::MenuHeight => self.size(Size::MenuBar),
            Metric::ScrollWidth | Metric::ScrollHeight => self.size(Size::ScrollBar),
            Metric::FieldInset => FIELD_INSET,
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        self.base()
    }
}

impl Style for SevenLike {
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
            // menus have to open fast
            Corner::Menu => 0,
            Corner::Check | Corner::Row => 2,
            Corner::Card | Corner::Snackbar => 4,
            Corner::Fab | Corner::Dialog => WINDOW_RADIUS,
            _ => 3,
        }
    }

    fn own_effect(&self, effect: Effect) -> i32 {
        i32::from(effect == Effect::Smooth && self.glass != Glass::Plain)
    }

    fn side_icon(&self, _: Common, state: State) -> Option<Rgb> {
        (state.has(State::SELECTED) && paint::solid_selection(self).is_none()).then(|| self.color(ColorRole::Accent))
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

    // the list of a combo box has no column for marks (`docs/tema-7-like.md` §5)
    /// One button with a line in it, as in WinUI 3 (Eric, 2026-12-28).
    fn split_line(&self, kind: ButtonKind, state: State) -> Option<SplitLine> {
        let on_accent = kind == ButtonKind::Filled && !state.has(State::DISABLED);
        let (color, alpha) = if on_accent { (0xFF_FFFF, 110) } else { (self.palette().mist_400, 255) };
        Some(SplitLine { color, alpha, inset: 1, mark: None })
    }

    fn list_check(&self) -> bool {
        false
    }

    fn name(&self) -> &'static str {
        "7-like"
    }

    fn own_text(&self, role: TextRole) -> TextStyle {
        let (size, weight, line) = match role {
            TextRole::Body | TextRole::Chip | TextRole::Row | TextRole::Button | TextRole::ButtonMedium | TextRole::FabMedium | TextRole::ButtonLarge | TextRole::ButtonXLarge | TextRole::Menu | TextRole::Caption | TextRole::Tab | TextRole::Segment => (12, 400, 15),
            TextRole::Strong | TextRole::RowStrong => (12, 600, 15),
            TextRole::Small | TextRole::RowDetail | TextRole::RowNote | TextRole::Navigation => (11, 400, 14),
            TextRole::Title => (16, 400, 20),
            TextRole::Headline => (18, 400, 23),
        };
        TextStyle { faces: &["Segoe UI", "Tahoma"], size, weight, line, smooth: true }
    }

    /// No source gives it the weight of a title.
    fn header_text(&self) -> TextRole {
        TextRole::Body
    }

    /// The source of each one is in `ORIGEM-seven-like.md`.
    fn own_size(&self, size: Size) -> Option<i32> {
        Some(match size {
            Size::Button | Size::Field | Size::StatusBar | Size::Segment | Size::Chip => 23,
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
            Size::Fab => 32,
            Size::FieldPad | Size::TabPad => 6,
            Size::Check => 13,
            Size::SwitchWidth => 32,
            Size::SwitchHeight => 16,
            Size::CheckRow => 17,
            Size::ButtonGap => 5,
            Size::LabelGap => 5,
            Size::SliderThumb => 11,
            Size::SliderThumbHeight => 22,
            Size::SliderTrack => 24,
            Size::Progress => 15,
            // the current tab fills it; the others sit lower inside it
            Size::Tab => 22,
            Size::Row => 19,
            Size::TreeRow => 18,
            Size::ColumnHeader | Size::MenuItem | Size::SideItem => 22,
            Size::MenuSeparator => 7,
            Size::MenuPad => 2,
            // the icon column, its line and the space before the label
            Size::MenuLead => ICON_COLUMN + 1 + MENU_LABEL_GAP,
            Size::MenuBar => 20,
            Size::ToolBar => 32,
            Size::RailItem => 48,
            Size::Rail => 64,
            Size::SideBar => 200,
            Size::NavigationBar => 54,
            Size::ScrollBar => 17,
            Size::CardPad => 9,
            Size::DialogPad | Size::Spacing => 11,
            Size::Gap => 7,
            Size::CalendarDay => 24,
            _ => return None,
        })
    }

    fn own_color(&self, role: ColorRole) -> Rgb {
        let p = self.palette();
        match role {
            ColorRole::Window => p.mist_50,
            ColorRole::SideBar => p.side,
            ColorRole::View => p.paper,
            ColorRole::OnAccent | ColorRole::OnSelection | ColorRole::OnError => p.white,
            ColorRole::Text => p.mist_900,
            ColorRole::TextDim => p.mist_700,
            ColorRole::Placeholder | ColorRole::TextDisabled => p.grey_text,
            ColorRole::Accent | ColorRole::Selection => p.sky_600,
            ColorRole::Link => p.link,
            ColorRole::Line => p.mist_200,
            ColorRole::InverseLink => self.color(ColorRole::Text),
            ColorRole::Backdrop => self.color(ColorRole::Window),
            ColorRole::Error => if self.dark { 0xF08A80 } else { p.red_high },
            _ => p.mist_900,
        }
    }

    fn caption(&self) -> CaptionShape {
        CaptionShape {
            height: TITLE,
            side: Side::Right,
            joins: false,
            width: CAPTION_WIDTH,
            close_width: CLOSE_WIDTH,
            button_height: CAPTION_BUTTON,
            // the last button ends on the client line, one pixel into the border
            margin: -1,
            unified_margin: -1,
            align: CaptionAlign::Top,
            radius: WINDOW_RADIUS,
            bottom_radius: WINDOW_RADIUS,
            border: SIZING_BORDER,
            ..CaptionShape::BASE
        }
    }
}
