// SPDX-License-Identifier: MPL-2.0

//! What the arrange pass worked out, kept for painting and input, and the
//! painting of single items.

use alloc::rc::Rc;
use core::cell::RefCell;

use uui_core::shape::{inset, intersect, is_empty};
use uui_core::{Env, EventCx, Paint, Rect, Size, TextRole};

/// Where the items of a component are in a rectangle. Finding it measures
/// text, which is slow on old machines, and the pointer asks for it at every
/// move.
#[derive(Clone, Debug)]
pub(crate) struct Kept<T>(RefCell<Option<(Rect, Rc<T>)>>);

impl<T> Default for Kept<T> {
    fn default() -> Kept<T> {
        Kept(RefCell::new(None))
    }
}

impl<T> Kept<T> {
    /// What was kept for `r`, or made and kept from here on.
    pub fn get(&self, r: Rect, make: impl FnOnce() -> T) -> Rc<T> {
        if let Some((at, value)) = &*self.0.borrow()
            && *at == r
        {
            return value.clone();
        }
        let value = Rc::new(make());
        *self.0.borrow_mut() = Some((r, value.clone()));
        value
    }

    /// What was kept last, wherever it was.
    pub fn last(&self) -> Option<Rc<T>> {
        self.0.borrow().as_ref().map(|k| k.1.clone())
    }

    /// The same, with the rectangle it was for.
    pub fn last_in(&self) -> Option<(Rect, Rc<T>)> {
        self.0.borrow().clone()
    }

    /// Forgets it: the arrange pass begins, or the items changed.
    pub fn clear(&self) {
        self.0.replace(None);
    }
}

/// Where item `i` is; empty when it is gone, as one under the pointer may be
/// after the items change.
pub(crate) fn place(rects: &[Rect], i: usize) -> Rect {
    rects.get(i).copied().unwrap_or_default()
}

/// Asks for the paint of an item and of the focus mark around it, as much of
/// it as shows.
pub(crate) fn repaint(cx: &mut EventCx<'_>, item: Rect) {
    let shown = intersect(item, cx.rect);
    if !is_empty(shown) {
        cx.redraw_in(inset(shown, -cx.env.spill()));
    }
}

/// The same for the item that was lit, before the items, seen in `area`, scroll away from under the pointer.
pub(crate) fn leave(cx: &mut EventCx<'_>, item: Rect, area: Rect) {
    let around = intersect(inset(item, -cx.env.spill()), area);
    if !is_empty(item) && !is_empty(around) {
        cx.redraw_in(around);
    }
}

/// Height of a row whose theme draws lines at its top and bottom: larger letters
/// stay clear of them.
pub(crate) fn lined(env: &Env, size: Size, role: TextRole) -> i32 {
    env.size(size).max(env.line(role) + 2 * env.px(2))
}

/// Whether an item, or the mark around it, is in what is being painted.
pub(crate) fn painted(cx: &Paint<'_>, item: Rect) -> bool {
    !is_empty(item) && !is_empty(intersect(cx.target.clip(), inset(item, -cx.env.spill())))
}

/// The same for an item in a component that may be narrower than its icon: what is painted of it is cut to where
/// [`painted`] looks for it, inside `clip`, so that a part of the window shows what a paint of all of it does.
pub(crate) fn cut(cx: &mut Paint<'_>, item: Rect, clip: Rect) -> bool {
    cx.target.set_clip(intersect(clip, inset(item, -cx.env.spill())));
    painted(cx, item)
}
