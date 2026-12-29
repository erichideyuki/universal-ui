// SPDX-License-Identifier: MPL-2.0

//! Chips that belong together, in as many lines as they need: one choice (WAI-ARIA "radio group"), or several filters.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::Icon;
use uui_controls::items::{Pointer, Track, among};
use uui_core::*;

use crate::chip::{Lead, Make, chip_height, chip_part};

/// Emits [`Action::Select`] with the chip that was chosen or, with [`ChipSet::multiple`], turned on or off.
///
/// Tab goes to the set, and the arrows from one chip to another.
#[derive(Clone, Debug)]
pub struct ChipSet {
    name: String,
    labels: Vec<String>,
    on: Vec<bool>,
    multiple: bool,
    required: bool,
    elevated: bool,
    cursor: usize,
    track: Track,
}

impl ChipSet {
    /// With nothing chosen. `name` is what the chips are for.
    pub fn new(name: &str, labels: &[&str]) -> ChipSet {
        ChipSet { name: name.into(), labels: labels.iter().map(|s| (*s).into()).collect(), on: alloc::vec![false; labels.len()], multiple: false, required: false, elevated: false, cursor: 0, track: Track::default() }
    }

    /// Any number of them.
    pub fn multiple(mut self) -> ChipSet {
        self.multiple = true;
        self
    }

    /// The one that is chosen cannot be turned off, only changed for another.
    pub fn required(mut self) -> ChipSet {
        self.required = true;
        self
    }

    /// Raised by a shadow in the place of the outlines.
    pub fn elevated(mut self) -> ChipSet {
        self.elevated = true;
        self
    }

    /// Starting choice; repeat it with [`ChipSet::multiple`].
    pub fn selected(mut self, i: usize) -> ChipSet {
        if i < self.on.len() {
            if !self.multiple {
                self.on.fill(false);
                self.cursor = i;
            }
            self.on[i] = true;
        }
        self
    }

    /// Whether a chip is chosen.
    pub fn is_selected(&self, i: usize) -> bool {
        self.on.get(i) == Some(&true)
    }

    /// The first one that is chosen.
    pub fn chosen(&self) -> Option<usize> {
        self.on.iter().position(|on| *on)
    }

    /// Chooses exactly these (one, without `multiple`).
    pub fn set_selected(&mut self, which: &[usize]) {
        self.on.fill(false);
        for &i in which.iter().filter(|i| **i < self.labels.len()).take(if self.multiple { usize::MAX } else { 1 }) {
            self.on[i] = true;
            self.cursor = i;
        }
    }

    fn part(&self) -> Common {
        chip_part(ChipForm { elevated: self.elevated, person: false, toggle: true })
    }

    fn make(on: bool) -> Make {
        Make { lead: if on { Lead::Icon(Icon::Check) } else { Lead::Nothing }, ..Make::default() }
    }

    /// The chips in lines of this width, from a corner. All have the room of the mark, so that none moves when one is chosen.
    fn flow(&self, env: &mut Env, x: i32, y: i32, width: i32) -> Vec<Rect> {
        let (h, gap) = (chip_height(env), env.size(Size::Gap));
        let (mut left, mut top) = (0, 0);
        self.labels
            .iter()
            .map(|label| {
                let w = ChipSet::make(true).width(env, label).max(ChipSet::make(false).width(env, label)).min(width);
                if left > 0 && left + w > width {
                    (left, top) = (0, top + h + gap);
                }
                let at = [x + left, y + top, x + left + w, y + top + h];
                left += w + gap;
                at
            })
            .collect()
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if i >= self.on.len() {
            return;
        }
        self.cursor = i;
        let on = self.on[i];
        if self.required && on && self.on.iter().filter(|o| **o).count() == 1 {
            return cx.redraw();
        }
        if !self.multiple {
            self.on.fill(false);
        }
        self.on[i] = !on;
        cx.emit(Action::Select(i));
        cx.redraw();
    }
}

impl Widget for ChipSet {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let all = self.flow(cx.env, 0, 0, max.0);
        (all.iter().map(|r| r[2]).max().unwrap_or(0), all.last().map_or(0, |r| r[3]))
    }

    fn focusable(&self) -> bool {
        !self.labels.is_empty()
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, part, base) = (cx.rect, self.part(), cx.state.at_rest());
        for (i, q) in self.flow(cx.env, r[0], r[1], r[2] - r[0]).into_iter().enumerate() {
            let st = base.when(self.on[i], State::CHECKED).when(cx.state.has(State::FOCUSED) && self.cursor == i, State::FOCUSED);
            let st = self.track.state(cx.state, st, i);
            let make = ChipSet::make(self.on[i]);
            // what is in it goes to the middle of the room it has
            let spare = (q[2] - q[0] - make.width(cx.env, &self.labels[i])).max(0) / 2;
            cx.common(part, q, st);
            make.paint_inside(cx, part, [q[0] + spare, q[1], q[2] - spare, q[3]], (st, State::NONE), &self.labels[i]);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let r = cx.rect;
        let rects = self.flow(cx.env, r[0], r[1], r[2] - r[0]);
        // a raised one has a shadow, which comes and goes with the pointer
        let reach = (cx.spill() - cx.px(2)).max(0); // besides what `redraw_in` adds
        if let Some(pointer) = self.track.follow(cx, event, among(&rects), |i| shape::inset(rects[i], -reach)) {
            if let Pointer::Activate(i) = pointer {
                self.choose(cx, i);
            }
            return true;
        }
        let n = self.labels.len();
        match event {
            Event::Key(key, m) if n > 0 && !(m.ctrl || m.alt || m.meta) => {
                self.cursor = match key {
                    Key::Left | Key::Up => (self.cursor + n - 1) % n,
                    Key::Right | Key::Down => (self.cursor + 1) % n,
                    Key::Home => 0,
                    Key::End => n - 1,
                    Key::Space | Key::Enter => {
                        self.choose(cx, self.cursor);
                        return true;
                    }
                    _ => return false,
                };
                cx.reveal(rects[self.cursor]);
            }
            Event::Item(i) => self.choose(cx, i),
            Event::Access(Some(i), AccessAction::Focus) if i < n => self.cursor = i,
            _ => return false,
        }
        cx.redraw();
        true
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Group, &self.name);
        a.active_item = (!self.labels.is_empty()).then_some(self.cursor);
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let n = self.labels.len() as u32;
        self.flow(env, r[0], r[1], r[2] - r[0])
            .into_iter()
            .enumerate()
            .map(|(index, rect)| {
                let mut access = Access::new(if self.multiple { Role::Button } else { Role::Radio }, &self.labels[index]);
                access.checked = Some(Checked::from(self.on[index]));
                access.position = Some((index as u32 + 1, n));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}
