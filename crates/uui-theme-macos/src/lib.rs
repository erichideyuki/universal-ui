// SPDX-License-Identifier: MPL-2.0

//! macOS-like theme of universal-ui, light and dark.
//!
//! Our own drawing of the general ideas in `docs/temas.md` §2.1 and §3.2:
//! traffic lights on the left, flat grey buttons, capsules, a side bar of its
//! own, no bitmap, font or icon of another vendor. Every number and colour is
//! in [`measures`] and [`motion`], tagged with its origin; `ORIGEM.md` lists what is still to
//! be reviewed.
//!
//! The parts paint inside the rectangle they receive; only menus, dialogs,
//! tooltips, snackbars and elevated cards cast a shadow outside it.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod measures;
pub mod motion;
mod paint;

pub use measures::{ACCENT_DARK, Palette};

use uui_scene::shape::{inset, mix};
use uui_theme::{
    ButtonMeasures, ButtonSize, CaptionShape, CardKind, Change, ColorRef, ColorRole, Common, Corner, Drawn, Effect, FabMeasures, FabSize, Fade, FieldLabel, IconButtonMeasures,
    IconButtonWidth, Joint, Label, Mark, Metric, Move, Moving, Part, Passage, Rect, Rgb, Size, SplitMeasures,
    State, Style,
    RibbonTabs, TabLayout, Target, TextRole, TextStyle, Theme, Token, ToolShape, Tuning, Value, rgb, DrawingInks,
};

/// Entries of the colour table, one for each public `COLOR_*` number up to 30.
const COLORS: usize = 31;

/// The macOS-like theme.
#[derive(Clone, Debug)]
pub struct Macos {
    tune: Tuning,
    dark: bool,
    accent: Rgb,
    /// The palette and the colour table with what the app changed.
    palette: Palette,
    colors: [ColorRef; COLORS],
}

/// Builds the default colour table from the palette, the selection, the text on
/// it and the links.
fn color_table(p: &Palette, [selection, on_selection, link]: [Rgb; 3]) -> [ColorRef; COLORS] {
    // indices of the public `COLOR_*` constants
    let table: [Rgb; COLORS] = [
        p.window, p.window, p.window, p.window, p.menu, p.view, p.border, p.text, p.text, p.title_text, // 0..=9
        p.window, p.window, p.window, selection, on_selection, p.window, p.border, p.text_disabled, p.text, p.text_dim, // 10..=19
        p.view, p.border, p.line, p.text, p.menu, p.button, link, p.window, p.window, selection, p.window, // 20..=30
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
        let mut theme = Macos { tune: Tuning::NEW, dark, accent, palette: measures::LIGHT, colors: [0; COLORS] };
        theme.refresh();
        theme
    }

    /// The palette of the scheme, with what the app changed.
    pub fn palette(&self) -> &Palette {
        &self.palette
    }

    fn own_palette(&self) -> &'static Palette {
        if self.dark { &measures::DARK } else { &measures::LIGHT }
    }

    /// Builds again what is kept ready for painting.
    fn refresh(&mut self) {
        let own = self.own_palette();
        let text = self.color(ColorRole::Text);
        self.palette = Palette {
            window: self.color(ColorRole::Window),
            view: self.color(ColorRole::View),
            side_bar: self.color(ColorRole::SideBar),
            text,
            text_dim: self.color(ColorRole::TextDim),
            text_disabled: self.color(ColorRole::TextDisabled),
            title_text: if text == own.text { own.title_text } else { text },
            line: self.color(ColorRole::Line),
            error: self.color(ColorRole::Error),
            ..*own
        };
        self.colors = color_table(&self.palette, [ColorRole::Selection, ColorRole::OnSelection, ColorRole::Link].map(|r| self.color(r)));
    }
}

/// Relative luminance of a colour, 0 to 65535: the curve of sRGB as a cubic.
fn luminance(c: Rgb) -> u32 {
    let line = |shift: u32| {
        let v = u64::from(c >> shift & 0xFF);
        (13 * v * 65025 + 682 * v * v * 255 + 305 * v * v * v) / 253_013
    };
    ((2126 * line(16) + 7152 * line(8) + 722 * line(0)) / 10_000) as u32
}

/// The accent as text on `back`: moved towards the colour of the text until it
/// reads, at 4.5 to 1. The accents of both schemes are too close to the window.
fn readable(accent: Rgb, text: Rgb, back: Rgb) -> Rgb {
    let reads = |c: Rgb| {
        // 3277 is the 0.05 of the formula of contrast
        let (a, b) = (luminance(c) + 3277, luminance(back) + 3277);
        a.max(b) * 2 >= a.min(b) * 9
    };
    (0..=255).step_by(5).map(|share| mix(accent, text, share)).find(|c| reads(*c)).unwrap_or(text)
}

/// True for the states that paint a menu item with the accent. An item that is
/// only open (a menu-bar title) gets the grey layer instead.
fn highlighted(state: State) -> bool {
    (state.has(State::HOT) || state.has(State::SELECTED)) && !state.has(State::OPEN) && !state.has(State::DISABLED)
}

/// True for a selected row painted with the accent. The others are a quiet grey.
fn emphasized(state: State) -> bool {
    state.has(State::SELECTED) && state.has(State::EMPHASIZED) && !state.has(State::DISABLED)
}

/// The half of a split button is painted and labelled as the button it is a piece of.
fn whole(part: Part) -> Part {
    match part {
        Part::Common(Common::JoinedButton { kind, .. }) => Part::Common(Common::Button(kind)),
        part => part,
    }
}

impl Theme for Macos {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        paint::draw(self, t, part, r, Fade::rest(state), colors)
    }

    fn content(&self, part: Part, r: Rect, _: State) -> Rect {
        match part {
            // inside the round corners too: a square whose corner is on the arc is 0.3 of the radius from each side
            Part::Common(Common::TabPanel) => inset(r, self.tune.scale.stroke(1) + (self.tune.scale.px(self.corner(Corner::Card)) * 3 + 9) / 10),
            Part::Common(Common::ToolBox) => {
                let k = self.tune.scale;
                [r[0] + k.px(5), r[1], r[2] - k.px(measures::BOX_ARROW), r[3]]
            }
            _ => r, // nothing shifts when pushed
        }
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        let c = |i: usize| colors.get(i).copied().unwrap_or(self.colors[i]);
        let p = self.palette();
        let own = |v: Rgb| rgb(v);
        let on = own(self.color(ColorRole::OnAccent));
        let part = whole(part);
        let active = state.has(State::ACTIVE);
        let selected = state.has(State::SELECTED);
        let color = if state.has(State::DISABLED) {
            c(17)
        } else {
            match part {
                // the names of the groups, the title of a loose toolbar and its cross
                Part::Common(Common::Ribbon { .. } | Common::LooseBar { .. } | Common::LooseClose) => own(p.text_dim),
                // on a light page
                Part::Common(Common::GalleryTile) => rgb(0x001B_1B1B),
                // what is on has the accent
                Part::Common(Common::Tool { .. }) if state.has(State::CHECKED) || selected => own(self.color(ColorRole::Link)),
                Part::Caption | Part::Common(Common::WindowBack { .. }) => c(if active { 9 } else { 19 }),
                Part::PushButton if state.has(State::DEFAULT) => on,
                Part::Common(Common::Button(kind)) => paint::button_label(self, kind, state, c(18)),
                Part::Common(Common::Fab | Common::Badge) => on,
                Part::Common(Common::IconButton(kind)) => match kind {
                    uui_theme::IconButtonKind::Filled => on,
                    uui_theme::IconButtonKind::Standard => own(p.tool_icon),
                    uui_theme::IconButtonKind::Tonal => own(self.color(ColorRole::Link)),
                    _ => c(18),
                },
                Part::MenuItem if highlighted(state) => c(14),
                Part::MenuItem | Part::Common(Common::MenuTitle) | Part::MenuBar | Part::MenuPopup => c(7),
                Part::MenuCheck | Part::MenuArrow if highlighted(state) => c(14),
                Part::Common(Common::ListRow) if emphasized(state) => c(14),
                Part::Common(Common::Chip) if selected || state.has(State::CHECKED) => own(self.color(ColorRole::Link)),
                Part::Common(Common::SideItem | Common::RailItem | Common::NavigationItem) if selected => own(self.color(ColorRole::Link)),
                Part::Common(Common::CalendarDay) if selected => on,
                Part::Common(Common::CalendarDay) if state.has(State::DEFAULT) => own(self.color(ColorRole::Link)),
                Part::Common(Common::ColumnHeader(_) | Common::StatusBar) => own(p.text_dim),
                Part::PushButton => c(18),
                _ => c(8),
            }
        };
        Label { color, emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let square = |v| Some((v, v));
        match part {
            Part::CheckBox => square(self.size(Size::Check)),
            Part::RadioButton => square(self.size(Size::Radio)),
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
            Metric::MenuHeight => self.size(Size::MenuBar),
            Metric::ScrollWidth | Metric::ScrollHeight => self.size(Size::ScrollBar),
            Metric::FieldInset => 1,
            _ => return None,
        })
    }

    fn default_colors(&self) -> &[ColorRef] {
        &self.colors
    }
}

impl Style for Macos {
    fn tuning(&self) -> &Tuning {
        &self.tune
    }

    fn tuning_mut(&mut self) -> &mut Tuning {
        &mut self.tune
    }

    fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        let done = Token::parse(name).is_some_and(|t| self.tune.set(t, value));
        self.refresh();
        done
    }

    fn own_corner(&self, corner: Corner) -> i32 {
        measures::corner(corner)
    }

    fn own_effect(&self, effect: Effect) -> i32 {
        i32::from(effect != Effect::Ripple)
    }

    fn name(&self) -> &'static str {
        "macOS"
    }

    fn draws(&self, part: Common) -> bool {
        match part {
            Common::Mark(mark) => self.slides(mark),
            // one button with a line in it, and not two of them
            Common::JoinedButton { joint, .. } => joint == Joint::Split,
            _ => !part.is_rare() && !matches!(part, Common::SpinButton { .. } | Common::Select { .. } | Common::Combo { .. } | Common::ListFrame),
        }
    }

    fn dark(&self) -> bool {
        self.dark
    }

    fn own_text(&self, role: TextRole) -> TextStyle {
        let (size, weight, line) = measures::font(role);
        TextStyle { faces: measures::FACES, size, weight, line, smooth: true }
    }

    fn own_size(&self, size: Size) -> Option<i32> {
        measures::size(size)
    }

    fn button(&self, size: Option<ButtonSize>) -> ButtonMeasures {
        let own = [Size::Button, Size::ButtonPad, Size::ButtonIcon, Size::ButtonGap].map(|s| self.size(s));
        let (height, pad, icon) = measures::BUTTONS[size.unwrap_or(ButtonSize::Small) as usize];
        // what the app changed in the usual one goes to the others in the same proportion
        let (h, p, i) = measures::BUTTONS[ButtonSize::Small as usize];
        ButtonMeasures { height: height * own[0] / h, pad: pad * own[1] / p, icon: icon * own[2] / i, gap: own[3], text: TextRole::Button }
    }

    fn icon_button(&self, size: Option<ButtonSize>, width: IconButtonWidth) -> IconButtonMeasures {
        let own = [Size::IconButton, Size::IconButtonWidth, Size::IconButtonIcon].map(|s| self.size(s));
        let ((side, icon), (d, i)) = (measures::ICON_BUTTONS[size.unwrap_or(ButtonSize::Small) as usize], measures::ICON_BUTTONS[ButtonSize::Small as usize]);
        // a circle, or a capsule on its side; never one that stands
        let wide = if width as usize == 2 { side * 3 / 2 } else { side };
        IconButtonMeasures { height: side * own[0] / d, width: wide * own[1] / d, icon: icon * own[2] / i }
    }

    fn split(&self, size: Option<ButtonSize>) -> SplitMeasures {
        let (m, (mark, pad)) = (self.button(size), measures::SPLIT);
        SplitMeasures { lead: [m.pad; 2], gap: 0, pad, mark, off: 0 }
    }

    fn fab(&self, size: FabSize) -> FabMeasures {
        let ((side, icon, pad), own) = (measures::FABS[size as usize], self.size(Size::Fab));
        let to = |v: i32| v * own / measures::FABS[0].0;
        FabMeasures { side: to(side), icon: to(icon), pad: to(pad), gap: self.size(Size::ButtonGap), text: TextRole::Button }
    }

    fn own_color(&self, role: ColorRole) -> Rgb {
        let p = self.own_palette();
        match role {
            ColorRole::Window => p.window,
            ColorRole::View => p.view,
            ColorRole::Text => p.text,
            ColorRole::TextDim => p.text_dim,
            // these follow the role they repeat, also when the app changes it
            ColorRole::Placeholder => self.color(ColorRole::TextDim),
            ColorRole::InverseLink => self.color(ColorRole::Text),
            ColorRole::Backdrop => self.color(ColorRole::Window),
            ColorRole::TextDisabled => p.text_disabled,
            ColorRole::Accent => self.accent,
            ColorRole::Selection => self.color(ColorRole::Accent),
            ColorRole::Link => readable(self.color(ColorRole::Accent), self.color(ColorRole::Text), self.color(ColorRole::Window)),
            ColorRole::OnAccent | ColorRole::OnError => measures::ON_ACCENT,
            ColorRole::OnSelection => self.color(ColorRole::OnAccent),
            ColorRole::Line => p.line,
            ColorRole::Error => p.error,
            ColorRole::SideBar => p.side_bar,
            _ => p.text,
        }
    }

    fn moves(&self, change: Change) -> Option<Move> {
        motion::moves(change)
    }

    /// The pill goes from one segment to the other. In a side bar and in the other
    /// bars the mark is at its place at once.
    fn slides(&self, mark: Mark) -> bool {
        mark == Mark::Segment
    }

    fn passage(&self, part: Part, on: bool) -> Passage {
        motion::passage(part, on)
    }

    fn draw_moving(&self, t: &mut dyn Target, part: Part, r: Rect, moving: &Moving<'_>) {
        paint::draw(self, t, part, r, moving.fade, &self.colors);
    }

    fn tools(&self) -> ToolShape {
        ToolShape {
            tabs: RibbonTabs::Alone,
            turn: motion::CROSSFADE_TURN,
            bar_pad: [4, 2, 4, 2],
            dock_pad: [8, 3, 8, 7],
            bar_gap: 6,
            separator: [7, 14],
            loose_pad: [5, 1, 5, 5],
            loose_ends: 5,
            locked_fills: false,
            groups_in_menu: true,
            ..ToolShape::BASE
        }
    }

    /// No accent in a drawing: what stands out has the colour of its lines. Those of a tool at rest are grey.
    fn drawing(&self, part: Common, state: State) -> DrawingInks {
        let line = if state.has(State::DISABLED) {
            self.color(ColorRole::TextDisabled)
        } else if state.has(State::CHECKED) || state.has(State::SELECTED) {
            self.color(ColorRole::Link)
        } else if matches!(part, Common::Tool { .. }) {
            self.palette.tool_icon
        } else {
            self.color(ColorRole::Text)
        };
        DrawingInks { line, accent: line, fill: Some(mix(self.color(ColorRole::View), line, 97)), paper: None, bright: None }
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

    fn spill(&self) -> i32 {
        // the focus ring and the shadows leave the rectangle
        if self.effect(Effect::Shadow) == 0 { measures::FOCUS_RING } else { measures::DIALOG_SHADOW.0 + measures::DIALOG_SHADOW.1 }
    }

    fn reach(&self, part: Part) -> i32 {
        let part = whole(part);
        let (blur, down, _) = match part {
            Part::MenuPopup | Part::Common(Common::PopupList) => measures::MENU_SHADOW,
            Part::Common(Common::Dialog { .. }) => measures::DIALOG_SHADOW,
            Part::Common(Common::Card(CardKind::Elevated) | Common::Tooltip | Common::Snackbar) => measures::CARD_SHADOW,
            Part::Common(Common::Button(uui_theme::ButtonKind::Elevated)) => measures::BUTTON_SHADOW,
            Part::Common(Common::MovableBar { .. }) => measures::BAR_SHADOW,
            Part::Common(Common::LooseBar { .. }) => measures::LOOSE_SHADOW,
            Part::Common(Common::Gallery { open: true } | Common::Ribbon { over: true }) => measures::MENU_SHADOW,
            _ => (0, 0, 0),
        };
        let shadow = if self.effect(Effect::Shadow) == 0 { 0 } else { blur + down };
        // what has the focus ring around it and not inside
        let ringed = matches!(
            part,
            Part::PushButton
                | Part::CheckBox
                | Part::RadioButton
                | Part::FieldFrame
                | Part::Common(
                    Common::Button(_)
                        | Common::IconButton(_)
                        | Common::Fab
                        | Common::Switch { .. }
                        | Common::SliderThumb
                        | Common::Field { .. }
                        | Common::Chip
                        | Common::Segment(_)
                        | Common::Tab(_)
                        | Common::Card(_)
                        | Common::NavButton
                        | Common::Breadcrumb
                        | Common::Tool { .. }
                        | Common::ToolBox
                        | Common::LooseClose
                        | Common::GalleryTile
                )
        );
        shadow.max(if ringed { measures::FOCUS_RING } else { 0 })
    }

    fn focus_on_label(&self) -> bool {
        false
    }

    fn side_icon(&self, part: Common, state: State) -> Option<Rgb> {
        Some(self.color(if state.has(State::DISABLED) {
            ColorRole::TextDisabled
        } else if part == Common::RailItem && !state.has(State::SELECTED) {
            // in a rail the colour tells the chosen one
            ColorRole::TextDim
        } else if state.has(State::ACTIVE) || part == Common::RailItem {
            ColorRole::Accent
        } else {
            ColorRole::TextDim
        }))
    }

    fn side_text(&self, state: State) -> TextRole {
        if state.has(State::SELECTED) { TextRole::Strong } else { TextRole::Body }
    }

    fn own_side_bar(&self) -> bool {
        true
    }
}
