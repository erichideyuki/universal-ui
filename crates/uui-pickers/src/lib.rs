// SPDX-License-Identifier: MPL-2.0

//! Pickers of universal-ui: calendar, date field, palette of colours and colour picker.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod calendar;
mod color;
mod date;
mod field;
mod palette;
mod picker;

pub use calendar::{Calendar, CalendarNames};
pub use color::{STANDARD_COLORS, Swatch, shades};
pub use date::{Date, DateFormat, DateOrder};
pub use field::DateField;
pub use palette::{Palette, Picked};
pub use picker::{ColorPicker, PickerNames};
