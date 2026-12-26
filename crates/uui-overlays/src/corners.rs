// SPDX-License-Identifier: MPL-2.0

//! Where the rows of a popup go in it, and what of them its corners cut.

use alloc::vec::Vec;

use uui_core::shape::{Corners, contains, intersect, is_empty};
use uui_core::*;

/// The measures of a popup with rows, in display pixels.
#[derive(Clone, Copy)]
pub(crate) struct Look {
    /// Height of a row.
    pub item: i32,
    pub pad: i32,
    pub side: i32,
    corner: i32,
    /// In the second look of the theme.
    pub baseline: bool,
}

impl Look {
    /// The look of a menu; `baseline` is asked for by the app, and the theme may not have it.
    pub fn of(env: &Env, baseline: bool) -> Look {
        match env.style.baseline_menu().filter(|_| baseline) {
            Some(m) => Look { item: env.px(m.item).max(env.line(TextRole::Menu)), pad: env.px(m.pad), side: env.px(m.side), corner: env.px(m.corner), baseline },
            None => Look {
                item: env.row(Size::MenuItem, TextRole::Menu),
                pad: env.size(Size::MenuPad),
                side: env.size(Size::MenuPadX),
                corner: env.px(env.style.corner(Corner::Menu)),
                baseline: false,
            },
        }
    }

    /// Space between the edge of the popup and what its rows hold. It does not
    /// change when the highlight goes from edge to edge.
    pub fn content_pad(&self) -> i32 {
        self.pad.max(self.side)
    }

    /// The part of the theme that draws this one.
    pub fn part(&self, menu: MenuPart) -> Part {
        if self.baseline { Part::Common(Common::BaselineMenu(menu)) } else { menu.usual() }
    }
}

/// Where the rows of the popup `part` at `r` may paint: inside the border the
/// theme has at the sides ([`Theme::content`]), and out of its round corners
/// when a row gets that far. `scrolled` rows reach the top and the bottom.
pub(crate) fn row_clips(env: &Env, look: &Look, part: Part, r: Rect, scrolled: bool) -> Vec<Rect> {
    let (pad, side, line) = (look.pad, look.side, env.stroke(1));
    let area = border(env, look, part, r);
    let radius = look.corner.min((r[2] - r[0]).min(r[3] - r[1]) / 2);
    let from = if scrolled { pad.min(line) } else { pad };
    if corner_cut(radius, from, false) <= side {
        return alloc::vec![area];
    }
    corner_clips(r, Corners::all(radius), false).into_iter().map(|c| intersect(c, area)).filter(|c| !is_empty(*c)).collect()
}

/// Where to ask for the paint of rows of the popup `part` at `r`: with the pixels that [`EventCx::redraw_in`] adds it
/// stays inside the border, as they do ([`row_clips`]).
pub(crate) fn in_border(env: &Env, look: &Look, part: Part, r: Rect) -> Rect {
    // no row reaches the line at the sides, also where the theme does not count it
    let side = look.side.min(env.stroke(1));
    shape::inset(intersect(border(env, look, part, r), [r[0] + side, r[1], r[2] - side, r[3]]), env.px(2))
}

/// The popup without the border its theme has at the sides ([`Theme::content`]), and at the top and the bottom.
fn border(env: &Env, look: &Look, part: Part, r: Rect) -> Rect {
    let (inner, line) = (env.content(part, r, State::NONE), look.pad.min(env.stroke(1)));
    intersect(r, [inner[0], r[1] + line, inner[2], r[3] - line])
}

/// What goes along when rows inside `clips` scroll beside a bar of width `bar`, in a popup at `r`.
pub(crate) fn rows_area(clips: &[Rect], r: Rect, bar: i32) -> Rect {
    let whole = clips.iter().copied().reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]);
    intersect(whole.unwrap_or(r), [r[0], r[1], r[2] - bar, r[3]])
}

/// What is lit of the row `q` beside a scroll bar of width `bar`: a highlight
/// from edge to edge goes on under the bar, and one with a margin keeps it.
pub(crate) fn lit(look: &Look, q: Rect, bar: i32) -> Rect {
    [q[0], q[1], if look.side > 0 { q[2] - bar } else { q[2] }, q[3]]
}

/// Whether a row must be painted for the clip of now: its letters or its focus
/// mark may leave it a little.
pub(crate) fn seen(cx: &Paint<'_>, q: Rect) -> bool {
    !is_empty(intersect(shape::inset(cx.target.clip(), -cx.px(2)), q))
}

/// The row under a point of a popup at `r`.
pub(crate) fn row_at(r: Rect, rows: &[Rect], x: i32, y: i32) -> Option<usize> {
    if contains(r, x, y) { rows.iter().position(|q| contains(*q, x, y)) } else { None }
}
