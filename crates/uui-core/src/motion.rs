// SPDX-License-Identifier: MPL-2.0

//! What is on its way: the values a component moves, the states a part goes
//! through, and the layers that come and go. The model is in `docs/motion.md`.
//!
//! Everything is a function of the clock: a value is worked out when it is
//! asked, from where it started and when. So frames that are not painted change
//! nothing, and all the paints of one moment see the same.

use alloc::boxed::Box;
use alloc::vec::Vec;

pub use uui_scene::shape::sides_of as beside;
use crate::shape::{inset, intersect, is_empty};
use crate::{Anchor, Animation, Change, Common, Curve, Distance, Env, Extent, Fade, Move, ONE, Part, Passage, Rect, ScrollPart, State, Style, between, part_of};

/// The bits of a state that a part may go through little by little. Being
/// disabled is of a whole component: see [`Dim`].
const TRACKED: State = PASSING.with(State::ERROR).with(State::CHECKED).with(State::MIXED).with(State::SELECTED).with(State::EMPHASIZED).with(State::AFTER_SELECTED).with(State::OPEN);

/// Those that few parts of a component have at a time.
const PASSING: State = State::HOT.with(State::PUSHED).with(State::FOCUSED).with(State::NEAR);

/// Most parts of a component whose state is kept. Past it, a mark that many
/// have, such as being selected, changes at once.
const LITS: usize = 24;

/// Most changes of the parts of a component on their way; more are there at
/// once.
const SLOTS: usize = 24;

/// The sort of movement of a bit of the state.
fn animation_of(part: Part, bit: State) -> Animation {
    match bit {
        State::CHECKED | State::MIXED => Animation::Toggle,
        // the highlight of a menu is where the pointer or the keyboard is
        State::SELECTED if matches!(part, Part::MenuItem | Part::Common(Common::BaselineMenu(uui_theme::MenuPart::Item))) => Animation::State,
        State::SELECTED | State::EMPHASIZED | State::AFTER_SELECTED => Animation::Selection,
        State::OPEN => Animation::Expand,
        State::NEAR => Animation::Scroll,
        _ => Animation::State,
    }
}

fn bits(state: State) -> impl Iterator<Item = State> {
    let mut left = state.0;
    core::iter::from_fn(move || {
        // the lowest one left
        let bit = State(1u16.checked_shl(left.trailing_zeros())?);
        left &= left - 1;
        Some(bit)
    })
}

/// The same part, whatever its value or position.
pub(crate) fn same_kind(a: Part, b: Part) -> bool {
    use core::mem::discriminant;
    match (a, b) {
        (Part::Common(a), Part::Common(b)) => discriminant(&a) == discriminant(&b),
        _ => discriminant(&a) == discriminant(&b),
    }
}

/// One of these is in a component, and goes from place to place in it: it is known
/// by what it is and not by where.
fn travels(part: Part) -> bool {
    matches!(part, Part::Common(Common::Mark(_) | Common::SliderThumb) | Part::Scroll { part: ScrollPart::Thumb, .. })
}

/// The part that was painted in `l` is the same thing as the one in `r`: one that starts
/// there too may have another size, as a chip that makes room for its mark.
fn is_same(l: &Lit, part: Part, r: Rect, frame: bool, (stands, group): (bool, u8)) -> bool {
    l.frame == frame && l.group == group && if travels(part) && !stands { l.part == part && !l.stands } else { l.r[..2] == r[..2] && same_kind(l.part, part) && !l.travels() }
}

/// `r` in the coordinates of a node, or back with `to` negative.
fn from(r: Rect, to: (i32, i32)) -> Rect {
    [r[0] - to.0, r[1] - to.1, r[2] - to.0, r[3] - to.1]
}

/// The smallest rectangle around two; an empty one counts for nothing.
pub(crate) fn join(a: Rect, b: Rect) -> Rect {
    if is_empty(a) {
        return b;
    }
    if is_empty(b) {
        return a;
    }
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Where a movement is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Phase {
    /// It starts later, at this time.
    Waits(u32),
    Moves,
    Over,
}

fn phase(how: &Move, start: u32, clock: u32) -> Phase {
    let age = clock.wrapping_sub(start);
    if age >= how.length() {
        Phase::Over
    } else if age < how.delay {
        Phase::Waits(start.wrapping_add(how.delay))
    } else {
        Phase::Moves
    }
}

/// A part that is not at rest, or was not when it was last painted.
struct Lit {
    part: Part,
    /// From the corner of the node.
    r: Rect,
    state: State,
    /// Of the frame theme.
    frame: bool,
    /// The last frame it was painted in.
    seen: u32,
    /// One of several marks, each of an item that stays where it is ([`crate::Paint::mark_of`]).
    stands: bool,
    /// What starts at the same place in another group is another thing ([`crate::Paint::apart`]).
    group: u8,
}

impl Lit {
    fn travels(&self) -> bool {
        travels(self.part) && !self.stands
    }
}

/// A bit of the state of a [`Lit`] on its way.
struct Slot {
    lit: usize,
    bit: State,
    /// It is the one of [`Animation::Shape`].
    shape: bool,
    from: i32,
    start: u32,
}

/// A component on its way to being disabled, or back: all its parts at once.
struct Dim {
    on: bool,
    from: i32,
    start: u32,
    /// The part that takes the longest to show it, and how long.
    part: Option<(Part, bool, u32)>,
}

impl Dim {
    fn value(&self, env: &Env, part: Part, frame: bool) -> i32 {
        let end = if self.on { ONE } else { 0 };
        env.how_bit(part, frame, State::DISABLED, false, self.on).map_or(end, |h| between(self.from, end, h.at(env.clock.wrapping_sub(self.start))))
    }

    fn is_over(&self, env: &Env) -> bool {
        self.part.is_none_or(|p| env.clock.wrapping_sub(self.start) >= p.2)
    }
}

/// Rows that are scrolled by a value: their pixels are moved.
#[derive(Clone, Copy)]
pub(crate) struct Glide {
    pub r: Rect,
    /// From side to side.
    pub across: bool,
    /// They are never seen farther than this, nor before 0, wherever the value is.
    pub most: i32,
}

/// All that goes with rows that glided, the rows, and how far.
pub(crate) type Glided = (Rect, Rect, (i32, i32));

/// A value a component moves.
struct Tween {
    key: u8,
    animation: Animation,
    part: Part,
    from: [i32; 4],
    to: [i32; 4],
    start: u32,
    moving: bool,
    /// It grew, came or opened.
    on: bool,
    /// The layout asks it.
    layout: bool,
    /// It is a place: what is painted is where it was and where it is.
    place: bool,
    /// What it is the place of.
    what: Option<usize>,
    /// The parts in `area` are in other places at each frame.
    shifts: bool,
    /// How far these rows are scrolled. From the corner of the node.
    rows: Option<Glide>,
    /// It is how far `area` is filled: see [`filled`].
    fills: bool,
    /// The value for which the pixels were moved last.
    seen: i32,
    /// The least and the most it was painted with since the last step.
    span: (i32, i32),
    /// How it goes, when the app says it and not the theme.
    own: Option<Move>,
    /// What is painted again while it moves, from the corner of the node.
    area: Rect,
}

/// What a component asks of a value.
pub(crate) struct Wish {
    pub key: u8,
    pub animation: Animation,
    pub part: Part,
    pub to: [i32; 4],
    /// The direction, when the value does not tell it.
    pub on: Option<bool>,
    pub layout: bool,
    pub place: bool,
    /// Of a place: what is there. When only the place changes, that thing moved
    /// and this goes with it.
    pub what: Option<usize>,
    /// See [`Tween::shifts`].
    pub shifts: bool,
    /// See [`Tween::rows`]; in the window.
    pub rows: Option<Glide>,
    /// See [`Tween::fills`].
    pub fills: bool,
    /// It starts here, whatever it was.
    pub from: Option<i32>,
    /// It starts here when it was not asked since the component came into sight.
    pub enters: Option<i32>,
    /// See [`Tween::own`].
    pub own: Option<Move>,
    /// In the window.
    pub area: Rect,
}

impl Wish {
    /// A number that goes to `to`.
    pub fn new(key: u8, animation: Animation, part: Part, to: i32) -> Wish {
        Wish { key, animation, part, to: [to, 0, 0, 0], on: None, layout: false, place: false, what: None, shifts: false, rows: None, fills: false, from: None, enters: None, own: None, area: [0; 4] }
    }

    /// 0 to [`ONE`].
    pub fn share(key: u8, animation: Animation, part: Part, on: bool) -> Wish {
        Wish { on: Some(on), ..Wish::new(key, animation, part, if on { ONE } else { 0 }) }
    }
}

/// What a node has on its way, and what it was last seen as.
#[derive(Default)]
pub(crate) struct NodeMotion {
    lits: Vec<Lit>,
    slots: Vec<Slot>,
    tweens: Vec<Tween>,
    dim: Option<Dim>,
    /// There were more parts than are kept.
    crowded: bool,
    /// It is in the list of those that move.
    pub listed: bool,
    /// Where the labels of the parts on their way are.
    labels: Rect,
    /// Of the node, when a place was last asked.
    size: Extent,
    /// In this frame other things are at the places of this area.
    shifted: (u32, Rect),
    /// And what is known there changes at once too.
    settled: Settled,
}

/// Which of the parts that are known change at once in a frame where they scroll.
#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Settled {
    #[default]
    None,
    /// Those that do not go from place to place ([`travels`]): on the way of a glide.
    Rows,
    /// In the frame after the event.
    All,
}

impl NodeMotion {
    /// Something of it is not where it will end.
    pub fn moves(&self) -> bool {
        !self.slots.is_empty() || self.dims() || self.tweens.iter().any(|t| t.moving)
    }

    /// Some part of it shows that it is being disabled, or not any more.
    fn dims(&self) -> bool {
        self.dim.as_ref().is_some_and(|d| d.part.is_some())
    }

    /// The layout has to be done again as it moves.
    pub fn arranges(&self) -> bool {
        self.tweens.iter().any(|t| t.moving && t.layout)
    }

    /// No part of what was painted shows that it was disabled.
    pub fn painted(&mut self) {
        self.dim.take_if(|d| d.part.is_none());
    }

    /// Forgets the parts: what is in their places is another thing. Tells where
    /// one was on its way, which is painted again.
    pub fn forget_parts(&mut self, env: &Env, corner: (i32, i32), mut paint: impl FnMut(Rect)) {
        self.slots.iter().for_each(|s| paint(self.area(env, s, corner)));
        if !self.slots.is_empty() && !is_empty(self.labels) {
            paint(from(self.labels, (-corner.0, -corner.1)));
        }
        self.lits.clear();
        self.slots.clear();
        self.crowded = false;
    }

    /// Forgets the parts that were not painted in a frame that painted all.
    pub fn forget_unseen(&mut self, frame: u32) {
        for i in (0..self.lits.len()).rev() {
            if self.lits[i].seen != frame {
                self.drop_lit(i);
            }
        }
    }

    /// In a frame, what is in `area`, from the corner of the node, is not what was
    /// there: nothing of it changes, it is as it is.
    pub fn shift(&mut self, frame: u32, area: Rect) {
        self.note_shift(frame, area, Settled::None);
        for i in (0..self.lits.len()).rev() {
            if !is_empty(intersect(self.lits[i].r, area)) && !self.lits[i].travels() {
                self.drop_lit(i);
            }
        }
    }

    /// The parts at the places of an area are others in a frame. Two in one frame are one.
    fn note_shift(&mut self, frame: u32, area: Rect, settled: Settled) {
        let more = self.shifted.0 == frame;
        self.shifted = (frame, if more { join(self.shifted.1, area) } else { area });
        self.settled = if more { self.settled.max(settled) } else { settled };
    }

    /// The rows in `rows` go `by` pixels away, with their pixels: what is known of them goes
    /// along, and what was changing in `area` is at its end in this frame. Both are from the corner of the node, and
    /// `paint` gets what has to be painted, in the window, where it was. False when that cannot be known: then
    /// all is to be painted, and nothing was changed.
    pub fn scroll(&mut self, env: &Env, corner: (i32, i32), frame: u32, (area, rows, by): (Rect, Rect, (i32, i32)), settled: Settled, mut paint: impl FnMut(Rect)) -> bool {
        // of some parts it is not known how they are, or something else moves the rows too
        if self.crowded || self.tweens.iter().any(|t| t.moving && !t.place && t.rows.is_none() && !is_empty(intersect(t.area, rows))) {
            return false;
        }
        let stays = |l: &Lit| settled == Settled::Rows && (l.travels() || is_empty(intersect(l.r, area)));
        let mut labels = false;
        for s in self.slots.iter().filter(|s| !stays(&self.lits[s.lit])) {
            paint(self.area(env, s, corner));
            labels = true;
        }
        if labels && !is_empty(self.labels) {
            paint(from(self.labels, (-corner.0, -corner.1)));
        }
        let lits = &self.lits;
        self.slots.retain(|s| stays(&lits[s.lit]));
        for i in (0..self.lits.len()).rev() {
            let l = &mut self.lits[i];
            // what is all around the rows, as the box they are in, stands still
            if !is_empty(intersect(l.r, rows)) && intersect(l.r, rows) != rows {
                l.r = from(l.r, (-by.0, -by.1));
                if is_empty(intersect(l.r, rows)) {
                    self.drop_lit(i);
                }
            }
        }
        // the mark of the chosen row is one of them also where it is not seen, and may be on its way into view
        for t in self.tweens.iter_mut().filter(|t| t.place && (travels(t.part) || !is_empty(intersect(t.area, rows)))) {
            for r in [&mut t.from, &mut t.to, &mut t.area] {
                *r = from(*r, (-by.0, -by.1));
            }
        }
        self.note_shift(frame, area, settled);
        true
    }

    /// How far the rows of a component have glided since the last time, down and from side to side: all
    /// its area, the rows, and by how much, from the corner of the node.
    pub fn glided(&mut self, env: &Env) -> [Option<Glided>; 2] {
        [false, true].map(|across| {
            let t = self.tweens.iter_mut().find(|t| t.moving && t.rows.is_some_and(|g| g.across == across))?;
            let g = t.rows?;
            let now = t.value(env)[0];
            let by = core::mem::replace(&mut t.seen, now).clamp(0, g.most) - now.clamp(0, g.most);
            Some((t.area, g.r, if across { (by, 0) } else { (0, by) }))
        })
    }

    fn drop_lit(&mut self, at: usize) {
        self.lits.swap_remove(at);
        let last = self.lits.len();
        self.slots.retain(|s| s.lit != at);
        self.slots.iter_mut().filter(|s| s.lit == last).for_each(|s| s.lit = at);
    }

    /// Everything to its end, with no more frames.
    pub fn finish(&mut self) {
        self.slots.clear();
        self.dim = None;
        self.tweens.iter_mut().for_each(|t| (t.moving, t.seen) = (false, t.to[0]));
        self.lits.retain(|l| l.state != State::NONE);
    }

    /// A value is there already, or would be at once.
    pub fn is_at(&self, wish: &Wish) -> bool {
        self.tweens.iter().find(|t| t.key == wish.key).is_none_or(|t| !t.moving && t.to == wish.to)
    }

    /// When the next thing happens: now, or at a time.
    pub fn next(&self, env: &Env) -> Option<Phase> {
        if self.dims() {
            return Some(Phase::Moves);
        }
        let mut soonest: Option<u32> = None;
        let all = self.slots.iter().map(|s| (self.how_slot(env, s), s.start)).chain(self.tweens.iter().filter(|t| t.moving).map(|t| (t.how(env), t.start)));
        for (how, start) in all {
            match how.map_or(Phase::Over, |h| phase(&h, start, env.clock)) {
                Phase::Waits(at) => soonest = Some(soonest.map_or(at, |s| if at.wrapping_sub(s).cast_signed() < 0 { at } else { s })),
                _ => return Some(Phase::Moves),
            }
        }
        soonest.map(Phase::Waits)
    }

    fn how_slot(&self, env: &Env, s: &Slot) -> Option<Move> {
        let lit = &self.lits[s.lit];
        env.how_bit(lit.part, lit.frame, s.bit, s.shape, lit.state.has(s.bit))
    }

    /// Where a part on its way is painted, in the window.
    fn area(&self, env: &Env, s: &Slot, corner: (i32, i32)) -> Rect {
        let lit = &self.lits[s.lit];
        inset(from(lit.r, (-corner.0, -corner.1)), -env.scale().px(env.theme(lit.frame).reach(lit.part)).max(env.px(1)))
    }

    fn value(&self, env: &Env, s: &Slot) -> i32 {
        let end = if self.lits[s.lit].state.has(s.bit) { ONE } else { 0 };
        self.how_slot(env, s).map_or(end, |h| between(s.from, end, h.at(env.clock.wrapping_sub(s.start))))
    }

    /// Tells what has to be painted at this moment, in the window, and ends what
    /// has come to its end: it is painted there a last time. True when all of the
    /// component has to be painted.
    pub fn step(&mut self, env: &Env, corner: (i32, i32), mut paint: impl FnMut(Rect)) -> bool {
        let all = self.dims();
        if self.dim.as_ref().is_some_and(|d| d.is_over(env)) {
            self.dim = None;
        }
        let back = (-corner.0, -corner.1);
        let mut labels = false;
        for i in (0..self.slots.len()).rev() {
            let s = &self.slots[i];
            let now = self.how_slot(env, s).map_or(Phase::Over, |h| phase(&h, s.start, env.clock));
            if matches!(now, Phase::Waits(_)) {
                continue;
            }
            paint(self.area(env, s, corner));
            labels = true;
            if now == Phase::Over {
                self.slots.remove(i);
            }
        }
        if labels && !is_empty(self.labels) {
            paint(from(self.labels, back));
        }
        if self.slots.is_empty() {
            self.labels = [0; 4];
            self.lits.retain(|l| l.state != State::NONE);
        }
        for i in 0..self.tweens.len() {
            let t = &self.tweens[i];
            if t.moving && t.rows.is_some() {
                let area = t.area;
                self.note_shift(env.frames, area, Settled::Rows);
            } else if t.moving && t.shifts {
                self.shift(env.frames, t.area);
            }
        }
        for t in self.tweens.iter_mut().filter(|t| t.moving) {
            let how = t.how(env);
            let now = how.map_or(Phase::Over, |h| phase(&h, t.start, env.clock));
            if matches!(now, Phase::Waits(_)) {
                continue;
            }
            if !is_empty(t.area) {
                let reach = env.scale().px(env.style.reach(t.part)).max(env.px(1));
                if t.place {
                    // where it was painted last, and where it goes now
                    paint(inset(from(t.area, back), -reach));
                    t.area = t.value(env);
                }
                match t.rows {
                    // the pixels of the rows were moved: only the bar is left
                    Some(g) => beside(t.area, g.r).into_iter().filter(|r| !is_empty(*r)).for_each(|r| paint(from(r, back))),
                    None if t.fills => {
                        let now = t.value(env)[0];
                        let (a, b) = core::mem::replace(&mut t.span, (now, now));
                        paint(from(filled(env, t.area, a.min(now), b.max(now)), back));
                    }
                    None => paint(inset(from(t.area, back), -reach)),
                }
            }
            if now == Phase::Over {
                t.moving = false;
            }
        }
        all
    }

    /// Something of it glides, and is not there yet.
    pub fn glides(&self, env: &Env) -> bool {
        self.tweens.iter().any(|t| t.moving && t.animation == Animation::Scroll && t.how(env).is_some_and(|h| phase(&h, t.start, env.clock) != Phase::Over))
    }

    /// The value of a key now, when it was asked before.
    pub fn now(&self, env: &Env, key: u8) -> Option<i32> {
        self.tweens.iter().find(|t| t.key == key).map(|t| t.value(env)[0])
    }
}

/// What changes in a bar filled to a value that goes from one to another, in thousandths. Its ends are
/// round, and there may be a gap after what is filled.
pub fn filled(env: &Env, bar: Rect, from: i32, to: i32) -> Rect {
    let at = |v: i32| bar[0] + (i64::from(bar[2] - bar[0]) * i64::from(v) / 1000) as i32;
    let end = bar[3] - bar[1] + env.px(8);
    intersect(bar, [at(from.min(to)) - end, bar[1], at(from.max(to)) + end, bar[3]])
}

impl Tween {
    fn side(&self, env: &Env, on: bool) -> Option<Move> {
        if self.own.is_some() {
            return self.own.filter(|_| env.moves(self.animation));
        }
        env.how(&*env.style, Change { animation: self.animation, part: self.part, state: State::NONE, on })
    }

    /// When it moves, and for how long.
    fn how(&self, env: &Env) -> Option<Move> {
        if self.place { both(self.side(env, true), self.side(env, false)) } else { self.side(env, self.on) }
    }

    fn value(&self, env: &Env) -> [i32; 4] {
        if !self.moving {
            return self.to;
        }
        let age = env.clock.wrapping_sub(self.start);
        let share = |on| self.side(env, on).map_or(ONE, |h| h.at(age));
        if !self.place {
            let share = share(self.on);
            return core::array::from_fn(|i| between(self.from[i], self.to[i], share));
        }
        // the sides of a place go each in its own way: those in front, and those behind
        let (front, back) = (share(true), share(false));
        core::array::from_fn(|i| between(self.from[i], self.to[i], if (self.to[i] > self.from[i]) == (i >= 2) { front } else { back }))
    }
}

/// From when the first of the two moves until both are there.
fn both(a: Option<Move>, b: Option<Move>) -> Option<Move> {
    let (Some(a), Some(b)) = (a, b) else { return a.or(b) };
    let start = a.delay.min(b.delay);
    Some(Move::linear(a.length().max(b.length()) - start).after(start))
}

/// A new movement may start.
fn starts(env: &Env, how: Option<Move>) -> bool {
    // without a clock nothing would ever get to its end
    env.ticked && !env.hurried && how.is_some_and(|h| h.length() > 0)
}

impl Env {
    fn theme(&self, frame: bool) -> &dyn Style {
        if frame { &*self.frame } else { &*self.style }
    }

    /// How a theme shows a change, when its sort of movement moves.
    fn how(&self, style: &dyn Style, change: Change) -> Option<Move> {
        if self.moves(change.animation) { style.moves(change) } else { None }
    }

    fn how_bit(&self, part: Part, frame: bool, bit: State, shape: bool, on: bool) -> Option<Move> {
        let animation = if shape { Animation::Shape } else { animation_of(part, bit) };
        self.how(self.theme(frame), Change { animation, part, state: bit, on })
    }

    /// The theme shows this bit of a part coming or going.
    fn fades(&self, part: Part, frame: bool, bit: State) -> bool {
        let theme = self.theme(frame);
        [animation_of(part, bit), Animation::Shape]
            .into_iter()
            .any(|animation| self.moves(animation) && [true, false].into_iter().any(|on| theme.moves(Change { animation, part, state: bit, on }).is_some()))
    }

    /// The value a component asks, on its way to the one it wants. `corner` and
    /// `size` are of the node.
    pub(crate) fn tween(&self, motion: &mut Option<Box<NodeMotion>>, corner: (i32, i32), size: Extent, wish: &Wish) -> [i32; 4] {
        let how = |on| match wish.own {
            Some(own) => self.moves(wish.animation).then_some(own),
            None => self.how(&*self.style, Change { animation: wish.animation, part: wish.part, state: State::NONE, on }),
        };
        let at = motion.as_ref().and_then(|m| m.tweens.iter().position(|t| t.key == wish.key));
        if self.sampling.get() {
            // where it goes: what is on its way below something may not be painted, and nobody would tell of it
            return wish.to;
        }
        if self.probing.get() {
            // as it was last asked
            let now = at.and_then(|at| Some(motion.as_ref()?.tweens[at].value(self)));
            return now.map_or(wish.to, |v| if wish.place { from(v, (-corner.0, -corner.1)) } else { v });
        }
        if how(true).is_none() && how(false).is_none() {
            // it is there at once, and starts from there if this changes
            if let (Some(m), Some(at)) = (motion, at) {
                m.tweens.swap_remove(at);
            }
            return wish.to;
        }
        let m = motion.get_or_insert_default();
        let to = if wish.place { from(wish.to, corner) } else { wish.to };
        let back = |v: [i32; 4]| if wish.place { from(v, (-corner.0, -corner.1)) } else { v };
        let other_size = wish.place && core::mem::replace(&mut m.size, size) != size;
        let area = from(wish.area, corner);
        let rows = wish.rows.map(|g| Glide { r: from(g.r, corner), ..g });
        let Some(at) = at else {
            m.tweens.reserve_exact(1);
            let area = if wish.place { to } else { area };
            let start = wish.from.or(wish.enters);
            let on = wish.on.unwrap_or(start.is_none_or(|f| to[0] >= f));
            let from = start.map_or(to, |f| [f, 0, 0, 0]);
            let moving = from != to && starts(self, how(on));
            m.tweens.push(Tween { key: wish.key, animation: wish.animation, part: wish.part, from, to, start: self.clock, moving, on, layout: wish.layout, place: wish.place, what: wish.what, shifts: wish.shifts, rows, fills: wish.fills, seen: if moving { from[0] } else { to[0] }, span: (from[0], from[0]), own: wish.own, area });
            return if moving { [from[0], 0, 0, 0] } else { wish.to };
        };
        let t = &mut m.tweens[at];
        t.layout |= wish.layout;
        (t.shifts, t.rows, t.own) = (wish.shifts, rows, wish.own);
        if wish.place && wish.what.is_some() && core::mem::replace(&mut t.what, wish.what) == wish.what {
            // the same thing in another place
            for i in 0..4 {
                t.from[i] += to[i] - t.to[i];
            }
            t.to = to;
        }
        if let Some(from) = wish.from {
            (t.from[0], t.to[0], t.moving) = (from, from, false);
            t.on = wish.on.unwrap_or(to[0] >= from);
        }
        if t.to != to {
            let now = t.value(self);
            let on = wish.on.unwrap_or(to[0] >= t.to[0]);
            // what is in another place because the component has another size did not move
            let how = if wish.place { both(how(true), how(false)) } else { how(on) };
            t.moving = starts(self, how) && now != to && !other_size;
            (t.from, t.to, t.start, t.on) = (now, to, self.clock, on);
            (t.animation, t.part) = (wish.animation, wish.part);
        }
        let value = t.value(self);
        t.seen = value[0];
        t.span = (t.span.0.min(value[0]), t.span.1.max(value[0]));
        // what the layout moves may have something of its own to paint too
        if !wish.layout {
            t.area = if t.place { value } else { area };
        }
        back(value)
    }

    /// How far the state of a part that is being painted has come. `corner` is
    /// of the node; `fresh` says that what is at a place may be there for the
    /// first time.
    pub(crate) fn fade(&self, part: Part, r: Rect, state: State, frame: bool) -> Fade {
        let rest = Fade::rest(state);
        let Some((corner, fresh)) = self.painting.get() else { return rest };
        let mut motion = self.motion.borrow_mut();
        let rest = match motion.as_mut().and_then(|m| m.dim.as_mut()).filter(|d| d.on == state.has(State::DISABLED)) {
            Some(d) => match self.how_bit(part, frame, State::DISABLED, false, d.on) {
                Some(how) => {
                    if d.part.is_none_or(|p| p.2 < how.length()) {
                        d.part = Some((part, frame, how.length()));
                    }
                    rest.with(State::DISABLED, false, d.value(self, part, frame))
                }
                None => rest,
            },
            None => rest,
        };
        let lit = state.only(TRACKED);
        if motion.is_none() && lit == State::NONE {
            return rest;
        }
        let (place, stands, group) = (from(r, corner), self.stands.get(), self.group.get());
        let now = self.frames;
        let found = motion.as_ref().and_then(|m| m.lits.iter().position(|l| is_same(l, part, place, frame, (stands, group))));
        let fresh = fresh || motion.as_ref().is_some_and(|m| m.shifted.0 == now && !is_empty(intersect(m.shifted.1, place)));
        let (at, before) = match found {
            Some(at) => {
                let m = motion.as_mut().expect("it was found");
                let l = &mut m.lits[at];
                if l.state != lit && l.seen == now {
                    // another part of the same kind in the same place
                    return rest;
                }
                (l.seen, l.r) = (now, place);
                let before = core::mem::replace(&mut l.state, lit);
                let at_once = match m.settled {
                    Settled::None => false,
                    Settled::Rows => stands || !travels(part),
                    Settled::All => true,
                };
                (at, if at_once && m.shifted.0 == now && !is_empty(intersect(m.shifted.1, place)) { lit } else { before })
            }
            None => {
                if !bits(lit).any(|b| self.fades(part, frame, b)) {
                    return rest;
                }
                let m = motion.get_or_insert_default();
                if m.lits.len() == LITS {
                    m.crowded = true;
                    // one that is only marked gives its place
                    let Some(old) = (0..LITS).find(|i| m.lits[*i].state.only(PASSING) == State::NONE && m.slots.iter().all(|s| s.lit != *i)) else { return rest };
                    m.drop_lit(old);
                }
                m.lits.reserve_exact(1);
                m.lits.push(Lit { part, r: place, state: lit, frame, seen: now, stands, group });
                // of what is not kept it is not known how it was
                let known = if m.crowded { PASSING } else { TRACKED };
                (m.lits.len() - 1, if fresh { lit } else { lit.without(known) })
            }
        };
        let m = motion.as_mut().expect("it is there");
        for bit in bits(State(before.0 ^ lit.0)) {
            for shape in [false, true] {
                let slot = m.slots.iter().position(|s| (s.lit, s.bit, s.shape) == (at, bit, shape));
                let how = self.how_bit(part, frame, bit, shape, lit.has(bit));
                let from = match slot {
                    // `before` is what the value was going to
                    Some(i) => {
                        let s = m.slots.remove(i);
                        let end = if before.has(bit) { ONE } else { 0 };
                        self.how_bit(part, frame, bit, shape, before.has(bit)).map_or(end, |h| between(s.from, end, h.at(self.clock.wrapping_sub(s.start))))
                    }
                    None if before.has(bit) => ONE,
                    None => 0,
                };
                if starts(self, how) && m.slots.len() < SLOTS {
                    m.slots.push(Slot { lit: at, bit, shape, from, start: self.clock });
                }
            }
        }
        let fade = m.slots.iter().filter(|s| s.lit == at).fold(rest, |f, s| f.with(s.bit, s.shape, m.value(self, s)));
        if lit == State::NONE && fade.is_rest() {
            m.drop_lit(at);
        }
        fade
    }

    /// In this frame, what is in `area` and was not there before has not changed: it only came to that place.
    pub(crate) fn renew(&self, area: Rect) {
        let Some((corner, _)) = self.painting.get() else { return };
        let mut motion = self.motion.borrow_mut();
        let m = motion.get_or_insert_default();
        m.note_shift(self.frames, from(area, corner), Settled::None);
    }

    /// Some of these bits of the state of a part that was painted in this frame are on
    /// their way.
    pub(crate) fn is_fading(&self, part: Part, r: Rect, state: State) -> bool {
        let (Some((corner, _)), motion) = (self.painting.get(), self.motion.borrow()) else { return false };
        let Some(m) = motion.as_ref().filter(|m| !m.slots.is_empty()) else { return false };
        let r = from(r, corner);
        m.slots.iter().any(|s| s.bit.0 & state.0 != 0 && is_same(&m.lits[s.lit], part, r, false, (self.stands.get(), self.group.get())))
    }

    /// The value of a key is not kept any more.
    pub(crate) fn drop_tween(&self, key: u8) {
        if self.probing.get() {
            return;
        }
        if let Some(m) = self.motion.borrow_mut().as_mut() {
            m.tweens.retain(|t| t.key != key);
        }
    }

    /// A component that is being painted was disabled, or is not any more, since
    /// it was last painted.
    pub(crate) fn dims(&self, on: bool) {
        if !self.ticked || self.hurried || !self.moves(Animation::State) {
            return;
        }
        let mut motion = self.motion.borrow_mut();
        let m = motion.get_or_insert_default();
        let before = m.dim.as_ref().and_then(|d| d.part.map(|p| d.value(self, p.0, p.1)));
        m.dim = Some(Dim { on, from: before.unwrap_or(if on { 0 } else { ONE }), start: self.clock, part: None });
    }

    /// The label of a part on its way was painted here: it is painted again with
    /// the part.
    pub(crate) fn note_label(&self, r: Rect) {
        if let (Some((corner, _)), Some(m)) = (self.painting.get(), self.motion.borrow_mut().as_mut()) {
            m.labels = join(m.labels, from(inset(r, -self.px(1)), corner));
        }
    }
}

// ----- layers -----

/// A layer on its way in or out.
#[derive(Clone, Copy)]
pub(crate) struct Way {
    /// Its surface.
    pub part: Part,
    /// It comes.
    pub on: bool,
    /// The first frame of it.
    pub start: Option<u32>,
    /// How much of its opacity, place, size and scrim there was at the start.
    pub from: [i32; 4],
    /// What it covered when it was last painted.
    pub shown: Rect,
}

/// How a layer on its way is at a moment.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    pub opacity: u8,
    pub offset: (i32, i32),
    /// The part of its rectangle that is there, and whether its container is
    /// only that.
    pub grown: Option<(Rect, bool)>,
    /// How far from its place what is in it is, when it comes along with the edge that moves.
    pub carried: (i32, i32),
    pub scrim: u8,
}

impl Way {
    pub fn new(part: Part, on: bool, from: [i32; 4]) -> Way {
        Way { part, on, start: None, from, shown: [0; 4] }
    }

    fn moves(passage: &Passage) -> [Option<Move>; 4] {
        [passage.fade, passage.slide.map(|s| s.0), passage.grow.map(|g| g.how), passage.scrim]
    }

    /// The theme, or the setting, has nothing to show of it.
    pub fn is_none(&self, env: &Env) -> bool {
        !env.moves(Animation::Open) || env.style.passage(self.part, self.on).is_none()
    }

    pub fn phase(&self, env: &Env) -> Phase {
        let Some(start) = self.start else { return Phase::Moves };
        if self.is_none(env) {
            return Phase::Over;
        }
        let passage = env.style.passage(self.part, self.on);
        let mut all = Phase::Over;
        for how in Way::moves(&passage).iter().flatten() {
            all = match (all, phase(how, start, env.clock)) {
                (Phase::Moves, _) | (_, Phase::Moves) => return Phase::Moves,
                (Phase::Waits(a), Phase::Waits(b)) => Phase::Waits(if a.wrapping_sub(b).cast_signed() < 0 { a } else { b }),
                (Phase::Waits(a), _) | (_, Phase::Waits(a)) => Phase::Waits(a),
                _ => Phase::Over,
            };
        }
        all
    }

    /// How much there is of each now.
    pub fn values(&self, env: &Env) -> [i32; 4] {
        let passage = env.style.passage(self.part, self.on);
        let Some(start) = self.start.filter(|_| !self.is_none(env)) else { return [ONE; 4] };
        let moves = Way::moves(&passage);
        core::array::from_fn(|i| match moves[i] {
            Some(how) => between(self.from[i], if self.on { ONE } else { 0 }, how.at(env.clock.wrapping_sub(start))),
            // it stays as it is until the end
            None => ONE,
        })
    }

    /// The same as seen by who paints a layer with the rectangle `r`.
    pub fn look(&self, env: &Env, r: Rect, anchor: Anchor) -> Look {
        let passage = env.style.passage(self.part, self.on);
        let [fade, slide, grow, scrim] = self.values(env);
        let alpha = |v: i32| ((v.clamp(0, ONE) * 255 + ONE / 2) >> 16) as u8;
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        // towards what it opens from: where there was no room beside it the layer covers
        // some of it, and the side that is near counts
        let side = |a: i32, b: i32, from: i32, to: i32| if a + b >= from + to { -1 } else { 1 };
        let (dx, dy) = match anchor {
            Anchor::Over { .. } => (0, -1),
            Anchor::Below { r: from, .. } | Anchor::Above(from) => (0, side(r[1], r[3], from[1], from[3])),
            Anchor::At(_, y) => (0, side(r[1], r[3], y, y)),
            Anchor::Beside(from) => (side(r[0], r[2], from[0], from[2]), 0),
            Anchor::Centre => (0, -1),
            Anchor::Bottom => (0, 1),
            Anchor::LeftEdge => (-1, 0),
        };
        let offset = passage.slide.map_or(0, |(_, distance)| {
            let whole = match distance {
                Distance::Px(v) => env.px(v),
                Distance::Share(v) => (i64::from(if dx != 0 { w } else { h }) * i64::from(v) / 1000) as i32,
            };
            // a spring that goes past its end would show what is behind it at the edge of the window
            let slide = if anchor == Anchor::LeftEdge { slide.min(ONE) } else { slide };
            part_of(whole, ONE - slide)
        });
        let grown = passage.grow.filter(|_| grow != ONE).map(|g| {
            let from = if matches!(anchor, Anchor::Beside(_)) { g.beside } else { g.from };
            let share = between(from.clamp(0, 1000) * (ONE / 8) / 125, ONE, grow).clamp(0, ONE);
            if let Anchor::Over { r: from, .. } = anchor {
                return (opened(r, (from[1] + from[3]) / 2, g.from, grow), g.container);
            }
            let (gw, gh) = (part_of(w, share), part_of(h, share));
            let to = match anchor {
                Anchor::Centre => {
                    let (x, y) = (r[0] + (w - gw) / 2, r[1] + (h - gh) / 2);
                    [x, y, x + gw, y + gh]
                }
                Anchor::LeftEdge => [r[0], r[1], r[0] + gw, r[3]],
                _ if dy > 0 => [r[0], r[3] - gh, r[2], r[3]],
                _ => [r[0], r[1], r[2], r[1] + gh],
            };
            (to, g.container)
        });
        let carried = grown.filter(|_| passage.grow.is_some_and(|g| g.carries) && !matches!(anchor, Anchor::Over { .. } | Anchor::Centre));
        let carried = carried.map_or((0, 0), |(to, _): (Rect, bool)| (0, if to[1] != r[1] { to[1] - r[1] } else { to[3] - r[3] }));
        Look { opacity: alpha(fade), offset: (dx * offset, dy * offset), grown, carried, scrim: alpha(scrim) }
    }
}

/// What of a list shows while it opens both ways from `middle`: a strip around it that starts with `from` thousandths of the height, or with
/// more when a part of it would be out of the list, and ends when the farther side is there. The two sides go at the same pace. Ported
/// from WinUI 3 (`SplitOpenThemeAnimation::CreateTimelines` in `src/dxaml/xcp/dxaml/lib/ThemeAnimations.cpp`, tag winui3/release/2.7.2),
/// Copyright (c) Microsoft Corporation, MIT License (the whole text is in `crates/uui-theme-winui/ORIGEM.md`).
fn opened(r: Rect, middle: i32, from: i32, grow: i32) -> Rect {
    let height = r[3] - r[1];
    let off = (middle - (r[1] + r[3]) / 2).abs().min(height / 2);
    let start = height * from.clamp(0, 1000) / 1000;
    // half of the strip that would be past the nearer end
    let past = (start / 2 - (height / 2 - off)).max(0);
    let now = between(start + 2 * past, height + 2 * off, grow);
    [r[0], (middle - now / 2).max(r[1]), r[2], (middle + (now + 1) / 2).min(r[3])]
}

impl Look {
    /// All that a layer of `r` may paint, with what is around it.
    pub fn covers(&self, r: Rect, spill: i32, all: Rect) -> Rect {
        let r = inset(r, -spill);
        let r = intersect([r[0] + self.offset.0, r[1] + self.offset.1, r[2] + self.offset.0, r[3] + self.offset.1], all);
        if is_empty(r) { [0; 4] } else { r }
    }
}

/// The surface of a layer that does not tell it, by where it goes.
pub(crate) fn surface_of(anchor: Anchor, modal: bool) -> Part {
    use crate::Common;
    match anchor {
        Anchor::Centre => Part::Common(Common::Dialog { foot: 0 }),
        Anchor::Bottom => Part::Common(Common::Snackbar),
        Anchor::LeftEdge => Part::Common(Common::SideBar),
        _ if modal => Part::Common(Common::Dialog { foot: 0 }),
        _ => Part::MenuPopup,
    }
}

const _: () = assert!(size_of::<Curve>() <= 24);
