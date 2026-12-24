// SPDX-License-Identifier: MPL-2.0 AND BSD-3-Clause
//
// The sizes, times and curves of the ripple are ported from universal-material (src/ripple/ripple.ts and ripple.styles.scss), written again in
// whole numbers. The licence is in ../ORIGEM.md.
// Copyright (c) 2019 Google LLC. All rights reserved.

//! The state layer of a control and the ripples of the presses on it.
//!
//! A ripple is a disc with a soft edge. It starts where the press was and grows slowly, while its centre slides to the
//! middle of the part; when the press ends it goes on faster, to twice the size, and fades. Each press has its own, so
//! a new one does not cut the one before. The look, the times and the curve are those of our `universal-material`
//! (`src/ripple`). All the inks and the layer of the pointer go in a single blend for each pixel.

use uui_scene::shape::{Brush, Corners, blend_round, blend_with, fill_round, mix};
use uui_theme::{Ink, InkStep, Moving, ONE, Rect, Rgb, State, Target, bezier};

use crate::Material;
use crate::tokens::T;

/// How the disc grows, before and after the press ends.
const GROW: [i32; 4] = [190, 1000, 220, 1000];
/// How it fades: `ease` of a style sheet.
const FADE: [i32; 4] = [250, 100, 250, 1000];
/// How long a press from the keyboard shows, which has no end of its own.
const KEY: u32 = 300;
/// Steps of opacity in the soft edge.
const STEPS: usize = 32;

/// Where, from the outside to the inside of the edge, each step of opacity starts, in 1/256: a smooth step.
const EDGE: [i32; STEPS] = {
    let (mut all, mut i, mut u) = ([0; STEPS], 0, 0);
    while i < STEPS {
        // 3u2 - 2u3 at the middle of the step
        while u * u * (768 - 2 * u) < (2 * i as i32 + 1) * (1 << 24) / (2 * STEPS as i32) {
            u += 1;
        }
        all[i] = u;
        i += 1;
    }
    all
};

/// 1000 times the 0.3 power of a number.
fn power(n: i32) -> u64 {
    // at 1, 2, 4...; straight between them, less than 2 % off
    const AT: [u64; 16] = [1000, 1231, 1516, 1866, 2297, 2828, 3482, 4287, 5278, 6498, 8000, 9849, 12126, 14929, 18379, 22627];
    let n = n.clamp(1, 32767) as u64;
    let i = n.ilog2() as usize;
    AT[i] + (((AT[i + 1] - AT[i]) * (n - (1 << i))) >> i)
}

/// The disc of a press at a moment. Everything is in half pixels: the middle of a part may be between two.
struct Disc {
    centre: (i32, i32),
    /// Square of the radius where each step of opacity starts, and the opacity.
    steps: [(i64, u8); STEPS],
}

impl Disc {
    /// Opacity of the pixels of a row from a column on, over what is there.
    fn add(&self, x: i32, y: i32, alpha: &mut [u8]) {
        let (mut dx, dy) = (i64::from(2 * x + 1 - self.centre.0), i64::from(2 * y + 1 - self.centre.1));
        // outside of this row there is nothing, and between `core` the disc has its whole opacity
        let half = |square: i64| if dy * dy > square { -1 } else { (square - dy * dy).isqrt() };
        let first = -(dx + half(self.steps[0].0)).div_euclid(2);
        let last = (half(self.steps[0].0) - dx).div_euclid(2) + 1;
        let whole = half(self.steps[STEPS - 1].0);
        let core = (-(dx + whole).div_euclid(2), (whole - dx).div_euclid(2) + 1);
        let limit = |v: i64| v.clamp(0, alpha.len() as i64) as usize;
        let (first, last, core) = (limit(first), limit(last), (limit(core.0), limit(core.1)));
        if first >= last {
            return;
        }
        let core = if whole >= 0 && core.0 < core.1 { core } else { (last, last) };
        for a in &mut alpha[core.0..core.1] {
            *a = over(*a, self.steps[STEPS - 1].1);
        }
        let start = dx;
        for (from, to) in [(first, core.0), (core.1.max(first), last)] {
            if from < to {
                dx = start + 2 * from as i64;
                self.edge(dx, dy, &mut alpha[from..to]);
            }
        }
    }

    /// The same in the soft edge.
    fn edge(&self, mut dx: i64, dy: i64, alpha: &mut [u8]) {
        let mut i = 0;
        for a in alpha {
            let d = dx * dx + dy * dy;
            // the next pixel is in the same step or in one beside
            while i < STEPS && d <= self.steps[i].0 {
                i += 1;
            }
            while i > 0 && d > self.steps[i - 1].0 {
                i -= 1;
            }
            if i > 0 {
                *a = over(*a, self.steps[i - 1].1);
            }
            dx += 2;
        }
    }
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
    /// The colour of the container when the layer paints it too, and its opacity; `None` when it is already there, whatever it is.
    pub face: Option<(Rgb, u8)>,
    /// The colour of the content, which is that of the layer.
    pub ink: Rgb,
    /// What of the state of the part the layer shows.
    pub sees: fn(State) -> State,
}

impl Layer {
    /// All of the state.
    pub const ALL: fn(State) -> State = |s| s;
}

impl Material {
    fn time(&self, t: T) -> u32 {
        self.number(t) as u32
    }

    /// When a press starts to fade, from its start.
    fn fades_at(&self, press: &Ink) -> Option<u32> {
        press.left.map(|left| if press.at.is_some() { press.age.saturating_sub(left) } else { KEY })
    }

    /// The size of the disc, as a share of the one that covers the part: up to 1 while it is pressed, and to 2 after.
    fn grown(&self, r: Rect, press: &Ink) -> i32 {
        let side = self.tune.scale.logical((r[2] - r[0]).max(r[3] - r[1]));
        let whole = u64::from(self.time(T::RippleGrow)) * power(2 * side) / 1000;
        let at = |t: u32| bezier(GROW, (u64::from(t) * ONE as u64).checked_div(whole).map_or(ONE, |t| t.min(ONE as u64) as i32));
        match press.left {
            // from the keyboard, it goes to the end at once
            Some(_) if press.at.is_none() => 2 * at(press.age),
            Some(left) => {
                let from = at(press.age.saturating_sub(left));
                from + ((i64::from(2 * ONE - from) * i64::from(at(left))) >> 16) as i32
            }
            None => at(press.age),
        }
    }

    /// The centre of the disc, in half pixels, and the radius where its edge starts and ends.
    fn disc_of(&self, r: Rect, press: &Ink) -> ((i32, i32), i64, i64) {
        let grown = i64::from(self.grown(r, press));
        let (from, to) = ((r[0] + r[2], r[1] + r[3]), press.at);
        let from_press = to.map_or(from, |(x, y)| (2 * x.clamp(r[0], r[2]), 2 * y.clamp(r[1], r[3])));
        let slide = |p: i32, c: i32| p + ((i64::from(c - p) * grown) >> 16) as i32;
        let (side, soft) = (i64::from((r[2] - r[0]).max(r[3] - r[1])), i64::from(self.px(T::RippleSoft)));
        // the edge is of the whole size too, so it is thin at the start
        let radius = |v: i64| (v * grown) >> 16;
        ((slide(from_press.0, from.0), slide(from_press.1, from.1)), radius(2 * side + soft), radius(2 * side + 3 * soft))
    }

    /// The inside of the disc covers the whole part.
    fn covers(&self, r: Rect, press: &Ink) -> bool {
        let (c, near, _) = self.disc_of(r, press);
        let (dx, dy) = ((2 * r[0] - c.0).abs().max((2 * r[2] - c.0).abs()), (2 * r[1] - c.1).abs().max((2 * r[3] - c.1).abs()));
        i64::from(dx) * i64::from(dx) + i64::from(dy) * i64::from(dy) <= near * near
    }

    /// What is left of a press to be shown in a part.
    pub(crate) fn step(&self, r: Rect, press: &Ink) -> InkStep {
        match self.fades_at(press) {
            Some(at) if press.age >= at.saturating_add(self.time(T::RippleOut)) => InkStep::Done,
            None if self.covers(r, press) => InkStep::Held,
            _ => InkStep::Moving,
        }
    }

    /// The opacity of the disc.
    fn disc_alpha(&self, press: &Ink) -> u8 {
        let whole = i32::from(self.alpha(T::RippleOpacity));
        let gone = match self.fades_at(press) {
            Some(at) if press.age > at => {
                let out = self.time(T::RippleOut);
                if out == 0 { ONE } else { bezier(FADE, (u64::from((press.age - at).min(out)) * ONE as u64 / u64::from(out)) as i32) }
            }
            _ => 0,
        };
        ((whole * ((ONE - gone) >> 4)) >> 12) as u8
    }

    /// Paints the container, if any, with the layer of the state over it.
    pub(crate) fn layer(&self, t: &mut dyn Target, mut l: Layer, m: &Moving<'_>) {
        let press = m.inks;
        // under a ripple the press is the ripple, also in what is left of it after the release
        let rippled = if m.state().has(State::PUSHED) { press.iter().any(|p| p.left.is_none()) } else { !press.is_empty() };
        // only one state shows at a time
        let base = m.fade.number(|s| {
            let s = (l.sees)(s);
            i32::from(if s.has(State::DISABLED) {
                0
            } else if s.has(State::PUSHED) && !rippled {
                self.alpha(T::Pressed)
            } else if s.has(State::FOCUSED) {
                self.alpha(T::Focused)
            } else if s.has(State::HOT) || s.has(State::PUSHED) {
                self.alpha(T::Hovered)
            } else {
                0
            })
        });
        let base = base.clamp(0, 255) as u8;
        // a container that comes or goes is under the layer, which is whole
        if let Some((face, alpha)) = l.face.filter(|f| f.1 < 255) {
            blend_round(t, l.r, l.shape, face, alpha, self.smoothing());
            l.face = None;
        }
        // where a disc covers everything it is only more of the layer
        let (mut flat, mut moving) = (base, false);
        for p in press {
            if self.covers(l.r, p) { flat = over(flat, self.disc_alpha(p)) } else { moving |= self.disc_alpha(p) > 0 }
        }
        if !moving {
            return self.tint(t, l, flat);
        }
        if let Some((face, _)) = l.face {
            fill_round(t, l.r, l.shape, Brush::Solid(face), self.smoothing());
        }
        // a few at a time, so that no memory is asked for
        for (i, some) in press.chunks(4).enumerate() {
            let mut discs = [const { None }; 4];
            for (to, p) in discs.iter_mut().zip(some.iter().filter(|p| !self.covers(l.r, p))) {
                *to = Some(self.disc(l.r, p));
            }
            let under = if i == 0 { flat } else { 0 };
            blend_with(t, l.r, l.shape, l.ink, self.smoothing(), &mut |x, y, alpha| {
                alpha.fill(under);
                discs.iter().flatten().for_each(|d| d.add(x, y, alpha));
            });
        }
    }

    fn disc(&self, r: Rect, press: &Ink) -> Disc {
        let ((centre, near, far), whole) = (self.disc_of(r, press), i32::from(self.disc_alpha(press)));
        let mut steps = [(0, 0); STEPS];
        for (i, (to, u)) in steps.iter_mut().zip(EDGE).enumerate() {
            let radius = far - (((far - near) * i64::from(u)) >> 8);
            *to = (radius * radius, (whole * (i as i32 + 1) / STEPS as i32) as u8);
        }
        Disc { centre, steps }
    }

    fn tint(&self, t: &mut dyn Target, l: Layer, alpha: u8) {
        match l.face {
            Some((face, _)) => fill_round(t, l.r, l.shape, Brush::Solid(mix(face, l.ink, alpha)), self.smoothing()),
            None => blend_round(t, l.r, l.shape, l.ink, alpha, self.smoothing()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_time_grows_with_the_size() {
        for n in [1, 16, 80, 100, 240, 800, 1500, 9000] {
            let exact = 1000.0 * f64::from(n).powf(0.3);
            assert!((power(n) as f64 - exact).abs() < exact * 0.02, "{n}: {} and {exact}", power(n));
        }
        assert_eq!(over(20, 26), 44);
    }

    #[test]
    fn the_edge_is_smooth() {
        assert!(EDGE.windows(2).all(|w| w[0] < w[1] && w[1] < 256), "{EDGE:?}");
    }
}
