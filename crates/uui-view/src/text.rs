// SPDX-License-Identifier: MPL-2.0

//! A text of a box.

use alloc::boxed::Box;
use alloc::vec::Vec;
use core::cell::RefCell;

use uui_core::shape::{inset, intersect};
use uui_core::{Access, Align, Arrange, ColorRole, Direction, Env, Extent, Measure, Paint, ParagraphSpan, Rect, Role, Run, TextRole, UNBOUNDED, Widget};

/// What a box says of the texts inside it; what it does not say comes from the
/// box around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Words {
    pub font: Option<Font>,
    pub strong: Option<bool>,
    pub align: Option<Align>,
    pub flow: Option<Flow>,
}

/// The size of the letters: the theme has a font for each role, and no other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Font {
    Small,
    Body,
    Title,
    Headline,
    Role(TextRole),
}

/// What a text does when it does not fit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flow {
    /// It breaks in lines.
    Wrap,
    /// One line, which asks for its whole width.
    Line,
    /// One line, cut with an ellipsis.
    Cut,
    /// At most these lines, the last one cut.
    Clamp(u8),
}

impl Words {
    /// These, and what they do not say from `above`.
    pub fn over(self, above: Words) -> Words {
        Words { font: self.font.or(above.font), strong: self.strong.or(above.strong), align: self.align.or(above.align), flow: self.flow.or(above.flow) }
    }

    pub fn role(self) -> TextRole {
        match self.font.unwrap_or(Font::Body) {
            Font::Small => TextRole::Small,
            Font::Body if self.strong == Some(true) => TextRole::Strong,
            Font::Body => TextRole::Body,
            Font::Title => TextRole::Title,
            Font::Headline => TextRole::Headline,
            Font::Role(role) => role,
        }
    }
}

/// A text inside a box: its font, alignment and colour are those of the boxes
/// around it. Get it with [`uui_core::Ui::get_mut`] to change it.
#[derive(Clone, Debug)]
pub struct Text {
    text: Box<str>,
    pub(crate) words: Words,
    /// Bytes of each line, in the width it was given; empty when it is one.
    lines: RefCell<Vec<(u32, u32)>>,
}

/// A text, as [`crate::Arranged`] boxes take from a string.
pub fn text(text: &str) -> Text {
    Text { text: text.into(), words: Words::default(), lines: RefCell::default() }
}

impl Text {
    /// The text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Replaces the text.
    pub fn set_text(&mut self, text: &str) {
        self.text = text.into();
        self.lines.take();
    }

    fn wraps(&self) -> bool {
        matches!(self.words.flow, None | Some(Flow::Wrap | Flow::Clamp(_)))
    }

    /// How many of `n` lines are shown.
    fn shown(&self, n: usize) -> usize {
        if let Some(Flow::Clamp(most)) = self.words.flow { n.min(usize::from(most).max(1)) } else { n }
    }

    /// The lines in a width; none when all of it is one.
    fn break_in(&self, env: &mut Env, width: i32) -> Vec<(u32, u32)> {
        if !self.wraps() {
            return Vec::new();
        }
        let role = self.words.role();
        if !self.text.contains('\n') && env.width(role, &self.text) <= width {
            return Vec::new();
        }
        env.wrap(role, &self.text, width).into_iter().map(|(a, b)| (a as u32, b as u32)).collect()
    }

    /// The first `n` lines, without the spaces they were broken at; the last one goes on to the end of its
    /// paragraph, to be cut, when there are more.
    fn runs<'a>(&'a self, lines: &'a [(u32, u32)], n: usize) -> impl Iterator<Item = Run<'a>> {
        let mut p = ParagraphSpan::at(&self.text, 0);
        lines[..n].iter().enumerate().map(move |(i, line)| {
            let (from, to) = (line.0 as usize, line.1 as usize);
            if from > p.to {
                p = ParagraphSpan::at(&self.text, from);
            }
            let rest = &self.text[from..p.to];
            match i + 1 == n && n < lines.len() {
                true if Direction::Auto.is_plain(&self.text[p.from..p.to]) => rest.into(),
                true => p.line(&self.text, (from, p.to)),
                false => p.line(&self.text, (from, from + self.text[from..to].trim_end_matches(' ').len())),
            }
        })
    }

    /// The width of its longest word, or of all of it when it does not break.
    pub(crate) fn least(&self, env: &mut Env) -> i32 {
        let role = self.words.role();
        match self.words.flow {
            Some(Flow::Cut) => 0,
            Some(Flow::Line) => env.width(role, &self.text),
            _ => self.text.split_whitespace().map(|word| env.width(role, word)).max().unwrap_or(0),
        }
    }
}

impl Widget for Text {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let role = self.words.role();
        let height = cx.env.line(role);
        let lines = self.break_in(cx.env, max.0);
        if lines.is_empty() {
            return (cx.env.width(role, &self.text).min(max.0), height);
        }
        let shown = self.shown(lines.len());
        let width = self.runs(&lines[..shown], shown).map(|run| cx.env.width(role, run)).max().unwrap_or(0);
        (width.min(max.0), height * shown as i32)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        *self.lines.borrow_mut() = self.break_in(cx.env, r[2] - r[0]);
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        // letters leave a tight rectangle, but no farther than the engine
        // paints again
        let clip = cx.target.clip();
        cx.target.set_clip(intersect(clip, inset(cx.rect, -cx.px(4))));
        self.paint_lines(cx);
        cx.target.set_clip(clip);
    }

    fn passes_cursor(&self) -> bool {
        true
    }

    fn access(&self) -> Access {
        Access::new(if self.text.trim().is_empty() { Role::None } else { Role::Text }, &self.text)
    }
}

impl Text {
    fn paint_lines(&self, cx: &mut Paint<'_>) {
        let (role, align, r) = (self.words.role(), self.words.align.unwrap_or(Align::Start), cx.rect);
        let color = cx.inherited.text.unwrap_or_else(|| cx.color(if cx.state.has(uui_core::State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Text }));
        let lines = self.lines.borrow();
        if lines.is_empty() {
            return cx.text(role, &self.text, r, align, color);
        }
        let (height, clip, shown) = (cx.env.line(role), cx.target.clip(), self.shown(lines.len()));
        for (i, run) in self.runs(&lines, shown).enumerate() {
            let y = r[1] + height * i as i32;
            // letters may leave their line by less than another line
            if y < r[3] && y - height < clip[3] && y + 2 * height > clip[1] {
                cx.text(role, run, [r[0], y, r[2], y + height], align, color);
            }
        }
    }
}

/// So that a limit of [`UNBOUNDED`] never breaks a line.
const _: () = assert!(UNBOUNDED > 1 << 16);
