// SPDX-License-Identifier: MPL-2.0
//! The drop-down (destination: `uui-inputs`): the closed field (the value and the arrow), its borderless variant (only
//! the hover band and the arrow), and the menu it opens with the current option marked. Behaviour and geometry are
//! here; the frame, the band and the arrow are drawn by the theme (`PartPainter`). The menu is the one of
//! `components::menu` (inputs depend on overlays: `docs/packages.md` section 3): the app builds it with `Menu::new` and
//! marks the current option.
use crate::canvas::{Canvas, Font, Rect};
use crate::paint;
use crate::theme::{Metric, Part, PartPainter, State, need};

/// The state of a field or a band: `open` is the drop-down with its menu out (the theme shows it focused).
pub fn state(hover: bool, pressed: bool, disabled: bool, open: bool) -> State {
    State::NONE.when(disabled, State::DISABLED).when(hover && !disabled, State::HOT).when(pressed && !disabled, State::PUSHED).when(open, State::FOCUSED)
}

/// A closed drop-down in `r`: the frame (with its interior), the value cut to what fits, and the arrow. `note` is told
/// the text before it is drawn.
pub fn field(cv: &mut Canvas, theme: &dyn PartPainter, r: Rect, value: &str, font: &Font, st: State, under: Option<u32>, note: &mut dyn FnMut(&Font, i32, i32, i32, &str)) {
    let h = r[3] - r[1];
    theme.draw(cv, Part::FieldFrame, r, st, under);
    let tx = r[0] + need(theme, Metric::FieldTextInset, h);
    let width = r[2] - tx - need(theme, Metric::FieldTrail, h);
    let fg = theme.label(Part::FieldFrame, st).color;
    note(font, tx, r[1] + h / 2, width, value);
    paint::text_fit(cv, font, tx, r[1] + h / 2, width, value, fg);
    theme.draw(cv, Part::DropButton, arrow(theme, r), st, under);
}

/// The arrow box of a closed drop-down in `r`.
fn arrow(theme: &dyn PartPainter, r: Rect) -> Rect {
    let (w, inset) = (need(theme, Metric::FieldArrowWidth, r[3] - r[1]), need(theme, Metric::FieldArrowInset, r[3] - r[1]));
    [r[2] - inset - w, r[1], r[2] - inset, r[3]]
}

/// The width of a borderless drop-down (the text, a gap and the arrow).
pub fn borderless_width(theme: &dyn PartPainter, font: &Font, text: &str) -> i32 {
    font.width(text) + 6 + need(theme, Metric::FieldArrowWidth, 0)
}

/// The hit rectangle of a borderless drop-down at (`x`, `y`) of height `h` and width `w` (also the hover band).
pub fn borderless_band(x: i32, y: i32, w: i32, h: i32) -> Rect {
    [x - 6, y + 2, x + w + 6, y + h - 2]
}

/// A borderless drop-down at (`x`, `y`): the hover band (the theme's `MenuItem` in `HOT`) when `st` is hot or open, the
/// text in `base` (the app's text colour, unless the band changes it) and the arrow. At most `w` wide.
#[allow(clippy::too_many_arguments)]
pub fn borderless(cv: &mut Canvas, theme: &dyn PartPainter, x: i32, y: i32, w: i32, h: i32, text: &str, font: &Font, st: State, base: u32, under: Option<u32>, note: &mut dyn FnMut(&Font, i32, i32, i32, &str)) {
    let lit = st.has(State::HOT) || st.has(State::FOCUSED);
    let aw = need(theme, Metric::FieldArrowWidth, 0);
    if lit {
        theme.draw(cv, Part::MenuItem, borderless_band(x, y, w, h), State::HOT, under);
    }
    let room = w - aw - 6;
    let fg = if lit { theme.label(Part::MenuItem, State::HOT).color } else { base };
    note(font, x, y + h / 2, room, text);
    paint::text_fit(cv, font, x, y + h / 2, room, text, fg);
    let ax = x + font.width(text).min(room) + 6;
    theme.draw(cv, Part::DropButton, [ax, y, ax + aw, y + h], st.with(State::BORDERLESS), under);
}
