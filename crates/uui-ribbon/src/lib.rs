// SPDX-License-Identifier: MPL-2.0

//! A ribbon, and the movable toolbars it collapses into (`docs/ribbon.md`).
//!
//! The app describes its commands once, in tabs and groups, and both forms are
//! made of it. A command has one state, wherever it is seen.
//!
//! ```ignore
//! let nodes = Ribbon::new("Letter", tabs)
//!     .arrangement(Arrangement::new().top(&["clipboard", "font"]))
//!     .build(&mut ui, root);
//! ui.add(nodes.content, document);
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod bar;
mod dock;
mod ends;
pub mod fit;
mod live;
mod menus;
mod model;
mod panel;
mod place;
mod popup;
mod ribbon;
mod strip;
mod tools;

pub use live::{Asked, LineKey, SlotSeen, Surface, SurfaceKey};
pub use model::{AskMenu, BarsPer, Cell, Choice, Cover, Form, Opens, OverBars, Own, RibbonGroup, RibbonTab, SlotWidth, Tool, ToolIcon, ToolKind};
pub use place::{Arrangement, DockSeen, Docked, DropAt, Loose, Place, Sight, drop_at};
pub use ribbon::{Ribbon, RibbonNodes};
