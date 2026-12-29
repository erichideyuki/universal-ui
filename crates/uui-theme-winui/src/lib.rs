// SPDX-License-Identifier: MPL-2.0 AND MIT
//
// Which colour each state takes is ported from WinUI 3
// (github.com/microsoft/microsoft-ui-xaml, tag winui3/release/2.7.2, commit
// 1b5b1a0ccc05ce5c8b5931dc303666975b57f498),
// Copyright (c) Microsoft Corporation. All rights reserved. MIT License: the
// whole text is in `resources.rs` and in `ORIGEM.md`.

//! WinUI 3 theme of universal-ui, light and dark.
//!
//! The colours, the measures and the states are those of
//! github.com/microsoft/microsoft-ui-xaml (MIT): [`resources`] has the colour
//! table and [`measures`] every number, each with the file it came from. The
//! drawing is ours, over the shapes of `uui-scene`, and so is every glyph: the
//! icon fonts of Windows are not free. The window frame is the Windows 11 one
//! as the bridge measured it. `ORIGEM.md` lists the sources and our choices.
//!
//! What is translucent in WinUI is painted translucent, so a control is right
//! on the window, on a pane or on a dialog. The window itself is the solid
//! colour WinUI uses where there is no mica.
//!
//! Parts paint inside the rectangle they receive, but for the focus rectangle
//! around a control and the shadow of what floats.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod measures;
pub mod motion;
mod paint;
pub mod resources;

use uui_scene::shape::{inset, mix};
use uui_theme::{
    ButtonSize, SplitLine, SplitMeasures,
    ButtonKind, CaptionShape, CardKind, Change, ColorRef, ColorRole, Common, Corner, Drawn, Effect, Fade, Glass, GroupTitle, IconButtonKind, Label, Mark, Metric, Move, Moving, Part, Passage, Rect, Rgb, Size,
    RibbonTabs, State, Style, Target, TextRole, TextStyle, Theme, Token, ToolShape, Tuning, Value, rgb,
};

use measures::Shades;
use resources::{Argb, Resources};

/// The default accent, that of Windows.
pub const ACCENT: Rgb = measures::ACCENT;

/// Entries of the colour table, one for each public `COLOR_*` number up to 30.
const COLORS: usize = 31;

/// The WinUI 3 theme.
#[derive(Clone, Debug)]
pub struct WinUi {
    tune: Tuning,
    dark: bool,
    accent: Rgb,
    /// What follows is kept ready for painting, with what the app changed.
    res: Resources,
    marks: Accents,
    colors: [ColorRef; COLORS],
}

/// The accent in its three states, as a fill and as a text.
#[derive(Clone, Copy, Debug)]
struct Accents {
    fill: [Argb; 3],
    text: [Rgb; 3],
}

const fn solid(c: Rgb) -> Argb {
    0xFF00_0000 | c
}

/// What `c` gives over `under`.
const fn over(under: Rgb, c: Argb) -> Rgb {
    mix(under, c & 0xFF_FFFF, (c >> 24) as u8)
}

/// `c` at `alpha`.
const fn at(c: Rgb, alpha: u8) -> Argb {
    (alpha as u32) << 24 | c
}

/// The state a button is drawn in. While its list or menu is open it is not
/// pressed: `Opened` changes nothing of the face of a `ComboBox`, and an
/// `AppBarButton` with its menu open has the look of the pointer and the text of
/// the rest [ComboBox] [AppBarButton].
fn settled(part: Part, state: State) -> State {
    let button = matches!(
        part,
        Part::PushButton
            | Part::Common(
                Common::Button(_) | Common::IconButton(_) | Common::NavButton | Common::Chip | Common::Select { .. } | Common::BreadcrumbSegment
            )
    );
    if button && state.has(State::OPEN) { state.without(State::PUSHED) } else { state }
}

/// Which of three looks a state has: at rest, under the pointer, pressed.
fn look(state: State) -> usize {
    if state.has(State::PUSHED) { 2 } else { usize::from(state.has(State::HOT)) }
}

impl Default for WinUi {
    fn default() -> WinUi {
        WinUi::new(false, ACCENT)
    }
}

impl WinUi {
    /// The theme in the light or dark scheme. `accent` is the accent of the
    /// system, from which its shades are made: a button takes a darker one in
    /// the light scheme and a lighter one in the dark scheme.
    pub fn new(dark: bool, accent: Rgb) -> WinUi {
        let res = if dark { resources::DARK } else { resources::LIGHT };
        let mut theme = WinUi { tune: Tuning::NEW, dark, accent, res, marks: Accents { fill: [0; 3], text: [0; 3] }, colors: [0; COLORS] };
        theme.refresh();
        theme
    }

    /// The colours of the scheme, with what the app changed.
    pub fn resources(&self) -> &Resources {
        &self.res
    }

    /// The shades of the accent.
    pub fn shades(&self) -> Shades {
        measures::shades(self.accent)
    }

    fn own_resources(&self) -> &'static Resources {
        if self.dark { &resources::DARK } else { &resources::LIGHT }
    }

    fn tuned(&self, role: ColorRole) -> Option<Rgb> {
        match self.tune.get(Token::Color(role)) {
            Some(Value::Color(c)) => Some(c),
            _ => None,
        }
    }

    /// The face of menus and tooltips.
    fn flyout(&self) -> Argb {
        if self.dark { resources::FLYOUT.1 } else { resources::FLYOUT.0 }
    }

    /// The accent as text: the shades of `AccentTextFillColor*`. An accent the
    /// app chose is the fill itself, and the text goes one step further.
    fn accent_text(&self) -> [Rgb; 3] {
        let s = match self.tuned(ColorRole::Accent) {
            None => self.shades(),
            Some(c) => {
                let s = measures::shades(c);
                Shades { dark1: c, dark2: s.dark1, dark3: s.dark2, light2: c, light3: s.light1, ..s }
            }
        };
        if self.dark { [s.light3, s.light3, s.light2] } else { [s.dark2, s.dark3, s.dark1] }
    }

    /// Builds again what is kept ready for painting.
    fn refresh(&mut self) {
        let mut res = *self.own_resources();
        for (role, colour) in [
            (ColorRole::Text, &mut res.text),
            (ColorRole::TextDim, &mut res.text_secondary),
            (ColorRole::TextDisabled, &mut res.text_disabled),
            (ColorRole::OnAccent, &mut res.on_accent),
            (ColorRole::Window, &mut res.base),
            (ColorRole::Error, &mut res.critical),
        ] {
            if let Some(c) = self.tuned(role) {
                *colour = solid(c);
            }
        }
        self.res = res;
        let mut text = self.accent_text();
        if let Some(c) = self.tuned(ColorRole::Link) {
            text = [c; 3];
        }
        let fill = self.color(ColorRole::Accent);
        self.marks = Accents { fill: [solid(fill), at(fill, measures::ACCENT_HOT), at(fill, measures::ACCENT_PUSHED)], text };
        let [window, view, ink, off] = [ColorRole::Window, ColorRole::View, ColorRole::Text, ColorRole::TextDisabled].map(|r| self.color(r));
        let menu = self.flyout() & 0xFF_FFFF;
        let (light, shade) = (over(window, at(0xFF_FFFF, if self.dark { 24 } else { 255 })), over(window, at(0, 41)));
        let border = over(window, res.strong_stroke);
        let quiet = over(window, res.text_tertiary);
        let table: [Rgb; COLORS] = [
            window, window, window, window, menu, view, border, ink, ink, ink, // 0..=9
            window, window, window, self.color(ColorRole::Selection), self.color(ColorRole::OnSelection), window, shade, off, ink, quiet, // 10..=19
            light, border, window, ink, menu, window, text[0], window, window, menu, window, // 20..=30
        ];
        for (o, c) in self.colors.iter_mut().zip(table) {
            *o = rgb(c); // the conversion swaps red and blue, so it works both ways
        }
    }

    /// The radius of a card inside a page. The token of the cards is the one of
    /// the panes, twice as round, unless the app changes it.
    fn page_radius(&self) -> i32 {
        match self.tune.get(Token::Corner(Corner::Card)) {
            Some(Value::Px(v)) => v,
            _ => measures::CONTROL_RADIUS,
        }
    }

    /// Whether the face of this part is the accent.
    fn accented(part: Part, state: State) -> bool {
        let on = state.has(State::CHECKED) || state.has(State::SELECTED);
        match part {
            Part::PushButton => state.has(State::DEFAULT) || state.has(State::CHECKED),
            Part::Common(common) => match common {
                Common::Button(ButtonKind::Filled) | Common::IconButton(IconButtonKind::Filled) | Common::Fab | Common::Badge => true,
                Common::Button(ButtonKind::Text) => false,
                Common::Button(_) => on || state.has(State::DEFAULT),
                Common::IconButton(_) => on,
                Common::CalendarDay => state.has(State::DEFAULT),
                _ => false,
            },
            _ => false,
        }
    }
}

impl Theme for WinUi {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn {
        paint::draw(self, t, part, r, &Fade::rest(state), colors)
    }

    fn content(&self, part: Part, r: Rect, _: State) -> Rect {
        match part {
            // inside the round corners too: a square whose corner is on the arc is 0.3 of the radius from each side
            Part::Common(Common::TabPanel) => inset(r, self.tune.scale.stroke(1) + (self.tune.scale.px(self.corner(Corner::Card)) * 3 + 9) / 10),
            Part::Common(Common::ToolBox) => {
                let k = self.tune.scale;
                [r[0] + k.px(5), r[1], r[2] - k.px(paint::tools::BOX_ARROW), r[3]]
            }
            _ => r, // nothing shifts when pressed
        }
    }

    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label {
        let state = settled(part, state);
        let c = |i: usize| colors.get(i).copied().unwrap_or(self.colors[i]);
        let base = self.res.base & 0xFF_FFFF;
        let on_base = |v: Argb| rgb(over(base, v));
        let (pushed, selected) = (state.has(State::PUSHED), state.has(State::SELECTED));
        let active = state.has(State::ACTIVE);
        let color = if WinUi::accented(part, state) {
            let (face, ink) = if state.has(State::DISABLED) {
                (self.res.accent_disabled, self.res.on_accent_disabled)
            } else if pushed {
                // the day of today keeps its text [CalendarViewBaseItemChrome.cpp]
                let whole = self.tuned(ColorRole::OnAccent).is_some() || part == Part::Common(Common::CalendarDay);
                let ink = if whole { self.res.on_accent } else { self.res.on_accent_secondary };
                (self.marks.fill[2], ink)
            } else {
                (self.marks.fill[0], self.res.on_accent)
            };
            rgb(over(over(base, face), ink))
        } else if state.has(State::DISABLED) {
            c(17)
        } else {
            let secondary = rgb(self.color(ColorRole::TextDim));
            // text with no face of its own, which fades instead
            let bare = |rest| if pushed { on_base(self.res.text_tertiary) } else if state.has(State::HOT) { secondary } else { rest };
            match part {
                // the names of the groups, the title of a loose toolbar and its cross
                Part::Common(Common::Ribbon { .. } | Common::LooseBar { .. } | Common::LooseClose) => secondary,
                // on a light page
                Part::Common(Common::GalleryTile) => rgb(0x001B_1B1B),
                Part::Caption | Part::Common(Common::WindowBack { .. }) => c(if active { 9 } else { 19 }),
                Part::PushButton => if pushed { secondary } else { c(18) },
                Part::MenuArrow if pushed => on_base(self.res.text_tertiary),
                Part::MenuArrow | Part::DropButton => secondary,
                Part::MenuItem | Part::MenuCheck | Part::MenuBar | Part::MenuPopup => c(7),
                Part::Common(common) => match common {
                    Common::Button(ButtonKind::Text | ButtonKind::Elevated) => rgb(self.marks.text[look(state)]),
                    Common::Button(_) | Common::IconButton(_) | Common::Chip | Common::NavButton => if pushed { secondary } else { c(18) },
                    Common::MenuTitle => c(7),
                    Common::SideItem | Common::RailItem | Common::NavigationItem if pushed => secondary,
                    Common::Select { .. } => if pushed { secondary } else { c(18) },
                    Common::Tab(_) if selected => c(8),
                    Common::Tab(_) => if pushed { on_base(self.res.text_tertiary) } else { secondary },
                    // the selected one goes no further than under the pointer
                    Common::Segment(_) if selected && pushed => secondary,
                    Common::Segment(_) | Common::BreadcrumbSegment => bare(c(8)),
                    Common::ColumnHeader(_) | Common::StatusBar | Common::TreeToggle | Common::SpinButton { .. } => secondary,
                    Common::CalendarDay if selected => rgb(self.marks.text[if pushed { 2 } else { 0 }]),
                    Common::CalendarDay if pushed => secondary,
                    _ => c(8),
                },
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
            Part::CaptionButton(_) | Part::Common(Common::CaptionButton(..)) => Some((measures::CAPTION.width, measures::CAPTION.button_height)),
            // the glyph of 12, with 14 to the border, in the middle [ComboBox]
            Part::DropButton => Some((36, 28)),
            Part::SizeGrip => square(12),
            Part::Common(Common::Mark(Mark::RibbonTab)) => Some((measures::PILL.1, measures::PILL.0)),
            Part::MenuCheck | Part::MenuArrow => square(12),
            // the arrows of the original show only in the expanded bar
            _ => None,
        }
    }

    fn metric(&self, metric: Metric) -> Option<i32> {
        Some(match metric {
            Metric::CaptionHeight => measures::CAPTION.height,
            Metric::CaptionButtonWidth => measures::CAPTION.width,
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

impl Style for WinUi {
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
        "WinUI 3"
    }

    fn dark(&self) -> bool {
        self.dark
    }

    fn own_text(&self, role: TextRole) -> TextStyle {
        let (size, weight, line) = measures::font(role);
        TextStyle { faces: measures::faces(size), size, weight, line, smooth: true }
    }

    fn own_size(&self, size: Size) -> Option<i32> {
        measures::size(size)
    }

    fn own_color(&self, role: ColorRole) -> Rgb {
        let (own, base) = (self.own_resources(), self.res.base & 0xFF_FFFF);
        match role {
            ColorRole::Window => own.base & 0xFF_FFFF,
            // these follow the role they repeat, also when the app changes it
            ColorRole::Backdrop | ColorRole::SideBar => self.color(ColorRole::Window),
            ColorRole::View => over(self.color(ColorRole::Window), own.layer),
            ColorRole::TextDim => over(base, own.text_secondary),
            ColorRole::Placeholder => self.color(ColorRole::TextDim),
            ColorRole::TextDisabled => over(base, own.text_disabled),
            ColorRole::Accent => {
                let s = self.shades();
                if self.dark { s.light2 } else { s.dark1 }
            }
            ColorRole::OnAccent => own.on_accent & 0xFF_FFFF,
            ColorRole::Link => self.accent_text()[0],
            ColorRole::InverseLink => self.color(ColorRole::Link),
            ColorRole::Line => over(base, own.divider),
            // selected text: the accent itself, in both schemes
            ColorRole::Selection => self.tuned(ColorRole::Accent).unwrap_or(self.accent),
            ColorRole::OnSelection => own.on_selected_text & 0xFF_FFFF,
            ColorRole::Error => own.critical & 0xFF_FFFF,
            ColorRole::OnError => own.on_accent & 0xFF_FFFF,
            _ => over(base, own.text),
        }
    }

    fn draws(&self, part: Common) -> bool {
        match part {
            Common::Mark(mark) => self.slides(mark),
            _ => !part.is_rare(),
        }
    }

    fn moves(&self, change: Change) -> Option<Move> {
        motion::moves(change)
    }

    fn passage(&self, part: Part, on: bool) -> Passage {
        motion::passage(part, on)
    }

    fn draw_moving(&self, t: &mut dyn Target, part: Part, r: Rect, moving: &Moving<'_>) {
        let drawn = paint::draw(self, t, part, r, &moving.fade, &self.colors);
        debug_assert!(drawn == Drawn::Done);
    }

    /// The indicator of a navigation view goes from item to item, also in one with its items on top, as the tabs of a ribbon;
    /// that of a selector bar comes and goes in each.
    fn slides(&self, mark: Mark) -> bool {
        matches!(mark, Mark::Side | Mark::Rail | Mark::Navigation | Mark::RibbonTab)
    }

    fn caption(&self) -> CaptionShape {
        measures::CAPTION
    }

    fn spill(&self) -> i32 {
        if self.effect(Effect::Shadow) == 0 { measures::FOCUS_REACH } else { measures::DIALOG_SHADOW.0 + measures::DIALOG_SHADOW.1 }
    }

    // [ours]: as the rails of the apps of the system
    fn side_icon(&self, _: Common, state: State) -> Option<Rgb> {
        (state.has(State::SELECTED) && !state.has(State::DISABLED)).then(|| self.marks.text[0])
    }

    fn reach(&self, part: Part) -> i32 {
        let (blur, down, _) = match part {
            Part::MenuPopup | Part::Common(Common::PopupList | Common::Snackbar) => measures::MENU_SHADOW,
            Part::Common(Common::Dialog { .. }) => measures::DIALOG_SHADOW,
            Part::Common(Common::Card(CardKind::Elevated) | Common::Tooltip) => measures::TIP_SHADOW,
            Part::Common(Common::LooseBar { .. } | Common::Gallery { open: true } | Common::Ribbon { over: true }) => measures::MENU_SHADOW,
            Part::Common(Common::Ribbon { over: false }) => paint::tools::PANEL_SHADOW,
            Part::Common(Common::MovableBar { .. }) => paint::tools::BAR_SHADOW,
            _ => (0, 0, [0; 2]),
        };
        let shadow = if self.effect(Effect::Shadow) == 0 { 0 } else { blur + down };
        // what has the focus rectangle around it and not inside
        let ringed = matches!(
            part,
            Part::PushButton
                | Part::CheckBox
                | Part::RadioButton
                | Part::Common(
                    Common::Button(_)
                        | Common::IconButton(_)
                        | Common::Fab
                        | Common::Switch { .. }
                        | Common::SliderThumb
                        | Common::Chip
                        | Common::Segment(_)
                        | Common::Card(_)
                        | Common::Select { .. }
                        | Common::NavButton
                        | Common::Tool { .. }
                        | Common::ToolBox
                        | Common::LooseClose
                        | Common::GalleryTile
                )
        );
        shadow.max(if ringed { measures::FOCUS_REACH } else { 0 })
    }

    /// `AcrylicInAppFillColorDefaultBrush` and its `Background` twin, which have the same numbers. `[Materials/Acrylic]` A dialog is solid.
    fn glass(&self, part: Part) -> Option<Glass> {
        let mine = matches!(part, Part::MenuPopup | Part::Common(Common::PopupList | Common::Tooltip | Common::Snackbar | Common::SideBar | Common::Card(CardKind::Elevated)));
        // a colour of the app is that colour
        let own = [ColorRole::View, ColorRole::Window, ColorRole::SideBar].iter().all(|r| self.tuned(*r).is_none());
        (mine && own && self.effect(Effect::Glass) > 0).then_some(if self.dark { resources::ACRYLIC.1 } else { resources::ACRYLIC.0 })
    }

    /// One button: `SplitButtonBorderBrushDivider`, and on the accent `SplitButtonBorderBrushCheckedDivider`. `[SplitButton]`
    fn split_line(&self, kind: ButtonKind, _: State) -> Option<SplitLine> {
        let accent = kind == ButtonKind::Filled;
        let line = if accent { resources::SPLIT_ON_ACCENT } else { self.resources().stroke };
        // `SplitButtonForegroundSecondary`
        let mark = matches!(kind, ButtonKind::Standard | ButtonKind::Outlined).then(|| self.color(ColorRole::TextDim));
        Some(SplitLine { color: line & 0xFF_FFFF, alpha: (line >> 24) as u8, inset: 0, mark })
    }

    /// `SplitButtonSecondaryButtonSize` is 35, with a mark of 12 and the line before it. `[SplitButton]`
    fn split(&self, size: Option<ButtonSize>) -> SplitMeasures {
        let m = self.button(size);
        let usual = self.button(None).height.max(1);
        let to = |v: i32| (v * m.height + usual / 2) / usual;
        SplitMeasures { lead: [m.pad; 2], gap: 0, pad: to(12), mark: to(12), off: 0 }
    }

    fn tools(&self) -> ToolShape {
        ToolShape {
            tabs: RibbonTabs::Marked,
            tabs_height: 36, // [ours] (mockup)
            dock_pad: [8, 1, 8, 5],
            bar_gap: 5,
            separator: [7, 22],
            panel_margin: [8, 0, 8, 6],
            turn: motion::PAGE_TURN,
            loose_ends: 4,
            locked_fills: false,
            ..ToolShape::BASE
        }
    }

    fn list_opens_over(&self) -> bool {
        true // [ComboBox_Partial.cpp]
    }

    fn panel_slides(&self) -> bool {
        true // `ExpandDown`, `CollapseUp` [Expander]
    }

    fn focus_on_label(&self) -> bool {
        false
    }

    fn list_check(&self) -> bool {
        false // the pill marks it
    }

    fn header_text(&self) -> TextRole {
        TextRole::Small
    }

    // the header of `RadioButtons`: plain text above, 8 away [RadioButtons]
    /// The strip of the buttons has its own line, as wide as the dialog.
    fn dialog_line(&self) -> bool {
        false
    }

    fn group_title(&self) -> GroupTitle {
        GroupTitle::Above { text: TextRole::Body, indent: 0 }
    }

    // `ExpanderChevronForeground`, the same in every state [Expander]
    fn expander_icon(&self, state: State) -> Option<Rgb> {
        Some(self.color(if state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Text }))
    }
}
