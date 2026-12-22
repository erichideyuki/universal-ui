// SPDX-License-Identifier: MPL-2.0

//! A group box: a frame with its title on the top line.

use alloc::string::String;

use uui_core::shape::{intersect, is_empty};
use uui_core::{Access, Align, Arrange, Extent, Flex, Measure, Paint, Part, Rect, Role, Size, State, TextRole, Widget};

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

    /// Space between children; `Size::Gap` by default.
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

    fn column(&self, pad: i32, gap: i32, line: i32) -> Flex {
        let top = if self.title.is_empty() { pad } else { line + gap / 2 };
        Flex::column().pad_sides([pad, top, pad, pad]).gap(self.gap.unwrap_or(gap))
    }
}

impl Widget for GroupBox {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (pad, gap, line) = (cx.size(Size::CardPad), cx.size(Size::Gap), cx.env.line(TextRole::Body));
        let title = cx.env.width(TextRole::Body, &self.title) + 2 * pad;
        let (w, h) = self.column(pad, gap, line).measure(cx, max);
        (w.max(title).min(max.0), h)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let (pad, gap, line) = (cx.size(Size::CardPad), cx.size(Size::Gap), cx.env.line(TextRole::Body));
        self.column(pad, gap, line).arrange(cx, r);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let state = cx.state.without(State::HOT.with(State::PUSHED));
        if self.title.is_empty() {
            cx.part(Part::GroupBox, r, state);
            return;
        }
        let line = cx.env.line(TextRole::Body);
        let pad = cx.size(Size::CardPad);
        let width = cx.env.width(TextRole::Body, &self.title);
        let frame = [r[0], r[1] + line / 2, r[2], r[3]];
        let title = [r[0] + pad, r[1], (r[0] + pad + width).min(r[2] - pad), r[1] + line];
        // the frame is painted around the title, so the title needs no background of its own
        let (from, to) = (title[0] - 2, title[2] + 2);
        let old = cx.target.clip();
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

    fn access(&self) -> Access {
        Access::new(Role::Group, &self.title)
    }
}
