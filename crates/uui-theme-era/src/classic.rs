// SPDX-License-Identifier: MPL-2.0

//! The classic Windows looks (`Classic::w311`, `w9x`, `w10`) as a theme.
//!
//! The six control families and the two window frames follow `ubox-ui-era`
//! pixel for pixel with the default colour table (`tests/classic.rs` compares
//! them). They are written again over [`Target`] because `ubox_ui_era::Theme`
//! keeps the built-in palette for 3.11 and 9x, while this theme must paint with
//! the caller's colour table and at any scale. `ORIGEM-classic.md` records where
//! each value comes from.

use ubox_ui_era::Palette;
use uui_scene::shape::mix;
use uui_theme::{
    SplitLine,
    ButtonKind, CaptionAlign, CaptionButton, CaptionShape, CardKind, ColorRef, ColorRole, Common, Corner, Drawn, Effect, IconButtonKind, Label,
    Metric, Part, Rect, Rgb, ScrollPart, Size, State, Style, Target, TextRole, TextStyle, Theme, Token, ToolShape, Tuning, Value, rgb, ScreenColors, DrawingInks,
};

mod buttons;
mod common;
mod draw;
mod frame;
mod measures;
mod tools;
mod win32;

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

/// A colour table, by the public `COLOR_*` numbers.
type Table = [ColorRef; 25];

/// The 21 colours of an `ubox-ui-era` palette plus indices 21 to 24
/// (3DDKSHADOW, 3DLIGHT, INFOTEXT, INFOBK).
const fn table(base: Palette, light_3d: ColorRef, dark_shadow: ColorRef) -> Table {
    let mut out = [0; 25];
    let base = *base.colors();
    let mut i = 0;
    while i < base.len() {
        out[i] = base[i];
        i += 1;
    }
    out[index::DARK_SHADOW] = dark_shadow;
    out[index::LIGHT_3D] = light_3d;
    out[23] = base[index::WINDOW_TEXT];
    out[24] = base[index::WINDOW];
    out
}

const W311_COLORS: Table = table(Palette::W311, 0xC0C0C0, 0);
const W9X_COLORS: Table = table(Palette::W9X, 0xDFDFDF, 0);
const W10_COLORS: Table = table(Palette::W10, 0xE3E3E3, 0x696969);

/// The same table with dark colours. None of these systems had one that is dark: what the windows are made of is ours, and the colours of the titles and of what is chosen stay those of the era.
/// `ground`: of the contents; `face`: of the windows and the buttons, with the two lights and the two shadows around them; `line`: the outlines.
const fn darkened(mut t: Table, (ground, face): (u32, u32), [light, light_3d, shadow, dark_shadow]: [u32; 4], line: u32, gray: u32) -> Table {
    use index::*;
    let ink = 0xE6E6E6;
    t[SCROLLBAR] = face;
    t[MENU] = face;
    t[WINDOW] = ground;
    t[WINDOW_FRAME] = line;
    t[MENU_TEXT] = ink;
    t[WINDOW_TEXT] = ink;
    t[BUTTON_TEXT] = ink;
    t[ACTIVE_BORDER] = face;
    t[INACTIVE_BORDER] = face;
    t[12] = ground;
    t[FACE] = face;
    t[SHADOW] = shadow;
    t[GRAY_TEXT] = gray;
    t[LIGHT] = light;
    t[DARK_SHADOW] = dark_shadow;
    t[LIGHT_3D] = light_3d;
    t[23] = ink;
    t[24] = face;
    t
}

/// The blue of what is chosen, lighter than the navy of the era, which cannot be told from a dark ground.
const NIGHT_BLUE: ColorRef = rgb(0x2A_55B0);

const fn old_darkened(base: Table, ground: u32, face: u32, lines: [u32; 4], line: u32) -> Table {
    use index::*;
    let mut t = darkened(base, (ground, face), lines, line, 0x8C8C8C);
    t[ACTIVE_CAPTION] = rgb(0x1C_3E8C);
    t[CAPTION_TEXT] = 0xFF_FFFF;
    t[INACTIVE_CAPTION] = 0x4A4A4A;
    t[INACTIVE_CAPTION_TEXT] = 0xB4B4B4;
    t[HIGHLIGHT] = NIGHT_BLUE;
    t[HIGHLIGHT_TEXT] = 0xFF_FFFF;
    t
}

const W311_DARK: Table = old_darkened(W311_COLORS, 0x232323, 0x4A4A4A, [0x7A7A7A, 0x4A4A4A, 0x2E2E2E, 0], 0x8A8A8A);
const W9X_DARK: Table = old_darkened(W9X_COLORS, 0x1F1F1F, 0x3A3A3A, [0x6C6C6C, 0x484848, 0x242424, 0x0C0C0C], 0x0C0C0C);
const W10_DARK: Table = darkened(W10_COLORS, (0x191919, 0x202020), [0x3C3C3C, 0x2C2C2C, 0x4A4A4A, 0x686868], 0x686868, 0x9A9A9A);

/// The error colour: the close-button red of the 10/11 frame and, on the grey
/// face of 3.11 and 9x, where that is too light to read, the dark red of the
/// sixteen colours.
const ERROR: Rgb = rgb(ubox_ui_era::CLOSE_HOVER);
const ERROR_DARK: Rgb = 0x0080_0000;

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
///
/// The colours, the measures and the fonts follow the tokens. The corners and
/// [`Effect::Smooth`] act on the flat look only: the bevels of 3.11 and 9x are
/// square.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Classic {
    tune: Tuning,
    era: ClassicEra,
    /// The colours of the era with those the app changed.
    table: Table,
    screen: ScreenColors,
    dark: bool,
    /// As Windows 10 has it, and not 11: see [`Classic::square`].
    square: bool,
}

const CAPTIONS: [CaptionShape; 3] = [
    CaptionShape {
        height: 19,
        order: &[CaptionButton::Minimize, CaptionButton::Maximize],
        system_box: true,
        // 18 of the button and the black line beside it
        width: 19,
        close_width: 19,
        joins: false,
        button_height: 18,
        centre_title: true,
        icon: false,
        ..CaptionShape::BASE
    },
    CaptionShape {
        height: 18,
        width: 16,
        joins: false,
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
        // docs/scaffold.md A9: as tall as the row, up to 48, and always as wide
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
        Classic { tune: Tuning::NEW, era: ClassicEra::W311, table: W311_COLORS, screen: ScreenColors::Many, dark: false, square: false }
    }

    /// The look of Windows 95, 98 and ME.
    pub const fn w9x() -> Classic {
        Classic { tune: Tuning::NEW, era: ClassicEra::W9x, table: W9X_COLORS, screen: ScreenColors::Many, dark: false, square: false }
    }

    /// The Win32 controls of Windows 10 and 11: the common controls version 6.
    pub const fn w10() -> Classic {
        Classic { tune: Tuning::NEW, era: ClassicEra::W10, table: W10_COLORS, screen: ScreenColors::Many, dark: false, square: false }
    }

    /// The same with its dark colours, or with the light ones.
    pub fn with_dark(mut self, dark: bool) -> Classic {
        self.dark = dark;
        self.retint();
        self
    }

    /// The flat look as Windows 10 has it, where [`Classic::w10`] is that of 11: square corners, a title on white, grey buttons with a line around them, and text boxes with the same
    /// line on the four sides. What is different is prior knowledge of how 10 looks, set by eye and not measured.
    pub fn square(mut self) -> Classic {
        self.square = self.flat();
        self
    }

    /// Which look this is.
    pub const fn era(&self) -> ClassicEra {
        self.era
    }

    const fn flat(&self) -> bool {
        matches!(self.era, ClassicEra::W10)
    }

    /// Where the measure comes from: a tag of `ORIGEM-classic.md`, `"ours"`
    /// when no source gives it, or `None` when this look has no value of its own.
    pub const fn source(&self, size: Size) -> Option<&'static str> {
        match measures::measures(size)[self.era as usize] {
            (0.., tag) => Some(tag),
            _ => None,
        }
    }

    /// The colours of the era, without the changes of the app.
    const fn base(&self) -> &'static Table {
        match self.era {
            ClassicEra::W311 => if self.dark { &W311_DARK } else { &W311_COLORS },
            ClassicEra::W9x => if self.dark { &W9X_DARK } else { &W9X_COLORS },
            ClassicEra::W10 => if self.dark { &W10_DARK } else { &W10_COLORS },
        }
    }

    /// Puts the colours the app changed in the table. The accent, the lines,
    /// the side bar and the errors are not here: a system table has no place of
    /// their own for them, so the parts ask [`Classic::role`].
    fn retint(&mut self) {
        use index::*;
        self.table = *self.base();
        let roles: [(ColorRole, &[usize]); 6] = [
            (ColorRole::View, &[WINDOW]),
            (ColorRole::Text, &[WINDOW_TEXT, MENU_TEXT, BUTTON_TEXT]),
            (ColorRole::TextDisabled, &[GRAY_TEXT]),
            (ColorRole::Selection, &[HIGHLIGHT]),
            (ColorRole::OnSelection, &[HIGHLIGHT_TEXT]),
            // the window of 3.11 is not the face of its buttons
            (ColorRole::Window, if self.era == ClassicEra::W311 { &[] } else { &[FACE, MENU] }),
        ];
        for (role, places) in roles {
            if let Some(color) = self.tuned(role) {
                places.iter().for_each(|i| self.table[*i] = rgb(color));
            }
        }
    }

    /// The colour the app gave to a role, if any.
    fn tuned(&self, role: ColorRole) -> Option<Rgb> {
        match self.tune.get(Token::Color(role)) {
            Some(Value::Color(c)) => Some(c),
            _ => None,
        }
    }

    /// The colour the app gave to a role, or that of the table.
    fn role(&self, colors: &[ColorRef], role: ColorRole, i: usize) -> Rgb {
        self.tuned(role).unwrap_or_else(|| self.c(colors, i))
    }

    fn accent(&self, colors: &[ColorRef]) -> Rgb {
        self.role(colors, ColorRole::Accent, index::HIGHLIGHT)
    }

    fn on_accent(&self, colors: &[ColorRef]) -> Rgb {
        self.role(colors, ColorRole::OnAccent, index::HIGHLIGHT_TEXT)
    }

    /// Links and text buttons of 10/11.
    fn link(&self, colors: &[ColorRef]) -> Rgb {
        let accent = self.accent(colors);
        let own = if accent == rgb(W10_COLORS[index::HIGHLIGHT]) { win32::LINK } else { accent };
        self.tuned(ColorRole::Link).unwrap_or(if self.night(colors) { mix(own, 0x00FF_FFFF, if self.flat() { 120 } else { 170 }) } else { own })
    }

    /// Separators and quiet borders.
    fn line(&self, colors: &[ColorRef]) -> Rgb {
        if self.flat() {
            return self.tint(colors, win32::SEPARATOR);
        }
        self.role(colors, ColorRole::Line, if self.era == ClassicEra::W311 { index::WINDOW_FRAME } else { index::SHADOW })
    }

    /// The background of a window: the face, except in 3.11.
    fn ground(&self, colors: &[ColorRef]) -> Rgb {
        self.role(colors, ColorRole::Window, if self.era == ClassicEra::W311 { index::WINDOW } else { index::FACE })
    }

    /// A colour of the caller's table, or of the default one past its end.
    fn raw(&self, colors: &[ColorRef], i: usize) -> ColorRef {
        colors.get(i).copied().unwrap_or(self.table[i])
    }

    fn c(&self, colors: &[ColorRef], i: usize) -> Rgb {
        rgb(self.raw(colors, i))
    }

    /// Logical pixels in display pixels.
    const fn px(&self, v: i32) -> i32 {
        self.tune.scale.px(v)
    }

    /// The thickness of `v` lines or layers of a bevel.
    const fn stroke(&self, v: i32) -> i32 {
        self.tune.scale.stroke(1) * v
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
            Part::FieldFrame | Part::Common(Common::Field { .. } | Common::Combo { .. } | Common::ListFrame) => {
                let d = self.stroke(if self.era == ClassicEra::W9x { 2 } else { 1 });
                // the line at the foot of a text box, with the focus
                let thick = self.flat() && state.has(State::FOCUSED) && matches!(part, Part::Common(Common::Field { .. }));
                let foot = if thick { self.stroke(2) } else { d };
                [r[0] + d, r[1] + d, r[2] - d, r[3] - foot]
            }
            Part::Common(Common::TabPanel) => {
                let d = self.stroke(if self.era == ClassicEra::W9x { 2 } else { 1 });
                [r[0] + d, r[1] + d, r[2] - d, r[3] - d]
            }
            Part::Common(Common::ToolBox) if !self.flat() => [r[0] + self.px(3), r[1] + self.px(3), r[2] - self.px(11), r[3] - self.px(4)],
            Part::Common(Common::ToolBox) => [r[0] + self.px(5), r[1], r[2] - self.px(18), r[3]],
            // what is on stays down, as what is held
            Part::Common(Common::Tool { .. }) if !self.flat() && (state.has(State::PUSHED) && !state.has(State::DISABLED) || crate::pixel::on(state)) => {
                let d = self.stroke(1);
                [r[0] + d, r[1] + d, r[2] + d, r[3] + d]
            }
            // the tabs that are not chosen are 2 lower
            Part::Common(Common::Tab(_)) if !state.has(State::SELECTED) => [r[0], r[1] + self.px(2), r[2], r[3]],
            Part::PushButton
            | Part::DropButton
            | Part::CaptionButton(_)
            | Part::Common(
                Common::Button(_)
                | Common::IconButton(_)
                | Common::Fab
                | Common::Chip
                | Common::Segment(_)
                | Common::ColumnHeader(_)
                | Common::SpinButton { .. }
                | Common::CaptionButton(..),
            ) if !self.flat() && state.has(State::PUSHED) && !state.has(State::DISABLED) => {
                let d = self.stroke(1);
                [r[0] + d, r[1] + d, r[2] + d, r[3] + d]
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
                return Label { color: self.frame_colors(active, colors).title, emboss: None };
            }
            return plain(if active { CAPTION_TEXT } else { INACTIVE_CAPTION_TEXT });
        }
        if state.has(State::DISABLED) {
            // 9x draws disabled text embossed
            let emboss = (self.era == ClassicEra::W9x).then(|| self.raw(colors, LIGHT));
            let gray = self.raw(colors, GRAY_TEXT);
            // the menus and the buttons of 10/11 have lighter ones, all grey
            let own = self.flat() && gray == W10_COLORS[GRAY_TEXT];
            let color = match part {
                Part::MenuItem | Part::MenuCheck | Part::MenuArrow | Part::Common(Common::MenuTitle) if own => 0x009F_9F9F,
                Part::PushButton | Part::Common(Common::Button(_)) if own => 0x0083_8383,
                _ => gray,
            };
            return Label { color, emboss };
        }
        let selected = state.has(State::SELECTED);
        match part {
            // the title of a loose toolbar
            Part::Common(Common::LooseBar { .. }) => return plain(if self.flat() { WINDOW_TEXT } else { CAPTION_TEXT }),
            // the names of the groups
            Part::Common(Common::Ribbon { .. }) => return plain(if self.flat() { GRAY_TEXT } else { BUTTON_TEXT }),
            Part::Common(Common::ToolBox | Common::Gallery { .. }) => return plain(WINDOW_TEXT),
            // on a light page
            Part::Common(Common::GalleryTile) => return Label { color: if self.flat() { 0x001B_1B1B } else { 0 }, emboss: None },
            _ => {}
        }
        // on the dark selection of 3.11 and 9x the text turns light; 10/11 selects with a light grey
        // unless the app gave it a colour of selection
        let dark = !self.flat() || self.tuned(ColorRole::Selection).is_some();
        let on = |yes: bool, other: usize| plain(if yes && dark { HIGHLIGHT_TEXT } else { other });
        match part {
            // an option of a drop-down list, on the full highlight
            Part::MenuItem if self.flat() && lit(state) && state.has(State::EMPHASIZED) => plain(HIGHLIGHT_TEXT),
            Part::Common(Common::Tooltip) if self.flat() && self.raw(colors, WINDOW_TEXT) == W10_COLORS[WINDOW_TEXT] => Label { color: 0x0057_5757, emboss: None },
            Part::MenuItem | Part::MenuCheck | Part::MenuArrow => on(lit(state), MENU_TEXT),
            Part::Common(
                Common::ListRow
                | Common::CalendarDay,
            ) => on(selected, WINDOW_TEXT),
            // on a soft colour, unless the app gave one
            Part::Common(Common::SideItem | Common::RailItem | Common::NavigationItem | Common::GridRow | Common::Card(_)) => {
                on(selected && (self.tuned(ColorRole::Selection).is_some() || self.few() == ScreenColors::C16), WINDOW_TEXT)
            }
            // with sixteen colours what is soft in the others is full
            Part::Common(Common::Button(ButtonKind::Tonal) | Common::IconButton(IconButtonKind::Tonal)) if self.few() == ScreenColors::C16 => plain(HIGHLIGHT_TEXT),
            Part::Common(Common::Chip | Common::Segment(_)) if self.few() == ScreenColors::C16 => on(selected || state.has(State::CHECKED), BUTTON_TEXT),
            Part::Common(Common::BreadcrumbSegment) => on(lit(state), WINDOW_TEXT),
            Part::Common(Common::Badge) => Label { color: rgb(self.on_accent(colors)), emboss: None },
            Part::Common(Common::Button(ButtonKind::Filled) | Common::IconButton(IconButtonKind::Filled)) => Label { color: rgb(self.on_accent(colors)), emboss: None },
            Part::Common(Common::Button(ButtonKind::Text | ButtonKind::Elevated)) => {
                Label { color: rgb(if self.flat() || self.dark { self.link(colors) } else { self.accent(colors) }), emboss: None }
            }
            Part::FieldFrame
            | Part::Common(
                Common::Field { .. }
                | Common::Combo { .. }
                | Common::ListFrame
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
            Part::CheckBox => Some((self.size(Size::Check), self.size(Size::Check))),
            Part::RadioButton => Some((self.size(Size::Radio), self.size(Size::Radio))),
            // as wide as a scroll bar (H5: 17, the value of the bar there)
            Part::DropButton if !self.flat() => Some((17, 17)),
            // H6: the same, and as tall as the field, without the line around both
            Part::DropButton => Some((16, self.size(Size::Select) - 2)),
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
            Metric::MenuHeight if self.era == ClassicEra::W311 => ubox_ui_era::MENU_BAR_HEIGHT,
            Metric::MenuHeight => self.size(Size::MenuBar),
            Metric::ScrollWidth | Metric::ScrollHeight => self.size(Size::ScrollBar),
            Metric::FieldInset => [1, 2, 1][i],
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        &self.table
    }
}

impl Style for Classic {
    fn tuning(&self) -> &Tuning {
        &self.tune
    }

    fn tuning_mut(&mut self) -> &mut Tuning {
        &mut self.tune
    }

    fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        let known = Token::parse(name).is_some_and(|t| self.tune.set(t, value));
        self.retint();
        known
    }

    fn dark(&self) -> bool {
        self.dark
    }

    fn own_corner(&self, corner: Corner) -> i32 {
        if !self.flat() || self.square {
            return 0;
        }
        match corner {
            Corner::MenuItem => 0,
            Corner::Field | Corner::Row | Corner::SideItem => 2,
            Corner::Check | Corner::IconButton => 3,
            _ => 4,
        }
    }

    fn own_effect(&self, effect: Effect) -> i32 {
        i32::from(match effect {
            // the hard shadow of 3.11 and the soft one of 10/11
            Effect::Shadow => self.era != ClassicEra::W9x,
            Effect::Smooth => self.flat(),
            _ => false,
        })
    }

    /// One button with a line in it, as in WinUI 3 (Eric, 2026-12-28). The relief of the edges goes round it whole.
    fn split_line(&self, kind: ButtonKind, state: State) -> Option<SplitLine> {
        let colors = self.default_colors();
        let on_accent = kind == ButtonKind::Filled && !state.has(State::DISABLED);
        if self.flat() {
            let (color, alpha) = if on_accent { (0xFF_FFFF, 90) } else { (self.c(colors, index::WINDOW_TEXT), 40) };
            return Some(SplitLine { color, alpha, inset: 1, mark: None });
        }
        let relief = matches!(kind, ButtonKind::Standard | ButtonKind::Elevated);
        Some(SplitLine { color: self.c(colors, if on_accent { index::FACE } else { index::SHADOW }), alpha: 255, inset: if relief { 3 } else { 1 }, mark: None })
    }

    fn list_check(&self) -> bool {
        // the current value of a combo box has the selection alone
        false
    }

    fn spill(&self) -> i32 {
        if self.flat() { draw::SHADOW_REACH } else { 4 }
    }

    fn tools(&self) -> ToolShape {
        match self.era {
            ClassicEra::W10 => ToolShape { dock_pad: [2; 4], ..ToolShape::BASE },
            era => ToolShape {
                bar_pad: [4, 2, 2, 2],
                dock_pad: [0; 4],
                bar_gap: 0,
                gap: 0,
                handle: [6, 22, 3],
                separator: [6, 22],
                arrow: 11,
                box_end: 4,
                loose_border: 4,
                loose_pad: [2, 3, 2, 2],
                loose_close: if era == ClassicEra::W311 { [16, 16] } else { [11, 13] },
                gallery_pad: 3,
                menus_in_bar: true,
                solid_arrow: true,
                ..ToolShape::BASE
            },
        }
    }

    fn drawing(&self, part: Common, state: State) -> DrawingInks {
        self.tool_inks(part, state)
    }

    fn reach(&self, part: Part) -> i32 {
        // only what floats has a shadow; a focus mark is inside its part, but around the buttons of 10/11
        match part {
            Part::Common(Common::Tool { .. } | Common::ToolBox | Common::LooseClose | Common::GalleryTile) if self.flat() => 4,
            // the line around the field of 3.11 and 9x
            Part::Common(Common::ToolBox) => 1,
            Part::Common(Common::LooseBar { .. } | Common::Gallery { open: true } | Common::Ribbon { over: true }) if self.flat() => 6,
            Part::Common(Common::Ribbon { over: true }) if self.era == ClassicEra::W9x => 1,
            Part::Common(Common::Button(_) | Common::IconButton(_) | Common::Fab | Common::Chip | Common::Segment(_)) if self.flat() => 4,
            Part::MenuPopup | Part::Common(Common::Dialog { .. } | Common::Snackbar | Common::Tooltip | Common::Card(CardKind::Elevated)) => self.spill(),
            _ => 0,
        }
    }

    fn draws(&self, part: Common) -> bool {
        match part {
            // the bar of 10/11 does not light its titles as the items of a menu
            Common::MenuTitle => self.flat(),
            Common::NavButton
            | Common::Breadcrumb
            | Common::BreadcrumbSegment
            | Common::CommandBar
            | Common::TaskPane
            | Common::PopupList => false,
            // flat, and not as those of a list
            Common::GridRow | Common::GridHeader(_) => !self.flat(),
            part if part.is_rare() => false,
            // in 10/11 only the text box has a line of its own at the foot
            Common::Select { .. } | Common::Combo { .. } | Common::ListFrame => self.flat(),
            _ => true,
        }
    }

    fn side_icon(&self, _: Common, state: State) -> Option<Rgb> {
        // on a colour of the app the icon keeps the one of the label
        let soft = self.tuned(ColorRole::Selection).is_none() && self.few() != ScreenColors::C16;
        (state.has(State::SELECTED) && soft).then(|| self.color(ColorRole::Accent))
    }

    fn set_screen(&mut self, colors: ScreenColors) -> bool {
        // 10/11 needs more than 256
        let colors = if self.flat() { ScreenColors::Many } else { colors };
        core::mem::replace(&mut self.screen, colors) != colors
    }

    fn palette(&self) -> &'static [Rgb] {
        if self.flat() { &[] } else { &buttons::PALETTE }
    }

    fn button_text(&self, kind: ButtonKind, usual: TextRole) -> TextRole {
        // 3.11 has them all in bold
        if self.era == ClassicEra::W9x && kind == ButtonKind::Filled && usual == TextRole::Button { TextRole::Strong } else { usual }
    }

    fn stripe(&self) -> Option<Rgb> {
        let usual = mix(self.color(ColorRole::View), self.color(ColorRole::Text), 14);
        match self.few() {
            ScreenColors::Many => Some(usual),
            ScreenColors::C256 => Some(buttons::PALE),
            ScreenColors::C16 => None,
        }
    }

    fn row_line(&self) -> Rgb {
        if self.flat() { self.color(ColorRole::Line) } else { self.faint(&self.table) }
    }

    fn lights_rows(&self) -> bool {
        self.flat()
    }

    // of the older systems (Eric, 2026-12-27)
    fn dotted_marks(&self) -> bool {
        !self.flat()
    }

    fn name(&self) -> &'static str {
        match self.era {
            ClassicEra::W311 => "Windows 3.11",
            ClassicEra::W9x => "Windows 9x",
            ClassicEra::W10 => "Windows 10/11",
        }
    }

    fn own_text(&self, role: TextRole) -> TextStyle {
        const W311: &[&str] = &["Microsoft Sans Serif", "MS Sans Serif", "Arial"];
        // L-7f: the dialog font of 95 and 98; Tahoma only came with 2000
        const W9X: &[&str] = &["MS Sans Serif", "Microsoft Sans Serif", "Tahoma", "Arial"];
        const W10: &[&str] = &["Segoe UI"];
        use TextRole::*;
        let (faces, (size, line, weight)) = match self.era {
            ClassicEra::W311 => (W311, match role {
                Small | RowDetail | RowNote | Navigation => (11, 13, 400),
                Title => (13, 16, 700),
                Headline => (18, 22, 700),
                _ => (12, 15, 700),
            }),
            ClassicEra::W9x => (W9X, match role {
                Body | Chip | Row | Button | ButtonMedium | FabMedium | ButtonLarge | ButtonXLarge | Small | RowDetail | RowNote | Menu | Tab | Segment | Navigation => (11, 13, 400),
                Strong | RowStrong | Caption => (11, 13, 700),
                Title => (13, 16, 700),
                Headline => (18, 22, 700),
            }),
            // H6: 9 pt everywhere, and 12 pt for the main instruction
            ClassicEra::W10 => (W10, match role {
                Body | Chip | Row | Button | ButtonMedium | FabMedium | ButtonLarge | ButtonXLarge | Menu | Small | RowDetail | RowNote | Tab | Segment | Navigation => (12, 15, 400),
                Strong | RowStrong => (12, 15, 700),
                Title => (16, 21, 400),
                Headline => (20, 28, 400),
                // w11/01 §1.1
                Caption => (12, 16, 400),
            }),
        };
        TextStyle { faces, size, weight, line, smooth: self.flat() }
    }

    // no source gives them the weight of a title
    fn header_text(&self) -> TextRole {
        TextRole::Body
    }

    fn own_size(&self, size: Size) -> Option<i32> {
        let (value, _) = measures::measures(size)[self.era as usize];
        (value >= 0).then_some(value)
    }

    fn own_color(&self, role: ColorRole) -> Rgb {
        use index::*;
        let w311 = self.era == ClassicEra::W311;
        let i = match role {
            ColorRole::SideBar => return self.side(self.base()),
            ColorRole::Window => if w311 { WINDOW } else { FACE },
            ColorRole::View => WINDOW,
            ColorRole::Text => WINDOW_TEXT,
            ColorRole::TextDim => if self.flat() { GRAY_TEXT } else { WINDOW_TEXT },
            ColorRole::Placeholder | ColorRole::TextDisabled => GRAY_TEXT,
            ColorRole::Link if self.flat() || self.dark => return self.link(&self.table),
            ColorRole::Line if self.flat() => return self.tint(&self.table, win32::SEPARATOR),
            ColorRole::Accent | ColorRole::Link | ColorRole::Selection => HIGHLIGHT,
            ColorRole::OnAccent | ColorRole::OnSelection | ColorRole::OnError => HIGHLIGHT_TEXT,
            ColorRole::Line => if w311 { WINDOW_FRAME } else { SHADOW },
            ColorRole::InverseLink => return self.color(ColorRole::Text),
            ColorRole::Backdrop => return self.color(ColorRole::Window),
            ColorRole::Error => return if !self.flat() && !self.dark { ERROR_DARK } else if self.night(&self.table) { mix(ERROR, 0x00FF_FFFF, 90) } else { ERROR },
            _ => WINDOW_TEXT,
        };
        rgb(self.base()[i])
    }

    fn caption(&self) -> CaptionShape {
        let shape = CAPTIONS[self.era as usize];
        if self.square { CaptionShape { radius: 0, bottom_radius: 0, ..shape } } else { shape }
    }
}
