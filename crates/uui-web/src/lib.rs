// SPDX-License-Identifier: MPL-2.0

//! The ribbon of `universal-ui` for a page that has its own document, as a WebAssembly module: `uui-web.wasm`. The script that
//! goes with it is `bindings/web`.
//!
//! The window of the engine is as large as the editor of the page, and only what holds something of the ribbon gets a canvas: the
//! strip, each loose toolbar, the line of a drop, and what is open. The page asks where they are ([`exports::uui_frame`]) and has
//! each one painted ([`exports::uui_paint`]).
//!
//! - [`exports`]: the functions the page calls;
//! - [`page`]: those of the page that are called here;
//! - [`tape`]: what the page tells as bytes: a ribbon, changes of its state, a menu;
//! - `stage`: one ribbon.

#![warn(missing_docs)]

pub mod exports;
pub mod page;
mod stage;
pub mod tape;
