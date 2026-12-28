// SPDX-License-Identifier: MPL-2.0

//! What opens from a header to choose among the values of its column: a field that looks for some, the values with a box each, and two buttons.

use alloc::collections::BTreeSet;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use uui_controls::items::Rows;
use uui_core::shape::{centred, inset, intersect, is_empty};
use uui_core::*;
use uui_inputs::SearchField;
use uui_lists::rows::{border, dim, frame_clips, highlight, paint_frame, row_pad, row_state, target};

/// Commands of the buttons.
pub(crate) const TAKE: u32 = 1;
pub(crate) const LEAVE: u32 = 2;
/// Most values with a line; the others are found by a text (our choice).
pub(crate) const LINES: usize = 1_000;
/// Rows in the height it asks for, and its width, in logical pixels (our choices).
const SEEN: i32 = 9;
const WIDTH: i32 = 250;

/// Which ones have the box ticked: all or none, but for these.
#[derive(Clone, Debug, Default)]
pub(crate) struct Ticks {
    pub on: bool,
    pub turned: BTreeSet<u32>,
}

impl Ticks {
    pub fn all() -> Ticks {
        Ticks { on: true, turned: BTreeSet::new() }
    }
    pub fn has(&self, value: u32) -> bool {
        self.on != self.turned.contains(&value)
    }
    fn turn(&mut self, value: u32) {
        if !self.turned.remove(&value) {
            self.turned.insert(value);
        }
    }
    /// All of so many, none, or some.
    fn state(&self, count: usize) -> Checked {
        match self.turned.len() {
            0 => self.on.into(),
            n if n == count => (!self.on).into(),
            _ => Checked::Mixed,
        }
    }
}

/// A value with a line.
#[derive(Clone, Debug)]
pub(crate) struct Entry {
    pub value: u32,
    pub label: String,
    pub count: String,
}

/// What the grid and the parts of the list share.
#[derive(Debug, Default)]
pub(crate) struct Choices {
    /// What was typed.
    pub text: String,
    /// The values are not known yet.
    pub loading: bool,
    /// How many there are, or how many were found.
    pub count: usize,
    pub entries: Vec<Entry>,
    /// Of all the values, and of those that were found, which start all ticked.
    pub ticks: Ticks,
    pub found: Option<Ticks>,
}

pub(crate) type Shared = Rc<RefCell<Choices>>;

impl Choices {
    /// Those that count now: while something is looked for, only what was found.
    pub fn now(&self) -> &Ticks {
        self.found.as_ref().unwrap_or(&self.ticks)
    }
    fn now_mut(&mut self) -> &mut Ticks {
        self.found.as_mut().unwrap_or(&mut self.ticks)
    }
    fn state(&self) -> Checked {
        if self.count == 0 { Checked::Off } else { self.now().state(self.count) }
    }
    /// All of them, the values, and one that says that there are more.
    fn lines(&self) -> usize {
        if self.count == 0 { 0 } else { 1 + self.entries.len() + usize::from(self.count > self.entries.len()) }
    }
    fn press(&mut self, line: usize) {
        if line == 0 {
            let on = self.state() != Checked::On;
            *self.now_mut() = Ticks { on, turned: BTreeSet::new() };
        } else if let Some(value) = self.entries.get(line - 1).map(|e| e.value) {
            self.now_mut().turn(value);
        }
    }
}

/// The surface with the parts one below the other.
pub(crate) struct ValueDialog(pub String);

impl ValueDialog {
    /// Under the header.
    pub fn layer(r: Rect) -> Layer {
        Layer { anchor: Anchor::Below { r, match_width: false }, modal: false, light: true, takes_focus: true }
    }
}

impl Widget for ValueDialog {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (pad, gap) = (cx.size(Size::CardPad), cx.size(Size::Gap));
        let wide = (cx.px(WIDTH) + 2 * pad).min(max.0);
        let kids = cx.children().to_vec();
        let highs: Vec<Extent> = kids.iter().map(|k| cx.child(*k, (wide - 2 * pad, UNBOUNDED))).collect();
        // the buttons are side by side
        let (parts, buttons) = highs.split_at(highs.len().min(2));
        let high = parts.iter().map(|e| e.1 + gap).sum::<i32>() + buttons.iter().map(|e| e.1).max().unwrap_or(0) + 2 * pad;
        let least = buttons.iter().map(|e| e.0 + gap).sum::<i32>() - gap + 2 * pad;
        (wide.max(least).min(max.0), high.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let (gap, inner) = (cx.env.size(Size::Gap), inset(r, cx.env.size(Size::CardPad)));
        let kids: Vec<(NodeId, Extent)> = cx.kids().collect::<Vec<_>>().into_iter().map(|k| (k, cx.child(k, (inner[2] - inner[0], UNBOUNDED)))).collect();
        let [search, list, buttons @ ..] = &kids[..] else { return };
        let foot = inner[3] - buttons.iter().map(|b| b.1.1).max().unwrap_or(0);
        let under = (inner[1] + search.1.1).min(foot);
        cx.place(search.0, [inner[0], inner[1], inner[2], under]);
        cx.place(list.0, [inner[0], (under + gap).min(foot), inner[2], (foot - gap).max(under + gap).min(foot)]);
        let mut x = inner[2] - buttons.iter().map(|b| b.1.0 + gap).sum::<i32>() + gap;
        for (id, (w, h)) in buttons {
            cx.place(*id, [x, foot, x + w, foot + h]);
            x += w + gap;
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, st) = (cx.rect, cx.state.only(State::ACTIVE));
        cx.common(Common::Card(CardKind::Elevated), r, st);
    }

    fn surface(&self) -> Option<Part> {
        Some(Part::Common(Common::Card(CardKind::Elevated)))
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        // the grid has other values for the list
        if event == Event::Tick {
            cx.redraw();
        }
        event == Event::Tick
    }

    fn access(&self) -> Access {
        Access::new(Role::Dialog, &self.0)
    }
}

/// The field, which shares what is typed in it.
pub(crate) struct Looked(pub SearchField, pub Shared);

impl Looked {
    fn share(&self) {
        self.1.borrow_mut().text = self.0.value().into();
    }
}

impl Widget for Looked {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        (max.0, self.0.measure(cx, max).1)
    }
    fn focusable(&self) -> bool {
        true
    }
    fn cursor(&self, r: Rect, x: i32, y: i32) -> Cursor {
        self.0.cursor(r, x, y)
    }
    fn paint(&self, cx: &mut Paint<'_>) {
        self.0.paint(cx);
    }
    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if let Event::Key(Key::Enter, _) = event {
            cx.emit(Action::Command(TAKE));
            cx.close();
            return true;
        }
        let used = self.0.event(cx, event);
        self.share();
        used
    }
    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        self.0.paste(cx, text);
        self.share();
    }
    fn access(&self) -> Access {
        self.0.access()
    }
    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.0.access_items(env, r)
    }
    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        self.0.access_text(env, r)
    }
}

/// The values, with a box each; the first line is for all of them.
pub(crate) struct Values {
    name: String,
    shared: Shared,
    bar: ScrollBar,
    active: usize,
    hot: Option<usize>,
}

impl Values {
    pub fn new(name: &str, shared: Shared) -> Values {
        Values { name: name.into(), shared, bar: ScrollBar::default(), active: 0, hot: None }
    }

    fn row_height(env: &Env) -> i32 {
        env.row(Size::TableRow, TextRole::Body).max(env.size(Size::Check) + env.px(4))
    }

    fn rows(&self, env: &Env, r: Rect) -> Rows {
        Rows::new(env, &self.bar, inset(r, border(env, true)), Values::row_height(env), self.shared.borrow().lines(), row_pad(env, true))
    }

    /// The line of the keyboard; there may be fewer than there were.
    fn active(&self) -> usize {
        self.active.min(self.shared.borrow().lines().saturating_sub(1))
    }

    fn go(&mut self, cx: &mut EventCx<'_>, line: usize) {
        self.active = line;
        let rows = self.rows(cx.env, cx.rect);
        rows.reveal(&mut self.bar, line);
        cx.redraw();
    }

    fn press(&mut self, cx: &mut EventCx<'_>, line: usize) {
        self.shared.borrow_mut().press(line);
        self.go(cx, line);
    }

    /// The words of a line, how many rows are in it, and its box.
    fn told(env: &Env, all: &Choices, line: usize) -> (String, String, Option<Checked>) {
        match line.checked_sub(1).map(|i| all.entries.get(i)) {
            None => (env.words.select_all.clone(), String::new(), Some(all.state())),
            Some(Some(e)) => (e.label.clone(), e.count.clone(), Some(all.now().has(e.value).into())),
            Some(None) => (alloc::format!("+ {}", all.count - all.entries.len()), String::new(), None),
        }
    }

    fn paint_rows(&self, cx: &mut Paint<'_>, inner: Rect) {
        let clip = cx.target.clip();
        let (rows, all) = (self.rows(cx.env, cx.rect), self.shared.borrow());
        if all.loading {
            let (words, ink) = (cx.env.words.loading.clone(), cx.color(ColorRole::TextDim));
            cx.target.set_clip(intersect(clip, inner));
            cx.text(TextRole::Body, &*words, inner, Align::Centre, ink);
            return cx.target.set_clip(clip);
        }
        cx.target.set_clip(intersect(clip, rows.area()));
        let (side, pad, gap) = (cx.size(Size::Check), cx.size(Size::RowPad), cx.size(Size::Gap));
        for line in rows.painted(cx.target.clip()) {
            let q = highlight(cx.env, rows.rect(line));
            let (label, count, on) = Values::told(cx.env, &all, line);
            let st = row_state(cx, false, self.hot == Some(line) && on.is_some(), self.active() == line, true);
            cx.common(Common::ListRow, q, st);
            let (ink, dimmed) = (cx.label(Common::ListRow, st), dim(cx, Common::ListRow, st));
            let mark = centred([q[0] + pad, q[1], q[0] + pad + side, q[3]], side, side);
            if let Some(on) = on {
                let st = st.only(State::ACTIVE.with(State::HOT)).when(on == Checked::On, State::CHECKED).when(on == Checked::Mixed, State::MIXED);
                cx.part(Part::CheckBox, mark, st);
            }
            let end = q[2] - pad;
            let wide = cx.env.width(TextRole::Body, &*count);
            cx.text(TextRole::Body, &*count, [end - wide, q[1], end, q[3]], Align::End, dimmed);
            let ink = if on.is_some() { ink } else { dimmed };
            cx.text(TextRole::Body, &*label, [mark[2] + gap, q[1], (end - wide - gap).max(mark[2] + gap), q[3]], Align::Start, ink);
        }
        cx.target.set_clip(clip);
        self.bar.paint(cx, rows.view, rows.content());
    }
}

impl Widget for Values {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        // as high while the values are looked for as with them
        (max.0, SEEN * Values::row_height(cx.env) + 2 * (border(cx.env, true) + row_pad(cx.env, true)))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let inner = paint_frame(cx, true);
        let clips = frame_clips(cx, true, inner);
        cx.in_clips(&clips, |cx| self.paint_rows(cx, inner));
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let rows = self.rows(cx.env, cx.rect);
        let before = self.bar;
        self.bar.follow(cx, rows.view, rows.content(), event);
        if !matches!(event, Event::Key(..))
            && let Some(used) = self.bar.event(cx.env, rows.view, rows.content(), event)
        {
            if used {
                self.bar.jumped(cx, before.offset(rows.view, rows.content()), rows.view, rows.content(), rows.area());
            }
            return used;
        }
        // the line that says that there are more has no box
        let can = |line: usize| line <= self.shared.borrow().entries.len();
        match event {
            Event::Down { x, y, button: Button::Main, .. } => {
                if let Some(line) = rows.at(x, y).filter(|l| can(*l)) {
                    self.press(cx, line);
                }
                true
            }
            Event::Move { x, y } => {
                let hot = rows.at(x, y).filter(|_| cx.env.style.lights_rows());
                if self.hot != hot {
                    self.hot = hot;
                    cx.redraw();
                }
                true
            }
            Event::Leave => {
                if self.hot.take().is_some() {
                    cx.redraw();
                }
                true
            }
            Event::Key(Key::Enter, _) => {
                cx.emit(Action::Command(TAKE));
                cx.close();
                true
            }
            Event::Key(Key::Space, _) if rows.count > 0 => {
                let line = self.active();
                if can(line) {
                    self.press(cx, line);
                }
                true
            }
            Event::Key(key, _) => match target(key, Some(self.active()), rows.count, rows.page()) {
                Some(line) => {
                    self.go(cx, line);
                    true
                }
                None => false,
            },
            Event::Text(' ') => true,
            Event::Focus(_) => {
                cx.redraw();
                false
            }
            Event::Item(line) if line < rows.count && can(line) => {
                self.press(cx, line);
                true
            }
            Event::Access(Some(line), AccessAction::Focus | AccessAction::Reveal) if line < rows.count => {
                self.go(cx, line);
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        let some = self.shared.borrow().lines() > 0;
        Access { active_item: some.then(|| self.active()), multiselect: true, vertical: Some(true), ..Access::new(Role::List, &self.name) }
    }

    fn access_in(&self, env: &Env) -> Access {
        let description = if self.shared.borrow().loading { env.words.loading.clone() } else { String::new() };
        Access { description, ..self.access() }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (rows, all) = (self.rows(env, r).at_rest(), self.shared.borrow());
        rows.shown().map(|line| {
            let (label, count, on) = Values::told(env, &all, line);
            let position = Some((line as u32 + 1, rows.count as u32));
            let access = Access { checked: on, value: Some(count).filter(|c| !c.is_empty()), position, disabled: on.is_none(), ..Access::new(Role::ListItem, &label) };
            AccessItem { index: line, rect: intersect(rows.rect(line), rows.area()), depth: 0, access }
        }).filter(|i| !is_empty(i.rect)).collect()
    }
}
