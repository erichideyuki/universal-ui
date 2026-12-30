// SPDX-License-Identifier: MPL-2.0

//! Select (WAI-ARIA "select-only combobox") and combo box ("editable combobox
//! with list autocomplete").

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Typed, starts_with};
use uui_controls::{Icon, ListItem, draw_icon};
use uui_core::{Button as Pointer, shape::{contains, inset}, *};
use uui_overlays::PopupList;

use crate::field::Frame;
use crate::text::{Reserve, TextField};

/// How far from the border of a field box its buttons are: the height the theme gives the drop button, in a list of the
/// theme's height, tells it.
pub(crate) fn button_inset(env: &Env) -> i32 {
    let line = env.stroke(1);
    env.preferred(Part::DropButton).map_or(line, |(_, h)| mid(0, env.size(Size::Select), h).clamp(line, env.px(4)))
}

/// The drop button at the end of a field box.
pub(crate) fn drop_rect(env: &Env, boxed: Rect) -> Rect {
    let width = env.preferred(Part::DropButton).map_or_else(|| env.size(Size::IconButtonWidth), |(w, _)| w);
    let r = inset(boxed, button_inset(env));
    [r[2] - width, r[1], r[2], r[3]]
}

fn paint_drop(cx: &mut Paint<'_>, boxed: Rect, state: State) {
    let q = drop_rect(cx.env, boxed);
    let state = state.without(State::FOCUSED.with(State::ERROR)).when(state.has(State::OPEN), State::PUSHED);
    if !cx.try_part(Part::DropButton, q, state) {
        let color = cx.color(ColorRole::TextDim);
        draw_icon(cx.target, Icon::Chevron, q, (q[3] - q[1]).min(q[2] - q[0]) / 2, color, false);
    }
}

/// A closed field that opens a list of options; one of them is the value.
///
/// Emits [`Action::Select`] with the index chosen.
#[derive(Clone, Debug)]
pub struct Select {
    frame: Frame,
    items: Vec<ListItem>,
    selected: Option<usize>,
    placeholder: String,
    open: bool,
    typed: Typed,
}

impl Select {
    /// With nothing chosen.
    pub fn new<T: Into<ListItem>>(label: &str, items: impl IntoIterator<Item = T>) -> Select {
        Select {
            frame: Frame { height: Size::Select, list: true, ..Frame::new(label) },
            items: items.into_iter().map(Into::into).collect(),
            selected: None,
            placeholder: String::new(),
            open: false,
            typed: Typed::default(),
        }
    }

    /// Starting choice.
    pub fn selected(mut self, i: usize) -> Select {
        self.set_selected(Some(i));
        self
    }

    /// Text shown with nothing chosen.
    pub fn placeholder(mut self, text: &str) -> Select {
        self.placeholder = text.into();
        self
    }

    /// A line below the field.
    pub fn helper(mut self, text: &str) -> Select {
        self.frame.helper = text.into();
        self
    }

    /// What a screen reader says in place of the label: for a field whose
    /// visible name is elsewhere.
    pub fn named(mut self, name: &str) -> Select {
        self.frame.name = name.into();
        self
    }

    /// It has to be filled. Assistive technology is told; the label says it to
    /// the others, in the way of the app.
    pub fn required(mut self) -> Select {
        self.frame.required = true;
        self
    }

    /// The look of the box.
    pub fn kind(mut self, kind: FieldKind) -> Select {
        self.frame.kind = kind;
        self
    }

    /// Width it asks for.
    pub fn width(mut self, px: i32) -> Select {
        self.frame.width = px;
        self
    }

    /// The choice.
    pub fn chosen(&self) -> Option<usize> {
        self.selected
    }

    /// Changes the choice.
    pub fn set_selected(&mut self, i: Option<usize>) {
        self.selected = i.filter(|i| *i < self.items.len());
    }

    /// Replaces the options; the choice is cleared.
    pub fn set_items<T: Into<ListItem>>(&mut self, items: impl IntoIterator<Item = T>) {
        self.items = items.into_iter().map(Into::into).collect();
        self.selected = None;
    }

    /// Sets or clears the error.
    pub fn set_error(&mut self, error: Option<&str>) {
        self.frame.error = error.map(Into::into);
    }

    /// The list is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    fn box_rect(&self, env: &Env, r: Rect) -> Rect {
        self.frame.boxes(env, r, self.frame.line_box(env)).boxed
    }

    fn show(&mut self, cx: &mut EventCx<'_>) {
        if self.items.is_empty() {
            return;
        }
        let first = self.items.iter().position(|i| i.enabled);
        let list = PopupList::new(self.items.clone()).selected(self.selected).active(self.selected.or(first)).named(self.frame.name());
        let boxed = self.box_rect(cx.env, cx.rect);
        let (list, layer) = if cx.env.style.list_opens_over() { list.over(cx.env, boxed) } else { (list, PopupList::layer(boxed, false)) };
        cx.open(list, layer);
        self.open = true;
        cx.redraw();
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if self.items.get(i).is_some_and(|o| o.enabled) && self.selected != Some(i) {
            self.selected = Some(i);
            cx.emit(Action::Select(i));
        }
        cx.redraw();
    }
}

impl Widget for Select {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let height = self.frame.line_box(cx.env);
        self.frame.measure(cx, max, height)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let b = self.frame.boxes(cx.env, cx.rect, self.frame.line_box(cx.env));
        let part = self.frame.part(None);
        // a theme that paints it as a button gives it the states of one
        let button = cx.env.style.draws(part);
        let state = if button {
            cx.state.when(self.frame.error.is_some(), State::ERROR).when(self.open, State::OPEN)
        } else {
            self.frame.state(cx.state, cx.focused).when(self.open, State::OPEN.with(State::FOCUSED))
        };
        let pad = cx.size(Size::FieldPad);
        let chosen = self.selected.map(|i| &self.items[i]);
        let raised = chosen.is_some() || cx.focused || self.open;
        self.frame.paint(cx, &b, state, raised, b.boxed[0] + pad);
        let mut area = self.frame.value_area(cx.env, &b);
        area[2] = drop_rect(cx.env, b.boxed)[0] - cx.px(2);
        match chosen {
            Some(item) => {
                let color = cx.label(part, state);
                if let Some(icon) = item.icon {
                    let side = cx.size(Size::Icon);
                    draw_icon(cx.target, icon, [area[0], area[1], area[0] + side, area[3]], side, color, false);
                    area[0] += side + cx.size(Size::Gap);
                }
                cx.text(TextRole::Body, &item.label, area, Align::Start, color);
            }
            None if !(b.inside && !raised) => {
                Frame::paint_hint(cx, &self.placeholder, area, if state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Placeholder });
            }
            None => {}
        }
        // the whole button answers to the pointer, not its arrow, which is only told of the open list where that moves it
        let nods = Change { animation: Animation::Shape, part: Part::DropButton, state: State::PUSHED, on: true };
        let told = if cx.env.style.moves(nods).is_some() { State::DISABLED.with(State::OPEN) } else { State::DISABLED };
        paint_drop(cx, b.boxed, if button { state.only(told) } else { state });
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { button: Pointer::Main, .. } | Event::Item(_) if self.open => {
                cx.close_owned();
                self.open = false;
                cx.redraw();
                true
            }
            Event::Down { button: Pointer::Main, .. } | Event::Key(Key::Enter | Key::Space | Key::Down | Key::Up, _) | Event::Item(_) => {
                self.show(cx);
                true
            }
            Event::Access(None, action @ (AccessAction::Expand | AccessAction::Collapse)) => {
                if action == AccessAction::Collapse && self.open {
                    cx.close_owned();
                    self.open = false;
                    cx.redraw();
                } else if action == AccessAction::Expand && !self.open {
                    self.show(cx);
                }
                self.open == (action == AccessAction::Expand)
            }
            // Space opened the list; the character is not a prefix
            Event::Text(' ') => true,
            Event::Text(c) => {
                let items = &self.items;
                let label = |i: usize| items[i].enabled.then_some(items[i].label.as_str());
                if let Some(i) = self.typed.find(cx.env.clock, c, self.selected, items.len(), label) {
                    self.choose(cx, i);
                }
                true
            }
            Event::Layer(action) => {
                self.open = false;
                if let Action::Select(i) = action {
                    self.choose(cx, i);
                }
                cx.redraw();
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let mut a = self.frame.access(Role::ComboBox);
        a.value = self.selected.map(|i| self.items[i].label.clone());
        a.placeholder = self.placeholder.clone();
        a.expanded = Some(self.open);
        a.popup = Some(Popup::List);
        a
    }
}

/// A text field with a list of suggestions, filtered by what is typed.
///
/// The focus stays in the field. Emits [`Action::Edit`] on typing and
/// [`Action::Select`] with the index of a chosen suggestion.
///
/// Escape closes the list. With it closed, it gives up what was typed since the last value, which comes back with an
/// [`Action::Edit`]; with nothing to give up it is not used here, and may close a dialog. A value is what the app put, a choice,
/// or what was typed when Enter was pressed or the focus left.
#[derive(Clone, Debug)]
pub struct ComboBox {
    field: TextField,
    /// The last value: what Escape goes back to from what is typed.
    taken: String,
    items: Vec<ListItem>,
    selected: Option<usize>,
    restricted: bool,
    open: bool,
    /// Indices of the suggestions in the open list.
    shown: Vec<usize>,
    /// Highlight, as a position in `shown`.
    active: Option<usize>,
}

impl ComboBox {
    /// An empty field.
    pub fn new<T: Into<ListItem>>(label: &str, items: impl IntoIterator<Item = T>) -> ComboBox {
        let mut field = TextField::new(label).drop_down();
        field.reserve = Reserve::Drop;
        ComboBox { field, taken: String::new(), items: items.into_iter().map(Into::into).collect(), selected: None, restricted: false, open: false, shown: Vec::new(), active: None }
    }

    /// Starting text, which need not be a suggestion.
    pub fn text(mut self, text: &str) -> ComboBox {
        self.set_text(text);
        self
    }

    /// Starting choice.
    pub fn selected(mut self, i: usize) -> ComboBox {
        self.set_selected(Some(i));
        self
    }

    /// Only suggestions are values: leaving the field puts the last one back.
    pub fn restricted(mut self) -> ComboBox {
        self.restricted = true;
        self
    }

    /// Text shown while it is empty.
    pub fn placeholder(mut self, text: &str) -> ComboBox {
        self.field = self.field.placeholder(text);
        self
    }

    /// What a screen reader says in place of the label: for a field whose
    /// visible name is elsewhere.
    pub fn named(mut self, name: &str) -> ComboBox {
        self.field.frame.name = name.into();
        self
    }

    /// It has to be filled. Assistive technology is told; the label says it to
    /// the others, in the way of the app.
    pub fn required(mut self) -> ComboBox {
        self.field.frame.required = true;
        self
    }

    /// Width it asks for.
    pub fn width(mut self, px: i32) -> ComboBox {
        self.field = self.field.width(px);
        self
    }

    /// The text in the field.
    pub fn value(&self) -> &str {
        self.field.value()
    }

    /// The suggestion the text is, when it is one.
    pub fn chosen(&self) -> Option<usize> {
        self.selected
    }

    /// Replaces the text.
    pub fn set_text(&mut self, text: &str) {
        self.field.set_text(text);
        self.taken = text.into();
        self.selected = self.items.iter().position(|i| i.label == text);
    }

    /// Chooses a suggestion, or clears the field.
    pub fn set_selected(&mut self, i: Option<usize>) {
        self.selected = i.filter(|i| *i < self.items.len());
        let text = self.selected.map_or_else(String::new, |i| self.items[i].label.clone());
        self.field.set_text(&text);
        self.taken = text;
    }

    /// The list is open.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Indices of the suggestions in the open list, and the highlighted one.
    pub fn suggestions(&self) -> (&[usize], Option<usize>) {
        if self.open { (&self.shown, self.active.map(|a| self.shown[a])) } else { (&[], None) }
    }

    fn close(&mut self, cx: &mut EventCx<'_>) {
        if self.open {
            cx.close_owned();
            self.open = false;
            self.active = None;
            cx.redraw();
        }
    }

    /// Opens the list, in place of the one that was open: other options.
    fn show(&mut self, cx: &mut EventCx<'_>) {
        cx.close_owned();
        self.open = !self.shown.is_empty();
        if self.open {
            let items: Vec<ListItem> = self.shown.iter().map(|i| self.items[*i].clone()).collect();
            let at = self.selected.and_then(|s| self.shown.iter().position(|i| *i == s));
            let list = PopupList::new(items).selected(at).active(self.active).passive().named(self.field.frame.name());
            cx.open(list, PopupList::layer(self.field.box_rect(cx.env, cx.rect), true));
        }
        cx.redraw();
    }

    /// Lists what matches `prefix`; everything with an empty one.
    fn filter(&mut self, prefix: &str) {
        self.shown = (0..self.items.len()).filter(|i| starts_with(&self.items[*i].label, prefix)).collect();
        self.active = None;
    }

    fn open_all(&mut self, cx: &mut EventCx<'_>, highlight: bool) {
        self.filter("");
        if highlight {
            let current = self.selected.and_then(|s| self.shown.iter().position(|i| *i == s));
            self.active = current.or_else(|| self.shown.iter().position(|i| self.items[*i].enabled));
        }
        self.show(cx);
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, position: usize) {
        if let Some(&i) = self.shown.get(position).filter(|i| self.items[**i].enabled) {
            self.set_selected(Some(i));
            cx.emit(Action::Select(i));
        }
    }

    /// After the text changed by typing, pasting or deleting.
    fn changed(&mut self, cx: &mut EventCx<'_>) {
        let text: String = self.field.value().into();
        self.selected = self.items.iter().position(|i| i.label == text);
        if text.is_empty() {
            self.close(cx);
            return;
        }
        self.filter(&text);
        self.show(cx);
    }

    fn leave(&mut self, cx: &mut EventCx<'_>) {
        self.close(cx);
        if self.restricted && self.selected.is_none() {
            let typed = self.field.value();
            let back = self.items.iter().position(|i| i.label.to_lowercase() == typed.to_lowercase());
            self.set_selected(back);
        }
        self.take();
    }

    /// What is typed is the value from now on.
    fn take(&mut self) {
        self.taken = self.value().into();
    }
}

impl Widget for ComboBox {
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
        let b = self.field.box_rect(cx.env, cx.rect);
        let state = self.field.frame.state(cx.state, cx.focused).when(self.open, State::OPEN).without(State::HOT);
        paint_drop(cx, b, state.when(cx.state.has(State::HOT), State::HOT));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { x, y, button: Pointer::Main, .. } if contains(drop_rect(cx.env, self.field.box_rect(cx.env, cx.rect)), x, y) => {
                if self.open {
                    self.close(cx);
                } else {
                    self.open_all(cx, false);
                }
                true
            }
            Event::Key(key @ (Key::Down | Key::Up), mods) => {
                if !self.open {
                    self.open_all(cx, !mods.alt);
                } else {
                    // the list tells which one it marked
                    cx.tell_owned(Event::Key(key, mods));
                }
                true
            }
            Event::Key(Key::Enter, _) if self.open => {
                if let Some(a) = self.active {
                    self.choose(cx, a);
                }
                self.close(cx);
                self.take();
                true
            }
            Event::Key(Key::Escape, _) if self.open => {
                self.close(cx);
                true
            }
            Event::Key(Key::Escape, _) if self.value() != self.taken => {
                let taken = self.taken.clone();
                self.set_text(&taken);
                cx.emit(Action::Edit);
                cx.redraw();
                true
            }
            Event::Key(Key::Enter, _) => {
                self.take();
                self.field.event(cx, event)
            }
            Event::Key(Key::Tab, _) => {
                self.close(cx);
                false
            }
            Event::Layer(Action::Value(position)) => {
                self.active = Some(position as usize);
                true
            }
            Event::Layer(action) => {
                self.open = false;
                if let Action::Select(position) = action {
                    self.choose(cx, position);
                }
                self.active = None;
                cx.redraw();
                true
            }
            Event::Focus(false) => {
                self.leave(cx);
                self.field.event(cx, event)
            }
            Event::Item(_) => {
                if self.open {
                    self.close(cx);
                } else {
                    self.open_all(cx, true);
                }
                true
            }
            Event::Access(None, AccessAction::Expand) => {
                if !self.open {
                    self.open_all(cx, true);
                }
                self.open
            }
            Event::Access(None, AccessAction::Collapse) => {
                self.close(cx);
                true
            }
            _ => {
                let before: String = self.field.value().into();
                let used = self.field.event(cx, event);
                if self.field.value() != before {
                    self.changed(cx);
                }
                used
            }
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        let before: String = self.field.value().into();
        self.field.paste(cx, text);
        if self.field.value() != before {
            self.changed(cx);
        }
    }

    fn access(&self) -> Access {
        Access { role: Role::ComboBox, expanded: Some(self.open), popup: Some(Popup::List), ..self.field.access() }
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        self.field.access_text(env, r)
    }
}
