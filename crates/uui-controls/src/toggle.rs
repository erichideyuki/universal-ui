// SPDX-License-Identifier: MPL-2.0

//! Check box, radio group and switch, after the WAI-ARIA "checkbox", "radio
//! group" and "switch" patterns.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Ref, RefCell};

use uui_core::{
    Access, AccessAction, AccessItem, Action, Align, Arrange, Checked, ColorRole, Common, Env, Event, EventCx, Extent, Key, Measure, Paint,
    Part, Rect, Role, Size, State, TextRole, Widget, mid, shape,
};

use crate::common::middle;
use crate::items::{Pointer, Track, among, press};

/// The mark of a row, and the column it is in the middle of: check boxes and
/// radio buttons of different sizes, one below the other, share their middle
/// and the start of their labels.
#[derive(Clone, Copy)]
struct Mark {
    column: i32,
    size: Extent,
}

impl Mark {
    /// A box or a circle of this side.
    fn of(env: &Env, side: Size) -> Mark {
        let own = env.size(side);
        Mark { column: env.size(Size::Check).max(env.size(Size::Radio)), size: (own, own) }
    }

    /// Size of a row with this mark followed by a label.
    fn row(self, env: &mut Env, text: &str) -> Extent {
        let height = self.size.1.max(env.size(Size::CheckRow));
        if text.is_empty() {
            return (self.column, height);
        }
        let width = self.column + env.size(Size::LabelGap) + env.width(TextRole::Body, text);
        (width, height.max(env.line(TextRole::Body)))
    }

    /// Where it goes in the row `r`.
    fn place(self, r: Rect) -> Rect {
        middle(r, mid(r[0], r[0] + self.column, self.size.0), self.size.0, self.size.1)
    }

    /// Where the label goes: its capitals have the same middle as the mark, and
    /// not as the row, so that nothing is rounded twice.
    fn label(self, env: &Env, r: Rect) -> Rect {
        let mark = self.place(r);
        [r[0] + self.column + env.size(Size::LabelGap), mark[1], r[2], mark[3]]
    }
}

/// The label of the row `r`, with the focus rectangle around it (around the
/// mark when there is no label). A disabled one takes the look of the part, so
/// that a theme can emboss it.
fn paint_label(cx: &mut Paint<'_>, part: Part, r: Rect, mark: Mark, text: &str, focused: bool) {
    let at = mark.label(cx.env, r);
    if focused && cx.env.style.focus_on_label() {
        let around = if text.is_empty() {
            shape::inset(mark.place(r), -cx.px(2))
        } else {
            let (top, bottom) = cx.env.letters(TextRole::Body, at);
            let right = (at[0] + cx.env.width(TextRole::Body, text)).min(at[2]);
            [at[0] - cx.px(3), top - cx.px(1), right + cx.px(3), bottom + cx.px(1)]
        };
        cx.part(Part::FocusRect, around, State::NONE);
    }
    if text.is_empty() {
        return;
    }
    if cx.state.has(State::DISABLED) {
        cx.env.label_text(cx.target, TextRole::Body, part, State::DISABLED, text, at, Align::Start);
    } else {
        let color = cx.color(ColorRole::Text);
        cx.text(TextRole::Body, text, at, Align::Start, color);
    }
}

/// A box that is off, on or mixed.
#[derive(Clone, Debug)]
pub struct CheckBox {
    text: String,
    name: String,
    state: Checked,
}

impl CheckBox {
    /// An unchecked box.
    pub fn new(text: &str) -> CheckBox {
        CheckBox { text: text.into(), name: String::new(), state: Checked::Off }
    }

    /// What a screen reader says when there is no text, or not enough of it.
    pub fn name(mut self, name: &str) -> CheckBox {
        self.name = name.into();
        self
    }

    /// Starts on or off.
    pub fn checked(mut self, on: bool) -> CheckBox {
        self.state = on.into();
        self
    }

    /// Starts partly on; the user cannot come back to this state by itself.
    pub fn mixed(mut self) -> CheckBox {
        self.state = Checked::Mixed;
        self
    }

    /// The state.
    pub fn state(&self) -> Checked {
        self.state
    }

    /// Changes the state.
    pub fn set_state(&mut self, state: Checked) {
        self.state = state;
    }
}

impl Widget for CheckBox {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (w, h) = Mark::of(cx.env, Size::Check).row(cx.env, &self.text);
        (w.min(max.0), h)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let mark = Mark::of(cx.env, Size::Check);
        let state = cx.state.when(self.state == Checked::On, State::CHECKED).when(self.state == Checked::Mixed, State::MIXED);
        cx.part(Part::CheckBox, mark.place(cx.rect), state);
        paint_label(cx, Part::CheckBox, cx.rect, mark, &self.text, state.has(State::FOCUSED));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        // the pattern gives a check box Space only; Enter belongs to the dialog
        if matches!(event, Event::Key(Key::Enter, _)) {
            return false;
        }
        let Some(activate) = press(cx, event) else { return false };
        if activate {
            self.state = (self.state != Checked::On).into();
            cx.emit(Action::Toggle(self.state == Checked::On));
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { checked: Some(self.state), ..Access::new(Role::CheckBox, if self.name.is_empty() { &self.text } else { &self.name }) }
    }
}

/// Radio buttons of which at most one is chosen; one stop in the Tab order.
#[derive(Clone, Debug)]
pub struct RadioGroup {
    name: String,
    items: Vec<String>,
    selected: Option<usize>,
    horizontal: bool,
    track: Track,
    /// Where each item was placed, for this corner.
    places: RefCell<((i32, i32), Vec<Rect>)>,
}

impl RadioGroup {
    /// A column of choices, none chosen.
    pub fn new(name: &str, items: &[&str]) -> RadioGroup {
        RadioGroup { name: name.into(), items: items.iter().map(|s| String::from(*s)).collect(), selected: None, horizontal: false, track: Track::default(), places: RefCell::default() }
    }

    /// Starts with an item chosen.
    pub fn selected(mut self, index: usize) -> RadioGroup {
        self.set_selected(Some(index));
        self
    }

    /// Items side by side.
    pub fn horizontal(mut self) -> RadioGroup {
        self.horizontal = true;
        self
    }

    /// The chosen item.
    pub fn chosen(&self) -> Option<usize> {
        self.selected
    }

    /// Chooses an item; out of range means none.
    pub fn set_selected(&mut self, index: Option<usize>) {
        self.selected = index.filter(|i| *i < self.items.len());
    }

    /// The item the keyboard is on.
    fn current(&self) -> usize {
        self.selected.unwrap_or(0)
    }

    /// Rectangle of each item inside `r`.
    fn layout(&self, env: &mut Env, r: Rect) -> Vec<Rect> {
        let mark = Mark::of(env, Size::Radio);
        let gap = env.size(Size::Gap);
        let (mut x, mut y) = (r[0], r[1]);
        self.items
            .iter()
            .map(|text| {
                let (w, h) = mark.row(env, text);
                let at = [x, y, x + w, y + h];
                if self.horizontal {
                    x += w + 2 * gap;
                } else {
                    y += h + gap / 2;
                }
                at
            })
            .collect()
    }

    /// Where they are in `r`: the tree moves the group without telling.
    fn spots(&self, r: Rect) -> Ref<'_, Vec<Rect>> {
        let (x, y) = self.places.borrow().0;
        let (dx, dy) = (r[0] - x, r[1] - y);
        if (dx, dy) != (0, 0) {
            let mut places = self.places.borrow_mut();
            places.0 = (r[0], r[1]);
            places.1.iter_mut().for_each(|p| *p = [p[0] + dx, p[1] + dy, p[2] + dx, p[3] + dy]);
        }
        Ref::map(self.places.borrow(), |p| &p.1)
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, index: usize) {
        let Some(&r) = self.spots(cx.rect).get(index) else { return };
        // the mark and the focus leave one item for the other
        self.redraw(cx, self.current());
        if self.selected != Some(index) {
            self.selected = Some(index);
            cx.emit(Action::Select(index));
            cx.reveal(r);
            self.redraw(cx, index);
        }
    }

    fn redraw(&self, cx: &mut EventCx<'_>, index: usize) {
        if let Some(&r) = self.spots(cx.rect).get(index) {
            cx.redraw_in(shape::inset(r, -cx.spill()));
        }
    }
}

impl Widget for RadioGroup {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let places = self.layout(cx.env, [0; 4]);
        let width = places.iter().map(|p| p[2]).max().unwrap_or(0);
        let height = places.iter().map(|p| p[3]).max().unwrap_or(0);
        (width.min(max.0), height)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        *self.places.borrow_mut() = ((r[0], r[1]), self.layout(cx.env, r));
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let mark = Mark::of(cx.env, Size::Radio);
        let (whole, spill) = (cx.state, cx.env.spill());
        for (i, &at) in self.spots(cx.rect).iter().enumerate() {
            if shape::is_empty(shape::intersect(shape::inset(at, -spill), cx.target.clip())) {
                continue;
            }
            let base = whole
                .at_rest()
                .when(self.selected == Some(i), State::CHECKED)
                .when(whole.has(State::FOCUSED) && self.current() == i, State::FOCUSED);
            let state = self.track.state(whole, base, i);
            cx.part(Part::RadioButton, mark.place(at), state);
            paint_label(cx, Part::RadioButton, at, mark, &self.items[i], state.has(State::FOCUSED));
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let n = self.items.len();
        if n == 0 {
            return false;
        }
        let spill = cx.spill();
        let mut track = self.track;
        let places = self.spots(cx.rect);
        let pointer = track.follow(cx, event, among(&places), |i| shape::inset(places[i], -spill));
        drop(places);
        self.track = track;
        if let Some(pointer) = pointer {
            if let Pointer::Activate(i) = pointer {
                self.choose(cx, i);
            }
            return pointer != Pointer::Pass;
        }
        match event {
            Event::Key(key, m) if !(m.ctrl || m.alt || m.meta) => {
                let at = self.current();
                let to = match key {
                    Key::Down | Key::Right => (at + 1) % n,
                    Key::Up | Key::Left => (at + n - 1) % n,
                    Key::Space => at,
                    _ => return false,
                };
                self.choose(cx, to);
                true
            }
            Event::Item(i) => {
                self.choose(cx, i);
                true
            }
            // the choice follows the focus, as with the arrows
            Event::Access(Some(i), AccessAction::Focus) if i < n => {
                if i != self.current() {
                    self.choose(cx, i);
                }
                true
            }
            _ => false,
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: (!self.items.is_empty()).then(|| self.current()), vertical: Some(!self.horizontal), ..Access::new(Role::Group, &self.name) }
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn access_items(&self, _: &mut Env, r: Rect) -> Vec<AccessItem> {
        let n = self.items.len() as u32;
        self.spots(r)
            .iter()
            .enumerate()
            .map(|(index, &rect)| AccessItem {
                index,
                depth: 0,
                rect,
                access: Access { checked: Some((self.selected == Some(index)).into()), position: Some((index as u32 + 1, n)), ..Access::new(Role::Radio, &self.items[index]) },
            })
            .collect()
    }
}

/// How long the thumb of a switch takes to cross, in milliseconds.
const SLIDE: u32 = 120;
/// Time between two frames of the slide.
const FRAME: u32 = 16;

/// An on/off switch. A theme without switches shows a check box.
#[derive(Clone, Debug)]
pub struct Switch {
    text: String,
    name: String,
    on: bool,
    /// Where the thumb was and when it started moving.
    slide: Option<(u16, u32)>,
}

impl Switch {
    /// A switch that is off.
    pub fn new(text: &str) -> Switch {
        Switch { text: text.into(), name: String::new(), on: false, slide: None }
    }

    /// What a screen reader says when there is no text, or not enough of it.
    pub fn name(mut self, name: &str) -> Switch {
        self.name = name.into();
        self
    }

    /// Starts on or off.
    pub fn on(mut self, on: bool) -> Switch {
        self.on = on;
        self
    }

    /// Whether it is on.
    pub fn is_on(&self) -> bool {
        self.on
    }

    /// Turns it on or off, without the slide.
    pub fn set_on(&mut self, on: bool) {
        self.on = on;
        self.slide = None;
    }

    /// Thumb position, 0 to 1000.
    fn position(&self, clock: u32) -> u16 {
        let to: u16 = if self.on { 1000 } else { 0 };
        let Some((from, start)) = self.slide else { return to };
        let t = clock.wrapping_sub(start).min(SLIDE) as i32;
        (i32::from(from) + (i32::from(to) - i32::from(from)) * t / SLIDE as i32) as u16
    }

    fn mark(env: &Env) -> Mark {
        if env.style.draws(Common::Switch { position: 0 }) {
            let size = (env.size(Size::SwitchWidth), env.size(Size::SwitchHeight));
            Mark { column: size.0, size }
        } else {
            Mark::of(env, Size::Check)
        }
    }
}

impl Widget for Switch {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (w, h) = Switch::mark(cx.env).row(cx.env, &self.text);
        (w.min(max.0), h)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let mark = Switch::mark(cx.env);
        let position = self.position(cx.env.clock);
        let state = cx.state.when(self.on, State::CHECKED);
        cx.common(Common::Switch { position }, mark.place(cx.rect), state);
        paint_label(cx, Part::CheckBox, cx.rect, mark, &self.text, state.has(State::FOCUSED));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if event == Event::Tick {
            if self.slide.is_some_and(|(_, start)| cx.env.clock.wrapping_sub(start) < SLIDE) {
                cx.wake_at(cx.env.clock.wrapping_add(FRAME));
            } else {
                self.slide = None;
            }
            let mark = Switch::mark(cx.env).place(cx.rect);
            cx.redraw_in(shape::inset(mark, -cx.spill()));
            return true;
        }
        let Some(activate) = press(cx, event) else { return false };
        if activate {
            let from = self.position(cx.env.clock);
            self.on = !self.on;
            self.slide = cx.env.motion.then_some((from, cx.env.clock));
            if cx.env.motion {
                cx.wake_at(cx.env.clock.wrapping_add(FRAME));
            }
            cx.emit(Action::Toggle(self.on));
        }
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { checked: Some(self.on.into()), ..Access::new(Role::Switch, if self.name.is_empty() { &self.text } else { &self.name }) }
    }
}
