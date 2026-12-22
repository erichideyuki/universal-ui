// SPDX-License-Identifier: MPL-2.0

//! Check box, radio group and switch, after the WAI-ARIA "checkbox", "radio
//! group" and "switch" patterns.

use alloc::string::String;
use alloc::vec::Vec;

use uui_core::{
    Access, AccessItem, Action, Align, Checked, ColorRole, Common, Env, Event, EventCx, Extent, Key, Measure, Paint,
    Part, Rect, Role, Size, State, TextRole, Widget, shape,
};

use crate::common::middle;
use crate::items::{Pointer, Track, among, press};

/// Side of the box of a check box or radio button.
fn box_side(env: &Env, part: Part) -> (i32, i32) {
    let side = env.style.size(Size::Check);
    env.style.preferred(part).unwrap_or((side, side))
}

/// Size of an indicator of `mark` pixels followed by a label.
fn labelled(env: &mut Env, mark: (i32, i32), text: &str) -> Extent {
    if text.is_empty() {
        return mark;
    }
    let width = mark.0 + env.style.size(Size::Gap) + env.width(TextRole::Body, text);
    (width, mark.1.max(env.line(TextRole::Body)))
}

/// Where an indicator of `w` by `h` goes in `r`: centred on the capitals of the
/// label, which sit below the middle of the line.
fn mark_place(env: &mut Env, r: Rect, w: i32, h: i32, text: &str) -> Rect {
    if text.is_empty() {
        return middle(r, r[0], w, h);
    }
    let m = env.metrics(TextRole::Body);
    // `Env::draw_text` puts the baseline here
    let baseline = r[1] + (r[3] - r[1] - m.height + 1).div_euclid(2) + m.ascent;
    // the engine does not tell the height of a capital: 7/10 of the font size
    let capital = env.style.text(TextRole::Body).size * 7 / 10;
    let y = ((2 * baseline - capital - h + 1).div_euclid(2)).min(r[3] - h).max(r[1]);
    [r[0], y, r[0] + w, y + h]
}

/// The label after an indicator at `mark`, with the focus rectangle around it
/// (around the indicator when there is no label). A disabled one takes the look
/// of the part, so that a theme can emboss it.
fn paint_label(cx: &mut Paint<'_>, part: Part, r: Rect, mark: Rect, text: &str, focused: bool) {
    let at = [mark[2] + cx.size(Size::Gap), r[1], r[2], r[3]];
    if focused && cx.env.style.focus_on_label() {
        let around = if text.is_empty() {
            shape::inset(mark, -2)
        } else {
            let (width, line) = (cx.env.width(TextRole::Body, text), cx.env.line(TextRole::Body));
            let top = r[1] + (r[3] - r[1] - line) / 2;
            [at[0] - 3, top - 1, (at[0] + width).min(at[2]) + 3, top + line + 1]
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
    state: Checked,
}

impl CheckBox {
    /// An unchecked box.
    pub fn new(text: &str) -> CheckBox {
        CheckBox { text: text.into(), state: Checked::Off }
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
        let mark = box_side(cx.env, Part::CheckBox);
        let (w, h) = labelled(cx.env, mark, &self.text);
        (w.min(max.0), h)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (w, h) = box_side(cx.env, Part::CheckBox);
        let state = cx.state.when(self.state == Checked::On, State::CHECKED).when(self.state == Checked::Mixed, State::MIXED);
        let mark = mark_place(cx.env, cx.rect, w, h, &self.text);
        cx.part(Part::CheckBox, mark, state);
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
        Access { checked: Some(self.state), ..Access::new(Role::CheckBox, &self.text) }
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
}

impl RadioGroup {
    /// A column of choices, none chosen.
    pub fn new(name: &str, items: &[&str]) -> RadioGroup {
        RadioGroup { name: name.into(), items: items.iter().map(|s| String::from(*s)).collect(), selected: None, horizontal: false, track: Track::default() }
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
    fn places(&self, env: &mut Env, r: Rect) -> Vec<Rect> {
        let mark = box_side(env, Part::RadioButton);
        let gap = env.style.size(Size::Gap);
        let (mut x, mut y) = (r[0], r[1]);
        self.items
            .iter()
            .map(|text| {
                let (w, h) = labelled(env, mark, text);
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

    fn choose(&mut self, cx: &mut EventCx<'_>, index: usize) {
        if index < self.items.len() && self.selected != Some(index) {
            self.selected = Some(index);
            cx.emit(Action::Select(index));
            let r = self.places(cx.env, cx.rect)[index];
            cx.reveal(r);
        }
        cx.redraw();
    }
}

impl Widget for RadioGroup {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let places = self.places(cx.env, [0; 4]);
        let width = places.iter().map(|p| p[2]).max().unwrap_or(0);
        let height = places.iter().map(|p| p[3]).max().unwrap_or(0);
        (width.min(max.0), height)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (w, h) = box_side(cx.env, Part::RadioButton);
        let whole = cx.state;
        for (i, at) in self.places(cx.env, cx.rect).into_iter().enumerate() {
            let base = whole
                .at_rest()
                .when(self.selected == Some(i), State::CHECKED)
                .when(whole.has(State::FOCUSED) && self.current() == i, State::FOCUSED);
            let state = self.track.state(whole, base, i);
            let mark = mark_place(cx.env, at, w, h, &self.items[i]);
            cx.part(Part::RadioButton, mark, state);
            paint_label(cx, Part::RadioButton, at, mark, &self.items[i], state.has(State::FOCUSED));
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let n = self.items.len();
        if n == 0 {
            return false;
        }
        let places = self.places(cx.env, cx.rect);
        if let Some(pointer) = self.track.pointer(cx, event, among(&places)) {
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
            _ => false,
        }
    }

    fn focusable(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { active_item: (!self.items.is_empty()).then(|| self.current()), ..Access::new(Role::Group, &self.name) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.places(env, r)
            .into_iter()
            .enumerate()
            .map(|(index, rect)| AccessItem {
                index,
                rect,
                access: Access { checked: Some((self.selected == Some(index)).into()), ..Access::new(Role::Radio, &self.items[index]) },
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
    on: bool,
    /// Where the thumb was and when it started moving.
    slide: Option<(u16, u32)>,
}

impl Switch {
    /// A switch that is off.
    pub fn new(text: &str) -> Switch {
        Switch { text: text.into(), on: false, slide: None }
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

    fn mark(env: &Env) -> (i32, i32) {
        if env.style.draws(Common::Switch { position: 0 }) {
            (env.style.size(Size::SwitchWidth), env.style.size(Size::SwitchHeight))
        } else {
            box_side(env, Part::CheckBox)
        }
    }
}

impl Widget for Switch {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let mark = Switch::mark(cx.env);
        let (w, h) = labelled(cx.env, mark, &self.text);
        (w.min(max.0), h)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (w, h) = Switch::mark(cx.env);
        let position = self.position(cx.env.clock);
        let state = cx.state.when(self.on, State::CHECKED);
        let mark = mark_place(cx.env, cx.rect, w, h, &self.text);
        cx.common(Common::Switch { position }, mark, state);
        paint_label(cx, Part::CheckBox, cx.rect, mark, &self.text, state.has(State::FOCUSED));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if event == Event::Tick {
            if self.slide.is_some_and(|(_, start)| cx.env.clock.wrapping_sub(start) < SLIDE) {
                cx.wake_at(cx.env.clock.wrapping_add(FRAME));
            } else {
                self.slide = None;
            }
            cx.redraw();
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
        Access { checked: Some(self.on.into()), ..Access::new(Role::Switch, &self.text) }
    }
}
