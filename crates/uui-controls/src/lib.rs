// SPDX-License-Identifier: MPL-2.0

//! Basic controls of universal-ui: labels, buttons, boxes, switches, sliders,
//! progress, badges, dividers, avatars and icons.
//!
//! A component holds state and behaviour and asks the theme for every pixel.
//! What it does comes out as [`uui_core::UiEvent`]s.
//!
//! [`Button`] and [`Label`] have the names of items `uui_core` re-exports (the
//! pointer button and the label colour of a part): import them by name.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod button;
mod common;
mod deco;
mod drawing;
mod group;
mod icon;
mod item;
pub mod items;
mod label;
mod loading;
mod range;
mod toggle;

pub use button::{Button, Fab, IconButton, ToolGroup};
pub use deco::{Avatar, Badge, Divider, draw_avatar, initials, paint_mark_line};
pub use drawing::{Drawing, Letter, draw_drawing};
pub use group::{ButtonGroup, GroupButton};
pub use icon::*;
pub use item::{ListItem, RowAction};
pub use label::{Label, draw_lines};
pub use loading::LoadingIndicator;
pub use range::{Progress, Slider};
pub use toggle::{CheckBox, RadioGroup, Switch};
