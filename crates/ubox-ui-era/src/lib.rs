// SPDX-License-Identifier: MPL-2.0

//! Era visual themes for `universal-ui`.
//!
//! The module is the reusable drawing half of the UniversalBox `Visual`:
//!
//! - the selection between native, 3.11, 9x, XP, 7 and 10/11
//!   ([`EraVisual`]);
//! - the built-in system palettes ([`Palette`]) and the host palette entry;
//! - the drawing of the six control families the reference covers
//!   ([`Theme::push`], [`Theme::checkbox`], [`Theme::radio`], [`Theme::group`],
//!   [`Theme::field_frame`] and [`Theme::drop_button`]);
//! - the 3.11 window frame drawing (border variants, caption, pressed and
//!   restore caption buttons, selected system-menu box), as a choice separate
//!   from the controls ([`paint_311`]);
//! - the 10/11 window frame (measures per DPI, border, rounded corners, title
//!   bar, caption buttons with hover, press, inactive, accent and disabled
//!   close, maximized layout and hit-test), from the bridge spec w11/01
//!   ([`Frame10Layout`], [`paint_10`]).
//!
//! It carries no process, personality or guest-memory concept, no font and no
//! common-component behaviour: the caller owns state, hit-testing, keyboard,
//! text, menus and the host painter. The contract and the provenance are in
//! `docs/era-visuals.md` and `crates/ubox-ui-era/ORIGEM.md`.
//!
//! # Example
//!
//! ```
//! use ubox_ui_era::{Canvas, EraVisual, Palette, PushState, Theme};
//!
//! let mut pixels = [0_u32; 64 * 24];
//! let mut canvas = Canvas::new(&mut pixels, 64, 24);
//! let theme = Theme::new(EraVisual::W311, Palette::W311);
//! canvas.fill([0, 0, 64, 24], theme.face());
//! let text_offset =
//!     theme.push(&mut canvas, [8, 4, 56, 20], PushState::default(), theme.face());
//! assert_eq!(text_offset, 0);
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod canvas;
mod frame10;
mod frame311;
mod palette;
mod visual;

pub use canvas::{Canvas, Rect};
pub use frame10::{
    CLOSE_HOVER, DEFAULT_ACCENT, FRAME10_DPIS, Frame10Button, Frame10ButtonState, Frame10Colors,
    Frame10Layout, Frame10Metrics, Frame10Part, Frame10Shadow, Frame10State, Frame10Style,
    Frame10Text, Frame10WindowState, HOVER_FADE_IN_MS, HOVER_FADE_OUT_MS,
    caption_button_width_for_dpi, hover_level, paint_10, rgb,
};
pub use frame311::{
    CAPTION_BUTTON_WIDTH, CAPTION_HEIGHT, FRAME_WIDTH, Frame311Border, Frame311Button,
    Frame311Layout, Frame311State, Frame311Style, Frame311Text, Frame311WindowState,
    MENU_BAR_HEIGHT, THIN_FRAME_WIDTH, paint_311,
};
pub use palette::{ColorIndex, Palette};
pub use visual::{CheckState, EraVisual, Painter, PushState, Theme};
