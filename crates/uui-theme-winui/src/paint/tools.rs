// SPDX-License-Identifier: MPL-2.0

//! The ribbon and the movable toolbars (`docs/ribbon.md`, the mockup). WinUI 3 has a command bar and no ribbon of this shape:
//! the arrangement is ours, over the colours and the layers of its resources.

use super::*;

/// The opacity of the accent behind a tool that is on, and under the pointer. `[ours]`
const ON: [u8; 2] = [48, 66];
/// The shadow under the surface of a ribbon and under a docked bar: blur, how far down and opacity. `[ours]` (mockup)
pub(crate) const PANEL_SHADOW: m::Shadow = (3, 1, [20, 40]);
pub(crate) const BAR_SHADOW: m::Shadow = (2, 1, [16, 32]);
/// The corner of a docked bar. `[ours]` (mockup)
const BAR_RADIUS: i32 = 6;
/// Dots of the handle of the dark scheme: this much of the dim text over the window. `[ours]`
const SOFT: u8 = 150;
/// The room of the arrow of a box, from its end, and the side of its mark. `[ours]`
pub(crate) const BOX_ARROW: i32 = 18;
const BOX_MARK: i32 = 8;
/// The page of a tile is light in every scheme.
const PAGE: Argb = 0xFFFF_FFFF;

impl Pen<'_> {
    /// A surface with a line and its own soft shadow.
    fn sheet(&mut self, r: Rect, radius: i32, (blur, dy, alpha): m::Shadow, face: Argb, line: Argb) {
        if self.shadows && blur > 0 {
            let (blur, dy) = (self.px(blur), self.px(dy));
            soft_shadow(self.t, r, radius.min((r[3] - r[1]) / 2).min((r[2] - r[0]) / 2), blur, dy, alpha[usize::from(self.theme.dark)]);
        }
        self.fill(r, radius, face);
        let width = self.line(1);
        self.stroke(r, radius, width, line);
    }

    /// The layer behind a tool: that of the pointer and of a press, and the accent softened when it is on.
    fn tool_face(&self) -> Argb {
        let on = self.has(State::CHECKED) || self.has(State::SELECTED);
        let accent = self.theme.marks.fill[0] & 0xFF_FFFF;
        match () {
            () if self.disabled() => if on { self.c.subtle_hot } else { 0 },
            () if on => at(accent, ON[usize::from(self.has(State::HOT) || self.has(State::PUSHED))]),
            () if self.has(State::PUSHED) => self.c.subtle_pushed,
            () if self.has(State::HOT) || self.has(State::OPEN) => self.c.subtle_hot,
            () => 0,
        }
    }

    fn tool(&mut self, r: Rect, place: Place, column: bool) {
        let radius = self.corner(Corner::IconButton);
        let face = self.tool_face();
        self.fill_corners(r, place.joined(radius, column), face);
        // between the halves, where the second has a face
        if place == Place::Last
            && face >> 24 != 0
            && let Some(line) = self.theme.split_line(ButtonKind::Standard, self.state)
        {
            let w = self.line(1);
            let q = if column { [r[0], r[1], r[2], r[1] + w] } else { [r[0], r[1], r[0] + w, r[3]] };
            self.t.veil(q, line.color, line.alpha);
        }
        self.halo(r, radius);
    }

    /// The colour of the dim text, softened in the dark scheme.
    fn grip(&self) -> Rgb {
        let dim = self.theme.color(ColorRole::TextDim);
        if self.theme.dark { mix(self.theme.color(ColorRole::Window), dim, SOFT) } else { dim }
    }

    /// Two rows of four dots, about 7 by 16, along the longer side.
    fn dots(&mut self, r: Rect) {
        let upright = r[3] - r[1] >= r[2] - r[0];
        let (cx, cy, color) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8, self.grip());
        let radius = self.scale.px16(1) + self.scale.px16(1) / 8;
        for across in [-self.scale.px16(7) / 4, self.scale.px16(7) / 4] {
            for along in [-6i32, -2, 2, 6] {
                let along = self.scale.px16(along.abs()) * along.signum();
                let (x, y) = if upright { (cx + across, cy + along) } else { (cx + along, cy + across) };
                self.within(r, |p| disc16(p.t, x, y, radius, color, p.smooth));
            }
        }
    }

    /// A line as long as `r` is, along its longer side.
    fn separator(&mut self, r: Rect) {
        let color = self.role(ColorRole::Line);
        self.hairline(r, color);
    }

    /// The line of a tile under the pointer, one of the accent, and of the chosen one, two.
    fn tile(&mut self, r: Rect) {
        let radius = self.corner(Corner::IconButton);
        self.fill(r, radius, PAGE);
        let chosen = self.has(State::CHECKED) || self.has(State::SELECTED);
        if !self.disabled() && (chosen || self.has(State::HOT)) {
            let width = self.line(if chosen { 2 } else { 1 });
            let color = solid(self.theme.color(ColorRole::Accent));
            self.stroke(r, radius, width, color);
        }
        self.halo(r, radius);
    }

    /// Paints a part of a ribbon or of a toolbar; false when it is not one.
    pub(super) fn tool_part(&mut self, r: Rect, part: Common) -> bool {
        let c = self.c;
        let dim = self.theme.color(ColorRole::TextDim);
        match part {
            // the colour of the chosen tab
            Common::Ribbon { over } => {
                let radius = self.corner(Corner::Card);
                let line = self.card_line(c.tertiary);
                let shadow = if over { m::MENU_SHADOW } else { PANEL_SHADOW };
                self.sheet(r, radius, shadow, solid(c.tertiary & 0xFF_FFFF), solid(line));
            }
            Common::Tool { place, column } => self.tool(r, place, column),
            Common::ToolBox => {
                let radius = self.corner(Corner::Field);
                self.control_face(r, radius);
                let room = [(r[2] - self.px(BOX_ARROW)).max(r[0]), r[1], r[2] - self.px(2), r[3]];
                let ink = if self.disabled() { self.color(17) } else { dim };
                self.within(r, |p| {
                    let b = p.mark(room, BOX_MARK);
                    p.chevron_at(b, ONE, ink);
                });
                self.halo(r, radius);
            }
            Common::ToolSeparator => self.separator(r),
            Common::ToolHandle => self.dots(r),
            Common::ToolDock { .. } => self.fill(r, 0, self.role(ColorRole::Window)),
            // the group of buttons: the face of a card
            Common::MovableBar { .. } => {
                let radius = self.px(BAR_RADIUS);
                let under = self.theme.color(ColorRole::Window);
                let face = solid(over(under, c.card));
                let line = solid(self.card_line(face));
                self.sheet(r, radius, BAR_SHADOW, face, line);
            }
            // a flyout, its title bare
            Common::LooseBar { .. } => {
                let radius = self.corner(Corner::Menu);
                let face = solid(self.theme.flyout() & 0xFF_FFFF);
                self.sheet(r, radius, m::MENU_SHADOW, face, c.flyout_stroke);
            }
            Common::LooseClose => {
                let radius = self.corner(Corner::IconButton);
                self.subtle(r, radius);
                let ink = if self.disabled() { self.color(17) } else { dim };
                let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
                let (half, width, smooth) = (self.scale.px16(3), self.scale.px16(5) / 4, self.smooth);
                for side in [-half, half] {
                    self.within(r, |p| line16(p.t, (cx - half, cy - side), (cx + half, cy + side), width, ink, smooth));
                }
                self.halo(r, radius);
            }
            Common::Gallery { open } => {
                let radius = self.corner(Corner::Field);
                let view = solid(self.theme.color(ColorRole::View));
                if open {
                    self.sheet(r, radius, m::MENU_SHADOW, view, c.flyout_stroke);
                } else {
                    self.framed(r, radius, view, c.card_stroke);
                }
            }
            Common::GalleryTile => self.tile(r),
            _ => return false,
        }
        true
    }
}
