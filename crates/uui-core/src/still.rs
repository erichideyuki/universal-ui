// SPDX-License-Identifier: MPL-2.0

//! What stands still where pixels are to be moved.
//!
//! When what an area shows moves by itself (`Ui::shift`), the picture goes along with all
//! that is over and under it. So all of that is drawn once more on [`Still`], which has no
//! pixels: it notes where the result of the move is not what a paint would give. What has
//! one colour from side to side of the area counts for nothing, whatever the colour is; what has not is
//! painted again, where it is and where its picture went.

use alloc::vec::Vec;

use uui_scene::shape::{Brush, Shape, Smoothing, intersect, is_empty, polygon_bounds};
use uui_scene::{Axis, Image, Mask, Pattern8};

use crate::motion::join;
use crate::{Rect, Rgb, Scale, Target};

pub(crate) fn area_of(r: Rect) -> i64 {
    if is_empty(r) { 0 } else { i64::from(r[2] - r[0]) * i64::from(r[3] - r[1]) }
}

/// Adds a rectangle to a list of at most `most`: it joins those that it makes no larger
/// than they are, and when there is no room the two that grow the least together are joined.
pub(crate) fn gather(list: &mut Vec<Rect>, mut r: Rect, most: usize) {
    if is_empty(r) {
        return;
    }
    while let Some(at) = list.iter().position(|d| area_of(join(*d, r)) <= area_of(*d) + area_of(r)) {
        r = join(r, list.swap_remove(at));
    }
    list.push(r);
    if list.len() > most {
        let grows = |(a, b): &(usize, usize)| area_of(join(list[*a], list[*b])) - area_of(list[*a]) - area_of(list[*b]);
        if let Some((a, b)) = (1..list.len()).flat_map(|b| (0..b).map(move |a| (a, b))).min_by_key(grows) {
            let r = join(list.swap_remove(b), list.swap_remove(a));
            // it may be over others now
            gather(list, r, most);
        }
    }
}

/// Most rectangles noted of each sort.
const MOST: usize = 8;

/// The area whose pixels move, and what stands still in it.
pub(crate) struct Still {
    area: Rect,
    by: (i32, i32),
    clip: Rect,
    scale: Scale,
    /// The window it stands for is turned over, left for right: what is upright in it is drawn in
    /// another place.
    pub mirrored: bool,
    /// Where something is drawn that is not even.
    pub things: Vec<Rect>,
    /// Where an even rectangle would show in another place, for its edges are in the area.
    pub edges: Vec<Rect>,
    /// Nothing below what was drawn can be seen.
    pub covered: bool,
}

impl Still {
    /// The lists are empty, and only lend their memory.
    pub fn new(area: Rect, by: (i32, i32), scale: Scale, [things, edges]: [Vec<Rect>; 2]) -> Still {
        Still { area, by, clip: area, scale, mirrored: false, things, edges, covered: false }
    }

    /// Something stands in `r`, whatever it is.
    pub fn thing(&mut self, r: Rect) {
        gather(&mut self.things, intersect(r, self.clip), MOST);
    }

    /// One colour, or one veil, all over `r`.
    fn even(&mut self, r: Rect, opaque: bool) {
        let r = intersect(r, self.clip);
        if is_empty(r) {
            return;
        }
        if opaque && r == self.area {
            self.covered = true;
            self.things.clear();
            self.edges.clear();
            return;
        }
        for (axis, by) in [self.by.0, self.by.1].into_iter().enumerate().filter(|a| a.1 != 0) {
            let other = [self.by.1, self.by.0][axis];
            for edge in [r[axis], r[axis + 2]] {
                if edge > self.area[axis] && edge < self.area[axis + 2] {
                    let mut band = r;
                    (band[axis], band[axis + 2]) = (edge.min(edge + by), edge.max(edge + by));
                    (band[1 - axis], band[3 - axis]) = (r[1 - axis] + other.min(0), r[3 - axis] + other.max(0));
                    gather(&mut self.edges, intersect(band, self.area), MOST);
                }
            }
        }
        if opaque {
            // of what is below it only what goes out of it shows
            for i in (0..self.things.len()).rev() {
                // joined with those before it, one may be gone
                let Some(t) = (i < self.things.len()).then(|| self.things.swap_remove(i)) else { continue };
                let axis = if r[0] <= t[0] && r[2] >= t[2] {
                    1
                } else if r[1] <= t[1] && r[3] >= t[3] {
                    0
                } else {
                    gather(&mut self.things, t, MOST);
                    continue;
                };
                let (mut before, mut after) = (t, t);
                before[axis + 2] = t[axis + 2].min(r[axis]);
                after[axis] = t[axis].max(r[axis + 2]);
                gather(&mut self.things, before, MOST);
                gather(&mut self.things, after, MOST);
            }
        }
    }
}

impl Target for Still {
    fn bounds(&self) -> Rect {
        self.area
    }

    fn scale(&self) -> Scale {
        self.scale
    }

    fn clip(&self) -> Rect {
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        self.clip = intersect(clip, self.area);
    }

    fn fill(&mut self, r: Rect, _: Rgb) {
        self.even(r, true);
    }

    fn pattern(&mut self, r: Rect, _: &Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {
        self.thing(r);
    }

    fn invert(&mut self, r: Rect) {
        self.even(r, false);
    }

    fn mask(&mut self, x: i32, y: i32, mask: &Mask<'_>, _: Rgb) {
        self.thing([x, y, x + mask.width, y + mask.height]);
    }

    fn mask_back(&mut self, x: i32, y: i32, mask: &Mask<'_>, _: Rgb) {
        self.thing([x, y, x + mask.width, y + mask.height]);
    }

    fn mirrored(&self) -> bool {
        self.mirrored
    }

    fn image(&mut self, x: i32, y: i32, image: &Image<'_>) {
        self.thing([x, y, x + image.width, y + image.height]);
    }

    fn gradient(&mut self, r: Rect, _: Rgb, _: Rgb, _: Axis) {
        self.thing(r);
    }

    fn veil(&mut self, r: Rect, _: Rgb, alpha: u8) {
        self.even(r, alpha == 255);
    }

    fn shape(&mut self, shape: &Shape) -> bool {
        let (r, corners) = match *shape {
            Shape::Fill(r, corners, Brush::Solid(_), _) => {
                self.even(r, true);
                (r, corners)
            }
            Shape::Blend(r, corners, _, alpha, _) => {
                self.even(r, alpha == 255);
                (r, corners)
            }
            Shape::Stroke(r, corners, w, ..) => {
                for side in [[r[0], r[1], r[2], r[1] + w], [r[0], r[3] - w, r[2], r[3]], [r[0], r[1], r[0] + w, r[3]], [r[2] - w, r[1], r[2], r[3]]] {
                    self.even(side, false);
                }
                (r, corners)
            }
            _ => {
                self.thing(shape.bounds());
                return true;
            }
        };
        corners.squares(r).into_iter().for_each(|c| self.thing(c));
        true
    }

    fn polygon(&mut self, points: &[(i32, i32)], _: Rgb, _: Smoothing) -> bool {
        self.thing(polygon_bounds(points));
        true
    }
}

/// Finds what a component covers, with no pixels: the largest rectangle it fills with something opaque.
pub(crate) struct Cover {
    clip: Rect,
    all: Rect,
    scale: Scale,
    /// Groups that are open: they may be shown with less opacity.
    groups: u32,
    pub covered: Rect,
}

impl Cover {
    pub fn new(all: Rect, scale: Scale) -> Cover {
        Cover { clip: all, all, scale, groups: 0, covered: [0; 4] }
    }
}

impl Target for Cover {
    fn bounds(&self) -> Rect {
        self.all
    }

    fn scale(&self) -> Scale {
        self.scale
    }

    fn clip(&self) -> Rect {
        self.clip
    }

    fn set_clip(&mut self, clip: Rect) {
        self.clip = intersect(clip, self.all);
    }

    fn fill(&mut self, r: Rect, _: Rgb) {
        let r = intersect(r, self.clip);
        if self.groups == 0 && area_of(r) > area_of(self.covered) {
            self.covered = r;
        }
    }

    fn pattern(&mut self, _: Rect, _: &Pattern8, _: (i32, i32), _: Rgb, _: Option<Rgb>) {}

    fn invert(&mut self, _: Rect) {}

    fn mask(&mut self, _: i32, _: i32, _: &Mask<'_>, _: Rgb) {}

    fn mask_back(&mut self, _: i32, _: i32, _: &Mask<'_>, _: Rgb) {}

    fn image(&mut self, _: i32, _: i32, _: &Image<'_>) {}

    fn gradient(&mut self, r: Rect, from: Rgb, to: Rgb, _: Axis) {
        // `Paint::in_clips` tells with one of no colour what the clips leave out
        if (from, to) == (0, 0) && !is_empty(intersect(r, self.covered)) {
            self.covered = [0; 4];
        }
    }

    fn veil(&mut self, r: Rect, color: Rgb, alpha: u8) {
        if alpha == 255 {
            self.fill(r, color);
        }
    }

    fn shape(&mut self, shape: &Shape) -> bool {
        if let Shape::Fill(r, corners, Brush::Solid(color), _) | Shape::Blend(r, corners, color, 255, _) = *shape {
            // the rows without corners
            let [tl, tr, br, bl] = corners.squares(r);
            self.fill([r[0], tl[3].max(tr[3]), r[2], br[1].min(bl[1])], color);
        }
        true
    }

    fn polygon(&mut self, _: &[(i32, i32)], _: Rgb, _: Smoothing) -> bool {
        true
    }

    fn begin_group(&mut self, _: Rect) -> bool {
        self.groups += 1;
        true
    }

    fn end_group(&mut self, _: u8) {
        self.groups -= 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uui_scene::{MaskDepth, upright};

    /// What is upright in a mirrored window is noted where it is drawn: at the other side of its place.
    #[test]
    fn what_is_upright_is_noted_where_it_goes() {
        let noted = |mirrored| {
            let mut still = Still::new([0, 0, 100, 100], (0, 4), Scale::ONE, [Vec::new(), Vec::new()]);
            still.mirrored = mirrored;
            let glyph = Mask { width: 6, height: 2, stride: 1, depth: MaskDepth::A1, bits: &[0xFC, 0x80] };
            upright(&mut still, [10, 10, 50, 20], |t| t.mask(12, 11, &glyph, 1));
            still.things
        };
        assert_eq!(noted(false), [[12, 11, 18, 13]]);
        assert_eq!(noted(true), [[42, 11, 48, 13]]);
    }
}
