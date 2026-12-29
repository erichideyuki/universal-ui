// SPDX-License-Identifier: MPL-2.0

//! iOS-like theme of universal-ui, light and dark.
//!
//! The look of Flutter's Cupertino library, drawn by us: its colours, measures
//! and opacities are ported in [`cupertino`] (BSD-3-Clause, notice there and in
//! `ORIGEM.md`), and [`measures`] gives them to the components; its times are in [`motion`]. There is no
//! font, icon or bitmap of another vendor. What that library does not have (a
//! pointer over a control, a window frame, a menu bar...) is ours and tagged.
//!
//! The parts paint inside the rectangle they receive; the exceptions are the
//! shadows and the focus ring that [`Style::reach`] declares.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod cupertino;
pub mod measures;
pub mod motion;
mod paint;
mod squircle;

pub use measures::{ACCENTS, Palette};

use uui_scene::shape::{inset, mix};
use uui_theme::{
    ButtonKind, IconButtonKind,
    CaptionShape, CardKind, Change, ColorRef, ColorRole, Common, Corner, Drawn, Effect, Fade, FieldLabel, GroupTitle, Label, Mark, Metric, Move, Moving,
    Part, Passage, Rect, Rgb, RibbonTabs, Size, State, Style, TabLayout, Target, TextRole, TextStyle, Theme, Token, ToolShape, Tuning, Value, rgb, DrawingInks,
};

use cupertino as c;

/// Entries of the colour table, one for each public `COLOR_*` number up to 30.
const COLORS: usize = 31;

/// The iOS-like theme.
#[derive(Clone, Debug)]
pub struct Ios {
    tune: Tuning,
    dark: bool,
    accent: Rgb,
    /// The palette and the colour table with what the app changed.
    palette: Palette,
    colors: [ColorRef; COLORS],
}

fn color_table(p: &Palette, [selection, on_selection, link]: [Rgb; 3]) -> [ColorRef; COLORS] {
    // indices of the public `COLOR_*` constants
    let table: [Rgb; COLORS] = [
        p.window, p.window, p.window, p.window, p.menu, p.view, p.line, p.text, p.text, p.text, // 0..=9
        p.window, p.window, p.window, selection, on_selection, p.window, p.line, p.text_disabled, p.text, p.text_dim, // 10..=19
        p.view, p.text_dim, p.line, p.text, p.menu, p.row, link, p.window, p.window, selection, p.window, // 20..=30
    ];
    // the conversion swaps red and blue, so it works both ways
    table.map(rgb)
}

impl Default for Ios {
    fn default() -> Ios {
        Ios::new(false, Ios::ACCENT)
    }
}

impl Ios {
    /// The default accent, the system blue.
    pub const ACCENT: Rgb = measures::ACCENT;

    /// The theme in the light or dark scheme with an accent. A system colour
    /// (one of [`ACCENTS`]) takes its value for the scheme; any other is used
    /// as it is.
    pub fn new(dark: bool, accent: Rgb) -> Ios {
        let own = ACCENTS.iter().find(|a| a.1.light.rgb() == accent).map_or(accent, |a| a.1.get(dark).rgb());
        let mut theme = Ios { tune: Tuning::NEW, dark, accent: own, palette: measures::LIGHT, colors: [0; COLORS] };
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

    /// The value the app gave to a colour.
    fn given(&self, role: ColorRole) -> Option<Rgb> {
        match self.tune.get(Token::Color(role)) {
            Some(Value::Color(v)) => Some(v),
            _ => None,
        }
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
            placeholder: self.color(ColorRole::Placeholder),
            line: self.color(ColorRole::Line),
            error: self.color(ColorRole::Error),
            // these follow a colour the app gave
            field: self.given(ColorRole::View).unwrap_or(own.field),
            // a group on a view of the app's takes the background behind both
            nested: self.given(ColorRole::View).map_or(own.nested, |_| self.color(ColorRole::Window)),
            row: self.given(ColorRole::Selection).unwrap_or(own.row),
            // as `applyThemeToAll` of theme.dart: green unless the app has a colour of its own
            switch_on: self.given(ColorRole::Accent).unwrap_or(own.switch_on),
            ..*own
        };
        self.colors = color_table(&self.palette, [ColorRole::Selection, ColorRole::OnSelection, ColorRole::Link].map(|r| self.color(r)));
    }

    /// What is left of a label while its button is held: the whole button fades
    /// to 0.4 (button.dart). The label is told over the window.
    fn held(&self, color: Rgb, state: State) -> Rgb {
        if held(state) { mix(self.palette.window, color, c::PRESSED_OPACITY) } else { color }
    }
}

/// True while the pointer holds a control. What opened a list or a menu shows
/// that it is open, and not a press that lasts as long as the list.
fn held(state: State) -> bool {
    state.has(State::PUSHED) && !state.has(State::OPEN)
}

/// True when a button, a chip or an icon button is on.
fn toggled(state: State) -> bool {
    state.has(State::CHECKED) || state.has(State::OPEN) || state.has(State::SELECTED)
}

impl Theme for Ios {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        paint::draw(self, t, part, r, Fade::rest(state), colors)
    }

    fn content(&self, part: Part, r: Rect, _: State) -> Rect {
        match part {
            // inside the round corners too: a square whose corner is on the arc is 0.3 of the radius from each side
            Part::Common(Common::TabPanel) => inset(r, (self.tune.scale.px(self.corner(Corner::Card)) * 3 + 9) / 10),
            Part::Common(Common::ToolBox) => {
                let k = self.tune.scale;
                [r[0] + k.px(5), r[1], r[2] - k.px(measures::BOX_ARROW), r[3]]
            }
            _ => r, // nothing shifts when pushed
        }
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        let at = |i: usize| colors.get(i).copied().unwrap_or(self.colors[i]);
        let p = self.palette();
        let own = |v: Rgb| rgb(v);
        let accent = self.color(ColorRole::Link);
        let on = self.color(ColorRole::OnAccent);
        let current = state.has(State::SELECTED);
        let color = if state.has(State::DISABLED) {
            at(17)
        } else {
            match part {
                // the names of the groups, the title of a loose toolbar and its cross
                Part::Common(Common::Ribbon { .. } | Common::LooseBar { .. } | Common::LooseClose) => own(p.text_dim),
                // on a light page
                Part::Common(Common::GalleryTile) => rgb(0x001B_1B1B),
                // what is on has the accent
                Part::Common(Common::Tool { .. }) if toggled(state) && !state.has(State::OPEN) => own(accent),
                Part::Common(Common::Tool { .. } | Common::ToolBox) => own(p.text),
                Part::Caption | Part::Common(Common::WindowBack { .. }) => at(if state.has(State::ACTIVE) { 9 } else { 19 }),
                Part::PushButton => own(self.held(if state.has(State::DEFAULT) { on } else { p.text }, state)),
                Part::Common(Common::Button(ButtonKind::Standard | ButtonKind::Outlined)) if !toggled(state) && !state.has(State::DEFAULT) => own(self.held(p.text, state)),
                Part::Common(Common::IconButton(IconButtonKind::Outlined)) if !toggled(state) => own(self.held(p.text, state)),
                Part::Common(Common::Button(kind)) => own(self.held(if paint::is_filled(kind, state) { on } else { accent }, state)),
                Part::Common(Common::Fab) => own(self.held(on, state)),
                Part::Common(Common::IconButton(kind)) => own(self.held(if paint::is_filled_icon(kind, state) { on } else { accent }, state)),
                Part::Common(Common::NavButton) => own(self.held(accent, state)),
                Part::Common(Common::Badge) => own(self.color(ColorRole::OnError)),
                Part::Common(Common::Chip) if toggled(state) => own(accent),
                // a segment that is not the chosen one fades while it is held
                Part::Common(Common::Segment(_) | Common::Tab(_)) if !current => own(self.held(p.text, state)),
                Part::Common(Common::NavigationItem) => own(if current { accent } else { p.inactive }),
                Part::Common(Common::SideItem | Common::RailItem) if current => own(accent),
                Part::Common(Common::CalendarDay) if current => own(on),
                Part::Common(Common::CalendarDay) if state.has(State::DEFAULT) => own(accent),
                Part::Common(Common::ColumnHeader(_)) | Part::GroupBox => own(p.header),
                Part::Common(Common::StatusBar) => own(p.text_dim),
                Part::MenuItem | Part::Common(Common::MenuTitle) | Part::MenuBar | Part::MenuPopup => at(7),
                Part::MenuCheck => own(accent),
                Part::MenuArrow => own(p.text_dim),
                _ => at(8),
            }
        };
        Label { color, emboss: None }
    }

    fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        let square = |v| Some((v, v));
        match part {
            Part::CheckBox => square(self.size(Size::Check)),
            Part::RadioButton => square(self.size(Size::Radio)),
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => square(measures::BUTTON_SIZE),
            Part::DropButton => Some((24, 28)),
            Part::SizeGrip => square(14),
            Part::MenuCheck => square(16),
            Part::MenuArrow => square(12),
            // scroll bars have no arrows
            _ => None,
        }
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        Some(match metric {
            Metric::CaptionHeight => measures::CAPTION.height,
            Metric::CaptionButtonWidth => measures::BUTTON_SIZE,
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

impl Style for Ios {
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
        "iOS"
    }

    fn draws(&self, part: Common) -> bool {
        // a list to choose from is a field here
        match part {
            Common::Mark(mark) => self.slides(mark),
            _ => !part.is_rare() && !matches!(part, Common::SpinButton { .. } | Common::Select { .. } | Common::Combo { .. }),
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

    fn own_color(&self, role: ColorRole) -> Rgb {
        let p = self.own_palette();
        match role {
            ColorRole::Window => p.window,
            ColorRole::View => p.view,
            ColorRole::Text => p.text,
            ColorRole::TextDim => p.text_dim,
            ColorRole::Placeholder => p.placeholder,
            ColorRole::TextDisabled => p.text_disabled,
            ColorRole::Accent => self.accent,
            ColorRole::OnAccent | ColorRole::OnError => measures::ON_ACCENT,
            ColorRole::Line => p.line,
            ColorRole::Error => p.error,
            ColorRole::SideBar => p.side_bar,
            // these follow the role they repeat, also when the app changes it
            ColorRole::Backdrop => self.color(ColorRole::Window),
            ColorRole::Link => self.color(ColorRole::Accent),
            ColorRole::InverseLink => self.color(ColorRole::Link),
            // of text; a chosen row is grey (`Palette::row`)
            ColorRole::Selection => mix(self.color(ColorRole::View), self.color(ColorRole::Accent), c::SELECTION_OPACITY),
            ColorRole::OnSelection => self.color(ColorRole::Text),
            _ => p.text,
        }
    }

    fn moves(&self, change: Change) -> Option<Move> {
        motion::moves(change)
    }

    /// The thumb goes from one segment to the other. In a side bar and in the other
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
            turn: motion::PAGE_TURN,
            bar_pad: [7, 3, 7, 3],
            dock_pad: [8, 3, 8, 8],
            bar_gap: 8,
            separator: [7, 28],
            panel_margin: [8, 4, 8, 8],
            loose_pad: [7, 3, 7, 7],
            loose_ends: 8,
            locked_fills: false,
            ..ToolShape::BASE
        }
    }

    /// No accent in a drawing: what stands out has the colour of its lines.
    fn drawing(&self, part: Common, state: State) -> DrawingInks {
        let line = rgb(self.label(Part::Common(part), state, &[]).color);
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

    /// The card of a pane has no line: it stands out from the grouped background.
    fn pane_line(&self) -> i32 {
        0
    }

    /// A framed list is an inset group (list_section.dart).
    fn list_corner(&self) -> Corner {
        Corner::Card
    }

    /// An inset group has no line.
    fn list_line(&self) -> Option<i32> {
        Some(0)
    }

    /// The secondary label is translucent, and gets darker with the row.
    fn selected_dim(&self) -> Option<Rgb> {
        let own = self.given(ColorRole::TextDim).is_none();
        own.then(|| c::SECONDARY_LABEL.get(self.dark()).over(self.palette.row))
    }

    /// The header of a section: above the group, level with what is in it
    /// (list_section.dart).
    fn group_title(&self) -> GroupTitle {
        GroupTitle::Above { text: TextRole::Small, indent: self.size(Size::CardPad) }
    }

    /// The chevron has the colour of what can be tapped (expansion_tile.dart).
    fn expander_icon(&self, state: State) -> Option<Rgb> {
        Some(self.color(if state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Link }))
    }

    fn spill(&self) -> i32 {
        if self.effect(Effect::Shadow) == 0 { c::FOCUS_RING } else { measures::MENU_SHADOW.0 + measures::MENU_SHADOW.1 }
    }

    fn reach(&self, part: Part) -> i32 {
        use uui_theme::ButtonKind::Elevated;
        let (blur, down, _) = match part {
            Part::MenuPopup | Part::Common(Common::PopupList | Common::Tooltip | Common::Snackbar) => measures::MENU_SHADOW,
            Part::Common(Common::Card(CardKind::Elevated) | Common::Button(Elevated) | Common::Fab) => measures::CARD_SHADOW,
            Part::Common(Common::SliderThumb) => measures::KNOB_SHADOW,
            Part::Common(Common::MovableBar { .. }) => measures::BAR_SHADOW,
            Part::Common(Common::LooseBar { .. } | Common::Gallery { open: true } | Common::Ribbon { over: true }) => measures::MENU_SHADOW,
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
        shadow.max(if ringed { c::FOCUS_RING } else { 0 })
    }

    fn focus_on_label(&self) -> bool {
        false
    }

    /// The icons of a side bar have the accent (Human Interface Guidelines,
    /// Sidebars); those of an inactive window are dim, as on a desktop.
    // the rows of a table are told apart by their lines alone
    fn stripe(&self) -> Option<Rgb> {
        None
    }

    fn side_icon(&self, part: Common, state: State) -> Option<Rgb> {
        Some(self.color(if state.has(State::DISABLED) {
            ColorRole::TextDisabled
        } else if part == Common::RailItem && !state.has(State::SELECTED) {
            // in a rail the colour tells the chosen one
            ColorRole::TextDim
        } else if state.has(State::ACTIVE) || part == Common::RailItem {
            ColorRole::Link
        } else {
            ColorRole::TextDim
        }))
    }

    fn side_text(&self, state: State) -> TextRole {
        if state.has(State::SELECTED) { TextRole::Strong } else { TextRole::Body }
    }

    fn header_text(&self) -> TextRole {
        TextRole::Small
    }

    fn own_side_bar(&self) -> bool {
        true
    }
}
