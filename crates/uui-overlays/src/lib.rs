// SPDX-License-Identifier: MPL-2.0

//! Layers of universal-ui: menus, popup lists, dialogs, snackbars, popovers.
//!
//! Every overlay is a [`uui_core::Widget`] that lives in a layer of the
//! [`uui_core::Ui`] tree. Behaviour and geometry are here; every pixel comes
//! from the theme.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod corners;
mod dialog;
mod fab_menu;
mod menu;
mod popup_list;
mod snackbar;
mod split;
mod surface;

pub use dialog::{ButtonRole, Dialog, DialogButton, DialogNodes, DialogShape};
pub use fab_menu::FabMenu;
pub use menu::{APP_ICONS, Content, LiveEntries, MenuButton, MenuEntry, MenuPopup, draw_glyph};
pub use popup_list::{ItemPainter, ItemPlace, PaintedItem, PopupList};
pub use snackbar::Snackbar;
pub use split::SplitButton;
pub use surface::{Drawer, Popover};
