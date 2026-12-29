// SPDX-License-Identifier: MPL-2.0

//! Host of the live examples of the documentation page (`docs/site`).
//!
//! Each example runs in a [`Stage`]: a tree, its pixels and the example's own
//! event handler. The page creates one stage per canvas and talks to it with
//! the functions of [`web`].

#![warn(missing_docs)]

#[rustfmt::skip]
mod drawings;
mod examples;
mod meanings;
mod stage;
mod web;

pub use examples::{EXAMPLES, Example};
pub use meanings::{UNDRAWN, meanings};
pub use stage::{Screen, Stage};
pub use uui_platform_web::themes::{Choice, THEMES, make};
