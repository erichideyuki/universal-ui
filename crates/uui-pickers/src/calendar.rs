// SPDX-License-Identifier: MPL-2.0

//! A month of days (the grid of the WAI-ARIA "date picker dialog" pattern).

use alloc::format;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track};
use uui_controls::{Icon, draw_icon};
use uui_core::*;

use crate::Date;

/// Names shown by a calendar; the app gives them in the user's language.
#[derive(Clone, Copy, Debug)]
pub struct CalendarNames {
    /// January first.
    pub months: [&'static str; 12],
    /// Short names, Monday first.
    pub weekdays: [&'static str; 7],
}

impl CalendarNames {
    /// English.
    pub const ENGLISH: CalendarNames = CalendarNames {
        months: ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"],
        weekdays: ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"],
    };
}

/// What a point of the calendar is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hit {
    Previous,
    Next,
    Day(Date),
}

/// One month, with buttons to change it.
///
/// Emits [`Action::Value`] with [`Date::days`] of the day chosen.
#[derive(Clone, Debug)]
pub struct Calendar {
    /// The day the keyboard is on; its month is the one shown.
    cursor: Date,
    selected: Option<Date>,
    today: Option<Date>,
    min: Date,
    max: Date,
    /// 0 is Monday.
    first: u32,
    names: CalendarNames,
    track: Track<Hit>,
    popup: bool,
}

impl Calendar {
    /// Showing the month of `shown`, with nothing chosen.
    pub fn new(shown: Date) -> Calendar {
        Calendar {
            cursor: shown,
            selected: None,
            today: None,
            min: Date::MIN,
            max: Date::MAX,
            first: 0,
            names: CalendarNames::ENGLISH,
            track: Track::default(),
            popup: false,
        }
    }

    /// Starting choice; its month is shown.
    pub fn selected(mut self, date: Option<Date>) -> Calendar {
        self.set_selected(date);
        self
    }

    /// The day marked as today: the calendar has no clock.
    pub fn today(mut self, date: Date) -> Calendar {
        self.today = Some(date);
        self
    }

    /// Days outside cannot be chosen.
    pub fn limits(mut self, min: Date, max: Date) -> Calendar {
        self.min = min;
        self.max = max.max(min);
        self.cursor = self.cursor.clamp(self.min, self.max);
        self
    }

    /// First column: 0 is Monday (the default), 6 is Sunday.
    pub fn first_weekday(mut self, day: u32) -> Calendar {
        self.first = day % 7;
        self
    }

    /// Names of months and weekdays.
    pub fn names(mut self, names: CalendarNames) -> Calendar {
        self.names = names;
        self
    }

    /// Draws its own surface and closes its layer when a day is chosen.
    pub fn popup(mut self) -> Calendar {
        self.popup = true;
        self
    }

    /// The day chosen.
    pub fn chosen(&self) -> Option<Date> {
        self.selected
    }

    /// The day the keyboard is on.
    pub fn cursor_date(&self) -> Date {
        self.cursor
    }

    /// Chooses a day and shows its month.
    pub fn set_selected(&mut self, date: Option<Date>) {
        self.selected = date;
        if let Some(d) = date {
            self.cursor = d.clamp(self.min, self.max);
        }
    }

    fn allowed(&self, d: Date) -> bool {
        d >= self.min && d <= self.max
    }

    fn pad(env: &Env) -> i32 {
        env.style.size(Size::Gap)
    }

    /// Heights of the title row and of the weekday row.
    fn rows(env: &Env) -> (i32, i32) {
        (env.style.size(Size::IconButton), env.line(TextRole::Small) + 4)
    }

    fn step_rects(&self, env: &Env, r: Rect) -> [Rect; 2] {
        let (pad, side) = (Self::pad(env), env.style.size(Size::IconButton));
        let y = r[1] + pad;
        [[r[0] + pad, y, r[0] + pad + side, y + side], [r[2] - pad - side, y, r[2] - pad, y + side]]
    }

    /// The days of the month shown and their cells.
    fn cells(&self, env: &Env, r: Rect) -> Vec<(Date, Rect)> {
        let (pad, side) = (Self::pad(env), env.style.size(Size::CalendarDay));
        let (head, week) = Self::rows(env);
        let first = Date::new(self.cursor.year(), self.cursor.month(), 1).unwrap_or(self.cursor);
        let lead = (first.weekday() + 7 - self.first) % 7;
        let left = r[0] + (r[2] - r[0] - 7 * side) / 2;
        let top = r[1] + pad + head + week;
        (0..Date::length(first.year(), first.month()))
            .map(|i| {
                let slot = (lead + i) as i32;
                let (x, y) = (left + slot % 7 * side, top + slot / 7 * side);
                (first.add_days(i as i32), [x, y, x + side, y + side])
            })
            .collect()
    }

    /// What can be pressed, and where.
    fn targets(&self, env: &Env, r: Rect) -> Vec<(Hit, Rect)> {
        let [previous, next] = self.step_rects(env, r);
        let days = self.cells(env, r).into_iter().filter(|(d, _)| self.allowed(*d)).map(|(d, q)| (Hit::Day(d), q));
        [(Hit::Previous, previous), (Hit::Next, next)].into_iter().chain(days).collect()
    }

    fn go(&mut self, cx: &mut EventCx<'_>, to: Date) {
        self.cursor = to.clamp(self.min, self.max);
        cx.redraw();
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, day: Date) {
        if !self.allowed(day) {
            return;
        }
        self.cursor = day;
        self.selected = Some(day);
        cx.emit(Action::Value(day.days()));
        if self.popup {
            cx.close();
        }
        cx.redraw();
    }

    fn title(&self) -> alloc::string::String {
        format!("{} {}", self.names.months[self.cursor.month() as usize - 1], self.cursor.year())
    }
}

impl Widget for Calendar {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let (pad, side) = (Self::pad(cx.env), cx.size(Size::CalendarDay));
        let (head, week) = Self::rows(cx.env);
        // room for six weeks, so that changing the month does not move things
        (7 * side + 2 * pad, head + week + 6 * side + 2 * pad)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn hoverable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.at_rest();
        if self.popup {
            cx.common(Common::Card(CardKind::Elevated), r, base);
        }
        let dim = cx.color(if base.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::TextDim });
        let text = cx.color(if base.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Text });
        let (pad, side) = (Self::pad(cx.env), cx.size(Size::CalendarDay));
        let (head, week) = Self::rows(cx.env);
        let [previous, next] = self.step_rects(cx.env, r);
        for (q, hit, icon) in [(previous, Hit::Previous, Icon::Left), (next, Hit::Next, Icon::Right)] {
            let st = self.track.state(cx.state, base, hit);
            let part = Common::IconButton(IconButtonKind::Standard);
            cx.common(part, q, st);
            let color = cx.label(part, st);
            let glyph = cx.size(Size::Icon);
            draw_icon(cx.target, icon, q, glyph, color, false);
        }
        cx.text(TextRole::Strong, &self.title(), [previous[2], previous[1], next[0], previous[3]], Align::Centre, text);
        let left = r[0] + (r[2] - r[0] - 7 * side) / 2;
        for i in 0..7 {
            let x = left + i * side;
            let name = self.names.weekdays[((self.first + i as u32) % 7) as usize];
            cx.text(TextRole::Small, name, [x, r[1] + pad + head, x + side, r[1] + pad + head + week], Align::Centre, dim);
        }
        for (day, q) in self.cells(cx.env, r) {
            let st = base
                .when(!self.allowed(day), State::DISABLED)
                .when(self.selected == Some(day), State::SELECTED)
                .when(self.today == Some(day), State::DEFAULT)
                .when(cx.state.has(State::FOCUSED) && self.cursor == day, State::FOCUSED);
            let st = self.track.state(cx.state, st, Hit::Day(day));
            cx.common(Common::CalendarDay, q, st);
            cx.label_text(TextRole::Body, Common::CalendarDay, st, &format!("{}", day.day()), q, Align::Centre);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let targets = self.targets(cx.env, cx.rect);
        let at = |x, y| targets.iter().find(|(_, q)| shape::contains(*q, x, y)).map(|(hit, _)| *hit);
        if let Some(pointer) = self.track.pointer(cx, event, at) {
            match pointer {
                Pointer::Activate(Hit::Previous) => self.go(cx, self.cursor.add_months(-1)),
                Pointer::Activate(Hit::Next) => self.go(cx, self.cursor.add_months(1)),
                Pointer::Activate(Hit::Day(d)) => self.choose(cx, d),
                _ => {}
            }
            return true;
        }
        match event {
            // only in a popup: inline, the wheel belongs to the page around it
            Event::Wheel(dy) if self.popup && dy != 0 => {
                self.go(cx, self.cursor.add_months(dy.signum()));
                true
            }
            Event::Key(key, mods) => {
                let week = ((self.cursor.weekday() + 7 - self.first) % 7) as i32;
                let months = if mods.shift { 12 } else { 1 };
                let to = match key {
                    Key::Left => self.cursor.add_days(-1),
                    Key::Right => self.cursor.add_days(1),
                    Key::Up => self.cursor.add_days(-7),
                    Key::Down => self.cursor.add_days(7),
                    Key::Home => self.cursor.add_days(-week),
                    Key::End => self.cursor.add_days(6 - week),
                    Key::PageUp => self.cursor.add_months(-months),
                    Key::PageDown => self.cursor.add_months(months),
                    Key::Enter | Key::Space => {
                        self.choose(cx, self.cursor);
                        return true;
                    }
                    _ => return false,
                };
                self.go(cx, to);
                true
            }
            // items are numbered by day of the month
            Event::Item(i) => {
                if let Some(d) = Date::new(self.cursor.year(), self.cursor.month(), i as u32) {
                    self.choose(cx, d);
                }
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Grid, &self.title());
        a.active_item = Some(self.cursor.day() as usize);
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let month = self.names.months[self.cursor.month() as usize - 1];
        self.cells(env, r)
            .into_iter()
            .map(|(day, rect)| {
                let mut access = Access::new(Role::Button, &format!("{} {month} {}", day.day(), day.year()));
                access.selected = Some(self.selected == Some(day));
                access.disabled = !self.allowed(day);
                AccessItem { index: day.day() as usize, rect, access }
            })
            .collect()
    }
}
