// SPDX-License-Identifier: MPL-2.0

//! Pixels of the XP-like theme. Each painter stays inside the rectangle it
//! receives and takes its colours from the palette or, for the system ones,
//! from the consumer's table.

use uui_scene::shape::{Brush, Corners, Smoothing, arc16, disc16, fill_round, inset, intersect, is_empty, mix, ring16, square, stroke_round};
use uui_theme::{
    BorderKind, ButtonKind, CaptionButton, ColorRef, Common, Drawn, Edge, IconButtonKind, Part, Place, Rect, Rgb, ScrollPart, State, Target,
};

use crate::pixel::{CHECK_MARK, DOWN, HELP, LEFT, MENU_CHECK, RESTORE, RIGHT, UP, glyph};
use super::{XP_MEASURES, XP_PALETTE, XpMode, index, sys};

const P: super::XpPalette = XP_PALETTE;
const M: super::XpMeasures = XP_MEASURES;

/// What every painter needs.
struct Ctx<'a> {
    t: &'a mut dyn Target,
    mode: XpMode,
    s: State,
    colors: &'a [ColorRef],
}

impl Ctx<'_> {
    fn smooth(&self) -> Smoothing {
        match self.mode {
            XpMode::Modern => Smoothing::Smooth,
            XpMode::Era => Smoothing::Hard,
        }
    }

    fn has(&self, s: State) -> bool {
        self.s.has(s)
    }

    fn sys(&self, i: usize) -> Rgb {
        sys(self.colors, i)
    }

    /// Vertical gradient, in bands of 4 pixels in the era mode.
    fn grad(&self, from: Rgb, to: Rgb) -> Brush {
        match self.mode {
            _ if from == to => Brush::Solid(from),
            XpMode::Modern => Brush::Vertical(from, to),
            XpMode::Era => Brush::Banded(from, to, 4),
        }
    }

    fn fill(&mut self, r: Rect, color: Rgb) {
        if !is_empty(r) {
            self.t.fill(r, color);
        }
    }

    fn round(&mut self, r: Rect, c: Corners, brush: Brush) {
        let smooth = self.smooth();
        fill_round(self.t, r, c, brush, smooth);
    }

    /// A shape with a 1 pixel border: the border colour below, the face inside.
    fn framed(&mut self, r: Rect, c: Corners, face: Brush, border: Rgb) {
        self.round(r, c, Brush::Solid(border));
        self.round(inset(r, 1), c.inner(1), face);
    }

    fn stroke(&mut self, r: Rect, c: Corners, width: i32, color: Rgb) {
        let smooth = self.smooth();
        stroke_round(self.t, r, c, width, color, smooth);
    }

    /// The orange outline, 1 pixel inside the border of a control whose
    /// corners have the given radius.
    fn focus(&mut self, r: Rect, radius: i32) {
        if self.has(State::FOCUSED) && !self.has(State::DISABLED) {
            self.stroke(inset(r, 1), Corners::all((radius - 1).max(0)), M.focus_width, P.focus_orange);
        }
    }

    fn glyph(&mut self, r: Rect, rows: &[&str], color: Rgb) {
        glyph(self.t, rows, r, color);
    }
}

const MINIMIZE: &[&str] = &["........", "........", "........", "........", "........", "........", "XXXXXXXX", "XXXXXXXX"];
const MAXIMIZE: &[&str] = &["XXXXXXXXX", "XXXXXXXXX", "X.......X", "X.......X", "X.......X", "X.......X", "X.......X", "XXXXXXXXX"];
const CLOSE: &[&str] = &["XX....XX", "XXX..XXX", ".XXXXXX.", "..XXXX..", "..XXXX..", ".XXXXXX.", "XXX..XXX", "XX....XX"];
const CHEVRON_UP: &[&str] = &["...X...", "..XXX..", ".XX.XX.", "XX...XX", "X.....X"];
const CHEVRON_DOWN: &[&str] = &["X.....X", "XX...XX", ".XX.XX.", "..XXX..", "...X..."];

/// Glyph colour of a caption button (`tema-xp-like.md` §5.1).
pub(super) fn caption_glyph_color(button: CaptionButton, s: State) -> Rgb {
    let active = s.has(State::ACTIVE);
    if s.has(State::DISABLED) {
        P.text_gray
    } else if button == CaptionButton::Close {
        if active { P.white } else { P.blue_50 }
    } else if active {
        P.blue_900
    } else {
        P.blue_700
    }
}

fn centre16(r: Rect) -> (i32, i32) {
    ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8)
}

/// Paints a part. The theme casts no shadow, so nothing leaves the rectangle:
/// clipping to it guarantees that for any size.
pub(super) fn draw(mode: XpMode, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
    let clip = t.clip();
    t.set_clip(intersect(clip, r));
    let drawn = draw_part(mode, t, part, r, s, colors);
    t.set_clip(clip);
    drawn
}

fn draw_part(mode: XpMode, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn {
    let mut c = Ctx { t, mode, s, colors };
    let c = &mut c;
    match part {
        Part::DialogFace | Part::MenuBar => {
            let face = c.sys(index::BTN_FACE);
            c.fill(r, face);
        }
        Part::PushButton => button(c, r, c.has(State::DEFAULT), Corners::all(M.button_radius)),
        Part::CheckBox => check_box(c, r),
        Part::RadioButton => radio(c, r),
        Part::GroupBox => c.stroke(r, Corners::all(M.group_radius), 1, P.cool_300),
        Part::FieldFrame => c.stroke(r, Corners::all(M.field_radius), 1, field_border(c)),
        Part::DropButton => drop_button(c, r),
        Part::Scroll { part, vertical } => scroll(c, r, part, vertical),
        Part::SizeGrip => size_grip(c, r),
        Part::FocusRect => c.stroke(r, Corners::all(M.button_radius - 1), M.focus_width, P.focus_orange),
        Part::Edge(e) => edge(c, r, e),
        Part::WindowBorder { kind, width } => window_border(c, r, kind, width),
        Part::Caption => caption_band(c, r),
        Part::CaptionButton(b) => caption_button(c, r, b),
        Part::MenuItem => {
            if c.has(State::SELECTED) || c.has(State::HOT) || c.has(State::PUSHED) || c.has(State::OPEN) {
                marked(c, r, M.menu_item_radius);
            }
        }
        Part::MenuPopup => {
            let face = c.sys(index::MENU);
            c.framed(r, Corners::NONE, Brush::Solid(face), P.cool_400);
        }
        Part::MenuSeparator => {
            let y = (r[1] + r[3]) / 2;
            c.fill([r[0] + M.separator_margin, y, r[2] - M.separator_margin, y + 1], P.cool_200);
        }
        Part::MenuCheck | Part::MenuArrow => {
            let ink = menu_ink(c);
            c.glyph(r, if part == Part::MenuCheck { MENU_CHECK } else { RIGHT }, ink);
        }
        Part::Common(common) => return draw_common(c, common, r),
        // a part added to the contract later is the consumer's to fall back
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}

fn menu_ink(c: &Ctx) -> Rgb {
    c.sys(if c.has(State::DISABLED) { index::GRAY_TEXT } else { index::MENU_TEXT })
}

/// The selected menu item: pale blue with a border. Also the hover of the
/// flat (tool bar) buttons.
fn marked(c: &mut Ctx, r: Rect, radius: i32) {
    let (face, border) = if c.has(State::DISABLED) { (P.cool_50, P.cool_300) } else { (P.blue_100, P.blue_400) };
    c.framed(r, Corners::all(radius), Brush::Solid(face), border);
}

/// Face and border of the push button in its state, without the extras.
fn button_body(c: &mut Ctx, r: Rect, corners: Corners) {
    let (face, border) = if c.has(State::DISABLED) {
        (Brush::Solid(P.cool_50), P.cool_300)
    } else {
        let face = if c.has(State::PUSHED) { c.grad(P.cool_200, P.cool_50) } else { c.grad(P.white, P.cool_100) };
        (face, if c.has(State::HOT) { P.blue_400 } else { P.cool_500 })
    };
    c.framed(r, corners, face, border);
}

fn button(c: &mut Ctx, r: Rect, default: bool, corners: Corners) {
    button_body(c, r, corners);
    if default && !c.has(State::DISABLED) {
        c.stroke(inset(r, 1), corners.inner(1), 1, P.blue_500);
    }
    c.focus(r, M.button_radius);
}

/// A button with no container at rest (tool bar, text button).
fn flat(c: &mut Ctx, r: Rect) {
    let on = c.has(State::SELECTED) || c.has(State::CHECKED) || c.has(State::OPEN);
    if !c.has(State::DISABLED) && c.has(State::PUSHED) {
        c.framed(r, Corners::all(M.button_radius), c.grad(P.cool_200, P.cool_50), P.blue_400);
    } else if on {
        marked(c, r, M.button_radius);
    } else if !c.has(State::DISABLED) && c.has(State::HOT) {
        c.framed(r, Corners::all(M.button_radius), c.grad(P.white, P.cool_100), P.blue_400);
    }
    c.focus(r, M.button_radius);
}

/// Face of a check box or radio button and the colour of its border and mark.
fn mark_colors(c: &Ctx) -> (Brush, Rgb, Rgb) {
    if c.has(State::DISABLED) {
        return (Brush::Solid(P.cool_50), P.cool_300, P.text_gray);
    }
    let face = if c.has(State::PUSHED) { c.grad(P.cool_100, P.white) } else { c.grad(P.white, P.cool_100) };
    // the outline of the focus goes around the label (FocusRect); the border
    // of the box also turns orange so that a consumer without it shows focus
    let border = if c.has(State::FOCUSED) {
        P.focus_orange
    } else if c.has(State::ERROR) {
        P.red_bottom
    } else if c.has(State::HOT) {
        P.blue_400
    } else {
        P.cool_600
    };
    (face, border, P.blue_600)
}

fn check_box(c: &mut Ctx, r: Rect) {
    let b = square(r, M.check_box);
    let (face, border, mark) = mark_colors(c);
    c.framed(b, Corners::all(M.check_radius), face, border);
    if c.has(State::MIXED) {
        c.fill(square(b, M.mixed_square), mark);
    } else if c.has(State::CHECKED) {
        c.glyph(b, CHECK_MARK, mark);
    }
}

fn radio(c: &mut Ctx, r: Rect) {
    let b = square(r, M.radio);
    let (face, border, mark) = mark_colors(c);
    c.framed(b, Corners::FULL, face, border);
    if c.has(State::CHECKED) {
        let (x, y) = centre16(b);
        let smooth = c.smooth();
        disc16(c.t, x, y, M.radio_dot * 8, mark, smooth);
    }
}

fn field_border(c: &Ctx) -> Rgb {
    if c.has(State::DISABLED) {
        P.cool_300
    } else if c.has(State::ERROR) {
        P.red_bottom
    } else if c.has(State::FOCUSED) || c.has(State::OPEN) {
        P.blue_500
    } else if c.has(State::HOT) {
        P.blue_400
    } else {
        P.cool_500
    }
}

fn drop_button(c: &mut Ctx, r: Rect) {
    let face = if c.has(State::DISABLED) {
        Brush::Solid(P.cool_50)
    } else if c.has(State::PUSHED) || c.has(State::OPEN) {
        c.grad(P.cool_100, P.white)
    } else if c.has(State::HOT) {
        c.grad(P.blue_50, P.blue_200)
    } else {
        c.grad(P.white, P.cool_100)
    };
    c.round(r, Corners::NONE, face);
    c.fill([r[0], r[1], r[0] + 1, r[3]], P.cool_200);
    let ink = if c.has(State::DISABLED) { P.text_gray } else { P.cool_600 };
    c.glyph(r, DOWN, ink);
}

/// The blue gradient of the thumb and arrows of the scroll bar.
fn blue_body(c: &mut Ctx, r: Rect) {
    let (face, border) = if c.has(State::DISABLED) {
        (Brush::Solid(P.cool_100), P.cool_300)
    } else if c.has(State::PUSHED) {
        (c.grad(P.blue_300, P.blue_200), P.blue_400)
    } else if c.has(State::HOT) {
        (c.grad(P.blue_100, P.blue_200), P.blue_400)
    } else {
        (c.grad(P.blue_200, P.blue_300), P.blue_400)
    };
    c.framed(r, Corners::all(M.button_radius), face, border);
}

fn scroll(c: &mut Ctx, r: Rect, part: ScrollPart, vertical: bool) {
    c.fill(r, P.cool_100);
    match part {
        ScrollPart::Track => {
            if c.has(State::PUSHED) {
                c.fill(r, P.cool_200);
            }
        }
        ScrollPart::Thumb => {
            if c.has(State::DISABLED) {
                return;
            }
            let body = if vertical { [r[0] + 1, r[1], r[2] - 1, r[3]] } else { [r[0], r[1] + 1, r[2], r[3] - 1] };
            blue_body(c, body);
            // three grip lines, only where they fit
            let long = if vertical { body[3] - body[1] } else { body[2] - body[0] };
            if long >= 12 {
                let (mx, my) = ((body[0] + body[2]) / 2, (body[1] + body[3]) / 2);
                for d in [-2, 0, 2] {
                    if vertical {
                        c.fill([mx - 3, my + d, mx + 4, my + d + 1], P.blue_50);
                    } else {
                        c.fill([mx + d, my - 3, mx + d + 1, my + 4], P.blue_50);
                    }
                }
            }
        }
        ScrollPart::ArrowStart | ScrollPart::ArrowEnd => {
            blue_body(c, inset(r, 1));
            let start = part == ScrollPart::ArrowStart;
            let rows = match (vertical, start) {
                (true, true) => UP,
                (true, false) => DOWN,
                (false, true) => LEFT,
                (false, false) => RIGHT,
            };
            let ink = if c.has(State::DISABLED) { P.text_gray } else { P.cool_600 };
            let at = if c.has(State::PUSHED) { [r[0] + 1, r[1] + 1, r[2] + 1, r[3] + 1] } else { r };
            c.glyph(at, rows, ink);
        }
    }
}

/// Six dots of 2 by 2 in a triangle at the bottom right.
fn size_grip(c: &mut Ctx, r: Rect) {
    for row in 0..3 {
        for col in (2 - row)..3 {
            let (x, y) = (r[2] - 4 * (3 - col), r[3] - 4 * (3 - row));
            if x >= r[0] && y >= r[1] {
                c.fill([x + 1, y + 1, x + 3, y + 3], P.cool_500);
            }
        }
    }
}

/// The colours are the ones measured from `DrawEdge` (`ORIGEM-xp-like.md`).
fn edge(c: &mut Ctx, r: Rect, e: Edge) {
    let (highlight, light) = (c.sys(index::BTN_HIGHLIGHT), c.sys(index::LIGHT_3D));
    let (shadow, dark) = (c.sys(index::BTN_SHADOW), c.sys(index::DK_SHADOW_3D));
    let face = c.sys(index::BTN_FACE);
    uui_theme::draw_edge(c.t, r, e, [(light, dark), (shadow, highlight)], [(highlight, shadow), (dark, light)], face);
}

/// Dark outline, side colour, title start and light line of the frame.
fn frame_colors(c: &Ctx) -> (Rgb, Rgb, Rgb, Rgb) {
    if c.has(State::ACTIVE) {
        (P.blue_700, P.blue_600, c.sys(index::ACTIVE_CAPTION), P.blue_400)
    } else {
        (P.inactive_bottom, P.inactive_top, c.sys(index::INACTIVE_CAPTION), P.inactive_top)
    }
}

fn caption_band(c: &mut Ctx, r: Rect) {
    let (from, to) = if c.has(State::ACTIVE) {
        (index::ACTIVE_CAPTION, index::GRADIENT_ACTIVE_CAPTION)
    } else {
        (index::INACTIVE_CAPTION, index::GRADIENT_INACTIVE_CAPTION)
    };
    let brush = c.grad(c.sys(from), c.sys(to));
    c.round(r, Corners::NONE, brush);
}

/// The top of a window with rounded corners: outline, title colour and the
/// line of light below the outline. `bottom` is where it ends.
fn window_top(c: &mut Ctx, r: Rect, bottom: i32) {
    let (dark, _, start, light) = frame_colors(c);
    let top = [r[0], r[1], r[2], bottom];
    let corners = Corners::top(M.window_radius);
    c.round(top, corners, Brush::Solid(dark));
    let inner = [r[0] + 1, r[1] + 1, r[2] - 1, bottom];
    c.round(inner, corners.inner(1), Brush::Solid(start));
    // the light follows the curve of the corners
    let clip = c.t.clip();
    c.t.set_clip(intersect(clip, [r[0], r[1], r[2], r[1] + 2]));
    c.round(inner, corners.inner(1), Brush::Solid(light));
    c.t.set_clip(clip);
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
    let (dark, side, _, _) = frame_colors(c);
    window_top(c, r, band_end);
    // sides and bottom beside the client area
    c.fill([r[0], band_end, r[0] + border, r[3]], side);
    c.fill([r[2] - border, band_end, r[2], r[3]], side);
    c.fill([r[0] + border, (r[3] - border).max(band_end), r[2] - border, r[3]], side);
    c.fill([r[0], band_end, r[0] + 1, r[3]], dark);
    c.fill([r[2] - 1, band_end, r[2], r[3]], dark);
    c.fill([r[0], r[3] - 1, r[2], r[3]], dark);
    // the same band a consumer may paint again with `Part::Caption`, here
    // over the whole width inside the outline
    caption_band(c, [r[0] + 1, band_top.max(r[1] + 2), r[2] - 1, band_end]);
}

/// The border alone (`Part::WindowBorder`); the inside is not touched.
fn window_border(c: &mut Ctx, r: Rect, kind: BorderKind, width: i32) {
    let width = if kind == BorderKind::Thin { width.min(1) } else { width };
    if width <= 0 {
        return;
    }
    let (dark, side, _, _) = frame_colors(c);
    if width == 1 {
        c.stroke(r, Corners::NONE, 1, dark);
        return;
    }
    window_top(c, r, r[1] + width);
    let below = r[1] + width;
    c.fill([r[0], below, r[0] + width, r[3]], side);
    c.fill([r[2] - width, below, r[2], r[3]], side);
    c.fill([r[0] + width, r[3] - width, r[2] - width, r[3]], side);
    c.fill([r[0], below, r[0] + 1, r[3]], dark);
    c.fill([r[2] - 1, below, r[2], r[3]], dark);
    c.fill([r[0], r[3] - 1, r[2], r[3]], dark);
}

fn caption_button(c: &mut Ctx, r: Rect, button: CaptionButton) {
    let rows = match button {
        // the window icon is the consumer's, with no box
        CaptionButton::SystemMenu => return,
        CaptionButton::Minimize => MINIMIZE,
        CaptionButton::Maximize => MAXIMIZE,
        CaptionButton::Restore => RESTORE,
        CaptionButton::Close => CLOSE,
        CaptionButton::Help => HELP,
    };
    let active = c.has(State::ACTIVE);
    let close = button == CaptionButton::Close;
    let (mut top, mut bottom, border) = match (close, active) {
        _ if c.has(State::DISABLED) => (P.cool_100, P.cool_200, P.cool_400),
        (false, _) => (P.blue_200, P.blue_300, P.blue_700),
        (true, true) => (P.red_top, P.red_bottom, P.red_border),
        (true, false) => (P.inactive_top, P.inactive_bottom, P.blue_700),
    };
    if !c.has(State::DISABLED) {
        if c.has(State::PUSHED) {
            (top, bottom) = (bottom, top);
        } else if c.has(State::HOT) {
            // one step lighter: the palette step for the blue, a mix with
            // white for the others
            (top, bottom) = if close { (mix(top, P.white, 48), mix(bottom, P.white, 48)) } else { (P.blue_100, P.blue_200) };
        }
    }
    let face = c.grad(top, bottom);
    c.framed(r, Corners::all(M.caption_button_radius), face, border);
    c.glyph(r, rows, caption_glyph_color(button, c.s));
    c.focus(r, M.caption_button_radius);
}

/// White field with its border; `Common::Field`.
fn field(c: &mut Ctx, r: Rect) {
    let face = if c.has(State::DISABLED) { P.cool_50 } else { c.sys(index::WINDOW) };
    let border = field_border(c);
    c.framed(r, Corners::all(M.field_radius), Brush::Solid(face), border);
}

/// A groove of the progress bar family: white with a cool border.
fn groove(c: &mut Ctx, r: Rect, radius: i32) {
    c.framed(r, Corners::all(radius), Brush::Solid(P.white), P.cool_400);
}

fn progress_fill(c: &mut Ctx, r: Rect) {
    if !is_empty(r) {
        let brush = if c.has(State::DISABLED) { Brush::Solid(P.cool_300) } else { c.grad(P.green_top, P.green_bottom) };
        c.round(r, Corners::all(M.progress_fill_radius), brush);
    }
}

fn progress_ring(c: &mut Ctx, r: Rect, from: i32, sweep: i32) {
    let b = square(r, i32::MAX);
    let side = b[2] - b[0];
    let w = (side / 7).max(2);
    let (x, y) = centre16(b);
    let radius = (side * 8 - w * 8).max(0);
    let smooth = c.smooth();
    ring16(c.t, x, y, radius, w * 16, P.cool_200, smooth);
    let ink = if c.has(State::DISABLED) { P.cool_400 } else { P.green_bottom };
    if sweep > 0 {
        arc16(c.t, (x, y), radius, w * 16, from, sweep, ink, smooth);
    }
}

/// A row of a list, side bar or calendar: solid selection, pale hover.
fn row(c: &mut Ctx, r: Rect, radius: i32) {
    let corners = Corners::all(radius);
    if c.has(State::SELECTED) {
        let face = if c.has(State::DISABLED) { P.cool_200 } else { c.sys(index::HIGHLIGHT) };
        c.round(r, corners, Brush::Solid(face));
    } else if !c.has(State::DISABLED) && c.has(State::PUSHED) {
        c.round(r, corners, Brush::Solid(P.blue_200));
    } else if !c.has(State::DISABLED) && c.has(State::HOT) {
        c.round(r, corners, Brush::Solid(P.blue_100));
    }
    c.focus(r, radius + 1);
}

/// A band with a line on one of its long sides.
fn band(c: &mut Ctx, r: Rect, line_on_top: bool) {
    let face = c.sys(index::BTN_FACE);
    c.fill(r, face);
    let y = if line_on_top { r[1] } else { r[3] - 1 };
    c.fill([r[0], y, r[2], y + 1], P.cool_200);
}

/// The header of a collapsible group, rounded on top, and also below when
/// closed.
fn group_header(c: &mut Ctx, r: Rect) {
    let n = M.task_header_radius;
    let corners = if c.has(State::OPEN) { Corners::top(n) } else { Corners::all(n) };
    let face = if c.has(State::DISABLED) {
        Brush::Solid(P.cool_100)
    } else if c.has(State::PUSHED) {
        c.grad(P.blue_100, P.white)
    } else if c.has(State::HOT) {
        c.grad(P.blue_50, P.blue_200)
    } else {
        c.grad(P.white, P.blue_100)
    };
    c.round(r, corners, face);
    c.focus(r, n);
}

fn draw_common(c: &mut Ctx, common: Common, r: Rect) -> Drawn {
    let button_corners = Corners::all(M.button_radius);
    match common {
        Common::Button(ButtonKind::Filled) | Common::Fab | Common::IconButton(IconButtonKind::Filled) => button(c, r, true, button_corners),
        Common::Button(ButtonKind::Tonal | ButtonKind::Outlined | ButtonKind::Elevated) | Common::IconButton(IconButtonKind::Tonal | IconButtonKind::Outlined) => {
            if c.has(State::SELECTED) || c.has(State::CHECKED) {
                marked(c, r, M.button_radius);
                c.focus(r, M.button_radius);
            } else {
                button(c, r, c.has(State::DEFAULT), button_corners);
            }
        }
        Common::Button(ButtonKind::Text) | Common::IconButton(IconButtonKind::Standard) => flat(c, r),
        // nothing behind a group of tools, no track behind segments, no band
        // behind the tabs, loose caption buttons, and no dimming (the theme
        // uses no transparency)
        Common::ToolGroup | Common::SegmentTrack | Common::TabStrip | Common::CaptionGroup | Common::Scrim => {}
        Common::Switch { .. } => return Drawn::NotDrawn,
        Common::SliderTrack { value } => {
            let y = (r[1] + r[3]) / 2;
            let g = [r[0], y - 3, r[2], y + 3];
            groove(c, g, M.progress_radius);
            let filled = (r[2] - r[0] - 2) * i32::from(value.min(1000)) / 1000;
            let ink = if c.has(State::DISABLED) { P.cool_300 } else { P.blue_600 };
            c.round([g[0] + 1, g[1] + 1, g[0] + 1 + filled, g[3] - 1], Corners::all(M.progress_fill_radius), Brush::Solid(ink));
        }
        Common::SliderThumb => {
            blue_body(c, r);
            c.focus(r, M.button_radius);
        }
        Common::Progress { value } => {
            groove(c, r, M.progress_radius);
            let i = inset(r, 2);
            let filled = (i[2] - i[0]) * i32::from(value.min(1000)) / 1000;
            progress_fill(c, [i[0], i[1], i[0] + filled, i[3]]);
        }
        Common::ProgressBusy { phase } => {
            groove(c, r, M.progress_radius);
            let i = inset(r, 2);
            let w = (i[2] - i[0]).max(0);
            let block = w * 3 / 10;
            // enters on the left and leaves on the right
            let x = i[0] - block + (w + block) * i32::from(phase) / 256;
            progress_fill(c, [x.max(i[0]), i[1], (x + block).min(i[2]), i[3]]);
        }
        Common::ProgressRing { value } => progress_ring(c, r, 0, 256 * i32::from(value.min(1000)) / 1000),
        Common::ProgressRingBusy { phase } => progress_ring(c, r, i32::from(phase), 80),
        Common::Field { .. } | Common::Breadcrumb => field(c, r),
        Common::WindowBack { caption, border } => window_back(c, r, caption, border),
        Common::CaptionButton(b, _) => caption_button(c, r, b),
        Common::Tab => tab(c, r),
        Common::TabPanel => c.framed(r, Corners::NONE, Brush::Solid(P.white), P.cool_400),
        Common::Segment(place) => {
            let corners = place.corners(M.button_radius);
            // neighbours share one border line: a joined segment pushes its
            // left border out of its rectangle, where the clip drops it
            let joined = matches!(place, Place::Middle | Place::Last);
            let body = [r[0] - i32::from(joined), r[1], r[2], r[3]];
            if c.has(State::SELECTED) {
                let (face, border) = if c.has(State::DISABLED) { (P.cool_200, P.cool_300) } else { (P.blue_200, P.blue_600) };
                c.framed(body, corners, Brush::Solid(face), border);
            } else {
                button_body(c, body, corners);
            }
            c.focus(r, M.button_radius);
        }
        Common::Chip => {
            if c.has(State::CHECKED) || c.has(State::SELECTED) {
                marked(c, r, M.button_radius);
            } else {
                button_body(c, r, button_corners);
            }
            c.focus(r, M.button_radius);
        }
        Common::Badge => {
            let face = if c.has(State::DISABLED) { P.cool_400 } else { P.blue_600 };
            c.round(r, Corners::FULL, Brush::Solid(face));
        }
        Common::Card(kind) => card(c, r, kind),
        Common::ListRow => row(c, r, 0),
        Common::SideItem | Common::RailItem | Common::NavigationItem => row(c, r, M.button_radius),
        Common::CalendarDay => {
            row(c, r, M.button_radius);
            // today
            if c.has(State::DEFAULT) {
                let ink = if c.has(State::SELECTED) { P.blue_200 } else { P.blue_500 };
                c.stroke(r, button_corners, 1, ink);
            }
        }
        Common::ColumnHeader => {
            let face = if c.has(State::PUSHED) {
                c.grad(P.cool_100, P.white)
            } else if c.has(State::HOT) && !c.has(State::DISABLED) {
                c.grad(P.blue_50, P.blue_200)
            } else {
                c.grad(P.white, P.cool_100)
            };
            c.round(r, Corners::NONE, face);
            c.fill([r[2] - 1, r[1] + 3, r[2], r[3] - 3], P.cool_300);
            c.fill([r[0], r[3] - 1, r[2], r[3]], P.cool_400);
            c.focus(r, 1);
        }
        Common::Divider => {
            let (x, y) = ((r[0] + r[2]) / 2, (r[1] + r[3]) / 2);
            if r[3] - r[1] > r[2] - r[0] {
                c.fill([x, r[1], x + 1, r[3]], P.cool_200);
            } else {
                c.fill([r[0], y, r[2], y + 1], P.cool_200);
            }
        }
        Common::ToolBar | Common::CommandBar => band(c, r, false),
        Common::StatusBar | Common::NavigationBar => band(c, r, true),
        Common::SideBar | Common::TaskPane => {
            let face = c.grad(P.blue_200, P.blue_300);
            c.round(r, Corners::NONE, face);
        }
        Common::Tooltip => {
            let back = c.sys(index::INFO_BK);
            c.framed(r, Corners::all(M.field_radius), Brush::Solid(back), P.cool_600);
        },
        Common::Dialog => {
            let face = c.sys(index::BTN_FACE);
            c.framed(r, button_corners, Brush::Solid(face), P.blue_700);
        }
        Common::Snackbar => c.framed(r, button_corners, Brush::Solid(P.white), P.blue_700),
        Common::ExpanderHeader => {
            group_header(c, r);
            // the header needs an edge on a face of its own colour
            let n = M.task_header_radius;
            let corners = if c.has(State::OPEN) { Corners::top(n) } else { Corners::all(n) };
            c.stroke(r, corners, 1, P.blue_300);
            c.focus(r, n);
        }
        Common::ExpanderBody => {
            c.fill(r, P.white);
            c.fill([r[0], r[1], r[0] + 1, r[3]], P.blue_300);
            c.fill([r[2] - 1, r[1], r[2], r[3]], P.blue_300);
            c.fill([r[0], r[3] - 1, r[2], r[3]], P.blue_300);
        }
        Common::TaskPaneHeader => {
            group_header(c, r);
            let right = [r[2] - M.task_toggle - 4, r[1], r[2] - 4, r[3]];
            if right[0] >= r[0] {
                let dot = square(right, M.task_toggle);
                c.framed(dot, Corners::FULL, Brush::Solid(P.white), P.blue_400);
                let rows = if c.has(State::OPEN) { CHEVRON_UP } else { CHEVRON_DOWN };
                c.glyph(dot, rows, if c.has(State::DISABLED) { P.text_gray } else { P.blue_700 });
            }
        }
        Common::TaskPaneBody => {
            c.fill(r, P.blue_50);
            c.fill([r[0], r[1], r[0] + 1, r[3]], P.white);
            c.fill([r[2] - 1, r[1], r[2], r[3]], P.white);
            c.fill([r[0], r[3] - 1, r[2], r[3]], P.white);
        }
        Common::TreeToggle => {
            let ink = if c.has(State::DISABLED) {
                P.text_gray
            } else if c.has(State::SELECTED) {
                // on the solid selection of its row
                c.sys(index::HIGHLIGHT_TEXT)
            } else if c.has(State::HOT) {
                P.blue_600
            } else {
                P.cool_600
            };
            c.glyph(r, if c.has(State::OPEN) { DOWN } else { RIGHT }, ink);
        }
        Common::NavButton => {
            button_body(c, square(r, i32::MAX), Corners::FULL);
            if c.has(State::FOCUSED) {
                c.stroke(inset(square(r, i32::MAX), 1), Corners::FULL, M.focus_width, P.focus_orange);
            }
        }
        Common::BreadcrumbSegment => flat(c, r),
        // a part added to the contract later falls back to the nearest one
        _ => return Drawn::NotDrawn,
    }
    Drawn::Done
}

/// Tabs attached to the panel below: the current one is taller and has no
/// line at the bottom.
fn tab(c: &mut Ctx, r: Rect) {
    let n = M.button_radius;
    let corners = Corners::top(n);
    let selected = c.has(State::SELECTED);
    let r = if selected { r } else { [r[0], r[1] + 2, r[2], r[3]] };
    let face = if selected {
        Brush::Solid(P.white)
    } else if c.has(State::DISABLED) {
        Brush::Solid(P.cool_50)
    } else if c.has(State::PUSHED) {
        c.grad(P.cool_200, P.cool_50)
    } else {
        c.grad(P.white, P.cool_100)
    };
    let hot = c.has(State::HOT) && !c.has(State::DISABLED);
    c.round(r, corners, Brush::Solid(if hot { P.blue_400 } else { P.cool_400 }));
    let below = i32::from(!selected);
    c.round([r[0] + 1, r[1] + 1, r[2] - 1, r[3] - below], corners.inner(1), face);
    if selected {
        c.fill([r[0] + 2, r[1], r[2] - 2, r[1] + 2], P.blue_500);
    }
    c.focus(r, n);
}

/// Card: white with the pale blue border of the list boxes; no shadow.
fn card(c: &mut Ctx, r: Rect, kind: uui_theme::CardKind) {
    use uui_theme::CardKind;
    let mut border = match kind {
        CardKind::Filled => P.blue_300,
        CardKind::Elevated => P.blue_400,
        CardKind::Outlined => P.cool_300,
    };
    let mut face = c.sys(index::WINDOW);
    if c.has(State::DISABLED) {
        (face, border) = (P.cool_50, P.cool_300);
    } else if c.has(State::SELECTED) || c.has(State::CHECKED) {
        border = P.blue_600;
    } else if c.has(State::PUSHED) {
        face = P.blue_50;
        border = P.blue_500;
    } else if c.has(State::HOT) {
        border = P.blue_500;
    }
    let corners = Corners::all(M.button_radius);
    c.framed(r, corners, Brush::Solid(face), border);
    if (c.has(State::SELECTED) || c.has(State::CHECKED)) && !c.has(State::DISABLED) {
        c.stroke(r, corners, 2, border);
    }
    c.focus(r, M.button_radius);
}
