// SPDX-License-Identifier: MPL-2.0

//! The state layer of a control and the ripple of a press.
//!
//! The ripple is one disc: it starts where the press was, grows until it covers the part and its centre slides to the
//! middle on the way. The times and the curve are those of material-web, `ripple/internal/ripple.ts` (Apache-2.0);
//! the code is ours. The pointer's layer and the disc go in a single blend for each pixel.

use uui_scene::shape::{Brush, Corners, blend_round, fill_round, intersect, is_empty, isqrt, mix};
use uui_theme::{Ink, InkStep, Rect, Rgb, State, Target};

use crate::Material;
use crate::tokens::T;

/// `cubic-bezier(.2, 0, 0, 1)` at 17 points, in 1/255; linear between them it is at most 5/255 off.
const EASE: [i32; 17] = [0, 12, 65, 119, 155, 180, 198, 213, 224, 233, 239, 245, 249, 252, 254, 255, 255];

/// How much of the growth is done after `t` of `whole` milliseconds, 0 to 255.
fn ease(t: u32, whole: u32) -> i32 {
    if t >= whole {
        return 255;
    }
    let at = (u64::from(t) * 4096 / u64::from(whole)) as i32;
    let (i, part) = ((at >> 8) as usize, at & 255);
    EASE[i] + (EASE[i + 1] - EASE[i]) * part / 256
}

/// `a` with `b` over it, both opacities.
fn over(a: u8, b: u8) -> u8 {
    255 - ((255 - u32::from(a)) * (255 - u32::from(b)) / 255) as u8
}

/// What a layer is painted on.
#[derive(Clone, Copy)]
pub(crate) struct Layer {
    pub r: Rect,
    pub shape: Corners,
    /// The colour of the container when the layer paints it too; `None` when it is already there, whatever it is.
    pub face: Option<Rgb>,
    /// The colour of the content, which is that of the layer.
    pub ink: Rgb,
}

impl Material {
    fn time(&self, t: T) -> u32 {
        self.number(t) as u32
    }

    /// When a press starts to fade, from its start.
    fn fades_at(&self, press: &Ink) -> Option<u32> {
        press.left.map(|left| press.age.saturating_sub(left).max(self.time(T::RippleLeast)))
    }

    /// What is left of a press to be shown.
    pub(crate) fn step(&self, press: &Ink) -> InkStep {
        match self.fades_at(press) {
            Some(at) if press.age >= at.saturating_add(self.time(T::RippleOut)) => InkStep::Done,
            None if press.age >= self.time(T::RippleGrow).max(self.time(T::RippleIn)) => InkStep::Held,
            _ => InkStep::Moving,
        }
    }

    /// The opacity of the disc.
    fn disc_alpha(&self, press: &Ink) -> u8 {
        let share = |t: u32, whole: u32| u64::from(t.min(whole)) * 255 / u64::from(whole.max(1));
        let whole = u64::from(self.alpha(T::Pressed)) * if self.time(T::RippleIn) == 0 { 255 } else { share(press.age, self.time(T::RippleIn)) };
        let gone = match self.fades_at(press) {
            Some(at) if press.age > at => if self.time(T::RippleOut) == 0 { 255 } else { share(press.age - at, self.time(T::RippleOut)) },
            _ => 0,
        };
        (whole * (255 - gone) / (255 * 255)) as u8
    }

    /// Paints the container, if any, with the layer of the state over it.
    pub(crate) fn layer(&self, t: &mut dyn Target, l: Layer, s: State, press: Option<&Ink>) {
        // only one state shows at a time; under a ripple the press is the ripple
        let base = if s.has(State::DISABLED) {
            0
        } else if s.has(State::PUSHED) && press.is_none() {
            self.alpha(T::Pressed)
        } else if s.has(State::FOCUSED) {
            self.alpha(T::Focused)
        } else if s.has(State::HOT) || s.has(State::PUSHED) {
            self.alpha(T::Hovered)
        } else {
            0
        };
        match press.map(|p| (p, self.disc_alpha(p))) {
            Some((press, disc)) if disc > 0 => self.ripple(t, l, base, over(base, disc), press),
            _ => self.tint(t, l, base),
        }
    }

    fn tint(&self, t: &mut dyn Target, l: Layer, alpha: u8) {
        match l.face {
            Some(face) => fill_round(t, l.r, l.shape, Brush::Solid(mix(face, l.ink, alpha)), self.smoothing()),
            None => blend_round(t, l.r, l.shape, l.ink, alpha, self.smoothing()),
        }
    }

    /// The layer with opacity `inside` in the disc of a press and `outside` around it.
    fn ripple(&self, t: &mut dyn Target, l: Layer, outside: u8, inside: u8, press: &Ink) {
        let p = ease(press.age, self.time(T::RippleGrow));
        if p == 255 {
            return self.tint(t, l, inside);
        }
        let (w, h) = (l.r[2] - l.r[0], l.r[3] - l.r[1]);
        // everything here is in half pixels: the middle of a part may be between two
        let from = press.at.map_or((w, h), |(x, y)| (2 * (x - l.r[0]).clamp(0, w) , 2 * (y - l.r[1]).clamp(0, h)));
        let (cx, cy) = (from.0 + (w - from.0) * p / 255, from.1 + (h - from.1) * p / 255);
        // two more pixels than half the diagonal, for what the divisions lose
        let radius = 2 * (isqrt((w * w + h * h) as u32) as i32 / 2 + 2) * p / 255;
        let old = t.clip();
        let clip = intersect(l.r, old);
        if is_empty(clip) {
            return;
        }
        let row = |y: i32| -> (i32, i32) {
            let dy = (2 * (y - l.r[1]) + 1 - cy).abs();
            if dy > radius {
                return (clip[0], clip[0]);
            }
            let half = isqrt((radius * radius - dy * dy) as u32) as i32;
            let x0 = l.r[0] + (cx - half + 1).div_euclid(2);
            let x1 = l.r[0] + (cx + half + 1).div_euclid(2);
            (x0.clamp(clip[0], clip[2]), x1.clamp(clip[0], clip[2]))
        };
        let mut y = clip[1];
        while y < clip[3] {
            let (x0, x1) = row(y);
            let mut end = y + 1;
            while end < clip[3] && row(end) == (x0, x1) {
                end += 1;
            }
            for (a, b, alpha) in [(clip[0], x0, outside), (x0, x1, inside), (x1, clip[2], outside)] {
                let band = [a, y, b, end];
                if !is_empty(band) {
                    t.set_clip(band);
                    self.tint(t, l, alpha);
                }
            }
            y = end;
        }
        t.set_clip(old);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_only_grows() {
        let all: alloc::vec::Vec<i32> = (0..=450).map(|t| ease(t, 450)).collect();
        assert!(all.windows(2).all(|w| w[0] <= w[1]));
        assert_eq!((all[0], all[450], ease(0, 0)), (0, 255, 255));
        assert_eq!(over(20, 26), 44);
    }
}
