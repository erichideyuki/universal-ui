// SPDX-License-Identifier: MPL-2.0

//! A standard group of buttons: actions or toggles beside each other. In a theme that moves, the button under a press gets
//! wider and those beside it make the room.

use alloc::string::String;
use alloc::vec::Vec;

use uui_core::{
    Access, AccessAction, AccessItem, Action, Align, Animation, ButtonForm, ButtonKind, ButtonSize, Checked, Common, Env, Event, EventCx, Extent, IconButtonKind, IconButtonWidth, Key,
    Measure, Paint, Part, Rect, Role, Size, State, Widget, mid, shape::inset,
};

use crate::items::{Pointer, Track, among, key_step};
use crate::{Icon, draw_icon};

/// A button of a [`ButtonGroup`].
#[derive(Clone, Debug)]
pub struct GroupButton {
    label: String,
    icon: Option<Icon>,
    /// It has only the icon, of this width; the label is its name.
    narrow: Option<IconButtonWidth>,
    kind: Option<ButtonKind>,
    on: Option<bool>,
    enabled: bool,
}

impl GroupButton {
    /// With a label.
    pub fn new(label: &str) -> GroupButton {
        GroupButton { label: label.into(), icon: None, narrow: None, kind: None, on: None, enabled: true }
    }

    /// With an icon only; `name` is told to assistive technology.
    pub fn only_icon(icon: Icon, name: &str) -> GroupButton {
        GroupButton { icon: Some(icon), narrow: Some(IconButtonWidth::Default), ..GroupButton::new(name) }
    }

    /// An icon before the label.
    pub fn icon(mut self, icon: Icon) -> GroupButton {
        self.icon = Some(icon);
        self
    }

    /// The width of one with an icon only.
    pub fn width(mut self, width: IconButtonWidth) -> GroupButton {
        self.narrow = self.narrow.map(|_| width);
        self
    }

    /// An emphasis of its own, to tell the main action from the others.
    pub fn kind(mut self, kind: ButtonKind) -> GroupButton {
        self.kind = Some(kind);
        self
    }

    /// It stays on or off, and starts like this.
    pub fn toggle(mut self, on: bool) -> GroupButton {
        self.on = Some(on);
        self
    }

    /// Whether it can be pressed.
    pub fn enabled(mut self, on: bool) -> GroupButton {
        self.enabled = on;
        self
    }
}

/// Buttons in a row, with the space of the theme between them.
///
/// Emits [`Action::Select`] with the button that was pressed; for one that stays on or off, [`ButtonGroup::is_on`] tells which.
/// Tab goes to the group, and the arrows from one button to another.
#[derive(Clone, Debug)]
pub struct ButtonGroup {
    name: String,
    items: Vec<GroupButton>,
    kind: ButtonKind,
    size: Option<ButtonSize>,
    square: bool,
    single: bool,
    cursor: usize,
    track: Track,
}

impl ButtonGroup {
    /// A group of tonal buttons.
    pub fn new(name: &str, items: Vec<GroupButton>) -> ButtonGroup {
        let cursor = items.iter().position(|i| i.enabled).unwrap_or(0);
        ButtonGroup { name: name.into(), items, kind: ButtonKind::Tonal, size: None, square: false, single: false, cursor, track: Track::default() }
    }

    /// The emphasis of the buttons without one of their own.
    pub fn kind(mut self, kind: ButtonKind) -> ButtonGroup {
        self.kind = kind;
        self
    }

    /// The size of all of them.
    pub fn size(mut self, size: ButtonSize) -> ButtonGroup {
        self.size = Some(size);
        self
    }

    /// Square with rounded corners, where the theme has round buttons.
    pub fn square(mut self) -> ButtonGroup {
        self.square = true;
        self
    }

    /// Turning one on turns the others off.
    pub fn single(mut self) -> ButtonGroup {
        self.single = true;
        self
    }

    /// Whether a button is on.
    pub fn is_on(&self, i: usize) -> bool {
        self.items.get(i).is_some_and(|b| b.on == Some(true))
    }

    /// Turns one on or off; with [`ButtonGroup::single`], the others go off with it.
    pub fn set_on(&mut self, i: usize, on: bool) {
        if self.items.get(i).is_none_or(|b| b.on.is_none()) {
            return;
        }
        if on && self.single {
            self.items.iter_mut().filter_map(|b| b.on.as_mut()).for_each(|o| *o = false);
        }
        self.items[i].on = Some(on);
    }

    /// Enables or disables one.
    pub fn set_enabled(&mut self, i: usize, on: bool) {
        if let Some(b) = self.items.get_mut(i) {
            b.enabled = on;
        }
    }

    fn part(&self, b: &GroupButton) -> Common {
        let form = ButtonForm { size: self.size, square: self.square, toggle: b.on.is_some() };
        let kind = b.kind.unwrap_or(self.kind);
        if b.narrow.is_none() {
            return Common::FormedButton(kind, form);
        }
        let kind = match kind {
            ButtonKind::Filled => IconButtonKind::Filled,
            ButtonKind::Tonal | ButtonKind::Elevated => IconButtonKind::Tonal,
            ButtonKind::Outlined | ButtonKind::Standard => IconButtonKind::Outlined,
            ButtonKind::Text => IconButtonKind::Standard,
        };
        Common::FormedIconButton(kind, form)
    }

    fn widths(&self, env: &mut Env) -> Vec<i32> {
        let m = env.button(self.size);
        let least = env.size(Size::ButtonMin);
        self.items
            .iter()
            .map(|b| match b.narrow {
                Some(width) => env.icon_button(self.size, width).width,
                None => (b.icon.map_or(0, |_| m.icon + m.gap) + env.width(m.text, &b.label) + 2 * m.pad).max(least),
            })
            .collect()
    }

    /// Where the buttons are at rest; narrower than they want when there is no room.
    fn rects(&self, env: &mut Env, r: Rect) -> Vec<Rect> {
        let (widths, gap) = (self.widths(env), env.group(self.size).gap);
        let gaps = gap * (widths.len() as i32 - 1).max(0);
        let (whole, room) = (widths.iter().sum::<i32>(), (r[2] - r[0] - gaps).max(0));
        let mut x = r[0];
        widths
            .into_iter()
            .map(|w| {
                let w = if whole > room { w * room / whole.max(1) } else { w };
                let at = [x, r[1], x + w, r[3]];
                x += w + gap;
                at
            })
            .collect()
    }

    /// The same while one is pressed: it is wider by a share of its width, and those beside it are narrower, down to their contents.
    fn spread(&self, env: &Env, rest: &[Rect], pressed: Option<usize>) -> Vec<Rect> {
        let mut at = rest.to_vec();
        let Some(i) = pressed.filter(|_| env.moves(Animation::Shape)) else { return at };
        let by = (rest[i][2] - rest[i][0]) * env.group(self.size).grow / 1000;
        let sides = i32::from(i > 0) + i32::from(i + 1 < rest.len());
        if by == 0 || sides == 0 {
            return at;
        }
        let most = env.button(self.size).pad;
        let each = (by / sides).min(most);
        if i > 0 {
            at[i][0] -= each;
            at[i - 1][2] -= each;
        }
        if i + 1 < rest.len() {
            at[i][2] += each;
            at[i + 1][0] += each;
        }
        at
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        let Some(b) = self.items.get(i).filter(|b| b.enabled) else { return };
        if let Some(on) = b.on {
            self.set_on(i, !on);
        }
        self.cursor = i;
        cx.emit(Action::Select(i));
        cx.redraw();
    }
}

impl Widget for ButtonGroup {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let gaps = cx.env.group(self.size).gap * (self.items.len() as i32 - 1).max(0);
        let width = self.widths(cx.env).iter().sum::<i32>() + gaps;
        let m = cx.env.button(self.size);
        let icon = if self.items.iter().any(|b| b.narrow.is_some()) { cx.env.icon_button(self.size, IconButtonWidth::Default).height } else { 0 };
        (width.min(max.0), m.height.max(cx.env.line(m.text)).max(icon))
    }

    fn focusable(&self) -> bool {
        self.items.iter().any(|b| b.enabled)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let rest = self.rects(cx.env, cx.rect);
        let pressed = self.track.pressed.filter(|_| self.track.hot == self.track.pressed && cx.state.has(State::PUSHED));
        let to = self.spread(cx.env, &rest, pressed.filter(|i| self.items[*i].enabled));
        let (m, base) = (cx.env.button(self.size), cx.state.at_rest());
        // each is known by a cell that has all the places it may be in
        let far = m.pad;
        for (i, b) in self.items.iter().enumerate() {
            let part = self.part(b);
            let now = cx.slide(i.min(127) as u8, Animation::Shape, Part::Common(part), to[i]);
            let st = base.when(b.on == Some(true), State::CHECKED).when(!b.enabled, State::DISABLED);
            let st = st.when(cx.state.has(State::FOCUSED) && self.cursor == i, State::FOCUSED);
            let st = if b.enabled { self.track.state(cx.state, st, i) } else { st };
            cx.part_in(Part::Common(part), inset_x(rest[i], -far), now, st);
            let (dx, dy) = cx.env.label_shift(Part::Common(part), now, st);
            let color = cx.label(part, st);
            if let Some(width) = b.narrow {
                let side = cx.env.icon_button(self.size, width).icon;
                let at = [now[0] + dx, now[1] + dy, now[2] + dx, now[3] + dy];
                draw_icon(cx.target, b.icon.unwrap_or(Icon::More), at, side, color, b.on == Some(true));
                continue;
            }
            let (side, gap) = if b.icon.is_some() { (m.icon, m.gap) } else { (0, 0) };
            let width = cx.env.width(m.text, &b.label);
            let x = mid(now[0], now[2], side + gap + width).max(now[0]);
            if let Some(icon) = b.icon {
                draw_icon(cx.target, icon, [x + dx, now[1] + dy, x + side + dx, now[3] + dy], side, color, b.on == Some(true));
            }
            cx.label_text(m.text, part, st, &b.label, [x + side + gap, now[1], (x + side + gap + width).min(now[2]), now[3]], Align::Start);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rects = self.rects(cx.env, cx.rect);
        // the others move with the one that is pressed
        if let Some(pointer) = self.track.pointer(cx, event, among(&rects)) {
            if let Pointer::Activate(i) = pointer {
                self.choose(cx, i);
            }
            return true;
        }
        let n = self.items.len();
        match event {
            Event::Key(Key::Space | Key::Enter, m) if !(m.ctrl || m.alt || m.meta) => {
                self.choose(cx, self.cursor);
                true
            }
            Event::Key(key, m) if !(m.ctrl || m.alt || m.meta) => {
                let Some(to) = key_step(key, Key::Left, Key::Right, n, Some(self.cursor), |i| self.items[i].enabled) else { return false };
                self.cursor = to;
                cx.redraw();
                true
            }
            Event::Item(i) => {
                self.choose(cx, i);
                true
            }
            Event::Access(Some(i), AccessAction::Focus) if i < n => {
                self.cursor = i;
                cx.redraw();
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Group, &self.name);
        a.active_item = (!self.items.is_empty()).then_some(self.cursor);
        a.vertical = Some(false);
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let n = self.items.len() as u32;
        let rects = self.rects(env, r);
        self.items
            .iter()
            .zip(rects)
            .enumerate()
            .map(|(index, (b, rect))| {
                let mut access = Access::new(Role::Button, &b.label);
                access.checked = b.on.map(Checked::from);
                access.disabled = !b.enabled;
                access.position = Some((index as u32 + 1, n));
                AccessItem { index, rect, depth: 0, access }
            })
            .collect()
    }
}

/// A rectangle with other sides, and the same height.
fn inset_x(r: Rect, by: i32) -> Rect {
    let wide = inset(r, by);
    [wide[0], r[1], wide[2], r[3]]
}
