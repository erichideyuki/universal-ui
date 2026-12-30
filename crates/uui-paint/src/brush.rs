// SPDX-License-Identifier: MPL-2.0

//! What a shape is filled with.

use alloc::vec::Vec;

use uui_scene::{Image, ImageAlpha, Rgb};

use crate::math::{Matrix, isqrt, round, share, sqrt, times};

/// A colour with its opacity. The colour is not multiplied by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    /// `0x00RRGGBB`.
    pub rgb: Rgb,
    /// 0 is not seen, 255 hides what is below.
    pub alpha: u8,
}

impl Color {
    /// Hides what is below.
    pub const fn rgb(rgb: Rgb) -> Color {
        Color { rgb, alpha: 255 }
    }

    /// The colour with an opacity, 0 to 255.
    pub const fn rgba(rgb: Rgb, alpha: u8) -> Color {
        Color { rgb, alpha }
    }
}

/// A colour at a place of a gradient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stop {
    /// From 0, the start, to 1, the end. Those of a list never go back.
    pub at: f64,
    /// The colour there.
    pub color: Color,
}

/// How a picture is made larger or smaller.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Filter {
    /// The nearest pixel.
    Nearest,
    /// Between the four near ones when it is larger, and the mean of all that fall in a pixel when it is smaller.
    #[default]
    Smooth,
}

/// What a shape is filled with. Its places are in the units of the drawing, and go through the transform.
#[derive(Clone, Copy, Debug)]
pub enum Brush<'a> {
    /// One colour.
    Solid(Color),
    /// A gradient along a line. Before and past it there is the colour of that end.
    Linear {
        /// Where it starts.
        from: (f64, f64),
        /// Where it ends.
        to: (f64, f64),
        /// The colours, at least one.
        stops: &'a [Stop],
    },
    /// A gradient from the centre of a circle to its edge, and the colour of the edge past it.
    Radial {
        /// The centre.
        center: (f64, f64),
        /// From there to the edge.
        radius: f64,
        /// The colours, at least one.
        stops: &'a [Stop],
    },
    /// A picture, again and again to every side.
    Tiles {
        /// The picture.
        image: &'a Image<'a>,
        /// From its pixels to the units of the drawing.
        matrix: Matrix,
        /// How it changes its size.
        filter: Filter,
    },
}

/// A premultiplied pixel with less opacity.
#[inline(always)]
pub(crate) fn dimmed(pixel: u32, share: u8) -> u32 {
    if share == 255 {
        return pixel;
    }
    let pair = |p: u32| {
        let v = (p & 0x00FF_00FF) * u32::from(share) + 0x0080_0080;
        ((v + (v >> 8 & 0x00FF_00FF)) >> 8) & 0x00FF_00FF
    };
    pair(pixel) | pair(pixel >> 8) << 8
}

/// Colours of a gradient kept while it is painted.
const TABLE: usize = 1024;

/// From the pixels of the device to a place of a brush, in 1/2^32.
#[derive(Clone, Copy)]
struct Way {
    x: (i64, i64),
    y: (i64, i64),
    from: (i64, i64),
}

impl Way {
    /// `m` takes the device to the brush.
    fn new(m: &Matrix) -> Way {
        let whole = |v: f64| round((v * 4_294_967_296.0).clamp(-9e18, 9e18));
        // of the middle of the first pixel
        let (x, y) = m.apply(0.5, 0.5);
        Way { x: (whole(m.a), whole(m.b)), y: (whole(m.c), whole(m.d)), from: (whole(x), whole(y)) }
    }

    fn at(&self, x: i32, y: i32) -> (i64, i64) {
        let one = |from: i64, dx: i64, dy: i64| from.wrapping_add(dx.wrapping_mul(x.into())).wrapping_add(dy.wrapping_mul(y.into()));
        (one(self.from.0, self.x.0, self.y.0), one(self.from.1, self.x.1, self.y.1))
    }
}

/// A picture and the pixels of it that count.
struct Sampler<'a> {
    image: &'a Image<'a>,
    /// From where to where, across and down.
    span: ((i32, i32), (i32, i32)),
    /// How many of its pixels, in 1/256, are in one of the device; at least one.
    size: (i64, i64),
    /// 2^56 over the weight of all of them.
    share: u64,
    filter: Filter,
    tiled: bool,
}

enum Kind<'a> {
    Linear,
    Radial,
    Picture(Sampler<'a>),
}

/// A brush that is not one colour, ready to answer for rows of pixels.
pub(crate) struct Shade<'a> {
    kind: Kind<'a>,
    way: Way,
    table: &'a [u32],
    alpha: u8,
}

/// What to paint with.
pub(crate) enum Ink<'a> {
    Solid(Rgb, u8),
    Shade(Shade<'a>),
}

impl<'a> Ink<'a> {
    /// A brush in a drawing with this transform and opacity; `None` paints nothing. `table` is memory for its colours.
    pub fn new(brush: &'a Brush<'a>, matrix: &Matrix, alpha: u8, table: &'a mut Vec<u32>) -> Option<Ink<'a>> {
        let last = |stops: &[Stop]| stops.last().map(|s| Ink::Solid(s.color.rgb, times(s.color.alpha, alpha)));
        let ink = match *brush {
            Brush::Solid(color) => Ink::Solid(color.rgb, times(color.alpha, alpha)),
            Brush::Linear { from, to, stops } => {
                let (x, y) = (to.0 - from.0, to.1 - from.1);
                let long = x * x + y * y;
                // the line goes from (0, 0) to (1, 0)
                let along = Matrix::new(x / long, 0.0, y / long, 0.0, -(from.0 * x + from.1 * y) / long, 0.0);
                match matrix.inverse() {
                    Some(back) if long > 0.0 => gradient(stops, Kind::Linear, &back.then(&along), alpha, table)?,
                    _ => last(stops)?,
                }
            }
            Brush::Radial { center, radius, stops } => {
                let circle = Matrix::new(1.0 / radius, 0.0, 0.0, 1.0 / radius, -center.0 / radius, -center.1 / radius);
                match matrix.inverse() {
                    Some(back) if radius > 0.0 => gradient(stops, Kind::Radial, &back.then(&circle), alpha, table)?,
                    _ => last(stops)?,
                }
            }
            Brush::Tiles { image, matrix: own, filter } => {
                let span = ((0, image.width), (0, image.height));
                Ink::picture(image, &own.then(matrix), span, filter, true, alpha)?
            }
        };
        match ink {
            Ink::Solid(_, 0) => None,
            ink => Some(ink),
        }
    }

    /// A picture whose pixels `matrix` takes to the device.
    pub fn picture(image: &'a Image<'a>, matrix: &Matrix, span: ((i32, i32), (i32, i32)), filter: Filter, tiled: bool, alpha: u8) -> Option<Ink<'a>> {
        let ((left, right), (top, bottom)) = span;
        if left >= right || top >= bottom || alpha == 0 {
            return None;
        }
        let back = matrix.inverse()?;
        // as much of the picture as one step to the right and one down go through
        // but never more than all of it, which has a mean already
        let size = |a: f64, b: f64, all: i32| round((sqrt(a * a + b * b) * 256.0).min(f64::from(all.min(65_535)) * 256.0)).max(256);
        let size = (size(back.a, back.c, right - left), size(back.b, back.d, bottom - top));
        let share = (1u64 << 56) / (size.0 * size.1) as u64;
        let way = Way::new(&back);
        let sampler = Sampler { image, span, size, share, filter, tiled };
        Some(Ink::Shade(Shade { kind: Kind::Picture(sampler), way, table: &[], alpha }))
    }
}

fn gradient<'a>(stops: &[Stop], kind: Kind<'a>, way: &Matrix, alpha: u8, table: &'a mut Vec<u32>) -> Option<Ink<'a>> {
    let first = stops.first()?;
    table.clear();
    let (mut before, mut next) = (*first, 0);
    for i in 0..TABLE {
        let at = i as f64 / (TABLE - 1) as f64;
        while let Some(stop) = stops.get(next).filter(|s| s.at.max(before.at) <= at) {
            before = Stop { at: stop.at.max(before.at), color: stop.color };
            next += 1;
        }
        let (a, b, t) = match stops.get(next) {
            None => (before.color, before.color, 0.0),
            Some(_) if next == 0 => (first.color, first.color, 0.0),
            Some(b) => (before.color, b.color, (at - before.at) / (b.at.max(before.at) - before.at)),
        };
        let one = |a: u8, b: u8| f64::from(a) + (f64::from(b) - f64::from(a)) * t;
        let part = |shift: u32| round(one((a.rgb >> shift) as u8, (b.rgb >> shift) as u8)) as u32;
        let share = share(one(a.alpha, b.alpha) / 255.0 * (f64::from(alpha) / 255.0));
        table.push(u32::from(share) << 24 | dimmed(part(16) << 16 | part(8) << 8 | part(0), share));
    }
    Some(Ink::Shade(Shade { kind, way: Way::new(way), table, alpha: 255 }))
}

impl Shade<'_> {
    /// The colours of a row, premultiplied, from the pixel (`x`, `y`) on.
    pub fn row(&self, x: i32, y: i32, out: &mut [u32]) {
        let (mut u, mut v) = self.way.at(x, y);
        let mut step = || {
            let at = (u, v);
            (u, v) = (u.wrapping_add(self.way.x.0), v.wrapping_add(self.way.x.1));
            at
        };
        match &self.kind {
            Kind::Linear => {
                const END: i64 = 1 << 32;
                for p in out {
                    let t = step().0.clamp(0, END);
                    *p = self.table[((t * (TABLE as i64 - 1) + END / 2) >> 32) as usize];
                }
            }
            Kind::Radial => {
                // in 1/2^15 of the radius, whose square is within 32 bits
                const END: i64 = 1 << 15;
                let mut root = 1;
                for p in out {
                    let (u, v) = step();
                    let (u, v) = (((u >> 16) + 1) >> 1, ((v >> 16) + 1) >> 1);
                    root = if u.abs() >= END || v.abs() >= END { END as u32 } else { isqrt((u * u + v * v) as u32, root).min(END as u32) };
                    *p = self.table[((root * (TABLE as u32 - 1) + END as u32 / 2) >> 15) as usize];
                }
            }
            Kind::Picture(s) => {
                for p in out {
                    let (u, v) = step();
                    *p = dimmed(s.pixel(u, v), self.alpha);
                }
            }
        }
    }
}

/// The four components apart, 16 bits for each.
#[inline(always)]
fn spread(p: u32) -> u64 {
    let v = u64::from(p);
    (v | v << 24) & 0x00FF_00FF_00FF_00FF
}

impl Sampler<'_> {
    #[inline(always)]
    fn get(&self, x: i32, y: i32) -> u32 {
        let p = self.image.pixels[y as usize * self.image.stride + x as usize];
        if self.image.alpha == ImageAlpha::Opaque { p | 0xFF00_0000 } else { p }
    }

    /// The place `i` of a side: the nearest there is, or the one that comes again.
    #[inline(always)]
    fn within(&self, i: i64, (from, to): (i32, i32)) -> i32 {
        if i >= from.into() && i < to.into() {
            i as i32
        } else if self.tiled {
            from + (i - i64::from(from)).rem_euclid((to - from).into()) as i32
        } else {
            i.clamp(from.into(), i64::from(to) - 1) as i32
        }
    }

    #[inline]
    fn pixel(&self, u: i64, v: i64) -> u32 {
        let (across, down) = self.span;
        if self.filter == Filter::Nearest {
            return self.get(self.within(u >> 32, across), self.within(v >> 32, down));
        }
        // from where, in 1/256
        let from = |v: i64, size: i64| (v.wrapping_add(1 << 23) >> 24) - size / 2;
        let (x, y) = (from(u, self.size.0), from(v, self.size.1));
        if self.size == (256, 256) {
            let ((x0, fx), (y0, fy)) = ((x >> 8, (x & 255) as u64), (y >> 8, (y & 255) as u64));
            let (left, top) = (self.within(x0, across), self.within(y0, down));
            if fx | fy == 0 {
                return self.get(left, top);
            }
            let (right, below) = (self.within(x0 + 1, across), self.within(y0 + 1, down));
            // the four components in one multiplication, each in 16 bits
            const HALF: u64 = 0x0080_0080_0080_0080;
            const LOW: u64 = 0x00FF_00FF_00FF_00FF;
            let mix = |a: u64, b: u64, t: u64| ((a * (256 - t) + b * t + HALF) >> 8) & LOW;
            let one = |y: i32| mix(spread(self.get(left, y)), spread(self.get(right, y)), fx);
            let p = if fy == 0 { one(top) } else { mix(one(top), one(below), fy) };
            return (p | p >> 24) as u32;
        }
        self.mean(x, y)
    }

    /// The mean of all that is from a place on.
    #[inline(never)]
    fn mean(&self, x: i64, y: i64) -> u32 {
        let (across, down) = self.span;
        // the first, how much of it, how many whole ones and how much of the last
        let parts = |from: i64, size: i64| {
            let first = size.min(256 - (from & 255));
            (from >> 8, first, (size - first) >> 8, (size - first) & 255)
        };
        let (left, first, whole, last) = parts(x, self.size.0);
        let (top, above, rows, below) = parts(y, self.size.1);
        let mut sum = [0u64; 4];
        let mut line = |y: i64, weight: i64| {
            let y = self.within(y, down);
            // two components in each, 32 bits for one
            let split = |p: u32| (u64::from(p) & 0xFF | (u64::from(p) & 0xFF_0000) << 16, u64::from(p) >> 8 & 0xFF | (u64::from(p) & 0xFF00_0000) << 8);
            let at = |x: i64| split(self.get(self.within(x, across), y));
            let (mut a, mut b) = (0u64, 0u64);
            if left + 1 >= across.0.into() && left + whole < across.1.into() {
                // most of the work of a large picture made small
                let start = y as usize * self.image.stride + (left + 1) as usize;
                let opaque = if self.image.alpha == ImageAlpha::Opaque { 0xFF00_0000 } else { 0 };
                // the four together, for as many as fit in 16 bits
                for part in self.image.pixels[start..start + whole as usize].chunks(256) {
                    let v = part.iter().fold(0, |sum, p| sum + spread(p | opaque));
                    (a, b) = (a + (v & 0xFFFF | (v & 0xFFFF_0000) << 16), b + (v >> 32 & 0xFFFF | v >> 48 << 32));
                }
            } else {
                for i in 1..=whole {
                    let p = at(left + i);
                    (a, b) = (a + p.0, b + p.1);
                }
            }
            let (p, q) = (at(left), if last > 0 { at(left + whole + 1) } else { (0, 0) });
            let a = (a << 8) + p.0 * first as u64 + q.0 * last as u64;
            let b = (b << 8) + p.1 * first as u64 + q.1 * last as u64;
            for (sum, v) in sum.iter_mut().zip([a & 0xFFFF_FFFF, b & 0xFFFF_FFFF, a >> 32, b >> 32]) {
                *sum += v * weight as u64;
            }
        };
        line(top, above);
        (1..=rows).for_each(|i| line(top + i, 256));
        if below > 0 {
            line(top + rows + 1, below);
        }
        let part = |i: usize| (((sum[i] * self.share + (1 << 55)) >> 56) as u32).min(255) << (8 * i);
        part(0) | part(1) | part(2) | part(3)
    }
}
