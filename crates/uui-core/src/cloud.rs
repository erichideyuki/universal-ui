// SPDX-License-Identifier: MPL-2.0

//! What a translucent layer shows of what is below it ([`crate::Glass`]).
//!
//! The blur of such a surface is wide: 30 pixels, many times a letter. So nothing sharp of what is below can be seen, and no pixels of it
//! are kept: it is drawn once more on [`Averages`], a grid with the mean colour of each square of 8 pixels, which is then blurred. A popup of
//! 300 by 400 needs some 3,000 colours. The grid is made again only when something below the layer changes.

use alloc::vec::Vec;

use uui_scene::shape::{Brush, Corners, Smoothing, fill_round, inset, intersect, is_empty, mix};
use uui_scene::{Axis, Image, ImageAlpha, Mask, MaskDepth, Pattern8};
use uui_theme::Glass;

use crate::{Rect, Rgb, Scale, Target};

/// Side of a square of the grid, in logical pixels.
const SQUARE: i32 = 8;

/// A colour with 8 more bits in each channel.
type Fine = [i32; 3];

fn fine(c: Rgb) -> Fine {
    [16, 8, 0].map(|s| ((c >> s & 0xFF) << 8) as i32)
}

/// How much of a pixel a mask covers.
fn coverage(mask: &Mask<'_>, x: i32, y: i32) -> u8 {
    let row = &mask.bits[y as usize * mask.stride..];
    let x = x as usize;
    match mask.depth {
        MaskDepth::A1 => if row[x / 8] >> (7 - x % 8) & 1 == 1 { 255 } else { 0 },
        MaskDepth::A8 => row[x],
    }
}

/// The mean colours of what is drawn, in squares.
pub(crate) struct Averages {
    r: Rect,
    clip: Rect,
    scale: Scale,
    side: i32,
    size: (i32, i32),
    cells: Vec<Fine>,
}

impl Averages {
    /// Of what is in `r`; `back` is where nothing is drawn.
    pub fn new(r: Rect, scale: Scale, back: Rgb) -> Averages {
        let side = scale.px(SQUARE).max(1);
        let size = ((r[2] - r[0] + side - 1) / side, (r[3] - r[1] + side - 1) / side);
        Averages { r, clip: r, scale, side, size, cells: alloc::vec![fine(back); (size.0 * size.1).max(0) as usize] }
    }

    /// Mixes `color` in each square by how much of it `r` covers, and `share` of 255.
    fn lay(&mut self, r: Rect, color: Rgb, share: i64) {
        let r = intersect(r, self.clip);
        if is_empty(r) || share <= 0 {
            return;
        }
        let (side, c) = (self.side, fine(color));
        let r = [r[0] - self.r[0], r[1] - self.r[1], r[2] - self.r[0], r[3] - self.r[1]];
        let all = i64::from(side) * i64::from(side) * 255;
        for row in r[1] / side..=(r[3] - 1) / side {
            let high = r[3].min((row + 1) * side) - r[1].max(row * side);
            for column in r[0] / side..=(r[2] - 1) / side {
                let wide = r[2].min((column + 1) * side) - r[0].max(column * side);
                let part = i64::from(wide) * i64::from(high) * share;
                for (to, from) in self.cells[(row * self.size.0 + column) as usize].iter_mut().zip(c) {
                    *to += (i64::from(from - *to) * part / all) as i32;
                }
            }
        }
    }

    /// Three means in a row, across and down, come close to a Gaussian of 30 pixels: 3.8 squares.
    pub fn blurred(mut self) -> Cloud {
        let (w, h) = (self.size.0 as usize, self.size.1 as usize);
        let mut line = Vec::new();
        for reach in [3, 3, 4] {
            for y in 0..h {
                mean(&mut self.cells, &mut line, y * w, 1, w, reach);
            }
            for x in 0..w {
                mean(&mut self.cells, &mut line, x, w, h, reach);
            }
        }
        Cloud { r: self.r, side: self.side, size: self.size, cells: self.cells }
    }
}

/// Each of `n` colours becomes the mean of those `reach` around it; past an end there is the last one.
fn mean(cells: &mut [Fine], line: &mut Vec<Fine>, from: usize, step: usize, n: usize, reach: i32) {
    line.clear();
    line.extend((0..n).map(|i| cells[from + i * step]));
    let at = |i: i32| line[i.clamp(0, n as i32 - 1) as usize];
    let mut sum = [0; 3];
    for i in -reach..=reach {
        sum = core::array::from_fn(|k| sum[k] + at(i)[k]);
    }
    for i in 0..n as i32 {
        cells[from + i as usize * step] = sum.map(|s| s / (2 * reach + 1));
        sum = core::array::from_fn(|k| sum[k] + at(i + reach + 1)[k] - at(i - reach)[k]);
    }
}

impl Target for Averages {
    fn bounds(&self) -> Rect {
        self.r
    }

    fn scale(&self) -> Scale {
        self.scale
    }

    fn clip(&self) -> Rect {
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        self.clip = intersect(clip, self.r);
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        self.lay(r, color, 255);
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, _: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        let set: u32 = pattern.iter().map(|row| row.count_ones()).sum();
        if let Some(bg) = bg {
            self.lay(r, bg, 255);
        }
        self.lay(r, fg, i64::from(set) * 255 / 64);
    }

    fn invert(&mut self, _: Rect) {}

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        let r = intersect([x, y, x + mask.width, y + mask.height], self.clip);
        // in pieces of the squares it is over
        let mut top = r[1];
        while top < r[3] {
            let foot = r[3].min(self.r[1] + ((top - self.r[1]) / self.side + 1) * self.side);
            let mut left = r[0];
            while left < r[2] {
                let right = r[2].min(self.r[0] + ((left - self.r[0]) / self.side + 1) * self.side);
                let covered: i64 = (top..foot).flat_map(|py| (left..right).map(move |px| (px, py))).map(|(px, py)| i64::from(coverage(mask, px - x, py - y))).sum();
                let area = i64::from(right - left) * i64::from(foot - top);
                self.lay([left, top, right, foot], color, covered / area.max(1));
                left = right;
            }
            top = foot;
        }
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        // which way it is turned cannot be seen
        self.mask(x, y, mask, color);
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        let r = intersect([x, y, x + image.width, y + image.height], self.clip);
        // one pixel in each piece of 4 is enough for a mean
        for top in (r[1]..r[3]).step_by(4) {
            for left in (r[0]..r[2]).step_by(4) {
                let p = image.pixels[(top - y) as usize * image.stride + (left - x) as usize];
                let alpha = if image.alpha == ImageAlpha::Opaque { 255 } else { p >> 24 };
                if alpha > 0 {
                    // premultiplied: the colour is back at its own strength
                    let c = [16, 8, 0].iter().fold(0, |c, s| c | ((p >> s & 0xFF) * 255 / alpha).min(255) << s);
                    self.lay([left, top, r[2].min(left + 4), r[3].min(top + 4)], c, i64::from(alpha));
                }
            }
        }
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        let (a, b) = if axis == Axis::Vertical { (1, 3) } else { (0, 2) };
        let whole = (r[b] - r[a]).max(1);
        for at in (r[a]..r[b]).step_by(self.side as usize) {
            let mut piece = r;
            (piece[a], piece[b]) = (at, (at + self.side).min(r[b]));
            let middle = (piece[a] + piece[b]) / 2 - r[a];
            self.lay(piece, mix(from, to, (middle * 255 / whole).clamp(0, 255) as u8), 255);
        }
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.lay(r, color, i64::from(alpha));
    }
}

/// The blurred colours below a layer.
pub(crate) struct Cloud {
    r: Rect,
    side: i32,
    size: (i32, i32),
    cells: Vec<Fine>,
}

impl Cloud {
    /// How far from a layer what is below it still counts, in logical pixels.
    pub const REACH: i32 = 90;

    /// What of the window it was made of.
    pub fn area(&self) -> Rect {
        self.r
    }

    /// The colours a glass makes of them, one for each square.
    fn through(&self, glass: &Glass) -> Vec<Fine> {
        self.cells.iter().map(|c| seen(*c, glass)).collect()
    }

    /// Between the four squares around a pixel, in 1/65536 of a level.
    fn at(&self, colors: &[Fine], x: i32, y: i32) -> Fine {
        let place = |v: i32, from: i32, n: i32| {
            // the colour of a square is that of its middle
            let v = ((2 * (v - from) + 1 - self.side) * 128 / self.side).clamp(0, (n - 1) * 256);
            ((v / 256) as usize, ((v / 256 + 1).min(n - 1)) as usize, v % 256)
        };
        let ((x0, x1, fx), (y0, y1, fy)) = (place(x, self.r[0], self.size.0), place(y, self.r[1], self.size.1));
        let w = self.size.0 as usize;
        let [a, b, c, d] = [y0 * w + x0, y0 * w + x1, y1 * w + x0, y1 * w + x1].map(|i| colors[i]);
        core::array::from_fn(|k| {
            let (top, foot) = (a[k] * 256 + (b[k] - a[k]) * fx, c[k] * 256 + (d[k] - c[k]) * fx);
            // 24 bits, less 8 for the second mix
            (top >> 8) * 256 + ((foot >> 8) - (top >> 8)) * fy
        })
    }
}

/// How light a colour is, as the blend modes of the W3C count it.
fn light(c: Fine) -> i32 {
    (c[0] * 30 + c[1] * 59 + c[2] * 11) / 100
}

/// `c` with the lightness `to`: `SetLum` of the W3C recommendation "Compositing and Blending".
fn with_light(c: Fine, to: i32) -> Fine {
    const FULL: i32 = 255 << 8;
    let by = to - light(c);
    let c = c.map(|v| v + by);
    let (l, low, high) = (light(c), c.into_iter().min().unwrap_or(0), c.into_iter().max().unwrap_or(0));
    let near = |v: i32, room: i32, reach: i32| l + (i64::from(v - l) * i64::from(room) / i64::from(reach.max(1))) as i32;
    if low < 0 {
        c.map(|v| near(v, l, l - low))
    } else if high > FULL {
        c.map(|v| near(v, FULL - l, high - l))
    } else {
        c
    }
}

/// What a glass makes of a blurred colour: most of its lightness goes to that of the glass, and then a share of its hue.
fn seen(c: Fine, glass: &Glass) -> Fine {
    let part = |a: Fine, b: Fine, share: u8| -> Fine { core::array::from_fn(|k| a[k] + (b[k] - a[k]) * i32::from(share) / 255) };
    let c = part(c, with_light(c, light(fine(glass.light))), glass.light_share);
    part(c, with_light(fine(glass.tint), light(c)), glass.tint_share)
}

/// A number for each pixel, the same at every paint.
fn grain(x: i32, y: i32) -> i32 {
    let n = (x as u32).wrapping_mul(0x9E37_79B1).wrapping_add((y as u32).wrapping_mul(0x5851_F42D));
    let n = (n ^ (n >> 15)).wrapping_mul(0x2C1B_3C6D);
    ((n ^ (n >> 12)) >> 16 & 0xFF) as i32
}

/// The target of a translucent layer: it knows what is below.
pub(crate) struct Clouded<'a> {
    pub target: &'a mut dyn Target,
    cloud: &'a Cloud,
    glass: Glass,
    colors: Vec<Fine>,
    /// From what is drawn to the window: a layer on its way shows what is below where it is.
    by: (i32, i32),
}

impl<'a> Clouded<'a> {
    pub fn new(target: &'a mut dyn Target, cloud: &'a Cloud, glass: Glass, by: (i32, i32)) -> Clouded<'a> {
        Clouded { target, cloud, glass, colors: cloud.through(&glass), by }
    }

    fn color(&self, x: i32, y: i32) -> Rgb {
        let (x, y) = (x + self.by.0, y + self.by.1);
        let (c, noise) = (self.cloud.at(&self.colors, x, y), grain(x, y));
        c.iter().fold(0, |all, v| {
            let v = v + ((noise * 65536 - v) >> 8) * i32::from(self.glass.grain) / 255 * 256;
            all << 8 | ((v + 32768) >> 16).clamp(0, 255) as u32
        })
    }
}

impl Target for Clouded<'_> {
    fn glass(&mut self, r: Rect, radius: i32, smoothing: Smoothing) -> bool {
        const RUN: usize = 64;
        if is_empty(r) {
            return true;
        }
        // the corners have one colour: they are a few pixels
        let radius = radius.clamp(0, (r[2] - r[0]).min(r[3] - r[1]) / 2);
        let whole = self.target.clip();
        let clip = intersect(whole, r);
        if radius > 0 {
            let corners = [[r[0], r[1]], [r[2] - radius, r[1]], [r[0], r[3] - radius], [r[2] - radius, r[3] - radius]];
            for [x, y] in corners {
                let part = intersect(clip, [x, y, x + radius, y + radius]);
                if !is_empty(part) {
                    let color = self.color(x + radius / 2, y + radius / 2);
                    self.target.set_clip(part);
                    fill_round(self.target, r, Corners::all(radius), Brush::Solid(color), smoothing);
                }
            }
            self.target.set_clip(whole);
        }
        let mut row = [0; RUN];
        for y in clip[1]..clip[3] {
            // how far from the sides the whole pixels of this row are
            let d = (radius - (y - r[1]).min(r[3] - 1 - y)).max(0);
            let side = if d == 0 { 0 } else { (0..radius).find(|x| (radius - x) * (radius - x) + d * d <= radius * radius).unwrap_or(radius) };
            let (from, to) = (clip[0].max(r[0] + side), clip[2].min(r[2] - side));
            for x in (from..to).step_by(RUN) {
                let n = ((to - x) as usize).min(RUN);
                for (i, p) in row[..n].iter_mut().enumerate() {
                    *p = self.color(x + i as i32, y);
                }
                // an image keeps its sides in a window that is turned over
                if self.target.mirrored() {
                    row[..n].reverse();
                }
                self.target.image(x, y, &Image { width: n as i32, height: 1, stride: RUN, alpha: ImageAlpha::Opaque, pixels: &row });
            }
        }
        true
    }

    fn anchored(&mut self) -> Option<&mut u8> {
        self.target.anchored()
    }

    fn bounds(&self) -> Rect {
        self.target.bounds()
    }

    fn scale(&self) -> Scale {
        self.target.scale()
    }

    fn clip(&self) -> Rect {
        self.target.clip()
    }

    fn set_clip(&mut self, clip: Rect) {
        self.target.set_clip(clip);
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        self.target.fill(r, color);
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.target.pattern(r, pattern, origin, fg, bg);
    }

    fn invert(&mut self, r: Rect) {
        self.target.invert(r);
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask(x, y, mask, color);
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.target.mask_back(x, y, mask, color);
    }

    fn mirrored(&self) -> bool {
        self.target.mirrored()
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.target.image(x, y, image);
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.target.gradient(r, from, to, axis);
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.target.veil(r, color, alpha);
    }

    fn shape(&mut self, shape: &uui_scene::shape::Shape) -> bool {
        self.target.shape(shape)
    }

    fn polygon(&mut self, points: &[(i32, i32)], color: Rgb, smoothing: Smoothing) -> bool {
        self.target.polygon(points, color, smoothing)
    }

    fn begin_group(&mut self, r: Rect) -> bool {
        self.target.begin_group(r)
    }

    fn end_group(&mut self, alpha: u8) {
        self.target.end_group(alpha);
    }
}

/// What of a window counts for a layer in `r`.
pub(crate) fn below(r: Rect, window: Rect, scale: Scale) -> Rect {
    intersect(inset(r, -scale.px(Cloud::REACH)), window)
}
