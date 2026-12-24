// SPDX-License-Identifier: MPL-2.0

//! A field with several lines (WAI-ARIA "textbox" with `aria-multiline`).

use alloc::string::String;
use alloc::vec::Vec;

use uui_core::shape::{inset, intersect};
use uui_core::{Button as Pointer, *};

use crate::edit::{Edited, Editor};
use crate::field::{Blink, Frame, Line, access_line, byte_at, caret_rect, x_of};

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

/// What the area shows, to paint again only what is different after an edit.
struct Look {
    text: String,
    lines: Vec<(usize, usize)>,
    selection: (usize, usize),
    caret: usize,
    offset: i32,
    /// Length of the content, which the bar shows.
    content: i32,
}

impl Look {
    /// What line `i` shows: its text, and the selection and the caret in it.
    fn line(&self, i: usize) -> Option<(&str, (usize, usize), Option<usize>)> {
        let &(a, z) = self.lines.get(i)?;
        let inside = |at: usize| at.clamp(a, z) - a;
        let caret = (i == line_of(&self.lines, self.caret)).then(|| inside(self.caret));
        Some((&self.text[a..z], (inside(self.selection.0), inside(self.selection.1)), caret))
    }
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

    /// What a screen reader says in place of the label: for a field whose
    /// visible name is elsewhere.
    pub fn named(mut self, name: &str) -> TextArea {
        self.frame.name = name.into();
        self
    }

    /// It has to be filled. Assistive technology is told; the label says it to
    /// the others, in the way of the app.
    pub fn required(mut self) -> TextArea {
        self.frame.required = true;
        self
    }

    /// Selects and copies, never changes.
    pub fn read_only(mut self) -> TextArea {
        self.read_only = true;
        self
    }

    /// Most characters it takes.
    pub fn max_length(mut self, chars: usize) -> TextArea {
        self.editor.max = Some(chars);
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

    /// Selects a byte range; the caret goes to `to`.
    pub fn select(&mut self, from: usize, to: usize) {
        self.editor.select(from, to);
        self.column = None;
    }

    fn box_height(&self, env: &Env) -> i32 {
        let floating = if self.frame.inside(env) && self.frame.kind == FieldKind::Filled { env.line(TextRole::Small) } else { 0 };
        self.rows * env.line(TextRole::Body) + 2 * env.size(Size::FieldPad) + floating
    }

    /// The area of the text, its wrapped lines and the height of one.
    fn layout(&self, env: &mut Env, r: Rect) -> (Rect, Vec<(usize, usize)>, i32) {
        let b = self.frame.boxes(env, r, self.box_height(env));
        let mut area = self.frame.value_area(env, &b);
        let pad = env.size(Size::FieldPad);
        area[1] += pad;
        area[3] -= pad;
        // the bar's room is always kept, so that the wrap does not jump
        area[2] -= env.size(Size::ScrollBar);
        let lines = env.wrap(TextRole::Body, self.editor.text(), area[2] - area[0]);
        (area, lines, env.line(TextRole::Body))
    }

    /// The view the scroll bar works in: the box, inside its border.
    fn view(&self, env: &Env, r: Rect) -> Rect {
        let b = self.frame.boxes(env, r, self.box_height(env)).boxed;
        self.frame.above_line(env, b, inset(b, env.stroke(1)))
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

    fn caret_rect(&self, env: &mut Env, r: Rect) -> Rect {
        let (area, lines, height) = self.layout(env, r);
        let view = self.view(env, r);
        let i = line_of(&lines, self.editor.caret());
        let (a, z) = lines[i];
        let y = area[1] + i as i32 * height - self.bar.offset(view, self.content(view, area, lines.len(), height));
        caret_rect(env, [area[0], y, area[2], y + height], 0, &self.editor.text()[a..z], self.editor.caret().min(z) - a)
    }

    /// The end of a wrapped line is also the start of the next one: the caret
    /// stays on line `i` one character before it.
    fn on_line(&self, lines: &[(usize, usize)], i: usize, at: usize) -> usize {
        let next = at > lines[i].0 && lines.get(i + 1).is_some_and(|n| n.0 == at);
        if next { self.editor.prev(at) } else { at }
    }

    /// What it shows now, the area of the text and the height of a line.
    fn look(&self, env: &mut Env, r: Rect) -> (Look, Rect, i32) {
        let (area, lines, height) = self.layout(env, r);
        let view = self.view(env, r);
        let content = self.content(view, area, lines.len(), height);
        let look = Look { text: self.editor.text().into(), lines, selection: self.editor.selection(), caret: self.editor.caret(), offset: self.bar.offset(view, content), content };
        (look, area, height)
    }

    /// The lines were scrolled from `was`: they go along with their pixels. What is in the padding below them does not, since a line that
    /// starts there is not shown.
    fn scrolled(&self, cx: &mut EventCx<'_>, was: i32, view: Rect, content: i32, area: Rect) {
        self.bar.jumped(cx, was, view, content, area);
        cx.redraw_in([area[0], area[3], area[2], view[3]]);
    }

    /// Does something with the text, then scrolls to the caret and asks for the
    /// paint of the lines that look different. True when it was for the area.
    fn edit(&mut self, cx: &mut EventCx<'_>, act: impl FnOnce(&mut TextArea, &mut EventCx<'_>) -> Option<Edited>) -> bool {
        let old = self.look(cx.env, cx.rect).0;
        let Some(edited) = act(self, cx) else { return false };
        if edited == Edited::Changed {
            cx.emit(Action::Edit);
        }
        let (mut new, area, height) = self.look(cx.env, cx.rect);
        let view = self.view(cx.env, cx.rect);
        let top = line_of(&new.lines, new.caret) as i32 * height;
        self.bar.show(view, new.content, top, top + height + (view[3] - view[1]) - (area[3] - area[1]));
        new.offset = self.bar.offset(view, new.content);
        self.blink.show(cx);
        if old.text.is_empty() != new.text.is_empty() {
            cx.redraw();
            return true;
        }
        if old.offset != new.offset {
            // what changed is told after it, where it is now
            self.scrolled(cx, old.offset, view, new.content, area);
        }
        let bar = |look: &Look| (look.content > view[3] - view[1]).then_some(look.content);
        if bar(&old) != bar(&new) {
            cx.redraw_in([view[2] - cx.size(Size::ScrollBar), view[1], view[2], view[3]]);
        }
        // the caret may have been in the dark half of its blink
        let caret = line_of(&new.lines, new.caret);
        let mut other = (0..old.lines.len().max(new.lines.len())).filter(|i| *i == caret || old.line(*i) != new.line(*i));
        let first = other.next().unwrap_or(caret);
        let last = other.next_back().unwrap_or(first);
        let row = |i: usize| area[1] + i as i32 * height - new.offset;
        // the letters may be higher than a line
        let (top, bottom) = cx.env.letters(TextRole::Body, [area[0], row(first), area[2], row(last + 1)]);
        cx.redraw_only(intersect([area[0], row(first).min(top) - height / 2, area[2], row(last + 1).max(bottom) + height / 2], view));
        true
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

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods) -> Option<Edited> {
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
                return Some(Edited::Moved);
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
                Some(Edited::Moved)
            }
            Key::Enter if !command => {
                // it is text here, and not a press
                cx.no_ink();
                Some(self.insert("\n"))
            }
            _ => self.editor.key(cx, key, mods, self.read_only, false),
        }
    }

    fn insert(&mut self, text: &str) -> Edited {
        if !self.read_only && self.editor.insert(text) { Edited::Changed } else { Edited::Moved }
    }
}

impl Widget for TextArea {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let height = self.box_height(cx.env);
        self.frame.measure(cx, max, height)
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
        cx.target.set_clip(intersect(old, [area[0], area[1], area[2], view[3]]));
        let resting = b.inside && !raised;
        if empty && !resting {
            Frame::paint_hint(cx, &self.placeholder, [area[0], area[1], area[2], area[1] + height], ColorRole::Placeholder);
        }
        let caret_line = line_of(&lines, self.editor.caret());
        let (from, to) = self.editor.selection();
        let shown = cx.target.clip();
        let paint = |cx: &mut Paint<'_>| for (i, &(a, z)) in lines.iter().enumerate() {
            let y = area[1] + i as i32 * height - offset;
            // letters may go a little over the lines beside theirs, also from out of the area: what a line
            // shows does not depend on where it is, or its pixels could not be moved
            if resting || y - height >= shown[3].min(area[3]) || y + 2 * height <= shown[1] {
                continue;
            }
            // a descender of the last line goes into the padding
            cx.target.set_clip(if y < area[3] { shown } else { intersect(shown, area) });
            let caret = (i == caret_line && cx.focused && self.blink.shown() && !state.has(State::DISABLED)).then(|| self.editor.caret().min(z) - a);
            let selection = if cx.focused { (from.clamp(a, z) - a, to.clamp(a, z) - a) } else { (0, 0) };
            let row = [area[0], y, area[2], y + height];
            Line { text: &self.editor.text()[a..z], area: row, scroll: 0, selection, caret, color, joined: true }.paint(cx);
        };
        cx.in_scroll(paint);
        cx.target.set_clip(old);
        self.bar.paint(cx, view, content);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if matches!(event, Event::Wheel(_) | Event::Down { .. } | Event::Move { .. } | Event::Up { .. } | Event::Leave) && !self.dragging {
            let (area, lines, height) = self.layout(cx.env, cx.rect);
            let view = self.view(cx.env, cx.rect);
            let content = self.content(view, area, lines.len(), height);
            self.bar.follow(cx, view, content, event);
            let was = self.bar.offset(view, content);
            if let Some(used) = self.bar.event(cx.env, view, content, event) {
                // a wheel at the limit moves nothing
                if used {
                    self.scrolled(cx, was, view, content, area);
                }
                return used;
            }
        }
        match event {
            Event::Down { x, y, count, button: Pointer::Main, mods } => {
                self.edit(cx, |area, cx| {
                    area.column = None;
                    let at = area.position_at(cx.env, cx.rect, x, y);
                    area.dragging = area.editor.press(at, count, mods.shift, false);
                    Some(Edited::Moved)
                })
            }
            Event::Move { x, y } if self.dragging => {
                self.edit(cx, |area, cx| {
                    let at = area.position_at(cx.env, cx.rect, x, y);
                    area.editor.move_to(at, true);
                    Some(Edited::Moved)
                })
            }
            Event::Up { .. } => {
                self.dragging = false;
                true
            }
            Event::Key(key, mods) => self.edit(cx, |area, cx| area.key(cx, key, mods)),
            Event::Text(c) => self.edit(cx, |area, _| {
                area.column = None;
                Some(area.insert(c.encode_utf8(&mut [0; 4])))
            }),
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
                let caret = self.caret_rect(cx.env, cx.rect);
                self.blink.tick(cx, caret);
                true
            }
            Event::Access(None, AccessAction::Select(anchor, caret)) => self.edit(cx, |area, _| {
                area.column = None;
                area.editor.select(anchor, caret);
                Some(Edited::Moved)
            }),
            _ => false,
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        self.edit(cx, |area, _| Some(area.insert(text)));
    }

    fn access(&self) -> Access {
        let a = self.frame.text_access(Role::TextField, self.value(), &self.placeholder);
        Access { read_only: self.read_only, multiline: true, ..a }
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        let (look, area, height) = self.look(env, r);
        let mut lines = Vec::with_capacity(look.lines.len());
        for (i, &(start, _)) in look.lines.iter().enumerate() {
            // a line goes up to the next one: the line break is its own
            let end = look.lines.get(i + 1).map_or(look.text.len(), |n| n.0);
            let top = area[1] + i as i32 * height - look.offset;
            lines.push(access_line(env, &look.text, (start, end), area[0], (top, top + height)));
        }
        let (from, to) = look.selection;
        Some(AccessText { anchor: if look.caret == from { to } else { from }, caret: look.caret, lines })
    }
}
