// SPDX-License-Identifier: MPL-2.0

//! Clips that follow round corners.

use alloc::vec::Vec;

use uui_scene::{Axis, Image, Mask, Pattern8};

use crate::shape::{Corners, intersect, is_empty};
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

/// A target that paints only inside `clips`, which do not overlap. What is drawn
/// is said once: only the operations that cross from one clip to another are
/// split, so that those away from the corners cost what they did.
pub(crate) struct Cut<'a> {
    pub target: &'a mut dyn Target,
    pub clips: &'a [Rect],
}

impl Cut<'_> {
    fn each(&mut self, r: Rect, mut op: impl FnMut(&mut dyn Target)) {
        let whole = self.target.clip();
        let seen = intersect(r, whole);
        if is_empty(seen) {
            return;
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

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.each([x, y, x + image.width, y + image.height], |t| t.image(x, y, image));
    }

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, axis: Axis) {
        self.each(r, |t| t.gradient(r, from, to, axis));
    }
}
