// SPDX-License-Identifier: MPL-2.0

//! A field with several lines (WAI-ARIA "textbox" with `aria-multiline`).

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_core::shape::{inset, intersect};
use uui_core::{Button as Pointer, *};

use crate::edit::{Edited, Editor, Place};
use crate::field::{Blink, Frame, Line};

/// A multiline text field: lines wrap at spaces and it scrolls vertically.
///
/// It is as high as its lines ([`TextArea::rows`]), whatever room there is. It takes the room when it is asked to: its share of
/// what is free with [`Ui::set_grow`] (in a row whose children are stretched, the height of the row too), or all of its container with [`TextArea::fill`].
///
/// Emits [`Action::Edit`] when the user changes the text. Enter makes a new
/// line; Tab moves the focus.
#[derive(Clone, Debug)]
pub struct TextArea {
    frame: Frame,
    editor: Editor,
    placeholder: String,
    rows: i32,
    fill: bool,
    /// It has a share of the free space, as of the last layout.
    grows: Cell<bool>,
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
    caret: Place,
    offset: i32,
    /// Length of the content, which the bar shows.
    content: i32,
}

impl Look {
    /// What line `i` shows: its text, and the selection and the caret in it.
    fn line(&self, i: usize) -> Option<(&str, (usize, usize), Option<Place>)> {
        let &(a, z) = self.lines.get(i)?;
        let inside = |at: usize| at.clamp(a, z) - a;
        let caret = (i == line_of(&self.lines, self.caret.0)).then(|| (inside(self.caret.0), self.caret.1));
        Some((&self.text[a..z], (inside(self.selection.0), inside(self.selection.1)), caret))
    }

    /// Line `i` goes on in the paragraph of the one before it.
    fn goes_on(&self, i: usize) -> bool {
        self.lines.get(i).is_some_and(|l| l.0 > 0 && !self.text[..l.0].ends_with('\n'))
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
            fill: false,
            grows: Cell::new(false),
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

    /// As wide and as high as its container, in the place of [`TextArea::rows`] and [`TextArea::width`]. Of a container where
    /// something else is, it takes all that is left when its turn comes: for something to be after it, give it a share with
    /// [`Ui::set_grow`] and not this. In what scrolls it is never less than its lines.
    pub fn fill(mut self) -> TextArea {
        self.fill = true;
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

    /// The direction every line is written in, where the first letter of each paragraph does not tell it. The side they
    /// are aligned to is that of the window.
    pub fn direction(mut self, direction: Direction) -> TextArea {
        self.editor.direction = direction;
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
        self.editor.forget();
        self.editor.move_to((0, true), false);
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

    /// Height of the box in `r`, before what the label and the helper take.
    fn box_in(&self, env: &Env, r: Rect) -> i32 {
        if self.fill || self.grows.get() { r[3] - r[1] } else { self.box_height(env) }
    }

    fn box_height(&self, env: &Env) -> i32 {
        let floating = if self.frame.inside(env) && self.frame.kind == FieldKind::Filled { env.line(TextRole::Small) } else { 0 };
        self.rows * env.line(TextRole::Body) + 2 * env.size(Size::FieldPad) + floating
    }

    /// The area of the text, its wrapped lines and the height of one.
    fn layout(&self, env: &mut Env, r: Rect) -> (Rect, Vec<(usize, usize)>, i32) {
        let b = self.frame.boxes(env, r, self.box_in(env, r));
        let mut area = self.frame.value_area(env, &b);
        let pad = env.size(Size::FieldPad);
        area[1] += pad;
        area[3] -= pad;
        // the bar's room is always kept, so that the wrap does not jump
        area[2] -= env.size(Size::ScrollBar);
        let lines = env.wrap(TextRole::Body, Run::from(self.editor.text()).direction(self.editor.direction), area[2] - area[0]);
        (area, lines, env.line(TextRole::Body))
    }

    /// The view the scroll bar works in: the box, inside its border.
    fn view(&self, env: &Env, r: Rect) -> Rect {
        let b = self.frame.boxes(env, r, self.box_in(env, r)).boxed;
        self.frame.above_line(env, b, inset(b, env.stroke(1)))
    }

    /// Height of the content as the bar sees it, the padding included.
    fn content(&self, view: Rect, area: Rect, lines: usize, height: i32) -> i32 {
        lines as i32 * height + (view[3] - view[1]) - (area[3] - area[1])
    }

    /// A line of the paragraph `p`, in the row of `area` that starts at `y`.
    fn line(&self, p: ParagraphSpan, line: (usize, usize), area: Rect, y: i32, height: i32) -> Line<'_> {
        let run = p.line(self.editor.text(), line).direction(self.editor.direction);
        Line { run, area: [area[0], y, area[2], y + height], scroll: 0, joined: true, hangs: true }
    }

    /// Line `i` of `lines`, alone.
    fn one_line(&self, lines: &[(usize, usize)], i: usize, area: Rect, y: i32, height: i32) -> Line<'_> {
        self.line(ParagraphSpan::at(self.editor.text(), lines[i].0), lines[i], area, y, height)
    }

    fn position_at(&self, env: &mut Env, r: Rect, x: i32, y: i32) -> Place {
        let (area, lines, height) = self.layout(env, r);
        let view = self.view(env, r);
        let offset = self.bar.offset(view, self.content(view, area, lines.len(), height));
        let i = (y - area[1] + offset).div_euclid(height).clamp(0, lines.len() as i32 - 1) as usize;
        self.on_line(env, &lines, i, area, x)
    }

    fn caret_rect(&self, env: &mut Env, r: Rect) -> Rect {
        let (area, lines, height) = self.layout(env, r);
        let view = self.view(env, r);
        let (caret, leading) = self.editor.place();
        let i = line_of(&lines, caret);
        let y = area[1] + i as i32 * height - self.bar.offset(view, self.content(view, area, lines.len(), height));
        self.one_line(&lines, i, area, y, height).caret_rect(env, (caret.min(lines[i].1) - lines[i].0, leading))
    }

    /// The place nearest to `x` in line `i`.
    fn on_line(&self, env: &mut Env, lines: &[(usize, usize)], i: usize, area: Rect, x: i32) -> Place {
        let (at, leading) = self.one_line(lines, i, area, 0, 0).place_at(env, x);
        self.within(lines, i, (lines[i].0 + at, leading))
    }

    /// The end of a wrapped line is also the start of the next one: the caret
    /// stays on line `i` one character before it.
    fn within(&self, lines: &[(usize, usize)], i: usize, (at, leading): Place) -> Place {
        let next = at > lines[i].0 && lines.get(i + 1).is_some_and(|n| n.0 == at);
        if next { (unit::prev(self.editor.text(), at), true) } else { (at, leading) }
    }

    /// What it shows now, the area of the text and the height of a line.
    fn look(&self, env: &mut Env, r: Rect) -> (Look, Rect, i32) {
        let (area, lines, height) = self.layout(env, r);
        let view = self.view(env, r);
        let content = self.content(view, area, lines.len(), height);
        let look = Look { text: self.editor.text().into(), lines, selection: self.editor.selection(), caret: self.editor.place(), offset: self.bar.offset(view, content), content };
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
        let top = line_of(&new.lines, new.caret.0) as i32 * height;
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
        let caret = line_of(&new.lines, new.caret.0);
        // the last spaces of a line push it once its paragraph ends there
        let pushed = |i: usize| cx.env.is_rtl() && old.goes_on(i + 1) != new.goes_on(i + 1);
        let mut other = (0..old.lines.len().max(new.lines.len())).filter(|i| *i == caret || old.line(*i) != new.line(*i) || pushed(*i));
        let mut first = other.next().unwrap_or(caret);
        let mut last = other.next_back().unwrap_or(first);
        let plain = |look: &Look| self.editor.direction.is_plain(&look.text);
        if old.text != new.text && !(plain(&old) && plain(&new)) {
            // a letter may turn over or join the other lines of its paragraph
            let goes_on = |i: usize| old.goes_on(i) || new.goes_on(i);
            while goes_on(first) {
                first -= 1;
            }
            while goes_on(last + 1) {
                last += 1;
            }
        }
        let row = |i: usize| area[1] + i as i32 * height - new.offset;
        // the letters may be higher than a line
        let (top, bottom) = cx.env.letters(TextRole::Body, [area[0], row(first), area[2], row(last + 1)]);
        cx.redraw_only(intersect([area[0], row(first).min(top) - height / 2, area[2], row(last + 1).max(bottom) + height / 2], view));
        true
    }

    /// Moves `by` lines, keeping the column.
    fn move_lines(&mut self, env: &mut Env, r: Rect, by: i32, extend: bool) {
        let (area, lines, _) = self.layout(env, r);
        let (caret, leading) = self.editor.place();
        let at = line_of(&lines, caret);
        let column = self.column.unwrap_or_else(|| self.one_line(&lines, at, area, 0, 0).caret_rect(env, (caret - lines[at].0, leading))[0]);
        let to = at as i32 + by;
        let position = if to < 0 {
            (0, true)
        } else if to >= lines.len() as i32 {
            (self.editor.text().len(), false)
        } else {
            self.on_line(env, &lines, to as usize, area, column)
        };
        self.editor.move_to(position, extend);
        self.column = Some(column);
    }

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods) -> Option<Edited> {
        let command = mods.ctrl || mods.meta;
        match key {
            Key::Up | Key::Down | Key::PageUp | Key::PageDown => {
                let page = if self.fill || self.grows.get() {
                    let (area, _, height) = self.layout(cx.env, cx.rect);
                    ((area[3] - area[1]) / height.max(1)).max(1)
                } else {
                    self.rows
                };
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
                let to = if key == Key::Home { (a, true) } else { self.within(&lines, at, (b, false)) };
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
        let (w, h) = self.frame.measure(cx, max, height);
        let whole = |own: i32, max: i32| if self.fill && max < UNBOUNDED { max } else { own };
        (whole(w, max.0), whole(h, max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, _: Rect) {
        self.grows.set(cx.own_grow() > 0);
    }

    fn focusable(&self) -> bool {
        true
    }

    fn cursor(&self, _: Rect, _: i32, _: i32) -> Cursor {
        Cursor::Text
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let b = self.frame.boxes(cx.env, r, self.box_in(cx.env, r));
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
        let mut paragraph = None;
        let paint = |cx: &mut Paint<'_>| for (i, &(a, z)) in lines.iter().enumerate() {
            let y = area[1] + i as i32 * height - offset;
            // letters may go a little over the lines beside theirs, also from out of the area: what a line
            // shows does not depend on where it is, or its pixels could not be moved
            if resting || y - height >= shown[3].min(area[3]) || y + 2 * height <= shown[1] {
                continue;
            }
            // a descender of the last line goes into the padding
            cx.target.set_clip(if y < area[3] { shown } else { intersect(shown, area) });
            let caret = (i == caret_line && cx.focused && self.blink.shown() && !state.has(State::DISABLED)).then(|| (self.editor.caret().min(z) - a, self.editor.place().1));
            let selection = if cx.focused { (from.clamp(a, z) - a, to.clamp(a, z) - a) } else { (0, 0) };
            // looked for only once
            let (p, hangs) = paragraph.filter(|(p, _): &(ParagraphSpan, bool)| a <= p.to).unwrap_or_else(|| {
                let p = ParagraphSpan::at(self.editor.text(), a);
                (p, cx.env.is_rtl() || !self.editor.direction.is_plain(&self.editor.text()[p.from..p.to]))
            });
            paragraph = Some((p, hangs));
            let mut line = self.line(p, (a, z), area, y, height);
            if !hangs {
                // the spaces go past the end, where nothing is
                (line.run, line.hangs) = (line.run.as_str().into(), false);
            }
            line.paint(cx, selection, caret, color);
        };
        cx.in_scroll(paint);
        cx.target.set_clip(old);
        self.bar.paint(cx, view, content);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if matches!(event, Event::Wheel(_) | Event::Down { .. } | Event::Move { .. } | Event::Up { .. } | Event::Leave | Event::Repeat { .. }) && !self.dragging {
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
        let mut p = ParagraphSpan::at(&look.text, 0);
        let (caret, leading) = look.caret;
        let mut x = 0;
        for (i, &(start, _)) in look.lines.iter().enumerate() {
            // a line goes up to the next one: the line break is its own
            let end = look.lines.get(i + 1).map_or(look.text.len(), |n| n.0);
            let top = area[1] + i as i32 * height - look.offset;
            if start > p.to {
                p = ParagraphSpan::at(&look.text, start);
            }
            let line = self.line(p, look.lines[i], area, top, height);
            lines.push(line.access(env, &look.text[start..end], start));
            if i == line_of(&look.lines, caret) {
                x = line.caret_rect(env, (caret.min(look.lines[i].1) - start, leading))[0];
            }
        }
        Some(AccessText { anchor: self.editor.anchor(), caret, x, lines })
    }
}
