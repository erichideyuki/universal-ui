// SPDX-License-Identifier: MPL-2.0

//! Static text.

use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use uui_core::{Access, Align, Arrange, ColorRole, Extent, Measure, Paint, ParagraphSpan, Rect, Rgb, Role, Run, State, TextRole, UNBOUNDED, Widget};

/// A text, on one line or wrapped.
#[derive(Clone, Debug)]
pub struct Label {
    text: String,
    role: Option<TextRole>,
    color: ColorRole,
    wrap: bool,
    align: Align,
    /// Level of a heading.
    heading: Option<u32>,
    /// The control beside it says it.
    names_control: bool,
    /// Bytes of each line in the width it was given, so that painting does not
    /// break the text again.
    lines: RefCell<Vec<(usize, usize)>>,
}

impl Label {
    /// A line of body text.
    pub fn new(text: &str) -> Label {
        Label { text: text.into(), role: None, color: ColorRole::Text, wrap: false, align: Align::Start, heading: None, names_control: false, lines: RefCell::default() }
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

    /// Exposed as a heading of the second level, a part of the screen; the title
    /// of the screen is of the first ([`Label::heading_level`]).
    pub fn heading(self) -> Label {
        self.heading_level(2)
    }

    /// Exposed as a heading of a level from 1, the title of the screen, to 6.
    pub fn heading_level(mut self, level: u32) -> Label {
        self.heading = Some(level.clamp(1, 6));
        self
    }

    /// It is the visible name of the control beside it, which already has it
    /// (a slider, a group of radio buttons): not said a second time.
    pub fn names_control(mut self) -> Label {
        self.names_control = true;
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

    fn font(&self) -> TextRole {
        self.role.unwrap_or(if self.heading.is_some() { TextRole::Title } else { TextRole::Body })
    }
}

/// A line of [`uui_core::Env::wrap`], without the space it was broken at. The paragraph is kept in
/// `last` for the next line.
fn run<'a>(text: &'a str, (from, to): (usize, usize), last: &mut Option<ParagraphSpan>) -> Run<'a> {
    let of = last.filter(|p| from <= p.to).unwrap_or_else(|| ParagraphSpan::at(text, from));
    *last = Some(of);
    of.line(text, (from, from + text[from..to].trim_end_matches(' ').len()))
}

/// Paints `lines` of a text, from [`uui_core::Env::wrap`], one below the other from the top of
/// `r`: those that start inside it and are in sight.
pub fn draw_lines(cx: &mut Paint<'_>, role: TextRole, text: &str, lines: &[(usize, usize)], r: Rect, align: Align, color: Rgb) {
    // letters may leave their line by less than another line
    let (height, clip, mut last) = (cx.env.line(role), cx.target.clip(), None);
    for (i, &line) in lines.iter().enumerate() {
        let y = r[1] + height * i as i32;
        if y < r[3] && y - height < clip[3] && y + 2 * height > clip[1] {
            cx.text(role, run(text, line, &mut last), [r[0], y, r[2], y + height], align, color);
        }
    }
}

impl Widget for Label {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let role = self.font();
        let line = cx.env.line(role);
        let room = if self.wrap { max.0 } else { UNBOUNDED };
        let lines = cx.env.wrap(role, &self.text, room);
        let mut last = None;
        let width = lines.iter().map(|&l| cx.env.width(role, run(&self.text, l, &mut last))).max().unwrap_or(0);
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
            cx.text(role, self.text.trim_end_matches(' '), r, self.align, color);
        } else {
            draw_lines(cx, role, &self.text, &lines, r, self.align, color);
        }
    }

    fn access(&self) -> Access {
        let role = match self.heading {
            _ if self.names_control || self.text.trim().is_empty() => Role::None,
            Some(_) => Role::Heading,
            None => Role::Text,
        };
        Access { level: self.heading, ..Access::new(role, &self.text) }
    }
}
