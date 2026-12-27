// SPDX-License-Identifier: MPL-2.0

//! Fields of universal-ui: text, search, number, select, combo box, chips and
//! segmented buttons.
//!
//! A component holds state and behaviour and asks the theme for every pixel.
//! Dates are in `uui-pickers`.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod area;
mod chip;
mod chip_set;
mod edit;
mod field;
mod segmented;
mod select;
mod text;

pub use area::TextArea;
pub use chip::{Chip, ChipField};
pub use chip_set::ChipSet;
pub use edit::Case;
pub use segmented::SegmentedButton;
pub use select::{ComboBox, Select};
pub use text::{NumberField, SearchField, TextField};
