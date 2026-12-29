// SPDX-License-Identifier: MPL-2.0

//! Chips and the field that holds them.

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer as Tracked, Track};
use uui_controls::{Icon, draw_avatar, draw_icon, draw_mark_button};
use uui_core::shape::{contains, intersect};
use uui_core::{Button as Pointer, *};
use uui_overlays::{MenuEntry, MenuPopup};

use crate::edit::Editor;
use crate::field::{Blink, Frame, Line};

/// What is at the start of a chip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum Lead {
    #[default]
    Nothing,
    Icon(Icon),
    /// The initials of its text.
    Person,
}

/// What a chip is made of, for its measures.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Make {
    pub lead: Lead,
    /// The mark that removes it, or the one that opens its menu.
    pub tail: Option<Icon>,
    /// An entered value, and not a filter or an action.
    pub input: bool,
}

/// Places of the pieces of a chip.
pub(crate) struct Pieces {
    lead: Option<Rect>,
    text: Rect,
    pub tail: Option<Rect>,
}

/// The check mark of a filter that makes room for itself, for the tree that moves it.
const LEAD: u8 = 0;

impl Make {
    /// Space at each end, and what the things there take with the space beside them.
    fn ends(self, env: &Env) -> [(i32, i32); 2] {
        let m = env.chip();
        let bare = if self.input { m.pad_input } else { m.pad };
        let lead = match self.lead {
            Lead::Nothing => (bare, 0),
            Lead::Icon(_) => (m.pad_icon, m.icon + m.gap),
            Lead::Person => (m.pad_picture, m.picture + m.gap),
        };
        [lead, if self.tail.is_some() { (m.pad_icon, m.icon + m.gap) } else { (bare, 0) }]
    }

    pub fn width(self, env: &mut Env, text: &str) -> i32 {
        self.ends(env).iter().map(|e| e.0 + e.1).sum::<i32>() + env.width(TextRole::Chip, text)
    }

    pub fn pieces(self, env: &Env, r: Rect) -> Pieces {
        let (m, [lead, tail]) = (env.chip(), self.ends(env));
        let (left, right) = (r[0] + lead.0, r[2] - tail.0);
        Pieces {
            lead: (lead.1 > 0).then(|| [left, r[1], left + lead.1 - m.gap, r[3]]),
            text: [left + lead.1, r[1], right - tail.1, r[3]],
            tail: (tail.1 > 0).then(|| [right - m.icon, r[1], right, r[3]]),
        }
    }

    fn paint_lead(self, cx: &mut Paint<'_>, part: Common, state: State, text: &str, q: Rect) {
        match self.lead {
            Lead::Nothing => {}
            Lead::Icon(icon) => {
                let color = cx.label(part, state);
                draw_icon(cx.target, icon, q, q[2] - q[0], color, false);
            }
            Lead::Person => draw_avatar(cx, text, q, state),
        }
    }

    /// `tail` is the state of the mark, which is not that of the chip.
    fn paint_tail(self, cx: &mut Paint<'_>, part: Common, (state, tail): (State, State), q: Rect) {
        if let Some(icon) = self.tail {
            let ink = cx.label(part, state);
            draw_mark_button(cx, icon, q, tail, ink);
        }
    }

    /// What of a chip belongs to its mark: all that is after the text.
    pub fn tail_area(self, env: &Env, r: Rect) -> Option<Rect> {
        self.pieces(env, r).tail.map(|q| [q[0] - env.chip().gap, r[1], r[2], r[3]])
    }

    pub fn paint(self, cx: &mut Paint<'_>, part: Common, r: Rect, (state, tail): (State, State), text: &str) {
        cx.common_around(part, r, state, self.tail_area(cx.env, r));
        self.paint_inside(cx, part, r, (state, tail), text);
    }

    /// What is in it, right after its container.
    pub fn paint_inside(self, cx: &mut Paint<'_>, part: Common, r: Rect, (state, tail): (State, State), text: &str) {
        let p = self.pieces(cx.env, r);
        if let Some(q) = p.lead {
            self.paint_lead(cx, part, state, text, q);
        }
        cx.label_text(TextRole::Chip, part, state, text, p.text, Align::Start);
        if let Some(q) = p.tail {
            self.paint_tail(cx, part, (state, tail), q);
        }
    }
}

/// Height of a chip.
pub(crate) fn chip_height(env: &Env) -> i32 {
    env.chip().height.max(env.line(TextRole::Chip))
}

/// The part of a chip: with its form only when it has one.
pub(crate) fn chip_part(form: ChipForm) -> Common {
    if form == ChipForm::default() { Common::Chip } else { Common::FormedChip(form) }
}

/// A chip of a field: an entered value that can be removed.
const VALUE: Make = Make { lead: Lead::Nothing, tail: Some(Icon::Close), input: true };

/// A compact action, filter or entered value.
///
/// A filter chip emits [`Action::Toggle`]; the others [`Action::Click`]. The
/// remove mark, Delete and Backspace emit [`Action::Dismiss`]: the app removes
/// the chip. One with a menu emits `Command(n)` for the chosen entry; the mark at
/// its end opens it, and so does Down. The mark is a button of its own, with its own
/// states: Tab or Right goes to it, and Shift+Tab or Left comes back.
#[derive(Clone, Debug)]
pub struct Chip {
    text: String,
    icon: Option<Icon>,
    person: bool,
    elevated: bool,
    checked: Option<bool>,
    removable: bool,
    menu: Vec<MenuEntry>,
    /// The name of the mark that opens it.
    more: String,
    open: bool,
    /// The keyboard is on that mark.
    second: bool,
    track: Track<Piece>,
}

/// What a point of a chip is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Piece {
    Body,
    Tail,
}

impl Chip {
    /// An action chip. The page of Material asks for an extra small button in its place.
    pub fn new(text: &str) -> Chip {
        Chip { text: text.into(), icon: None, person: false, elevated: false, checked: None, removable: false, menu: Vec::new(), more: String::new(), open: false, second: false, track: Track::default() }
    }

    /// An icon before the text.
    pub fn icon(mut self, icon: Icon) -> Chip {
        self.icon = Some(icon);
        self
    }

    /// It stands for the person of its text, whose initials come before it.
    pub fn person(mut self) -> Chip {
        self.person = true;
        self
    }

    /// Raised by a shadow in the place of its outline, over a background that is not plain.
    pub fn elevated(mut self) -> Chip {
        self.elevated = true;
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

    /// With a mark at its end that opens more choices, such as the kinds of a filter. It takes the place of the remove mark. `name` is
    /// that of the mark for assistive technology, to which the chip is two buttons; Left and Right go from one to the other.
    pub fn menu(mut self, name: &str, entries: Vec<MenuEntry>) -> Chip {
        self.more = name.into();
        self.menu = entries;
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

    fn part(&self) -> Common {
        chip_part(ChipForm { elevated: self.elevated, person: self.person, toggle: self.checked.is_some() })
    }

    fn make(&self) -> Make {
        let lead = match self.icon {
            // a chosen filter shows a check mark in the place of its icon
            _ if self.is_checked() => Lead::Icon(Icon::Check),
            _ if self.person => Lead::Person,
            Some(icon) => Lead::Icon(icon),
            None => Lead::Nothing,
        };
        let tail = if !self.menu.is_empty() { Some(Icon::Chevron) } else { self.removable.then_some(Icon::Close) };
        Make { lead, tail, input: self.checked.is_none() && (self.removable || self.person) }
    }

    /// The mark comes and goes: a chip that has something at its start in both states does not move.
    fn grows(&self) -> bool {
        self.checked.is_some() && self.icon.is_none() && !self.person
    }

    /// The chip without the mark and with it.
    fn ways(&self) -> [Make; 2] {
        let now = self.make();
        if !self.grows() {
            return [now; 2];
        }
        [Make { lead: Lead::Nothing, ..now }, Make { lead: Lead::Icon(Icon::Check), ..now }]
    }

    /// The mark is uncovered from the start, and the text goes to its side.
    fn paint_moving(&self, cx: &mut Paint<'_>, (state, tail): (State, State), share: i32) {
        let (r, part, [bare, whole]) = (cx.rect, self.part(), self.ways());
        cx.common_around(part, r, state, whole.tail_area(cx.env, r));
        let (with, without) = (whole.pieces(cx.env, r), bare.pieces(cx.env, r));
        let left = between(without.text[0], with.text[0], share);
        let clip = cx.target.clip();
        if let Some(q) = with.lead {
            cx.target.set_clip(intersect(clip, [q[0], q[1], q[0] + part_of(q[2] - q[0], share), q[3]]));
            whole.paint_lead(cx, part, state, &self.text, q);
            cx.target.set_clip(clip);
        }
        cx.label_text(TextRole::Chip, part, state, &self.text, [left, r[1], with.text[2], r[3]], Align::Start);
        if let Some(q) = with.tail {
            whole.paint_tail(cx, part, (state, tail), q);
        }
    }

    /// The mark at the end is there: the chip is two buttons.
    fn has_tail(&self) -> bool {
        self.removable || !self.menu.is_empty()
    }

    /// The state of the chip, and that of its mark.
    fn states(&self, whole: State) -> (State, State) {
        let on = |s: State| s.when(self.is_checked(), State::CHECKED);
        if !self.has_tail() {
            return (on(whole), State::NONE);
        }
        let of = |piece, ring| self.track.state(whole, whole.at_rest(), piece).when(ring && whole.has(State::FOCUSED), State::FOCUSED);
        (on(of(Piece::Body, !self.second)), of(Piece::Tail, self.second))
    }

    fn activate_tail(&mut self, cx: &mut EventCx<'_>) {
        if self.menu.is_empty() {
            cx.emit(Action::Dismiss);
        } else if self.open {
            self.hide(cx);
        } else {
            self.show(cx, Some(true));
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

    fn show(&mut self, cx: &mut EventCx<'_>, mark: Option<bool>) {
        cx.open(MenuPopup::new(self.menu.clone()).named(&self.text).marked(mark), MenuPopup::layer_below(cx.rect));
        self.open = true;
        cx.redraw();
    }

    fn hide(&mut self, cx: &mut EventCx<'_>) {
        cx.close_owned();
        self.open = false;
        cx.redraw();
    }
}

impl Widget for Chip {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let share = cx.share(LEAD, Animation::Expand, Part::Common(self.part()), self.is_checked()).clamp(0, ONE);
        let [bare, whole] = self.ways().map(|m| m.width(cx.env, &self.text));
        ((bare + part_of(whole - bare, share)).min(max.0), chip_height(cx.env))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let state = self.states(cx.state);
        let share = cx.share(LEAD, Animation::Expand, Part::Common(self.part()), self.is_checked(), cx.rect).clamp(0, ONE);
        if self.grows() && share != if self.is_checked() { ONE } else { 0 } {
            return self.paint_moving(cx, state, share);
        }
        self.make().paint(cx, self.part(), cx.rect, state, &self.text);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let r = cx.rect;
        let tail = self.make().tail_area(cx.env, r);
        let at = |x, y| contains(r, x, y).then(|| if tail.is_some_and(|q| contains(q, x, y)) { Piece::Tail } else { Piece::Body });
        if let Some(pointer) = self.track.pointer(cx, event, at) {
            if let Tracked::Down(piece) = pointer {
                // from here on the keyboard is where the press was
                self.second = piece == Piece::Tail;
            }
            match pointer {
                Tracked::Down(Piece::Tail) if self.open => self.hide(cx),
                Tracked::Down(Piece::Tail) if !self.menu.is_empty() => self.show(cx, None),
                Tracked::Activate(Piece::Body) => self.activate(cx),
                Tracked::Activate(Piece::Tail) if self.menu.is_empty() => cx.emit(Action::Dismiss),
                _ => {}
            }
            return true;
        }
        match event {
            Event::Key(Key::Enter | Key::Space, m) if !(m.ctrl || m.alt || m.meta) => {
                if self.second && self.has_tail() { self.activate_tail(cx) } else { self.activate(cx) }
            }
            Event::Key(key @ (Key::Left | Key::Right), m) if self.has_tail() && !(m.ctrl || m.alt || m.meta) => {
                self.second = key == Key::Right;
                cx.redraw();
            }
            Event::Key(Key::Tab, m) if self.has_tail() && self.second == m.shift => {
                self.second = !m.shift;
                cx.redraw();
            }
            // Shift+Tab comes to the mark first
            Event::Focus(on) => {
                self.second = on && self.has_tail() && cx.env.comes_back();
                return false;
            }
            Event::Item(1) if self.has_tail() => self.activate_tail(cx),
            Event::Access(Some(i), AccessAction::Focus) if self.has_tail() => {
                self.second = i == 1;
                cx.redraw();
            }
            Event::Key(Key::Down, _) if !self.menu.is_empty() => self.show(cx, Some(true)),
            Event::Key(Key::Delete | Key::Backspace, _) if self.removable => cx.emit(Action::Dismiss),
            Event::Item(_) => self.activate(cx),
            Event::Access(Some(1), what @ (AccessAction::Expand | AccessAction::Collapse)) if !self.menu.is_empty() => match (what, self.open) {
                (AccessAction::Expand, false) => self.show(cx, Some(true)),
                (AccessAction::Collapse, true) => self.hide(cx),
                _ => {}
            },
            Event::Layer(action) => {
                self.open = false;
                if let Action::Command(n) = action {
                    cx.emit(Action::Command(n));
                }
                cx.redraw();
            }
            _ => return false,
        }
        true
    }

    fn access(&self) -> Access {
        if self.has_tail() {
            return Access { active_item: Some(usize::from(self.second)), vertical: Some(false), ..Access::new(Role::Group, &self.text) };
        }
        Access { checked: self.checked.map(Checked::from), ..Access::new(Role::Button, &self.text) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let Some(tail) = self.make().tail_area(env, r) else { return Vec::new() };
        let mut chip = Access { checked: self.checked.map(Checked::from), ..Access::new(Role::Button, &self.text) };
        let mark = if self.menu.is_empty() {
            chip.description.clone_from(&env.words.delete_removes);
            Access { description: self.text.clone(), ..Access::new(Role::Button, &env.words.remove) }
        } else {
            Access { popup: Some(Popup::Menu), expanded: Some(self.open), ..Access::new(Role::Button, &self.more) }
        };
        [(chip, [r[0], r[1], tail[0], r[3]]), (mark, tail)].into_iter().enumerate().map(|(index, (access, rect))| AccessItem { index, rect, depth: 0, access }).collect()
    }
}

/// Smallest width left for typing beside the chips, in logical pixels.
const INPUT_MIN: i32 = 60;

/// A field whose value is a list of chips, typed one at a time.
///
/// Enter adds what is typed. Backspace at the start goes to the last chip, and there it removes it and
/// goes to the one before: held, it takes one after the other. The arrows go from chip to chip and back to
/// the text, and Tab from a chip to the mark that removes it. Delete removes too, and stays in the place.
/// Emits [`Action::Edit`] when the list changes.
#[derive(Clone, Debug)]
pub struct ChipField {
    frame: Frame,
    chips: Vec<String>,
    editor: Editor,
    /// The chip the keyboard is on; `None` in the text.
    at: Option<usize>,
    /// On its mark, and not on the chip.
    second: bool,
    /// A press put it there, and no ring shows it yet.
    quiet: bool,
    /// Space removed a chip, and its character is still to come.
    spaced: bool,
    track: Track<(usize, Piece)>,
    /// While it is written in.
    scroll: Option<i32>,
    dragging: bool,
    blink: Blink,
}

impl ChipField {
    /// Without chips.
    pub fn new(label: &str) -> ChipField {
        ChipField { frame: Frame::new(label), chips: Vec::new(), editor: Editor::default(), at: None, second: false, quiet: false, spaced: false, track: Track::default(), scroll: None, dragging: false, blink: Blink::default() }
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
        self.go(None);
        self.track = Track::default();
    }

    /// The keyboard goes to a chip, or to the text.
    fn go(&mut self, at: Option<usize>) {
        (self.at, self.second, self.quiet) = (at, false, false);
    }

    /// Chip rectangles, the input rectangle and the height of the content, for
    /// a box of this width with its value starting at `(x, y)`.
    fn flow(&self, env: &mut Env, x: i32, y: i32, width: i32) -> (Vec<Rect>, Rect, i32) {
        let (h, gap) = (chip_height(env), env.size(Size::Gap) / 2);
        let (mut cx, mut cy) = (0, 0);
        let mut rects = Vec::new();
        for chip in &self.chips {
            let w = VALUE.width(env, chip).min(width);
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
        let line = self.line(env, r);
        let map = line.map(env);
        self.scroll = line.follow(env, &map, self.editor.place());
    }

    /// What is being typed, in a field at `r`.
    fn line(&self, env: &mut Env, r: Rect) -> Line<'_> {
        let input = self.places(env, r).1;
        // with the keyboard on a chip the text is shown from its start
        Line::alone(env, self.editor.text().into(), input, self.scroll.filter(|_| self.at.is_none()))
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

    /// The keyboard, when it is on a chip, goes to the one before (`back`) or to that which takes the place.
    fn remove(&mut self, cx: &mut EventCx<'_>, i: usize, back: bool) {
        if i < self.chips.len() {
            self.chips.remove(i);
            let next = if back { i.saturating_sub(1) } else { i };
            self.go(self.at.and_then(|_| Some(next.min(self.chips.len().checked_sub(1)?))));
            // another one is under the pointer
            self.track = Track::default();
            cx.emit(Action::Edit);
            cx.relayout();
        }
    }

    fn key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods) -> bool {
        self.spaced = false;
        if let Some(i) = self.at {
            match key {
                // the first one only shows where the press had put it
                Key::Delete | Key::Backspace if self.quiet => self.quiet = false,
                Key::Delete | Key::Backspace => self.remove(cx, i, key == Key::Backspace),
                Key::Enter | Key::Space if self.second => {
                    self.remove(cx, i, false);
                    self.spaced = key == Key::Space;
                }
                Key::Enter | Key::Space => {}
                // from the mark to its chip
                Key::Left if self.second => self.go(Some(i)),
                Key::Left => self.go(Some(i.saturating_sub(1))),
                Key::Right => self.go((i + 1 < self.chips.len()).then_some(i + 1)),
                Key::Home => self.go(Some(0)),
                Key::End | Key::Escape => self.go(None),
                Key::Tab if self.second == mods.shift => (self.second, self.quiet) = (!mods.shift, false),
                _ => return false,
            }
            self.blink.restart(cx);
            return true;
        }
        let at_start = self.editor.selection() == (0, 0);
        match key {
            Key::Enter => return self.add(cx),
            Key::Backspace if at_start && !self.chips.is_empty() => self.go(Some(self.chips.len() - 1)),
            Key::Left if !mods.shift && !self.chips.is_empty() && self.editor.at_start(cx.env) => self.go(Some(self.chips.len() - 1)),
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
        if self.track.hot.is_some() { Cursor::Arrow } else { Cursor::Text }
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
        let chips = self.places(cx.env, r).0;
        let old = cx.target.clip();
        cx.target.set_clip(intersect(old, b.boxed));
        for (i, (text, q)) in self.chips.iter().zip(chips).enumerate() {
            let rest = state.only(State::ACTIVE.with(State::DISABLED));
            // only after a key: the field itself shows that it has the keyboard
            let ring = cx.state.has(State::FOCUSED) && self.at == Some(i);
            let of = |piece, on| self.track.state(cx.state, rest, (i, piece)).when(ring && on, State::FOCUSED);
            VALUE.paint(cx, Common::Chip, q, (of(Piece::Body, !self.second), of(Piece::Tail, self.second)), text);
        }
        let color = cx.label(Common::Field { kind: self.frame.kind, notch: None }, state);
        let writing = cx.focused && self.at.is_none();
        let caret = (writing && self.blink.shown()).then(|| self.editor.place());
        let selection = if writing { self.editor.selection() } else { (0, 0) };
        self.line(cx.env, r).paint(cx, selection, caret, color);
        cx.target.set_clip(old);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        if !self.dragging && matches!(event, Event::Down { .. } | Event::Move { .. } | Event::Up { .. } | Event::Leave) {
            let marks: Vec<(Rect, Option<Rect>)> = self.places(cx.env, cx.rect).0.into_iter().map(|q| (q, VALUE.tail_area(cx.env, q))).collect();
            let at = |x, y| {
                let i = marks.iter().position(|m| contains(m.0, x, y))?;
                Some((i, if marks[i].1.is_some_and(|q| contains(q, x, y)) { Piece::Tail } else { Piece::Body }))
            };
            match self.track.pointer(cx, event, at) {
                Some(Tracked::Down((i, piece))) => {
                    self.go((piece == Piece::Body).then_some(i));
                    self.quiet = self.at.is_some();
                    self.blink.restart(cx);
                    return true;
                }
                Some(Tracked::Activate((i, Piece::Tail))) => {
                    self.remove(cx, i, false);
                    self.blink.restart(cx);
                    return true;
                }
                Some(Tracked::Activate(_) | Tracked::Used) => return true,
                Some(Tracked::Pass) | None => {}
            }
        }
        match event {
            Event::Down { x, count, mods, button: Pointer::Main, .. } => {
                self.go(None);
                let at = self.line(cx.env, cx.rect).place_at(cx.env, x);
                self.dragging = self.editor.press(at, count, mods.shift, false);
                self.blink.restart(cx);
                true
            }
            Event::Move { x, .. } if self.dragging => {
                let at = self.line(cx.env, cx.rect).place_at(cx.env, x);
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
            Event::Text(' ') if core::mem::take(&mut self.spaced) || self.at.is_some() => true,
            Event::Text(c) => {
                self.go(None);
                self.editor.insert(c.encode_utf8(&mut [0; 4]));
                self.follow(cx.env, cx.rect);
                self.blink.restart(cx);
                true
            }
            // a chip, or the mark that removes it
            Event::Item(i) if i >= self.chips.len() => {
                self.remove(cx, i - self.chips.len(), false);
                true
            }
            Event::Item(i) | Event::Access(Some(i), AccessAction::Focus) if i < self.chips.len() => {
                self.go(Some(i));
                self.blink.restart(cx);
                true
            }
            Event::Access(Some(i), AccessAction::Focus) if i < 2 * self.chips.len() => {
                self.go(Some(i - self.chips.len()));
                self.second = true;
                self.blink.restart(cx);
                true
            }
            Event::Access(None, AccessAction::Select(anchor, caret)) => {
                self.go(None);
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
                    self.scroll = None;
                    self.go(None);
                    self.dragging = false;
                    self.blink.stop();
                    cx.redraw();
                }
                true
            }
            Event::Tick => {
                let caret = self.line(cx.env, cx.rect).caret_rect(cx.env, self.editor.place());
                self.blink.tick(cx, caret);
                true
            }
            _ => false,
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        self.go(None);
        self.editor.insert(text);
        self.follow(cx.env, cx.rect);
        self.blink.restart(cx);
    }

    fn access(&self) -> Access {
        Access { active_item: self.at.map(|i| if self.second { self.chips.len() + i } else { i }), ..self.frame.text_access(Role::TextField, self.editor.text(), "") }
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        let line = self.line(env, r);
        Some(AccessText { anchor: self.editor.anchor(), caret: self.editor.caret(), x: line.caret_rect(env, self.editor.place())[0], lines: alloc::vec![line.access(env, self.editor.text(), 0)] })
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let n = self.chips.len();
        let mut out = Vec::with_capacity(2 * n);
        for (index, (rect, text)) in self.places(env, r).0.into_iter().zip(&self.chips).enumerate() {
            let mut access = Access::new(Role::ListItem, text);
            access.position = Some((index as u32 + 1, n as u32));
            access.description = env.words.delete_removes.clone();
            out.push(AccessItem { index, rect, depth: 0, access });
            if let Some(rect) = VALUE.pieces(env, rect).tail {
                let access = Access { description: text.clone(), ..Access::new(Role::Button, &env.words.remove) };
                out.push(AccessItem { index: n + index, rect, depth: 1, access });
            }
        }
        out
    }
}
