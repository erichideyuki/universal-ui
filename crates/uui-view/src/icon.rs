// SPDX-License-Identifier: MPL-2.0

//! An icon in the colour of the texts around it.

use uui_controls::{Icon, draw_icon};
use uui_core::shape::{inset, intersect};
use uui_core::{ColorRole, Extent, Measure, Paint, Size, State, Target, Widget, upright};

use crate::len::Len;

/// An icon inside a box. It is only seen: the text beside it, or the name of
/// the box, says what it is.
#[derive(Clone, Copy, Debug)]
pub struct Glyph {
    icon: Icon,
    side: Len,
    filled: bool,
    upright: bool,
}

/// An icon of the size the theme gives them. An [`Icon`] alone is the same.
pub fn icon(icon: Icon) -> Glyph {
    Glyph { icon, side: Size::Icon.into(), filled: false, upright: false }
}

impl Glyph {
    /// Its side: logical pixels or a measure of the theme.
    pub fn side(mut self, side: impl Into<Len>) -> Glyph {
        self.side = side.into();
        self
    }

    /// Its outline is filled (a star that is on).
    pub fn filled(mut self, on: bool) -> Glyph {
        self.filled = on;
        self
    }

    /// It is never turned over: an arrow that means the right side of the screen, and not the end of
    /// the line, which is at the left in a window from right to left.
    pub fn upright(mut self) -> Glyph {
        self.upright = true;
        self
    }

    /// Replaces the drawing.
    pub fn set_icon(&mut self, icon: Icon) {
        self.icon = icon;
    }
}

impl Widget for Glyph {
    fn measure(&self, cx: &mut Measure<'_>, _: Extent) -> Extent {
        let side = self.side.get(cx.env, None).unwrap_or(0);
        (side, side)
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let side = self.side.get(cx.env, None).unwrap_or(0);
        let color = cx.inherited.text.unwrap_or_else(|| cx.color(if cx.state.has(State::DISABLED) { ColorRole::TextDisabled } else { ColorRole::Text }));
        // at the start, as a text is, of a place wider than it
        let r = [cx.rect[0], cx.rect[1], cx.rect[0] + side, cx.rect[3]];
        // squeezed, it does not go farther than the engine paints again; the
        // curves of an icon leave its square by a pixel
        let clip = cx.target.clip();
        cx.target.set_clip(intersect(clip, inset(cx.rect, -1)));
        let draw = |t: &mut dyn Target| draw_icon(t, self.icon, r, side, color, self.filled);
        if self.upright { upright(cx.target, r, draw) } else { draw(cx.target) }
        cx.target.set_clip(clip);
    }

    fn passes_cursor(&self) -> bool {
        true
    }
}
