// SPDX-License-Identifier: MPL-2.0

//! What the fields share around the value: label, box, helper line, one line of
//! editable text with selection and caret, and the blink of the caret.

use alloc::string::String;

use uui_core::shape::{intersect, is_empty};
use uui_core::*;

/// Width of a field that was not given one.
pub(crate) const WIDTH: i32 = 200;

/// Half a blink of the caret, in milliseconds.
const BLINK: u32 = 500;

/// Label, helper and error around a box.
#[derive(Clone, Debug)]
pub(crate) struct Frame {
    pub label: String,
    pub helper: String,
    pub error: Option<String>,
    pub kind: FieldKind,
    pub width: i32,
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
        Frame { label: label.into(), helper: String::new(), error: None, kind: FieldKind::default(), width: WIDTH }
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
            env.line(TextRole::Body) + 2
        } else if self.kind == FieldKind::Outlined {
            // the floating label straddles the top border
            env.line(TextRole::Small) / 2
        } else {
            0
        }
    }

    /// Height of a one-line box.
    pub fn line_box(&self, env: &Env) -> i32 {
        let body = env.line(TextRole::Body);
        let own = if self.inside(env) && self.kind == FieldKind::Filled { env.line(TextRole::Small) + body + 4 } else { body + 4 };
        env.style.size(Size::Field).max(own)
    }

    fn foot(&self, env: &Env) -> i32 {
        if self.helper.is_empty() && self.error.is_none() { 0 } else { env.line(TextRole::Small) + 2 }
    }

    pub fn measure(&self, env: &Env, max: Extent, boxed: i32) -> Extent {
        (self.width.min(max.0), self.head(env) + boxed + self.foot(env))
    }

    /// The box takes what the label and the helper leave, up to `boxed`.
    pub fn boxes(&self, env: &Env, r: Rect, boxed: i32) -> Boxes {
        let head = self.head(env);
        let top = r[1] + head;
        let bottom = (top + boxed).min(r[3] - self.foot(env));
        let inside = self.inside(env);
        let pad = env.style.size(Size::FieldPad);
        Boxes {
            label: if inside { [r[0], r[1], r[0], r[1]] } else { [r[0], r[1], r[2], top] },
            boxed: [r[0], top, r[2], bottom],
            helper: [r[0] + if inside { pad } else { 0 }, bottom, r[2], r[3].min(bottom + self.foot(env))],
            inside,
        }
    }

    pub fn state(&self, state: State, focused: bool) -> State {
        // a field shows where the caret is, however it got the focus
        state.when(focused, State::FOCUSED).when(self.error.is_some(), State::ERROR).without(State::PUSHED)
    }

    /// Area of the value inside the box: below a floating label when the box
    /// is filled.
    pub fn value_area(&self, env: &Env, b: &Boxes) -> Rect {
        let pad = env.style.size(Size::FieldPad);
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
        let notch = floats.then(|| ((left - 4) as i16, (width + 8) as i16));
        cx.common(Common::Field { kind: self.kind, notch }, b.boxed, state);
        if !self.label.is_empty() && self.kind != FieldKind::Search {
            let (role, r, color) = if !b.inside {
                (TextRole::Body, b.label, if state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Text })
            } else if floats {
                (TextRole::Small, [start, b.boxed[1] - small / 2, start + width, b.boxed[1] - small / 2 + small], tint)
            } else if raised {
                (TextRole::Small, [start, b.boxed[1] + 2, b.boxed[2] - 4, b.boxed[1] + 2 + small], tint)
            } else {
                // in a tall box it rests on the first line
                let bottom = b.boxed[3].min(b.boxed[1] + self.line_box(cx.env));
                (TextRole::Body, [start, b.boxed[1], b.boxed[2] - 4, bottom], dim)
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

    /// Name and description for assistive technology.
    pub fn name(&self) -> String {
        let mut name = self.label.clone();
        if let Some(error) = &self.error {
            name.push_str(", ");
            name.push_str(error);
        }
        name
    }
}

/// Horizontal distance from the start of `text` to the byte `at`.
pub(crate) fn x_of(env: &mut Env, text: &str, at: usize) -> i32 {
    env.advances(TextRole::Body, text)[..at].iter().sum()
}

/// The byte position nearest to `x` pixels from the start of `text`.
pub(crate) fn byte_at(env: &mut Env, text: &str, x: i32) -> usize {
    let advances = env.advances(TextRole::Body, text);
    let mut left = 0;
    for (i, c) in text.char_indices() {
        let w: i32 = advances[i..i + c.len_utf8()].iter().sum();
        if x < left + (w + 1) / 2 {
            return i;
        }
        left += w;
    }
    text.len()
}

/// Scroll of a line that keeps the caret inside `room`, starting at `from`.
pub(crate) fn scroll_for(from: i32, caret: i32, text: i32, room: i32) -> i32 {
    from.max(caret + 1 - room).min(caret).clamp(0, (text + 1 - room).max(0))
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
}

impl Line<'_> {
    pub fn paint(&self, cx: &mut Paint<'_>) {
        let old = cx.target.clip();
        // a font may paint outside its line: only the sides cut it
        let clip = intersect(old, [self.area[0], old[1], self.area[2], old[3]]);
        if is_empty(clip) {
            return;
        }
        let height = cx.env.line(TextRole::Body);
        let top = self.area[1] + (self.area[3] - self.area[1] - height) / 2;
        let left = self.area[0] - self.scroll;
        let width = cx.env.width(TextRole::Body, self.text);
        let whole = [left, self.area[1], left + width + 1, self.area[3]];
        cx.target.set_clip(clip);
        cx.env.draw_text(cx.target, TextRole::Body, self.text, whole, Align::Start, self.color);
        let (a, b) = self.selection;
        if a != b {
            let (from, to) = (left + x_of(cx.env, self.text, a), left + x_of(cx.env, self.text, b));
            let mark = intersect(clip, [from, top, to, top + height]);
            if !is_empty(mark) {
                let (back, over) = (cx.color(ColorRole::Selection), cx.color(ColorRole::OnSelection));
                cx.target.set_clip(mark);
                cx.target.fill(mark, back);
                cx.env.draw_text(cx.target, TextRole::Body, self.text, whole, Align::Start, over);
                cx.target.set_clip(clip);
            }
        }
        if let Some(at) = self.caret {
            let x = left + x_of(cx.env, self.text, at);
            cx.target.fill([x, top + 1, x + 1, top + height - 1], self.color);
        }
        cx.target.set_clip(old);
    }
}

/// The blink of a caret; steady when motion is off.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Blink {
    off: bool,
}

impl Blink {
    pub fn shown(self) -> bool {
        !self.off
    }

    /// Shows the caret and starts again; after a key or a press.
    pub fn restart(&mut self, cx: &mut EventCx<'_>) {
        self.off = false;
        if cx.env.motion {
            cx.wake_at(cx.env.clock.wrapping_add(BLINK));
        }
        cx.redraw();
    }

    pub fn tick(&mut self, cx: &mut EventCx<'_>) {
        self.off = !self.off && cx.env.motion;
        if cx.env.motion {
            cx.wake_at(cx.env.clock.wrapping_add(BLINK));
        }
        cx.redraw();
    }

    pub fn stop(&mut self) {
        self.off = false;
    }
}
