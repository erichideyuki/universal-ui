// SPDX-License-Identifier: MPL-2.0

//! Surfaces of universal-ui: cards, group boxes, expansion panels, and a place where the app draws.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod canvas;
mod card;
mod expander;
mod group;

use uui_core::UNBOUNDED;

pub use canvas::{Canvas, Draw};
pub use card::Card;
pub use expander::{Expander, close_others};
pub use group::GroupBox;

/// What is left of a limit after `used`; no limit stays no limit.
fn left(limit: i32, used: i32) -> i32 {
    if limit >= UNBOUNDED { limit } else { (limit - used).max(0) }
}
