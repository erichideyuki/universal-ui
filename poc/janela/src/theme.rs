// SPDX-License-Identifier: MPL-2.0
//! The theme boundary of the POC (destination: the `uui-theme` crate). A theme paints chrome by part and state inside a
//! rectangle that the component computed; it never receives the item list, the text or the app state. The names mirror
//! `uui-theme` (`Part`, `State`, `Drawn`, `Label`, `Metric`) so that the move is mechanical; what differs is listed in
//! `README.md` ("Componentes: lista suspensa e menu"):
//!
//! - `draw` also takes `under`, the colour behind the part (the band a borderless drop-down paints on the page is not
//!   on the popup surface);
//! - the colours come with the theme (by construction), not in a table passed to `draw`;
//! - `metric` takes the extent of the part (the height of a field decides its text inset) and the POC-local variants of
//!   `Metric` below are variants to propose to `uui-theme`;
//! - `text_color` gives the secondary and caption text, which `uui-theme::Label` has no word for;
//! - `content` and `preferred` are not mirrored this round.
//!
//! This module imports no theme implementation: they live in `theme_material.rs`, `theme_host.rs` (WinUI 3),
//! `theme_classic.rs` (the era look from the host colours), and `theme_choice.rs` picks one.
use crate::canvas::{Canvas, Rect};

/// The parts this round uses, with the names of `uui-theme::Part`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// A popup menu: surface, border, shadow.
    MenuPopup,
    /// One item background (the hover band, the current option, the keyboard mark). POC-local use: the borderless
    /// drop-down paints its hover band as a `MenuItem` in `HOT`.
    MenuItem,
    MenuSeparator,
    /// The mark of the current option of a menu.
    MenuCheck,
    /// A closed drop-down: frame and interior. POC-local: `uui-theme` paints the border only.
    FieldFrame,
    /// The arrow of a drop-down.
    DropButton,
}

/// The states, as bits, with the meaning of `uui-theme::State` (a theme ignores the bits a part does not draw).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State(pub u16);

impl State {
    pub const NONE: State = State(0);
    pub const PUSHED: State = State(1 << 0);
    pub const CHECKED: State = State(1 << 1);
    pub const FOCUSED: State = State(1 << 3);
    pub const DISABLED: State = State(1 << 5);
    pub const HOT: State = State(1 << 6);
    pub const SELECTED: State = State(1 << 8);
    /// POC-local: the drop-down has no frame (only the hover band and the arrow).
    pub const BORDERLESS: State = State(1 << 12);

    pub const fn has(self, other: State) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn with(self, other: State) -> State {
        State(self.0 | other.0)
    }

    /// `self` with `other` added when `on`.
    pub const fn when(self, on: bool, other: State) -> State {
        if on { self.with(other) } else { self }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    Done,
    NotDrawn,
}

/// How a label on a part is to be drawn (as `uui-theme::Label`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label {
    pub color: u32,
    pub emboss: Option<u32>,
}

/// POC-local text roles besides the label of a part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// The secondary text after the label of an item.
    Secondary,
    /// The caption of a group of items (not clickable).
    Caption,
    /// Not text: the colour inside the popup, which what sits on it (an item's hover band) is mixed with.
    Surface,
}

/// The measures of a theme. All of them are POC-local variants to propose to `uui-theme::Metric`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    /// Height of a clickable item row (the item and the room around it).
    MenuItemHeight,
    /// How far an item's rectangle is from the popup's left and right edges.
    MenuItemInset,
    /// Where the text starts inside an item, from the item's edge (the same on the right).
    MenuTextInset,
    /// The vertical padding of the popup, top and bottom.
    MenuPadding,
    MenuSeparatorHeight,
    MenuCaptionHeight,
    /// The room of the check mark before the text, when the menu has a current option.
    MenuCheckColumn,
    /// The gap between the label and the secondary text.
    MenuSecondaryGap,
    MenuMinWidth,
    /// Caps the natural width of a menu; the app's own minimum wins over it.
    MenuMaxWidth,
    /// How far the popup's shadow or border reaches outside its rectangle.
    PopupOverhang,
    /// The left padding of the text of a closed drop-down (extent: its height).
    FieldTextInset,
    /// The room kept free at the right of the text of a closed drop-down for the arrow.
    FieldTrail,
    /// Width of the arrow box of a closed drop-down; 0 when the frame carries its own arrow.
    FieldArrowWidth,
    /// How far the arrow box is from the right edge of the field.
    FieldArrowInset,
}

/// What paints the menu and the drop-down.
pub trait PartPainter {
    /// Paints `part` inside `r` (clipped by the canvas), in `state`, on a background of `under` (`None`: the part's own).
    fn draw(&self, cv: &mut Canvas, part: Part, r: Rect, state: State, under: Option<u32>) -> Drawn;
    /// Colour and look of the label of `part` in this state.
    fn label(&self, part: Part, state: State) -> Label;
    /// The colour of the text of a role, in a state of the item it belongs to.
    fn text_color(&self, role: Role, state: State) -> u32;
    /// A measure of this theme; `extent` is the height of the part when it matters, else 0.
    fn metric(&self, metric: Metric, extent: i32) -> Option<i32>;
    /// Which implementation this is (for the reports of the tests).
    fn name(&self) -> &'static str;
}

/// A metric the component cannot do without: a theme without it is a bug, and 0 is the only neutral answer.
pub fn need(theme: &dyn PartPainter, metric: Metric, extent: i32) -> i32 {
    theme.metric(metric, extent).unwrap_or(0)
}
