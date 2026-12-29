// SPDX-License-Identifier: MPL-2.0

//! The ribbon and the movable toolbars (`docs/ribbon.md`, the mockup). Material publishes a toolbar and no ribbon: the
//! arrangement is ours, over its colour roles, its corners, its levels and its state layers.

use uui_scene::shape::{Corners, blend, disc16, inset, intersect, line16, mix};
use uui_scene::mid;
use uui_theme::{ColorRef, Common, Moving, Part, Place, Rect, State, Style, Target};

use crate::Material;
use crate::common::{chosen, there};
use crate::draw::Glyph;
use crate::ripple::Layer;
use crate::tokens::T;

/// The corner of a tool, of a box and of the frame of a gallery: the square shape, not the round one (Eric, 2026-12-29). The
/// square buttons have 12 at 32 and at 40; a tool has 30, where 12 is almost round, so it takes the step before. `[ours]`
const TOOL_CORNER: T = T::CornerSmall;
/// The corner of a docked bar, around that of its tools. `[ours]`
const BAR_CORNER: T = T::CornerMedium;
/// The corner of a tile.
const TILE_RADIUS: i32 = 6;
/// The room of the arrow of a box, from its end, and the side of the arrow.
pub(crate) const BOX_ARROW: i32 = 18;
const ARROW: i32 = 16;
/// The dots of a handle of the dark scheme: this much of their colour over the surface.
const GRIP_SOFT: u8 = 160;
/// Opacity of the line between the halves of a split tool.
const SPLIT: u8 = 90;
/// The page of a tile is light in every scheme.
const PAGE: u32 = 0xFF_FFFF;

impl Material {
    /// The corner of a tool, at most half of its shorter side.
    fn tool_radius(&self, r: Rect) -> i32 {
        self.px(TOOL_CORNER).min((r[2] - r[0]).min(r[3] - r[1]) / 2)
    }

    fn tool(&self, t: &mut dyn Target, r: Rect, place: Place, column: bool, ink: u32, m: &Moving<'_>) {
        let s = m.state();
        let shape = place.joined(self.tool_radius(r), column);
        if s.has(State::DISABLED) {
            if chosen(s) {
                self.veil(t, r, shape, T::FilledOff);
            }
        } else {
            let face = self.cover(&m.fade, |s| chosen(s).then_some(T::SysSecondaryContainer));
            self.layer(t, Layer { r, shape, face, ink, sees: |s| s.when(s.has(State::OPEN), State::HOT) }, m);
            // between the halves, where the second has a face
            let faced = there(&m.fade, |s| chosen(s) || s.has(State::HOT) || s.has(State::PUSHED) || s.has(State::OPEN));
            if place == Place::Last && faced > 0 {
                let w = self.px(T::DividerLine);
                let d = if column { (r[2] - r[0]) / 5 } else { (r[3] - r[1]) / 5 };
                let q = if column { [r[0] + d, r[1], r[2] - d, r[1] + w] } else { [r[0], r[1] + d, r[0] + w, r[3] - d] };
                blend(t, q, ink, (u32::from(SPLIT) * u32::from(faced) / 255) as u8);
            }
        }
        self.focus(t, r, shape, m, false);
    }

    /// Two rows of four dots, about 7 by 16, along the longer side.
    fn tool_dots(&self, t: &mut dyn Target, r: Rect) {
        let upright = r[3] - r[1] >= r[2] - r[0];
        let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        let ink = self.rgb(T::SysOnSurfaceVariant);
        let color = if self.dark { mix(self.rgb(T::SysSurface), ink, GRIP_SOFT) } else { ink };
        let scale = self.tuning().scale;
        let radius = scale.px16(1) + scale.px16(1) / 8;
        let old = t.clip();
        t.set_clip(intersect(old, r));
        for across in [-scale.px16(7) / 4, scale.px16(7) / 4] {
            for along in [-6i32, -2, 2, 6] {
                let along = scale.px16(along.abs()) * along.signum();
                let (x, y) = if upright { (cx + across, cy + along) } else { (cx + along, cy + across) };
                disc16(t, x, y, radius, color, self.smoothing());
            }
        }
        t.set_clip(old);
    }

    /// A line as long as `r` is, along its longer side.
    fn tool_separator(&self, t: &mut dyn Target, r: Rect) {
        let n = self.px(T::DividerLine);
        let q = if r[3] - r[1] >= r[2] - r[0] {
            let x = mid(r[0], r[2], n);
            [x, r[1], x + n, r[3]]
        } else {
            let y = mid(r[1], r[3], n);
            [r[0], y, r[2], y + n]
        };
        t.fill(q, self.rgb(T::DividerColor));
    }

    /// Paints a part of a ribbon or of a toolbar; false when it is not one.
    pub(crate) fn tool_part(&self, t: &mut dyn Target, common: Common, r: Rect, m: &Moving<'_>, colors: &[ColorRef]) -> bool {
        let s = m.state();
        let ink = || self.ink_of(Part::Common(common), &m.fade, colors);
        match common {
            // the surface the chosen tab stands on
            Common::Ribbon { over } => {
                let (radius, face) = (self.px(T::MenusShape), self.rgb(T::SysSurfaceContainer));
                if over {
                    self.surface(t, r, radius, face, T::MenuLevel);
                } else {
                    self.fill(t, r, Corners::all(radius), face);
                }
            }
            Common::Tool { place, column } => self.tool(t, r, place, column, ink(), m),
            Common::ToolBox => {
                let shape = Corners::all(self.px(TOOL_CORNER));
                let off = s.has(State::DISABLED);
                let line = |s: State| match () {
                    () if s.has(State::DISABLED) => T::DividerColor,
                    () if s.has(State::OPEN) => T::SysPrimary,
                    () if s.has(State::HOT) => T::SysOnSurface,
                    () => T::SysOutline,
                };
                self.stroke(t, r, shape, self.px(T::DividerLine), m.fade.mix(|s| self.rgb(line(s))));
                let room = [(r[2] - self.dp(BOX_ARROW)).max(r[0]), r[1], r[2] - self.dp(2), r[3]];
                let color = if off { self.rgb(T::UTextDisabled) } else { self.rgb(T::SysOnSurfaceVariant) };
                let old = t.clip();
                t.set_clip(intersect(old, r));
                self.arrow(t, Glyph::Down, room, self.dp(ARROW), color, 0);
                t.set_clip(old);
                self.focus(t, r, shape, m, false);
            }
            Common::ToolSeparator => self.tool_separator(t, r),
            Common::ToolHandle => self.tool_dots(t, r),
            Common::ToolDock { .. } => t.fill(r, self.rgb(T::SysSurface)),
            Common::MovableBar { .. } => {
                let radius = self.px(BAR_CORNER).min((r[2] - r[0]).min(r[3] - r[1]) / 2);
                self.fill(t, r, Corners::all(radius), self.rgb(T::SysSurfaceContainer));
            }
            // as a menu
            Common::LooseBar { .. } => self.surface(t, r, self.px(T::MenusShape), self.rgb(T::SysSurfaceContainer), T::MenuLevel),
            Common::LooseClose => {
                let shape = Corners::all(self.tool_radius(r));
                let ink = ink();
                if !s.has(State::DISABLED) {
                    self.layer(t, Layer { r, shape, face: None, ink, sees: Layer::ALL }, m);
                }
                let scale = self.tuning().scale;
                let (cx, cy) = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
                let (half, width) = (scale.px16(3), scale.px16(5) / 4);
                let old = t.clip();
                t.set_clip(intersect(old, r));
                for side in [-half, half] {
                    line16(t, (cx - half, cy - side), (cx + half, cy + side), width, ink, self.smoothing());
                }
                t.set_clip(old);
                self.focus(t, r, shape, m, false);
            }
            Common::Gallery { open } => {
                let radius = self.px(TOOL_CORNER);
                if open {
                    self.surface(t, r, radius, self.rgb(T::UView), T::MenuLevel);
                } else {
                    self.fill(t, r, Corners::all(radius), self.rgb(T::UView));
                    self.stroke(t, r, Corners::all(radius), self.px(T::DividerLine), self.rgb(T::DividerColor));
                }
            }
            Common::GalleryTile => {
                let shape = Corners::all(self.dp(TILE_RADIUS));
                self.fill(t, r, shape, PAGE);
                // one line of the accent under the pointer, and a second one inside it for the chosen one
                let line = self.dp(1).max(1);
                let lit = there(&m.fade, |s| !s.has(State::DISABLED) && (chosen(s) || s.has(State::HOT)));
                let second = there(&m.fade, |s| !s.has(State::DISABLED) && chosen(s));
                let color = self.rgb(T::SysPrimary);
                self.fading_line(t, r, shape, line, color, lit);
                self.fading_line(t, inset(r, line), shape.inner(line), line, color, second);
                self.focus(t, r, shape, m, false);
            }
            _ => return false,
        }
        true
    }
}
