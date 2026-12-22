// SPDX-License-Identifier: MPL-2.0

//! Status bar: fields of text along the bottom of a window (WAI-ARIA "status"
//! role).

use alloc::string::String;
use alloc::vec::Vec;

use uui_core::*;

/// A field of the bar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StatusField {
    /// Text.
    pub text: String,
    /// Width in pixels; the fields without one share what is left.
    pub width: Option<i32>,
}

/// A status bar. It emits nothing.
#[derive(Clone, Debug, Default)]
pub struct StatusBar {
    fields: Vec<StatusField>,
    grip: bool,
}

impl StatusBar {
    /// A bar with one field.
    pub fn new(text: &str) -> StatusBar {
        StatusBar::default().field(text, None)
    }

    /// Adds a field at the end.
    pub fn field(mut self, text: &str, width: Option<i32>) -> StatusBar {
        self.fields.push(StatusField { text: text.into(), width });
        self
    }

    /// Shows the size grip in the corner.
    pub fn grip(mut self) -> StatusBar {
        self.grip = true;
        self
    }

    /// The fields.
    pub fn fields(&self) -> &[StatusField] {
        &self.fields
    }

    /// Changes the text of a field.
    pub fn set_text(&mut self, i: usize, text: &str) {
        if let Some(f) = self.fields.get_mut(i) {
            f.text = text.into();
        }
    }

    fn rects(&self, env: &Env, r: Rect) -> Vec<Rect> {
        let grip = if self.grip { env.style.size(Size::StatusBar) } else { 0 };
        let end = r[2] - grip;
        let fixed: i32 = self.fields.iter().filter_map(|f| f.width).sum();
        let mut free = (end - r[0] - fixed).max(0);
        let mut shares = self.fields.iter().filter(|f| f.width.is_none()).count() as i32;
        let mut x = r[0];
        self.fields
            .iter()
            .map(|f| {
                let w = f.width.unwrap_or_else(|| {
                    let share = free / shares;
                    free -= share;
                    shares -= 1;
                    share
                });
                x += w;
                [(x - w).min(end), r[1], x.min(end), r[3]]
            })
            .collect()
    }
}

impl Widget for StatusBar {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let gap = cx.size(Size::Gap);
        let w = self.fields.iter().map(|f| f.width.unwrap_or_else(|| cx.env.width(TextRole::Small, &f.text) + 2 * gap)).sum::<i32>();
        (w.min(max.0), cx.size(Size::StatusBar).min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let (r, state) = (cx.rect, cx.state);
        cx.common(Common::StatusBar, r, state);
        let gap = cx.size(Size::Gap);
        for (i, (f, q)) in self.fields.iter().zip(self.rects(cx.env, r)).enumerate() {
            if i > 0 {
                cx.common(Common::Divider, [q[0], q[1] + 3, q[0] + 1, q[3] - 3], state);
            }
            cx.label_text(TextRole::Small, Common::StatusBar, state, &f.text, [q[0] + gap, q[1], q[2] - gap / 2, q[3]], Align::Start);
        }
        if self.grip {
            let side = r[3] - r[1];
            cx.part(Part::SizeGrip, [r[2] - side, r[1], r[2], r[3]], state);
        }
    }

    fn access(&self) -> Access {
        let mut text = String::new();
        for f in self.fields.iter().filter(|f| !f.text.is_empty()) {
            if !text.is_empty() {
                text.push_str(", ");
            }
            text.push_str(&f.text);
        }
        Access::new(Role::Status, &text)
    }
}
