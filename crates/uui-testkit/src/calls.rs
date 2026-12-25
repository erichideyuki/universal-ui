// SPDX-License-Identifier: MPL-2.0

//! A text engine that notes what it is asked for.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::{Rgb, Target};
use uui_text::{FontId, FontMetrics, FontSpec, Text, TextEngine};

/// What an engine was asked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Call {
    /// The advances of a text.
    Advances(String),
    /// A text drawn: where, on the target it was given, and whether that one turns it over.
    Draw(i32, String, bool),
}

/// Another engine, with a list of what was asked of it.
pub struct Calls<E> {
    /// Who does it.
    pub engine: E,
    /// What was asked since it was last emptied.
    pub log: Rc<RefCell<Vec<Call>>>,
}

fn written(text: Text<'_>) -> String {
    match text {
        Text::Utf8(s) => s.into(),
        Text::Utf16(s) => String::from_utf16_lossy(s),
    }
}

impl<E: TextEngine> TextEngine for Calls<E> {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        self.engine.open(spec)
    }
    fn close(&mut self, font: FontId) {
        self.engine.close(font);
    }
    fn metrics(&self, font: FontId) -> FontMetrics {
        self.engine.metrics(font)
    }
    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]) {
        self.log.borrow_mut().push(Call::Advances(written(text)));
        self.engine.advances(font, text, out);
    }
    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, dx: Option<&[i32]>, color: Rgb) {
        self.log.borrow_mut().push(Call::Draw(x, written(text), t.mirrored()));
        self.engine.draw(t, font, x, baseline, text, dx, color);
    }
}
