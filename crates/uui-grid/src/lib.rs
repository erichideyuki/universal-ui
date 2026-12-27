// SPDX-License-Identifier: MPL-2.0

//! The data grid of universal-ui, after the WAI-ARIA "Grid" pattern.
//!
//! It holds no data: a [`GridSource`] is asked for the value of a cell when the
//! cell is seen, so the number of rows costs nothing, and neither do columns out
//! of view.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod arrange;
mod column;
mod filter;
mod filter_row;
mod fold;
mod grid;
mod peek;
mod value;

pub use arrange::Sort;
pub use column::{ColumnKind, Fixed, GridColumn};
pub use filter::{Filter, Test};
pub use filter_row::FilterRow;
pub use grid::{AfterSort, Grid, Sorting};
pub use value::{Formats, GridSource, CellValue};
pub use uui_pickers::{Date, DateFormat, DateOrder};
