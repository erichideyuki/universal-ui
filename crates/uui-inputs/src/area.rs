// SPDX-License-Identifier: MPL-2.0

//! A field with several lines (WAI-ARIA "textbox" with `aria-multiline`).

use alloc::string::String;
use alloc::vec::Vec;

use uui_core::shape::intersect;
use uui_core::{Button as Pointer, *};

use crate::edit::{Edited, Editor};
use crate::field::{Blink, Frame, Line, byte_at, x_of};

/// A multiline text field: lines wrap at spaces and it scrolls vertically.
///
/// Emits [`Action::Edit`] when the user changes the text. Enter makes a new
/// line; Tab moves the focus.
#[derive(Clone, Debug)]
pub struct TextArea {
    frame: Frame,
    editor: Editor,
    placeholder: String,
    rows: i32,
    read_only: bool,
    bar: ScrollBar,
    dragging: bool,
    blink: Blink,
    /// Column that Up and Down try to keep, in pixels.
    column: Option<i32>,
}

fn line_of(lines: &[(usize, usize)], at: usize) -> usize {
    lines.iter().rposition(|l| l.0 <= at).unwrap_or(0)
}

impl TextArea {
    /// An empty area of three lines.
    pub fn new(label: &str) -> TextArea {
        let mut editor = Editor::default();
        editor.multiline = true;
        TextArea {
            frame: Frame::new(label),
            editor,
            placeholder: String::new(),
            rows: 3,
            read_only: false,
            bar: ScrollBar::default(),
            dragging: false,
            blink: Blink::default(),
            column: None,
        }
    }

    /// Starting text.
    pub fn text(mut self, text: &str) -> TextArea {
        self.set_text(text);
        self
    }

    /// Lines it shows.
    pub fn rows(mut self, rows: i32) -> TextArea {
        self.rows = rows.max(1);
        self
    }

    /// Text shown while it is empty.
    pub fn placeholder(mut self, text: &str) -> TextArea {
        self.placeholder = text.into();
        self
    }

    /// A line below the field.
    pub fn helper(mut self, text: &str) -> TextArea {
        self.frame.helper = text.into();
        self
    }

    /// Selects and copies, never changes.
    pub fn read_only(mut self) -> TextArea {
        self.read_only = true;
        self
    }

    /// The look of the box.
    pub fn kind(mut self, kind: FieldKind) -> TextArea {
        self.frame.kind = kind;
        self
    }

    /// Width it asks for.
    pub fn width(mut self, px: i32) -> TextArea {
        self.frame.width = px;
        self
    }

    /// The text, with `\n` between lines.
    pub fn value(&self) -> &str {
        self.editor.text()
    }

    /// Replaces the text; the caret goes to the start.
    pub fn set_text(&mut self, text: &str) {
        self.editor.set("");
        self.editor.insert(text);
        self.editor.move_to(0, false);
        self.bar.scroll_to(0);
    }

    /// Sets or clears the error.
    pub fn set_error(&mut self, error: Option<&str>) {
        self.frame.error = error.map(Into::into);
    }

    /// Byte range of the selection.
    pub fn selection(&self) -> (usize, usize) {
        self.editor.selection()
    }

    fn box_height(&self, env: &Env) -> i32 {
        let floating = if self.frame.inside(env) && self.frame.kind == FieldKind::Filled { env.line(TextRole::Small) } else { 0 };
        self.rows * env.line(TextRole::Body) + 2 * env.style.size(Size::FieldPad) + floating
    }

    /// The area of the text, its wrapped lines and the height of one.
    fn layout(&self, env: &mut Env, r: Rect) -> (Rect, Vec<(usize, usize)>, i32) {
        let b = self.frame.boxes(env, r, self.box_height(env));
        let mut area = self.frame.value_area(env, &b);
        let pad = env.style.size(Size::FieldPad);
        area[1] += pad;
        area[3] -= pad;
        // the bar's room is always kept, so that the wrap does not jump
        area[2] -= env.style.size(Size::ScrollBar);
        let lines = env.wrap(TextRole::Body, self.editor.text(), area[2] - area[0]);
        (area, lines, env.line(TextRole::Body))
    }

    /// The view the scroll bar works in: the box, inside its border.
    fn view(&self, env: &Env, r: Rect) -> Rect {
        let b = self.frame.boxes(env, r, self.box_height(env)).boxed;
        [b[0] + 1, b[1] + 1, b[2] - 1, b[3] - 1]
    }

    /// Height of the content as the bar sees it, the padding included.
    fn content(&self, view: Rect, area: Rect, lines: usize, height: i32) -> i32 {
        lines as i32 * height + (view[3] - view[1]) - (area[3] - area[1])
    }

    fn position_at(&self, env: &mut Env, r: Rect, x: i32, y: i32) -> usize {
        let (area, lines, height) = self.layout(env, r);
        let view = self.view(env, r);
        let offset = self.bar.offset(view, self.content(view, area, lines.len(), height));
        let i = (y - area[1] + offset).div_euclid(height).clamp(0, lines.len() as i32 - 1) as usize;
        let (a, b) = lines[i];
        self.on_line(&lines, i, a + byte_at(env, &self.editor.text()[a..b], x - area[0]))
    }

    /// The end of a wrapped line is also the start of the next one: the caret
    /// stays on line `i` one character before it.
    fn on_line(&self, lines: &[(usize, usize)], i: usize, at: usize) -> usize {
        let next = at > lines[i].0 && lines.get(i + 1).is_some_and(|n| n.0 == at);
        if next { self.editor.prev(at) } else { at }
    }

    fn done(&mut self, cx: &mut EventCx<'_>, edited: Edited) {
        if edited == Edited::Changed {
            cx.emit(Action::Edit);
        }
        let (area, lines, height) = self.layout(cx.env, cx.rect);
        let view = self.view(cx.env, cx.rect);
        let content = self.content(view, area, lines.len(), height);
        let top = line_of(&lines, self.editor.caret()) as i32 * height;
        self.bar.show(view, content, top, top + height + (view[3] - view[1]) - (area[3] - area[1]));
        self.blink.restart(cx);
    }

    /// Moves `by` lines, keeping the column.
    fn move_lines(&mut self, env: &mut Env, r: Rect, by: i32, extend: bool) {
        let (_, lines, _) = self.layout(env, r);
        let at = line_of(&lines, self.editor.caret());
        let (a, _) = lines[at];
        let column = self.column.unwrap_or_else(|| x_of(env, &self.editor.text()[a..], self.editor.caret() - a));
        let to = at as i32 + by;
        let position = if to < 0 {
            0
        } else if to >= lines.len() as i32 {
            self.editor.text().len()
        } else {
            let (a, b) = lines[to as usize];
            self.on_line(&lines, to as usize, a + byte_at(env, &self.editor.text()[a..b], column))
        };
        self.editor.move_to(position, extend);
        self.column = Some(column);
    }

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods) -> bool {
        let command = mods.ctrl || mods.meta;
        let page = self.rows.max(1);
        match key {
            Key::Up | Key::Down | Key::PageUp | Key::PageDown => {
                let by = match key {
                    Key::Up => -1,
                    Key::Down => 1,
                    Key::PageUp => -page,
                    _ => page,
                };
                self.move_lines(cx.env, cx.rect, by, mods.shift);
                self.done(cx, Edited::Moved);
                return true;
            }
            _ => self.column = None,
        }
        match key {
            Key::Home | Key::End if !command => {
                let (_, lines, _) = self.layout(cx.env, cx.rect);
                let at = line_of(&lines, self.editor.caret());
                let (a, b) = lines[at];
                let to = if key == Key::Home { a } else { self.on_line(&lines, at, b) };
                self.editor.move_to(to, mods.shift);
                self.done(cx, Edited::Moved);
                true
            }
            Key::Enter if !command => {
                let edited = if !self.read_only && self.editor.insert("\n") { Edited::Changed } else { Edited::Moved };
                self.done(cx, edited);
                true
            }
            _ => match self.editor.key(cx, key, mods, self.read_only, false) {
                Some(edited) => {
                    self.done(cx, edited);
                    true
                }
                None => false,
            },
        }
    }
}

impl Widget for TextArea {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        self.frame.measure(cx.env, max, self.box_height(cx.env))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn cursor(&self, _: Rect, _: i32, _: i32) -> Cursor {
        Cursor::Text
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let b = self.frame.boxes(cx.env, r, self.box_height(cx.env));
        let state = self.frame.state(cx.state, cx.focused);
        let empty = self.editor.text().is_empty();
        let pad = cx.size(Size::FieldPad);
        let raised = cx.focused || !empty;
        self.frame.paint(cx, &b, state, raised, b.boxed[0] + pad);
        let (area, lines, height) = self.layout(cx.env, r);
        let view = self.view(cx.env, r);
        let content = self.content(view, area, lines.len(), height);
        let offset = self.bar.offset(view, content);
        let color = cx.label(Common::Field { kind: self.frame.kind, notch: None }, state);
        let old = cx.target.clip();
        // a descender of the last line goes into the padding
        cx.target.set_clip(intersect(old, [area[0], area[1], area[2], view[3]]));
        let resting = b.inside && !raised;
        if empty && !resting && !self.placeholder.is_empty() {
            let hint = cx.color(ColorRole::Placeholder);
            cx.text(TextRole::Body, &self.placeholder, [area[0], area[1], area[2], area[1] + height], Align::Start, hint);
        }
        let caret_line = line_of(&lines, self.editor.caret());
        let (from, to) = self.editor.selection();
        for (i, &(a, z)) in lines.iter().enumerate() {
            let y = area[1] + i as i32 * height - offset;
            if y + height <= area[1] || y >= area[3] || resting {
                continue;
            }
            let caret = (i == caret_line && cx.focused && self.blink.shown() && !state.has(State::DISABLED)).then(|| self.editor.caret().min(z) - a);
            let selection = if cx.focused { (from.clamp(a, z) - a, to.clamp(a, z) - a) } else { (0, 0) };
            let row = [area[0], y, area[2], y + height];
            Line { text: &self.editor.text()[a..z], area: row, scroll: 0, selection, caret, color }.paint(cx);
        }
        cx.target.set_clip(old);
        self.bar.paint(cx, view, content);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if matches!(event, Event::Wheel(_) | Event::Down { .. } | Event::Move { .. } | Event::Up { .. }) && !self.dragging {
            let (area, lines, height) = self.layout(cx.env, cx.rect);
            let view = self.view(cx.env, cx.rect);
            let content = self.content(view, area, lines.len(), height);
            if let Some(used) = self.bar.event(cx.env, view, content, event) {
                cx.redraw();
                return used;
            }
        }
        match event {
            Event::Down { x, y, count, button: Pointer::Main, mods } => {
                self.column = None;
                let at = self.position_at(cx.env, cx.rect, x, y);
                self.dragging = self.editor.press(at, count, mods.shift, false);
                self.done(cx, Edited::Moved);
                true
            }
            Event::Move { x, y } if self.dragging => {
                let at = self.position_at(cx.env, cx.rect, x, y);
                self.editor.move_to(at, true);
                self.done(cx, Edited::Moved);
                true
            }
            Event::Up { .. } => {
                self.dragging = false;
                true
            }
            Event::Key(key, mods) => self.key(cx, key, mods),
            Event::Text(c) => {
                self.column = None;
                let edited = if !self.read_only && self.editor.insert(c.encode_utf8(&mut [0; 4])) { Edited::Changed } else { Edited::Moved };
                self.done(cx, edited);
                true
            }
            Event::Focus(on) => {
                if on {
                    self.blink.restart(cx);
                } else {
                    self.blink.stop();
                    self.dragging = false;
                    cx.redraw();
                }
                true
            }
            Event::Tick => {
                self.blink.tick(cx);
                true
            }
            _ => false,
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        if !self.read_only && self.editor.insert(text) {
            self.done(cx, Edited::Changed);
        }
    }

    fn access(&self) -> Access {
        let mut a = Access::new(Role::TextField, &self.frame.name());
        if self.frame.label.is_empty() {
            a.name = self.placeholder.clone();
        }
        a.value = Some(self.value().into());
        a
    }
}
