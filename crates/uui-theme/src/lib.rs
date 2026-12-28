// SPDX-License-Identifier: MPL-2.0

//! Theme interface of `universal-ui`.
//!
//! A theme paints chrome: the parts a system draws on its own (controls,
//! window frame, menus, scroll bars, focus). It receives a rectangle, a state
//! and the current colour table, and paints on a [`Target`]. It never owns
//! state, input, focus or geometry: the consumer computes where each part
//! goes, and the theme paints inside that rectangle.
//!
//! The first consumers are the era themes (`ubox-ui-era`) and the
//! UniversalBox personalities; the boundary is in
//! `docs/estrutura-e-fronteira.md`. This crate is a skeleton: types and the
//! trait only.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

pub use uui_scene::{Rect, Rgb, Scale, Target, checker};

mod edge;
mod motion;
mod moves;
mod style;
mod token;
pub use edge::*;
pub use motion::*;
pub use moves::*;
pub use style::*;
pub use token::{Animation, Corner, Effect, Token, Tuning, Value};

/// A colour as `0x00BBGGRR`, the public Windows `COLORREF` layout; the colour
/// tables a consumer passes use it.
pub type ColorRef = u32;

/// Converts a [`ColorRef`] (`0x00BBGGRR`) to an [`Rgb`] (`0x00RRGGBB`).
pub const fn rgb(c: ColorRef) -> Rgb {
    ((c & 0xFF) << 16) | (c & 0xFF00) | ((c >> 16) & 0xFF)
}

/// Visual states of a part, as bits. A theme ignores the bits a part does not
/// draw.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State(pub u16);

impl State {
    /// No bit set.
    pub const NONE: State = State(0);
    /// Held down by the mouse or the keyboard.
    pub const PUSHED: State = State(1 << 0);
    /// Checked (check box, radio, menu check).
    pub const CHECKED: State = State(1 << 1);
    /// Third state of a check box.
    pub const MIXED: State = State(1 << 2);
    /// Has the keyboard focus and the focus is to be shown.
    pub const FOCUSED: State = State(1 << 3);
    /// The default button of its dialog.
    pub const DEFAULT: State = State(1 << 4);
    /// Disabled.
    pub const DISABLED: State = State(1 << 5);
    /// Under the mouse.
    pub const HOT: State = State(1 << 6);
    /// Its window is the active one (frame, caption, caption buttons).
    pub const ACTIVE: State = State(1 << 7);
    /// Selected (menu item, list row).
    pub const SELECTED: State = State(1 << 8);
    /// Expanded (combo with the list open, tree node, expander).
    pub const OPEN: State = State(1 << 9);
    /// Its value is invalid (fields).
    pub const ERROR: State = State(1 << 10);
    /// Selected in the list the user is working in: it has the focus and its
    /// window is active. A theme with a single selection colour ignores it.
    pub const EMPHASIZED: State = State(1 << 11);
    /// The pointer is over the scroll bar this part belongs to, or drags its
    /// thumb. `HOT` is of the part itself.
    pub const NEAR: State = State(1 << 12);
    /// The neighbour before it in the row is the selected one (tab, segment).
    pub const AFTER_SELECTED: State = State(1 << 13);
    /// It stands on a card (another card).
    pub const NESTED: State = State(1 << 14);

    /// True when every bit of `other` is set.
    pub const fn has(self, other: State) -> bool {
        self.0 & other.0 == other.0
    }

    /// The bits of `self` that are not in `other`.
    pub const fn without(self, other: State) -> State {
        State(self.0 & !other.0)
    }

    /// The bits of `self` that are also in `mask`.
    pub const fn only(self, mask: State) -> State {
        State(self.0 & mask.0)
    }

    /// Without hot, pushed and focused, which belong to one item of a
    /// component and not to its other parts.
    pub const fn at_rest(self) -> State {
        self.without(State::HOT.with(State::PUSHED).with(State::FOCUSED))
    }

    /// `other` added when `on`.
    pub const fn when(self, on: bool, other: State) -> State {
        if on { self.with(other) } else { self }
    }

    /// Both sets of bits.
    pub const fn with(self, other: State) -> State {
        State(self.0 | other.0)
    }
}

/// One layer of a bevel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bevel {
    /// No layer.
    None,
    /// Light on the top-left, dark on the bottom-right.
    Raised,
    /// Dark on the top-left, light on the bottom-right.
    Sunken,
}

/// Which sides of a rectangle an [`Edge`] draws, as bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sides(pub u8);

impl Sides {
    /// Left side.
    pub const LEFT: Sides = Sides(1 << 0);
    /// Top side.
    pub const TOP: Sides = Sides(1 << 1);
    /// Right side.
    pub const RIGHT: Sides = Sides(1 << 2);
    /// Bottom side.
    pub const BOTTOM: Sides = Sides(1 << 3);
    /// The four sides.
    pub const ALL: Sides = Sides(0x0F);
}

/// A generic bevel: the outer and the inner layer, the sides, and whether the
/// face inside is filled. Etched and bump lines are outer/inner pairs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Edge {
    /// Outer layer.
    pub outer: Bevel,
    /// Inner layer.
    pub inner: Bevel,
    /// Sides drawn.
    pub sides: Sides,
    /// Fill the area inside with the face colour.
    pub fill: bool,
}

/// Parts of a scroll bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollPart {
    /// The arrow button at the start (up, or towards the start).
    ArrowStart,
    /// The arrow button at the end (down, or towards the end).
    ArrowEnd,
    /// The track between the arrows.
    Track,
    /// The thumb.
    Thumb,
}

/// Buttons of a window caption.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptionButton {
    /// System-menu box or icon.
    SystemMenu,
    /// Minimize.
    Minimize,
    /// Maximize.
    Maximize,
    /// Restore, shown in place of minimize or maximize.
    Restore,
    /// Close.
    Close,
    /// Context help.
    Help,
}

/// Kinds of window border.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorderKind {
    /// Resizable frame.
    Sizing,
    /// Fixed frame of a window that cannot be resized.
    Fixed,
    /// Dialog frame.
    Dialog,
    /// One-pixel line.
    Thin,
}

/// A piece of chrome a theme paints. The consumer gives the rectangle of
/// each part; the theme paints inside it.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// Background of a dialog or a window that uses the dialog face.
    DialogFace,
    /// Push button, without the label.
    PushButton,
    /// The box of a check box, without the label.
    CheckBox,
    /// The circle of a radio button, without the label.
    RadioButton,
    /// Frame of a group box, without the caption.
    GroupBox,
    /// Border of an edit field, list or combo box; not the interior.
    FieldFrame,
    /// The drop-down button of a combo box.
    DropButton,
    /// A part of a scroll bar; `vertical` is its orientation.
    Scroll {
        /// Which part.
        part: ScrollPart,
        /// Vertical scroll bar when true.
        vertical: bool,
    },
    /// The size grip in the bottom corner at the end.
    SizeGrip,
    /// The keyboard focus rectangle.
    FocusRect,
    /// A generic bevel (what a program asks with an edge-drawing call).
    Edge(Edge),
    /// Window border; the rectangle is the whole window and `width` the
    /// border thickness from the consumer's metrics.
    WindowBorder {
        /// Kind of border.
        kind: BorderKind,
        /// Thickness in display pixels.
        width: i32,
    },
    /// Caption band, without the title text and the buttons.
    Caption,
    /// A caption button.
    CaptionButton(CaptionButton),
    /// Menu bar band, without the items.
    MenuBar,
    /// One menu item background (bar or popup), without the label.
    MenuItem,
    /// Popup menu frame and background.
    MenuPopup,
    /// Separator line of a popup menu.
    MenuSeparator,
    /// Check mark of a menu item.
    MenuCheck,
    /// Submenu arrow of a menu item.
    MenuArrow,
    /// A part of the common components (`docs/temas.md` §3.1), beyond what a
    /// personality paints.
    Common(Common),
}

/// Answer of [`Theme::draw`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Drawn {
    /// The part was painted.
    Done,
    /// The theme has no drawing for this part; the consumer decides the
    /// fallback. Not an error.
    NotDrawn,
}

/// How a label on a part is to be drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Label {
    /// Text colour.
    pub color: ColorRef,
    /// A second copy drawn first, offset by one pixel to the end and down, for the
    /// embossed look of disabled text in some themes.
    pub emboss: Option<ColorRef>,
}

/// Measures a theme can suggest when the consumer has no value of its own.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Metric {
    /// Height of a caption band.
    CaptionHeight,
    /// Width of a caption button.
    CaptionButtonWidth,
    /// Thickness of a sizing border.
    SizingBorder,
    /// Thickness of a fixed or dialog border.
    FixedBorder,
    /// Height of a menu bar.
    MenuHeight,
    /// Width of a vertical scroll bar.
    ScrollWidth,
    /// Height of a horizontal scroll bar.
    ScrollHeight,
    /// Thickness of a field frame.
    FieldInset,
}

/// A theme: paints chrome parts.
///
/// `colors` is the consumer's current colour table, indexed like the public
/// `COLOR_*` numbers; it is what the theme paints with, so a consumer that
/// changes a system colour changes the drawing. An index past the end of the
/// table falls back to [`Theme::default_colors`].
pub trait Theme {
    /// Paints `part` inside `r`, clipped to the target's clip.
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, colors: &[ColorRef]) -> Drawn;

    /// Where the label or content of `part` goes, inside `r`, in this state
    /// (a pushed button may shift it).
    fn content(&self, part: Part, r: Rect, state: State) -> Rect;

    /// Colour and look of the label of `part` in this state.
    fn label(&self, part: Part, state: State, colors: &[ColorRef]) -> Label;

    /// Natural size of `part`, when it has one (the box of a check box), in the
    /// theme's logical pixels.
    fn preferred(&self, part: Part) -> Option<(i32, i32)>;

    /// A measure of this theme, for consumers without their own value.
    fn metric(&self, metric: Metric) -> Option<i32>;

    /// The theme's default colour table, the starting point of the
    /// consumer's table.
    fn default_colors(&self) -> &[ColorRef];
}
