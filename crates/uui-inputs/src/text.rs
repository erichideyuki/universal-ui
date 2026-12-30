// SPDX-License-Identifier: MPL-2.0

//! One-line fields: text, search and number (WAI-ARIA "textbox", "searchbox"
//! and "spinbutton" patterns).

use alloc::borrow::Cow;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::{Icon, draw_icon};
use uui_core::{Button as Pointer, shape::contains, *};

use crate::edit::{Case, Edited, Editor, Place};
use crate::field::{Blink, Boxes, Frame, Line};

/// Character shown for each one of a password.
const BULLET: char = '•';

/// Buttons an owner draws at the end of the box.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Reserve {
    None,
    /// The two spin buttons.
    Spin,
    /// The drop button of a combo box.
    Drop,
}

/// A field with one line of text.
///
/// Emits [`Action::Edit`] when the user changes the text. Enter is left to the
/// parents (the default button of a dialog).
#[derive(Clone, Debug)]
pub struct TextField {
    pub(crate) frame: Frame,
    pub(crate) editor: Editor,
    placeholder: String,
    password: bool,
    read_only: bool,
    leading: Option<Icon>,
    trailing: Option<(Icon, String)>,
    /// Space kept at the end of the box for the owner's own buttons.
    pub(crate) reserve: Reserve,
    /// While it is written in.
    scroll: Option<i32>,
    dragging: bool,
    blink: Blink,
    over: bool,
    /// How the line was when it was last painted with its caret.
    drawn: Cell<Option<Drawn>>,
}

/// What of a line that is written in is on the screen, and what a key may have left there since.
#[derive(Clone, Copy, Debug)]
struct Drawn {
    empty: bool,
    /// Its letters stay in their places. An accent of its own goes over the letter before it.
    ascii: bool,
    scroll: Option<i32>,
    /// From the first byte of the caret and the selection to the last one.
    from: usize,
    to: usize,
    /// Of the text.
    width: i32,
}

impl TextField {
    /// An empty field; the label may be empty.
    pub fn new(label: &str) -> TextField {
        TextField {
            frame: Frame::new(label),
            editor: Editor::default(),
            placeholder: String::new(),
            password: false,
            read_only: false,
            leading: None,
            trailing: None,
            reserve: Reserve::None,
            scroll: None,
            dragging: false,
            blink: Blink::default(),
            over: false,
            drawn: Cell::new(None),
        }
    }

    /// Starting text.
    pub fn text(mut self, text: &str) -> TextField {
        self.editor.set(text);
        self
    }

    /// Text shown while it is empty.
    pub fn placeholder(mut self, text: &str) -> TextField {
        self.placeholder = text.into();
        self
    }

    /// A line below the field.
    pub fn helper(mut self, text: &str) -> TextField {
        self.frame.helper = text.into();
        self
    }

    /// What a screen reader says in place of the label: for a field whose
    /// visible name is elsewhere.
    pub fn named(mut self, name: &str) -> TextField {
        self.frame.name = name.into();
        self
    }

    /// It has to be filled. Assistive technology is told; the label says it to
    /// the others, in the way of the app.
    pub fn required(mut self) -> TextField {
        self.frame.required = true;
        self
    }

    /// The direction the text is written in, where its first letter does not tell it: that of a path
    /// or of a code. The side it is aligned to is that of the window.
    pub fn direction(mut self, direction: Direction) -> TextField {
        self.editor.direction = direction;
        self
    }

    /// Hides the characters; copy and cut do nothing.
    pub fn password(mut self) -> TextField {
        self.password = true;
        self
    }

    /// Selects and copies, never changes.
    pub fn read_only(mut self) -> TextField {
        self.read_only = true;
        self
    }

    /// Most characters it takes.
    pub fn max_length(mut self, chars: usize) -> TextField {
        self.editor.max = Some(chars);
        self
    }

    /// The look of the box; outlined by default.
    pub fn kind(mut self, kind: FieldKind) -> TextField {
        self.frame.kind = kind;
        self
    }

    /// As high as a drop-down list, for an owner that opens one (a date field).
    pub fn drop_down(mut self) -> TextField {
        self.frame.height = Size::Select;
        self.frame.combo = true;
        self
    }

    /// Width it asks for; 200 by default.
    pub fn width(mut self, px: i32) -> TextField {
        self.frame.width = px;
        self
    }

    /// An icon before the text.
    pub fn leading(mut self, icon: Icon) -> TextField {
        self.leading = Some(icon);
        self
    }

    /// A button at the end of the box; the owner asks [`TextField::hits_trailing`].
    /// Alone, the field emits [`Action::Click`] when it is pressed, or with
    /// Alt+Down.
    pub fn trailing(mut self, icon: Icon, name: &str) -> TextField {
        self.trailing = Some((icon, name.into()));
        self
    }

    /// The text.
    pub fn value(&self) -> &str {
        self.editor.text()
    }

    /// Replaces the text; the caret goes to the end.
    pub fn set_text(&mut self, text: &str) {
        self.editor.set(text);
        self.scroll = None;
    }

    /// Puts `text` in place of the selection, as if it were pasted. True when the text changed.
    pub fn replace_selection(&mut self, text: &str) -> bool {
        self.editor.insert(text)
    }

    /// The last change can be taken back (or done again, when it was taken back).
    pub fn can_undo(&self) -> bool {
        self.editor.can_undo()
    }

    /// Takes back the last change; the next one does it again. True when there was one.
    pub fn undo(&mut self) -> bool {
        self.editor.undo()
    }

    /// There is nothing to undo from here on.
    pub fn forget_undo(&mut self) {
        self.editor.forget();
    }

    /// Whether the text can be read and not changed.
    pub fn set_read_only(&mut self, on: bool) {
        self.read_only = on;
    }

    /// Whether bullets take the place of the letters.
    pub fn set_password(&mut self, on: bool) {
        self.password = on;
        self.scroll = None;
    }

    /// Most characters the user can write; `None` is any number. What is there stays.
    pub fn set_max_length(&mut self, chars: Option<usize>) {
        self.editor.max = chars;
    }

    /// What is written from here on becomes capital or small letters.
    pub fn set_case(&mut self, case: Option<Case>) {
        self.editor.case = case;
    }

    /// Byte range of the selection; empty at the caret.
    pub fn selection(&self) -> (usize, usize) {
        self.editor.selection()
    }

    /// Selects a byte range; the caret goes to `to`.
    pub fn select(&mut self, from: usize, to: usize) {
        self.editor.select(from, to);
    }

    /// The error shown below, which also marks the box.
    pub fn error(&self) -> Option<&str> {
        self.frame.error.as_deref()
    }

    /// Sets or clears the error.
    pub fn set_error(&mut self, error: Option<&str>) {
        self.frame.error = error.map(Into::into);
    }

    /// Replaces the line below the field.
    pub fn set_helper(&mut self, text: &str) {
        self.frame.helper = text.into();
    }

    /// Whether the text cannot be changed.
    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// The box, without label and helper, in a field at `r`.
    pub fn box_rect(&self, env: &Env, r: Rect) -> Rect {
        self.boxes(env, r).boxed
    }

    fn boxes(&self, env: &Env, r: Rect) -> Boxes {
        self.frame.boxes(env, r, self.frame.line_box(env))
    }

    fn button_side(env: &Env, boxed: Rect) -> i32 {
        env.size(Size::IconButton).min(boxed[3] - boxed[1] - 2 * env.stroke(1))
    }

    fn trailing_rect(&self, env: &Env, r: Rect) -> Option<Rect> {
        self.trailing.as_ref()?;
        self.trailing_in(env, self.box_rect(env, r))
    }

    /// The same, in a box at `b`.
    fn trailing_in(&self, env: &Env, b: Rect) -> Option<Rect> {
        self.trailing.as_ref()?;
        let side = Self::button_side(env, b);
        let y = mid(b[1], b[3], side);
        // as far from the end as from the top, up to a point
        let end = b[2] - (y - b[1]).clamp(env.stroke(1), env.px(4));
        Some([end - side, y, end, y + side])
    }

    /// True when the point is on the trailing button of a field at `r`.
    pub fn hits_trailing(&self, env: &Env, r: Rect, x: i32, y: i32) -> bool {
        self.trailing_rect(env, r).is_some_and(|q| contains(q, x, y))
    }

    /// The place of the two spin buttons, one above the other, as far from the border as a drop button.
    fn spin_rect(&self, env: &Env, r: Rect) -> Rect {
        self.spin_in(env, self.box_rect(env, r))
    }

    /// The same, in a box at `boxed`.
    fn spin_in(&self, env: &Env, boxed: Rect) -> Rect {
        let b = self.frame.above_line(env, boxed, shape::inset(boxed, crate::select::button_inset(env)));
        [b[2] - env.size(Size::IconButtonWidth) * 3 / 4, b[1], b[2], b[3]]
    }

    /// The text as painted, and a byte position of the text in it.
    fn shown(&self) -> Cow<'_, str> {
        if self.password { Cow::Owned(self.editor.text().chars().map(|_| BULLET).collect()) } else { Cow::Borrowed(self.editor.text()) }
    }

    fn to_shown(&self, at: usize) -> usize {
        if self.password { self.editor.text()[..at].chars().count() * BULLET.len_utf8() } else { at }
    }

    /// Where the caret is in the text as painted.
    fn caret(&self) -> Place {
        let (at, leading) = self.editor.place();
        (self.to_shown(at), leading)
    }

    fn typed_position(&self, shown: usize) -> usize {
        if !self.password {
            return shown;
        }
        let n = shown / BULLET.len_utf8();
        self.editor.text().char_indices().nth(n).map_or(self.editor.text().len(), |c| c.0)
    }

    /// Where the text is, in a field at `r`.
    fn area(&self, env: &Env, r: Rect) -> Rect {
        self.area_in(env, &self.boxes(env, r))
    }

    fn area_in(&self, env: &Env, b: &Boxes) -> Rect {
        let mut a = self.frame.value_area(env, b);
        let gap = env.size(Size::Gap);
        if self.leading.is_some() {
            a[0] += env.size(Size::Icon) + gap;
        }
        if let Some(q) = self.trailing_in(env, b.boxed) {
            a[2] = a[2].min(q[0] - gap / 2);
        }
        a[2] = match self.reserve {
            Reserve::None => a[2],
            Reserve::Spin => self.spin_in(env, b.boxed)[0] - env.px(2),
            Reserve::Drop => crate::select::drop_rect(env, b.boxed)[0] - env.px(2),
        };
        a
    }

    /// The line with `shown` in a field at `r`.
    fn line<'a>(&self, env: &mut Env, shown: &'a str, r: Rect) -> Line<'a> {
        let area = self.area(env, r);
        self.line_in(env, shown, area)
    }

    fn line_in<'a>(&self, env: &mut Env, shown: &'a str, area: Rect) -> Line<'a> {
        // bullets go with the window: they tell nothing of the text
        let direction = match self.password {
            true if env.is_rtl() => Direction::Rtl,
            true => Direction::Ltr,
            false => self.editor.direction,
        };
        Line::alone(env, Run::from(shown).direction(direction), area, self.scroll)
    }

    /// Scrolls so that the caret shows. Tells where the text is and its places.
    fn follow(&mut self, env: &mut Env, r: Rect) -> (Rect, LineMap) {
        let shown = self.shown();
        let line = self.line(env, &shown, r);
        let (area, map) = (line.area, line.map(env));
        let scroll = line.follow(env, &map, self.caret());
        self.scroll = scroll;
        (area, map)
    }

    fn position_at(&self, env: &mut Env, r: Rect, x: i32) -> Place {
        let (at, leading) = self.line(env, &self.shown(), r).place_at(env, x);
        (self.typed_position(at), leading)
    }

    fn done(&mut self, cx: &mut EventCx<'_>, edited: Edited) {
        if edited == Edited::Changed {
            cx.emit(Action::Edit);
        }
        let (area, map) = self.follow(cx.env, cx.rect);
        self.blink.show(cx);
        match self.rewritten(cx.env, area, &map, edited == Edited::Changed) {
            Some(r) => cx.redraw_only(r),
            None => cx.redraw(),
        }
    }

    /// The line as it is now.
    fn now(&self, width: i32) -> Drawn {
        let ((a, b), caret) = (self.editor.selection(), self.editor.caret());
        let text = self.editor.text();
        Drawn { empty: text.is_empty(), ascii: text.is_ascii(), scroll: self.scroll, from: self.to_shown(a.min(caret)), to: self.to_shown(b.max(caret)), width }
    }

    /// Where the line is not what was painted; `None` when more than the line may have changed. `area` and
    /// `map` are of the line now, and the scroll too, by [`TextField::follow`].
    fn rewritten(&self, env: &mut Env, area: Rect, map: &LineMap, changed: bool) -> Option<Rect> {
        let old = self.drawn.get()?;
        let now = self.now(map.width());
        if now.empty != old.empty {
            return None;
        }
        let both = Drawn { from: old.from.min(now.from), to: old.to.max(now.to), ascii: old.ascii && now.ascii, ..old };
        self.drawn.set(Some(both));
        let (top, bottom) = env.letters(TextRole::Body, area);
        let (mut left, mut right) = (area[0], area[2]);
        // what goes from the start of the window stays where it was up to the first change
        if map.is_plain() && !env.is_rtl() && now.scroll == old.scroll {
            let x = area[0] - now.scroll.unwrap_or(0);
            left = left.max(x + map.x_of(both.from, true));
            right = right.min(x + if changed { old.width.max(now.width) } else { map.x_of(both.to, true) } + env.stroke(1));
        }
        // letters may leave their place by a few pixels
        let more = if both.ascii { env.px(2) } else { bottom - top };
        Some([left - more, area[1].min(top), right + more, area[3].max(bottom)])
    }
}

impl Widget for TextField {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let height = self.frame.line_box(cx.env);
        self.frame.measure(cx, max, height)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn cursor(&self, _: Rect, _: i32, _: i32) -> Cursor {
        // the theme decides where the box is, which the tree cannot tell here
        if self.over { Cursor::Arrow } else { Cursor::Text }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let b = self.boxes(cx.env, r);
        let state = self.frame.state(cx.state, cx.focused);
        let area = self.area_in(cx.env, &b);
        let empty = self.editor.text().is_empty();
        let pad = cx.size(Size::FieldPad);
        let start = b.boxed[0] + pad + if self.leading.is_some() { cx.size(Size::Icon) + cx.size(Size::Gap) } else { 0 };
        let raised = cx.focused || !empty;
        self.frame.paint(cx, &b, state, raised, start);
        let part = Common::Field { kind: self.frame.kind, notch: None };
        let color = cx.label(part, state);
        let dim = cx.color(if state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::TextDim });
        if let Some(icon) = self.leading {
            let side = cx.size(Size::Icon);
            draw_icon(cx.target, icon, [b.boxed[0] + pad, b.boxed[1], b.boxed[0] + pad + side, b.boxed[3]], side, dim, false);
        }
        // a label resting in the box takes the place of the placeholder
        let resting = b.inside && !raised;
        if empty && !resting {
            Frame::paint_hint(cx, &self.placeholder, area, ColorRole::Placeholder);
        }
        if !resting {
            let shown = self.shown();
            let (from, to) = self.editor.selection();
            let caret = (cx.focused && self.blink.shown() && !state.has(State::DISABLED)).then(|| self.caret());
            let selection = if cx.focused { (self.to_shown(from), self.to_shown(to)) } else { (0, 0) };
            let line = self.line_in(cx.env, &shown, area);
            let width = line.paint(cx, selection, caret, color);
            self.drawn.set(cx.focused.then(|| self.now(width.unwrap_or_else(|| line.map(cx.env).width()))));
        } else {
            self.drawn.set(None);
        }
        if let (Some((icon, _)), Some(q)) = (&self.trailing, self.trailing_in(cx.env, b.boxed)) {
            let hot = State::NONE.when(state.has(State::DISABLED), State::DISABLED).when(self.over && cx.state.has(State::HOT), State::HOT);
            cx.common(Common::IconButton(IconButtonKind::Standard), q, hot);
            let color = if state.has(State::DISABLED) { dim } else { cx.label(Common::IconButton(IconButtonKind::Standard), hot) };
            let side = cx.size(Size::Icon).min(q[3] - q[1]);
            draw_icon(cx.target, *icon, q, side, color, false);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { x, y, count, button: Pointer::Main, mods } => {
                if self.hits_trailing(cx.env, cx.rect, x, y) {
                    cx.emit(Action::Click);
                    return true;
                }
                let at = self.position_at(cx.env, cx.rect, x);
                self.dragging = self.editor.press(at, count, mods.shift, self.password);
                self.done(cx, Edited::Moved);
                true
            }
            Event::Move { x, y } => {
                let over = self.hits_trailing(cx.env, cx.rect, x, y);
                if over != self.over {
                    self.over = over;
                    if let Some(q) = self.trailing_rect(cx.env, cx.rect) {
                        cx.redraw_in(q);
                    }
                }
                if self.dragging {
                    let at = self.position_at(cx.env, cx.rect, x);
                    self.editor.move_to(at, true);
                    self.done(cx, Edited::Moved);
                }
                true
            }
            Event::Leave => {
                self.over = false;
                true
            }
            Event::Up { .. } => {
                self.dragging = false;
                true
            }
            Event::Key(Key::Down, mods) if mods.alt && self.trailing.is_some() => {
                cx.emit(Action::Click);
                true
            }
            Event::Key(key, mods) => match self.editor.key(cx, key, mods, self.read_only, self.password) {
                Some(edited) => {
                    self.done(cx, edited);
                    true
                }
                None => false,
            },
            Event::Text(c) => {
                let edited = if !self.read_only && self.editor.insert(c.encode_utf8(&mut [0; 4])) { Edited::Changed } else { Edited::Moved };
                self.done(cx, edited);
                true
            }
            Event::Focus(on) => {
                if on {
                    self.blink.restart(cx);
                    self.follow(cx.env, cx.rect);
                } else {
                    self.blink.stop();
                    self.dragging = false;
                    self.scroll = None;
                    cx.redraw();
                }
                true
            }
            Event::Tick => {
                let caret = self.line(cx.env, &self.shown(), cx.rect).caret_rect(cx.env, self.caret());
                self.blink.tick(cx, caret);
                true
            }
            Event::Access(None, AccessAction::Select(anchor, caret)) => {
                self.editor.select(self.typed_position(anchor), self.typed_position(caret));
                self.done(cx, Edited::Moved);
                true
            }
            Event::Item(0) if self.trailing.is_some() => {
                cx.emit(Action::Click);
                true
            }
            _ => false,
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        if !self.read_only {
            // the same text in place of the selection still moves the caret
            let edited = if self.editor.insert(text) { Edited::Changed } else { Edited::Moved };
            self.done(cx, edited);
        }
    }

    fn access(&self) -> Access {
        let a = self.frame.text_access(Role::TextField, &self.shown(), &self.placeholder);
        Access { read_only: self.read_only, password: self.password, ..a }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let Some(((_, name), rect)) = self.trailing.as_ref().zip(self.trailing_rect(env, r)) else { return Vec::new() };
        alloc::vec![AccessItem { index: 0, rect, depth: 0, access: Access::new(Role::Button, name) }]
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        let shown = self.shown();
        let line = self.line(env, &shown, r);
        Some(AccessText { anchor: self.to_shown(self.editor.anchor()), caret: self.caret().0, x: line.caret_rect(env, self.caret())[0], lines: alloc::vec![line.access(env, &shown, 0)] })
    }
}

/// A search field: a magnifier, a button that clears it, Escape that clears it.
///
/// Emits [`Action::Edit`] on change and [`Action::Click`] on Enter.
#[derive(Clone, Debug)]
pub struct SearchField {
    field: TextField,
}

impl SearchField {
    /// An empty one; `name` is also the placeholder.
    pub fn new(name: &str) -> SearchField {
        let mut field = TextField::new("").placeholder(name).kind(FieldKind::Search).leading(Icon::Search);
        field.frame.label = name.into();
        SearchField { field }
    }

    /// Starting text.
    pub fn text(mut self, text: &str) -> SearchField {
        self.field.set_text(text);
        self.sync();
        self
    }

    /// Width it asks for.
    pub fn width(mut self, px: i32) -> SearchField {
        self.field.frame.width = px;
        self
    }

    /// The text.
    pub fn value(&self) -> &str {
        self.field.value()
    }

    /// Replaces the text.
    pub fn set_text(&mut self, text: &str) {
        self.field.set_text(text);
        self.sync();
    }

    /// The clear button is there only when there is something to clear.
    fn sync(&mut self) {
        self.field.trailing = (!self.field.value().is_empty()).then(|| (Icon::Close, String::new()));
        if self.field.trailing.is_none() {
            self.field.over = false;
        }
    }

    fn clear(&mut self, cx: &mut EventCx<'_>) {
        self.field.set_text("");
        self.sync();
        cx.emit(Action::Edit);
        self.field.blink.restart(cx);
    }
}

impl Widget for SearchField {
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
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Down { x, y, button: Pointer::Main, .. } if self.field.hits_trailing(cx.env, cx.rect, x, y) => {
                self.clear(cx);
                true
            }
            Event::Item(0) if self.field.trailing.is_some() => {
                self.clear(cx);
                true
            }
            Event::Key(Key::Escape, _) if !self.value().is_empty() => {
                self.clear(cx);
                true
            }
            // the key of the button of a field: here it is Escape
            Event::Key(Key::Down, mods) if mods.alt => false,
            Event::Key(Key::Enter, _) => {
                cx.emit(Action::Click);
                true
            }
            _ => {
                let used = self.field.event(cx, event);
                self.sync();
                used
            }
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        self.field.paste(cx, text);
        self.sync();
    }

    fn access(&self) -> Access {
        Access { role: Role::SearchField, ..self.field.access() }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let mut items = self.field.access_items(env, r);
        items.iter_mut().for_each(|i| i.access.name = env.words.clear.clone());
        items
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        self.field.access_text(env, r)
    }
}

/// Wait before a held spin button repeats, and between repeats.
const REPEAT: (u32, u32) = (400, 60);

/// Digits after the separator that are read; the others are too small to count.
const READ: u32 = 9;

/// A whole number with two buttons to step it, or one with decimals and a unit.
///
/// The number is always whole, in the smallest step there is: 125 with two [`NumberField::decimals`] is 1.25. With
/// decimals or a [`NumberField::unit`]:
///
/// - a step goes to the next multiple of it: with 25, from 110 to 125 and then to 150;
/// - `.` and `,` are both read as the decimal separator, so there is none for thousands;
/// - a new number is selected, for what is typed to take its place, unit included.
///
/// Home and End go to the ends of the text, as in any field; with Ctrl they put the smallest and the largest number.
///
/// Emits [`Action::Value`] when the number changes: by a step, or when what was
/// typed is taken (Enter, or the focus leaving). While typing it emits
/// [`Action::Edit`].
#[derive(Clone, Debug)]
pub struct NumberField {
    field: TextField,
    min: i32,
    max: i32,
    value: i32,
    step: i32,
    page: Option<i32>,
    /// It stands for several numbers that are not the same, and shows none.
    mixed: bool,
    decimals: u8,
    separator: char,
    unit: String,
    /// The others that can be typed, and how many of `unit` one of each is, as a ratio.
    units: Vec<(String, i32, i32)>,
    /// Direction of the button held down.
    held: Option<i32>,
}

impl NumberField {
    /// From `min` to `max`, starting at 0 or the nearest limit.
    pub fn new(label: &str, min: i32, max: i32) -> NumberField {
        let max = max.max(min);
        let mut field = TextField::new(label);
        field.reserve = Reserve::Spin;
        let mut n = NumberField {
            field,
            min,
            max,
            value: 0,
            step: 1,
            page: None,
            mixed: false,
            decimals: 0,
            separator: '.',
            unit: String::new(),
            units: Vec::new(),
            held: None,
        };
        n.set_value(0);
        n
    }

    /// Starting value.
    pub fn value(mut self, value: i32) -> NumberField {
        self.set_value(value);
        self
    }

    /// What the buttons and the arrows add.
    pub fn step(mut self, step: i32) -> NumberField {
        self.step = step.max(1);
        self
    }

    /// What PageUp and PageDown add; by default 10, or 10 steps with decimals or a unit. There they stop at a multiple of the step too.
    pub fn page(mut self, page: i32) -> NumberField {
        self.page = Some(page.max(1));
        self
    }

    /// How many of its digits are decimals, up to 9: with 2, the number 125 is 1.25.
    pub fn decimals(mut self, digits: u8) -> NumberField {
        self.decimals = digits.min(9);
        self.write();
        self
    }

    /// What is shown before the decimals; `.` by default.
    pub fn separator(mut self, separator: char) -> NumberField {
        self.separator = separator;
        self.write();
        self
    }

    /// The unit shown after the number: after a space when it is a word, `1.25 cm`, and beside it when it is a sign, `100%`.
    pub fn unit(mut self, unit: &str) -> NumberField {
        self.unit = unit.trim().into();
        self.write();
        self
    }

    /// Other units that can be typed, in any case, and are converted to that of the field. Each comes with how many of
    /// that one it is, as a ratio: for centimetres, `("mm", 1, 10)` and `("in", 254, 100)`.
    pub fn units(mut self, units: &[(&str, i32, i32)]) -> NumberField {
        self.units = units.iter().map(|(name, n, of)| (name.trim().into(), *n, (*of).max(1))).collect();
        self
    }

    /// It starts with no number, as with `None` in [`NumberField::set_shown`].
    pub fn mixed(mut self) -> NumberField {
        self.set_shown(None);
        self
    }

    /// A line below the field.
    pub fn helper(mut self, text: &str) -> NumberField {
        self.field.frame.helper = text.into();
        self
    }

    /// What a screen reader says in place of the label: for a field whose
    /// visible name is elsewhere.
    pub fn named(mut self, name: &str) -> NumberField {
        self.field.frame.name = name.into();
        self
    }

    /// It has to be filled. Assistive technology is told; the label says it to
    /// the others, in the way of the app.
    pub fn required(mut self) -> NumberField {
        self.field.frame.required = true;
        self
    }

    /// Width it asks for.
    pub fn width(mut self, px: i32) -> NumberField {
        self.field.frame.width = px;
        self
    }

    /// The number; where a step starts from when none is shown.
    pub fn current(&self) -> i32 {
        self.value
    }

    /// Replaces the number, inside the limits.
    pub fn set_value(&mut self, value: i32) {
        self.set_shown(Some(value));
    }

    /// The number, or `None` while it shows none.
    pub fn shown(&self) -> Option<i32> {
        (!self.mixed).then_some(self.value)
    }

    /// Replaces the number, inside the limits. `None` is for a selection where it is not the same everywhere: the field
    /// is empty until a number is typed, or a step is taken from 0 or the nearest limit.
    pub fn set_shown(&mut self, value: Option<i32>) {
        self.mixed = value.is_none();
        self.value = value.unwrap_or(0).clamp(self.min, self.max);
        self.write();
    }

    /// It is more than a whole number.
    fn is_measure(&self) -> bool {
        self.decimals > 0 || !self.unit.is_empty() || !self.units.is_empty()
    }

    /// Writes the number in the field.
    fn write(&mut self) {
        let mut text = String::new();
        if !self.mixed {
            let (n, one) = (self.value.unsigned_abs(), 10u32.pow(self.decimals.into()));
            text = (n / one).to_string();
            if self.value < 0 {
                text.insert(0, '-');
            }
            if self.decimals > 0 {
                text.push(self.separator);
                text.push_str(&alloc::format!("{:0digits$}", n % one, digits = self.decimals.into()));
            }
            if self.unit.starts_with(char::is_alphabetic) {
                text.push(' ');
            }
            text.push_str(&self.unit);
        }
        self.field.set_text(&text);
        if self.is_measure() {
            self.field.select(0, text.len());
        }
    }

    /// The number typed, which may be out of the limits; `None` when it cannot be read.
    fn read(&self) -> Option<i64> {
        let text = self.field.value().trim();
        if !self.is_measure() {
            return text.parse().ok();
        }
        let (minus, text) = text.strip_prefix('-').map_or((false, text), |rest| (true, rest));
        let (mut n, mut digits, mut places) = (0i128, 0, None);
        let mut end = text.len();
        for (at, c) in text.char_indices() {
            if let Some(d) = c.to_digit(10) {
                digits += 1;
                if places == Some(READ) {
                    continue;
                }
                n = n.checked_mul(10)?.checked_add(d.into())?;
                places = places.map(|p| p + 1);
            } else if self.separates(c) && places.is_none() {
                places = Some(0);
            } else {
                end = at;
                break;
            }
        }
        if digits == 0 {
            return None;
        }
        let unit = text[end..].trim();
        let (by, of) = if unit.is_empty() || same(unit, &self.unit) { (1, 1) } else { self.units.iter().find(|u| same(unit, &u.0)).map(|u| (u.1, u.2))? };
        let n = n.checked_mul(by.into())?.checked_mul(10i128.pow(self.decimals.into()))?;
        let of = i128::from(of) * 10i128.pow(places.unwrap_or(0));
        // to the nearest, and from the middle away from zero
        let n = n.checked_mul(2)?.checked_add(of)? / (2 * of);
        i64::try_from(if minus { -n } else { n }).ok()
    }

    fn separates(&self, c: char) -> bool {
        matches!(c, '.' | ',') || c == self.separator
    }

    /// A character that a number here may have.
    fn accepts(&self, c: char) -> bool {
        let in_unit = |unit: &str| unit.chars().any(|u| u.to_lowercase().eq(c.to_lowercase()));
        c.is_ascii_digit()
            || c == '-' && self.min < 0
            || self.is_measure() && (self.separates(c) || c.is_whitespace() || in_unit(&self.unit) || self.units.iter().any(|u| in_unit(&u.0)))
    }

    /// The up and down buttons of a field at `r`: equal halves, with a row
    /// between them when the height is odd.
    fn buttons(&self, env: &Env, r: Rect) -> [Rect; 2] {
        let [left, top, right, bottom] = self.field.spin_rect(env, r);
        let half = (bottom - top) / 2;
        [[left, top, right, top + half], [left, bottom - half, right, bottom]]
    }

    fn put(&mut self, cx: &mut EventCx<'_>, value: Option<i32>) {
        let old = self.shown();
        self.set_shown(value);
        if self.shown() != old {
            cx.emit(Action::Value(self.value));
        }
        self.field.follow(cx.env, cx.rect);
        cx.redraw();
    }

    fn commit(&mut self, cx: &mut EventCx<'_>) {
        let typed = self.read().map(|v| v.clamp(self.min.into(), self.max.into()) as i32);
        self.put(cx, typed.or(self.shown()));
    }

    /// Steps from what is typed, so that typing and then an arrow adds to it.
    fn add(&mut self, cx: &mut EventCx<'_>, by: i32) {
        let from = self.read().and_then(|v| i32::try_from(v).ok()).unwrap_or(self.value);
        let (from, by) = (i64::from(from), i64::from(by));
        // how far it is from the step before it, in the direction it goes
        let past = if self.is_measure() { (from * by.signum()).rem_euclid(self.step.into()) * by.signum() } else { 0 };
        self.put(cx, Some((from + by - past).clamp(self.min.into(), self.max.into()) as i32));
    }
}

/// The same unit, in any case.
fn same(a: &str, b: &str) -> bool {
    a.chars().flat_map(char::to_lowercase).eq(b.chars().flat_map(char::to_lowercase))
}

impl Widget for NumberField {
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
        for (i, q) in self.buttons(cx.env, cx.rect).into_iter().enumerate() {
            let limit = !self.mixed && if i == 0 { self.value >= self.max } else { self.value <= self.min };
            let state = cx
                .state
                .at_rest()
                .when(limit, State::DISABLED)
                .when(self.held == Some(if i == 0 { 1 } else { -1 }), State::PUSHED);
            let part = Common::SpinButton { up: i == 0 };
            // a theme with its own button draws its arrow too, as in a drop button
            if cx.try_part(Part::Common(part), q, state) {
                continue;
            }
            cx.common(part, q, state);
            let color = cx.label(part, state);
            let side = (q[3] - q[1]).min(q[2] - q[0]).min(cx.size(Size::Icon) * 3 / 4);
            let (dx, dy) = cx.env.label_shift(Part::Common(part), q, state);
            let q = [q[0] + dx, q[1] + dy, q[2] + dx, q[3] + dy];
            draw_icon(cx.target, if i == 0 { Icon::Up } else { Icon::Chevron }, q, side, color, false);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let writable = !self.field.is_read_only();
        match event {
            Event::Down { x, y, button: Pointer::Main, .. } => {
                let spin = self.field.spin_rect(cx.env, cx.rect);
                if !contains(spin, x, y) {
                    return self.field.event(cx, event);
                }
                let by = if 2 * y < spin[1] + spin[3] { 1 } else { -1 };
                if writable {
                    self.held = Some(by);
                    self.add(cx, by * self.step);
                    cx.wake_at(cx.env.clock.wrapping_add(REPEAT.0));
                }
                true
            }
            Event::Up { .. } if self.held.is_some() => {
                self.held = None;
                self.field.blink.restart(cx);
                true
            }
            Event::Tick if self.held.is_some() => {
                let by = self.held.unwrap_or(0);
                self.add(cx, by * self.step);
                cx.wake_at(cx.env.clock.wrapping_add(REPEAT.1));
                true
            }
            Event::Key(key, _) if writable && matches!(key, Key::Up | Key::Down | Key::PageUp | Key::PageDown) => {
                let page = self.page.unwrap_or(if self.is_measure() { self.step.saturating_mul(10) } else { 10 });
                let by = match key {
                    Key::Up => self.step,
                    Key::Down => -self.step,
                    Key::PageUp => page,
                    _ => -page,
                };
                self.add(cx, by);
                true
            }
            // alone they move in the text, as in any field
            Event::Key(Key::Home | Key::End, mods) if writable && (mods.ctrl || mods.meta) && !mods.alt && !mods.shift => {
                let to = if matches!(event, Event::Key(Key::Home, _)) { self.min } else { self.max };
                self.put(cx, Some(to));
                true
            }
            Event::Key(Key::Enter, _) => {
                self.commit(cx);
                false
            }
            Event::Focus(false) => {
                self.held = None;
                self.commit(cx);
                self.field.event(cx, event)
            }
            Event::Access(None, action) if writable && matches!(action, AccessAction::Increase | AccessAction::Decrease | AccessAction::SetValue(_)) => {
                match action {
                    AccessAction::Increase => self.add(cx, self.step),
                    AccessAction::Decrease => self.add(cx, -self.step),
                    AccessAction::SetValue(v) => self.put(cx, Some(v)),
                    _ => {}
                }
                true
            }
            Event::Text(c) if !self.accepts(c) => true,
            _ => self.field.event(cx, event),
        }
    }

    fn paste(&mut self, cx: &mut EventCx<'_>, text: &str) {
        if self.is_measure() {
            // it may be only a part of one, such as the unit
            if text.trim().chars().all(|c| self.accepts(c)) {
                self.field.paste(cx, text);
            }
            return;
        }
        // nothing in place of the selection is a deletion; only spaces are not
        let number = text.trim();
        if text.is_empty() || number.parse::<i64>().is_ok() {
            self.field.paste(cx, number);
        }
    }

    fn access(&self) -> Access {
        // the value is what is typed, for the caret to be followed in it; the
        // number taken is in the range. A range has no unit and no decimals, and where there is one some hosts tell it and
        // not the text
        let range = (!self.mixed && !self.is_measure()).then_some((self.value, self.min, self.max));
        Access { role: Role::SpinButton, range, ..self.field.access() }
    }

    fn access_text(&self, env: &mut Env, r: Rect) -> Option<AccessText> {
        self.field.access_text(env, r)
    }
}
