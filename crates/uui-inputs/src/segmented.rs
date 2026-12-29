// SPDX-License-Identifier: MPL-2.0

//! Segmented button: one choice among a few (WAI-ARIA "radio group"), or
//! several toggles.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, among};
use uui_controls::{Icon, draw_icon};
use uui_core::*;

/// A row of joined segments.
///
/// Emits [`Action::Select`] with the segment chosen or, with
/// [`SegmentedButton::multiple`], toggled.
#[derive(Clone, Debug)]
pub struct SegmentedButton {
    name: String,
    labels: Vec<String>,
    icons: Vec<Icon>,
    on: Vec<bool>,
    multiple: bool,
    /// The segment the keyboard is on.
    cursor: usize,
    track: Track,
    /// What it was given of the look of the buttons; without it they are the segments of the theme.
    look: Option<(ButtonKind, ButtonForm)>,
}

impl SegmentedButton {
    /// With nothing chosen.
    pub fn new(name: &str, labels: &[&str]) -> SegmentedButton {
        SegmentedButton {
            name: name.into(),
            labels: labels.iter().map(|s| (*s).into()).collect(),
            icons: Vec::new(),
            on: alloc::vec![false; labels.len()],
            multiple: false,
            cursor: 0,
            track: Track::default(),
            look: None,
        }
    }

    /// The size of the buttons, in place of the one the theme takes as its own.
    pub fn size(mut self, size: ButtonSize) -> SegmentedButton {
        self.looks().1.size = Some(size);
        self
    }

    /// The emphasis of the buttons, where the theme has more than one for choices that touch.
    pub fn kind(mut self, kind: ButtonKind) -> SegmentedButton {
        self.looks().0 = kind;
        self
    }

    /// Square with rounded corners, where the theme has round buttons.
    pub fn square(mut self) -> SegmentedButton {
        self.looks().1.square = true;
        self
    }

    fn looks(&mut self) -> &mut (ButtonKind, ButtonForm) {
        self.look.get_or_insert((ButtonKind::Filled, ButtonForm::default()))
    }

    fn part(&self, i: usize) -> Common {
        let place = Place::of(i, self.labels.len());
        self.look.map_or(Common::Segment(place), |(kind, form)| Common::JoinedButton { kind, form, place, joint: Joint::Group })
    }

    /// Height, space on each side, icon, space after it, and role of the labels.
    fn measures(&self, env: &Env) -> ([i32; 4], TextRole) {
        match self.look {
            Some((_, form)) => {
                let m = env.button(form.size);
                ([m.height.max(env.line(m.text)), m.pad, m.icon, m.gap], m.text)
            }
            None => ([env.row(Size::Segment, TextRole::Segment), env.size(Size::ButtonPad), env.size(Size::ButtonIcon), env.size(Size::Gap)], TextRole::Segment),
        }
    }

    /// Starting choice; repeat it with [`SegmentedButton::multiple`].
    pub fn selected(mut self, i: usize) -> SegmentedButton {
        if i < self.on.len() {
            if !self.multiple {
                self.on.fill(false);
                self.cursor = i;
            }
            self.on[i] = true;
        }
        self
    }

    /// Each segment turns on and off by itself.
    pub fn multiple(mut self) -> SegmentedButton {
        self.multiple = true;
        self
    }

    /// An icon before each label.
    pub fn icons(mut self, icons: &[Icon]) -> SegmentedButton {
        self.icons = icons.into();
        self
    }

    /// The first segment that is on.
    pub fn chosen(&self) -> Option<usize> {
        self.on.iter().position(|on| *on)
    }

    /// Whether a segment is on.
    pub fn is_selected(&self, i: usize) -> bool {
        self.on.get(i) == Some(&true)
    }

    /// Turns on exactly these segments (one, without `multiple`).
    pub fn set_selected(&mut self, which: &[usize]) {
        self.on.fill(false);
        for &i in which {
            if i < self.on.len() {
                self.on[i] = true;
                self.cursor = i;
                if !self.multiple {
                    break;
                }
            }
        }
    }

    /// Width of one segment: all are equal.
    fn segment_width(&self, env: &mut Env) -> i32 {
        let ([_, pad, side, gap], role) = self.measures(env);
        let icon = if self.icons.is_empty() { 0 } else { side + gap };
        let width = self.labels.iter().map(|l| env.width(role, l)).max().unwrap_or(0) + icon + 2 * pad;
        // told by the page of Material for the two small sizes
        if self.look.is_some() { width.max(env.px(48)) } else { width }
    }

    fn rects(&self, r: Rect) -> Vec<Rect> {
        let n = self.labels.len() as i32;
        let w = r[2] - r[0];
        (0..n).map(|i| [r[0] + w * i / n, r[1], r[0] + w * (i + 1) / n, r[3]]).collect()
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if i >= self.on.len() {
            return;
        }
        self.cursor = i;
        if self.multiple {
            self.on[i] = !self.on[i];
            cx.emit(Action::Select(i));
        } else if !self.on[i] {
            self.on.fill(false);
            self.on[i] = true;
            cx.emit(Action::Select(i));
        }
        cx.redraw();
    }
}

impl Widget for SegmentedButton {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let w = self.segment_width(cx.env) * self.labels.len() as i32;
        (w.min(max.0), self.measures(cx.env).0[0])
    }

    fn focusable(&self) -> bool {
        !self.labels.is_empty()
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.at_rest();
        cx.common(Common::SegmentTrack, r, base);
        let ([_, _, side, gap], role) = self.measures(cx.env);
        let edge = cx.px(2);
        let mut on_way = None;
        if self.multiple {
            for (i, q) in self.rects(r).into_iter().enumerate().filter(|(i, _)| self.on[*i]) {
                let state = self.track.state(cx.state, base, i);
                cx.mark_of(Mark::Segment, q, state);
            }
        } else {
            let rects = self.rects(r);
            let state = self.chosen().map_or(base, |i| self.track.state(cx.state, base, i).when(cx.state.has(State::FOCUSED), State::FOCUSED));
            on_way = cx.mark(Mark::Segment, self.chosen().map(|i| (i, rects[i])), state);
        }
        // the one with the focus is the last: its outline goes over those beside it
        let last = if cx.state.has(State::FOCUSED) { self.cursor } else { usize::MAX };
        let rects = self.rects(r);
        for (i, q) in (0..rects.len()).filter(|i| *i != last).chain((last < rects.len()).then_some(last)).map(|i| (i, rects[i])) {
            let st = base
                .when(self.on[i], State::SELECTED)
                .when(i > 0 && self.on[i - 1], State::AFTER_SELECTED)
                .when(cx.state.has(State::FOCUSED) && self.cursor == i, State::FOCUSED);
            let st = self.track.state(cx.state, st, i);
            let part = self.part(i);
            // the line between two segments does not show over the mark that goes by
            let over = on_way.is_some_and(|m| m[0] < q[0] && q[0] < m[2]);
            cx.common(part, q, st.when(over, State::AFTER_SELECTED));
            match self.icons.get(i) {
                Some(&icon) => {
                    let width = cx.env.width(role, &self.labels[i]);
                    let left = mid(q[0], q[2], side + gap + width).max(q[0] + edge);
                    let color = cx.label(part, st);
                    draw_icon(cx.target, icon, [left, q[1], left + side, q[3]], side, color, false);
                    cx.label_text(role, part, st, &self.labels[i], [left + side + gap, q[1], q[2] - edge, q[3]], Align::Start);
                }
                None => cx.label_text(role, part, st, &self.labels[i], [q[0] + edge, q[1], q[2] - edge, q[3]], Align::Centre),
            }
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rects = self.rects(cx.rect);
        // a shadow comes and goes with the pointer
        let reach = (cx.spill() - cx.px(2)).max(0); // besides what `redraw_in` adds
        if let Some(pointer) = self.track.follow(cx, event, among(&rects), |i| shape::inset(rects[i], -reach)) {
            if let Pointer::Activate(i) = pointer {
                self.choose(cx, i);
            }
            return true;
        }
        let n = self.labels.len();
        match event {
            Event::Key(key, _) if n > 0 => {
                let to = match key {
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
                // a single choice follows the arrows, as in a radio group
                if self.multiple {
                    self.cursor = to;
                    cx.redraw();
                } else {
                    self.choose(cx, to);
                }
                true
            }
            Event::Item(i) => {
                self.choose(cx, i);
                true
            }
            // a single choice follows the focus, as with the arrows
            Event::Access(Some(i), AccessAction::Focus) if i < n => {
                if self.multiple {
                    self.cursor = i;
                    cx.redraw();
                } else if i != self.cursor {
                    self.choose(cx, i);
                }
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Group, &self.name);
        a.active_item = (!self.labels.is_empty()).then_some(self.cursor);
        a.vertical = Some(false);
        a
    }

    fn access_items(&self, _: &mut Env, r: Rect) -> Vec<AccessItem> {
        let n = self.labels.len() as u32;
        self.rects(r)
            .into_iter()
            .enumerate()
            .map(|(index, rect)| {
                let role = if self.multiple { Role::Button } else { Role::Radio };
                let mut access = Access::new(role, &self.labels[index]);
                access.checked = Some(Checked::from(self.on[index]));
                access.position = Some((index as u32 + 1, n));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}
