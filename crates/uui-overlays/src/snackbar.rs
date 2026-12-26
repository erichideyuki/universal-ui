// SPDX-License-Identifier: MPL-2.0

//! A short message at the bottom with an optional action (WAI-ARIA "Alert"
//! pattern: it does not take the focus when it appears).

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track, key_step};
use uui_controls::{Icon, draw_icon};
use uui_core::*;

/// A message. Emits `Command(n)` for its action and `Dismiss` when the time
/// ends, the close mark is pressed or Escape is.
///
/// Tab goes to it after the components of the screen, Left and Right between its
/// buttons. While it has the focus or the pointer, its time does not run.
#[derive(Clone, Debug)]
pub struct Snackbar {
    text: String,
    action: Option<(u32, String)>,
    /// What the app asked for, if it did.
    timeout: Option<Option<u32>>,
    /// `None` until it is shown, while it is held, and without a time.
    deadline: Option<u32>,
    track: Track,
    /// The button the keyboard is on.
    current: usize,
    focused: bool,
    over: bool,
}

/// Item numbers: the action and the close mark.
const ACTION: usize = 0;
const CLOSE: usize = 1;

impl Snackbar {
    /// A message that stays 5 seconds (our choice), or until it is dismissed
    /// when it has an action.
    pub fn new(text: &str) -> Snackbar {
        Snackbar { text: text.into(), action: None, timeout: None, deadline: None, track: Track::default(), current: ACTION, focused: false, over: false }
    }

    /// A button after the text.
    pub fn action(mut self, command: u32, label: &str) -> Snackbar {
        self.action = Some((command, label.into()));
        self
    }

    /// Milliseconds it stays; `None` until it is dismissed. With a time, what
    /// the action does should be somewhere else too: not everyone gets to it.
    pub fn timeout(mut self, milliseconds: Option<u32>) -> Snackbar {
        self.timeout = Some(milliseconds);
        self
    }

    /// The message.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The layer: bottom centre, not modal, does not take the focus.
    pub fn layer() -> Layer {
        Layer { anchor: Anchor::Bottom, modal: false, light: false, takes_focus: false }
    }

    /// Shows it and starts its time. There is one at a time, as the page of Material has it: this one takes the place of
    /// the one that is open, which emits `Dismiss`.
    pub fn show(self, ui: &mut Ui) -> NodeId {
        if let Some(old) = ui.layer_with::<Snackbar>() {
            ui.send(old, Event::Item(CLOSE));
        }
        let id = ui.open_layer(alloc::boxed::Box::new(self), Snackbar::layer(), None);
        ui.send(id, Event::Tick);
        id
    }

    fn action_width(&self, env: &mut Env) -> i32 {
        self.action.as_ref().map_or(0, |(_, l)| env.width(TextRole::Button, l) + 2 * env.size(Size::ButtonPad))
    }

    /// Rectangles of the action and of the close mark.
    fn parts(&self, env: &mut Env, r: Rect) -> (Option<Rect>, Rect) {
        let (gap, h) = (env.size(Size::Gap), env.row(Size::Button, TextRole::Button));
        let y = mid(r[1], r[3], h);
        let close = [r[2] - gap - h, y, r[2] - gap, y + h];
        let action = self.action.is_some().then(|| {
            let w = self.action_width(env);
            [close[0] - gap - w, y, close[0] - gap, y + h]
        });
        (action, close)
    }

    fn activate(&mut self, cx: &mut EventCx<'_>, item: usize) {
        match (item, &self.action) {
            (ACTION, Some((command, _))) => cx.emit(Action::Command(*command)),
            (CLOSE, _) => cx.emit(Action::Dismiss),
            _ => return,
        }
        cx.close();
    }

    fn has(&self, item: usize) -> bool {
        item == CLOSE || (item == ACTION && self.action.is_some())
    }

    fn current(&self) -> usize {
        if self.has(self.current) { self.current } else { CLOSE }
    }

    fn go(&mut self, cx: &mut EventCx<'_>, item: usize) {
        self.current = item;
        cx.redraw();
    }

    /// The focus or the pointer came or went: the time stops, or starts again.
    fn hold(&mut self, cx: &mut EventCx<'_>, focused: bool, over: bool) -> bool {
        let before = self.focused || self.over;
        (self.focused, self.over) = (focused, over);
        if before != (focused || over) {
            self.arm(cx);
        }
        true
    }

    /// Starts the time, or stops it while the focus or the pointer is here.
    fn arm(&mut self, cx: &mut EventCx<'_>) {
        let time = self.timeout.unwrap_or(if self.action.is_some() { None } else { Some(5000) });
        self.deadline = time.filter(|_| !self.focused && !self.over).map(|t| cx.env.clock.wrapping_add(t));
        if let Some(at) = self.deadline {
            cx.wake_at(at);
        }
    }
}

impl Widget for Snackbar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (gap, pad, h) = (cx.size(Size::Gap), cx.size(Size::CardPad), cx.env.row(Size::Button, TextRole::Button));
        let action = self.action_width(cx.env);
        let w = pad + cx.env.width(TextRole::Body, &self.text) + gap * 3 + action + h;
        (w.min(max.0 - 2 * cx.px(8)), h.max(cx.env.line(TextRole::Body)) + 2 * gap)
    }

    fn focusable(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.only(State::ACTIVE);
        cx.common(Common::Snackbar, r, base);
        let color = cx.env.label(Part::Common(Common::Snackbar), base);
        let (action, close) = self.parts(cx.env, r);
        let end = action.map_or(close[0], |a| a[0]);
        let pad = cx.size(Size::CardPad);
        cx.text(TextRole::Body, &self.text, [r[0] + pad, r[1], end - cx.size(Size::Gap), r[3]], Align::Start, color);
        if let (Some(q), Some((_, label))) = (action, &self.action) {
            // the button is on a surface that may be the reverse of the window
            let part = Common::Button(ButtonKind::Text);
            let st = self.track.state(cx.state, base, ACTION);
            cx.common(part, q, st);
            let link = cx.color(ColorRole::InverseLink);
            cx.text(TextRole::Button, label, q, Align::Centre, link);
        }
        if self.track.pressed == Some(CLOSE) {
            let line = cx.color(ColorRole::Line);
            cx.target.fill(close, line);
        }
        let size = cx.size(Size::Icon) - cx.px(4);
        draw_icon(cx.target, Icon::Close, close, size, color, false);
        if cx.state.has(State::FOCUSED) {
            // the focus mark of the theme is for the surfaces of a window: this
            // one may be the reverse, and only its text is sure to be seen on it
            let q = action.filter(|_| self.current() == ACTION).unwrap_or(close);
            let [x0, y0, x1, y1] = q;
            let w = cx.env.stroke(2);
            for side in [[x0, y0, x1, y0 + w], [x0, y1 - w, x1, y1], [x0, y0 + w, x0 + w, y1 - w], [x1 - w, y0 + w, x1, y1 - w]] {
                cx.target.fill(side, color);
            }
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let (action, close) = self.parts(cx.env, cx.rect);
        let at = |x, y| {
            let inside = |q| shape::contains(q, x, y);
            if action.is_some_and(inside) { Some(ACTION) } else { inside(close).then_some(CLOSE) }
        };
        let pointer = self.track.follow(cx, event, at, |i| if i == ACTION { action.unwrap_or(close) } else { close });
        if let Some(Pointer::Activate(i)) = pointer {
            self.activate(cx, i);
        }
        match event {
            // the first tick comes from `show`, later ones from the clock
            Event::Tick => {
                match self.deadline {
                    None => self.arm(cx),
                    Some(at) if cx.env.clock.wrapping_sub(at) < 1 << 31 => {
                        cx.emit(Action::Dismiss);
                        cx.close();
                    }
                    Some(at) => cx.wake_at(at),
                }
                true
            }
            // a drag goes on hearing the pointer outside
            Event::Move { x, y } => self.hold(cx, self.focused, shape::contains(cx.rect, x, y)),
            Event::Leave => self.hold(cx, self.focused, false),
            Event::Focus(on) => self.hold(cx, on, self.over),
            Event::Key(key, m) if !(m.ctrl || m.alt || m.meta) => {
                match key {
                    Key::Escape => self.activate(cx, CLOSE),
                    Key::Enter | Key::Space => self.activate(cx, self.current()),
                    _ => match key_step(key, Key::Left, Key::Right, 2, Some(self.current()), |i| self.has(i)) {
                        Some(to) => self.go(cx, to),
                        None => return false,
                    },
                }
                true
            }
            Event::Item(i) => {
                self.activate(cx, i);
                true
            }
            Event::Access(Some(i), AccessAction::Focus) if self.has(i) => {
                self.go(cx, i);
                true
            }
            // a press on the message goes no further
            _ => pointer.is_some(),
        }
    }

    fn access(&self) -> Access {
        // it may go away by itself, so it does not wait to be told
        Access { live: Some(Live::Assertive), active_item: Some(self.current()), vertical: Some(false), ..Access::new(Role::Alert, &self.text) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (action, close) = self.parts(env, r);
        let mut out = Vec::new();
        if let (Some(rect), Some((_, label))) = (action, &self.action) {
            out.push(AccessItem { index: ACTION, rect, depth: 0, access: Access::new(Role::Button, label) });
        }
        out.push(AccessItem { index: CLOSE, rect: close, depth: 0, access: Access::new(Role::Button, &env.words.close) });
        out
    }
}
