// SPDX-License-Identifier: MPL-2.0

//! An expansion panel: a header that shows or hides its children, after the
//! WAI-ARIA "disclosure" and "accordion" patterns.

use alloc::string::String;

use uui_controls::items::{Pointer, Track};
use uui_controls::{Icon, draw_icon};
use uui_core::{
    Access, AccessAction, Action, Align, Arrange, Common, Env, Event, EventCx, Extent, Flex, Key, Measure, NodeId, Paint,
    Rect, Role, Size, State, TextRole, Ui, Widget, shape,
};

/// A header and a body of children in a column.
#[derive(Clone, Debug, Default)]
pub struct Expander {
    title: String,
    open: bool,
    focused: bool,
    track: Track<()>,
}

impl Expander {
    /// A closed panel.
    pub fn new(title: &str) -> Expander {
        Expander { title: title.into(), ..Expander::default() }
    }

    /// Starts open or closed.
    pub fn open(mut self, open: bool) -> Expander {
        self.open = open;
        self
    }

    /// Whether the body shows.
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Shows or hides the body, without emitting [`Action::Open`].
    pub fn set_open(&mut self, open: bool) {
        self.open = open;
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    fn header_height(env: &Env) -> i32 {
        env.row(Size::ExpanderHeader, TextRole::Strong)
    }

    fn body(env: &Env) -> Flex {
        // a `Flex` takes logical pixels, and converts them
        Flex::column().pad(env.style.size(Size::CardPad)).gap(env.style.size(Size::Gap))
    }

    fn header(env: &Env, r: Rect) -> Rect {
        [r[0], r[1], r[2], (r[1] + Expander::header_height(env)).min(r[3])]
    }

    fn set(&mut self, cx: &mut EventCx<'_>, open: bool) {
        if self.open != open {
            self.open = open;
            cx.emit(Action::Open(open));
            cx.relayout();
        }
    }
}

impl Widget for Expander {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let head = Expander::header_height(cx.env);
        let title = cx.env.width(TextRole::Strong, &self.title) + cx.size(Size::Icon) + 3 * cx.size(Size::CardPad);
        if cx.children().is_empty() {
            return (title.min(max.0), head);
        }
        // the width does not change when the panel opens
        let (w, h) = Expander::body(cx.env).measure(cx, (max.0, crate::left(max.1, head)));
        (w.max(title).min(max.0), head + if self.open { h } else { 0 })
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let head = Expander::header_height(cx.env);
        if self.open {
            Expander::body(cx.env).arrange(cx, [r[0], r[1] + head, r[2], r[3]]);
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let head = Expander::header(cx.env, cx.rect);
        let still = cx.state.at_rest();
        if self.open && cx.rect[3] > head[3] {
            cx.common(Common::ExpanderBody, [cx.rect[0], head[3], cx.rect[2], cx.rect[3]], still);
        }
        let state = still
            .when(self.open, State::OPEN)
            .when(cx.state.has(State::FOCUSED), State::FOCUSED);
        let state = self.track.state(cx.state, state, ());
        cx.common(Common::ExpanderHeader, head, state);
        let (pad, side) = (cx.size(Size::CardPad), cx.size(Size::Icon));
        let mark = [head[2] - pad - side, head[1], head[2] - pad, head[3]];
        cx.label_text(TextRole::Strong, Common::ExpanderHeader, state, &self.title, [head[0] + pad, head[1], mark[0] - pad, head[3]], Align::Start);
        // themes cannot draw icons, so the mark is the component's
        let color = cx.env.style.expander_icon(state).unwrap_or_else(|| cx.label(Common::ExpanderHeader, state));
        draw_icon(cx.target, if self.open { Icon::Up } else { Icon::Chevron }, mark, side, color, false);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let head = Expander::header(cx.env, cx.rect);
        let on_head = |x, y| shape::contains(head, x, y).then_some(());
        // the theme may paint around the header too
        let reach = shape::inset(head, -cx.env.spill());
        if let Some(pointer) = self.track.follow(cx, event, on_head, |()| reach) {
            if let Pointer::Activate(()) = pointer {
                self.set(cx, !self.open);
            }
            return pointer != Pointer::Pass;
        }
        match event {
            Event::Focus(on) => self.focused = on,
            // keys that a child of the body did not use are not ours
            Event::Key(Key::Enter | Key::Space, m) if self.focused && !(m.ctrl || m.alt || m.meta) => self.set(cx, !self.open),
            Event::Item(_) => self.set(cx, !self.open),
            Event::Access(None, AccessAction::Expand) => self.set(cx, true),
            Event::Access(None, AccessAction::Collapse) => self.set(cx, false),
            _ => return false,
        }
        cx.redraw_in(reach);
        true
    }

    fn access_rect(&self, env: &Env, r: Rect) -> Rect {
        Expander::header(env, r)
    }

    /// The body stays as it is while the header changes.
    fn repaints_items(&self) -> bool {
        true
    }

    fn focusable(&self) -> bool {
        true
    }

    fn clips(&self) -> bool {
        true
    }

    /// Some themes draw the body as a card.
    fn card_under(&self, _: &Env, _: Rect, _: NodeId) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access { expanded: Some(self.open), ..Access::new(Role::Button, &self.title) }
    }
}

/// The accordion behaviour over separate panels: closes every panel of `group`
/// but `opened`. Call it when one of them emits [`Action::Open`]`(true)`.
pub fn close_others(ui: &mut Ui, group: &[NodeId], opened: NodeId) {
    for &id in group {
        if id != opened
            && ui.get::<Expander>(id).is_some_and(Expander::is_open)
            && let Some(panel) = ui.get_mut::<Expander>(id)
        {
            panel.set_open(false);
        }
    }
}
