// SPDX-License-Identifier: MPL-2.0

//! One text engine for all the surfaces of a thread. A form has a surface for
//! each control, and most of them write in the same font: each font is opened,
//! and each letter drawn, once.

use std::cell::RefCell;
use std::rc::Rc;

use uui_core::{Rgb, Target};
use uui_text::{FontId, FontMetrics, FontSpec, Smoothing, Text, TextEngine};
use uui_text_gdi::Gdi;

/// Fonts kept open with nobody using them, for a surface that lives only to
/// measure something.
const IDLE: usize = 8;

type Key = (String, i32, u16, [bool; 5]);

struct Open {
    key: Key,
    font: FontId,
    users: u32,
}

#[derive(Default)]
struct Pool {
    gdi: Gdi,
    open: Vec<Open>,
}

impl Pool {
    fn release(&mut self, font: FontId) {
        if let Some(o) = self.open.iter_mut().find(|o| o.font == font) {
            o.users -= 1;
        }
        // the oldest first
        while self.open.iter().filter(|o| o.users == 0).count() > IDLE
            && let Some(at) = self.open.iter().position(|o| o.users == 0)
        {
            let old = self.open.remove(at);
            self.gdi.close(old.font);
        }
    }
}

thread_local! {
    static POOL: Rc<RefCell<Pool>> = Rc::default();
}

/// The engine of one surface.
pub struct Shared {
    pool: Rc<RefCell<Pool>>,
    mine: Vec<FontId>,
}

impl Shared {
    pub fn new() -> Shared {
        Shared { pool: POOL.with(Rc::clone), mine: Vec::new() }
    }
}

impl Drop for Shared {
    fn drop(&mut self) {
        let pool = &mut *self.pool.borrow_mut();
        self.mine.drain(..).for_each(|f| pool.release(f));
    }
}

impl TextEngine for Shared {
    fn open(&mut self, spec: &FontSpec<'_>) -> FontId {
        let face = match spec.face {
            Text::Utf8(s) => s.to_owned(),
            Text::Utf16(s) => String::from_utf16_lossy(s),
        };
        let key = (face, spec.height64, spec.weight, [spec.italic, spec.underline, spec.strike, spec.fixed_pitch, spec.smoothing == Smoothing::Mono]);
        let pool = &mut *self.pool.borrow_mut();
        let at = pool.open.iter().position(|o| o.key == key).unwrap_or_else(|| {
            let font = pool.gdi.open(spec);
            pool.open.push(Open { key, font, users: 0 });
            pool.open.len() - 1
        });
        pool.open[at].users += 1;
        let font = pool.open[at].font;
        self.mine.push(font);
        font
    }

    fn close(&mut self, font: FontId) {
        if let Some(at) = self.mine.iter().position(|f| *f == font) {
            self.mine.swap_remove(at);
            self.pool.borrow_mut().release(font);
        }
    }

    fn metrics(&self, font: FontId) -> FontMetrics {
        self.pool.borrow().gdi.metrics(font)
    }

    fn advances(&mut self, font: FontId, text: Text<'_>, out: &mut [i32]) {
        self.pool.borrow_mut().gdi.advances(font, text, out);
    }

    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text<'_>, dx: Option<&[i32]>, color: Rgb) {
        self.pool.borrow_mut().gdi.draw(t, font, x, baseline, text, dx, color);
    }
}
