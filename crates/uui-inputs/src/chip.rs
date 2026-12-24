// SPDX-License-Identifier: MPL-2.0

//! Chips and the field that holds them.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer as Tracked, Track};
use uui_controls::{Icon, draw_icon};
use uui_core::shape::{contains, intersect};
use uui_core::{Button as Pointer, *};

use crate::edit::Editor;
use crate::field::{Blink, Frame, Line, access_line, byte_at, caret_rect, scroll_for, x_of};

/// Places of the pieces of a chip.
struct Pieces {
    icon: Option<Rect>,
    text: Rect,
    remove: Option<Rect>,
}

/// The check mark of a filter that makes room for itself, for the tree that moves it.
const LEAD: u8 = 0;

/// Width of a chip.
fn chip_width(env: &mut Env, text: &str, icon: bool, removable: bool) -> i32 {
    let side = env.size(Size::ButtonIcon);
    let gap = env.size(Size::Gap) / 2;
    let pad = env.size(Size::Gap);
    let lead = if icon { side + gap } else { 0 };
    let tail = if removable { side + gap } else { 0 };
    pad + lead + env.width(TextRole::Body, text) + tail + pad
}

/// Height of a chip.
fn chip_height(env: &Env) -> i32 {
    env.row(Size::Chip, TextRole::Body)
}

fn pieces(env: &Env, r: Rect, icon: bool, removable: bool) -> Pieces {
    let side = env.size(Size::ButtonIcon).min(r[3] - r[1]);
    let gap = env.size(Size::Gap) / 2;
    let pad = env.size(Size::Gap);
    let square = |x: i32| [x, r[1], x + side, r[3]];
    let mut left = r[0] + pad;
    let icon = icon.then(|| {
        left += side + gap;
        square(left - side - gap)
    });
    let mut right = r[2] - pad;
    let remove = removable.then(|| {
        right -= side + gap;
        square(right + gap)
    });
    Pieces { icon, text: [left, r[1], right, r[3]], remove }
}

#[allow(clippy::too_many_arguments)]
fn paint_chip(cx: &mut Paint<'_>, r: Rect, state: State, text: &str, icon: Option<Icon>, removable: bool) {
    cx.common(Common::Chip, r, state);
    let p = pieces(cx.env, r, icon.is_some(), removable);
    let color = cx.label(Common::Chip, state);
    if let (Some(icon), Some(q)) = (icon, p.icon) {
        draw_icon(cx.target, icon, q, q[2] - q[0], color, false);
    }
    cx.label_text(TextRole::Body, Common::Chip, state, text, p.text, Align::Start);
    if let Some(q) = p.remove {
        let size = q[2] - q[0] - cx.px(2);
        draw_icon(cx.target, Icon::Close, q, size, color, false);
    }
}

/// A compact action, filter or entered value.
///
/// A filter chip emits [`Action::Toggle`]; the others [`Action::Click`]. The
/// remove mark, Delete and Backspace emit [`Action::Dismiss`]: the app removes
/// the chip.
#[derive(Clone, Debug)]
pub struct Chip {
    text: String,
    icon: Option<Icon>,
    checked: Option<bool>,
    removable: bool,
    track: Track<Piece>,
}

/// What a point of a chip is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    Body,
    Remove,
}

impl Chip {
    /// An action chip.
    pub fn new(text: &str) -> Chip {
        Chip { text: text.into(), icon: None, checked: None, removable: false, track: Track::default() }
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: Icon) -> Chip {
        self.icon = Some(icon);
        self
    }

    /// A filter chip, which starts chosen or not.
    pub fn filter(mut self, on: bool) -> Chip {
        self.checked = Some(on);
        self
    }

    /// With a remove mark.
    pub fn removable(mut self) -> Chip {
        self.removable = true;
        self
    }

    /// The text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether a filter is chosen.
    pub fn is_checked(&self) -> bool {
        self.checked == Some(true)
    }

    /// Chooses a filter or not.
    pub fn set_checked(&mut self, on: bool) {
        self.checked = Some(on);
    }

    fn lead(&self) -> Option<Icon> {
        // a chosen filter shows a check mark in the place of its icon
        if self.is_checked() { Some(Icon::Check) } else { self.icon }
    }

    /// The mark is uncovered from the start, and the text goes to its side.
    fn paint_moving(&self, cx: &mut Paint<'_>, state: State, share: i32) {
        let (r, side) = (cx.rect, cx.size(Size::ButtonIcon));
        cx.common(Common::Chip, r, state);
        let color = cx.label(Common::Chip, state);
        let (with, without) = (pieces(cx.env, r, true, self.removable), pieces(cx.env, r, false, self.removable));
        let left = between(without.text[0], with.text[0], share);
        let clip = cx.target.clip();
        if let Some(q) = with.icon {
            cx.target.set_clip(intersect(clip, [q[0], q[1], q[0] + part_of(side, share), q[3]]));
            draw_icon(cx.target, self.lead().unwrap_or(Icon::Check), q, q[2] - q[0], color, false);
            cx.target.set_clip(clip);
        }
        cx.label_text(TextRole::Body, Common::Chip, state, &self.text, [left, r[1], with.text[2], r[3]], Align::Start);
        if let Some(q) = with.remove {
            let size = q[2] - q[0] - cx.px(2);
            draw_icon(cx.target, Icon::Close, q, size, color, false);
        }
    }

    fn activate(&mut self, cx: &mut EventCx<'_>) {
        match &mut self.checked {
            Some(on) => {
                *on = !*on;
                cx.emit(Action::Toggle(*on));
                cx.relayout();
            }
            None => cx.emit(Action::Click),
        }
    }
}

impl Widget for Chip {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let share = cx.share(LEAD, Animation::Expand, Part::Common(Common::Chip), self.lead().is_some()).clamp(0, ONE);
        let bare = chip_width(cx.env, &self.text, false, self.removable);
        let whole = chip_width(cx.env, &self.text, true, self.removable);
        ((bare + part_of(whole - bare, share)).min(max.0), chip_height(cx.env))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let state = cx.state.when(self.is_checked(), State::CHECKED);
        let share = cx.share(LEAD, Animation::Expand, Part::Common(Common::Chip), self.lead().is_some(), cx.rect).clamp(0, ONE);
        if share != if self.lead().is_some() { ONE } else { 0 } {
            return self.paint_moving(cx, state, share);
        }
        paint_chip(cx, cx.rect, state, &self.text, self.lead(), self.removable);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let remove = pieces(cx.env, cx.rect, self.lead().is_some(), self.removable).remove;
        let r = cx.rect;
        let at = |x, y| contains(r, x, y).then(|| if remove.is_some_and(|q| contains(q, x, y)) { Piece::Remove } else { Piece::Body });
        if let Some(pointer) = self.track.pointer(cx, event, at) {
            match pointer {
                Tracked::Activate(Piece::Body) => self.activate(cx),
                Tracked::Activate(Piece::Remove) => cx.emit(Action::Dismiss),
                _ => {}
            }
            return true;
        }
        match event {
            Event::Key(Key::Enter | Key::Space, m) if !(m.ctrl || m.alt || m.meta) => {
                self.activate(cx);
                true
            }
            Event::Key(Key::Delete | Key::Backspace, _) if self.removable => {
                cx.emit(Action::Dismiss);
                true
            }
            Event::Item(_) => {
                self.activate(cx);
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        Access { checked: self.checked.map(Checked::from), ..Access::new(Role::Button, &self.text) }
    }

    fn access_in(&self, env: &Env) -> Access {
        // a button is read as a single thing: the mark cannot be one more
        let description = if self.removable { env.words.delete_removes.clone() } else { String::new() };
        Access { description, ..self.access() }
    }
}

/// Smallest width left for typing beside the chips, in logical pixels.
const INPUT_MIN: i32 = 60;

/// A field whose value is a list of chips, typed one at a time.
///
/// Enter adds what is typed; Backspace at the start removes the last chip;
/// Left goes into the chips, where Delete or Backspace removes one. Emits
/// [`Action::Edit`] when the list changes.
#[derive(Clone, Debug)]
pub struct ChipField {
    frame: Frame,
    chips: Vec<String>,
    editor: Editor,
    /// The chip the keyboard is on; `None` in the text.
    at: Option<usize>,
    scroll: i32,
    dragging: bool,
    blink: Blink,
}

impl ChipField {
    /// Without chips.
    pub fn new(label: &str) -> ChipField {
        ChipField { frame: Frame::new(label), chips: Vec::new(), editor: Editor::default(), at: None, scroll: 0, dragging: false, blink: Blink::default() }
    }

    /// Starting chips.
    pub fn chips<S: AsRef<str>>(mut self, chips: impl IntoIterator<Item = S>) -> ChipField {
        self.chips = chips.into_iter().map(|s| s.as_ref().into()).collect();
        self
    }

    /// Width it asks for.
    pub fn width(mut self, px: i32) -> ChipField {
        self.frame.width = px;
        self
    }

    /// A line below the field.
    pub fn helper(mut self, text: &str) -> ChipField {
        self.frame.helper = text.into();
        self
    }

    /// What a screen reader says in place of the label: for a field whose
    /// visible name is elsewhere.
    pub fn named(mut self, name: &str) -> ChipField {
        self.frame.name = name.into();
        self
    }

    /// It has to be filled. Assistive technology is told; the label says it to
    /// the others, in the way of the app.
    pub fn required(mut self) -> ChipField {
        self.frame.required = true;
        self
    }

    /// The chips.
    pub fn values(&self) -> &[String] {
        &self.chips
    }

    /// What is typed and not yet added.
    pub fn typed(&self) -> &str {
        self.editor.text()
    }

    /// Replaces the chips.
    pub fn set_chips<S: AsRef<str>>(&mut self, chips: impl IntoIterator<Item = S>) {
        self.chips = chips.into_iter().map(|s| s.as_ref().into()).collect();
        self.at = None;
    }

    /// Chip rectangles, the input rectangle and the height of the content, for
    /// a box of this width with its value starting at `(x, y)`.
    fn flow(&self, env: &mut Env, x: i32, y: i32, width: i32) -> (Vec<Rect>, Rect, i32) {
        let (h, gap) = (chip_height(env), env.size(Size::Gap) / 2);
        let (mut cx, mut cy) = (0, 0);
        let mut rects = Vec::new();
        for chip in &self.chips {
            let w = chip_width(env, chip, false, true).min(width);
            if cx > 0 && cx + w > width {
                (cx, cy) = (0, cy + h + gap);
            }
            rects.push([x + cx, y + cy, x + cx + w, y + cy + h]);
            cx += w + gap;
        }
        if cx > 0 && width - cx < env.px(INPUT_MIN) {
            (cx, cy) = (0, cy + h + gap);
        }
        (rects, [x + cx, y + cy, x + width, y + cy + h], cy + h)
    }

    /// Height of the box in a field `width` wide, and the space above the first
    /// line.
    fn box_height(&self, env: &mut Env, width: i32) -> (i32, i32) {
        let pad = env.size(Size::FieldPad);
        let content = self.flow(env, 0, 0, width - 2 * pad).2;
        let floating = match self.frame.kind {
            _ if !self.frame.inside(env) => 0,
            FieldKind::Filled => env.line(TextRole::Small),
            // half of the label is inside the box, over the first line
            _ => env.line(TextRole::Small) / 2,
        };
        let one = chip_height(env);
        let margin = (mid(floating, self.frame.line_box(env), one) - floating).max(env.px(4));
        (content + floating + 2 * margin, floating + margin)
    }

    fn places(&self, env: &mut Env, r: Rect) -> (Vec<Rect>, Rect) {
        let (height, top) = self.box_height(env, r[2] - r[0]);
        let b = self.frame.boxes(env, r, height).boxed;
        let pad = env.size(Size::FieldPad);
        let (chips, input, _) = self.flow(env, b[0] + pad, b[1] + top, b[2] - b[0] - 2 * pad);
        (chips, input)
    }

    fn follow(&mut self, env: &mut Env, r: Rect) {
        let input = self.places(env, r).1;
        let caret = x_of(env, self.editor.text(), self.editor.caret());
        let width = env.width(TextRole::Body, self.editor.text());
        self.scroll = scroll_for(env, self.scroll, caret, width, input[2] - input[0]);
    }

    fn add(&mut self, cx: &mut EventCx<'_>) -> bool {
        let text = self.editor.text().trim();
        if text.is_empty() {
            return false;
        }
        self.chips.push(text.into());
        self.editor.set("");
        cx.emit(Action::Edit);
        cx.relayout();
        true
    }

    fn remove(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if i < self.chips.len() {
            self.chips.remove(i);
            self.at = self.at.and_then(|_| (!self.chips.is_empty()).then(|| i.min(self.chips.len() - 1)));
            cx.emit(Action::Edit);
            cx.relayout();
        }
    }

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods) -> bool {
        if let Some(i) = self.at {
            match key {
                Key::Left => self.at = Some(i.saturating_sub(1)),
                Key::Right => self.at = (i + 1 < self.chips.len()).then_some(i + 1),
                Key::Home => self.at = Some(0),
                Key::End | Key::Escape => self.at = None,
                Key::Delete | Key::Backspace => self.remove(cx, i),
                Key::Enter | Key::Space => {}
                _ => return false,
            }
            self.blink.restart(cx);
            return true;
        }
        let at_start = self.editor.selection() == (0, 0);
        match key {
            Key::Enter => return self.add(cx),
            Key::Backspace if at_start && !self.chips.is_empty() => self.remove(cx, self.chips.len() - 1),
            Key::Left if at_start && !mods.shift && !self.chips.is_empty() => self.at = Some(self.chips.len() - 1),
            _ => {
                if self.editor.key(cx, key, mods, false, false).is_none() {
                    return false;
                }
                self.follow(cx.env, cx.rect);
            }
        }
        self.blink.restart(cx);
        true
    }
}

impl Widget for ChipField {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let width = cx.px(self.frame.width).min(max.0);
        let height = self.box_height(cx.env, width).0;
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
        let height = self.box_height(cx.env, r[2] - r[0]).0;
        let b = self.frame.boxes(cx.env, r, height);
        let state = self.frame.state(cx.state, cx.focused);
        let pad = cx.size(Size::FieldPad);
        let raised = cx.focused || !self.chips.is_empty() || !self.editor.text().is_empty();
        self.frame.paint(cx, &b, state, raised, b.boxed[0] + pad);
        if b.inside && !raised {
            return;
        }
        let (chips, input) = self.places(cx.env, r);
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, b.boxed));
        for (i, (text, q)) in self.chips.iter().zip(chips).enumerate() {
            let st = state
                .only(State::ACTIVE.with(State::DISABLED))
                .when(cx.focused && self.at == Some(i), State::FOCUSED);
            paint_chip(cx, q, st, text, None, true);
        }
        let color = cx.label(Common::Field { kind: self.frame.kind, notch: None }, state);
        let writing = cx.focused && self.at.is_none();
        let caret = (writing && self.blink.shown()).then(|| self.editor.caret());
        let selection = if writing { self.editor.selection() } else { (0, 0) };
        Line { text: self.editor.text(), area: input, scroll: if writing { self.scroll } else { 0 }, selection, caret, color, joined: false }.paint(cx);
        cx.target.set_clip(old);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { x, y, count, mods, button: Pointer::Main, .. } => {
                let (chips, input) = self.places(cx.env, cx.rect);
                if let Some(i) = chips.iter().position(|q| contains(*q, x, y)) {
                    if pieces(cx.env, chips[i], false, true).remove.is_some_and(|q| contains(q, x, y)) {
                        self.at = None;
                        self.remove(cx, i);
                    } else {
                        self.at = Some(i);
                    }
                } else {
                    self.at = None;
                    let at = byte_at(cx.env, self.editor.text(), x - input[0] + self.scroll);
                    self.dragging = self.editor.press(at, count, mods.shift, false);
                }
                self.blink.restart(cx);
                true
            }
            Event::Move { x, .. } if self.dragging => {
                let input = self.places(cx.env, cx.rect).1;
                let at = byte_at(cx.env, self.editor.text(), x - input[0] + self.scroll);
                self.editor.move_to(at, true);
                self.follow(cx.env, cx.rect);
                self.blink.restart(cx);
                true
            }
            Event::Up { .. } => {
                self.dragging = false;
                true
            }
            Event::Key(key, mods) => self.key(cx, key, mods),
            // Space does nothing on a chip, nor does it go to the text
            Event::Text(' ') if self.at.is_some() => true,
            Event::Text(c) => {
                self.at = None;
                self.editor.insert(c.encode_utf8(&mut [0; 4]));
                self.follow(cx.env, cx.rect);
                self.blink.restart(cx);
                true
            }
            // a chip, or the mark that removes it
            Event::Item(i) if i >= self.chips.len() => {
                self.remove(cx, i - self.chips.len());
                true
            }
            Event::Item(i) | Event::Access(Some(i), AccessAction::Focus) if i < self.chips.len() => {
                self.at = Some(i);
                self.blink.restart(cx);
                true
            }
            Event::Access(None, AccessAction::Select(anchor, caret)) => {
                self.at = None;
                self.editor.select(anchor, caret);
                self.follow(cx.env, cx.rect);
                self.blink.restart(cx);
                true
            }
            Event::Focus(on) => {
                if on {
                    self.blink.restart(cx);
                    self.follow(cx.env, cx.rect);
                } else {
                    self.scroll = 0;
                    self.at = None;
                    self.dragging = false;
                    self.blink.stop();
                    cx.redraw();
                }
                true
            }
            Event::Tick => {
                let input = self.places(cx.env, cx.rect).1;
                let caret = caret_rect(cx.env, input, self.scroll, self.editor.text(), self.editor.caret());
                self.blink.tick(cx, caret);
                true
            }
            _ => false,
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        self.at = None;
        self.editor.insert(text);
        self.follow(cx.env, cx.rect);
        self.blink.restart(cx);
    }

    fn access(&self) -> Access {
        Access { active_item: self.at, ..self.frame.text_access(Role::TextField, self.editor.text(), "") }
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        let (input, text) = (self.places(env, r).1, self.editor.text());
        let ((from, to), caret) = (self.editor.selection(), self.editor.caret());
        // with the keyboard on a chip the text is shown from its start
        let scroll = if self.at.is_none() { self.scroll } else { 0 };
        let line = access_line(env, text, (0, text.len()), input[0] - scroll, (input[1], input[3]));
        Some(AccessText { anchor: if caret == from { to } else { from }, caret, lines: alloc::vec![line] })
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let n = self.chips.len();
        let mut out = Vec::with_capacity(2 * n);
        for (index, (rect, text)) in self.places(env, r).0.into_iter().zip(&self.chips).enumerate() {
            let mut access = Access::new(Role::ListItem, text);
            access.position = Some((index as u32 + 1, n as u32));
            access.description = env.words.delete_removes.clone();
            out.push(AccessItem { index, rect, depth: 0, access });
            if let Some(rect) = pieces(env, rect, false, true).remove {
                let access = Access { description: text.clone(), ..Access::new(Role::Button, &env.words.remove) };
                out.push(AccessItem { index: n + index, rect, depth: 1, access });
            }
        }
        out
    }
}
