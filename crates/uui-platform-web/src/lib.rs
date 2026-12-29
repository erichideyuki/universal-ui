// SPDX-License-Identifier: MPL-2.0

//! What the hosts of `universal-ui` in a web page have in common. Each host is a
//! module of its own, with its own exports: the documentation page (`uui-docs`) is one.
//!
//! - [`access`]: the accessibility tree as JSON, for the elements over the canvas;
//! - [`input`]: keys, pointer and what a screen reader asks, by the numbers of the page;
//! - [`numbers`]: a number for each component told to the page, the same while it lives;
//! - [`themes`]: the themes by name.
//!
//! Nothing here calls the browser: the imports of a module are the host's.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod access;
pub mod input;
pub mod numbers;
pub mod themes;

pub use numbers::Numbers;
