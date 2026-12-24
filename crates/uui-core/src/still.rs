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
        Still { area, by, clip: area, scale, things, edges, covered: false }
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
