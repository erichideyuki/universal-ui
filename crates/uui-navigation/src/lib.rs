// SPDX-License-Identifier: MPL-2.0

//! Navigation of universal-ui: tabs, menu bar, tool bar, status bar, side bar
//! and rail, navigation bar, breadcrumb, task pane, split view, the scaffold
//! and the window frame.
//!
//! Behaviour and arrangement are here; every pixel comes from the theme. The
//! frame parts (title band, caption buttons) come from the frame theme. What an
//! app gives is in logical pixels.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod breadcrumb;
mod caption;
mod frame;
mod kept;
mod menubar;
mod scaffold;
pub mod scaffold_layout;
mod sidebar;
mod split;
mod statusbar;
mod tabs;
mod taskpane;
mod toolbar;

pub use breadcrumb::Breadcrumb;
pub use caption::{CaptionButtons, caption_buttons, caption_room};
pub use frame::{Hit, WindowFrame};
pub use menubar::{Menu, MenuBar};
pub use scaffold::{BarPart, Scaffold};
pub use scaffold_layout::{BarDecl, Bg, PaneDecl, PaneWidth, RailMode, TitleBar, ToggleAt};
pub use sidebar::{NavItem, NavigationBar, SideBar, Tint};
pub use split::{Between, SplitView};
pub use statusbar::{StatusBar, StatusField};
pub use tabs::{TabField, TabItem, Tabs};
pub use taskpane::{TaskGroup, TaskItem, TaskPane};
pub use toolbar::{ToolBar, ToolItem};
