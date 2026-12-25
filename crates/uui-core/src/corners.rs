// SPDX-License-Identifier: MPL-2.0

//! Clips that follow round corners.

use alloc::vec::Vec;

use uui_scene::shape::{Brush, Smoothing, polygon_bounds};
use uui_scene::{Axis, Image, Mask, Pattern8};

use crate::shape::{Corners, Shape, intersect, is_empty};
use crate::still::area_of;
use crate::{Rect, Rgb, Scale, Target};

/// Pixels a corner leaves out of the row `from` rows away from the edge. A
/// pixel the curve crosses is left out too, unless `touched`.
pub fn corner_cut(radius: i32, from: i32, touched: bool) -> i32 {
    let near = i32::from(touched);
    let up = radius - from - near;
    if up <= 0 { 0 } else { (0..radius).take_while(|x| (radius - x - near).pow(2) + up.pow(2) + near > radius.pow(2)).count() as i32 }
}

/// Rectangles that together are `r` without its corners, to be used as clips
/// one after the other ([`crate::Paint::in_clips`]).
pub fn corner_clips(r: Rect, corners: Corners, touched: bool) -> Vec<Rect> {
    let most = ((r[2] - r[0]).min(r[3] - r[1]) / 2).max(0);
    let [tl, tr, br, bl] = [corners.tl, corners.tr, corners.br, corners.bl].map(|c| c.clamp(0, most));
    let (top, bottom) = (r[1] + tl.max(tr), r[3] - bl.max(br));
    let cut = |radius, from| corner_cut(radius, from, touched);
    let above = (r[1]..top).map(|y| [r[0] + cut(tl, y - r[1]), y, r[2] - cut(tr, y - r[1]), y + 1]);
    let below = (bottom..r[3]).map(|y| [r[0] + cut(bl, r[3] - 1 - y), y, r[2] - cut(br, r[3] - 1 - y), y + 1]);
    let mut all: Vec<Rect> = Vec::new();
    for q in above.chain([[r[0], top, r[2], bottom]]).chain(below).filter(|q| !is_empty(*q)) {
        // rows of the same width are one clip
        match all.last_mut() {
            Some(last) if last[0] == q[0] && last[2] == q[2] => last[3] = q[3],
            _ => all.push(q),
        }
    }
    all
}

fn inside(r: Rect, of: Rect) -> bool {
    r[0] >= of[0] && r[1] >= of[1] && r[2] <= of[2] && r[3] <= of[3]
}

/// A target that paints only inside `clips`, which do not overlap. What is drawn
/// is said once: only the operations that cross from one clip to another are
/// split, so that those away from the corners cost what they did.
pub(crate) struct Cut<'a> {
    target: &'a mut dyn Target,
    clips: &'a [Rect],
    /// The largest of them, where most of what is drawn is.
    middle: Rect,
    /// The clip of the target.
    clip: Rect,
}

impl<'a> Cut<'a> {
    pub fn new(target: &'a mut dyn Target, clips: &'a [Rect]) -> Cut<'a> {
        let clip = target.clip();
        Cut { target, clips, middle: clips.iter().copied().max_by_key(|c| area_of(*c)).unwrap_or([0; 4]), clip }
    }

    /// One of the clips has all that shows of `r`, which may go on whole.
    fn holds(&self, r: Rect) -> bool {
        let seen = intersect(r, self.clip);
        inside(seen, self.middle) || self.clips.iter().any(|c| inside(seen, *c))
    }

    fn each(&mut self, r: Rect, mut op: impl FnMut(&mut dyn Target)) {
        // without looking at what shows of it: the target does that too
        if inside(r, self.middle) {
            return op(self.target);
        }
        let whole = self.clip;
        let seen = intersect(r, whole);
        if is_empty(seen) {
            return;
        }
        if inside(seen, self.middle) {
            return op(self.target);
        }
        for clip in self.clips {
            let part = intersect(seen, *clip);
            if part == seen {
                return op(self.target);
            }
            if !is_empty(part) {
                self.target.set_clip(part);
                op(self.target);
                self.target.set_clip(whole);
            }
        }
    }
}

impl Target for Cut<'_> {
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
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        self.target.set_clip(clip);
        self.clip = self.target.clip();
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        self.each(r, |t| t.fill(r, color));
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        self.each(r, |t| t.pattern(r, pattern, origin, fg, bg));
    }

    fn invert(&mut self, r: Rect) {
        self.each(r, |t| t.invert(r));
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.each([x, y, x + mask.width, y + mask.height], |t| t.mask(x, y, mask, color));
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        self.each([x, y, x + mask.width, y + mask.height], |t| t.mask_back(x, y, mask, color));
    }

    fn mirrored(&self) -> bool {
        self.target.mirrored()
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.each([x, y, x + image.width, y + image.height], |t| t.image(x, y, image));
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.each(r, |t| t.gradient(r, from, to, axis));
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.each(r, |t| t.veil(r, color, alpha));
    }

    fn shape(&mut self, shape: &Shape) -> bool {
        // what is not the same to the last bit whole and by its rows goes always by rows, or it would depend on what is
        // painted now: a gradient, which a target of few colours dithers when it is whole, and an arc turned over
        let differs = match shape {
            Shape::Fill(_, _, brush, _) => !matches!(brush, Brush::Solid(_)),
            _ => matches!(shape, Shape::Arc(..) | Shape::Sweep(..)),
        };
        !differs && self.holds(shape.bounds()) && self.target.shape(shape)
    }

    fn polygon(&mut self, points: &[(i32, i32)], color: Rgb, smoothing: Smoothing) -> bool {
        // the same of one turned over
        !self.mirrored() && self.holds(polygon_bounds(points)) && self.target.polygon(points, color, smoothing)
    }

    // what is out of the clips does not change, so it mixes with itself
    fn begin_group(&mut self, r: Rect) -> bool {
        self.target.begin_group(r)
    }

    fn end_group(&mut self, alpha: u8) {
        self.target.end_group(alpha);
    }
}

/// A target that paints a veil of one colour with less opacity: a scrim that
/// comes. All of the window is painted at each frame of it, and a group
/// ([`Target::begin_group`]) would keep and mix every pixel once more. What is
/// not a veil or a fill shows from half of the way on.
pub(crate) struct Thin<'a> {
    pub target: &'a mut dyn Target,
    pub alpha: u8,
}

impl Thin<'_> {
    fn of(&self, alpha: u8) -> u8 {
        ((u32::from(alpha) * u32::from(self.alpha) + 127) / 255) as u8
    }

    fn whole(&mut self) -> Option<&mut dyn Target> {
        if self.alpha >= 128 { Some(self.target) } else { None }
    }
}

impl Target for Thin<'_> {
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
        self.target.veil(r, color, self.alpha);
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        self.target.veil(r, color, self.of(alpha));
    }

    fn shape(&mut self, shape: &Shape) -> bool {
        match *shape {
            Shape::Blend(r, corners, color, alpha, s) => self.target.shape(&Shape::Blend(r, corners, color, self.of(alpha), s)),
            _ => false,
        }
    }

    fn pattern(&mut self, r: Rect, pattern: &Pattern8, origin: (i32, i32), fg: Rgb, bg: Option<Rgb>) {
        if let Some(t) = self.whole() {
            t.pattern(r, pattern, origin, fg, bg);
        }
    }

    fn invert(&mut self, r: Rect) {
        if let Some(t) = self.whole() {
            t.invert(r);
        }
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        if let Some(t) = self.whole() {
            t.mask(x, y, mask, color);
        }
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, color: Rgb) {
        if let Some(t) = self.whole() {
            t.mask_back(x, y, mask, color);
        }
    }

    fn mirrored(&self) -> bool {
        self.target.mirrored()
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        if let Some(t) = self.whole() {
            t.image(x, y, image);
        }
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        if let Some(t) = self.whole() {
            t.gradient(r, from, to, axis);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use uui_render_soft::Pixels;
    use uui_scene::{MaskDepth, Mirror, Offset, upright};

    const W: i32 = 40;
    const PLACE: Rect = [4, 2, 14, 10];
    /// Coverage as a shape gives it.
    const ROW: Mask<'_> = Mask { width: 5, height: 1, stride: 5, depth: MaskDepth::A8, bits: &[0, 60, 120, 180, 255] };

    /// An `L` and a row of coverage.
    fn draw(t: &mut dyn Target) {
        let bits = [0x80, 0x80, 0x80, 0xF0];
        upright(t, PLACE, |t| t.mask(5, 3, &Mask { width: 4, height: 4, stride: 1, depth: MaskDepth::A1, bits: &bits }, 0xFF));
        t.mask(16, 3, &ROW, 0xFF00);
    }

    fn paint(f: impl FnOnce(&mut dyn Target)) -> Vec<u32> {
        let mut data = vec![0xFF_FFFF; (W * 12) as usize];
        f(&mut Pixels::new(&mut data, W, 12));
        data
    }

    /// The letter is readable at the other side, and the row is turned over.
    fn check(through: impl Fn(&mut dyn Target, &mut dyn FnMut(&mut dyn Target))) {
        let got = paint(|t| through(&mut Mirror { target: t, sum: W }, &mut |t| {
            assert!(t.mirrored());
            draw(t);
        }));
        let row = paint(|t| through(t, &mut |t| t.mask(16, 3, &ROW, 0xFF00)));
        let by = W - PLACE[0] - PLACE[2];
        let mut want: Vec<u32> = row.chunks(W as usize).flat_map(|r| r.iter().rev().copied()).collect();
        let mut pixels = Pixels::new(&mut want, W, 12);
        through(&mut Offset { target: &mut pixels, x: -by, y: 0 }, &mut |t| {
            t.set_clip(PLACE);
            draw(t);
        });
        assert!(got == want);
        assert!(got.iter().any(|p| *p != 0xFF_FFFF));
    }

    #[test]
    fn a_letter_is_readable_through_a_cut_in_a_mirrored_window() {
        check(|t, f| f(&mut Cut::new(t, &[[0, 0, 11, 12], [11, 0, 18, 5], [11, 5, 18, 12], [18, 0, W, 12]])));
    }

    #[test]
    fn a_letter_is_readable_under_a_thin_veil_in_a_mirrored_window() {
        check(|t, f| f(&mut Thin { target: t, alpha: 200 }));
        let below = paint(|t| draw(&mut Thin { target: &mut Mirror { target: t, sum: W }, alpha: 90 }));
        assert!(below.iter().all(|p| *p == 0xFF_FFFF));
    }
}
