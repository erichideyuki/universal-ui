// SPDX-License-Identifier: MPL-2.0

//! Lists, tables and trees of universal-ui, after the WAI-ARIA "Listbox",
//! "Grid" and "Tree View" patterns. All of them paint only the rows in view.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod carry;
mod list;
#[doc(hidden)]
pub mod rows;
mod table;
mod tree;

pub use carry::MovedRows;
pub use list::{List, RowMark, RowPicture};
pub use rows::SelectionMode;
pub use table::{Column, Table};
pub use tree::{MovedNode, Tree, TreeNode};
pub use uui_controls::ListItem;
