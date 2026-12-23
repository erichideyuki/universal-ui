// SPDX-License-Identifier: MPL-2.0

//! A short message at the bottom with an optional action, gone after a time
//! (WAI-ARIA "Alert" pattern: it never takes the focus).

use alloc::string::String;
use alloc::vec::Vec;

use uui_controls::items::{Pointer, Track};
use uui_controls::{Icon, draw_icon};
use uui_core::*;

/// A message. Emits `Command(n)` for its action and `Dismiss` when the time
/// ends or the close mark is pressed.
#[derive(Clone, Debug)]
pub struct Snackbar {
    text: String,
    action: Option<(u32, String)>,
    timeout: Option<u32>,
    deadline: Option<u32>,
    track: Track,
}

/// Item numbers: the action and the close mark.
const ACTION: usize = 0;
const CLOSE: usize = 1;

impl Snackbar {
    /// A message that stays 5 seconds (our choice).
    pub fn new(text: &str) -> Snackbar {
        Snackbar { text: text.into(), action: None, timeout: Some(5000), deadline: None, track: Track::default() }
    }

    /// A button after the text.
    pub fn action(mut self, command: u32, label: &str) -> Snackbar {
        self.action = Some((command, label.into()));
        self
    }

    /// Milliseconds it stays; `None` until it is dismissed.
    pub fn timeout(mut self, milliseconds: Option<u32>) -> Snackbar {
        self.timeout = milliseconds;
        self
    }

    /// The message.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// The layer: bottom centre, not modal, never takes the focus.
    pub fn layer() -> Layer {
        Layer { anchor: Anchor::Bottom, modal: false, light: false, takes_focus: false }
    }

    /// Shows it and starts its time.
    pub fn show(self, ui: &mut Ui) -> NodeId {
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

    fn arm(&mut self, cx: &mut EventCx<'_>) {
        self.deadline = self.timeout.map(|t| cx.env.clock.wrapping_add(t));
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

    fn hoverable(&self) -> bool {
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
            // the pointer over it holds it; leaving starts the time again
            Event::Move { .. } => {
                if self.deadline.is_some() {
                    self.deadline = Some(cx.env.clock.wrapping_add(u32::MAX / 4));
                }
                true
            }
            Event::Leave => {
                if self.deadline.is_some() {
                    self.arm(cx);
                }
                true
            }
            Event::Item(i) => {
                self.activate(cx, i);
                true
            }
            // a press on the message goes no further
            _ => pointer.is_some(),
        }
    }

    fn access(&self) -> Access {
        Access::new(Role::Status, &self.text)
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let (action, close) = self.parts(env, r);
        let mut out = Vec::new();
        if let (Some(rect), Some((_, label))) = (action, &self.action) {
            out.push(AccessItem { index: ACTION, rect, access: Access::new(Role::Button, label) });
        }
        out.push(AccessItem { index: CLOSE, rect: close, access: Access::new(Role::Button, "Close") });
        out
    }
}
