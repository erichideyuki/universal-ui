// SPDX-License-Identifier: MPL-2.0

//! Static text.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use uui_core::{Access, Align, Arrange, ColorRole, Extent, Measure, Paint, Rect, Role, State, TextRole, UNBOUNDED, Widget};

/// A text, on one line or wrapped.
#[derive(Clone, Debug)]
pub struct Label {
    text: String,
    role: Option<TextRole>,
    color: ColorRole,
    wrap: bool,
    align: Align,
    heading: bool,
    /// Bytes of each line in the width it was given, so that painting does not
    /// break the text again.
    lines: RefCell<Vec<(usize, usize)>>,
}

impl Label {
    /// A line of body text.
    pub fn new(text: &str) -> Label {
        Label { text: text.into(), role: None, color: ColorRole::Text, wrap: false, align: Align::Start, heading: false, lines: RefCell::default() }
    }

    /// The font role; [`TextRole::Body`], or [`TextRole::Title`] for a heading.
    pub fn role(mut self, role: TextRole) -> Label {
        self.role = Some(role);
        self
    }

    /// The semantic colour.
    pub fn color(mut self, color: ColorRole) -> Label {
        self.color = color;
        self
    }

    /// Breaks the text in lines that fit the width.
    pub fn wrap(mut self) -> Label {
        self.wrap = true;
        self
    }

    /// Horizontal alignment.
    pub fn align(mut self, align: Align) -> Label {
        self.align = align;
        self
    }

    /// Exposed as a heading.
    pub fn heading(mut self) -> Label {
        self.heading = true;
        self
    }

    /// The text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.into();
        self.lines.take();
    }

    /// A line of [`uui_core::Env::wrap`], without the space it was broken at.
    fn line(&self, (from, to): (usize, usize)) -> &str {
        self.text[from..to].trim_end_matches(' ')
    }

    fn font(&self) -> TextRole {
        self.role.unwrap_or(if self.heading { TextRole::Title } else { TextRole::Body })
    }
}

impl Widget for Label {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let role = self.font();
        let line = cx.env.line(role);
        let room = if self.wrap { max.0 } else { UNBOUNDED };
        let lines = cx.env.wrap(role, &self.text, room);
        let width = lines.iter().map(|&l| cx.env.width(role, self.line(l))).max().unwrap_or(0);
        (width.min(max.0), line * lines.len() as i32)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let room = if self.wrap { r[2] - r[0] } else { UNBOUNDED };
        *self.lines.borrow_mut() = cx.env.wrap(self.font(), &self.text, room);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let role = self.font();
        let color = cx.color(if cx.state.has(State::DISABLED) { ColorRole::TextDisabled } else { self.color });
        let r = cx.rect;
        let lines = self.lines.borrow();
        // one line is centred in whatever height it was given, to line up with controls
        if lines.len() == 1 {
            cx.text(role, self.line(lines[0]), r, self.align, color);
            return;
        }
        // letters may leave their line by less than another line
        let (height, clip) = (cx.env.line(role), cx.target.clip());
        for (i, &line) in lines.iter().enumerate() {
            let y = r[1] + height * i as i32;
            if y < r[3] && y - height < clip[3] && y + 2 * height > clip[1] {
                cx.text(role, self.line(line), [r[0], y, r[2], y + height], self.align, color);
            }
        }
    }

    fn access(&self) -> Access {
        Access::new(if self.heading { Role::Heading } else { Role::Text }, &self.text)
    }
}
