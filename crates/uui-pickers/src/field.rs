// SPDX-License-Identifier: MPL-2.0

//! A date typed in a field or picked from a calendar (WAI-ARIA "date picker
//! combobox" pattern).

use alloc::string::String;

use uui_controls::Icon;
use uui_core::{Button as Pointer, *};
use uui_inputs::TextField;

use crate::{Calendar, CalendarNames, Date, DateFormat};

/// A text field for a date, with a button that opens a [`Calendar`].
///
/// Emits [`Action::Value`] with [`Date::days`] when a new date is taken: picked,
/// or typed and followed by Enter or by the focus leaving. Text that is not a
/// date in the limits stays, marked as an error. While typing it emits
/// [`Action::Edit`].
#[derive(Clone, Debug)]
pub struct DateField {
    field: TextField,
    format: DateFormat,
    value: Option<Date>,
    today: Date,
    min: Date,
    max: Date,
    first: u32,
    names: CalendarNames,
    open: bool,
}

impl DateField {
    /// An empty field; `today` is where the calendar starts, since there is no
    /// clock here.
    pub fn new(label: &str, today: Date) -> DateField {
        let format = DateFormat::default();
        DateField {
            field: TextField::new(label).drop_down().trailing(Icon::Calendar, "").placeholder(&format.pattern()),
            format,
            value: None,
            today,
            min: Date::MIN,
            max: Date::MAX,
            first: 0,
            names: CalendarNames::ENGLISH,
            open: false,
        }
    }

    /// How dates are written; also the placeholder.
    pub fn format(mut self, format: DateFormat) -> DateField {
        self.format = format;
        self.field = self.field.placeholder(&format.pattern());
        self.set_date(self.value);
        self
    }

    /// Starting date.
    pub fn date(mut self, date: Date) -> DateField {
        self.set_date(Some(date));
        self
    }

    /// Dates outside are refused.
    pub fn limits(mut self, min: Date, max: Date) -> DateField {
        self.min = min;
        self.max = max.max(min);
        self
    }

    /// First column of the calendar: 0 is Monday, 6 is Sunday.
    pub fn first_weekday(mut self, day: u32) -> DateField {
        self.first = day % 7;
        self
    }

    /// Names shown by the calendar.
    pub fn names(mut self, names: CalendarNames) -> DateField {
        self.names = names;
        self
    }

    /// A line below the field.
    pub fn helper(mut self, text: &str) -> DateField {
        self.field.set_helper(text);
        self
    }

    /// What a screen reader says in place of the label: for a field whose
    /// visible name is elsewhere.
    pub fn named(mut self, name: &str) -> DateField {
        self.field = self.field.named(name);
        self
    }

    /// It has to be filled. Assistive technology is told; the label says it to
    /// the others, in the way of the app.
    pub fn required(mut self) -> DateField {
        self.field = self.field.required();
        self
    }

    /// Width it asks for.
    pub fn width(mut self, px: i32) -> DateField {
        self.field = self.field.width(px);
        self
    }

    /// The date taken.
    pub fn current(&self) -> Option<Date> {
        self.value
    }

    /// The text in the field.
    pub fn value(&self) -> &str {
        self.field.value()
    }

    /// The error shown, when the text is not an accepted date.
    pub fn error(&self) -> Option<&str> {
        self.field.error()
    }

    /// Changes the date, or clears the field.
    pub fn set_date(&mut self, date: Option<Date>) {
        self.value = date;
        let text = date.map_or_else(String::new, |d| self.format.write(d));
        self.field.set_text(&text);
        self.field.set_error(None);
    }

    /// The calendar is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn take(&mut self, cx: &mut EventCx<'_>, date: Date) {
        let changed = self.value != Some(date);
        self.set_date(Some(date));
        if changed {
            cx.emit(Action::Value(date.days()));
        }
        cx.relayout();
    }

    /// Takes what is typed.
    fn commit(&mut self, cx: &mut EventCx<'_>) {
        if self.field.value().trim().is_empty() {
            self.value = None;
            self.field.set_error(None);
            cx.relayout();
            return;
        }
        match self.format.read(self.field.value()) {
            Some(d) if d >= self.min && d <= self.max => self.take(cx, d),
            found => {
                self.value = None;
                let words = &cx.env.words;
                self.field.set_error(Some(if found.is_some() { &words.date_out_of_range } else { &words.not_a_date }));
                cx.relayout();
            }
        }
    }

    fn show(&mut self, cx: &mut EventCx<'_>) {
        let typed = self.format.read(self.field.value());
        let calendar = Calendar::new(typed.unwrap_or(self.today))
            .selected(typed)
            .today(self.today)
            .limits(self.min, self.max)
            .first_weekday(self.first)
            .names(self.names)
            .popup();
        let anchor = self.field.box_rect(cx.env, cx.rect);
        cx.open_with(PickerDialog(self.field.access().name), calendar, Layer { anchor: Anchor::Below { r: anchor, match_width: false }, modal: false, light: true, takes_focus: true });
        self.open = true;
        cx.redraw();
    }
}

/// The dialog around the calendar, with the name of the field; the calendar
/// draws the surface.
struct PickerDialog(String);

impl Widget for PickerDialog {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        cx.children().first().map_or((0, 0), |c| cx.child(*c, max))
    }

    /// That of the calendar, which fills it.
    fn surface(&self) -> Option<Part> {
        Some(Part::Common(Common::Card(CardKind::Elevated)))
    }

    fn access(&self) -> Access {
        Access::new(Role::Dialog, &self.0)
    }
}

impl Widget for DateField {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.field.measure(cx, max)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn cursor(&self, r: Rect, x: i32, y: i32) -> Cursor {
        self.field.cursor(r, x, y)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        self.field.paint(cx);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { x, y, button: Pointer::Main, .. } if self.field.hits_trailing(cx.env, cx.rect, x, y) => {
                if self.open {
                    cx.close_owned();
                    self.open = false;
                    cx.redraw();
                } else {
                    self.show(cx);
                }
                true
            }
            Event::Key(Key::Down, mods) if mods.alt => {
                self.show(cx);
                true
            }
            Event::Access(None, AccessAction::Expand) => {
                if !self.open {
                    self.show(cx);
                }
                true
            }
            Event::Access(None, AccessAction::Collapse) => {
                if self.open {
                    cx.close_owned();
                    self.open = false;
                    cx.redraw();
                }
                true
            }
            // pressing it is to write in it; the calendar is what it expands to
            Event::Item(_) => false,
            Event::Key(Key::Enter, _) => {
                self.commit(cx);
                false
            }
            Event::Layer(action) => {
                self.open = false;
                if let Action::Value(days) = action {
                    self.take(cx, Date::from_days(days));
                }
                cx.redraw();
                true
            }
            Event::Focus(on) => {
                // the calendar takes the focus: what is typed is not final yet
                if !on && !self.open {
                    self.commit(cx);
                }
                self.field.event(cx, event)
            }
            _ => self.field.event(cx, event),
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        self.field.paste(cx, text);
    }

    fn access(&self) -> Access {
        Access { role: Role::ComboBox, expanded: Some(self.open), popup: Some(Popup::Dialog), ..self.field.access() }
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        self.field.access_text(env, r)
    }
}
