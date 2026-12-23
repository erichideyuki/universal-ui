// SPDX-License-Identifier: MPL-2.0 AND Apache-2.0
//
// The fields a style has are those of GPUI (crates/gpui/src/style.rs), Copyright
// 2022 - 2025 Zed Industries, Inc., Apache-2.0: the text of the licence is in
// ORIGEM.md. This file was changed from it: the fields are kept in another way,
// and the algorithm is not from there.

//! How a box is arranged: its values, and the flexible box algorithm.
//!
//! The algorithm is written from the CSS Flexible Box Layout specification of
//! the W3C (§9), in whole display pixels. What is left out of it: `order`,
//! baselines, columns that wrap, and margins that collapse.

use alloc::vec::Vec;
use core::cell::Cell;

use uui_core::{Env, Extent, Measure, NodeId, Rect, UNBOUNDED, mid};

use crate::len::Len;
use crate::text::Text;
use crate::view::Styled;

/// Places of the lengths in [`Layout`]. An edge is one of four: left, top,
/// right, bottom.
pub(crate) mod at {
    pub const W: usize = 0;
    pub const H: usize = 1;
    pub const MIN_W: usize = 2;
    pub const MIN_H: usize = 3;
    pub const MAX_W: usize = 4;
    pub const MAX_H: usize = 5;
    pub const BASIS: usize = 6;
    pub const GAP_X: usize = 7;
    pub const GAP_Y: usize = 8;
    pub const M: usize = 9;
    pub const P: usize = 13;
    pub const INSET: usize = 17;
    pub const LENS: usize = 21;

    // and of the small values
    pub const BORDER: usize = 0;
    pub const GROW: usize = 4;
    pub const SHRINK: usize = 5;
    pub const DISPLAY: usize = 6;
    pub const DIRECTION: usize = 7;
    pub const WRAP: usize = 8;
    pub const JUSTIFY: usize = 9;
    pub const ITEMS: usize = 10;
    pub const SELF: usize = 11;
    pub const CONTENT: usize = 12;
    pub const ABSOLUTE: usize = 13;
    pub const OVERFLOW: usize = 14;
    pub const INVISIBLE: usize = 15;
    pub const BYTES: usize = 16;
}

pub(crate) const BLOCK: u8 = 0;
pub(crate) const FLEX: u8 = 1;
pub(crate) const NO_DISPLAY: u8 = 2;

pub(crate) const COLUMN: u8 = 1;
pub(crate) const REVERSE: u8 = 2;

pub(crate) const START: u8 = 0;
pub(crate) const END: u8 = 1;
pub(crate) const CENTRE: u8 = 2;
pub(crate) const BETWEEN: u8 = 3;
pub(crate) const AROUND: u8 = 4;
pub(crate) const EVENLY: u8 = 5;
pub(crate) const STRETCH: u8 = 6;
/// As the parent aligns its items.
pub(crate) const PARENT: u8 = 7;

pub(crate) const HIDDEN: u8 = 1;
pub(crate) const SCROLL: u8 = 2;

/// Everything the arrangement of a box depends on.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Layout {
    pub lens: [Len; at::LENS],
    pub bytes: [u8; at::BYTES],
}

impl Default for Layout {
    fn default() -> Layout {
        let mut lens = [Len::AUTO; at::LENS];
        lens[at::GAP_X..at::INSET].fill(Len::ZERO);
        let mut bytes = [0; at::BYTES];
        bytes[at::SHRINK] = 1;
        bytes[at::ITEMS] = STRETCH;
        bytes[at::SELF] = PARENT;
        bytes[at::CONTENT] = STRETCH;
        Layout { lens, bytes }
    }
}

impl Layout {
    pub fn is(&self, at: usize, value: u8) -> bool {
        self.bytes[at] == value
    }

    /// The same, as a column.
    pub fn column(mut self) -> Layout {
        (self.bytes[at::DISPLAY], self.bytes[at::DIRECTION]) = (FLEX, COLUMN);
        self
    }

    /// Children go from top to bottom.
    fn vertical(&self) -> bool {
        self.is(at::DISPLAY, BLOCK) || self.bytes[at::DIRECTION] & COLUMN != 0
    }

    /// Space from the outer edge to the contents: border and padding.
    pub fn inner(&self, env: &Env, of: Option<i32>) -> Rect {
        core::array::from_fn(|i| env.stroke(self.bytes[at::BORDER + i].into()) + self.lens[at::P + i].get(env, of).unwrap_or(0))
    }

    pub fn borders(&self, env: &Env) -> Rect {
        core::array::from_fn(|i| env.stroke(self.bytes[at::BORDER + i].into()))
    }

    /// It has something that only its container can do.
    pub fn is_item(&self) -> bool {
        let own = Layout::default();
        self.lens[..=at::BASIS] != own.lens[..=at::BASIS] || self.lens[at::M..at::P] != own.lens[at::M..at::P] || !self.is(at::SELF, PARENT) || !self.is(at::ABSOLUTE, 0)
    }
}

/// Some values of a [`Layout`], to be put over another.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Patch {
    pub layout: Layout,
    /// Which ones: a bit for each length and then for each small value.
    pub set: u64,
}

impl Patch {
    pub fn apply(&self, to: &mut Layout) {
        let mut left = self.set;
        while left != 0 {
            let i = left.trailing_zeros() as usize;
            left &= left - 1;
            if i < at::LENS {
                to.lens[i] = self.layout.lens[i];
            } else {
                to.bytes[i - at::LENS] = self.layout.bytes[i - at::LENS];
            }
        }
    }
}

/// A child being arranged. The main axis is that of the direction.
#[derive(Clone, Copy)]
struct Item {
    id: NodeId,
    /// A box or a text of this crate; a component otherwise.
    ours: bool,
    /// The style of a box, or the default one.
    style: Layout,
    grow: i64,
    shrink: i64,
    /// Before growing or shrinking.
    base: i32,
    min: i32,
    max: i32,
    /// The least that its contents need counts, and is not in `min` yet.
    content_min: bool,
    main: i32,
    cross: i32,
    /// Fixed cross size.
    fixed: Option<i32>,
    /// Left, top, right, bottom; an automatic one is 0 here.
    margin: Rect,
    frozen: bool,
    /// Where it goes, from the corner of the contents.
    rect: Rect,
    /// Its height comes from outside of it: a share of a height that its own
    /// contents give would go round in circles.
    known: bool,
    /// How many children in the flow come before it.
    before: usize,
}

/// A solved arrangement: where each child goes, and what the contents measure.
pub(crate) struct Solved {
    items: Vec<Item>,
    pub size: Extent,
}

impl Solved {
    /// The children to place, where from the corner of the contents, and
    /// whether their height is known. An unseen one keeps its space, but a node
    /// that is not placed is hidden.
    pub fn placed(self) -> impl Iterator<Item = (NodeId, Rect, bool)> {
        self.items.into_iter().filter(|i| i.style.is(at::INVISIBLE, 0)).map(|i| (i.id, i.rect, i.known))
    }

    /// Lower end of what a box holds, from the top of its contents, to scroll
    /// it.
    pub fn extent(&self) -> i32 {
        self.items.iter().filter(|i| i.style.is(at::INVISIBLE, 0)).map(|i| i.rect[3]).max().unwrap_or(0)
    }
}

const NO_LIMIT: i32 = UNBOUNDED;

/// (main, cross) of (horizontal, vertical), and back.
fn turn(vertical: bool, (a, b): Extent) -> Extent {
    if vertical { (b, a) } else { (a, b) }
}

/// What a child wants with no limit on its width.
fn natural(cx: &mut Measure<'_>, item: &Item, room: i32) -> i32 {
    // zero in height: only the width is of interest, and a box stops there
    let max = if item.ours { (UNBOUNDED, 0) } else { (room, UNBOUNDED) };
    cx.child(item.id, max).0
}

/// The least width a node needs to show its contents without breaking a word.
fn least(cx: &mut Measure<'_>, id: NodeId) -> i32 {
    if let Some(text) = cx.widget::<Text>(id) {
        return text.least(cx.env);
    }
    let Some(view) = cx.widget::<Styled>(id) else {
        return if cx.grow(id) > 0 { 0 } else { cx.child(id, (UNBOUNDED, UNBOUNDED)).0 };
    };
    let me = view.layout(cx.env);
    let edges = me.inner(cx.env, None);
    if !me.is(at::OVERFLOW, 0) {
        return edges[0] + edges[2];
    }
    let gap = me.lens[at::GAP_X].get(cx.env, None).unwrap_or(0);
    let one_row = !me.vertical() && me.is(at::WRAP, 0);
    let (mut sum, mut most) = (0, 0);
    for k in cx.at(id).children() {
        let style = cx.widget::<Styled>(k).map(|v| v.layout(cx.env)).unwrap_or_default();
        if style.is(at::DISPLAY, NO_DISPLAY) || !style.is(at::ABSOLUTE, 0) {
            continue;
        }
        let len = |cx: &Measure<'_>, i: usize| style.lens[i].get(cx.env, None);
        let own = match len(cx, at::W) {
            Some(w) => w,
            None => least(cx, k),
        };
        let own = own.min(len(cx, at::MAX_W).unwrap_or(NO_LIMIT)).max(len(cx, at::MIN_W).unwrap_or(0));
        let own = own + len(cx, at::M).unwrap_or(0) + len(cx, at::M + 2).unwrap_or(0);
        sum += own + if sum > 0 { gap } else { 0 };
        most = most.max(own);
    }
    edges[0] + edges[2] + if one_row { sum } else { most }
}

/// Space at the start and between things that leave `free` pixels.
fn spread(how: u8, free: i32, n: i32) -> (i32, i32) {
    match how {
        END => (free, 0),
        CENTRE => (mid(0, free, 0), 0),
        // with no room they go from the start, as if they fitted
        _ if free <= 0 || n == 0 => (0, 0),
        BETWEEN if n > 1 => (0, free / (n - 1)),
        AROUND => (free / n / 2, free / n),
        EVENLY => (free / (n + 1), free / (n + 1)),
        _ => (0, 0),
    }
}

/// The children of the box being measured, those out of the flow apart.
fn collect(cx: &mut Measure<'_>, flex: bool, vertical: bool, room: Option<i32>) -> (Vec<Item>, Vec<Item>) {
    let (mut flow, mut out) = (Vec::new(), Vec::new());
    for id in cx.kids() {
        let view = cx.widget::<Styled>(id);
        let style = view.map(|v| v.layout(cx.env)).unwrap_or_default();
        if style.is(at::DISPLAY, NO_DISPLAY) {
            continue;
        }
        let ours = view.is_some() || cx.widget::<Text>(id).is_some();
        // a component grows as it does in a `Flex`
        let theirs = if view.is_none() { i64::from(cx.grow(id)) } else { 0 };
        let grow = if flex { i64::from(style.bytes[at::GROW]).max(theirs) } else { theirs };
        let shrink = if (flex && ours) || theirs > 0 { i64::from(style.bytes[at::SHRINK]) } else { 0 };
        let len = |i: usize| style.lens[i].get(cx.env, room);
        let item = Item {
            id,
            ours,
            style,
            grow,
            shrink,
            base: 0,
            min: 0,
            max: NO_LIMIT,
            content_min: style.lens[if vertical { at::MIN_H } else { at::MIN_W }].is_auto() && style.is(at::OVERFLOW, 0) && theirs == 0,
            main: 0,
            cross: 0,
            fixed: None,
            margin: core::array::from_fn(|i| len(at::M + i).unwrap_or(0)),
            frozen: false,
            rect: [0; 4],
            known: true,
            before: flow.len(),
        };
        if style.is(at::ABSOLUTE, 0) { flow.push(item) } else { out.push(item) }
    }
    (flow, out)
}

/// The width of the contents, with all the room they want.
fn natural_width(cx: &mut Measure<'_>, me: &Layout, items: &[Item], room: i32) -> i32 {
    let gap = me.lens[at::GAP_X].get(cx.env, None).unwrap_or(0);
    let (mut sum, mut most) = (-gap, 0);
    for item in items {
        // a share of what is not known yet is as wide as its contents
        let len = |cx: &Measure<'_>, i: usize| item.style.lens[i].get(cx.env, None);
        let w = match len(cx, at::W) {
            Some(w) => w,
            None => natural(cx, item, room),
        };
        let w = w.min(len(cx, at::MAX_W).unwrap_or(NO_LIMIT)).max(len(cx, at::MIN_W).unwrap_or(0)) + item.margin[0] + item.margin[2];
        sum += w + gap;
        most = most.max(w);
    }
    if me.vertical() { most } else { sum.max(0) }
}

/// The width a box wants for its contents, when there is `room` for them.
pub(crate) fn width(cx: &mut Measure<'_>, me: &Layout, room: i32) -> i32 {
    let (items, _) = collect(cx, !me.is(at::DISPLAY, BLOCK), me.vertical(), None);
    natural_width(cx, me, &items, room)
}

/// Arranges the children of the box being measured in `room`. Without a width
/// they get the one they want; without a height they are as high as they are.
/// `known` is false when that height came from the contents.
pub(crate) fn solve(cx: &mut Measure<'_>, me: &Layout, room: (Option<i32>, Option<i32>), known: bool) -> Solved {
    let flex = !me.is(at::DISPLAY, BLOCK);
    let mut me = *me;
    if !flex {
        // of these only a flexible box knows
        (me.bytes[at::JUSTIFY], me.bytes[at::ITEMS]) = (START, STRETCH);
        me.lens[at::GAP_X..=at::GAP_Y].fill(Len::ZERO);
    }
    let me = &me;
    let vertical = me.vertical();
    let (mut items, out) = collect(cx, flex, vertical, room.0);
    if !known {
        for item in &mut items {
            let heights = [at::H, at::MIN_H, at::MAX_H].into_iter().chain(vertical.then_some(at::BASIS));
            heights.for_each(|i| item.style.lens[i] = item.style.lens[i].without_share());
        }
    }
    let width = match room.0 {
        Some(w) => w,
        None => natural_width(cx, me, &items, UNBOUNDED),
    };
    let (main, cross) = if vertical { (room.1, Some(width)) } else { (Some(width), room.1) };
    let gap = |cx: &Measure<'_>, along: bool| {
        let i = if along == vertical { at::GAP_Y } else { at::GAP_X };
        me.lens[i].get(cx.env, if i == at::GAP_X { Some(width) } else { room.1 }).unwrap_or(0)
    };
    let (gap_main, gap_cross) = (gap(cx, true), gap(cx, false));

    if items.is_empty() && (out.is_empty() || room.1.is_none()) {
        return Solved { items: Vec::new(), size: (width, room.1.unwrap_or(0)) };
    }

    // before growing and shrinking
    for item in &mut items {
        first_size(cx, me, item, vertical, width, room.1);
    }

    // lines
    let wrap = flex && !vertical && !me.is(at::WRAP, 0);
    // start, end and height of each; most boxes have one, with no list for it
    let (mut one, mut several) = ([(0, items.len(), 0)], Vec::new());
    let (mut from, mut used) = (0, 0);
    for (i, item) in items.iter().enumerate() {
        let outer = item.main + along(item, vertical);
        if wrap && i > from && used + gap_main + outer > width {
            several.push((from, i, 0));
            (from, used) = (i, 0);
        }
        used += outer + if i > from { gap_main } else { 0 };
    }
    let lines: &mut [(usize, usize, i32)] = if from > 0 {
        several.push((from, items.len(), 0));
        &mut several
    } else {
        &mut one
    };

    for (from, to, height) in lines.iter_mut() {
        let line = &mut items[*from..*to];
        if let Some(main) = main {
            let room = main - gap_main * (line.len() as i32 - 1);
            resolve(line, room, vertical);
            // what one that shrank needs is only looked at now; it is taken from
            // the others, which may then need more too
            while line.iter_mut().filter(|i| i.main < i.base).fold(false, |again, item| {
                hold(cx, item, vertical, Some(main));
                again | (item.main < item.min)
            }) {
                resolve(line, room, vertical);
            }
        }
        if !vertical {
            for item in line.iter_mut() {
                item.cross = match item.fixed {
                    Some(h) => h,
                    None => {
                        let h = height_at(cx, item, item.main, room.1);
                        limit(cx.env, &item.style, true, room.1, h)
                    }
                };
            }
        }
        *height = line.iter().map(|i| i.cross + across(i, vertical)).max().unwrap_or(0);
    }

    // where the lines go
    let n = lines.len() as i32;
    let total = lines.iter().map(|l| l.2).sum::<i32>() + gap_cross * (n - 1).max(0);
    let mut start = 0;
    let mut between = gap_cross;
    if let Some(cross) = cross {
        if !wrap {
            lines.iter_mut().for_each(|l| l.2 = cross);
        } else if me.is(at::CONTENT, STRETCH) {
            let mut free = (cross - total).max(0);
            for (i, line) in lines.iter_mut().enumerate() {
                let share = free / (n - i as i32);
                line.2 += share;
                free -= share;
            }
        } else {
            let (first, more) = spread(me.bytes[at::CONTENT], cross - total, n);
            (start, between) = (first, gap_cross + more);
        }
    }

    let mut most = 0;
    for (from, to, height) in lines.iter() {
        let line = &mut items[*from..*to];
        let used = line.iter().map(|i| i.main + along(i, vertical)).sum::<i32>() + gap_main * (line.len() as i32 - 1);
        most = most.max(used);
        place_line(cx, me, line, vertical, main.unwrap_or(used) - used, gap_main, (start, *height), main.unwrap_or(used), room.1);
        start += height + between;
    }

    let size = if vertical { (width, room.1.unwrap_or(most)) } else { (width, room.1.unwrap_or(total)) };
    for item in &mut items {
        let own = !item.style.lens[at::H].is_auto();
        item.known = own || (known && if vertical { item.grow > 0 } else { !wrap && align(me, item) == STRETCH });
    }
    let flow = items.len();
    for mut item in out {
        let above = items[..item.before.min(flow)].last().map_or(0, |i| i.rect[3] + i.margin[3]);
        item.rect = float(cx, me, &item, size, above);
        let auto = |i: usize| item.style.lens[i].is_auto();
        item.known = !auto(at::H) || !(auto(at::INSET + 1) || auto(at::INSET + 3));
        items.push(item);
    }
    Solved { items, size }
}

/// Margins along the main axis, and across it.
fn along(i: &Item, vertical: bool) -> i32 {
    if vertical { i.margin[1] + i.margin[3] } else { i.margin[0] + i.margin[2] }
}

fn across(i: &Item, vertical: bool) -> i32 {
    along(i, !vertical)
}

/// A size inside the limits its style gives.
fn limit(env: &Env, style: &Layout, height: bool, of: Option<i32>, v: i32) -> i32 {
    let i = usize::from(height);
    let get = |at: usize| style.lens[at + i].get(env, of);
    v.min(get(at::MAX_W).unwrap_or(NO_LIMIT)).max(get(at::MIN_W).unwrap_or(0))
}

fn height_at(cx: &mut Measure<'_>, item: &Item, width: i32, room: Option<i32>) -> i32 {
    // a component may be as high as there is, and a list is
    let most = if item.ours { UNBOUNDED } else { room.unwrap_or(UNBOUNDED) };
    cx.child(item.id, (width, most)).1
}

/// Counts what the contents of an item need in its least size (§4.5).
fn hold(cx: &mut Measure<'_>, item: &mut Item, vertical: bool, of: Option<i32>) {
    if core::mem::take(&mut item.content_min) {
        let most = item.style.lens[if vertical { at::H } else { at::W }].get(cx.env, of).unwrap_or(NO_LIMIT);
        let least = if vertical { height_at(cx, item, item.cross, None) } else { least(cx, item.id) };
        item.min = item.min.max(least.min(most).min(item.max));
    }
}

/// Sizes of an item before the free space is shared. In a column the width is
/// final here.
fn first_size(cx: &mut Measure<'_>, me: &Layout, item: &mut Item, vertical: bool, width: i32, height: Option<i32>) {
    let style = item.style;
    let len = |cx: &Measure<'_>, i: usize, of: Option<i32>| style.lens[i].get(cx.env, of);
    let own_w = len(cx, at::W, Some(width));
    let own_h = len(cx, at::H, height).map(|h| limit(cx.env, &style, true, height, h));
    let room = (width - item.margin[0] - item.margin[2]).max(0);
    let of = if vertical { height } else { Some(width) };
    let (min, max) = if vertical { (at::MIN_H, at::MAX_H) } else { (at::MIN_W, at::MAX_W) };
    item.min = len(cx, min, of).unwrap_or(0);
    item.max = len(cx, max, of).unwrap_or(NO_LIMIT).max(item.min);
    let basis = if item.grow > 0 && !item.ours { of.map(|_| 0) } else { len(cx, at::BASIS, of) };
    if vertical {
        let auto_margin = style.lens[at::M].is_auto() || style.lens[at::M + 2].is_auto();
        let w = match own_w {
            Some(w) => w,
            None if align(me, item) == STRETCH && !auto_margin => room,
            None => natural(cx, item, room).min(room),
        };
        item.cross = limit(cx.env, &style, false, Some(width), w);
        item.fixed = Some(item.cross);
        item.base = match basis.or(own_h) {
            Some(h) => h,
            None => height_at(cx, item, item.cross, height),
        };
    } else {
        item.fixed = own_h;
        item.base = match basis.or(own_w) {
            Some(w) => w,
            None => natural(cx, item, room),
        };
    }
    if basis.is_some() {
        // it does not start from its contents, and may be under them already
        hold(cx, item, vertical, of);
    }
    item.main = item.base.min(item.max).max(item.min);
}

/// Gives the items of a line their main size (§9.7).
fn resolve(line: &mut [Item], room: i32, vertical: bool) {
    let hypothetical = |i: &Item| i.base.min(i.max).max(i.min);
    let grows = line.iter().map(|i| hypothetical(i) + along(i, vertical)).sum::<i32>() < room;
    for i in line.iter_mut() {
        let h = hypothetical(i);
        i.main = h;
        i.frozen = if grows { i.grow == 0 || i.base > h } else { i.shrink == 0 || i.base < h };
    }
    loop {
        let weight = |i: &Item| if grows { i.grow } else { i.shrink * i64::from(i.base) };
        let used: i32 = line.iter().map(|i| along(i, vertical) + if i.frozen { i.main } else { i.base }).sum();
        let mut free = i64::from(room - used);
        let mut weights: i64 = line.iter().filter(|i| !i.frozen).map(weight).sum();
        if weights == 0 || (free > 0) != grows {
            line.iter_mut().filter(|i| !i.frozen).for_each(|i| i.main = hypothetical(i));
            return;
        }
        // the rest of each division goes to the ones after it
        let mut over = 0;
        for i in line.iter_mut().filter(|i| !i.frozen) {
            let w = weight(i);
            let share = if weights == 0 { 0 } else { free * w / weights };
            free -= share;
            weights -= w;
            let want = i.base + share as i32;
            i.main = want.min(i.max).max(i.min);
            over += i.main - want;
        }
        if over == 0 {
            return;
        }
        // those a limit stopped keep it, and the others share again
        for i in line.iter_mut().filter(|i| !i.frozen) {
            i.frozen = if over > 0 { i.main == i.min } else { i.main == i.max };
        }
        if line.iter().all(|i| i.frozen) {
            return;
        }
    }
}

fn align(me: &Layout, item: &Item) -> u8 {
    if item.style.is(at::SELF, PARENT) { me.bytes[at::ITEMS] } else { item.style.bytes[at::SELF] }
}

/// Puts the items of a line in their places. `cross` is where the line starts
/// and how long it is across; `length` is how long it is along.
#[allow(clippy::too_many_arguments)]
fn place_line(cx: &mut Measure<'_>, me: &Layout, line: &mut [Item], vertical: bool, free: i32, gap: i32, cross: (i32, i32), length: i32, height: Option<i32>) {
    let reversed = me.bytes[at::DIRECTION] & REVERSE != 0 && !me.is(at::DISPLAY, BLOCK);
    // the edges it comes to first and last on the way
    let (first, last) = if vertical { (1, 3) } else { (0, 2) };
    let (before, after) = if reversed { (last, first) } else { (first, last) };
    let auto = |i: &Item, edge: usize| i.style.lens[at::M + edge].is_auto();
    // automatic margins take what is free before the alignment does
    let mut autos = line.iter().map(|i| i32::from(auto(i, before)) + i32::from(auto(i, after))).sum::<i32>();
    let mut left = free.max(0);
    let (mut pos, more) = if autos > 0 { (0, 0) } else { spread(me.bytes[at::JUSTIFY], free, line.len() as i32) };
    for i in line.iter_mut() {
        for edge in [before, after] {
            if auto(i, edge) {
                i.margin[edge] = left / autos;
                left -= i.margin[edge];
                autos -= 1;
            }
        }
        let (c0, c1) = if vertical { (0, 2) } else { (1, 3) };
        let room = cross.1 - i.margin[c0] - i.margin[c1];
        let how = align(me, i);
        if how == STRETCH && i.fixed.is_none() && !auto(i, c0) && !auto(i, c1) {
            i.cross = limit(cx.env, &i.style, true, height, room.max(0));
        }
        let free = room - i.cross;
        let off = match (auto(i, c0), auto(i, c1)) {
            (true, true) => mid(0, free, 0).max(0),
            (true, false) => free.max(0),
            (false, true) => 0,
            _ if how == CENTRE => mid(0, free, 0),
            _ if how == END => free,
            _ => 0,
        };
        let main = pos + i.margin[before];
        let main = if reversed { length - main - i.main } else { main };
        let (x, y) = turn(vertical, (main, cross.0 + i.margin[c0] + off));
        let (w, h) = turn(vertical, (i.main, i.cross));
        i.rect = [x, y, x + w, y + h];
        pos += i.margin[before] + i.main + i.margin[after] + gap + more;
    }
}

/// Where an absolute child goes: in the box up to its border. `above` is where
/// the children before it end.
fn float(cx: &mut Measure<'_>, me: &Layout, item: &Item, size: Extent, above: i32) -> Rect {
    let env = &*cx.env;
    let pad: Rect = core::array::from_fn(|i| me.lens[at::P + i].get(env, Some(size.0)).unwrap_or(0));
    let area = [-pad[0], -pad[1], size.0 + pad[2], size.1 + pad[3]];
    let room = (area[2] - area[0], area[3] - area[1]);
    let inset: [Option<i32>; 4] = core::array::from_fn(|i| item.style.lens[at::INSET + i].get(env, Some(if i % 2 == 0 { room.0 } else { room.1 })));
    let m = item.margin;
    let both = |a: usize, room: i32| Some((room - inset[a]? - inset[a + 2]? - m[a] - m[a + 2]).max(0));
    let w = item.style.lens[at::W].get(env, Some(room.0)).or(both(0, room.0));
    let h = item.style.lens[at::H].get(env, Some(room.1)).or(both(1, room.1));
    let w = w.unwrap_or_else(|| {
        let most = (room.0 - inset[0].or(inset[2]).unwrap_or(0) - m[0] - m[2]).max(0);
        natural(cx, item, most).min(most)
    });
    let w = limit(cx.env, &item.style, false, Some(room.0), w);
    let h = h.unwrap_or_else(|| height_at(cx, item, w, None));
    let h = limit(cx.env, &item.style, true, Some(room.1), h);
    let place = |a: usize, length: i32| {
        let (from, to, margin) = (area[a], area[a + 2], m[a] + m[a + 2]);
        match (inset[a], inset[a + 2]) {
            (Some(start), Some(end)) => {
                // automatic margins share what is free between the two
                let free = to - from - start - end - margin - length;
                let auto = |i: usize| item.style.lens[i].is_auto();
                let more = match (auto(at::M + a), auto(at::M + a + 2)) {
                    // it took all of it
                    _ if auto(at::W + a) && both(a, to - from) == Some(length) => 0,
                    // too wide, it starts at the left; too high, it goes out of both sides
                    (true, true) if a == 0 && free < 0 => 0,
                    (true, true) => mid(0, free, 0),
                    (true, false) => free,
                    _ => 0,
                };
                from + start + m[a] + more
            }
            (Some(start), None) => from + start + m[a],
            (None, Some(end)) => to - end - m[a + 2] - length,
            _ if me.is(at::DISPLAY, BLOCK) => m[a] + if a == 0 { 0 } else { above },
            // where it would be as the only child
            _ => {
                let free = if a == 0 { size.0 } else { size.1 } - margin - length;
                let main = me.vertical() == (a == 1);
                let how = if main { me.bytes[at::JUSTIFY] } else { align(me, item) };
                let off = spread(how, free, 1).0;
                let reversed = main && me.bytes[at::DIRECTION] & REVERSE != 0;
                m[a] + if reversed { free - off } else { off }
            }
        }
    };
    let (x, y) = (place(0, w), place(1, h));
    [x, y, x + w, y + h]
}

/// The length of the contents of a box that scrolls, noted when it is arranged.
pub(crate) type Noted = Cell<i32>;
