// SPDX-License-Identifier: MPL-2.0

//! An off-screen pixel surface and the rectangle type shared by the drawing routines.

/// A rectangle as `[left, top, right, bottom]`, right and bottom exclusive.
pub type Rect = [i32; 4];

/// Converts a COLORREF (`0x00BBGGRR`) to the canvas pixel format (`0x00RRGGBB`).
pub(crate) const fn pixel(colorref: u32) -> u32 {
    (colorref & 0xFF) << 16 | (colorref & 0xFF00) | ((colorref >> 16) & 0xFF)
}

/// A rectangular surface of 32-bit pixels (`0x00RRGGBB`) with a clip rectangle.
///
/// The caller owns the buffer. Painting never allocates and never touches a
/// pixel outside the clip, so the same routines serve a whole-window paint and a
/// partial repaint.
pub struct Canvas<'a> {
    pixels: &'a mut [u32],
    width: i32,
    height: i32,
    clip: Rect,
}

impl<'a> Canvas<'a> {
    /// Wraps `pixels` as a `width` by `height` surface.
    ///
    /// # Panics
    ///
    /// Panics if a dimension is negative or if `pixels.len()` is not
    /// `width * height`.
    #[must_use]
    pub fn new(pixels: &'a mut [u32], width: i32, height: i32) -> Self {
        assert!(
            width >= 0 && height >= 0,
            "canvas dimensions must be non-negative"
        );
        assert_eq!(
            pixels.len(),
            (width as usize) * (height as usize),
            "pixel buffer does not match the canvas dimensions"
        );
        Self {
            pixels,
            width,
            height,
            clip: [0, 0, width, height],
        }
    }

    /// The surface width in pixels.
    #[must_use]
    pub const fn width(&self) -> i32 {
        self.width
    }

    /// The surface height in pixels.
    #[must_use]
    pub const fn height(&self) -> i32 {
        self.height
    }

    /// Restricts painting to `rect`, intersected with the surface bounds.
    ///
    /// Passing the whole surface restores the unrestricted clip.
    pub fn set_clip(&mut self, rect: Rect) {
        self.clip = [
            rect[0].max(0),
            rect[1].max(0),
            rect[2].min(self.width),
            rect[3].min(self.height),
        ];
    }

    /// The whole pixel buffer, `0x00RRGGBB`, row by row from the top.
    #[must_use]
    pub const fn pixels(&self) -> &[u32] {
        self.pixels
    }

    fn clipped(&self, rect: Rect) -> Option<Rect> {
        let clipped = [
            rect[0].max(self.clip[0]),
            rect[1].max(self.clip[1]),
            rect[2].min(self.clip[2]),
            rect[3].min(self.clip[3]),
        ];
        if clipped[0] < clipped[2] && clipped[1] < clipped[3] {
            Some(clipped)
        } else {
            None
        }
    }

    /// Fills `rect` with a COLORREF.
    pub fn fill(&mut self, rect: Rect, colorref: u32) {
        let Some([x0, y0, x1, y1]) = self.clipped(rect) else {
            return;
        };
        let color = pixel(colorref);
        let width = self.width as usize;
        let span = (x1 - x0) as usize;
        for y in y0..y1 {
            let start = y as usize * width + x0 as usize;
            self.pixels[start..start + span].fill(color);
        }
    }

    /// Inverts every pixel of `rect` (255 minus each of red, green and blue).
    ///
    /// The reference uses this for the selected system-menu box. The rule is
    /// bridge spec w311, T-16: each component becomes 255 minus it.
    pub fn invert(&mut self, rect: Rect) {
        let Some([x0, y0, x1, y1]) = self.clipped(rect) else {
            return;
        };
        let width = self.width as usize;
        for y in y0..y1 {
            let row = y as usize * width;
            for pixel in &mut self.pixels[row + x0 as usize..row + x1 as usize] {
                *pixel ^= 0x00FF_FFFF;
            }
        }
    }

    /// Blends a COLORREF over every pixel of `rect` with `alpha` (0 leaves the
    /// pixel, 255 replaces it), per channel and rounded to the nearest value.
    ///
    /// The 10/11 frame uses it for its translucent border, drawn over whatever
    /// the caller put behind the window.
    pub fn blend(&mut self, rect: Rect, colorref: u32, alpha: u8) {
        let Some([x0, y0, x1, y1]) = self.clipped(rect) else {
            return;
        };
        let over = pixel(colorref);
        let a = u32::from(alpha);
        let width = self.width as usize;
        for y in y0..y1 {
            let row = y as usize * width;
            for pixel in &mut self.pixels[row + x0 as usize..row + x1 as usize] {
                let mut out = 0;
                for shift in [16, 8, 0] {
                    let below = (*pixel >> shift) & 0xFF;
                    let above = (over >> shift) & 0xFF;
                    out |= ((above * a + below * (255 - a) + 127) / 255) << shift;
                }
                *pixel = out;
            }
        }
    }

    /// Draws the one-pixel outline of `rect`.
    pub fn outline(&mut self, rect: Rect, colorref: u32) {
        let [x0, y0, x1, y1] = rect;
        self.fill([x0, y0, x1, y0 + 1], colorref);
        self.fill([x0, y1 - 1, x1, y1], colorref);
        self.fill([x0, y0, x0 + 1, y1], colorref);
        self.fill([x1 - 1, y0, x1, y1], colorref);
    }

    /// Draws a horizontal one-pixel line from `x0` (inclusive) to `x1` (exclusive).
    pub fn line_h(&mut self, x0: i32, x1: i32, y: i32, colorref: u32) {
        self.fill([x0, y, x1, y + 1], colorref);
    }

    /// Draws a vertical one-pixel line from `y0` (inclusive) to `y1` (exclusive).
    pub fn line_v(&mut self, x: i32, y0: i32, y1: i32, colorref: u32) {
        self.fill([x, y0, x + 1, y1], colorref);
    }
}
