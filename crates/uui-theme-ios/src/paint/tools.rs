// SPDX-License-Identifier: MPL-2.0

//! The ribbon and the movable toolbars (`docs/ribbon.md`, the mockup). The library we follow has neither: the drawing is
//! ours, over its colours.

use super::*;

impl Pen<'_> {
    /// A surface with a soft shadow of its own, and a hairline when its colour has one.
    fn sheet(&mut self, r: Rect, radius: i32, shadow: m::Shadow, face: Rgb, line: Argb) {
        self.cast(r, radius, shadow);
        self.fill(r, radius, face);
        if line.alpha() > 0 {
            self.stroke(r, radius, 1, line);
        }
    }

    /// What is behind a tool.
    fn tool_layer(&self) -> Argb {
        let on = self.has(State::CHECKED) || self.has(State::SELECTED);
        let off = self.disabled();
        match () {
            () if off && on => argb(self.p.ink, m::TOOL_HOT),
            () if off => argb(0, 0),
            () if on => argb(self.accent, if self.has(State::PUSHED) || self.has(State::HOT) { m::TOOL_ON_HOT } else { m::TOOL_ON }),
            () if self.has(State::PUSHED) || self.has(State::OPEN) => argb(self.p.ink, m::TOOL_PUSHED),
            () if self.has(State::HOT) => argb(self.p.ink, m::TOOL_HOT),
            () => argb(0, 0),
        }
    }

    fn tool(&mut self, r: Rect, place: Place, column: bool) {
        let radius = self.px(m::TOOL_RADIUS);
        let face = self.tool_layer();
        if face.alpha() > 0 {
            squircle::fill(self.t, r, place.joined(radius, column), Brush::Solid(face.rgb()), face.alpha(), self.smooth);
            // between the halves, where the second has a face
            if place == Place::Last {
                let d = if column { (r[2] - r[0]) / 5 } else { (r[3] - r[1]) / 5 };
                let q = if column { [r[0] + d, r[1], r[2] - d, r[1] + 1] } else { [r[0], r[1] + d, r[0] + 1, r[3] - d] };
                self.hairline(q, argb(self.p.line, 255));
            }
        }
        self.halo(r, radius);
    }

    /// Two rows of four dots, about 7 by 16, along the longer side.
    fn dots(&mut self, r: Rect) {
        let rows = r[3] - r[1] >= r[2] - r[0];
        let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let color = if self.theme.dark { mix(self.p.window, self.p.text_dim, m::GRIP_SOFT) } else { self.p.text_dim };
        let radius = self.scale.px16(1) + self.scale.px16(1) / 8;
        let old = self.t.clip();
        self.t.set_clip(intersect(old, r));
        for across in [-self.scale.px16(7) / 4, self.scale.px16(7) / 4] {
            for along in [-6i32, -2, 2, 6] {
                let along = self.scale.px16(along.abs()) * along.signum();
                let (x, y) = if rows { (cx + across, cy + along) } else { (cx + along, cy + across) };
                disc16(self.t, x, y, radius, color, self.smooth);
            }
        }
        self.t.set_clip(old);
    }

    /// A line as long as `r` is, along its longer side.
    fn separator(&mut self, r: Rect) {
        self.hairline(r, argb(self.p.line, 255));
    }

    /// The line of a tile under the pointer, one of the accent, and of the chosen one, two.
    fn tile(&mut self, r: Rect) {
        let radius = self.px(m::TOOL_RADIUS);
        self.fill(r, radius, m::PAGE);
        let chosen = self.has(State::CHECKED) || self.has(State::SELECTED);
        if !self.disabled() && (chosen || self.has(State::HOT)) {
            let width = self.line(if chosen { 2 } else { 1 });
            self.stroke(r, radius, width, argb(self.accent, 255));
        }
        self.halo(r, radius);
    }

    /// Paints a part of a ribbon or of a toolbar; false when it is not one.
    pub(super) fn tool_part(&mut self, r: Rect, common: Common) -> bool {
        let p = self.p;
        let none = argb(0, 0);
        match common {
            // an inset group, with no line
            Common::Ribbon { over } => {
                let radius = self.px(m::PANEL_RADIUS);
                self.sheet(r, radius, if over { m::MENU_SHADOW } else { (0, 0, 0) }, p.view, none);
            }
            Common::Tool { place, column } => self.tool(r, place, column),
            Common::ToolBox => {
                let radius = self.px(m::TOOL_RADIUS);
                // a fill, to be seen on a bar of either scheme
                self.tint(r, radius, p.fills[2]);
                let room = [(r[2] - self.px(m::BOX_ARROW)).max(r[0]), r[1], r[2] - self.px(2), r[3]];
                let ink = if self.disabled() { p.text_disabled } else { p.text_dim };
                let old = self.t.clip();
                self.t.set_clip(intersect(old, r));
                let b = self.mark(room, 9);
                self.polyline(b, &[(19, 34), (50, 66), (81, 34)], 20, ink);
                self.t.set_clip(old);
                self.halo(r, radius);
            }
            Common::ToolSeparator => self.separator(r),
            Common::ToolHandle => self.dots(r),
            Common::ToolDock { .. } => self.t.fill(r, p.window),
            // a capsule
            Common::MovableBar { .. } => {
                let radius = self.px(m::BAR_RADIUS);
                self.sheet(r, radius, m::BAR_SHADOW, p.view, if self.theme.dark { p.menu_line } else { none });
            }
            Common::LooseBar { .. } => {
                let radius = self.px(m::LOOSE_RADIUS);
                self.sheet(r, radius, m::MENU_SHADOW, p.menu, p.menu_line);
            }
            Common::LooseClose => {
                let radius = self.px(m::TOOL_RADIUS);
                let layer = self.tool_layer();
                self.tint(r, radius, layer);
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
                    self.fill(r, radius, p.view);
                    self.stroke(r, radius, 1, argb(p.line, 255));
                }
            }
            Common::GalleryTile => self.tile(r),
            _ => return false,
        }
        true
    }
}
