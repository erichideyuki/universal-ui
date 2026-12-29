// SPDX-License-Identifier: MPL-2.0

//! Element tree of `universal-ui`.
//!
//! A [`Ui`] owns a tree of [`Widget`]s, lays it out, routes input, keeps focus,
//! opens layers above the screen (menus, lists, dialogs) and paints everything
//! on a [`Target`] through the current [`Style`]. A component is one `Widget`;
//! it holds behaviour and state, and asks the theme for every pixel, so the
//! same component works in every theme (`docs/temas.md` §3).
//!
//! **Units.** Apps and themes speak in logical pixels; layout, painting and
//! input run in the pixels of the display. [`Ui::set_scale`] says how many of
//! these make one of those, and each measure is converted once, by the
//! component it was given to ([`Env::px`], [`Env::size`]). So equal controls
//! have equal sizes anywhere, at any scale.
//!
//! **Movement.** A component asks for a value that goes somewhere
//! ([`Paint::share`], [`Measure::share`]), the theme says how it goes, and the
//! tree keeps it; [`Pacer`] says when a host paints it. The model is in
//! `docs/motion.md`.
//!
//! **Direction.** A component never knows whether the window goes from left to
//! right or from right to left ([`Ui::set_direction`]): small x is the start for it, and `left` in the name of
//! anything means the start. The tree turns x over at its public functions, which take and give what is on the
//! screen, and on the way to the [`Target`]. A drawing that must keep its sides goes in [`upright`]. The model is in `docs/rtl.md`.
//!
//! What a component does comes out as [`UiEvent`]s, read with [`Ui::poll`]:
//! plain data, with no callbacks, so other languages can wrap it.
//! The API is a first version, open to review.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod cloud;
mod corners;
mod env;
mod event;
mod layout;
mod line;
mod motion;
mod pace;
mod still;
mod ui;
mod words;

pub use corners::{corner_clips, corner_cut};
pub use env::{Align, Env, Face, JoinedCaption};
pub use event::{Access, AccessAction, AccessItem, AccessLine, AccessNode, AccessText, Action, Button, Checked, Cursor, Event, Key, Live, Mods, Popup, Role, UiEvent};
pub use layout::{Flex, Flow, Justify, Scroll, ScrollBar, Spacer, Stack};
pub use line::{LineMap, ParagraphSpan, Run};
pub use motion::{beside, filled};
pub use pace::{Ask, Micros, Pacer};
pub use ui::{Anchor, Arrange, EventCx, Inherited, Layer, Measure, NodeId, Paint, PopupLayer, Slide, Ui, Widget};
pub use words::Words;
pub use uui_bidi::Direction;
pub use uui_scene::{Mirror, Offset, Rect, Rgb, Scale, Scaled, Target, checker, fit, mid, shape, upright};
pub use uui_theme::*;

/// What an arrow crosses and what a word is, the same for the caret and for who
/// reads the text aloud. All count in bytes.
pub mod unit {
    pub use uui_bidi::{next, next_word, prev, prev_word, starts, starts_word, within_word, word_around};
}

/// A size in display pixels, width and height.
pub type Extent = (i32, i32);

/// "No limit" in a measure.
pub const UNBOUNDED: i32 = 1 << 20;
