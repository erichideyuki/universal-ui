// SPDX-License-Identifier: MPL-2.0

//! The parts a personality or a system also asks for: boxes, menus, scroll
//! bars, the window frame.

use uui_scene::shape::{Corners, blend_round, inset};
use uui_theme::{BorderKind, CaptionButton, ColorRef, Edge, Part, Rect, Rgb, ScrollPart, State, Target, draw_edge};

use crate::draw::Glyph;
use crate::measures::{FULL, layer};
use crate::{Flavour, Material, index};

impl Material {
    pub(crate) fn chrome(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) {
        let (m, c) = (self.m, self.c);
        let off = s.has(State::DISABLED);
        match part {
            Part::DialogFace => t.fill(r, self.system(colors, index::BTNFACE)),
            Part::PushButton => {
                let kind = if s.has(State::DEFAULT) { uui_theme::ButtonKind::Filled } else { uui_theme::ButtonKind::Outlined };
                self.button(t, kind, r, s);
            }
            Part::CheckBox => self.check_box(t, r, s),
            Part::RadioButton => self.radio(t, r, s),
            Part::GroupBox => self.stroke(t, r, m.r.card, 1, c.outline_variant),
            Part::FieldFrame => {
                let (line, width) = self.field_line(s, c.outline);
                self.stroke(t, r, m.r.field, width, line);
            }
            Part::DropButton => {
                self.state_layer(t, r, Corners::all(m.r.ibtn), c.on_surface, s);
                let glyph = if s.has(State::OPEN) { Glyph::Up } else { Glyph::Down };
                self.glyph(t, glyph, r, m.sicon, self.ink(part, s, colors));
            }
            Part::Scroll { part: which, vertical } => self.scroll(t, which, vertical, r, s, colors),
            Part::SizeGrip => {
                // three diagonal dots rows towards the corner
                let dot = self.dim(c.outline, s);
                for row in 0..3 {
                    for col in 0..3 - row {
                        let (x, y) = (r[2] - 4 - col * 4, r[3] - 4 - row * 4);
                        if x >= r[0] && y >= r[1] {
                            t.fill([x, y, x + 2, y + 2], dot);
                        }
                    }
                }
            }
            Part::FocusRect => self.stroke(t, r, m.r.bar, 2, c.primary),
            Part::Edge(edge) => self.edge(t, edge, r, colors),
            Part::WindowBorder { kind, width } => {
                let width = if kind == BorderKind::Thin { 1 } else { width };
                let active = if s.has(State::ACTIVE) { index::ACTIVEBORDER } else { index::INACTIVEBORDER };
                self.stroke(t, r, 0, width, self.system(colors, active));
                self.stroke(t, r, 0, 1, c.outline_variant);
            }
            Part::Caption => t.fill(r, self.caption_back(s, colors)),
            Part::CaptionButton(button) => self.caption_button(t, button, r, s, colors),
            Part::MenuBar => {
                t.fill(r, self.system(colors, index::MENUBAR));
                t.fill([r[0], r[3] - 1, r[2], r[3]], c.outline_variant);
            }
            Part::MenuItem => {
                let shape = Corners::all(m.r.menu_item);
                if !off && (s.has(State::CHECKED) || s.has(State::OPEN)) {
                    if self.flavour() == Flavour::Reference {
                        blend_round(t, r, shape, c.primary, layer::CHOSEN, self.smoothing());
                    } else {
                        self.fill_corners(t, r, shape, self.system(colors, index::HIGHLIGHT));
                    }
                }
                let over = s.when(s.has(State::SELECTED), State::HOT);
                self.state_layer(t, r, shape, c.on_surface, over);
                self.focus(t, r, m.r.menu_item, c.primary, s, 0);
            }
            Part::MenuPopup => self.surface(t, r, m.r.menu, self.system(colors, index::MENU), 2),
            Part::MenuSeparator => {
                let y = (r[1] + r[3]) / 2;
                t.fill([r[0], y, r[2], y + 1], c.outline_variant);
            }
            Part::MenuCheck => self.glyph(t, Glyph::Check, r, m.sicon, self.ink(part, s, colors)),
            Part::MenuArrow => self.glyph(t, Glyph::Right, r, m.sicon, self.ink(part, s, colors)),
            // `Common` is handled by the caller; `Part` may grow
            _ => {}
        }
    }

    /// Colour and width of the line of a field.
    pub(crate) fn field_line(&self, s: State, rest: Rgb) -> (Rgb, i32) {
        let c = self.c;
        let focus = s.has(State::FOCUSED) || s.has(State::OPEN);
        let line = if s.has(State::DISABLED) {
            uui_scene::shape::mix(c.surface, c.on_surface, layer::DISABLED_BOX)
        } else if s.has(State::ERROR) {
            c.error
        } else if focus {
            c.primary
        } else if s.has(State::HOT) {
            c.on_surface
        } else {
            rest
        };
        (line, if (focus || s.has(State::ERROR)) && !s.has(State::DISABLED) { 2 } else { 1 })
    }

    fn scroll(&self, t: &mut dyn Target, which: ScrollPart, vertical: bool, r: Rect, s: State, colors: &[ColorRef]) {
        let c = self.c;
        t.fill(r, self.system(colors, index::SCROLLBAR));
        match which {
            ScrollPart::Track => self.state_layer(t, r, Corners::NONE, c.on_surface, s.without(State::HOT)),
            ScrollPart::Thumb => {
                let mut r = inset(r, 2);
                if vertical && r[2] <= r[0] || !vertical && r[3] <= r[1] {
                    r = inset(r, -1);
                }
                let color = if s.has(State::PUSHED) {
                    c.on_surface_variant
                } else if s.has(State::HOT) {
                    uui_scene::shape::mix(c.outline, c.on_surface_variant, 160)
                } else {
                    c.outline
                };
                self.fill(t, r, FULL, self.dim(color, s));
            }
            ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
                self.state_layer(t, r, Corners::NONE, c.on_surface, s);
                let glyph = match (which, vertical) {
                    (ScrollPart::ArrowStart, true) => Glyph::Up,
                    (ScrollPart::ArrowStart, false) => Glyph::Left,
                    (_, true) => Glyph::Down,
                    (_, false) => Glyph::Right,
                };
                self.glyph(t, glyph, r, self.m.scroll, self.dim(c.on_surface_variant, s));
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

    pub(crate) fn caption_button(&self, t: &mut dyn Target, button: CaptionButton, r: Rect, s: State, colors: &[ColorRef]) {
        let c = self.c;
        let close = button == CaptionButton::Close;
        if close && !s.has(State::DISABLED) && (s.has(State::HOT) || s.has(State::PUSHED)) {
            t.fill(r, c.error);
            self.state_layer(t, r, Corners::NONE, c.on_error, s.without(State::HOT));
        } else {
            self.state_layer(t, r, Corners::NONE, c.on_surface, s);
        }
        let glyph = match button {
            CaptionButton::SystemMenu => Glyph::System,
            CaptionButton::Minimize => Glyph::Minimize,
            CaptionButton::Maximize => Glyph::Maximize,
            CaptionButton::Restore => Glyph::Restore,
            CaptionButton::Close => Glyph::Close,
            CaptionButton::Help => Glyph::Help,
        };
        let size = (r[3] - r[1]) * 7 / 15;
        self.glyph(t, glyph, r, size, self.ink(Part::CaptionButton(button), s, colors));
        self.focus(t, r, 0, c.primary, s, 0);
    }
}
