// SPDX-License-Identifier: MPL-2.0

//! Surfaces that let through what is behind a window, for a host or a shell: behind it is what other programs show, which the tree
//! does not know (what is below a layer inside one window is of `uui_core` and [`uui_scene::Target::glass`]).
//!
//! - [`Blurred`] keeps a picture of what is behind, blurred or as it is.
//! - [`Glazed`] is a target between a theme and the pixels. The theme paints its surfaces in their solid colours, as always, and each
//!   [`Pane`] says which of these colours is a glass, and how much of it is left over what is behind. So any theme may have glass, and none has to
//!   know of it. Letters and pictures are drawn over it as they are.
//!
//! Where the system itself puts windows together, as a compositor of X11 does, there is no picture ([`Below::Clear`]): the surface is painted with
//! its opacity, in pixels that have one.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

use alloc::vec::Vec;

use uui_scene::shape::{Brush, Shape, fill_round, intersect, is_empty, mix};
use uui_scene::{Axis, Image, ImageAlpha, Mask, MaskDepth, Pattern8, Rect, Rgb, Scale, Target};

/// Three components with 8 more bits each.
type Fine = [u16; 3];

/// A colour of three numbers in 1/256 of a level.
fn pack(c: [i32; 3]) -> Rgb {
    c.iter().fold(0, |p, v| p << 8 | (v >> 8).clamp(0, 255) as u32)
}

/// What is behind a surface, with the colours of near pixels mixed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Blurred {
    /// Of the picture it was made of.
    size: (i32, i32),
    /// The side of the square that each colour stands for.
    side: i32,
    cells: (i32, i32),
    colors: Vec<Fine>,
}

/// Each of `n` colours becomes the mean of those `reach` around it; past an end there is the last one.
fn mean(colors: &mut [Fine], line: &mut Vec<Fine>, from: usize, step: usize, n: usize, reach: usize) {
    line.clear();
    line.extend((0..n).map(|i| colors[from + i * step]));
    let (all, first, last) = (2 * reach as u32 + 1, line[0], line[n - 1]);
    let mut sum = [0u32; 3];
    for k in 0..3 {
        sum[k] = first[k] as u32 * (reach as u32 + 1) + (1..=reach).map(|i| u32::from(line.get(i).unwrap_or(&last)[k])).sum::<u32>();
    }
    for i in 0..n {
        let (after, before) = (line.get(i + reach + 1).unwrap_or(&last), if i >= reach { &line[i - reach] } else { &first });
        let to = &mut colors[from + i * step];
        for k in 0..3 {
            to[k] = (sum[k] / all) as u16;
            sum[k] = sum[k] + u32::from(after[k]) - u32::from(before[k]);
        }
    }
}

impl Blurred {
    /// Of a picture of `size`, row after row, blurred as far as about `reach` pixels; with 0 it is as it was. `vivid` is how strong the colours come out, of 256:
    /// a blur makes them dull, and some systems make up for it.
    pub fn new(pixels: &[Rgb], size: (i32, i32), reach: i32, vivid: i32) -> Blurred {
        let (w, h) = (size.0.max(1), size.1.max(1));
        // as coarse as cannot be seen after the blur
        let side = (reach / 5).clamp(1, 16);
        let cells = ((w + side - 1) / side, (h + side - 1) / side);
        let mut colors = Vec::with_capacity((cells.0 * cells.1) as usize);
        for y in 0..cells.1 {
            for x in 0..cells.0 {
                let (mut sum, mut n) = ([0u32; 3], 0);
                // some pixels of a large square are enough for a mean
                let step = (side / 4).max(1) as usize;
                for v in (y * side..((y + 1) * side).min(h)).step_by(step) {
                    for u in (x * side..((x + 1) * side).min(w)).step_by(step) {
                        let p = pixels.get((v * w + u) as usize).copied().unwrap_or(0);
                        sum = [sum[0] + (p >> 16 & 0xFF), sum[1] + (p >> 8 & 0xFF), sum[2] + (p & 0xFF)];
                        n += 1;
                    }
                }
                colors.push(sum.map(|s| (s * 256 / n.max(1)) as u16));
            }
        }
        let (cw, ch) = (cells.0 as usize, cells.1 as usize);
        if reach > 0 {
            // three means in a row come close to a Gaussian
            let (near, mut line) = ((reach / side / 3).max(1) as usize, Vec::new());
            for _ in 0..3 {
                (0..ch).for_each(|y| mean(&mut colors, &mut line, y * cw, 1, cw, near));
                (0..cw).for_each(|x| mean(&mut colors, &mut line, x, cw, ch, near));
            }
        }
        if vivid != 256 {
            for c in &mut colors {
                let light = (i32::from(c[0]) * 30 + i32::from(c[1]) * 59 + i32::from(c[2]) * 11) / 100;
                *c = c.map(|v| (light + (i32::from(v) - light) * vivid / 256).clamp(0, 0xFF00) as u16);
            }
        }
        Blurred { size: (w, h), side, cells, colors }
    }

    /// The same for a picture so many times larger, of which this one was a small copy.
    pub fn larger(self, times: i32) -> Blurred {
        let times = times.max(1);
        Blurred { size: (self.size.0 * times, self.size.1 * times), side: self.side * times, ..self }
    }

    /// The size of the picture it was made of.
    pub fn size(&self) -> (i32, i32) {
        self.size
    }

    /// The colours of a row from `x`, `y` on; past the picture there are those of its edge.
    pub fn row(&self, x: i32, y: i32, out: &mut [u32]) {
        self.tinted(x, y, out, 0, 0);
    }

    /// The same with a colour over them, of this opacity. Most of a surface of glass is painted here, so a pixel has no multiplication: the colours of the squares are mixed once for each square of
    /// the row, and between two of them each pixel is the one before and a step more.
    fn tinted(&self, x: i32, y: i32, out: &mut [u32], tint: Rgb, alpha: u8) {
        // the order in which the pixels of a block of 4 x 4 take the higher of two near colours: without it a slow change has steps
        const ORDER: [[i32; 4]; 4] = [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
        let (cw, side, a) = (self.cells.0, self.side, i32::from(alpha));
        let ink: [i32; 3] = [16, 8, 0].map(|s| (tint >> s & 0xFF) as i32 * 257 * a);
        // with the colour over it
        let over = |v: i32, k: usize| (v * (255 - a) + ink[k]) / 255;
        if side == 1 {
            let row = (y.clamp(0, self.cells.1 - 1) * cw) as usize;
            let mut last = (Fine::default(), 0);
            last.1 = pack(core::array::from_fn(|k| over(0, k)));
            for (i, p) in out.iter_mut().enumerate() {
                let c = self.colors[row + (x + i as i32).clamp(0, cw - 1) as usize];
                if c != last.0 {
                    last = (c, pack(core::array::from_fn(|k| over(i32::from(c[k]), k))));
                }
                *p = last.1;
            }
            return;
        }
        // the colour of a square is that of its middle
        let place = |v: i32, n: i32| {
            let v = ((2 * v + 1 - side) * 128).div_euclid(side).clamp(0, (n - 1) * 256);
            (v / 256, (v / 256 + 1).min(n - 1), v % 256)
        };
        let (y0, y1, fy) = place(y, self.cells.1);
        let order = ORDER[(y & 3) as usize].map(|o| o as u32 * 0x10_0010);
        // a square of this row, in 1/256 of a level: red and blue in one number, green in the other, so that one addition moves two of them
        let column = |cx: i32| -> [i32; 3] {
            let cx = cx.clamp(0, cw - 1);
            let (up, down) = (&self.colors[(y0 * cw + cx) as usize], &self.colors[(y1 * cw + cx) as usize]);
            core::array::from_fn(|k| {
                let v = i32::from(up[k]) + (i32::from(down[k]) - i32::from(up[k])) * fy / 256;
                ((v * (255 - a) + ink[k]) / 255).clamp(0, 0xFF00)
            })
        };
        let end = x + out.len() as i32;
        let mut at = x;
        // from the middle of a square to that of the next one
        let mut square = (2 * x - side).div_euclid(2 * side);
        let mut left = column(square);
        while at < end {
            let right = column(square + 1);
            let from = square * side + side / 2;
            let to = (from + side).min(end);
            let step: [i32; 3] = core::array::from_fn(|k| (right[k] - left[k]) / side);
            let now: [i32; 3] = core::array::from_fn(|k| left[k] + step[k] * (at - from));
            // a step back is a number that wraps, and the sum is right again: no part of it goes under nothing, nor over the most with the order
            let pair = |c: [i32; 3]| ((c[0] << 16).wrapping_add(c[2]) as u32, c[1] as u32);
            let ((mut rb, mut g), (srb, sg)) = (pair(now), pair(step));
            for p in &mut out[(at - x) as usize..(to.max(at) - x) as usize] {
                let more = order[(at & 3) as usize];
                *p = (rb.wrapping_add(more) >> 8 & 0xFF_00FF) | (g.wrapping_add(more & 0xFFFF) & 0xFF00);
                (rb, g) = (rb.wrapping_add(srb), g.wrapping_add(sg));
                at += 1;
            }
            (left, square) = (right, square + 1);
        }
    }

    fn at(&self, x: i32, y: i32) -> Rgb {
        let mut one = [0];
        self.row(x, y, &mut one);
        one[0]
    }
}

/// A colour of a theme that is a glass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Pane {
    /// The solid colour that the theme paints.
    pub solid: Rgb,
    /// The colour of the glass in its place.
    pub tint: Rgb,
    /// How much of it there is over what is behind, of 255.
    pub alpha: u8,
}

/// The glass of a whole window and of what opens from it, which an app gives to its host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Glass {
    /// The colours of menus, lists and tooltips that are a glass.
    pub popup: Vec<Pane>,
    /// Those of the window.
    pub window: Vec<Pane>,
    /// How much is left, of 255, of the changes of colour of the window, as the gloss of a title.
    pub blends: Option<u8>,
    /// As far as the blur goes, in pixels of the display; 0 is clear.
    pub reach: i32,
    /// How strong the colours come through, of 256 ([`Blurred::new`]).
    pub vivid: i32,
}

/// What is behind a surface.
#[derive(Clone, Copy)]
pub enum Below<'a> {
    /// Nothing: the pixels keep the opacity of the surface.
    Clear,
    /// This, with its first pixel at a place of the target.
    Picture(&'a Blurred, (i32, i32)),
}

/// A target that makes glass of some colours.
pub struct Glazed<'a> {
    target: &'a mut dyn Target,
    below: Below<'a>,
    panes: &'a [Pane],
    /// How much is left of a change of colour (the gloss of a title), of 255; `None` leaves it solid.
    blends: Option<u8>,
    /// Only there.
    within: Rect,
    /// Not there, for the changes of colour.
    except: Rect,
    /// Where the surface is going to be: see [`Glazed::over`].
    body: Rect,
    radius: i32,
    /// Something of it was painted.
    begun: bool,
    /// A change of colour is being painted, with this much left of it.
    blending: Option<u8>,
    /// What is a glass already, and of which colour: with nothing behind, a second time would make it less clear.
    done: Vec<(Rect, Rgb)>,
}

/// How much of a pixel is inside a corner so round, of 255: `x` and `y` are from the corner.
pub fn inside_corner(radius: i32, x: i32, y: i32) -> u8 {
    if x >= radius || y >= radius {
        return 255;
    }
    // sixteen points of it, in eighths of a pixel
    let n = (0..16).filter(|i| {
        let (dx, dy) = (radius * 8 - (x * 8 + 1 + i % 4 * 2), radius * 8 - (y * 8 + 1 + i / 4 * 2));
        dx * dx + dy * dy <= radius * radius * 64
    });
    (n.count() * 255 / 16) as u8
}

const RUN: usize = 512;

impl<'a> Glazed<'a> {
    /// Makes glass of `panes`, and of every blend of colours when `blends` has an opacity.
    pub fn new(target: &'a mut dyn Target, below: Below<'a>, panes: &'a [Pane], blends: Option<u8>) -> Glazed<'a> {
        let within = target.bounds();
        Glazed { target, below, panes, blends, within, except: [0; 4], body: [0; 4], radius: 0, begun: false, blending: None, done: Vec::new() }
    }

    /// Only inside `r`, as the title and the borders of a window.
    pub fn within(mut self, r: Rect) -> Glazed<'a> {
        self.within = r;
        self
    }

    /// Leaves the changes of colour in `r` as they are: the title of a window is a glass, and the buttons in it are not.
    pub fn except(mut self, r: Rect) -> Glazed<'a> {
        self.except = r;
        self
    }

    /// Says where the surface is going to be. A theme may paint its shadow under it too, for a solid one covers it; what comes there before the surface is left out. Its corners
    /// are as round as `radius`.
    pub fn over(mut self, body: Rect, radius: i32) -> Glazed<'a> {
        (self.body, self.radius) = (body, radius);
        self
    }

    /// How much of a pixel the surface is going to cover, of 255.
    fn covered(&self, x: i32, y: i32) -> u8 {
        let b = self.body;
        if x < b[0] || y < b[1] || x >= b[2] || y >= b[3] { 0 } else { inside_corner(self.radius, (x - b[0]).min(b[2] - 1 - x), (y - b[1]).min(b[3] - 1 - y)) }
    }

    fn pane(&self, color: Rgb) -> Option<Pane> {
        if let Some(alpha) = self.blending {
            return Some(Pane { solid: color, tint: color, alpha });
        }
        self.panes.iter().copied().find(|p| p.solid == color & 0xFF_FFFF && p.alpha < 255)
    }

    /// Paints `r` with a glass; `tint` tells the colour of each row.
    fn glaze(&mut self, r: Rect, alpha: u8, once: bool, tint: impl Fn(i32) -> Rgb) {
        let r = intersect(intersect(r, self.target.clip()), self.within);
        if is_empty(r) {
            return;
        }
        self.begun = true;
        match self.below {
            Below::Clear => {
                let color = tint(r[1]);
                if once && self.done.iter().any(|d| d.1 == color && intersect(d.0, r) == r) {
                    return;
                }
                if once {
                    self.done.push((r, color));
                }
                let mut from = r[1];
                while from < r[3] {
                    let color = tint(from);
                    let to = (from + 1..r[3]).find(|y| tint(*y) != color).unwrap_or(r[3]);
                    self.target.veil([r[0], from, r[2], to], color, alpha);
                    from = to;
                }
            }
            Below::Picture(picture, at) => {
                let mut row = [0; RUN];
                for y in r[1]..r[3] {
                    let color = tint(y);
                    for x in (r[0]..r[2]).step_by(RUN) {
                        let n = ((r[2] - x) as usize).min(RUN);
                        picture.tinted(x - at.0, y - at.1, &mut row[..n], color, alpha);
                        if self.target.mirrored() {
                            row[..n].reverse();
                        }
                        self.target.image(x, y, &Image { width: n as i32, height: 1, stride: RUN, alpha: ImageAlpha::Opaque, pixels: &row });
                    }
                }
            }
        }
    }

    /// The parts of `r` where nothing is a glass.
    fn outside(&self, r: Rect) -> [Rect; 4] {
        let c = intersect(r, self.within);
        if is_empty(c) {
            return [r, [0; 4], [0; 4], [0; 4]];
        }
        [[r[0], r[1], r[2], c[1]], [r[0], c[3], r[2], r[3]], [r[0], c[1], c[0], c[3]], [c[2], c[1], r[2], c[3]]]
    }
}

impl Target for Glazed<'_> {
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
        let Some(p) = self.pane(color) else {
            // a theme may make a border of a larger surface under the other: only its edge is seen, and a glass would show the rest
            let inner = uui_scene::shape::inset(self.body, 1);
            if !self.begun && matches!(self.below, Below::Clear) && !is_empty(intersect(r, inner)) && intersect(r, self.body) == r {
                for q in uui_scene::shape::sides_of(r, inner).into_iter().filter(|q| !is_empty(*q)) {
                    self.target.fill(q, color);
                }
                return;
            }
            return self.target.fill(r, color);
        };
        for q in self.outside(r).into_iter().filter(|q| !is_empty(*q)) {
            self.target.fill(q, color);
        }
        self.glaze(r, p.alpha, self.blending.is_none(), |_| p.tint);
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.target.pattern(r, pattern, origin, fg, bg);
    }

    fn invert(&mut self, r: Rect) {
        self.target.invert(r);
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        let Some(p) = self.pane(color).filter(|_| mask.depth == MaskDepth::A8) else {
            let r = [x, y, x + mask.width, y + mask.height];
            // the sides and the corners of a shadow come so: what of it is under the surface is taken out
            if !self.begun && color == 0 && mask.depth == MaskDepth::A8 && matches!(self.below, Below::Clear) && !is_empty(intersect(r, self.body)) {
                let clip = intersect(self.target.clip(), r);
                for py in clip[1]..clip[3] {
                    let row = &mask.bits[(py - y) as usize * mask.stride..];
                    for from in (clip[0]..clip[2]).step_by(32) {
                        let n = (clip[2] - from).min(32);
                        let bits: [u8; 32] = core::array::from_fn(|i| {
                            let px = from + i as i32;
                            if i as i32 >= n { 0 } else { (u32::from(row[(px - x) as usize]) * (255 - u32::from(self.covered(px, py))) / 255) as u8 }
                        });
                        self.target.mask(from, py, &Mask { width: n, height: 1, stride: 32, depth: MaskDepth::A8, bits: &bits }, color);
                    }
                }
                return;
            }
            return self.target.mask(x, y, mask, color);
        };
        // the soft edge of a surface, a few pixels at a time
        let clip = intersect(intersect(self.target.clip(), self.within), [x, y, x + mask.width, y + mask.height]);
        for py in clip[1]..clip[3] {
            let row = &mask.bits[(py - y) as usize * mask.stride..];
            for from in (clip[0]..clip[2]).step_by(8) {
                let n = (clip[2] - from).min(8);
                let bits = &row[(from - x) as usize..(from - x + n) as usize];
                let (color, bits): (Rgb, [u8; 8]) = match self.below {
                    Below::Clear => (p.tint, core::array::from_fn(|i| bits.get(i).map_or(0, |b| (u32::from(*b) * u32::from(p.alpha) / 255) as u8))),
                    Below::Picture(picture, at) => (mix(picture.at(from + n / 2 - at.0, py - at.1), p.tint, p.alpha), core::array::from_fn(|i| bits.get(i).copied().unwrap_or(0))),
                };
                self.target.mask(from, py, &Mask { width: n, height: 1, stride: 8, depth: MaskDepth::A8, bits: &bits }, color);
            }
        }
    }

    fn mirrored(&self) -> bool {
        self.target.mirrored()
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.target.image(x, y, image);
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        let Some(alpha) = self.blends.filter(|_| axis == Axis::Vertical && is_empty(intersect(r, self.except))) else { return self.target.gradient(r, from, to, axis) };
        let clip = self.target.clip();
        for q in self.outside(r).into_iter().filter(|q| !is_empty(*q)) {
            self.target.set_clip(intersect(clip, q));
            self.target.gradient(r, from, to, axis);
        }
        self.target.set_clip(clip);
        let high = (r[3] - r[1] - 1).max(1);
        self.glaze(r, alpha, false, |y| mix(from, to, ((y - r[1]) * 255 / high).clamp(0, 255) as u8));
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        if !self.begun && matches!(self.below, Below::Clear) && !is_empty(intersect(r, self.body)) {
            for q in uui_scene::shape::sides_of(r, self.body).into_iter().filter(|q| !is_empty(*q)) {
                self.target.veil(q, color, alpha);
            }
            return;
        }
        self.target.veil(r, color, alpha);
    }

    /// A shape comes as its fills and its masks.
    fn shape(&mut self, shape: &Shape) -> bool {
        if let Shape::Fill(r, corners, brush @ (Brush::Vertical(..) | Brush::Gloss(..) | Brush::Banded(..)), s) = *shape
            && self.blending.is_none()
            && self.blends.is_some()
            && intersect(r, self.except) != r
        {
            self.blending = self.blends;
            fill_round(self, r, corners, brush, s);
            self.blending = None;
            return true;
        }
        false
    }

    fn begin_group(&mut self, r: Rect) -> bool {
        self.target.begin_group(r)
    }

    fn end_group(&mut self, alpha: u8) {
        self.target.end_group(alpha);
    }
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use uui_render_soft::{Argb, Pixels};
    use uui_scene::shape::{Brush, Corners, Smoothing, fill_round};

    use super::*;

    const FACE: Pane = Pane { solid: 0xF3_F3F3, tint: 0xFF_FFFF, alpha: 128 };

    #[test]
    fn a_blur_of_one_colour_is_that_colour_and_an_edge_becomes_soft() {
        for reach in [0, 3, 20, 60] {
            let plain = Blurred::new(&vec![0x20_80C0; 40 * 30], (40, 30), reach, 256);
            let mut row = [0; 50];
            plain.row(-5, 12, &mut row);
            assert!(row.iter().all(|p| *p == 0x20_80C0), "{reach}: {row:X?}");
        }
        let half: Vec<u32> = (0..200 * 20).map(|i| if i % 200 < 100 { 0 } else { 0xFF_FFFF }).collect();
        let mut row = [0; 200];
        Blurred::new(&half, (200, 20), 30, 256).row(0, 10, &mut row);
        assert!(row[10] & 0xFF < 8 && row[190] & 0xFF > 247 && (100..156).contains(&(row[100] & 0xFF)), "{row:X?}");
        let small: Vec<u32> = (0..25 * 3).map(|i| if i % 25 < 12 { 0 } else { 0xFF_FFFF }).collect();
        let large = Blurred::new(&small, (25, 3), 4, 256).larger(8);
        assert_eq!((large.size(), large.at(4, 10), large.at(196, 10)), ((200, 24), 0, 0xFF_FFFF));
        assert!(row.windows(2).all(|w| (w[1] & 0xFF) + 2 >= w[0] & 0xFF));
    }

    #[test]
    fn a_colour_comes_out_stronger() {
        let strong = Blurred::new(&[0x80_6060; 16], (4, 4), 2, 512).at(1, 1);
        assert!(strong >> 16 > 0x88 && strong & 0xFF < 0x5A, "{strong:X}");
    }

    #[test]
    fn only_the_panes_let_through_what_is_behind() {
        let behind = Blurred::new(&[0; 100], (10, 10), 0, 256);
        let mut pixels = vec![0x12_3456u32; 100];
        let mut t = Pixels::new(&mut pixels, 10, 10);
        let panes = [FACE];
        let mut glass = Glazed::new(&mut t, Below::Picture(&behind, (0, 0)), &panes, None).within([0, 0, 10, 5]);
        // twice is as once
        glass.fill([0, 0, 10, 10], 0xF3_F3F3);
        glass.fill([0, 0, 10, 10], 0xF3_F3F3);
        glass.fill([0, 0, 2, 2], 0xFF_0000);
        assert_eq!([pixels[0], pixels[5], pixels[95]], [0xFF_0000, 0x80_8080, 0xF3_F3F3]);
    }

    #[test]
    fn with_nothing_behind_the_pixels_keep_the_opacity() {
        let mut pixels = vec![Argb::default(); 400];
        let mut t = Pixels::new(&mut pixels, 20, 20);
        let panes = [FACE];
        let mut glass = Glazed::new(&mut t, Below::Clear, &panes, None);
        fill_round(&mut glass, [0, 0, 20, 20], Corners::all(8), Brush::Solid(0xF3_F3F3), Smoothing::Smooth);
        glass.fill([9, 9, 12, 11], 0xF3_F3F3);
        assert_eq!((pixels[0].0, pixels[10 * 20 + 10].0 >> 24), (0, 128));
        // the corner is soft, and never less clear than the rest
        assert!(pixels.iter().all(|p| p.0 >> 24 <= 129) && pixels.iter().any(|p| (1..120).contains(&(p.0 >> 24))));
        // a shadow under it is not seen, and beside it is
        pixels.fill(Argb::default());
        let mut t = Pixels::new(&mut pixels, 20, 20);
        let mut glass = Glazed::new(&mut t, Below::Clear, &panes, None).over([0, 0, 10, 20], 0);
        glass.veil([5, 0, 15, 10], 0, 100);
        for y in 10..20 {
            glass.mask(5, y, &Mask { width: 10, height: 1, stride: 10, depth: MaskDepth::A8, bits: &[100; 10] }, 0);
        }
        glass.fill([0, 0, 10, 20], 0xF3_F3F3);
        glass.veil([0, 0, 2, 2], 0, 100);
        assert_eq!([pixels[7], pixels[12], pixels[15], pixels[0]].map(|p| p.0 >> 24 > 128), [false, false, false, true]);
        assert_eq!((pixels[19 * 20 + 7].0 >> 24, pixels[19 * 20 + 12].0 >> 24), (128, 100));
        assert_eq!((pixels[7].0 >> 24, pixels[12].0 >> 24, pixels[15].0 >> 24), (128, 100, 0));
        // a gloss is less clear where another one is over it
        pixels.fill(Argb::default());
        let mut t = Pixels::new(&mut pixels, 20, 20);
        let mut glass = Glazed::new(&mut t, Below::Clear, &panes, Some(100)).except([0, 10, 20, 20]);
        fill_round(&mut glass, [0, 0, 20, 10], Corners::NONE, Brush::Vertical(0, 0xFF_FFFF), Smoothing::Hard);
        fill_round(&mut glass, [5, 2, 8, 8], Corners::NONE, Brush::Vertical(0xFF_FFFF, 0), Smoothing::Hard);
        fill_round(&mut glass, [5, 12, 8, 18], Corners::NONE, Brush::Vertical(0xFF_FFFF, 0), Smoothing::Hard);
        glass.fill([10, 2, 12, 4], 0xFF_0000);
        let alpha = |x: usize, y: usize| pixels[y * 20 + x].0 >> 24;
        assert_eq!([alpha(0, 5), alpha(10, 3), alpha(6, 14), alpha(0, 15)], [100, 255, 255, 0]);
        assert!((150..190).contains(&alpha(6, 4)));
    }
}
