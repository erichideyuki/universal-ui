// SPDX-License-Identifier: MPL-2.0

//! Pixels of the XP-like theme. Each painter stays inside the rectangle it
//! receives and takes its colours from the palette or, for the system ones,
//! from the consumer's table.

use uui_scene::shape::{Brush, Corners, arc16, inset, intersect, is_empty, mix, ring16, square};
use uui_scene::{fit, mid};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, ColorRef, ColorRole, Common, Corner, Drawn, Edge, Part, Place, Rect, Rgb, ScrollPart, Sides, Size, State, Target, along, turn,
};

use super::{XP_MEASURES, XpLike, XpMode, XpPalette, index};
use crate::pixel::{Pen, Way, switch_block, way};

const M: super::XpMeasures = XP_MEASURES;

/// Left, right and bottom: the box under a header.
const BODY: Sides = Sides(Sides::LEFT.0 | Sides::RIGHT.0 | Sides::BOTTOM.0);

/// What every painter needs.
type Ctx<'a> = Pen<'a, XpLike, XpPalette>;

mod tools;

impl Ctx<'_> {
    /// Vertical gradient, in bands of 4 pixels in the era mode.
    fn grad(&self, from: Rgb, to: Rgb) -> Brush {
        match self.theme.mode {
            _ if from == to => Brush::Solid(from),
            XpMode::Modern => Brush::Vertical(from, to),
            XpMode::Era => Brush::Banded(from, to, self.px(4)),
        }
    }

    /// The colour of a line between contents.
    fn line(&self) -> Rgb {
        self.role(ColorRole::Line, self.p.cool_200)
    }

    fn error(&self) -> Rgb {
        self.role(ColorRole::Error, self.p.red_bottom)
    }

    /// The orange outline, 1 pixel inside the border of a control whose
    /// corners have the given radius.
    fn focus(&mut self, r: Rect, radius: i32) {
        if self.has(State::FOCUSED) && !self.has(State::DISABLED) {
            self.focus_ring(inset(r, self.one), Corners::all(radius).inner(self.one));
        }
    }

    /// The same around a button, clear of it by 1 pixel: from XP on it is outside (Eric, 2026-12-28).
    fn focus_out(&mut self, r: Rect, radius: i32) {
        if self.has(State::FOCUSED) && !self.has(State::DISABLED) {
            let d = self.one + self.scale.stroke(M.focus_width);
            self.focus_ring(inset(r, -d), Corners::all(radius.saturating_add(d)));
        }
    }

    fn focus_ring(&mut self, r: Rect, corners: Corners) {
        self.stroke(r, corners, self.scale.stroke(M.focus_width), self.p.focus_orange);
    }
}

/// Glyph colour of a caption button (`tema-xp-like.md` §5.1).
pub(super) fn caption_glyph_color(p: &XpPalette, button: CaptionButton, s: State) -> Rgb {
    let active = s.has(State::ACTIVE);
    if s.has(State::DISABLED) {
        p.text_gray
    } else if button == CaptionButton::Close {
        if active { p.white } else { p.faint }
    } else if active {
        p.heading
    } else {
        p.link
    }
}

/// Paints a part. But for the shadow, nothing leaves the rectangle: clipping to
/// it guarantees that for any size.
pub(super) fn draw(theme: &XpLike, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
    let p = theme.palette();
    let tinted;
    let colors = if theme.tinted() {
        tinted = super::table(&p);
        &tinted
    } else {
        colors
    };
    let mut c = Ctx::new(t, theme, p, s, colors);
    // those of the ribbon have what is around them of their own
    if let Part::Common(common) = part && tools::draw(&mut c, common, r) {
        return Drawn::Done;
    }
    c.float_shadow(part, r);
    let clip = c.t.clip();
    c.t.set_clip(intersect(clip, r));
    let drawn = draw_part(&mut c, part, r);
    c.t.set_clip(clip);
    // the outline of a button is around it
    match part {
        Part::Common(Common::Button(_)) => c.focus_out(r, c.corner(Corner::Button)),
        Part::Common(Common::IconButton(_)) => c.focus_out(r, c.corner(Corner::IconButton)),
        Part::Common(Common::Fab) => c.focus_out(r, c.corner(Corner::Fab)),
        Part::Common(Common::Chip) => c.focus_out(r, c.corner(Corner::Chip)),
        Part::Common(Common::Segment(_)) => c.focus_out(r, c.corner(Corner::Segment)),
        Part::Common(Common::NavButton) => c.focus_out(square(r, i32::MAX), i32::MAX),
        _ => {}
    }
    drawn
}

fn draw_part(c: &mut Ctx, part: Part, r: Rect) -> Drawn {
    match part {
        Part::DialogFace | Part::MenuBar => {
            let face = c.system(index::BTN_FACE);
            c.fill(r, face);
        }
        // the button of a program, whose window ends where it does: the outline is inside
        Part::PushButton => {
            let radius = c.corner(Corner::Button);
            button(c, r, c.has(State::DEFAULT), radius);
            c.focus(r, radius);
        }
        Part::CheckBox => check_box(c, r),
        Part::RadioButton => radio(c, r),
        Part::GroupBox => c.stroke(r, Corners::all(c.px(M.group_radius)), c.one, c.p.cool_300),
        Part::FieldFrame => c.stroke(r, Corners::all(c.corner(Corner::Field)), c.one, field_border(c)),
        Part::DropButton => drop_button(c, r),
        Part::Scroll { part, vertical } => scroll(c, r, part, vertical),
        Part::SizeGrip => c.size_grip(r, c.p.cool_500),
        Part::FocusRect => c.focus_ring(r, Corners::all(c.px(M.button_radius - 1))),
        Part::Edge(e) => edge(c, r, e),
        Part::WindowBorder { kind, width } => window_border(c, r, kind, width),
        Part::Caption => caption_band(c, r),
        Part::CaptionButton(b) => caption_button(c, r, b),
        // an option of a drop-down list is a row of a list
        Part::MenuItem if c.has(State::EMPHASIZED) => {
            let face = c.system(index::HIGHLIGHT);
            c.round(r, Corners::all(c.corner(Corner::Row)), Brush::Solid(face));
        }
        Part::MenuItem => {
            if c.has(State::SELECTED) || c.has(State::HOT) || c.has(State::PUSHED) || c.has(State::OPEN) {
                marked(c, r, c.corner(Corner::MenuItem));
            }
        }
        Part::MenuPopup => {
            let face = c.system(index::MENU);
            c.framed(r, Corners::all(c.corner(Corner::Menu)), Brush::Solid(face), c.p.cool_400);
        }
        Part::MenuSeparator => {
            let (y, margin) = (mid(r[1], r[3], c.one), c.px(M.separator_margin));
            c.fill([r[0] + margin, y, r[2] - margin, y + c.one], c.line());
        }
        Part::MenuCheck => c.tick(r, M.tick, menu_ink(c)),
        Part::MenuArrow => c.arrow(r, Way::Right, M.arrow, None, menu_ink(c)),
        Part::Common(common) => return draw_common(c, common, r),
        // a part added to the contract later is the consumer's to fall back
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}

fn menu_ink(c: &Ctx) -> Rgb {
    c.system(if c.has(State::DISABLED) { index::GRAY_TEXT } else { index::MENU_TEXT })
}

/// The selected menu item: pale blue with a border. Also the hover of the
/// flat (tool bar) buttons.
fn marked(c: &mut Ctx, r: Rect, radius: i32) {
    let (face, border) = if c.has(State::DISABLED) { (c.p.cool_50, c.p.cool_300) } else { (c.p.blue_100, c.p.blue_400) };
    c.framed(r, Corners::all(radius), Brush::Solid(face), border);
}

/// Face and border of the push button in its state, without the extras.
fn button_body(c: &mut Ctx, r: Rect, corners: Corners) {
    let (face, border) = if c.has(State::DISABLED) {
        (Brush::Solid(c.p.cool_50), c.p.cool_300)
    } else {
        let face = if c.has(State::PUSHED) { c.grad(c.p.cool_200, c.p.cool_50) } else { c.grad(c.p.raise, c.p.cool_100) };
        (face, if c.has(State::HOT) { c.p.blue_400 } else { c.p.cool_500 })
    };
    c.framed(r, corners, face, border);
}

fn button(c: &mut Ctx, r: Rect, default: bool, radius: i32) {
    let corners = Corners::all(radius);
    button_body(c, r, corners);
    if default && !c.has(State::DISABLED) {
        c.stroke(inset(r, c.one), corners.inner(c.one), c.one, c.p.blue_500);
    }
}

/// A button with no container at rest (tool bar, text button).
fn flat(c: &mut Ctx, r: Rect, radius: i32) {
    let on = c.has(State::SELECTED) || c.has(State::CHECKED) || c.has(State::OPEN);
    if !c.has(State::DISABLED) && c.has(State::PUSHED) {
        c.round(r, Corners::all(radius), Brush::Solid(c.p.blue_200));
    } else if on {
        marked(c, r, radius);
    } else if !c.has(State::DISABLED) && c.has(State::HOT) {
        c.round(r, Corners::all(radius), Brush::Solid(c.p.blue_100));
    }
}

/// The buttons of the common components. Only the standard one is the button of
/// the theme; the elevated one has its face and a shadow, and the others are flat.
fn kind_button(c: &mut Ctx, r: Rect, kind: ButtonKind, radius: i32) {
    let on = c.has(State::SELECTED) || c.has(State::CHECKED);
    let (off, pushed, hot) = (c.has(State::DISABLED), c.has(State::PUSHED), c.has(State::HOT));
    let corners = Corners::all(radius);
    let solid = |c: &mut Ctx, face| c.round(r, corners, Brush::Solid(face));
    match kind {
        ButtonKind::Text => flat(c, r, radius),
        ButtonKind::Standard if !on => button(c, r, c.has(State::DEFAULT), radius),
        ButtonKind::Standard | ButtonKind::Outlined | ButtonKind::Elevated if on => marked(c, r, radius),
        ButtonKind::Elevated => {
            let foot = c.one;
            if !off && !pushed {
                let ground = c.system(index::BTN_FACE);
                c.round([r[0], r[1] + foot, r[2], r[3]], corners, Brush::Solid(mix(ground, 0, 48)));
            }
            button_body(c, [r[0], r[1], r[2], r[3] - foot], corners);
        }
        _ if off => c.framed(r, corners, Brush::Solid(c.p.cool_50), c.p.cool_300),
        ButtonKind::Filled => solid(c, if pushed { c.p.blue_700 } else if hot { c.p.blue_500 } else { c.p.blue_600 }),
        ButtonKind::Tonal => solid(c, if pushed || on { c.p.blue_300 } else if hot { c.p.blue_100 } else { c.p.blue_200 }),
        ButtonKind::Outlined | ButtonKind::Standard => {
            let face = if pushed { c.p.blue_200 } else if hot { c.p.cool_50 } else { c.system(index::WINDOW) };
            c.framed(r, corners, Brush::Solid(face), if hot && !pushed { c.p.blue_400 } else { c.p.cool_500 });
        }
    }
}

/// Our switch: a box with a block that slides in it.
fn switch(c: &mut Ctx, r: Rect, position: u16) {
    let on = position >= 500;
    let (face, edge, block) = match (c.has(State::DISABLED), on) {
        (true, true) => (Brush::Solid(c.p.cool_300), c.p.cool_300, c.p.white),
        (true, false) => (Brush::Solid(c.p.cool_50), c.p.cool_300, c.p.cool_300),
        (false, true) => (c.grad(c.p.blue_500, c.p.blue_700), c.p.blue_900, c.p.white),
        (false, false) => (Brush::Solid(c.system(index::WINDOW)), if c.has(State::HOT) { c.p.blue_400 } else { c.p.cool_500 }, c.p.cool_600),
    };
    c.framed(r, Corners::all(c.px(M.button_radius)), face, edge);
    let block_at = switch_block(r, 3 * c.one, position);
    c.round(block_at, Corners::all(c.px(2)), Brush::Solid(block));
    c.focus(r, c.px(M.button_radius));
}

/// Face of a check box or radio button and the colour of its border and mark.
fn mark_colors(c: &Ctx) -> (Brush, Rgb, Rgb) {
    if c.has(State::DISABLED) {
        return (Brush::Solid(c.p.cool_50), c.p.cool_300, c.p.text_gray);
    }
    let face = if c.has(State::PUSHED) { c.grad(c.p.cool_100, c.p.raise) } else { c.grad(c.p.raise, c.p.cool_100) };
    // the outline of the focus goes around the label (FocusRect); the border
    // of the box also turns orange so that a consumer without it shows focus
    let border = if c.has(State::FOCUSED) {
        c.p.focus_orange
    } else if c.has(State::ERROR) {
        c.error()
    } else if c.has(State::HOT) {
        c.p.blue_400
    } else {
        c.p.cool_600
    };
    (face, border, if c.theme.dark { c.p.link } else { c.p.blue_600 })
}

fn check_box(c: &mut Ctx, r: Rect) {
    let b = square(r, c.size(Size::Check));
    let (face, border, mark) = mark_colors(c);
    c.framed(b, Corners::all(c.corner(Corner::Check)), face, border);
    if c.has(State::MIXED) {
        c.bar(b, M.mixed_square, M.mixed_square, mark);
    } else if c.has(State::CHECKED) {
        c.tick(b, M.tick, mark);
    }
}

fn radio(c: &mut Ctx, r: Rect) {
    let b = square(r, c.size(Size::Radio));
    let (face, border, mark) = mark_colors(c);
    c.framed(b, Corners::FULL, face, border);
    if c.has(State::CHECKED) {
        c.dot(b, M.radio_dot, mark);
    }
}

fn field_border(c: &Ctx) -> Rgb {
    if c.has(State::DISABLED) {
        c.p.cool_300
    } else if c.has(State::ERROR) {
        c.error()
    } else if c.has(State::FOCUSED) || c.has(State::OPEN) {
        c.p.blue_500
    } else if c.has(State::HOT) {
        c.p.blue_400
    } else {
        c.p.cool_500
    }
}

/// The face of a button inside a field, of a list or of a number: no border of
/// its own but a line on its left. The answer is what is beside the line, where
/// the arrow has its middle.
fn field_button(c: &mut Ctx, r: Rect) -> Rect {
    let face = if c.has(State::DISABLED) {
        Brush::Solid(c.p.cool_50)
    } else if c.has(State::PUSHED) || c.has(State::OPEN) {
        c.grad(c.p.cool_100, c.p.raise)
    } else if c.has(State::HOT) {
        c.grad(c.p.blue_50, c.p.blue_200)
    } else {
        c.grad(c.p.raise, c.p.cool_100)
    };
    c.round(r, Corners::NONE, face);
    c.sides(r, Sides::LEFT, c.line());
    [r[0] + c.one, r[1], r[2], r[3]]
}

fn drop_button(c: &mut Ctx, r: Rect) {
    let room = field_button(c, r);
    let ink = if c.has(State::DISABLED) { c.p.text_gray } else { c.p.cool_600 };
    c.arrow(room, Way::Down, M.arrow, None, ink);
}

/// The blue gradient of the thumb and arrows of the scroll bar.
fn blue_body(c: &mut Ctx, r: Rect) {
    let (face, border) = if c.has(State::DISABLED) {
        (Brush::Solid(c.p.cool_100), c.p.cool_300)
    } else if c.has(State::PUSHED) {
        (c.grad(c.p.blue_300, c.p.blue_200), c.p.blue_400)
    } else if c.has(State::HOT) {
        (c.grad(c.p.blue_100, c.p.blue_200), c.p.blue_400)
    } else {
        (c.grad(c.p.blue_200, c.p.blue_300), c.p.blue_400)
    };
    c.framed(r, Corners::all(c.corner(Corner::Button)), face, border);
}

fn scroll(c: &mut Ctx, r: Rect, part: ScrollPart, vertical: bool) {
    c.fill(r, c.p.cool_100);
    match part {
        ScrollPart::Track => {
            if c.has(State::PUSHED) {
                c.fill(r, c.p.cool_200);
            }
        }
        ScrollPart::Thumb => {
            if c.has(State::DISABLED) {
                return;
            }
            let n = c.one;
            let body = if vertical { [r[0] + n, r[1], r[2] - n, r[3]] } else { [r[0], r[1] + n, r[2], r[3] - n] };
            blue_body(c, body);
            c.grip(body, vertical, c.p.blue_50);
        }
        ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
            blue_body(c, inset(r, c.one));
            let ink = if c.has(State::DISABLED) { c.p.text_gray } else { c.p.cool_600 };
            let d = if c.has(State::PUSHED) { c.one } else { 0 };
            c.arrow([r[0] + d, r[1] + d, r[2] + d, r[3] + d], way(vertical, part == ScrollPart::ArrowStart), M.arrow, None, ink);
        }
    }
}

/// The colours are the ones measured from `DrawEdge` (`ORIGEM-xp-like.md`).
fn edge(c: &mut Ctx, r: Rect, e: Edge) {
    let (highlight, light) = (c.system(index::BTN_HIGHLIGHT), c.system(index::LIGHT_3D));
    let (shadow, dark) = (c.system(index::BTN_SHADOW), c.system(index::DK_SHADOW_3D));
    let face = c.system(index::BTN_FACE);
    uui_theme::draw_edge(c.t, r, e, [(light, dark), (shadow, highlight)], [(highlight, shadow), (dark, light)], face);
}

/// Dark outline, side colour, title start and light line of the frame.
fn frame_colors(c: &Ctx) -> (Rgb, Rgb, Rgb, Rgb) {
    if c.has(State::ACTIVE) {
        (c.p.blue_700, c.p.blue_600, c.system(index::ACTIVE_CAPTION), c.p.blue_400)
    } else {
        (c.p.inactive_bottom, c.p.inactive_top, c.system(index::INACTIVE_CAPTION), c.p.inactive_top)
    }
}

fn caption_band(c: &mut Ctx, r: Rect) {
    let (from, to) = if c.has(State::ACTIVE) {
        (index::ACTIVE_CAPTION, index::GRADIENT_ACTIVE_CAPTION)
    } else {
        (index::INACTIVE_CAPTION, index::GRADIENT_INACTIVE_CAPTION)
    };
    let brush = c.grad(c.system(from), c.system(to));
    c.round(r, Corners::NONE, brush);
}

/// The top of a window with rounded corners, down to `bottom`, and beside it
/// what is left of the corners in a border thinner than their radius: outline,
/// title colour and the line of light below the outline.
fn window_top(c: &mut Ctx, r: Rect, bottom: i32, border: i32) {
    let (dark, _, start, light) = frame_colors(c);
    let (n, radius) = (c.one, c.px(M.window_radius));
    let corners = Corners::top(radius);
    for piece in [[r[0], r[1], r[2], bottom], [r[0], bottom, r[0] + border, r[1] + radius], [r[2] - border, bottom, r[2], r[1] + radius]] {
        c.within(piece, |c| c.framed(r, corners, Brush::Solid(start), dark));
    }
    // the light follows the curve of the corners
    c.within([r[0], r[1], r[2], r[1] + 2 * n], |c| c.round(inset(r, n), corners.inner(n), Brush::Solid(light)));
}

/// The sides and the bottom of a border, below `top`, and its outline.
fn window_sides(c: &mut Ctx, r: Rect, top: i32, width: i32) {
    let (dark, side, _, _) = frame_colors(c);
    c.fill([r[0], top, r[0] + width, r[3]], side);
    c.fill([r[2] - width, top, r[2], r[3]], side);
    c.fill([r[0] + width, (r[3] - width).max(top), r[2] - width, r[3]], side);
    c.sides([r[0], top.min(r[3]), r[2], r[3]], BODY, dark);
}

/// Everything around the client area (`Common::WindowBack`). Without a border
/// the window is maximized and the corners are square.
fn window_back(c: &mut Ctx, r: Rect, caption: i32, border: i32) {
    let band_top = r[1] + border;
    let band_end = (band_top + caption).min(r[3]);
    if border <= 0 {
        caption_band(c, [r[0], r[1], r[2], band_end]);
        return;
    }
    let n = c.one;
    // the same band a consumer may paint again with `Part::Caption`, here
    // over the whole width inside the outline
    let band = [r[0] + n, band_top.max(r[1] + 2 * n), r[2] - n, band_end];
    caption_band(c, band);
    let dark = frame_colors(c).0;
    c.sides([r[0], r[1] + c.px(M.window_radius), r[2], band_end], Sides(Sides::LEFT.0 | Sides::RIGHT.0), dark);
    window_top(c, r, band[1], border);
    window_sides(c, r, band_end, border);
}

/// The border alone (`Part::WindowBorder`); the inside is not touched.
fn window_border(c: &mut Ctx, r: Rect, kind: BorderKind, width: i32) {
    let width = if kind == BorderKind::Thin { width.min(c.one) } else { width };
    if width <= c.one {
        let dark = frame_colors(c).0;
        c.stroke(r, Corners::NONE, width, dark);
        return;
    }
    window_top(c, r, r[1] + width, width);
    window_sides(c, r, r[1] + width.max(c.px(M.window_radius)), width);
}

fn caption_button(c: &mut Ctx, r: Rect, button: CaptionButton) {
    // the window icon is the consumer's, with no box
    if button == CaptionButton::SystemMenu {
        return;
    }
    let active = c.has(State::ACTIVE);
    let close = button == CaptionButton::Close;
    let (mut top, mut bottom, border) = match (close, active) {
        _ if c.has(State::DISABLED) => (c.p.cool_100, c.p.cool_200, c.p.cool_400),
        (false, _) => (c.p.blue_200, c.p.blue_300, c.p.blue_700),
        (true, true) => (c.p.red_top, c.p.red_bottom, c.p.red_border),
        (true, false) => (c.p.inactive_top, c.p.inactive_bottom, c.p.blue_700),
    };
    if !c.has(State::DISABLED) {
        if c.has(State::PUSHED) {
            (top, bottom) = (bottom, top);
        } else if c.has(State::HOT) {
            // one step lighter: the palette step for the blue, a mix with
            // white for the others
            (top, bottom) = if close { (mix(top, c.p.white, 48), mix(bottom, c.p.white, 48)) } else { (c.p.blue_100, c.p.blue_200) };
        }
    }
    let face = c.grad(top, bottom);
    let radius = c.px(M.caption_button_radius);
    c.framed(r, Corners::all(radius), face, border);
    let size = match button {
        CaptionButton::Maximize => (9, 8),
        CaptionButton::Restore => (9, 9),
        CaptionButton::Help => (6, 9),
        _ => (8, 8),
    };
    c.caption_glyph(button, r, size, caption_glyph_color(&c.p, button, c.s));
    c.focus(r, radius);
}

/// White field with its border; `Common::Field`.
fn field(c: &mut Ctx, r: Rect) {
    let face = if c.has(State::DISABLED) { c.p.cool_50 } else { c.system(index::WINDOW) };
    let border = field_border(c);
    c.framed(r, Corners::all(c.corner(Corner::Field)), Brush::Solid(face), border);
}

/// A groove of the progress bar family: white with a cool border.
fn groove(c: &mut Ctx, r: Rect, radius: i32) {
    c.framed(r, Corners::all(radius), Brush::Solid(c.p.paper), c.p.cool_400);
}

fn progress_fill(c: &mut Ctx, r: Rect) {
    if !is_empty(r) {
        let brush = if c.has(State::DISABLED) { Brush::Solid(c.p.cool_300) } else { c.grad(c.p.green_top, c.p.green_bottom) };
        c.round(r, Corners::all(c.px(M.progress_fill_radius)), brush);
    }
}

fn progress_ring(c: &mut Ctx, r: Rect, from: i32, sweep: i32) {
    let b = square(r, i32::MAX);
    let side = b[2] - b[0];
    let w = (side / 7).max(c.px(2));
    let (x, y) = ((b[0] + b[2]) * 8, (b[1] + b[3]) * 8);
    let radius = (side * 8 - w * 8).max(0);
    ring16(c.t, x, y, radius, w * 16, c.p.cool_200, c.smooth);
    let ink = if c.has(State::DISABLED) { c.p.cool_400 } else { c.p.green_bottom };
    if sweep > 0 {
        arc16(c.t, (x, y), radius, w * 16, from, sweep, ink, c.smooth);
    }
}

/// A row of a list, side bar or calendar: solid selection, pale hover.
fn row(c: &mut Ctx, r: Rect, radius: i32) {
    let corners = Corners::all(radius);
    if c.has(State::SELECTED) {
        let face = if c.has(State::DISABLED) { c.p.cool_200 } else { c.system(index::HIGHLIGHT) };
        c.round(r, corners, Brush::Solid(face));
    } else if !c.has(State::DISABLED) && c.has(State::PUSHED) {
        c.round(r, corners, Brush::Solid(c.p.blue_200));
    } else if !c.has(State::DISABLED) && c.has(State::HOT) {
        c.round(r, corners, Brush::Solid(c.p.blue_100));
    }
    c.focus(r, radius);
}

/// An item of the navigation: the chosen one is a pale blue, with its icon in the
/// full one.
fn side_item(c: &mut Ctx, r: Rect, radius: i32) {
    if !c.has(State::SELECTED) || c.has(State::DISABLED) || c.theme.app_selection() {
        return row(c, r, radius);
    }
    c.round(r, Corners::all(radius), Brush::Solid(c.p.blue_200));
    c.focus(r, radius);
}

/// A band with a line on one of its long sides.
fn band(c: &mut Ctx, r: Rect, line_on_top: bool) {
    let face = c.system(index::BTN_FACE);
    c.fill(r, face);
    c.sides(r, if line_on_top { Sides::TOP } else { Sides::BOTTOM }, c.line());
}

/// The header of a collapsible group, rounded on top, and also below when
/// closed; its corners.
fn group_header(c: &mut Ctx, r: Rect) -> Corners {
    let n = c.px(M.task_header_radius);
    let corners = if c.has(State::OPEN) { Corners::top(n) } else { Corners::all(n) };
    let face = if c.has(State::DISABLED) {
        Brush::Solid(c.p.cool_100)
    } else if c.has(State::PUSHED) {
        c.grad(c.p.blue_100, c.p.raise)
    } else if c.has(State::HOT) {
        c.grad(c.p.blue_50, c.p.blue_200)
    } else {
        c.grad(c.p.raise, c.p.blue_100)
    };
    c.round(r, corners, face);
    c.focus(r, n);
    corners
}

fn draw_common(c: &mut Ctx, common: Common, r: Rect) -> Drawn {
    let button_radius = c.corner(match common {
        Common::Fab => Corner::Fab,
        Common::IconButton(_) => Corner::IconButton,
        _ => Corner::Button,
    });
    let button_corners = Corners::all(button_radius);
    match common {
        Common::Fab => button(c, r, true, button_radius),
        Common::Button(kind) => kind_button(c, r, kind, button_radius),
        Common::IconButton(kind) => kind_button(c, r, kind.button(), button_radius),
        // nothing behind a group of tools, no track behind segments, no band
        // behind the tabs, loose caption buttons, and no dimming (the theme
        // uses no transparency)
        Common::ToolGroup | Common::SegmentTrack | Common::TabStrip | Common::CaptionGroup | Common::Scrim => {}
        Common::Switch { position } => switch(c, r, position),
        Common::SliderTrack { value } => {
            let h = fit(r[3] - r[1], c.scale.px16(M.slider_groove));
            let y = mid(r[1], r[3], h);
            let g = [r[0], y, r[2], y + h];
            groove(c, g, c.px(M.progress_radius));
            let i = inset(g, c.one);
            let filled = (i[2] - i[0]).max(0) * i32::from(value.min(1000)) / 1000;
            let ink = if c.has(State::DISABLED) { c.p.cool_300 } else if c.theme.dark { c.p.link } else { c.p.blue_600 };
            c.round([i[0], i[1], i[0] + filled, i[3]], Corners::all(c.px(M.progress_fill_radius)), Brush::Solid(ink));
        }
        Common::SliderThumb => {
            blue_body(c, r);
            c.focus(r, button_radius);
        }
        Common::Progress { value } => {
            groove(c, r, c.px(M.progress_radius));
            let i = inset(r, 2 * c.one);
            let filled = (i[2] - i[0]) * i32::from(value.min(1000)) / 1000;
            progress_fill(c, [i[0], i[1], i[0] + filled, i[3]]);
        }
        Common::ProgressBusy { clock } => {
            groove(c, r, c.px(M.progress_radius));
            let i = inset(r, 2 * c.one);
            let w = (i[2] - i[0]).max(0);
            let block = w * 3 / 10;
            // enters on the left and leaves on the right
            let x = i[0] - block + along(w + block, turn(clock, 2048));
            progress_fill(c, [x.max(i[0]), i[1], (x + block).min(i[2]), i[3]]);
        }
        Common::ProgressRing { value } => progress_ring(c, r, 0, 256 * i32::from(value.min(1000)) / 1000),
        Common::ProgressRingBusy { clock } => progress_ring(c, r, along(256, turn(clock, 2048)), 80),
        Common::Field { .. } | Common::Breadcrumb => field(c, r),
        Common::WindowBack { caption, border } => window_back(c, r, caption, border),
        Common::CaptionButton(b, _) => caption_button(c, r, b),
        Common::Tab(_) => tab(c, r),
        Common::TabPanel => c.framed(r, Corners::NONE, Brush::Solid(c.p.paper), c.p.cool_400),
        Common::Segment(place) => {
            let radius = c.corner(Corner::Segment);
            let corners = place.corners(radius);
            // neighbours share one border line: a joined segment pushes its
            // left border out of its rectangle, where the clip drops it
            let joined = matches!(place, Place::Middle | Place::Last);
            let body = [r[0] - if joined { c.one } else { 0 }, r[1], r[2], r[3]];
            if c.has(State::SELECTED) {
                let (face, border) = if c.has(State::DISABLED) { (c.p.cool_200, c.p.cool_300) } else { (c.p.blue_200, c.p.blue_600) };
                c.framed(body, corners, Brush::Solid(face), border);
            } else {
                button_body(c, body, corners);
            }
        }
        Common::Chip => {
            let radius = c.corner(Corner::Chip);
            if c.has(State::CHECKED) || c.has(State::SELECTED) {
                marked(c, r, radius);
            } else {
                button_body(c, r, Corners::all(radius));
            }
        }
        Common::Badge => {
            let face = if c.has(State::DISABLED) { c.p.cool_400 } else { c.p.blue_600 };
            // the light line keeps it apart from a chosen item, of the same blue
            c.framed(r, Corners::FULL, Brush::Solid(face), c.p.paper);
        }
        Common::Card(kind) => card(c, r, kind),
        Common::ListRow => row(c, r, c.corner(Corner::Row)),
        Common::SideItem | Common::RailItem | Common::NavigationItem => side_item(c, r, c.corner(Corner::SideItem)),
        Common::CalendarDay => {
            row(c, r, button_radius);
            // today
            if c.has(State::DEFAULT) {
                let ink = if c.has(State::SELECTED) { c.p.blue_200 } else { c.p.blue_500 };
                c.stroke(r, button_corners, c.one, ink);
            }
        }
        Common::ColumnHeader(place) => {
            let face = if c.has(State::PUSHED) {
                c.grad(c.p.cool_100, c.p.raise)
            } else if c.has(State::HOT) && !c.has(State::DISABLED) {
                c.grad(c.p.blue_50, c.p.blue_200)
            } else {
                c.grad(c.p.raise, c.p.cool_100)
            };
            c.round(r, Corners::NONE, face);
            if !place.is_last() {
                c.fill([r[2] - c.one, r[1] + c.px(3), r[2], r[3] - c.px(3)], c.p.cool_300);
            }
            c.sides(r, Sides::BOTTOM, c.p.cool_400);
            c.focus(r, 0);
        }
        Common::SpinButton { up } => {
            let mut room = field_button(c, r);
            if up {
                c.sides(r, Sides::BOTTOM, c.line());
                room[3] -= c.one;
            }
            let ink = if c.has(State::DISABLED) { c.p.text_gray } else { c.p.cool_600 };
            c.arrow(room, if up { Way::Up } else { Way::Down }, M.arrow - 1, None, ink);
        }
        Common::Divider => c.middle_line(r, c.line()),
        Common::ToolBar | Common::CommandBar => band(c, r, false),
        Common::StatusBar | Common::NavigationBar => band(c, r, true),
        Common::SideBar => {
            let side = c.role(ColorRole::SideBar, c.p.side);
            c.fill(r, side);
            c.sides(r, Sides::RIGHT, mix(side, 0, 31));
        }
        Common::TaskPane => {
            // a colour of the app is used as it is
            let (from, to) = (c.role(ColorRole::SideBar, c.p.blue_200), c.role(ColorRole::SideBar, c.p.blue_300));
            c.round(r, Corners::NONE, c.grad(from, to));
        }
        Common::PopupList => {
            let face = c.system(index::WINDOW);
            c.framed(r, Corners::all(c.corner(Corner::Menu)), Brush::Solid(face), c.p.blue_400);
        }
        Common::Tooltip => {
            let back = c.system(index::INFO_BK);
            c.framed(r, Corners::all(c.corner(Corner::Tooltip)), Brush::Solid(back), c.p.cool_600);
        }
        Common::Dialog { .. } => {
            let face = c.system(index::BTN_FACE);
            c.framed(r, Corners::all(c.corner(Corner::Dialog)), Brush::Solid(face), c.p.blue_700);
        }
        Common::Snackbar => c.framed(r, Corners::all(c.corner(Corner::Snackbar)), Brush::Solid(c.p.paper), c.p.blue_700),
        Common::ExpanderHeader => {
            let corners = group_header(c, r);
            // the header needs an edge on a face of its own colour
            c.stroke(r, corners, c.one, c.p.blue_300);
        }
        Common::ExpanderBody => {
            c.fill(r, c.p.paper);
            c.sides(r, BODY, c.p.blue_300);
        }
        Common::TaskPaneHeader => {
            group_header(c, r);
            // the circle below the arrow, which is the icon of the component
            let (side, gap) = (c.size(Size::Icon), c.px(4));
            let right = [r[2] - side - gap, r[1], r[2] - gap, r[3]];
            if right[0] >= r[0] {
                c.framed(square(right, side), Corners::FULL, Brush::Solid(c.p.paper), c.p.blue_400);
            }
        }
        Common::TaskPaneBody => {
            c.fill(r, c.p.blue_50);
            c.sides(r, BODY, c.p.paper);
        }
        Common::TreeToggle => {
            let ink = if c.has(State::DISABLED) {
                c.p.text_gray
            } else if c.has(State::SELECTED) {
                // on the solid selection of its row
                c.system(index::HIGHLIGHT_TEXT)
            } else if c.has(State::HOT) {
                c.p.blue_600
            } else {
                c.p.cool_600
            };
            c.arrow(r, if c.has(State::OPEN) { Way::Down } else { Way::Right }, M.arrow, None, ink);
        }
        Common::NavButton => button_body(c, square(r, i32::MAX), Corners::FULL),
        Common::BreadcrumbSegment => {
            flat(c, r, button_radius);
            c.focus(r, button_radius);
        }
        // a part added to the contract later falls back to the nearest one
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}

/// Tabs attached to the panel below: the current one is taller and has no
/// line at the bottom.
fn tab(c: &mut Ctx, r: Rect) {
    let n = c.corner(Corner::Button);
    let corners = Corners::top(n);
    let selected = c.has(State::SELECTED);
    let r = if selected { r } else { [r[0], r[1] + c.px(M.tab_rise), r[2], r[3]] };
    let face = if selected {
        Brush::Solid(c.p.paper)
    } else if c.has(State::DISABLED) {
        Brush::Solid(c.p.cool_50)
    } else if c.has(State::PUSHED) {
        c.grad(c.p.cool_200, c.p.cool_50)
    } else {
        c.grad(c.p.raise, c.p.cool_100)
    };
    let hot = c.has(State::HOT) && !c.has(State::DISABLED);
    // the current one runs into the panel: its lower line falls outside, where
    // the clip drops it
    let body = [r[0], r[1], r[2], r[3] + if selected { c.one } else { 0 }];
    c.framed(body, corners, face, if hot { c.p.blue_400 } else { c.p.cool_400 });
    if selected {
        let d = c.px(2);
        c.fill([r[0] + d, r[1], r[2] - d, r[1] + d], c.p.blue_500);
    }
    c.focus(r, n);
}

/// Card: white with a quiet line, and the pale blue with the full one when it is chosen. The shadow of the raised one is already there.
fn card(c: &mut Ctx, r: Rect, kind: uui_theme::CardKind) {
    use uui_theme::CardKind;
    let mut border = match kind {
        CardKind::Filled => c.p.cool_200,
        CardKind::Elevated if !c.lifts_cards() => c.p.cool_500,
        CardKind::Elevated | CardKind::Outlined => c.p.cool_400,
        CardKind::Pane => c.p.cool_300,
    };
    let mut face = if kind == CardKind::Filled { c.p.cool_200 } else { c.system(index::WINDOW) };
    if c.has(State::DISABLED) {
        (face, border) = (c.p.cool_50, c.p.cool_300);
    } else if c.has(State::SELECTED) || c.has(State::CHECKED) {
        (face, border) = (c.p.blue_200, c.p.blue_600);
    } else if c.has(State::PUSHED) {
        face = c.p.blue_50;
        border = c.p.blue_500;
    } else if c.has(State::HOT) {
        border = c.p.blue_500;
    }
    let radius = c.corner(Corner::Card);
    let corners = Corners::all(radius);
    c.framed(r, corners, Brush::Solid(face), border);
    c.focus(r, radius);
}
