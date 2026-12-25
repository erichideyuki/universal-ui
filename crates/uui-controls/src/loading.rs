// SPDX-License-Identifier: MPL-2.0

//! Loading indicator: the mark of a short wait.

use uui_core::{Access, Animation, Common, Extent, Measure, Paint, Size, Widget, shape};

use crate::Progress;
use crate::common::ring;

/// A shape that turns into others while something loads. For a wait of a few seconds, in the place of what will come; a
/// longer one is better told by a [`Progress`]. A theme without a drawing of its own for it (all but Material 3 Expressive)
/// shows its busy ring.
#[derive(Clone, Debug)]
pub struct LoadingIndicator {
    /// The ring in its place, which also has the name and the value.
    ring: Progress,
    contained: bool,
    size: Option<i32>,
}

impl LoadingIndicator {
    /// Busy, on what is behind it.
    pub fn new(name: &str) -> LoadingIndicator {
        LoadingIndicator { ring: Progress::ring(name).busy(), contained: false, size: None }
    }

    /// On a container of its own, to stand out from the contents it is over.
    pub fn contained(mut self) -> LoadingIndicator {
        self.contained = true;
        self
    }

    /// Side, in logical pixels; Material asks for 24 to 240.
    pub fn size(mut self, size: i32) -> LoadingIndicator {
        self.size = Some(size);
        self.ring = self.ring.length(size);
        self
    }

    /// How far it is, in thousandths, before the wait starts: a list being pulled to be read again.
    pub fn value(mut self, value: u16) -> LoadingIndicator {
        self.set_value(Some(value));
        self
    }

    /// The value; `None` when busy.
    pub fn done(&self) -> Option<u16> {
        self.ring.done()
    }

    /// Changes the value; `None` is busy.
    pub fn set_value(&mut self, value: Option<u16>) {
        self.ring.set_value(value);
    }
}

impl Widget for LoadingIndicator {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        if !cx.env.style.draws(Common::LoadingBusy { contained: false, clock: 0 }) {
            return self.ring.measure(cx, max);
        }
        let side = self.size.map_or_else(|| cx.size(Size::Loading), |s| cx.px(s));
        (side, side)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let contained = self.contained;
        if !cx.env.style.draws(Common::LoadingBusy { contained, clock: 0 }) {
            return self.ring.paint(cx);
        }
        // at rest it is the first shape, not one on its way to another
        let clock = if cx.env.moves(Animation::Progress) { cx.env.clock } else { 0 };
        let r = shape::square(cx.rect, i32::MAX);
        let value = self.ring.shown(cx, Common::Loading { contained, value: 0 }, r);
        let part = value.map_or(Common::LoadingBusy { contained, clock }, |value| Common::Loading { contained, value });
        ring(cx, part, r);
    }

    fn animates(&self) -> bool {
        self.ring.animates()
    }

    fn access(&self) -> Access {
        self.ring.access()
    }
}
