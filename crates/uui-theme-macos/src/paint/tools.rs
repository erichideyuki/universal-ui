// SPDX-License-Identifier: MPL-2.0

//! The ribbon and the movable toolbars (`docs/ribbon.md`, the mockup). The system has toolbars and no ribbon: the drawing
//! is ours, soft, with no line around a box inside a line around a bar.

use super::*;

impl Pen<'_> {
    /// A surface with a soft shadow of its own and a line.
    fn sheet(&mut self, r: Rect, radius: i32, (blur, dy, alpha): m::Shadow, face: Rgb, line: Rgb) {
        if self.shadows && blur > 0 {
            let (blur, dy) = (self.px(blur), self.px(dy));
            soft_shadow(self.t, r, radius.min((r[3] - r[1]) / 2).min((r[2] - r[0]) / 2), blur, dy, alpha);
        }
        self.framed(r, radius, face, line);
    }

    /// The face of a docked bar: apart from the window in both schemes.
    fn bar_face(&self) -> Rgb {
        if self.theme.dark { self.p.glass } else { self.p.card }
    }

    fn tool(&mut self, r: Rect, place: Place, column: bool) {
        let radius = self.px(m::TOOL_RADIUS);
        let corners = place.joined(radius, column);
        let on = self.has(State::CHECKED) || self.has(State::SELECTED);
        let off = self.disabled();
        let pushed = !off && (self.has(State::PUSHED) || self.has(State::OPEN));
        let hot = !off && self.has(State::HOT);
        let accent = if on && !off { m::TOOL_ON } else { 0 };
        if accent > 0 {
            blend_round(self.t, r, corners, self.accent, accent, self.smooth);
        }
        let layer = match () {
            () if pushed => m::TOOL_PUSHED,
            () if hot => m::TOOL_HOT,
            () if off && on => m::TOOL_HOT,
            () => 0,
        };
        if layer > 0 {
            blend_round(self.t, r, corners, self.p.ink, layer, self.smooth);
        }
        // between the halves, where the second has a face
        if place == Place::Last && (accent > 0 || layer > 0) {
            let w = self.line(1);
            let d = if column { (r[2] - r[0]) / 5 } else { (r[3] - r[1]) / 5 };
            let q = if column { [r[0] + d, r[1], r[2] - d, r[1] + w] } else { [r[0], r[1] + d, r[0] + w, r[3] - d] };
            blend(self.t, q, self.p.ink, 40);
        }
        self.halo(r, radius);
    }

    fn grip_color(&self) -> Rgb {
        if self.theme.dark { mix(self.p.window, self.p.text_dim, m::GRIP_SOFT) } else { m::GRIP }
    }

    /// Two rows of four dots, about 7 by 16, along the longer side.
    fn dots(&mut self, r: Rect) {
        let upright_rows = r[3] - r[1] >= r[2] - r[0];
        let (cx, cy, color) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8, self.grip_color());
        let radius = self.scale.px16(1) + self.scale.px16(1) / 8;
        let old = self.t.clip();
        self.t.set_clip(intersect(old, r));
        for across in [-self.scale.px16(7) / 4, self.scale.px16(7) / 4] {
            for along in [-6i32, -2, 2, 6] {
                let along = self.scale.px16(along.abs()) * along.signum();
                let (x, y) = if upright_rows { (cx + across, cy + along) } else { (cx + along, cy + across) };
                disc16(self.t, x, y, radius, color, self.smooth);
            }
        }
        self.t.set_clip(old);
    }

    /// A line as long as `r` is, along its longer side.
    fn separator(&mut self, r: Rect) {
        self.hairline(r, self.p.line);
    }

    /// The line of a tile under the pointer, one of the accent, and of the chosen one, two.
    fn tile(&mut self, r: Rect) {
        let radius = self.px(m::TOOL_RADIUS);
        self.fill(r, radius, m::PAGE);
        let chosen = self.has(State::CHECKED) || self.has(State::SELECTED);
        if !self.disabled() && (chosen || self.has(State::HOT)) {
            let width = self.line(if chosen { 2 } else { 1 });
            self.stroke(r, radius, width, self.accent);
        }
        self.halo(r, radius);
    }

    /// The side of a dock that is towards the document has a line.
    fn dock(&mut self, r: Rect, side: DockSide) {
        self.t.fill(r, self.p.window);
        let w = self.line(1);
        let q = match side {
            DockSide::Top => [r[0], r[3] - w, r[2], r[3]],
            DockSide::Bottom => [r[0], r[1], r[2], r[1] + w],
            DockSide::Start => [r[2] - w, r[1], r[2], r[3]],
            DockSide::End => [r[0], r[1], r[0] + w, r[3]],
        };
        self.t.fill(q, self.p.line);
    }

    /// Paints a part of a ribbon or of a toolbar; false when it is not one.
    pub(super) fn tool_part(&mut self, r: Rect, common: Common) -> bool {
        let p = self.p;
        match common {
            // the colour of the window, as the tabs stand on it, and a line below
            Common::Ribbon { over } => {
                if over {
                    let (blur, dy, alpha) = m::MENU_SHADOW;
                    if self.shadows {
                        let (blur, dy) = (self.px(blur), self.px(dy));
                        soft_shadow(self.t, r, 0, blur, dy, alpha);
                    }
                }
                self.t.fill(r, p.window);
                let w = self.line(1);
                self.t.fill([r[0], r[3] - w, r[2], r[3]], p.line);
            }
            Common::Tool { place, column } => self.tool(r, place, column),
            Common::ToolBox => {
                let radius = self.px(m::TOOL_RADIUS);
                let alpha = if self.disabled() { m::BOX_FILL } else if self.has(State::HOT) || self.has(State::OPEN) { m::BOX_HOT } else { m::BOX_FILL };
                self.layer(r, radius, alpha);
                let room = [(r[2] - self.px(m::BOX_ARROW)).max(r[0]), r[1], r[2] - self.px(2), r[3]];
                let ink = if self.disabled() { p.text_disabled } else if self.theme.dark { p.text_dim } else { m::ARROW };
                let old = self.t.clip();
                self.t.set_clip(intersect(old, r));
                let b = self.mark(room, 9);
                self.polyline(b, &[(19, 34), (50, 66), (81, 34)], 18, ink);
                self.t.set_clip(old);
                self.halo(r, radius);
            }
            Common::ToolSeparator => self.separator(r),
            Common::ToolHandle => self.dots(r),
            Common::ToolDock { side } => self.dock(r, side),
            Common::MovableBar { .. } => {
                let (face, radius) = (self.bar_face(), self.px(m::BAR_RADIUS));
                self.sheet(r, radius, m::BAR_SHADOW, face, mix(face, p.ink, m::BAR_LINE));
            }
            Common::LooseBar { .. } => {
                let face = if self.theme.dark { p.menu } else { p.card };
                let radius = self.corner(Corner::Menu);
                self.sheet(r, radius, m::LOOSE_SHADOW, face, mix(face, p.ink, m::LOOSE_LINE));
            }
            Common::LooseClose => {
                let radius = self.px(2);
                self.feedback(r, radius);
                let ink = if self.disabled() { p.text_disabled } else { p.text_dim };
                let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
                let (half, width) = (self.scale.px16(3), self.scale.px16(5) / 4);
                let old = self.t.clip();
                self.t.set_clip(intersect(old, r));
                for side in [-half, half] {
                    line16(self.t, (cx - half, cy - side), (cx + half, cy + side), width, ink, self.smooth);
                }
                self.t.set_clip(old);
                self.halo(r, radius);
            }
            Common::Gallery { open } => {
                let radius = self.px(m::TOOL_RADIUS);
                if open {
                    self.sheet(r, radius, m::MENU_SHADOW, p.view, p.menu_line);
                } else {
                    self.framed(r, radius, p.view, p.card_line);
                }
            }
            Common::GalleryTile => self.tile(r),
            _ => return false,
        }
        true
    }
}
