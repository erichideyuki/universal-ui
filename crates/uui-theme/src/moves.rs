// SPDX-License-Identifier: MPL-2.0

//! How a theme says that things move: what changes ([`Change`]), how long it
//! takes and along which curve ([`Move`]), how a layer comes and goes
//! ([`Passage`]), and what a part gets while it changes ([`Moving`]). The model
//! is in `docs/motion.md`.

use uui_scene::shape::mix;

use crate::motion::{ONE, cubic};
use crate::{Animation, Ink, Part, Rgb, Scale, State};

/// Whether something moves. A thing of its own says it ([`Animation`]), or
/// follows the setting of the whole tree, which follows the system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Motion {
    /// As the one above it says: an animation, as the tree; the tree, as the
    /// system or the browser.
    #[default]
    Auto,
    /// It moves.
    On,
    /// It does not.
    Off,
}

impl Motion {
    /// The word of a token.
    pub const fn name(self) -> &'static str {
        match self {
            Motion::Auto => "auto",
            Motion::On => "on",
            Motion::Off => "off",
        }
    }

    /// What it comes to, when the one above it says `above`.
    pub const fn or(self, above: bool) -> bool {
        match self {
            Motion::Auto => above,
            Motion::On => true,
            Motion::Off => false,
        }
    }
}

/// A change a theme may show over some time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Change {
    /// What sort of movement it is.
    pub animation: Animation,
    /// The part that changes, as [`crate::Theme::draw`] gets it; the numbers in
    /// it do not count.
    pub part: Part,
    /// The one bit of the state that comes or goes; nothing in a change that is
    /// not one of the state.
    pub state: State,
    /// It comes, opens or grows; false when it goes back.
    pub on: bool,
}

/// How a value goes from one end to the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Curve {
    /// Always at the same speed.
    Linear,
    /// `cubic-bezier(x1, y1, x2, y2)` of a style sheet, in thousandths. It may
    /// go past the end when a `y` is out of 0 to 1000.
    Bezier([i32; 4]),
    /// Several cubics one after the other, in thousandths, each as the `C`
    /// command of a path: two control points and the end. The last ends at
    /// 1000, 1000.
    Path(&'static [[i32; 6]]),
    /// A spring of mass 1 let go at rest: [`Move::ms`] does not count.
    Spring {
        /// Damping ratio, in thousandths; below 1000 it goes past the end and
        /// comes back.
        damping: i32,
        /// Stiffness.
        stiffness: i32,
    },
}

/// A movement in time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    /// How long it takes, in milliseconds.
    pub ms: u32,
    /// How long it waits before.
    pub delay: u32,
    /// How it goes.
    pub curve: Curve,
}

impl Move {
    /// At the same speed all the way.
    pub const fn linear(ms: u32) -> Move {
        Move { ms, delay: 0, curve: Curve::Linear }
    }

    /// With a `cubic-bezier` of a style sheet, in thousandths.
    pub const fn bezier(ms: u32, curve: [i32; 4]) -> Move {
        Move { ms, delay: 0, curve: Curve::Bezier(curve) }
    }

    /// Several cubics one after the other ([`Curve::Path`]).
    pub const fn path(ms: u32, curve: &'static [[i32; 6]]) -> Move {
        Move { ms, delay: 0, curve: Curve::Path(curve) }
    }

    /// A spring: the damping ratio in thousandths and the stiffness.
    pub const fn spring(damping: i32, stiffness: i32) -> Move {
        Move { ms: 0, delay: 0, curve: Curve::Spring { damping, stiffness } }
    }

    /// The same after some milliseconds.
    pub const fn after(self, delay: u32) -> Move {
        Move { delay, ..self }
    }

    /// From the start to the moment it stays at the end, with the wait. A spring
    /// ends when it is 1/1000 or less from it.
    pub fn length(&self) -> u32 {
        self.delay.saturating_add(match self.curve {
            Curve::Spring { damping, stiffness } => Spring::new(damping, stiffness).length(),
            _ => self.ms,
        })
    }

    /// Where it is, `age` milliseconds after the start: 0 at the start and
    /// exactly [`ONE`] from [`Move::length`] on.
    pub fn at(&self, age: u32) -> i32 {
        if age >= self.length() {
            return ONE;
        }
        let Some(age) = age.checked_sub(self.delay) else { return 0 };
        let t = || (u64::from(age) * ONE as u64 / u64::from(self.ms.max(1))) as i32;
        match self.curve {
            Curve::Linear => t(),
            Curve::Bezier([x1, y1, x2, y2]) => cubic((0, 0), [x1, y1, x2, y2, 1000, 1000], t()),
            Curve::Path(path) => {
                let (t, mut from) = (t(), (0, 0));
                for c in path {
                    if i64::from(t) * 1000 < i64::from(c[4]) * i64::from(ONE) {
                        return cubic(from, *c, t);
                    }
                    from = (c[4], c[5]);
                }
                ONE
            }
            Curve::Spring { damping, stiffness } => Spring::new(damping, stiffness).at(age),
        }
    }
}

/// `whole` times a share.
pub fn part_of(whole: i32, share: i32) -> i32 {
    ((i64::from(whole) * i64::from(share) + i64::from(ONE / 2)) >> 16) as i32
}

/// From `a` to `b`, at a share of the way; exact at both ends.
pub fn between(a: i32, b: i32, share: i32) -> i32 {
    a + (((i64::from(b) - i64::from(a)) * i64::from(share) + i64::from(ONE / 2)) >> 16) as i32
}

/// A point around the origin, turned clockwise on the screen by a share of a
/// quarter of a turn: the mark of something that opens.
pub fn quarter_turn((x, y): (i32, i32), share: i32) -> (i32, i32) {
    // half pi
    let angle = (i64::from(share.clamp(0, ONE)) * 102_944) >> 16;
    let (s, c) = (sine(angle), cosine(angle));
    let (x, y) = (i64::from(x), i64::from(y));
    (((x * c - y * s + (1 << 15)) >> 16) as i32, ((x * s + y * c + (1 << 15)) >> 16) as i32)
}

// ----- the spring -----

/// The rates of a damped spring, in 1/65536 of 1/s.
struct Spring {
    /// Damping ratio, in thousandths.
    ratio: i64,
    /// How fast what is left goes away: the damping ratio times the angular
    /// frequency.
    decay: i64,
    /// The angular frequency it swings with, or how far apart its two rates are
    /// from `decay` when it does not swing.
    swing: i64,
}

impl Spring {
    fn new(damping: i32, stiffness: i32) -> Spring {
        let (ratio, stiffness) = (i64::from(damping.clamp(50, 20_000)), stiffness.clamp(1, 1_000_000) as u64);
        // the root of the stiffness
        let own = (stiffness << 32).isqrt() as i64;
        let side = (1_000_000 - ratio * ratio).unsigned_abs().isqrt() as i64;
        Spring { ratio, decay: own * ratio / 1000, swing: own * side / 1000 }
    }

    /// Milliseconds until it is 1/1000 or less from the end.
    fn length(&self) -> u32 {
        // it is never farther than A times e^-dt, nor than (1 + dt) e^-dt, which is 1/1000 at dt = 9.24
        let ln = |n: i64, d: i64| {
            let v = ((n << 16) / d.max(1)).max(1 << 16) as u64;
            let whole = v.ilog2() - 16;
            // straight between two powers, at most 0.09 below
            i64::from(whole) * 45426 + ((((v >> whole) as i64 - (1 << 16)) * 45426) >> 16) + 3900
        };
        const THOUSAND: i64 = 452_727;
        const TWICE: i64 = 605_553;
        let (left, rate) = if self.ratio <= 1000 {
            ((THOUSAND + ln(1000 * self.decay, self.ratio * self.swing)).min(TWICE), self.decay)
        } else {
            let slow = (self.decay - self.swing).max(1);
            ((THOUSAND + ln(self.decay + self.swing, 2 * self.swing)).min(TWICE), slow)
        };
        (left * 1000 / rate.max(1)).clamp(1, 10_000) as u32
    }

    fn at(&self, ms: u32) -> i32 {
        let t = i64::from(ms);
        // what is left of the way, from 1 to 0
        let left = if self.ratio > 1000 {
            let (slow, fast) = (self.decay - self.swing, self.decay + self.swing);
            (fast * fade_away(slow * t / 1000) - slow * fade_away(fast * t / 1000)) / (fast - slow).max(1)
        } else {
            let turned = self.swing * t / 1000;
            // sin(wt) / w goes to t as the swing goes away
            let sine = if turned < 1 << 8 { self.decay * t / 1000 } else { sine(turned) * self.decay / self.swing };
            (fade_away(self.decay * t / 1000) * (cosine(turned) + sine)) >> 16
        };
        (i64::from(ONE) - left) as i32
    }
}

/// e to the power of minus `x`, both in 1/65536.
fn fade_away(x: i64) -> i64 {
    // 2 to the power of minus (x log2 e): the whole part is a shift
    let bits = (x.max(0) * 94_548) >> 16;
    let whole = bits >> 16;
    if whole > 30 {
        return 0;
    }
    // and the rest, below ln 2, a few terms of the series
    let z = ((bits & 0xFFFF) * 45_426) >> 16;
    let mut sum = 1 << 16;
    for n in (1..=7).rev() {
        sum = (1 << 16) - ((z * sum) >> 16) / n;
    }
    sum >> whole
}

/// The sine of an angle in radians, both in 1/65536.
fn sine(x: i64) -> i64 {
    // twice pi, pi
    const TURN: i64 = 411_775;
    const HALF: i64 = 205_887;
    let x = x % TURN;
    let (x, down) = if x > HALF { (x - HALF, true) } else { (x, false) };
    // the first half is the same from both sides
    let x = x.min(HALF - x);
    let square = (x * x) >> 16;
    // x - x3/3! + x5/5! - x7/7! + x9/9!
    let mut sum = 1 << 16;
    for n in [72, 42, 20, 6] {
        sum = (1 << 16) - ((square * sum) >> 16) / n;
    }
    let v = (x * sum) >> 16;
    if down { -v } else { v }
}

/// The cosine.
fn cosine(x: i64) -> i64 {
    sine(x + 102_944)
}

// ----- layers -----

/// How a layer comes or goes, as a theme says. What is `None` is at its place
/// from the start. A layer that goes does the same backwards: it ends where
/// the values say it starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Passage {
    /// Its opacity goes from nothing to all.
    pub fade: Option<Move>,
    /// It comes from a place near its own.
    pub slide: Option<(Move, Distance)>,
    /// Its container grows from the side it opens from (from the middle when it
    /// opens from nothing), and what is in it shows as far as it goes.
    pub grow: Option<Grow>,
    /// What dims the rest, below a modal one, comes.
    pub scrim: Option<Move>,
}

impl Passage {
    /// It is there at once, and gone at once.
    pub const NONE: Passage = Passage { fade: None, slide: None, grow: None, scrim: None };

    /// Nothing of it moves.
    pub fn is_none(&self) -> bool {
        *self == Passage::NONE
    }
}

/// How far from its place a layer starts: towards what it opens from; up when it
/// is in the middle of the window, down when it is at the foot, and to the start
/// for a drawer. A negative one is on the other side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Distance {
    /// In logical pixels.
    Px(i32),
    /// In thousandths of its own height, or width for a drawer.
    Share(i32),
}

impl Distance {
    /// The same in display pixels.
    pub fn scaled(self, s: Scale) -> Distance {
        match self {
            Distance::Px(v) => Distance::Px(s.px(v)),
            share => share,
        }
    }

    /// Of something this long.
    pub fn of(self, whole: i32) -> i32 {
        match self {
            Distance::Px(v) => v,
            Distance::Share(v) => (i64::from(whole) * i64::from(v) / 1000) as i32,
        }
    }
}

/// See [`Passage::grow`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grow {
    /// The movement.
    pub how: Move,
    /// Its size at the start, in thousandths.
    pub from: i32,
    /// The container goes with it, border, corners and shadow; without, the
    /// whole layer is uncovered as it is.
    pub container: bool,
    /// What is in it comes along with the edge that moves; without, it is at its place and only uncovered.
    pub carries: bool,
    /// Its size at the start when it opens beside an item, as a menu of a menu, in thousandths.
    pub beside: i32,
}

/// A surface that shows, blurred, what is below it: each colour goes `light_share` of the way to the lightness of `light`, and then
/// `tint_share` of the way to the hue of `tint`, keeping its own lightness. Shares are of 255.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glass {
    /// Whose lightness it has.
    pub light: Rgb,
    /// How much of it.
    pub light_share: u8,
    /// Whose hue it has.
    pub tint: Rgb,
    /// How much of it.
    pub tint_share: u8,
    /// How much of a grain, which also hides the steps of a slow change.
    pub grain: u8,
}

// ----- parts -----

/// How far the bits of a state that is changing have come. At rest it is only
/// the state: a bit is all there or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fade {
    state: State,
    count: u8,
    bits: [(State, bool, i32); Fade::MOST],
}

impl Fade {
    /// Most changes on their way at once in a part.
    pub const MOST: usize = 6;

    /// A state at rest.
    pub const fn rest(state: State) -> Fade {
        Fade { state, count: 0, bits: [(State::NONE, false, 0); Fade::MOST] }
    }

    /// The same with a bit on its way: `shape` is of [`Animation::Shape`].
    pub fn with(mut self, bit: State, shape: bool, share: i32) -> Fade {
        if let Some(to) = self.bits.get_mut(usize::from(self.count)) {
            *to = (bit, shape, share);
            self.count += 1;
        }
        self
    }

    /// The same movement for a state that has a little more or less, such as that
    /// of a label: what does not go the same way in it is at rest.
    pub fn to(&self, state: State) -> Fade {
        let same = self.bits[..usize::from(self.count)].iter().filter(|b| state.has(b.0) == self.state.has(b.0));
        same.fold(Fade::rest(state), |f, b| f.with(b.0, b.1, b.2))
    }

    /// The state it goes to.
    pub const fn state(&self) -> State {
        self.state
    }

    /// Nothing is on its way.
    pub const fn is_rest(&self) -> bool {
        self.count == 0
    }

    fn moving(&self, shape: bool) -> impl Iterator<Item = (State, i32)> + '_ {
        self.bits[..usize::from(self.count)].iter().filter(move |b| b.1 == shape).map(|b| (b.0, b.2))
    }

    fn share(&self, bit: State, shape: bool) -> i32 {
        let end = if self.state.has(bit) { ONE } else { 0 };
        self.moving(shape).find(|b| b.0 == bit).map_or(end, |b| b.1)
    }

    /// How far a bit of the state is there, 0 to [`ONE`]: for colours. A spring
    /// may take it a little out of that.
    pub fn of(&self, bit: State) -> i32 {
        self.share(bit, false)
    }

    /// The same for what changes shape or place, which has a movement of its
    /// own, [`Animation::Shape`].
    pub fn shape(&self, bit: State) -> i32 {
        self.share(bit, true)
    }

    /// A colour that a theme gives for each state, on its way from one to
    /// another: `color` is asked with and without each bit that moves. At rest
    /// it is `color(state)`.
    pub fn mix(&self, color: impl Fn(State) -> Rgb) -> Rgb {
        self.blend(false, &color, &|a, b, share| mix(a, b, ((share.clamp(0, ONE) * 255 + ONE / 2) >> 16) as u8))
    }

    /// The same for a number: an opacity, a width.
    pub fn number(&self, value: impl Fn(State) -> i32) -> i32 {
        self.blend(false, &value, &between)
    }

    /// The same for a number of the shape, such as a radius: it moves with
    /// [`Animation::Shape`], and may go a little past the end.
    pub fn measure(&self, value: impl Fn(State) -> i32) -> i32 {
        self.blend(true, &value, &between)
    }

    fn blend<T: Copy + PartialEq>(&self, shape: bool, value: &impl Fn(State) -> T, mix: &impl Fn(T, T, i32) -> T) -> T {
        self.corner(shape, self.state, 0, value, mix)
    }

    /// Between the values with and without each bit from the `at`th on.
    fn corner<T: Copy + PartialEq>(&self, shape: bool, state: State, at: usize, value: &impl Fn(State) -> T, mix: &impl Fn(T, T, i32) -> T) -> T {
        let Some((bit, share)) = self.moving(shape).nth(at) else { return value(state) };
        let without = self.corner(shape, state.without(bit), at + 1, value, mix);
        let with = self.corner(shape, state.with(bit), at + 1, value, mix);
        if without == with { with } else { mix(without, with, share) }
    }
}

/// What a part that moves gets besides its state: see
/// [`crate::Style::draw_moving`].
#[derive(Clone, Copy, Debug)]
pub struct Moving<'a> {
    /// How far its state has changed.
    pub fade: Fade,
    /// The presses moving over it, the oldest first.
    pub inks: &'a [Ink],
}

impl Moving<'_> {
    /// The state it goes to.
    pub const fn state(&self) -> State {
        self.fade.state()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The same spring with the numbers of the machine.
    fn exact(damping: f64, stiffness: f64, t: f64) -> f64 {
        let own = stiffness.sqrt();
        if damping > 1.0 {
            let side = (damping * damping - 1.0).sqrt() * own;
            let (slow, fast) = (damping * own - side, damping * own + side);
            1.0 - (fast * (-slow * t).exp() - slow * (-fast * t).exp()) / (fast - slow)
        } else if damping == 1.0 {
            1.0 - (-own * t).exp() * (1.0 + own * t)
        } else {
            let (decay, swing) = (damping * own, (1.0 - damping * damping).sqrt() * own);
            1.0 - (-decay * t).exp() * ((swing * t).cos() + decay / swing * (swing * t).sin())
        }
    }

    #[test]
    fn a_spring_is_that_of_the_equation() {
        for damping in [200, 500, 600, 800, 860, 900, 990, 999, 1000, 1001, 1010, 1200, 2000] {
            for stiffness in [50, 200, 380, 700, 800, 1400, 1600, 3800, 10_000] {
                let m = Move::spring(damping, stiffness);
                for ms in 0..=m.length() + 5 {
                    let want = exact(f64::from(damping) / 1000.0, f64::from(stiffness), f64::from(ms) / 1000.0);
                    let far = (f64::from(m.at(ms)) / f64::from(ONE) - want).abs();
                    assert!(far < 0.002, "{damping} {stiffness} at {ms} of {}: {far}", m.length());
                }
                assert_eq!((m.at(0), m.at(m.length())), (0, ONE));
            }
        }
        // and it is not kept awake for long after it stands still
        let m = Move::spring(900, 700);
        assert!((250..400).contains(&m.length()), "{}", m.length());
    }

    #[test]
    fn a_quarter_of_a_turn_keeps_the_distance() {
        assert_eq!((quarter_turn((400, -30), 0), quarter_turn((400, -30), ONE)), ((400, -30), (30, 400)));
        assert_eq!(quarter_turn((1000, 0), ONE / 2), (707, 707));
        for share in (0..ONE).step_by(997) {
            let (x, y) = quarter_turn((300, 400), share);
            assert!((x * x + y * y - 250_000).abs() < 1500, "{share}: {x}, {y}");
        }
    }

    #[test]
    fn a_move_waits_goes_and_stays() {
        let m = Move::linear(100).after(50);
        assert_eq!([0, 50, 100, 150, 9000].map(|t| m.at(t)), [0, 0, ONE / 2, ONE, ONE]);
        // past the end and back
        let over = Move::bezier(1000, [340, 1560, 640, 1000]);
        assert!((0..1000).any(|t| over.at(t) > ONE) && over.at(1000) == ONE);
        // two cubics that meet
        const TWO: &[[i32; 6]] = &[[50, 0, 133, 60, 167, 400], [208, 820, 250, 1000, 1000, 1000]];
        let m = Move::path(10_000, TWO);
        let mut last = 0;
        for t in 0..=10_000 {
            let v = m.at(t);
            assert!(v + 32 >= last && v - last < 1500, "at {t}: {last} to {v}");
            last = v;
        }
        assert!((m.at(1670) - ONE * 4 / 10).abs() < 200);
        assert_eq!(Move::linear(0).at(0), ONE);
    }

    #[test]
    fn a_fade_goes_from_the_look_of_one_state_to_the_other() {
        let look = |s: State| if s.has(State::PUSHED) { 0x0000FF } else if s.has(State::HOT) { 0x00FF00 } else { 0xFF0000 };
        let to = State::HOT.with(State::ACTIVE);
        assert_eq!(Fade::rest(to).mix(look), 0x00FF00);
        assert_eq!(Fade::rest(to).of(State::HOT), ONE);
        for (share, want) in [(0, 0xFF0000), (ONE, 0x00FF00), (ONE / 2, 0x7F8000)] {
            assert_eq!(Fade::rest(to).with(State::HOT, false, share).mix(look), want);
        }
        // the press goes while the pointer is still there
        let both = Fade::rest(to).with(State::PUSHED, false, ONE).with(State::HOT, false, 0);
        assert_eq!(both.mix(look), 0x0000FF);
        assert_eq!((both.of(State::PUSHED), both.shape(State::PUSHED), both.shape(State::HOT)), (ONE, 0, ONE));
        let shape = Fade::rest(to).with(State::PUSHED, true, ONE + ONE / 10);
        assert_eq!(shape.measure(|s| if s.has(State::PUSHED) { 20 } else { 10 }), 21);
        assert_eq!(shape.mix(look), 0x00FF00);
    }
}
