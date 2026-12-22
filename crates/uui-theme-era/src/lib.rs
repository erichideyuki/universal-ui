// SPDX-License-Identifier: MPL-2.0

//! Era themes of universal-ui: XP-like, 7-like and the classic Windows looks.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod classic;
mod pixel;
mod seven_like;
mod xp_like;

pub use classic::*;
pub use seven_like::*;
pub use xp_like::*;
