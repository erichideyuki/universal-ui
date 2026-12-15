// SPDX-License-Identifier: MPL-2.0
//! The Material drawing of the menu and the drop-down (destination: `uui-theme-material`), from the tokens of the
//! style in use (`tokens.rs`): the Lite family of the POC (M3 reference, Lite, superdense).
//!
//! The Lite and superdense drawing of the popup reproduces the one the configurator had (surface, outline,
//! `secondary_container` for the current option, the check). The M3 reference takes the numbers of `u-menu` and
//! `u-select` of `D:\Projects\universal-material` (BSD-3-Clause, Google LLC; only numbers are cited, no code ported):
//! `src/menu/menu.styles.scss` (surface-container, corner extra-small, padding-block 8, min width 112, max width 280,
//! elevation level 2), `src/menu/menu-item.styles.scss` (item height 40 in the compact density, padding-inline 12, icon
//! 1.5rem, gap 12) and `src/select/option.styles.scss` (selected option: primary at 12 % with primary text).
use crate::canvas::{Canvas, Rect};
use crate::lite_colors::Scheme;
use crate::lite_icons::Ic;
use crate::paint;
use crate::theme::{Drawn, Label, Metric, Part, PartPainter, Role, State};
use crate::tokens::{STYLES, Tokens, mix};

pub struct MaterialTheme {
    k: &'static Tokens,
    c: Scheme,
    /// The M3 reference (style 0): the numbers of `u-menu` / `u-select`.
    m3: bool,
}

impl MaterialTheme {
    pub fn new(style: usize, scheme: Scheme) -> MaterialTheme {
        MaterialTheme { k: &STYLES[style.min(2)], c: scheme, m3: style == 0 }
    }

    /// The surface of the popup.
    fn base(&self) -> u32 {
        if self.m3 { self.c.surface_container } else { self.c.surface }
    }

    /// The size of the check mark (`u-menu`: icon 24 in the reference).
    fn check_size(&self) -> i32 {
        if self.m3 { 24 } else { self.k.sicon }
    }

    fn disabled_text(&self) -> u32 {
        mix(self.c.surface, self.c.on_surface, 38)
    }
}

impl PartPainter for MaterialTheme {
    fn draw(&self, cv: &mut Canvas, part: Part, r: Rect, st: State, under: Option<u32>) -> Drawn {
        let (k, c) = (self.k, self.c);
        let (x, y, w, h) = (r[0], r[1], r[2] - r[0], r[3] - r[1]);
        match part {
            Part::MenuPopup => {
                paint::shadow(cv, k.shadow, x, y, w, h, k.r.menu, 2);
                paint::rrs(cv, x, y, w, h, k.r.menu, self.base(), if self.m3 { None } else { Some(c.outline) }, 1);
            }
            Part::MenuItem => {
                let base = under.unwrap_or_else(|| self.base());
                let sel = st.has(State::CHECKED);
                let lit = st.has(State::HOT) || st.has(State::SELECTED);
                if sel || lit {
                    let bg = if sel {
                        if self.m3 {
                            let tint = mix(base, c.primary, 12);
                            if lit { mix(tint, c.on_surface, 8) } else { tint }
                        } else {
                            mix(c.secondary_container, c.on_secondary_container, if lit { 8 } else { 0 })
                        }
                    } else {
                        mix(base, c.on_surface, if st.has(State::PUSHED) { 14 } else { 8 })
                    };
                    paint::rr(cv, x, y, w, h, k.r.menu_item, bg);
                }
            }
            Part::MenuSeparator => paint::fill(cv, x, y + 4, w, 1, c.outline_variant),
            Part::MenuCheck => {
                let size = self.check_size();
                paint::icon(cv, Ic::Check, x, y, size, h, self.label(Part::MenuItem, st).color, size);
            }
            Part::FieldFrame => {
                let disabled = st.has(State::DISABLED);
                let open = st.has(State::FOCUSED);
                let line = if disabled {
                    mix(c.surface_container, c.on_surface, 12)
                } else if open {
                    c.primary
                } else if st.has(State::HOT) {
                    c.on_surface
                } else {
                    c.outline
                };
                let bg = if st.has(State::PUSHED) { mix(c.surface, c.on_surface, 8) } else { c.surface };
                paint::rrs(cv, x, y, w, h, k.r.field.min(h / 2), bg, Some(line), if open { 2 } else { 1 });
            }
            Part::DropButton => {
                let color = self.label(Part::DropButton, st).color;
                paint::icon(cv, Ic::Chevron, x, y, w, h, color, k.sicon);
            }
        }
        Drawn::Done
    }

    fn label(&self, part: Part, st: State) -> Label {
        let c = self.c;
        let color = match part {
            Part::DropButton => {
                if st.has(State::DISABLED) { self.disabled_text() } else { c.on_surface_variant }
            }
            Part::FieldFrame => {
                if st.has(State::DISABLED) { self.disabled_text() } else { c.on_surface }
            }
            _ => {
                if st.has(State::DISABLED) {
                    mix(self.base(), c.on_surface, 38)
                } else if st.has(State::CHECKED) {
                    if self.m3 { c.primary } else { c.on_secondary_container }
                } else {
                    c.on_surface
                }
            }
        };
        Label { color, emboss: None }
    }

    fn text_color(&self, role: Role, _st: State) -> u32 {
        match role {
            Role::Secondary | Role::Caption => self.c.on_surface_variant,
            Role::Surface => self.base(),
        }
    }

    fn metric(&self, metric: Metric, extent: i32) -> Option<i32> {
        let k = self.k;
        Some(match metric {
            Metric::MenuItemHeight => if self.m3 { 40 } else { k.item },
            Metric::MenuItemInset => if self.m3 { 0 } else { 4 },
            Metric::MenuTextInset => if self.m3 { 12 } else { 10 },
            Metric::MenuPadding => if self.m3 { 8 } else { 4 },
            Metric::MenuSeparatorHeight => 9,
            Metric::MenuCaptionHeight => k.small + 8,
            Metric::MenuCheckColumn => self.check_size() + 12,
            Metric::MenuSecondaryGap => 8,
            Metric::MenuMinWidth => return if self.m3 { Some(112) } else { None },
            Metric::MenuMaxWidth => return if self.m3 { Some(280) } else { None },
            // the stepped shadow of level 2 reaches 4 px at the sides and 6 below (`paint::shadow`)
            Metric::PopupOverhang => if k.shadow { 6 } else { 0 },
            Metric::FieldTextInset => if extent >= 40 { 14 } else { 10 },
            Metric::FieldTrail => 30,
            Metric::FieldArrowWidth => k.sicon,
            Metric::FieldArrowInset => 18 - (k.sicon - k.sicon / 2),
        })
    }

    fn name(&self) -> &'static str {
        "material"
    }
}
