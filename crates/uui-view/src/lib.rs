// SPDX-License-Identifier: MPL-2.0

//! Boxes styled in the code, one method after the other, with the names of
//! Tailwind as GPUI has them.
//!
//! ```
//! # use uui_core::{ColorRole, Corner, NodeId, Ui};
//! # use uui_controls::Button;
//! use uui_view::prelude::*;
//!
//! fn card(ui: &mut Ui, parent: NodeId) -> NodeId {
//!     v_flex()
//!         .p_4()
//!         .gap_2()
//!         .bg(ColorRole::View)
//!         .border_1()
//!         .rounded(Corner::Card)
//!         .hover(|s| s.tint(ColorRole::Text.alpha(5)))
//!         .child(div().text_xl().child("Title"))
//!         .child(div().text_color(ColorRole::TextDim).child("What it is about."))
//!         .child(Button::new("Open").command(1))
//!         .build(ui, parent)
//! }
//! ```
//!
//! A box is a component of the tree like any other: it mixes with them in both
//! directions, its events are plain data, and its colours come from the theme.
//! The guide is `docs/styling.md`.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod build;
mod color;
mod icon;
mod layout;
mod len;
mod scale;
mod style;
mod text;
mod view;

pub use build::{Div, Element, Ids, IntoElement, Key, div, h_flex, kind, restyle, v_flex};
pub use color::{Alpha, Color, rgb};
pub use icon::{Glyph, icon};
pub use len::{Len, fraction};
pub use style::{Arranged, Arrangement, Fluent, Look, Painted, Radius, Style, Surface, Worded, style};
pub use text::{Text, text};
pub use view::Styled;

/// What a file that writes boxes needs.
pub mod prelude {
    pub use crate::{Alpha, Arranged, Fluent, IntoElement, Painted, Surface, Worded, div, fraction, h_flex, icon, restyle, rgb, text, v_flex};
}
