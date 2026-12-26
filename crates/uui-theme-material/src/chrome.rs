// SPDX-License-Identifier: MPL-2.0

//! The parts a personality or a system also asks for: boxes, menus, scroll
//! bars, the window frame.

use uui_scene::{mid, shape::{Corners, blend_round, inset, mix}};
use uui_theme::{BorderKind, ButtonForm, ButtonKind, CaptionButton, ColorRef, Edge, Fade, Moving, ONE, Part, Rect, Rgb, ScrollPart, State, Target, draw_edge};

use crate::draw::Glyph;
use crate::ripple::Layer;
use crate::tokens::T;
use crate::{Material, index};

impl Material {
    pub(crate) fn chrome(&self, t: &mut dyn Target, part: Part, r: Rect, m: &Moving<'_>, colors: &[ColorRef]) {
        let (s, fade) = (m.state(), &m.fade);
        let line = self.px(T::DividerLine);
        match part {
            Part::DialogFace => t.fill(r, self.system(colors, index::BTNFACE)),
            Part::PushButton => self.button(t, (if s.has(State::DEFAULT) { ButtonKind::Filled } else { ButtonKind::Outlined }, ButtonForm::default()), r, m),
            Part::CheckBox => self.check_box(t, r, m),
            Part::RadioButton => self.radio(t, r, m),
            Part::GroupBox => self.stroke(t, r, Corners::all(self.px(T::OutlinedCardShape)), line, self.rgb(T::DividerColor)),
            Part::FieldFrame => self.outline(t, r, fade),
            Part::DropButton => {
                let ink = self.ink_of(part, fade, colors);
                self.layer(t, Layer { r, shape: Corners::all(self.px(T::IconButtonShape)), face: None, ink, sees: Layer::ALL }, m);
                match fade.of(State::OPEN) {
                    0 => self.glyph(t, Glyph::Down, r, self.px(T::ButtonIconSize), ink),
                    ONE => self.glyph(t, Glyph::Up, r, self.px(T::ButtonIconSize), ink),
                    turned => self.arrow(t, Glyph::Down, r, self.px(T::ButtonIconSize), ink, 2 * turned),
                }
            }
            Part::Scroll { part: which, vertical } => self.scroll(t, which, vertical, r, m, colors),
            Part::SizeGrip => {
                // three diagonal rows of dots towards the corner
                let (dot, step, color) = (self.dp(2), self.dp(4), self.dim(self.rgb(T::SysOutline), s));
                for row in 0..3 {
                    for col in 0..3 - row {
                        let (x, y) = (r[2] - (col + 1) * step, r[3] - (row + 1) * step);
                        if x >= r[0] && y >= r[1] {
                            t.fill([x, y, x + dot, y + dot], color);
                        }
                    }
                }
            }
            Part::FocusRect => self.stroke(t, r, Corners::all(self.px(T::CornerExtraSmall)), self.px(T::FocusThickness), self.rgb(T::SysSecondary)),
            Part::Edge(edge) => self.edge(t, edge, r, colors),
            Part::WindowBorder { kind, width } => {
                let width = if kind == BorderKind::Thin { line } else { width };
                let active = if s.has(State::ACTIVE) { index::ACTIVEBORDER } else { index::INACTIVEBORDER };
                self.stroke(t, r, Corners::NONE, width, self.system(colors, active));
                self.stroke(t, r, Corners::NONE, line, self.rgb(T::DividerColor));
            }
            // the contour of the window is around it
            Part::Caption => self.fill(t, r, Corners::top(self.dp(crate::WINDOW_RADIUS) - line), self.caption_back(s, colors)),
            Part::CaptionButton(button) => self.caption_button(t, button, r, m, colors),
            Part::MenuBar => {
                t.fill(r, self.system(colors, index::MENUBAR));
                t.fill([r[0], r[3] - line, r[2], r[3]], self.rgb(T::DividerColor));
            }
            Part::MenuItem => {
                let shape = Corners::all(self.px(T::UMenuItemCorner));
                // selected is where the pointer or the keyboard is
                let face = self.cover(fade, |s| (!s.has(State::DISABLED) && (s.has(State::CHECKED) || s.has(State::OPEN))).then_some(T::MenusOnFace));
                self.layer(t, Layer { r, shape, face, ink: self.ink_of(part, fade, colors), sees: |s| s.when(s.has(State::SELECTED), State::HOT) }, m);
                self.focus(t, r, shape, m, true);
            }
            Part::MenuPopup => self.surface(t, r, self.px(T::MenusShape), self.system(colors, index::MENU), T::MenuLevel),
            Part::MenuSeparator => self.line(t, r, T::MenuLine, T::MenuLineColor),
            Part::MenuCheck => self.glyph(t, Glyph::Check, r, self.px(T::MenusIcon), self.ink_of(part, fade, colors)),
            Part::MenuArrow => self.glyph(t, Glyph::Right, r, self.px(T::MenusIcon), self.ink_of(part, fade, colors)),
            // `Common` is handled by the caller; `Part` may grow
            _ => {}
        }
    }

    /// The border of an outlined field.
    pub(crate) fn outline(&self, t: &mut dyn Target, r: Rect, fade: &Fade) {
        let shape = Corners::all(self.px(T::OutlinedFieldShape));
        if fade.state().has(State::DISABLED) {
            // blended as a whole, so that it does not get darker where two sides meet
            let color = mix(self.rgb(T::SysSurface), self.rgb(T::SysOnSurface), self.alpha(T::FieldLineOff));
            return self.stroke(t, r, shape, self.px(T::FieldLine), color);
        }
        let color = |s: State| {
            self.rgb(if s.has(State::ERROR) {
                T::FieldLineError
            } else if s.has(State::FOCUSED) || s.has(State::OPEN) {
                T::FieldLineFocusColor
            } else if s.has(State::HOT) {
                T::FieldLineHot
            } else {
                T::FieldLineColor
            })
        };
        self.stroke(t, r, shape, self.outline_width(fade), fade.mix(color));
    }

    pub(crate) fn outline_width(&self, fade: &Fade) -> i32 {
        let focus = |s: State| (s.has(State::FOCUSED) || s.has(State::OPEN)) && !s.has(State::DISABLED);
        fade.measure(|s| self.px(if focus(s) { T::FieldLineFocus } else { T::FieldLine })).max(1)
    }

    fn scroll(&self, t: &mut dyn Target, which: ScrollPart, vertical: bool, r: Rect, m: &Moving<'_>, colors: &[ColorRef]) {
        let s = m.state();
        let quiet = self.rgb(T::SysOnSurfaceVariant);
        // What is behind shows, such as the highlight of a menu row, which goes to the edge; a consumer with a colour of
        // its own gets it whole. The thumb is painted over the track.
        let color = self.system(colors, index::SCROLLBAR);
        if color != self.system(&[], index::SCROLLBAR) {
            t.fill(r, color);
        } else if which != ScrollPart::Thumb {
            blend_round(t, r, Corners::NONE, quiet, self.alpha(T::Hovered), self.smoothing());
        }
        match which {
            ScrollPart::Track => self.layer(t, Layer { r, shape: Corners::NONE, face: None, ink: quiet, sees: |s| s.without(State::HOT) }, m),
            ScrollPart::Thumb => {
                let (margin, room) = (self.dp(2), if vertical { r[2] - r[0] } else { r[3] - r[1] });
                let r = if room > 2 * margin { inset(r, margin) } else { r };
                let rest = self.rgb(T::SysOutline);
                let color = m.fade.mix(|s| {
                    if s.has(State::PUSHED) {
                        quiet
                    } else if s.has(State::HOT) {
                        mix(rest, quiet, 160)
                    } else {
                        rest
                    }
                });
                self.fill(t, r, Corners::FULL, self.dim(color, s));
            }
            ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
                self.layer(t, Layer { r, shape: Corners::NONE, face: None, ink: quiet, sees: Layer::ALL }, m);
                let glyph = match (which, vertical) {
                    (ScrollPart::ArrowStart, true) => Glyph::Up,
                    (ScrollPart::ArrowStart, false) => Glyph::Left,
                    (_, true) => Glyph::Down,
                    (_, false) => Glyph::Right,
                };
                self.glyph(t, glyph, r, self.px(T::UScrollBar), self.dim(quiet, s));
            }
        }
    }

    /// The generic bevel in the colours measured from `DrawEdge` (`ORIGEM.md`).
    fn edge(&self, t: &mut dyn Target, edge: Edge, r: Rect, colors: &[ColorRef]) {
        use index::{BTNFACE, BTNHIGHLIGHT, BTNSHADOW, DKSHADOW, LIGHT3D};
        let pair = |a, b| (self.system(colors, a), self.system(colors, b));
        let outer = [pair(LIGHT3D, DKSHADOW), pair(BTNSHADOW, BTNHIGHLIGHT)];
        let inner = [pair(BTNHIGHLIGHT, BTNSHADOW), pair(DKSHADOW, LIGHT3D)];
        draw_edge(t, r, edge, outer, inner, self.system(colors, BTNFACE));
    }

    pub(crate) fn caption_back(&self, s: State, colors: &[ColorRef]) -> Rgb {
        self.system(colors, if s.has(State::ACTIVE) { index::ACTIVECAPTION } else { index::INACTIVECAPTION })
    }

    /// Ink of the title and of the caption buttons.
    pub(crate) fn caption_ink(&self, s: State, colors: &[ColorRef]) -> Rgb {
        self.system(colors, if s.has(State::ACTIVE) { index::CAPTIONTEXT } else { index::INACTIVECAPTIONTEXT })
    }

    pub(crate) fn caption_button(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, m: &Moving<'_>, colors: &[ColorRef]) {
        let ink = self.ink_of(Part::CaptionButton(button), &m.fade, colors);
        // a circle, with room to its neighbours
        let side = self.dp(32).min(r[2] - r[0]).min(r[3] - r[1]);
        let (x, y) = (mid(r[0], r[2], side), mid(r[1], r[3], side));
        let round = [x, y, x + side, y + side];
        self.layer(t, Layer { r: round, shape: Corners::FULL, face: None, ink, sees: Layer::ALL }, m);
        let glyph = match button {
            CaptionButton::SystemMenu => Glyph::System,
            CaptionButton::Minimize => Glyph::Minimize,
            CaptionButton::Maximize => Glyph::Maximize,
            CaptionButton::Restore => Glyph::Restore,
            CaptionButton::Close => Glyph::Close,
            CaptionButton::Help => Glyph::Help,
        };
        self.glyph(t, glyph, r, self.dp(14), ink);
        self.focus(t, round, Corners::FULL, m, true);
    }
}
