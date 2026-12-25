// SPDX-License-Identifier: MPL-2.0

//! A group box: a frame with its title on the top line, or above it.

use alloc::string::String;

use uui_core::shape::{intersect, is_empty};
use uui_core::{Access, Align, Arrange, Env, Extent, Flex, GroupTitle, Measure, NodeId, Paint, Part, Rect, Role, Size, State, TextRole, Widget, mid};

/// A titled frame with its children in a column.
#[derive(Clone, Debug, Default)]
pub struct GroupBox {
    title: String,
    gap: Option<i32>,
}

impl GroupBox {
    /// An empty group.
    pub fn new(title: &str) -> GroupBox {
        GroupBox { title: title.into(), gap: None }
    }

    /// Space between children, in logical pixels; `Size::Gap` by default.
    pub fn gap(mut self, gap: i32) -> GroupBox {
        self.gap = Some(gap);
        self
    }

    /// The title.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Replaces the title.
    pub fn set_title(&mut self, title: &str) {
        self.title = title.into();
    }

    /// The column of children, below [`GroupBox::head`].
    fn column(&self, env: &Env) -> Flex {
        // a `Flex` takes logical pixels, and converts them
        let (pad, gap) = (env.style.size(Size::CardPad), env.style.size(Size::Gap));
        let top = if self.title.is_empty() || GroupBox::above(env).is_some() { pad } else { 0 };
        Flex::column().pad_sides([pad, top, pad, pad]).gap(self.gap.unwrap_or(gap))
    }

    /// Text and indent, in display pixels, of a title above the frame.
    fn above(env: &Env) -> Option<(TextRole, i32)> {
        match env.style.group_title() {
            GroupTitle::OnLine => None,
            GroupTitle::Above { text, indent } => Some((text, env.px(indent))),
        }
    }

    /// Height of the title and of the space under it.
    fn head(&self, env: &Env) -> i32 {
        let text = GroupBox::above(env).map_or(TextRole::Body, |a| a.0);
        if self.title.is_empty() { 0 } else { env.line(text) + env.size(Size::Gap) / 2 }
    }
}

impl Widget for GroupBox {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (text, indent) = GroupBox::above(cx.env).unwrap_or((TextRole::Body, cx.size(Size::CardPad)));
        let title = cx.env.width(text, &self.title) + 2 * indent;
        let head = self.head(cx.env);
        let (w, h) = self.column(cx.env).measure(cx, (max.0, crate::left(max.1, head)));
        (w.max(title).min(max.0), head + h)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.column(cx.env).arrange(cx, [r[0], r[1] + self.head(cx.env), r[2], r[3]]);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let state = cx.state.without(State::HOT.with(State::PUSHED));
        if self.title.is_empty() {
            cx.part(Part::GroupBox, r, state);
            return;
        }
        if let Some((text, indent)) = GroupBox::above(cx.env) {
            cx.part(Part::GroupBox, [r[0], (r[1] + self.head(cx.env)).min(r[3]), r[2], r[3]], state);
            let title = [r[0] + indent, r[1], r[2] - indent, r[1] + cx.env.line(text)];
            cx.env.label_text(cx.target, text, Part::GroupBox, state, &self.title, title, Align::Start);
            return;
        }
        let line = cx.env.line(TextRole::Body);
        let old = cx.target.clip();
        // the line of the frame goes through the middle of the title
        let frame = [r[0], mid(r[1], r[1] + line, cx.env.stroke(1)), r[2], r[3]];
        let pad = cx.size(Size::CardPad);
        // what is below the title and its letters is only frame: what changes inside the group is painted with it. In a
        // group with no room for a title the two sides below go over each other, and smooth corners show it
        if r[2] - r[0] >= 2 * pad && old[1] >= r[1] + line && old[1] >= cx.env.letters(TextRole::Body, [r[0], r[1], r[2], r[1] + line]).1 {
            cx.target.set_clip(intersect(old, r));
            cx.part(Part::GroupBox, frame, state);
            cx.target.set_clip(old);
            return;
        }
        let width = cx.env.width(TextRole::Body, &self.title);
        let title = [r[0] + pad, r[1], (r[0] + pad + width).min(r[2] - pad), r[1] + line];
        // the frame is painted around the title, so the title needs no background of its own
        let (from, to) = (title[0] - cx.px(2), title[2] + cx.px(2));
        for clip in [[r[0], r[1], from, r[3]], [to, r[1], r[2], r[3]], [from, title[3], to, r[3]]] {
            let clip = intersect(old, clip);
            if !is_empty(clip) {
                cx.target.set_clip(clip);
                cx.part(Part::GroupBox, frame, state);
            }
        }
        cx.target.set_clip(old);
        cx.env.label_text(cx.target, TextRole::Body, Part::GroupBox, state, &self.title, title, Align::Start);
    }

    /// Some themes draw the group as a card.
    fn card_under(&self, _: &Env, _: Rect, _: NodeId) -> bool {
        true
    }

    fn access(&self) -> Access {
        // without a title there is nothing to say of it
        Access::new(if self.title.is_empty() { Role::None } else { Role::Group }, &self.title)
    }
}
