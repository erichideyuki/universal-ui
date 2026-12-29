// SPDX-License-Identifier: MPL-2.0

//! The ribbon and the movable toolbars of the 7-like theme (`docs/ribbon.md`, the mockup).

use uui_scene::shape::{Brush, Corners, blend_round, inset};
use uui_theme::{Common, Corner, FieldKind, Rect, Sides, State};

use super::super::{BOX_ARROW, index};
use super::{ARROW, Ctx};
use crate::pixel::{CARD_REACH, Way, around, inner_side, on};

/// The shadow of what floats: its blur, how far down it goes and its opacity.
const SHADOW: (i32, i32, u8) = (CARD_REACH - 3, 3, 68);

/// The page of a tile is light whatever the colours are.
const PAGE: u32 = 0xFF_FFFF;

/// The corner of a toolbar and of a loose one.
const BAR_RADIUS: i32 = 4;

/// Our choice: opacity of the layer behind the cross under the pointer and held.
const CLOSE_LAYER: (u8, u8) = (34, 60);

fn shadow(c: &mut Ctx, r: Rect, radius: i32) {
    if c.lifts_cards() {
        let (blur, down, alpha) = SHADOW;
        let (blur, down) = (c.px(blur), c.px(down));
        around(c.t, r, radius, blur, down, alpha);
    }
}

/// The face of a tool or of a half of one.
fn tool(c: &mut Ctx, r: Rect, corners: Corners) {
    let p = c.p;
    let off = c.has(State::DISABLED);
    let (border, face) = match () {
        () if off && on(c.s) => (p.mist_300, Brush::Solid(p.mist_100)),
        () if off => return,
        () if c.has(State::PUSHED) || c.has(State::OPEN) => (p.sky_400, c.ramp(p.sky_200, p.sky_300)),
        () if on(c.s) => (p.sky_400, c.ramp(p.sky_100, p.sky_200)),
        () if c.has(State::HOT) => (p.sky_400, c.gloss([p.white, p.sky_50, p.sky_100, p.sky_200])),
        () => return,
    };
    c.framed(r, corners, face, border);
}

/// The face of a toolbar.
fn bar_face(c: &Ctx) -> Brush {
    c.gloss([c.p.white, c.p.sky_50, c.p.sky_100, c.p.glass_100])
}

/// Paints a part of a ribbon or of a toolbar; false when it is not one.
pub(super) fn draw(c: &mut Ctx, part: Common, r: Rect) -> bool {
    let p = c.p;
    let radius = c.corner(Corner::IconButton);
    let s = c.s;
    match part {
        Common::Ribbon { over } => {
            if over {
                shadow(c, r, 0);
            }
            // the chosen tab is white, and its line is the first one of the surface
            let face = c.ramp(p.white, p.sky_100);
            c.round(r, Corners::NONE, face);
            c.sides(r, Sides::TOP, p.mist_400);
            c.sides(r, Sides::BOTTOM, p.glass_line);
        }
        Common::Tool { place, column } => {
            tool(c, r, place.joined(radius, column));
            c.focus_out(r, radius, s);
        }
        Common::ToolBox => {
            c.field(r, FieldKind::Outlined, s, Some(c.system(index::WINDOW)));
            let room = [(r[2] - c.px(BOX_ARROW - 5)).max(r[0]), r[1], r[2] - c.px(3), r[3]];
            let ink = if c.has(State::DISABLED) { p.grey_text } else { p.mist_700 };
            c.within(r, |c| c.arrow(room, Way::Down, ARROW, None, ink));
        }
        Common::ToolSeparator => c.tool_line(r, p.glass_300),
        Common::ToolHandle => c.grip_dots(r, p.mist_700),
        Common::ToolDock { side } => {
            c.fill(r, p.glass_100);
            c.sides(r, inner_side(side), p.glass_line);
        }
        Common::MovableBar { .. } => {
            let face = bar_face(c);
            c.framed(r, Corners::all(c.px(BAR_RADIUS)), face, p.glass_300);
        }
        Common::LooseBar { title } => {
            let radius = c.px(BAR_RADIUS);
            shadow(c, r, radius);
            let face = bar_face(c);
            c.framed(r, Corners::all(radius), face, p.glass_edge);
            let n = c.one;
            let band = [r[0] + n, r[1] + n, r[2] - n, (r[1] + n + title).min(r[3] - n)];
            let face = c.ramp(p.glass_100, p.glass_300);
            c.round(band, Corners::top(radius - n), face);
        }
        Common::LooseClose => {
            let small = c.px(2);
            if !c.has(State::DISABLED) && (c.has(State::HOT) || c.has(State::PUSHED)) {
                let share = if c.has(State::PUSHED) { CLOSE_LAYER.1 } else { CLOSE_LAYER.0 };
                blend_round(c.t, r, Corners::all(small), 0, share, c.smooth);
            }
            c.small_cross(r, if c.has(State::DISABLED) { p.mist_500 } else { p.mist_900 });
            c.focus_out(r, small, s);
        }
        Common::Gallery { open } => {
            let corner = c.corner(Corner::Field);
            if open {
                shadow(c, r, corner);
            }
            c.framed(r, Corners::all(corner), Brush::Solid(p.white), p.mist_400);
        }
        Common::GalleryTile => {
            c.round(r, Corners::all(radius), Brush::Solid(PAGE));
            tile_line(c, r, radius);
        }
        _ => return false,
    }
    true
}

/// The line of a tile under the pointer, one of the accent, and of the chosen one, two.
fn tile_line(c: &mut Ctx, r: Rect, radius: i32) {
    if c.has(State::DISABLED) {
        return;
    }
    let chosen = on(c.s);
    if chosen || c.has(State::HOT) {
        let corners = Corners::all(radius);
        c.stroke(r, corners, c.one, c.p.sky_600);
        if chosen {
            c.stroke(inset(r, c.one), corners.inner(c.one), c.one, c.p.sky_600);
        }
    }
    let s = c.s;
    c.focus_out(r, radius, s);
}
