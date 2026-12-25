// SPDX-License-Identifier: MPL-2.0

//! What the fields share around the value: label, box, helper line, one line of
//! editable text with selection and caret, and the blink of the caret.

use alloc::string::String;

use uui_core::shape::{intersect, is_empty};
use uui_core::*;

use crate::edit::Place;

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

/// What of a field moves, for the tree: the label, the line below and the colour of
/// the label.
const LABEL: u8 = 100;
const FOOT: u8 = 101;
const TINT: u8 = 102;
const WRONG: u8 = 103;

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

    fn has_foot(&self) -> bool {
        !self.helper.is_empty() || self.error.is_some()
    }

    fn whole_foot(env: &Env) -> i32 {
        env.line(TextRole::Small) + env.px(2)
    }

    /// Height of the line below, as much of it as there is now.
    fn foot(&self, env: &Env) -> i32 {
        part_of(Frame::whole_foot(env), env.moved(FOOT).unwrap_or(if self.has_foot() { ONE } else { 0 }).clamp(0, ONE))
    }

    pub fn measure(&self, cx: &mut Measure<'_>, max: Extent, boxed: i32) -> Extent {
        // the line of an error makes room for itself
        let share = cx.share(FOOT, Animation::Expand, Part::Common(self.part(None)), self.has_foot()).clamp(0, ONE);
        (cx.px(self.width).min(max.0), self.head(cx.env) + boxed + part_of(Frame::whole_foot(cx.env), share))
    }

    /// Paints what an empty field shows, once its label is not in that place: it comes
    /// in the last steps of the label out of it.
    pub fn paint_hint(cx: &mut Paint<'_>, text: &str, r: Rect, color: ColorRole) {
        let share = cx.env.moved(LABEL).map_or(ONE, |share| (share - ONE / 4 * 3).clamp(0, ONE / 4) * 4);
        if text.is_empty() || share == 0 {
            return;
        }
        let (color, clip) = (cx.color(color), cx.target.clip());
        let group = share < ONE && cx.target.begin_group(clip);
        cx.text(TextRole::Body, text, r, Align::Start, color);
        if group {
            cx.target.end_group(((share * 255 + ONE / 2) >> 16) as u8);
        }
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
        let foot = self.foot(env);
        let bottom = (top + boxed).min(r[3] - foot);
        let inside = self.inside(env);
        let pad = env.size(Size::FieldPad);
        Boxes {
            label: if inside { [r[0], r[1], r[0], r[1]] } else { [r[0], r[1], r[2], top] },
            boxed: [r[0], top, r[2], bottom],
            helper: [r[0] + if inside { pad } else { 0 }, bottom, r[2], r[3].min(bottom + foot)],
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
        let small = cx.env.line(TextRole::Small);
        let around = cx.px(4);
        let share = if b.inside {
            let area = [b.boxed[0], b.boxed[1] - small, b.boxed[2], b.boxed[3]];
            cx.share(LABEL, Animation::Label, Part::Common(self.part(None)), raised, area).clamp(0, ONE)
        } else {
            0
        };
        let floats = share > 0 && self.kind == FieldKind::Outlined;
        let width = if floats { cx.env.width(TextRole::Small, &self.label) } else { 0 };
        let left = start - b.boxed[0];
        // the border opens as the label comes, and is open a little before it is there
        let notch = floats.then(|| ((left - around) as i16, part_of(width + 2 * around, (share + share / 4).min(ONE)) as i16));
        cx.common(self.part(notch), b.boxed, state);
        if !self.label.is_empty() && self.kind != FieldKind::Search {
            if b.inside {
                // in a tall box it rests on the first line
                let bottom = b.boxed[3].min(b.boxed[1] + self.line_box(cx.env));
                let rest = (TextRole::Body, [start, b.boxed[1], b.boxed[2] - around, bottom]);
                let up = if self.kind == FieldKind::Outlined {
                    let top = mid(b.boxed[1], b.boxed[1] + cx.env.stroke(1), small);
                    [start, top, start + width, top + small]
                } else {
                    // the label and the value together are in the middle of the box
                    let top = mid(b.boxed[1], b.boxed[1] + self.line_box(cx.env), self.lines(cx.env));
                    [start, top, b.boxed[2] - around, top + small]
                };
                // on its way it is not cut at the width of the small one
                let up = if share < ONE { [up[0], up[1], b.boxed[2] - around, up[3]] } else { up };
                let color = self.label_color(cx, state, share, [start, up[1], rest.1[2], bottom]);
                cx.env.draw_between(cx.target, rest, (TextRole::Small, up), share, &self.label, color);
            } else {
                let color = cx.color(if state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Text });
                cx.text(TextRole::Body, &self.label, b.label, Align::Start, color);
            }
        }
        let (text, color) = match &self.error {
            Some(error) => (error, ColorRole::Error),
            None => (&self.helper, dim),
        };
        if !text.is_empty() {
            let color = cx.color(color);
            let (r, clip) = (b.helper, cx.target.clip());
            let whole = Frame::whole_foot(cx.env);
            // while it makes room, it is uncovered from the top
            let moves = cx.env.moved(FOOT).is_some_and(|share| share < ONE);
            let r = if moves {
                cx.target.set_clip(intersect(clip, [clip[0], r[1], clip[2], r[3]]));
                [r[0], r[1], r[2], r[1] + whole]
            } else {
                r
            };
            cx.text(TextRole::Small, text, r, Align::Start, color);
            cx.target.set_clip(clip);
        }
    }

    /// Colour of a label inside: that of the state when it is up. It is painted in `area`.
    fn label_color(&self, cx: &mut Paint<'_>, state: State, share: i32, area: Rect) -> Rgb {
        if state.has(State::DISABLED) {
            return cx.color(ColorRole::TextDisabled);
        }
        let focus = cx.share(TINT, Animation::State, Part::Common(self.part(None)), state.has(State::FOCUSED), area).clamp(0, ONE);
        let wrong = cx.share(WRONG, Animation::State, Part::Common(self.part(None)), state.has(State::ERROR), area).clamp(0, ONE);
        let mix = |from: Rgb, to: Rgb, share: i32| match share {
            0 => from,
            ONE => to,
            share => shape::mix(from, to, ((share * 255 + ONE / 2) >> 16) as u8),
        };
        let (dim, accent, error) = (cx.color(ColorRole::TextDim), cx.color(ColorRole::Accent), cx.color(ColorRole::Error));
        mix(dim, mix(mix(dim, accent, focus), error, wrong), share)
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

/// Scroll of a line that keeps the caret inside `room`, starting at `from`.
fn scroll_for(env: &Env, from: i32, caret: i32, text: i32, room: i32) -> i32 {
    // the caret stands after the last letter
    let room = room - env.stroke(1);
    from.max(caret - room).min(caret).clamp(0, (text - room).max(0))
}

/// One line of editable text and where it is.
pub(crate) struct Line<'a> {
    pub run: Run<'a>,
    pub area: Rect,
    pub scroll: i32,
    /// One of several lines: the selection reaches the next one.
    pub joined: bool,
    /// It was broken to be as wide as its area, and its last spaces hang.
    pub hangs: bool,
}

impl<'a> Line<'a> {
    /// The line of a field that has only one. At rest it has no scroll of its own and shows the start of its
    /// text, which is far from that of the line when the text goes against the window.
    pub fn alone(env: &mut Env, run: Run<'a>, area: Rect, scroll: Option<i32>) -> Line<'a> {
        let rest = |env: &mut Env| if env.is_text_rtl(run) == env.is_rtl() { 0 } else { (env.width(TextRole::Body, run) - area[2] + area[0]).max(0) };
        Line { run, area, scroll: scroll.unwrap_or_else(|| rest(env)), joined: false, hangs: false }
    }

    pub fn map(&self, env: &mut Env) -> LineMap {
        env.line_map(TextRole::Body, self.run, self.area[2] - self.area[0])
    }

    /// The scroll that shows the caret.
    pub fn follow(&self, env: &Env, map: &LineMap, (at, leading): Place) -> Option<i32> {
        Some(scroll_for(env, self.scroll, map.x_of(at, leading), map.width(), self.area[2] - self.area[0]))
    }

    /// The place in the line nearest to a pixel of the window.
    pub fn place_at(&self, env: &mut Env, x: i32) -> Place {
        self.map(env).byte_at(self.run.as_str(), x - self.area[0] + self.scroll)
    }

    /// Where the caret is.
    pub fn caret_rect(&self, env: &mut Env, place: Place) -> Rect {
        let map = self.map(env);
        self.caret_in(env, &map, place)
    }

    fn caret_in(&self, env: &mut Env, map: &LineMap, (at, leading): Place) -> Rect {
        let (thick, x) = (env.stroke(1), self.area[0] - self.scroll + map.x_of(at, leading));
        // at the far edge of a full line it would be out of the area; one from left to right in a window that goes so has nothing there
        let x = if map.is_plain() && !env.is_rtl() { x } else { x.min(self.area[2] - thick) };
        let (top, bottom) = env.letters(TextRole::Body, self.area);
        [x, top, x + thick, bottom]
    }

    /// For assistive technology: `text` is the line with its line break, `at` its first byte in the whole one.
    pub fn access(&self, env: &mut Env, text: &str, at: usize) -> AccessLine {
        self.map(env).access(text, at, self.area[0] - self.scroll, (self.area[1], self.area[3]))
    }

    /// Paints it, with the bytes `a..b` selected, and a caret when there is one to show. Tells its width when that was needed.
    pub fn paint(&self, cx: &mut Paint<'_>, (a, b): (usize, usize), caret: Option<Place>, color: Rgb) -> Option<i32> {
        let old = cx.target.clip();
        // a font may paint outside its line: only the sides cut it
        let clip = intersect(old, [self.area[0], old[1], self.area[2], old[3]]);
        if is_empty(clip) {
            return None;
        }
        let (top, bottom) = cx.env.letters(TextRole::Body, self.area);
        let left = self.area[0] - self.scroll;
        // measured only for what needs it: most fields have not the focus
        let map = (a != b || caret.is_some()).then(|| self.map(cx.env));
        // nothing else is cut with dots
        let whole = [left, self.area[1], if self.hangs { self.area[2] } else { left + UNBOUNDED }, self.area[3]];
        cx.target.set_clip(clip);
        cx.env.draw_text(cx.target, TextRole::Body, self.run, whole, Align::Start, color);
        if let Some(map) = &map {
            let end = if self.joined { top + self.area[3] - self.area[1] } else { bottom };
            for (from, to) in map.spans(a, b) {
                let mark = intersect(clip, [left + from, top, left + to, end]);
                if !is_empty(mark) {
                    let (back, over) = (cx.color(ColorRole::Selection), cx.color(ColorRole::OnSelection));
                    cx.target.set_clip(mark);
                    cx.target.fill(mark, back);
                    cx.env.draw_text(cx.target, TextRole::Body, self.run, whole, Align::Start, over);
                }
            }
            cx.target.set_clip(clip);
            if let Some(place) = caret {
                let r = self.caret_in(cx.env, map, place);
                cx.target.fill(r, color);
            }
        }
        cx.target.set_clip(old);
        map.map(|m| m.width())
    }
}

/// The blink of a caret; steady when it does not move ([`Animation::Caret`]).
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
        if cx.env.moves(Animation::Caret) {
            cx.wake_at(cx.env.clock.wrapping_add(BLINK));
        }
    }

    /// `caret` is where it is, for only that to be painted.
    pub fn tick(&mut self, cx: &mut EventCx<'_>, caret: Rect) {
        // asked before the focus left: nothing wakes the host any more
        if !self.running {
            return;
        }
        self.off = !self.off && cx.env.moves(Animation::Caret);
        if cx.env.moves(Animation::Caret) {
            cx.wake_at(cx.env.clock.wrapping_add(BLINK));
        }
        cx.redraw_in(caret);
    }

    pub fn stop(&mut self) {
        (self.off, self.running) = (false, false);
    }
}
