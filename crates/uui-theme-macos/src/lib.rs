// SPDX-License-Identifier: MPL-2.0

//! macOS-like theme of universal-ui, light and dark.
//!
//! Our own drawing of the general ideas in `docs/temas.md` §2.1 and §3.2:
//! traffic lights on the left, flat grey buttons, capsules, a side bar of its
//! own, no bitmap, font or icon of another vendor. Every number and colour is
//! in [`measures`], tagged with its origin; `ORIGEM.md` lists what is still to
//! be reviewed.
//!
//! The parts paint inside the rectangle they receive; only menus, dialogs,
//! tooltips, snackbars and elevated cards cast a shadow outside it.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod measures;
mod paint;

pub use measures::{ACCENT_DARK, Palette};

use uui_theme::{
    CaptionShape, ColorRef, ColorRole, Common, Drawn, FieldLabel, Label, Metric, Part, Rect, Rgb, Size, State, Style,
    TabLayout, Target, TextRole, TextStyle, Theme, rgb,
};

/// Entries of the colour table, one for each public `COLOR_*` number up to 30.
const COLORS: usize = 31;

/// The macOS-like theme.
#[derive(Clone, Debug)]
pub struct Macos {
    dark: bool,
    accent: Rgb,
    colors: [ColorRef; COLORS],
}

/// Builds the default colour table from the palette.
fn color_table(p: &Palette, accent: Rgb) -> [ColorRef; COLORS] {
    // indices of the public `COLOR_*` constants
    let table: [Rgb; COLORS] = [
        p.window, p.window, p.window, p.window, p.menu, p.view, p.border, p.text, p.text, p.title_text, // 0..=9
        p.window, p.window, p.window, accent, measures::ON_ACCENT, p.window, p.border, p.text_disabled, p.text, p.text_dim, // 10..=19
        p.view, p.border, p.line, p.text, p.menu, p.button, accent, p.window, p.window, accent, p.window, // 20..=30
    ];
    let mut out = [0; COLORS];
    for (o, c) in out.iter_mut().zip(table) {
        *o = rgb(c); // the conversion swaps red and blue, so it works both ways
    }
    out
}

impl Default for Macos {
    fn default() -> Macos {
        Macos::new(false, Macos::ACCENT)
    }
}

impl Macos {
    /// The default accent.
    pub const ACCENT: Rgb = measures::ACCENT;

    /// The theme in the light or dark scheme with an accent. The mockup uses
    /// [`ACCENT_DARK`] as the accent of the dark scheme.
    pub fn new(dark: bool, accent: Rgb) -> Macos {
        let palette = if dark { &measures::DARK } else { &measures::LIGHT };
        Macos { dark, accent, colors: color_table(palette, accent) }
    }

    /// The palette of the scheme.
    pub fn palette(&self) -> &'static Palette {
        if self.dark { &measures::DARK } else { &measures::LIGHT }
    }
}

/// True for the states that paint a menu item with the accent. An item that is
/// only open (a menu-bar title) gets the grey layer instead.
fn highlighted(state: State) -> bool {
    (state.has(State::HOT) || state.has(State::SELECTED)) && !state.has(State::OPEN) && !state.has(State::DISABLED)
}

impl Theme for Macos {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        paint::draw(self, t, part, r, state, colors)
    }

    fn content(&self, _: Part, r: Rect, _: State) -> Rect {
        r // nothing shifts when pushed
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        let c = |i: usize| colors.get(i).copied().unwrap_or(self.colors[i]);
        let p = self.palette();
        let own = |v: Rgb| rgb(v);
        let on = own(measures::ON_ACCENT);
        let active = state.has(State::ACTIVE);
        let selected = state.has(State::SELECTED);
        let color = if state.has(State::DISABLED) {
            c(17)
        } else {
            match part {
                Part::Caption | Part::Common(Common::WindowBack { .. }) => c(if active { 9 } else { 19 }),
                Part::PushButton if state.has(State::DEFAULT) => on,
                Part::Common(Common::Button(kind)) => paint::button_label(self, kind, state, c(18)),
                Part::Common(Common::Fab | Common::Badge) => on,
                Part::Common(Common::IconButton(kind)) => match kind {
                    uui_theme::IconButtonKind::Filled => on,
                    uui_theme::IconButtonKind::Standard => own(p.tool_icon),
                    _ => c(18),
                },
                Part::MenuItem if highlighted(state) => c(14),
                Part::MenuItem | Part::Common(Common::MenuTitle) | Part::MenuBar | Part::MenuPopup => c(7),
                Part::MenuCheck | Part::MenuArrow if highlighted(state) => c(14),
                Part::Common(Common::ListRow) if selected => c(14),
                Part::Common(Common::CalendarDay) if selected => on,
                Part::Common(Common::CalendarDay) if state.has(State::DEFAULT) => own(self.accent),
                Part::Common(Common::ColumnHeader | Common::StatusBar) => own(p.text_dim),
                Part::PushButton => c(18),
                _ => c(8),
            }
        };
        Label { color, emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let square = |v| Some((v, v));
        match part {
            Part::CheckBox | Part::RadioButton => square(measures::size(Size::Check)),
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => square(measures::LIGHT_SIZE),
            Part::DropButton => Some((18, 22)),
            Part::SizeGrip => square(14),
            Part::MenuCheck => square(12),
            Part::MenuArrow => square(10),
            // scroll bars have no arrows
            _ => None,
        }
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        Some(match metric {
            Metric::CaptionHeight => measures::TITLE_BAR,
            Metric::CaptionButtonWidth => measures::LIGHT_SIZE,
            Metric::SizingBorder | Metric::FixedBorder => measures::CAPTION.border,
            Metric::MenuHeight => measures::size(Size::MenuBar),
            Metric::ScrollWidth | Metric::ScrollHeight => measures::size(Size::ScrollBar),
            Metric::FieldInset => 1,
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        &self.colors
    }
}

impl Style for Macos {
    fn draws(&self, part: Common) -> bool {
        part != Common::PopupList
    }

    fn name(&self) -> &'static str {
        "macOS"
    }

    fn dark(&self) -> bool {
        self.dark
    }

    fn text(&self, role: TextRole) -> TextStyle {
        let (size, weight, line) = measures::font(role);
        TextStyle { faces: measures::FACES, size, weight, line, smooth: true }
    }

    fn size(&self, size: Size) -> i32 {
        measures::size(size)
    }

    fn color(&self, role: ColorRole) -> Rgb {
        let p = self.palette();
        match role {
            ColorRole::Window => p.window,
            ColorRole::View => p.view,
            ColorRole::Text => p.text,
            ColorRole::TextDim | ColorRole::Placeholder => p.text_dim,
            ColorRole::TextDisabled => p.text_disabled,
            ColorRole::Accent | ColorRole::Link | ColorRole::Selection => self.accent,
            ColorRole::OnAccent | ColorRole::OnSelection | ColorRole::OnError => measures::ON_ACCENT,
            ColorRole::Line => p.line,
            ColorRole::Error => p.error,
            ColorRole::SideBar => p.side_bar,
            _ => p.text,
        }
    }

    fn caption(&self) -> CaptionShape {
        measures::CAPTION
    }

    fn field_label(&self) -> FieldLabel {
        FieldLabel::Above
    }

    fn tabs(&self) -> TabLayout {
        TabLayout::Segmented
    }

    fn focus_on_label(&self) -> bool {
        false
    }

    fn own_side_bar(&self) -> bool {
        true
    }
}
