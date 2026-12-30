// SPDX-License-Identifier: MPL-2.0

//! Drawing by program: a [`Painter`] over any [`Target`](uui_scene::Target) of `universal-ui` (`docs/drawing.md`).
//!
//! ```
//! use uui_paint::{Brush, Cache, Color, FillRule, Painter, Path, Stroke};
//! use uui_render_soft::Pixels;
//!
//! let mut pixels = vec![0xFF_FFFF; 40 * 40];
//! let mut target = Pixels::new(&mut pixels, 40, 40);
//! let mut cache = Cache::new();
//! let mut p = Painter::new(&mut target, &mut cache);
//! let mut path = Path::new();
//! path.move_to(5.0, 35.0).line_to(20.0, 5.0).line_to(35.0, 35.0).close();
//! p.fill(&path, &Brush::Solid(Color::rgb(0xFFCC00)), FillRule::NonZero);
//! p.stroke(&path, &Brush::Solid(Color::rgb(0x000000)), &Stroke::new(2.0));
//! drop(p);
//! assert_eq!(pixels[25 * 40 + 20], 0xFFCC00);
//! ```
//!
//! What is drawn becomes coverage, a row at a time, and goes to the operations every target has. There is no buffer of
//! the window.
//!
//! **The same pixels on every machine.** A place is given in `f64` and goes through the transform with the four
//! operations of IEEE 754 only; from there on everything is in whole numbers. No function of the platform is called,
//! not even a square root, and nothing depends on the processor.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod brush;
mod clip;
mod glyph;
mod math;
mod out;
mod painter;
mod path;
mod raster;
mod stroke;
mod svg;

pub use brush::{Brush, Color, Filter, Stop};
pub use glyph::{Cache, Glyph, GlyphSource, TEXT_CONTRAST};
pub use math::{Fit, Matrix};
pub use painter::Painter;
pub use path::Path;
pub use raster::FillRule;
pub use stroke::{Cap, Join, Stroke};

/// A rectangle as `[left, top, right, bottom]`, as [`uui_scene::Rect`] but in the units of the drawing.
pub type RectF = [f64; 4];
