// SPDX-License-Identifier: MPL-2.0

//! What the fields share around the value: label, box, helper line, one line of
//! editable text with selection and caret, and the blink of the caret.

use alloc::string::String;
use alloc::vec::Vec;

use uui_core::shape::{intersect, is_empty};
use uui_core::*;

/// Width of a field that was not given one, in logical pixels.
pub(crate) const WIDTH: i32 = 200;

/// Half a blink of the caret, in milliseconds.
const BLINK: u32 = 500;

/// Label, helper and error around a box.
#[derive(Clone, Debug)]
pub(crate) struct Frame {
    pub label: String,
    /// What assistive technology says in place of the label.
    pub name: String,
    pub helper: String,
    pub error: Option<String>,
    pub kind: FieldKind,
    /// In logical pixels.
    pub width: i32,
    /// Height of the box: a field, or a drop-down list.
    pub height: Size,
    /// It is a list to choose from, and not a box to type in.
    pub list: bool,
    /// It is the box of a combo box: text, and something that drops.
    pub combo: bool,
    /// It has to be filled.
    pub required: bool,
}

/// Where the pieces are.
pub(crate) struct Boxes {
    /// Above the box; empty when the label is inside.
    pub label: Rect,
    pub boxed: Rect,
    pub helper: Rect,
    pub inside: bool,
}

impl Frame {
    pub fn new(label: &str) -> Frame {
        Frame { label: label.into(), name: String::new(), helper: String::new(), error: None, kind: FieldKind::default(), width: WIDTH, height: Size::Field, list: false, combo: false, required: false }
    }

    /// The label is in the box, or over its border.
    pub fn inside(&self, env: &Env) -> bool {
        env.style.field_label() == FieldLabel::Inside && !self.label.is_empty() && self.kind != FieldKind::Search
    }

    /// Height above the box.
    fn head(&self, env: &Env) -> i32 {
        if self.label.is_empty() || self.kind == FieldKind::Search {
            0
        } else if !self.inside(env) {
            env.line(TextRole::Body) + env.px(2)
        } else if self.kind == FieldKind::Outlined {
            // the floating label straddles the top border
            env.line(TextRole::Small) / 2
        } else {
            0
        }
    }

    /// Height of a one-line box.
    pub fn line_box(&self, env: &Env) -> i32 {
        env.size(self.height).max(self.lines(env) + env.px(4))
    }

    /// Height of the value and of the label above it inside the box.
    fn lines(&self, env: &Env) -> i32 {
        let label = if self.inside(env) && self.kind == FieldKind::Filled { env.line(TextRole::Small) } else { 0 };
        label + env.line(TextRole::Body)
    }

    fn foot(&self, env: &Env) -> i32 {
        if self.helper.is_empty() && self.error.is_none() { 0 } else { env.line(TextRole::Small) + env.px(2) }
    }

    pub fn measure(&self, env: &Env, max: Extent, boxed: i32) -> Extent {
        (env.px(self.width).min(max.0), self.head(env) + boxed + self.foot(env))
    }

    /// The part of the box.
    pub fn part(&self, notch: Option<(i16, i16)>) -> Common {
        let kind = self.kind;
        match () {
            () if self.list => Common::Select { kind, notch },
            () if self.combo => Common::Combo { kind, notch },
            () => Common::Field { kind, notch },
        }
    }

    /// The box takes what the label and the helper leave, up to `boxed`.
    pub fn boxes(&self, env: &Env, r: Rect, boxed: i32) -> Boxes {
        let head = self.head(env);
        let top = r[1] + head;
        let bottom = (top + boxed).min(r[3] - self.foot(env));
        let inside = self.inside(env);
        let pad = env.size(Size::FieldPad);
        Boxes {
            label: if inside { [r[0], r[1], r[0], r[1]] } else { [r[0], r[1], r[2], top] },
            boxed: [r[0], top, r[2], bottom],
            helper: [r[0] + if inside { pad } else { 0 }, bottom, r[2], r[3].min(bottom + self.foot(env))],
            inside,
        }
    }

    /// `inner`, a rectangle for what works inside the box, cut above the line at the foot of the box. The line is taken
    /// as thick as it is with the focus, so that nothing moves when the focus comes.
    pub fn above_line(&self, env: &Env, boxed: Rect, inner: Rect) -> Rect {
        let bottom = env.content(Part::Common(self.part(None)), boxed, State::FOCUSED)[3];
        [inner[0], inner[1], inner[2], inner[3].min(bottom)]
    }

    pub fn state(&self, state: State, focused: bool) -> State {
        // a field shows where the caret is, however it got the focus
        state.when(focused, State::FOCUSED).when(self.error.is_some(), State::ERROR).without(State::PUSHED)
    }

    /// Area of the value inside the box: below a floating label when the box
    /// is filled.
    pub fn value_area(&self, env: &Env, b: &Boxes) -> Rect {
        let pad = env.size(Size::FieldPad);
        let r = b.boxed;
        let top = if b.inside && self.kind == FieldKind::Filled { r[1] + env.line(TextRole::Small) } else { r[1] };
        [r[0] + pad, top, r[2] - pad, r[3]]
    }

    /// Box, label and helper. `raised` is a label that left the place of the
    /// value; `start` is where the value begins.
    pub fn paint(&self, cx: &mut Paint<'_>, b: &Boxes, state: State, raised: bool, start: i32) {
        let dim = if state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::TextDim };
        let tint = match () {
            () if state.has(State::DISABLED) => ColorRole::TextDisabled,
            () if self.error.is_some() => ColorRole::Error,
            () if state.has(State::FOCUSED) => ColorRole::Accent,
            () => ColorRole::TextDim,
        };
        let small = cx.env.line(TextRole::Small);
        let floats = b.inside && raised && self.kind == FieldKind::Outlined;
        let width = if floats { cx.env.width(TextRole::Small, &self.label) } else { 0 };
        let left = start - b.boxed[0];
        let around = cx.px(4);
        let notch = floats.then(|| ((left - around) as i16, (width + 2 * around) as i16));
        cx.common(self.part(notch), b.boxed, state);
        if !self.label.is_empty() && self.kind != FieldKind::Search {
            let (role, r, color) = if !b.inside {
                (TextRole::Body, b.label, if state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Text })
            } else if floats {
                {
                let top = mid(b.boxed[1], b.boxed[1] + cx.env.stroke(1), small);
                (TextRole::Small, [start, top, start + width, top + small], tint)
            }
            } else if raised {
                {
                // the label and the value together are in the middle of the box
                let top = mid(b.boxed[1], b.boxed[1] + self.line_box(cx.env), self.lines(cx.env));
                (TextRole::Small, [start, top, b.boxed[2] - around, top + small], tint)
            }
            } else {
                // in a tall box it rests on the first line
                let bottom = b.boxed[3].min(b.boxed[1] + self.line_box(cx.env));
                (TextRole::Body, [start, b.boxed[1], b.boxed[2] - around, bottom], dim)
            };
            let color = cx.color(color);
            cx.text(role, &self.label, r, Align::Start, color);
        }
        let (text, color) = match &self.error {
            Some(error) => (error, ColorRole::Error),
            None => (&self.helper, dim),
        };
        if !text.is_empty() {
            let color = cx.color(color);
            cx.text(TextRole::Small, text, b.helper, Align::Start, color);
        }
    }

    /// What assistive technology is told: the name, the line below as the
    /// description, and whether it is an error.
    pub fn access(&self, role: Role) -> Access {
        let below = self.error.as_ref().filter(|e| !e.is_empty()).unwrap_or(&self.helper);
        Access { description: below.clone(), invalid: self.error.is_some(), required: self.required, ..Access::new(role, self.name()) }
    }

    pub fn name(&self) -> &str {
        if self.name.is_empty() { &self.label } else { &self.name }
    }

    /// The same, of a field to type in. The placeholder names a field without a
    /// label, and then is not told again.
    pub fn text_access(&self, role: Role, value: &str, placeholder: &str) -> Access {
        let mut a = self.access(role);
        if a.name.is_empty() {
            a.name = placeholder.into();
        }
        if a.name != placeholder {
            a.placeholder = placeholder.into();
        }
        a.value = Some(value.into());
        a
    }
}

/// The line `start..end` of `text`, its line break included, in a row of the
/// screen with its first letter at `left`.
pub(crate) fn access_line(env: &mut Env, text: &str, (start, end): (usize, usize), left: i32, (top, bottom): (i32, i32)) -> AccessLine {
    let line = &text[start..end];
    let shown = line.trim_end_matches('\n');
    let bytes = env.edges(TextRole::Body, shown);
    let mut edges: Vec<i32> = shown.char_indices().map(|(i, _)| left + bytes[i]).collect();
    let right = left + bytes[shown.len()];
    // a line break has no width
    edges.extend(line[shown.len()..].chars().map(|_| right));
    edges.push(right);
    AccessLine { start, end, rect: [left, top, right, bottom], edges }
}

/// Horizontal distance from the start of `text` to the byte `at`.
pub(crate) fn x_of(env: &mut Env, text: &str, at: usize) -> i32 {
    env.edges(TextRole::Body, text)[at]
}

/// The byte position nearest to `x` pixels from the start of `text`.
pub(crate) fn byte_at(env: &mut Env, text: &str, x: i32) -> usize {
    let edges = env.edges(TextRole::Body, text);
    for (i, c) in text.char_indices() {
        if x < (edges[i] + edges[i + c.len_utf8()] + 1) / 2 {
            return i;
        }
    }
    text.len()
}

/// Scroll of a line that keeps the caret inside `room`, starting at `from`.
pub(crate) fn scroll_for(env: &Env, from: i32, caret: i32, text: i32, room: i32) -> i32 {
    // the caret stands after the last letter
    let room = room - env.stroke(1);
    from.max(caret - room).min(caret).clamp(0, (text - room).max(0))
}

/// Where the caret of a line painted by [`Line`] is.
pub(crate) fn caret_rect(env: &mut Env, area: Rect, scroll: i32, text: &str, at: usize) -> Rect {
    let x = area[0] - scroll + x_of(env, text, at);
    let (top, bottom) = env.letters(TextRole::Body, area);
    [x, top, x + env.stroke(1), bottom]
}

/// One line of editable text.
pub(crate) struct Line<'a> {
    pub text: &'a str,
    pub area: Rect,
    pub scroll: i32,
    /// Byte range shown as selected.
    pub selection: (usize, usize),
    /// Byte position of a caret to show.
    pub caret: Option<usize>,
    pub color: Rgb,
    /// One of several lines: the selection reaches the next one.
    pub joined: bool,
}

impl Line<'_> {
    pub fn paint(&self, cx: &mut Paint<'_>) {
        let old = cx.target.clip();
        // a font may paint outside its line: only the sides cut it
        let clip = intersect(old, [self.area[0], old[1], self.area[2], old[3]]);
        if is_empty(clip) {
            return;
        }
        let (top, bottom) = cx.env.letters(TextRole::Body, self.area);
        let left = self.area[0] - self.scroll;
        let (a, b) = self.selection;
        // measured only for what needs it: most fields have not the focus
        let edges = if a != b || self.caret.is_some() { cx.env.edges(TextRole::Body, self.text) } else { Vec::new() };
        let width = cx.env.width(TextRole::Body, self.text);
        // the room past the text is for a last letter that leans out
        let whole = [left, self.area[1], (left + width).max(self.area[2]), self.area[3]];
        cx.target.set_clip(clip);
        cx.env.draw_text(cx.target, TextRole::Body, self.text, whole, Align::Start, self.color);
        if a != b {
            let end = if self.joined { top + self.area[3] - self.area[1] } else { bottom };
            let mark = intersect(clip, [left + edges[a], top, left + edges[b], end]);
            if !is_empty(mark) {
                let (back, over) = (cx.color(ColorRole::Selection), cx.color(ColorRole::OnSelection));
                cx.target.set_clip(mark);
                cx.target.fill(mark, back);
                cx.env.draw_text(cx.target, TextRole::Body, self.text, whole, Align::Start, over);
                cx.target.set_clip(clip);
            }
        }
        if let Some(at) = self.caret {
            let x = left + edges[at];
            let thick = cx.env.stroke(1);
            cx.target.fill([x, top, x + thick, bottom], self.color);
        }
        cx.target.set_clip(old);
    }
}

/// The blink of a caret; steady when motion is off.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Blink {
    off: bool,
    /// From the first press or key in the field until the focus leaves.
    running: bool,
}

impl Blink {
    pub fn shown(self) -> bool {
        !self.off
    }

    /// Shows the caret and starts again, after a key or a press; the field is
    /// painted again.
    pub fn restart(&mut self, cx: &mut EventCx<'_>) {
        self.show(cx);
        cx.redraw();
    }

    /// The same, for a field that asks for the paint of its caret.
    pub fn show(&mut self, cx: &mut EventCx<'_>) {
        (self.off, self.running) = (false, true);
        if cx.env.motion {
            cx.wake_at(cx.env.clock.wrapping_add(BLINK));
        }
    }

    /// `caret` is where it is, for only that to be painted.
    pub fn tick(&mut self, cx: &mut EventCx<'_>, caret: Rect) {
        // asked before the focus left: nothing wakes the host any more
        if !self.running {
            return;
        }
        self.off = !self.off && cx.env.motion;
        if cx.env.motion {
            cx.wake_at(cx.env.clock.wrapping_add(BLINK));
        }
        cx.redraw_in(caret);
    }

    pub fn stop(&mut self) {
        (self.off, self.running) = (false, false);
    }
}
