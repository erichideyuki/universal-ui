// SPDX-License-Identifier: MPL-2.0

//! What is drawn, kept as a flat list, to be painted a strip at a time.

use alloc::boxed::Box;
use alloc::vec::Vec;

use uui_scene::shape::{Brush, Shape, Smoothing, intersect, is_empty, polygon_bounds, polygon16, sides_of};
use uui_scene::{Axis, Image, ImageAlpha, Mask, MaskDepth, Pattern8, Rect, Rgb, Target};

use crate::pixel::Pixel;
use crate::pixels::{GROUPS, Pixels};

/// What a [`Prim`] is; the comment says what `data` is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Fill,
    /// Index in `more` of the pattern.
    Pattern,
    Invert,
    /// The opacity.
    Veil,
    /// First byte of the coverage.
    Cover,
    /// First byte of a row with this coverage in `x`, one bit per pixel.
    Bits,
    /// Index in `more` of the image, whose pixels are in `words`.
    Image,
    /// Index in `more` of the gradient.
    Gradient,
    /// Index in `shapes`.
    Shape,
    /// First of its points in `points`; `stride` is how many, and `bit` is 1
    /// when it is smooth.
    Polygon,
    /// What is there is kept.
    Begin,
    /// And comes back, less the opacity.
    End,
}

/// Something drawn, already cut by the clip. 20 bytes: a window with hundreds of
/// controls has thousands.
#[derive(Clone, Copy)]
struct Prim {
    r: [i16; 4],
    color: Rgb,
    data: u32,
    /// Bytes from one row of the coverage to the next.
    stride: u16,
    kind: Kind,
    /// First bit of a row in [`Kind::Bits`]. In what hides all below it, 1 when
    /// it is in a group, where it does not.
    bit: u8,
}

/// What some of the prims need besides.
#[derive(Clone, Copy)]
enum More {
    Pattern(Pattern8, (i32, i32), Option<Rgb>),
    Image(usize, usize, ImageAlpha),
    Gradient(Rect, Rgb, Axis),
}

/// Places of the table of glyphs, a power of two.
const GLYPHS: usize = 256;

/// The list. It is made for a rectangle of the window, painted by strips and
/// thrown away; the memory is used again.
pub(crate) struct Scene {
    bounds: Rect,
    /// The rectangle it is made for.
    whole: Rect,
    clip: Rect,
    prims: Vec<Prim>,
    shapes: Vec<Shape>,
    points: Vec<(i32, i32)>,
    more: Vec<More>,
    /// Where the groups open are.
    groups: Vec<Rect>,
    grouped: bool,
    bytes: Vec<u8>,
    words: Vec<u32>,
    /// Where the coverage of a glyph is in `bytes`, by its address and size in
    /// the text engine. The address is a hint only: the bytes are compared, so
    /// what is here from another time does no harm.
    glyphs: Option<Box<[u32; GLYPHS]>>,
    /// The first prim of each strip and the next one that starts in the same.
    first: Vec<u32>,
    next: Vec<u32>,
    /// Those that cross the strip, in order.
    live: Vec<u32>,
    merged: Vec<u32>,
}

/// No prim.
const NONE: u32 = u32::MAX;

#[inline]
fn small(r: Rect) -> [i16; 4] {
    r.map(|v| v as i16)
}

#[inline]
fn large(r: [i16; 4]) -> Rect {
    r.map(i32::from)
}

impl Scene {
    pub const fn new() -> Scene {
        const NOWHERE: Rect = [0; 4];
        Scene {
            bounds: NOWHERE,
            whole: NOWHERE,
            clip: NOWHERE,
            prims: Vec::new(),
            shapes: Vec::new(),
            points: Vec::new(),
            more: Vec::new(),
            groups: Vec::new(),
            grouped: false,
            bytes: Vec::new(),
            words: Vec::new(),
            glyphs: None,
            first: Vec::new(),
            next: Vec::new(),
            live: Vec::new(),
            merged: Vec::new(),
        }
    }

    /// Starts the drawing of the rectangle `r` of a window.
    pub fn start(&mut self, bounds: Rect, r: Rect) {
        (self.bounds, self.whole, self.clip, self.grouped) = (bounds, r, r, false);
        self.groups.clear();
        self.clear();
    }

    fn clear(&mut self) {
        self.prims.clear();
        self.shapes.clear();
        self.points.clear();
        self.more.clear();
        self.bytes.clear();
        self.words.clear();
    }

    /// Memory it holds.
    pub fn memory(&self) -> usize {
        self.prims.capacity() * size_of::<Prim>()
            + self.shapes.capacity() * size_of::<Shape>()
            + self.points.capacity() * size_of::<(i32, i32)>()
            + self.more.capacity() * size_of::<More>()
            + self.bytes.capacity()
            + (self.words.capacity() + self.first.capacity() + self.next.capacity() + self.live.capacity() + self.merged.capacity()) * 4
            + if self.glyphs.is_some() { GLYPHS * 4 } else { 0 }
    }

    /// There is a group in it.
    pub fn grouped(&self) -> bool {
        self.grouped
    }

    /// Keeps `r`, when some of it is inside the clip. `hides` says that nothing
    /// below it is seen.
    fn add(&mut self, r: Rect, hides: bool, kind: Kind, color: Rgb, data: impl FnOnce(&mut Scene, Rect) -> (u32, u16, u8)) {
        let r = intersect(r, self.clip);
        if is_empty(r) {
            return;
        }
        let hides = hides && self.groups.is_empty();
        if hides && r == self.whole {
            self.clear();
        }
        let (data, stride, mut bit) = data(self, r);
        if matches!(kind, Kind::Fill | Kind::Gradient) {
            bit = (!self.groups.is_empty()).into();
        }
        self.prims.push(Prim { r: small(r), color, data, stride, kind, bit });
    }

    fn more(&mut self, more: More) -> (u32, u16, u8) {
        self.more.push(more);
        (self.more.len() as u32 - 1, 0, 0)
    }

    /// Where the bits of a mask are kept; those seen a moment ago are not
    /// copied again.
    fn keep(&mut self, bits: &[u8]) -> u32 {
        let glyphs = self.glyphs.get_or_insert_with(|| Box::new([0; GLYPHS]));
        // a row of coverage is made in the stack, always at the same place: the
        // bytes tell one from the other
        let first = bits.iter().take(8).fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add((*b).into()));
        let hash = (bits.as_ptr() as usize ^ bits.len() ^ first.wrapping_mul(0x9E5)).wrapping_mul(0x9E37_79B1);
        let place = &mut glyphs[(hash >> 16) % GLYPHS];
        let at = *place as usize;
        if self.bytes.get(at..at + bits.len()) == Some(bits) {
            return *place;
        }
        *place = self.bytes.len() as u32;
        self.bytes.extend_from_slice(bits);
        *place
    }

    /// Keeps a shape as one item.
    fn keep_shape(&mut self, shape: &Shape) {
        self.add(shape.bounds(), false, Kind::Shape, 0, |s, _| {
            s.shapes.push(*shape);
            (s.shapes.len() as u32 - 1, 0, 0)
        });
    }

    /// Paints it on strips of `rows` rows, which `strip` gives one after the
    /// other.
    pub fn paint<P: Pixel>(&mut self, rows: i32, mut strip: impl FnMut(Rect, &mut dyn FnMut(&mut Pixels<'_, P>))) {
        let whole = self.whole;
        // each prim in the list of the strip where it starts
        self.first.clear();
        self.first.resize(((whole[3] - whole[1] + rows - 1) / rows) as usize, NONE);
        self.next.clear();
        self.next.resize(self.prims.len(), NONE);
        for (i, p) in self.prims.iter().enumerate().rev() {
            let first = &mut self.first[((i32::from(p.r[1]) - whole[1]) / rows) as usize];
            self.next[i] = core::mem::replace(first, i as u32);
        }
        let mut live = core::mem::take(&mut self.live);
        let mut merged = core::mem::take(&mut self.merged);
        live.clear();
        for i in 0..self.first.len() {
            let top = whole[1] + i as i32 * rows;
            let r = [whole[0], top, whole[2], (top + rows).min(whole[3])];
            // those that came from above and those that start here, in order
            merged.clear();
            let mut new = self.first[i];
            for old in live.iter().copied().filter(|p| i32::from(self.prims[*p as usize].r[3]) > top) {
                while new < old {
                    merged.push(new);
                    new = self.next[new as usize];
                }
                merged.push(old);
            }
            while new != NONE {
                merged.push(new);
                new = self.next[new as usize];
            }
            core::mem::swap(&mut live, &mut merged);
            strip(r, &mut |target| self.strip(target, r, &live));
        }
        (self.live, self.merged) = (live, merged);
    }

    fn strip<P: Pixel>(&self, target: &mut Pixels<'_, P>, strip: Rect, live: &[u32]) {
        // nothing is seen below a fill of the whole strip
        let hides = |p: &Prim| matches!(p.kind, Kind::Fill | Kind::Gradient) && p.bit == 0 && intersect(large(p.r), strip) == strip;
        let start = live.iter().rposition(|p| hides(&self.prims[*p as usize])).unwrap_or(0);
        let live = &live[start..];
        // and of a fill below one of nearly all of it, as a background under that of a list, only what is around
        let area = |r: Rect| if is_empty(r) { 0 } else { (r[2] - r[0]) * (r[3] - r[1]) };
        let most = |p: &Prim| p.kind == Kind::Fill && p.bit == 0 && i32::from(p.r[2]) - i32::from(p.r[0]) > (strip[2] - strip[0]) / 4 * 3 && area(intersect(large(p.r), strip)) > area(strip) / 4 * 3;
        let cover = live.iter().rposition(|p| most(&self.prims[*p as usize])).unwrap_or(0);
        for (i, p) in live.iter().map(|p| &self.prims[*p as usize]).enumerate() {
            if i < cover && p.kind == Kind::Fill {
                sides_of(large(p.r), large(self.prims[live[cover] as usize].r)).into_iter().filter(|r| !is_empty(*r)).for_each(|r| target.fill(r, p.color));
            } else {
                self.prim(target, p, strip);
            }
        }
    }

    fn prim<P: Pixel>(&self, t: &mut Pixels<'_, P>, p: &Prim, strip: Rect) {
        let r = large(p.r);
        match p.kind {
            Kind::Fill => t.fill(r, p.color),
            Kind::Invert => t.invert(r),
            Kind::Begin => _ = t.begin_group(r),
            Kind::End => t.end_group(p.data as u8),
            Kind::Veil => t.veil(r, p.color, p.data as u8),
            Kind::Cover | Kind::Bits => {
                let (depth, x) = if p.kind == Kind::Cover { (MaskDepth::A8, 0) } else { (MaskDepth::A1, i32::from(p.bit)) };
                // the bits before the first belong to what the clip cut
                t.set_clip(r);
                t.mask(r[0] - x, r[1], &Mask { width: r[2] - r[0] + x, height: r[3] - r[1], stride: p.stride.into(), depth, bits: &self.bytes[p.data as usize..] }, p.color);
                t.set_clip(strip);
            }
            Kind::Shape => {
                t.set_clip(r);
                self.shapes[p.data as usize].draw(t);
                t.set_clip(strip);
            }
            Kind::Polygon => {
                t.set_clip(r);
                polygon16(t, &self.points[p.data as usize..][..p.stride.into()], p.color, if p.bit == 1 { Smoothing::Smooth } else { Smoothing::Hard });
                t.set_clip(strip);
            }
            Kind::Pattern | Kind::Image | Kind::Gradient => match self.more[p.data as usize] {
                More::Pattern(pattern, origin, bg) => t.pattern(r, &pattern, origin, p.color, bg),
                More::Image(at, stride, alpha) => t.image(r[0], r[1], &Image { width: r[2] - r[0], height: r[3] - r[1], stride, alpha, pixels: &self.words[at..] }),
                More::Gradient(all, to, axis) => {
                    t.set_clip(r);
                    t.gradient(all, p.color, to, axis);
                    t.set_clip(strip);
                }
            },
        }
    }
}

impl Target for Scene {
    fn bounds(&self) -> Rect {
        self.bounds
    }

    fn clip(&self) -> Rect {
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        let c = intersect(clip, self.whole);
        self.clip = if is_empty(c) { [0, 0, 0, 0] } else { c };
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        self.add(r, true, Kind::Fill, color, |_, _| (0, 0, 0));
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.add(r, bg.is_some(), Kind::Pattern, fg, |s, _| s.more(More::Pattern(*pattern, origin, bg)));
    }

    fn invert(&mut self, r: Rect) {
        self.add(r, false, Kind::Invert, 0, |_, _| (0, 0, 0));
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        let kind = if mask.depth == MaskDepth::A8 { Kind::Cover } else { Kind::Bits };
        self.add([x, y, x + mask.width, y + mask.height], false, kind, color, |s, r| {
            let len = mask.bits.len().min(mask.stride * mask.height as usize);
            let (skip, row) = ((r[0] - x) as u32, (r[1] - y) as u32 * mask.stride as u32);
            let at = s.keep(&mask.bits[..len]) + row;
            if kind == Kind::Cover { (at + skip, mask.stride as u16, 0) } else { (at + skip / 8, mask.stride as u16, (skip % 8) as u8) }
        });
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.add([x, y, x + image.width, y + image.height], image.alpha == ImageAlpha::Opaque, Kind::Image, 0, |s, r| {
            let (at, width) = (s.words.len(), (r[2] - r[0]) as usize);
            for row in r[1] - y..r[3] - y {
                s.words.extend_from_slice(crate::pixel::part(image, row, r[0] - x, width));
            }
            s.more(More::Image(at, width, image.alpha))
        });
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.add(r, true, Kind::Gradient, from, |s, _| s.more(More::Gradient(r, to, axis)));
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.add(r, false, Kind::Veil, color, |_, _| (alpha.into(), 0, 0));
    }

    fn begin_group(&mut self, r: Rect) -> bool {
        if self.groups.len() == GROUPS {
            return false;
        }
        let r = intersect(r, self.clip);
        self.add(r, false, Kind::Begin, 0, |_, _| (0, 0, 0));
        self.groups.push(r);
        self.grouped = true;
        true
    }

    fn end_group(&mut self, alpha: u8) {
        let Some(r) = self.groups.pop() else { return };
        // on the same strips as its start, whatever the clip is now
        let clip = core::mem::replace(&mut self.clip, r);
        self.add(r, false, Kind::End, 0, |_, _| (alpha.into(), 0, 0));
        self.clip = clip;
    }

    fn shape(&mut self, shape: &Shape) -> bool {
        if let Shape::Fill(r, corners, Brush::Solid(color), _) = *shape {
            // the rows without corners of a large one hide what is below them, as a fill does
            let [tl, tr, br, bl] = corners.squares(r);
            let (from, to) = (tl[3].max(tr[3]), br[1].min(bl[1]));
            if to - from >= 32 {
                self.fill([r[0], from, r[2], to], color);
                let clip = self.clip;
                for (y0, y1) in [(r[1], from), (to, r[3])] {
                    self.clip = intersect(clip, [r[0], y0, r[2], y1]);
                    self.keep_shape(shape);
                }
                self.clip = clip;
                return true;
            }
        }
        self.keep_shape(shape);
        true
    }

    fn polygon(&mut self, points: &[(i32, i32)], color: Rgb, smoothing: Smoothing) -> bool {
        self.add(polygon_bounds(points), false, Kind::Polygon, color, |s, _| {
            let first = s.points.len() as u32;
            s.points.extend_from_slice(points);
            (first, points.len() as u16, (smoothing == Smoothing::Smooth).into())
        });
        true
    }
}

const _: () = assert!(size_of::<Prim>() == 20);
