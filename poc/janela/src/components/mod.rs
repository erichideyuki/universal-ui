// SPDX-License-Identifier: MPL-2.0
//! The shared components of the POC: the behaviour, the geometry and the text of a control live here once; what it
//! looks like in each theme is `theme::PartPainter`'s. A component takes rectangles, states, labels, items, the fonts
//! and a theme reference; it never reads the state of an app and never imports `lite.rs` or `configurator.rs`.
//!
//! - `menu`: the popup menu (destination: `uui-overlays`);
//! - `select`: the drop-down, closed field and the menu it opens (destination: `uui-inputs`).
pub mod menu;
pub mod select;
