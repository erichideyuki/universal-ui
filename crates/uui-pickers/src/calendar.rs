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

/// Where things are: the two buttons, and the days of the month shown in rows
/// of seven.
#[derive(Clone, Copy)]
struct Grid {
    steps: [Rect; 2],
    left: i32,
    top: i32,
    width: i32,
    height: i32,
    first: Date,
    /// Empty cells before the first day.
    lead: i32,
    days: i32,
    min: Date,
    max: Date,
}

impl Grid {
    /// Room of six weeks.
    fn area(self) -> Rect {
        [self.left, self.top, self.left + 7 * self.width, self.top + 6 * self.height]
    }

    /// The cell of a day, counted from 0.
    fn rect(self, day: i32) -> Rect {
        let slot = self.lead + day;
        let (x, y) = (self.left + slot % 7 * self.width, self.top + slot / 7 * self.height);
        [x, y, x + self.width, y + self.height]
    }

    fn days(self) -> impl Iterator<Item = (Date, Rect)> {
        (0..self.days).map(move |i| (self.first.add_days(i), self.rect(i)))
    }

    /// What can be pressed at a point.
    fn at(self, x: i32, y: i32) -> Option<Hit> {
        let inside = |q: Rect| shape::contains(q, x, y);
        match () {
            () if inside(self.steps[0]) => Some(Hit::Previous),
            () if inside(self.steps[1]) => Some(Hit::Next),
            () => self.days().find(|(d, q)| inside(*q) && (self.min..=self.max).contains(d)).map(|(d, _)| Hit::Day(d)),
        }
    }

    fn place(self, hit: Hit) -> Rect {
        match hit {
            Hit::Previous => self.steps[0],
            Hit::Next => self.steps[1],
            // the pointer may have been on a day of another month
            Hit::Day(d) => Some(d.days() - self.first.days()).filter(|i| (0..self.days).contains(i)).map_or([0; 4], |i| self.rect(i)),
        }
    }
}

/// Items other than the days, which have their number: the buttons, the title
/// between them, the row of the weekdays with its seven names, and the weeks.
mod item {
    pub const PREVIOUS: usize = 32;
    pub const TITLE: usize = 33;
    pub const NEXT: usize = 34;
    pub const WEEKDAYS: usize = 40;
    pub const WEEKS: usize = 50;
}

/// The numbers of the days, so that painting makes no text.
const NUMBERS: [&str; 31] = [
    "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11", "12", "13", "14", "15", "16", "17", "18", "19", "20", "21", "22", "23", "24", "25", "26", "27",
    "28", "29", "30", "31",
];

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
    /// The month shown before, and whether this one is later.
    turned: Option<(Date, bool)>,
}

/// The page that turns, for the tree that moves it.
const PAGE: u8 = 0;
const PAGE_OF: Part = Part::Common(Common::CalendarDay);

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
            turned: None,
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
        env.size(Size::Gap)
    }

    /// Heights of the title row and of the weekday row.
    fn rows(env: &Env) -> (i32, i32) {
        (env.size(Size::IconButton), env.line(TextRole::Small) + env.px(4))
    }

    fn step_rects(&self, env: &Env, r: Rect) -> [Rect; 2] {
        let (pad, w, h) = (Self::pad(env), env.size(Size::IconButtonWidth), env.size(Size::IconButton));
        let y = r[1] + pad;
        [[r[0] + pad, y, r[0] + pad + w, y + h], [r[2] - pad - w, y, r[2] - pad, y + h]]
    }

    fn grid(&self, env: &Env, r: Rect) -> Grid {
        self.grid_of(env, r, self.cursor)
    }

    /// That of the month of a day.
    fn grid_of(&self, env: &Env, r: Rect, day: Date) -> Grid {
        let (width, height) = (env.size(Size::CalendarDayWidth), env.size(Size::CalendarDay));
        let (head, week) = Self::rows(env);
        let (first, lead, days) = self.month_of(day);
        Grid {
            steps: self.step_rects(env, r),
            min: self.min,
            max: self.max,
            left: mid(r[0], r[2], 7 * width),
            top: r[1] + Self::pad(env) + head + week,
            width,
            height,
            first,
            lead,
            days,
        }
    }

    fn go(&mut self, cx: &mut EventCx<'_>, to: Date) {
        let (from, to) = (self.cursor, to.clamp(self.min, self.max));
        self.cursor = to;
        cx.redraw();
        if (from.year(), from.month()) != (to.year(), to.month()) {
            self.turned = Some((from, to > from));
            let area = self.grid(cx.env, cx.rect).area();
            cx.begin(PAGE, Animation::Scroll, PAGE_OF, to > from, None, area);
            cx.shifted(area);
        }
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

    /// First day of the month shown, the empty cells before it, and how many
    /// days it has.
    fn month(&self) -> (Date, i32, i32) {
        self.month_of(self.cursor)
    }

    fn month_of(&self, day: Date) -> (Date, i32, i32) {
        let first = Date::new(day.year(), day.month(), 1).unwrap_or(day);
        (first, ((first.weekday() + 7 - self.first) % 7) as i32, Date::length(first.year(), first.month()) as i32)
    }

    fn title(&self) -> alloc::string::String {
        format!("{} {}", self.names.months[self.cursor.month() as usize - 1], self.cursor.year())
    }
}

impl Calendar {
    /// The days of a month; the pointer marks them only when they stay where they are.
    fn paint_days(&self, cx: &mut Paint<'_>, grid: Grid, still: bool) {
        let base = cx.state.at_rest();
        let clip = shape::inset(cx.target.clip(), -cx.env.spill());
        for (day, q) in grid.days().filter(|(_, q)| !shape::is_empty(shape::intersect(clip, *q))) {
            let st = base
                .when(!self.allowed(day), State::DISABLED)
                .when(self.selected == Some(day), State::SELECTED)
                .when(self.today == Some(day), State::DEFAULT)
                .when(cx.state.has(State::FOCUSED) && self.cursor == day, State::FOCUSED);
            let st = if still { self.track.state(cx.state, st, Hit::Day(day)) } else { st };
            cx.common(Common::CalendarDay, q, st);
            cx.label_text(TextRole::Body, Common::CalendarDay, st, NUMBERS[day.day() as usize - 1], q, Align::Centre);
        }
    }
}

impl Widget for Calendar {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let pad = Self::pad(cx.env);
        let (head, week) = Self::rows(cx.env);
        // room for six weeks, so that changing the month does not move things
        (7 * cx.size(Size::CalendarDayWidth) + 2 * pad, head + week + 6 * cx.size(Size::CalendarDay) + 2 * pad)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn hoverable(&self) -> bool {
        true
    }

    fn surface(&self) -> Option<Part> {
        self.popup.then_some(Part::Common(Common::Card(CardKind::Elevated)))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.at_rest();
        if self.popup {
            cx.common(Common::Card(CardKind::Elevated), r, base);
        }
        let dim = cx.color(if base.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::TextDim });
        let text = cx.color(if base.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Text });
        // what a day or a button may paint around itself
        let clip = shape::inset(cx.target.clip(), -cx.env.spill());
        let seen = |q: Rect| !shape::is_empty(shape::intersect(clip, q));
        let grid = self.grid(cx.env, r);
        let week = Self::rows(cx.env).1;
        let [previous, next] = grid.steps;
        for (q, hit, icon) in [(previous, Hit::Previous, Icon::Left), (next, Hit::Next, Icon::Right)] {
            if !seen(q) {
                continue;
            }
            let st = self.track.state(cx.state, base, hit);
            let part = Common::IconButton(IconButtonKind::Standard);
            cx.common(part, q, st);
            let color = cx.label(part, st);
            let glyph = cx.size(Size::IconButtonIcon);
            draw_icon(cx.target, icon, q, glyph, color, false);
        }
        cx.text(TextRole::Strong, &self.title(), [previous[2], previous[1], next[0], previous[3]], Align::Centre, text);
        for i in 0..7 {
            let x = grid.left + i * grid.width;
            let q = [x, grid.top - week, x + grid.width, grid.top];
            if !seen(q) {
                continue;
            }
            let name = self.names.weekdays[((self.first + i as u32) % 7) as usize];
            cx.text(TextRole::Small, name, q, Align::Centre, dim);
        }
        let area = grid.area();
        if let Some((other, later)) = self.turned {
            let share = cx.shift(PAGE, Animation::Scroll, PAGE_OF, if later { ONE } else { 0 }, area);
            if share != if later { ONE } else { 0 } {
                // the page of the month before goes to the left of the other
                let (gone, wide) = (part_of(area[2] - area[0], share), area[2] - area[0]);
                let at = |first: bool| if first { -gone } else { wide - gone };
                let old = cx.target.clip();
                cx.target.set_clip(shape::intersect(old, area));
                let before = Grid { left: grid.left + at(later), ..self.grid_of(cx.env, r, other) };
                self.paint_days(cx, before, false);
                self.paint_days(cx, Grid { left: grid.left + at(!later), ..grid }, false);
                cx.target.set_clip(old);
                return;
            }
        }
        self.paint_days(cx, grid, true);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let grid = self.grid(cx.env, cx.rect);
        if let Some(pointer) = self.track.follow(cx, event, |x, y| grid.at(x, y), |hit| grid.place(hit)) {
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
            Event::Item(item::PREVIOUS) => {
                self.go(cx, self.cursor.add_months(-1));
                true
            }
            Event::Item(item::NEXT) => {
                self.go(cx, self.cursor.add_months(1));
                true
            }
            // the days are numbered by day of the month
            Event::Item(i) | Event::Access(Some(i), AccessAction::Focus) => {
                let day = Date::new(self.cursor.year(), self.cursor.month(), i as u32).filter(|d| self.allowed(*d));
                match (day, event) {
                    (Some(d), Event::Item(_)) => self.choose(cx, d),
                    (Some(d), _) => self.go(cx, d),
                    (None, _) => return false,
                }
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::Grid, &self.title());
        a.active_item = Some(self.cursor.day() as usize);
        let (_, lead, days) = self.month();
        a.cell = Some(((lead + days + 6) as u32 / 7, 7));
        a
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let grid = self.grid(env, r);
        let (week, words) = (Self::rows(env).1, &env.words);
        let [previous, next] = grid.steps;
        let put = |index, depth, rect, access| AccessItem { index, rect, depth, access };
        // told when the month changes: by a button, the day is not read again
        let title = Access { live: Some(Live::Polite), ..Access::new(Role::Text, &self.title()) };
        let mut out = alloc::vec![
            put(item::PREVIOUS, 0, previous, Access::new(Role::Button, &words.previous_month)),
            put(item::TITLE, 0, [previous[2], previous[1], next[0], previous[3]], title),
            put(item::NEXT, 0, next, Access::new(Role::Button, &words.next_month)),
        ];
        let row = |y: i32, height: i32| [grid.left, y, grid.left + 7 * grid.width, y + height];
        out.push(put(item::WEEKDAYS, 0, row(grid.top - week, week), Access::new(Role::Row, "")));
        for i in 0..7 {
            let x = grid.left + i * grid.width;
            let name = self.names.weekdays[((self.first + i as u32) % 7) as usize];
            let access = Access { cell: Some((0, i as u32 + 1)), ..Access::new(Role::ColumnHeader, name) };
            out.push(put(item::WEEKDAYS + 1 + i as usize, 1, [x, grid.top - week, x + grid.width, grid.top], access));
        }
        let month = self.names.months[self.cursor.month() as usize - 1];
        for (day, rect) in grid.days() {
            let slot = grid.lead + day.day() as i32 - 1;
            let (line, column) = (slot / 7, slot % 7);
            if day.day() == 1 || column == 0 {
                out.push(put(item::WEEKS + line as usize, 0, row(grid.top + line * grid.height, grid.height), Access::new(Role::Row, "")));
            }
            let mut access = Access::new(Role::Cell, &format!("{} {month} {}", day.day(), day.year()));
            access.selected = Some(self.selected == Some(day));
            access.disabled = !self.allowed(day);
            access.cell = Some((line as u32 + 1, column as u32 + 1));
            if self.today == Some(day) {
                access.description = words.today.clone();
            }
            out.push(put(day.day() as usize, 1, rect, access));
        }
        out
    }
}
