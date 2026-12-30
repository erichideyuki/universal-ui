// SPDX-License-Identifier: MPL-2.0

//! Software renderer of `universal-ui` (`docs/tecnica-de-desenho.md` §3.1).
//!
//! - [`Bands`] is what a host uses: it paints what changed in a small buffer, a
//!   strip at a time, and no buffer has the size of the window.
//! - [`Pixels`] is a buffer that implements [`Target`](uui_scene::Target), for a
//!   whole image.
//! - [`paint_clear`] paints what is seen through, a popup with a shadow, with the
//!   opacity of each pixel, and [`straight`] makes it that of a canvas.
//! - [`slide`] moves pixels inside a buffer that a host keeps.
//!
//! Both write the format of the screen, a [`Pixel`]: `u32` for `0x00RRGGBB`,
//! [`Rgba`] for the canvas of a browser and [`Rgb565`] for 16 bits. [`Argb`] is
//! for a picture that is drawn apart.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod bands;
mod clear;
mod pixel;
mod pixels;
mod scene;
mod slide;

pub use bands::Bands;
pub use clear::{paint_clear, straight};
pub use pixel::{Argb, Pixel, Rgb565, Rgba};
pub use pixels::Pixels;
pub use slide::slide;
