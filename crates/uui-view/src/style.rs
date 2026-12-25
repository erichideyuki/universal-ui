// SPDX-License-Identifier: MPL-2.0 AND Apache-2.0
//
// The names of the methods, and what each one means, are those of GPUI
// (crates/gpui/src/styled.rs, crates/gpui/src/style.rs,
// crates/gpui_macros/src/styles.rs and, for `when` and the like,
// crates/gpui/src/util.rs), Copyright 2022 - 2025 Zed Industries, Inc.,
// Apache-2.0: the text of the licence is in ORIGEM.md. This file was changed
// from them: the methods were written again here, over other data.

//! The chained methods, and what they write in.

use uui_core::{Align, ButtonKind, CardKind, Common, Corner, Cursor, TextRole};

use crate::color::Color;
use crate::layout::*;
use crate::len::{Len, fraction};
use crate::scale::{scales, steps};
use crate::text::{Flow, Font, Words};

macro_rules! bytes {
    ($($(#[$doc:meta])* $name:ident [$($at:expr => $value:expr),+];)*) => {
        $($(#[$doc])* fn $name(self) -> Self { self$(.put_byte($at, $value))+ })*
    };
}

/// How a box is arranged, and how it arranges what is inside it.
///
/// `left`, and `l` in a name, are the side where a line starts: the right one in a window from right to left. The
/// names with `start` and `s` do the same. There is no name for a side of the screen.
pub trait Arranged: Sized {
    #[doc(hidden)]
    fn put_lens(self, at: &[usize], v: Len) -> Self;
    #[doc(hidden)]
    fn put_byte(self, at: usize, v: u8) -> Self;

    scales!();

    bytes! {
        /// Children one below the other, each as high as it wants: the default.
        block [at::DISPLAY => BLOCK];
        /// Children in a row, or in a column with [`Arranged::flex_col`], that
        /// may share the space.
        flex [at::DISPLAY => FLEX];
        /// It is not there, and takes no space.
        hidden [at::DISPLAY => NO_DISPLAY];
        /// A row.
        flex_row [at::DISPLAY => FLEX, at::DIRECTION => 0];
        /// A row, from the end to the start.
        flex_row_reverse [at::DISPLAY => FLEX, at::DIRECTION => REVERSE];
        /// A column.
        flex_col [at::DISPLAY => FLEX, at::DIRECTION => COLUMN];
        /// A column, from the bottom to the top.
        flex_col_reverse [at::DISPLAY => FLEX, at::DIRECTION => COLUMN | REVERSE];
        /// A row that does not fit goes on in another line.
        flex_wrap [at::WRAP => 1];
        /// It stays in one line.
        flex_nowrap [at::WRAP => 0];
        /// Does not grow.
        flex_grow_0 [at::GROW => 0];
        /// Takes a share of the free space.
        flex_grow_1 [at::GROW => 1];
        /// Does not shrink.
        flex_shrink_0 [at::SHRINK => 0];
        /// Shrinks when there is no room.
        flex_shrink_1 [at::SHRINK => 1];
        /// Children at the start, across the direction.
        items_start [at::ITEMS => START];
        /// Children at the end.
        items_end [at::ITEMS => END];
        /// Children in the middle.
        items_center [at::ITEMS => CENTRE];
        /// Children from side to side.
        items_stretch [at::ITEMS => STRETCH];
        /// This one at the start, whatever its container says.
        self_start [at::SELF => START];
        /// This one at the end.
        self_end [at::SELF => END];
        /// This one in the middle.
        self_center [at::SELF => CENTRE];
        /// This one from side to side.
        self_stretch [at::SELF => STRETCH];
        /// The free space goes after the children.
        justify_start [at::JUSTIFY => START];
        /// Before them.
        justify_end [at::JUSTIFY => END];
        /// Half before and half after.
        justify_center [at::JUSTIFY => CENTRE];
        /// Between them.
        justify_between [at::JUSTIFY => BETWEEN];
        /// Around each.
        justify_around [at::JUSTIFY => AROUND];
        /// The same between them and at the ends.
        justify_evenly [at::JUSTIFY => EVENLY];
        /// The lines of a row that wraps at the start.
        content_start [at::CONTENT => START];
        /// At the end.
        content_end [at::CONTENT => END];
        /// In the middle.
        content_center [at::CONTENT => CENTRE];
        /// The free space between them.
        content_between [at::CONTENT => BETWEEN];
        /// Around each.
        content_around [at::CONTENT => AROUND];
        /// The same between them and at the ends.
        content_evenly [at::CONTENT => EVENLY];
        /// The lines grow to fill it.
        content_stretch [at::CONTENT => STRETCH];
        /// In the flow of its container: the default.
        relative [at::ABSOLUTE => 0];
        /// Out of the flow, at a distance from the edges of its container.
        absolute [at::ABSOLUTE => 1];
        /// What is inside is cut at its rectangle, not at its round corners.
        overflow_hidden [at::OVERFLOW => HIDDEN];
        /// The same, and it scrolls when it is higher than the box.
        overflow_y_scroll [at::OVERFLOW => SCROLL];
        /// What is inside may go out: the default.
        overflow_visible [at::OVERFLOW => 0];
        /// It keeps its space, and nothing of it shows or answers.
        invisible [at::INVISIBLE => 1];
        /// It shows.
        visible [at::INVISIBLE => 0];
        /// No border.
        border_0 [at::BORDER => 0, at::BORDER + 1 => 0, at::BORDER + 2 => 0, at::BORDER + 3 => 0];
        /// A border of 1 on every side.
        border_1 [at::BORDER => 1, at::BORDER + 1 => 1, at::BORDER + 2 => 1, at::BORDER + 3 => 1];
        /// A border of 2 on every side.
        border_2 [at::BORDER => 2, at::BORDER + 1 => 2, at::BORDER + 2 => 2, at::BORDER + 3 => 2];
        /// A border of 4 on every side.
        border_4 [at::BORDER => 4, at::BORDER + 1 => 4, at::BORDER + 2 => 4, at::BORDER + 3 => 4];
        /// A border of 1 at the left.
        border_l_1 [at::BORDER => 1];
        /// A border of 1 at the top.
        border_t_1 [at::BORDER + 1 => 1];
        /// A border of 1 at the right.
        border_r_1 [at::BORDER + 2 => 1];
        /// A border of 1 at the bottom.
        border_b_1 [at::BORDER + 3 => 1];
        /// A border of 1 at the left and at the right.
        border_x_1 [at::BORDER => 1, at::BORDER + 2 => 1];
        /// A border of 1 at the top and at the bottom.
        border_y_1 [at::BORDER + 1 => 1, at::BORDER + 3 => 1];
    }

    /// A border of `v` logical pixels on every side.
    fn border(self, v: u8) -> Self {
        (0..4).fold(self, |s, i| s.put_byte(at::BORDER + i, v))
    }

    /// Borders of the left, the top, the right and the bottom.
    fn border_sides(self, v: [u8; 4]) -> Self {
        (0..4).fold(self, |s, i| s.put_byte(at::BORDER + i, v[i]))
    }

    /// Its share of the free space beside the shares of the others.
    fn flex_grow(self, share: u8) -> Self {
        self.put_byte(at::GROW, share)
    }

    /// How much it gives when there is no room, beside the others.
    fn flex_shrink(self, share: u8) -> Self {
        self.put_byte(at::SHRINK, share)
    }

    /// Its size before growing or shrinking.
    fn flex_basis(self, v: impl Into<Len>) -> Self {
        self.put_lens(&[at::BASIS], v.into())
    }

    /// An equal share of all the space, whatever it holds.
    fn flex_1(self) -> Self {
        // a share of nothing: in a height not known yet it is that of the contents
        self.flex_grow(1).flex_shrink(1).flex_basis(fraction(0, 1))
    }

    /// Grows and shrinks from the size of its contents.
    fn flex_auto(self) -> Self {
        self.flex_grow(1).flex_shrink(1).flex_basis(Len::AUTO)
    }

    /// Shrinks but does not grow: the default.
    fn flex_initial(self) -> Self {
        self.flex_grow(0).flex_shrink(1).flex_basis(Len::AUTO)
    }

    /// Neither grows nor shrinks.
    fn flex_none(self) -> Self {
        self.flex_grow(0).flex_shrink(0).flex_basis(Len::AUTO)
    }
}

/// Code of a corner: up to here pixels, then the corners of the theme.
const CORNERS: u8 = 224;
const FULL: u8 = 254;
const UNSET: u8 = 255;

/// How a box is painted. It never changes the arrangement, so a hover paints
/// again and lays nothing out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look {
    pub(crate) back: Color,
    pub(crate) tint: Color,
    pub(crate) line: Color,
    pub(crate) text: Color,
    /// Top left, top right, bottom right, bottom left.
    corners: [u8; 4],
    shadow: u8,
    pub(crate) surface: Option<Surface>,
    pub(crate) cursor: Option<Cursor>,
}

impl Default for Look {
    fn default() -> Look {
        Look { back: Color::UNSET, tint: Color::UNSET, line: Color::UNSET, text: Color::UNSET, corners: [UNSET; 4], shadow: UNSET, surface: None, cursor: None }
    }
}

/// How far a shadow spreads, how far down it goes and how strong it is, for
/// each step.
const SHADOWS: [(i32, i32, u8); 7] = [(0, 0, 0), (2, 1, 26), (3, 1, 38), (6, 2, 44), (10, 3, 48), (16, 5, 52), (24, 8, 60)];

impl Look {
    /// These, and what they do not say from `below`.
    pub(crate) fn over(self, below: Look) -> Look {
        let byte = |a: u8, b: u8| if a == UNSET { b } else { a };
        Look {
            back: self.back.or(below.back),
            tint: self.tint.or(below.tint),
            line: self.line.or(below.line),
            text: self.text.or(below.text),
            corners: core::array::from_fn(|i| byte(self.corners[i], below.corners[i])),
            shadow: byte(self.shadow, below.shadow),
            surface: self.surface.or(below.surface),
            cursor: self.cursor.or(below.cursor),
        }
    }

    pub(crate) fn shadow(&self) -> (i32, i32, u8) {
        SHADOWS.get(usize::from(self.shadow)).copied().unwrap_or(SHADOWS[0])
    }

    /// Radii in display pixels.
    pub(crate) fn radii(&self, env: &uui_core::Env) -> uui_core::shape::Corners {
        let one = |code: u8| match code {
            UNSET => 0,
            FULL => i32::MAX,
            px if px < CORNERS => env.px(px.into()),
            theme => Corner::ALL.get(usize::from(theme - CORNERS)).map_or(0, |c| env.px(env.style.corner(*c))),
        };
        let [tl, tr, br, bl] = self.corners.map(one);
        uui_core::shape::Corners { tl, tr, br, bl }
    }
}

/// A background the theme draws, with the look and the states it gives its own
/// components.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Surface {
    /// A card.
    Card(CardKind),
    /// A button. The texts inside take the colour of its label.
    Button(ButtonKind),
    /// A row of a list, with no background at rest.
    Row,
    /// A chip.
    Chip,
    /// The band of a tool bar.
    ToolBar,
}

impl Surface {
    pub(crate) fn part(self) -> Common {
        match self {
            Surface::Card(kind) => Common::Card(kind),
            Surface::Button(kind) => Common::Button(kind),
            Surface::Row => Common::ListRow,
            Surface::Chip => Common::Chip,
            Surface::ToolBar => Common::ToolBar,
        }
    }

    /// The theme draws its own mark of the keyboard focus on it.
    pub(crate) fn shows_focus(self) -> bool {
        self != Surface::ToolBar
    }

    /// The theme has a colour for the texts on it, for each state.
    pub(crate) fn colors_text(self) -> bool {
        !matches!(self, Surface::Card(_) | Surface::ToolBar)
    }
}

/// A radius: logical pixels, up to 223, or a corner of the theme.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Radius(u8);

impl Radius {
    /// As round as possible: a pill or a circle.
    pub const FULL: Radius = Radius(FULL);
}

impl From<i32> for Radius {
    fn from(v: i32) -> Radius {
        Radius(v.clamp(0, i32::from(CORNERS) - 1) as u8)
    }
}

impl From<Corner> for Radius {
    fn from(corner: Corner) -> Radius {
        Radius(CORNERS + Corner::ALL.iter().position(|c| *c == corner).unwrap_or(0) as u8)
    }
}

macro_rules! rounded {
    ($($name:ident $which:tt $about:literal: $($step:ident $radius:literal),+ => $full:ident;)*) => {
        $(
            #[doc = concat!("Rounds ", $about, ": logical pixels, or a [`Corner`] of the theme.")]
            fn $name(mut self, radius: impl Into<Radius>) -> Self {
                let radius = radius.into().0;
                for i in $which {
                    self.look().corners[i] = radius;
                }
                self
            }
            $(
                #[doc = concat!("Rounds ", $about, " by ", $radius, ".")]
                fn $step(self) -> Self {
                    self.$name($radius)
                }
            )+
            #[doc = concat!("Rounds ", $about, " as much as possible.")]
            fn $full(self) -> Self {
                self.$name(Radius::FULL)
            }
        )*
    };
}

macro_rules! shadows {
    ($($name:ident $step:literal $about:literal;)*) => {
        $(
            #[doc = $about]
            fn $name(mut self) -> Self {
                self.look().shadow = $step;
                self
            }
        )*
    };
}

macro_rules! cursors {
    ($($name:ident $cursor:ident $about:literal;)*) => {
        $(
            #[doc = $about]
            fn $name(self) -> Self {
                self.cursor(Cursor::$cursor)
            }
        )*
    };
}

/// How a box is painted.
pub trait Painted: Sized {
    #[doc(hidden)]
    fn look(&mut self) -> &mut Look;

    /// The background: a colour of the theme or a fixed one.
    fn bg(mut self, color: impl Into<Color>) -> Self {
        self.look().back = color.into();
        self
    }

    /// A veil over the background, for a state: with
    /// `ColorRole::Text.alpha(8)` it is a little darker in a light theme and a
    /// little lighter in a dark one, over any background.
    fn tint(mut self, color: impl Into<Color>) -> Self {
        self.look().tint = color.into();
        self
    }

    /// A background drawn by the theme, under [`Painted::bg`].
    fn surface(mut self, surface: Surface) -> Self {
        self.look().surface = Some(surface);
        self
    }

    /// The colour of its texts, and of those of the boxes inside it that do not
    /// have their own.
    fn text_color(mut self, color: impl Into<Color>) -> Self {
        self.look().text = color.into();
        self
    }

    /// The colour of the border; without one, the lines of the theme.
    fn border_color(mut self, color: impl Into<Color>) -> Self {
        self.look().line = color.into();
        self
    }

    rounded! {
        rounded [0, 1, 2, 3] "the corners": rounded_none 0, rounded_xs 2, rounded_sm 4, rounded_md 6, rounded_lg 8, rounded_xl 12, rounded_2xl 16, rounded_3xl 24 => rounded_full;
        rounded_t [0, 1] "the top corners": rounded_t_none 0, rounded_t_xs 2, rounded_t_sm 4, rounded_t_md 6, rounded_t_lg 8, rounded_t_xl 12, rounded_t_2xl 16, rounded_t_3xl 24 => rounded_t_full;
        rounded_b [2, 3] "the bottom corners": rounded_b_none 0, rounded_b_xs 2, rounded_b_sm 4, rounded_b_md 6, rounded_b_lg 8, rounded_b_xl 12, rounded_b_2xl 16, rounded_b_3xl 24 => rounded_b_full;
        rounded_l [0, 3] "the left corners": rounded_l_none 0, rounded_l_xs 2, rounded_l_sm 4, rounded_l_md 6, rounded_l_lg 8, rounded_l_xl 12, rounded_l_2xl 16, rounded_l_3xl 24 => rounded_l_full;
        rounded_r [1, 2] "the right corners": rounded_r_none 0, rounded_r_xs 2, rounded_r_sm 4, rounded_r_md 6, rounded_r_lg 8, rounded_r_xl 12, rounded_r_2xl 16, rounded_r_3xl 24 => rounded_r_full;
        rounded_tl [0] "the top left corner": rounded_tl_none 0, rounded_tl_xs 2, rounded_tl_sm 4, rounded_tl_md 6, rounded_tl_lg 8, rounded_tl_xl 12, rounded_tl_2xl 16, rounded_tl_3xl 24 => rounded_tl_full;
        rounded_tr [1] "the top right corner": rounded_tr_none 0, rounded_tr_xs 2, rounded_tr_sm 4, rounded_tr_md 6, rounded_tr_lg 8, rounded_tr_xl 12, rounded_tr_2xl 16, rounded_tr_3xl 24 => rounded_tr_full;
        rounded_br [2] "the bottom right corner": rounded_br_none 0, rounded_br_xs 2, rounded_br_sm 4, rounded_br_md 6, rounded_br_lg 8, rounded_br_xl 12, rounded_br_2xl 16, rounded_br_3xl 24 => rounded_br_full;
        rounded_bl [3] "the bottom left corner": rounded_bl_none 0, rounded_bl_xs 2, rounded_bl_sm 4, rounded_bl_md 6, rounded_bl_lg 8, rounded_bl_xl 12, rounded_bl_2xl 16, rounded_bl_3xl 24 => rounded_bl_full;
    }

    shadows! {
        shadow_none 0 "No shadow.";
        shadow_xs 1 "A hint of a shadow.";
        shadow_sm 2 "A small shadow. A theme without shadows draws none.";
        shadow_md 3 "A medium shadow.";
        shadow_lg 4 "A large shadow.";
        shadow_xl 5 "A larger shadow. None goes farther than the theme's own.";
        shadow_2xl 6 "The largest shadow.";
    }

    /// The shape of the pointer over it.
    fn cursor(mut self, cursor: Cursor) -> Self {
        self.look().cursor = Some(cursor);
        self
    }

    cursors! {
        cursor_default Arrow "The arrow.";
        cursor_pointer Hand "The hand, which is also that of a box that can be pressed.";
        cursor_text Text "The caret.";
        cursor_ew_resize SizeHorizontal "The arrows to both sides.";
        cursor_ns_resize SizeVertical "The arrows up and down.";
    }
}

macro_rules! words {
    ($($field:ident { $($(#[$doc:meta])* $name:ident $value:expr;)* })*) => {
        $($($(#[$doc])* fn $name(mut self) -> Self {
            self.words().$field = Some($value);
            self
        })*)*
    };
}

/// The letters of a box and of the boxes inside it. The theme has a font for
/// each role, so the sizes with the names of Tailwind are the nearest of them.
pub trait Worded: Sized {
    #[doc(hidden)]
    #[allow(private_interfaces)]
    fn words(&mut self) -> &mut Words;

    words! {
        font {
            /// [`TextRole::Small`].
            text_xs Font::Small;
            /// [`TextRole::Body`].
            text_sm Font::Body;
            /// [`TextRole::Body`]: the size of the controls.
            text_base Font::Body;
            /// [`TextRole::Title`].
            text_lg Font::Title;
            /// [`TextRole::Title`].
            text_xl Font::Title;
            /// [`TextRole::Headline`].
            text_2xl Font::Headline;
            /// [`TextRole::Headline`].
            text_3xl Font::Headline;
        }
        strong {
            /// The ordinary weight.
            font_normal false;
            /// [`TextRole::Strong`], for texts of the size of the controls. The
            /// other sizes have the weight the theme gives them.
            font_medium true;
            /// The same.
            font_semibold true;
            /// The same.
            font_bold true;
        }
        align {
            /// At the start of its line.
            text_left Align::Start;
            /// In the middle of its line.
            text_center Align::Centre;
            /// At the end of its line.
            text_right Align::End;
            /// The same as [`Worded::text_left`].
            text_start Align::Start;
            /// The same as [`Worded::text_right`].
            text_end Align::End;
        }
        flow {
            /// Texts break in lines: the default.
            whitespace_normal Flow::Wrap;
            /// Texts stay in one line.
            whitespace_nowrap Flow::Line;
            /// Texts stay in one line, cut with an ellipsis.
            text_ellipsis Flow::Cut;
        }
    }

    /// The font of a role of the theme.
    fn text_role(mut self, role: TextRole) -> Self {
        self.words().font = Some(Font::Role(role));
        self
    }

    /// At most `lines` lines, the last one cut with an ellipsis.
    fn line_clamp(mut self, lines: u8) -> Self {
        self.words().flow = Some(Flow::Clamp(lines));
        self
    }
}

/// `if` and the like inside a chain.
pub trait Fluent: Sized {
    /// Goes through `f`.
    fn map<U>(self, f: impl FnOnce(Self) -> U) -> U {
        f(self)
    }

    /// Goes through `f` when `on`.
    fn when(self, on: bool, f: impl FnOnce(Self) -> Self) -> Self {
        if on { f(self) } else { self }
    }

    /// Goes through `yes` or `no`.
    fn when_else(self, on: bool, yes: impl FnOnce(Self) -> Self, no: impl FnOnce(Self) -> Self) -> Self {
        if on { yes(self) } else { no(self) }
    }

    /// Goes through `f` with the value, when there is one.
    fn when_some<T>(self, value: Option<T>, f: impl FnOnce(Self, T) -> Self) -> Self {
        match value {
            Some(v) => f(self, v),
            None => self,
        }
    }
}

/// Styles with no box: to be used in several ([`crate::Div::style`]), or put
/// over one already in the tree ([`crate::restyle`]).
#[derive(Clone, Copy, Debug, Default)]
pub struct Style {
    pub(crate) patch: Patch,
    pub(crate) look: Look,
    pub(crate) words: Words,
}

/// An empty [`Style`].
pub fn style() -> Style {
    Style::default()
}

/// The arrangement from a width of the window on: what [`crate::Div::md`] and
/// the others change.
#[derive(Clone, Copy, Debug, Default)]
pub struct Arrangement(pub(crate) Patch);

impl Arranged for Patch {
    fn put_lens(mut self, at: &[usize], v: Len) -> Patch {
        for &i in at {
            self.layout.lens[i] = v;
            self.set |= 1 << i;
        }
        self
    }

    fn put_byte(mut self, at: usize, v: u8) -> Patch {
        self.layout.bytes[at] = v;
        self.set |= 1 << (at::LENS + at);
        self
    }
}

impl Arranged for Arrangement {
    fn put_lens(self, at: &[usize], v: Len) -> Arrangement {
        Arrangement(self.0.put_lens(at, v))
    }

    fn put_byte(self, at: usize, v: u8) -> Arrangement {
        Arrangement(self.0.put_byte(at, v))
    }
}

impl Arranged for Style {
    fn put_lens(mut self, at: &[usize], v: Len) -> Style {
        self.patch = self.patch.put_lens(at, v);
        self
    }

    fn put_byte(mut self, at: usize, v: u8) -> Style {
        self.patch = self.patch.put_byte(at, v);
        self
    }
}

impl Painted for Look {
    fn look(&mut self) -> &mut Look {
        self
    }
}

impl Painted for Style {
    fn look(&mut self) -> &mut Look {
        &mut self.look
    }
}

#[allow(private_interfaces)]
impl Worded for Style {
    fn words(&mut self) -> &mut Words {
        &mut self.words
    }
}

impl Fluent for Style {}
impl Fluent for Look {}
impl Fluent for Arrangement {}

impl Style {
    /// Texts stay in one line, cut with an ellipsis, and the box may be
    /// narrower than they are.
    pub fn truncate(self) -> Style {
        self.overflow_hidden().text_ellipsis()
    }
}
