// SPDX-License-Identifier: MPL-2.0

//! The ribbon and the movable toolbars of the XP-like theme (`docs/ribbon.md`, the mockup).

use uui_scene::shape::{Brush, Corners, inset, mix};
use uui_theme::{Common, Corner, Rect, Sides, State};

use super::super::BOX_ARROW;
use super::{Ctx, M, field_border};
use crate::pixel::{CARD_REACH, Way, around, inner_side, on};

/// The shadow of what floats: its blur, how far down it goes and its opacity.
const SHADOW: (i32, i32, u8) = (6, CARD_REACH - 6, 68);

/// The page of a tile is light whatever the colours are.
const PAGE: u32 = 0xFF_FFFF;

fn shadow(c: &mut Ctx, r: Rect, radius: i32) {
    if c.lifts_cards() {
        let (blur, down, alpha) = SHADOW;
        let (blur, down) = (c.px(blur), c.px(down));
        around(c.t, r, radius, blur, down, alpha);
    }
}

/// The face of a tool, a half of one or a button of a title.
fn tool(c: &mut Ctx, r: Rect, corners: Corners) {
    let off = c.has(State::DISABLED);
    let held = on(c.s) || c.has(State::PUSHED) || c.has(State::OPEN);
    let (face, border) = match () {
        () if off && on(c.s) => (c.p.cool_50, c.p.cool_300),
        () if off => return,
        () if held => (c.p.blue_200, c.p.blue_400),
        () if c.has(State::HOT) => (c.p.blue_100, c.p.blue_400),
        () => return,
    };
    c.framed(r, corners, Brush::Solid(face), border);
}

/// Paints a part of a ribbon or of a toolbar; false when it is not one.
pub(super) fn draw(c: &mut Ctx, part: Common, r: Rect) -> bool {
    let radius = c.corner(Corner::IconButton);
    match part {
        Common::Ribbon { over } => {
            if over {
                shadow(c, r, 0);
            }
            // the chosen tab is white, and its line is the first one of the surface
            let face = c.grad(c.p.white, c.p.cool_100);
            c.round(r, Corners::NONE, face);
            c.sides(r, Sides(Sides::TOP.0 | Sides::BOTTOM.0), c.p.cool_400);
        }
        Common::Tool { place, column } => {
            let corners = place.joined(radius, column);
            tool(c, r, corners);
            c.focus_out(r, radius);
        }
        Common::ToolBox => {
            let corner = c.corner(Corner::Field);
            let face = if c.has(State::DISABLED) { c.p.cool_50 } else { c.p.white };
            c.framed(r, Corners::all(corner), Brush::Solid(face), field_border(c));
            let room = [(r[2] - c.px(BOX_ARROW - 5)).max(r[0]), r[1], r[2] - c.px(3), r[3]];
            let ink = if c.has(State::DISABLED) { c.p.text_gray } else { c.p.cool_600 };
            c.within(r, |c| c.arrow(room, Way::Down, M.arrow, None, ink));
            c.focus_out(r, corner);
        }
        Common::ToolSeparator => c.tool_line(r, c.p.cool_300),
        Common::ToolHandle => c.grip_dots(r, c.p.cool_600),
        Common::ToolDock { side } => {
            c.fill(r, c.p.cool_100);
            c.sides(r, inner_side(side), c.p.cool_400);
        }
        Common::MovableBar { .. } => {
            let face = c.grad(c.p.white, c.p.cool_200);
            c.framed(r, Corners::all(c.px(M.button_radius)), face, c.p.cool_300);
        }
        Common::LooseBar { title } => {
            let radius = c.px(M.button_radius);
            shadow(c, r, radius);
            let face = c.grad(c.p.white, c.p.cool_200);
            c.framed(r, Corners::all(radius), face, c.p.blue_700);
            let n = c.one;
            let band = [r[0] + n, r[1] + n, r[2] - n, (r[1] + n + title).min(r[3] - n)];
            let face = c.grad(c.p.blue_500, c.p.blue_700);
            c.round(band, Corners::top(radius - n), face);
        }
        Common::LooseClose => {
            let corners = Corners::all(c.px(2));
            if !c.has(State::DISABLED) && (c.has(State::HOT) || c.has(State::PUSHED)) {
                let share = if c.has(State::PUSHED) { 60 } else { 34 };
                c.round(r, corners, Brush::Solid(mix(c.p.blue_600, 0, share)));
            }
            c.small_cross(r, if c.has(State::DISABLED) { c.p.blue_300 } else { c.p.white });
            c.focus_out(r, c.px(2));
        }
        Common::Gallery { open } => {
            let corner = c.corner(Corner::Field);
            if open {
                shadow(c, r, corner);
            }
            c.framed(r, Corners::all(corner), Brush::Solid(c.p.white), c.p.cool_500);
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
        c.stroke(r, corners, c.one, c.p.blue_600);
        if chosen {
            c.stroke(inset(r, c.one), corners.inner(c.one), c.one, c.p.blue_600);
        }
    }
    c.focus_out(r, radius);
}
