// SPDX-License-Identifier: MPL-2.0

//! Icons: strokes, rings and dots in a box of 18, our own drawings
//! (from `poc/janela/src/lite_icons.rs`, and six drawn here: see `ORIGEM.md`).
//! No icon of another vendor.
//!
//! Coordinates are in half units of the box, from -18 to 18.

use uui_core::shape::{Smoothing, disc16, intersect, is_empty, line16, polygon16, ring16};
use uui_core::{Common, IconButtonKind, ONE, Paint, Part, Rect, Rgb, Scale, State, Target, between, mid, upright};

/// An icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Icon {
    Menu,
    Edit,
    Inbox,
    Article,
    Chat,
    Video,
    Gear,
    Search,
    Star,
    Trash,
    Chevron,
    Check,
    Grid,
    More,
    Close,
    Min,
    Max,
    Reply,
    ReplyAll,
    Forward,
    Print,
    Folder,
    Mute,
    Open,
    Save,
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Info,
    Keyboard,
    Back,
    Pie,
    Layers,
    Play,
    Bell,
    Disk,
    Dir,
    Clock,
    App,
    Shield,
    Brush,
    Code,
    Theme,
    Scale,
    Win,
    Button,
    Font,
    Palette,
    File,
    Rows,
    Right,
    Up,
    Diag,
    Plus,
    Left,
    UpDown,
    SideBar,
    Calendar,
    Warning,
    /// A funnel.
    Filter,
}

impl Icon {
    /// Every icon, in order.
    pub const ALL: [Icon; 63] = [
        Icon::Menu,
        Icon::Edit,
        Icon::Inbox,
        Icon::Article,
        Icon::Chat,
        Icon::Video,
        Icon::Gear,
        Icon::Search,
        Icon::Star,
        Icon::Trash,
        Icon::Chevron,
        Icon::Check,
        Icon::Grid,
        Icon::More,
        Icon::Close,
        Icon::Min,
        Icon::Max,
        Icon::Reply,
        Icon::ReplyAll,
        Icon::Forward,
        Icon::Print,
        Icon::Folder,
        Icon::Mute,
        Icon::Open,
        Icon::Save,
        Icon::Exit,
        Icon::Undo,
        Icon::Redo,
        Icon::Cut,
        Icon::Copy,
        Icon::Paste,
        Icon::Info,
        Icon::Keyboard,
        Icon::Back,
        Icon::Pie,
        Icon::Layers,
        Icon::Play,
        Icon::Bell,
        Icon::Disk,
        Icon::Dir,
        Icon::Clock,
        Icon::App,
        Icon::Shield,
        Icon::Brush,
        Icon::Code,
        Icon::Theme,
        Icon::Scale,
        Icon::Win,
        Icon::Button,
        Icon::Font,
        Icon::Palette,
        Icon::File,
        Icon::Rows,
        Icon::Right,
        Icon::Up,
        Icon::Diag,
        Icon::Plus,
        Icon::Left,
        Icon::UpDown,
        Icon::SideBar,
        Icon::Calendar,
        Icon::Warning,
        Icon::Filter,
    ];

    /// It turns over in a window from right to left: it points to the start or the end, or shows
    /// what does. The others are the same in both.
    pub const fn mirrors(self) -> bool {
        use Icon::*;
        matches!(self, Back | Left | Right | Reply | ReplyAll | Forward | Undo | Redo | Rows | Mute | Article | Exit | SideBar)
    }
}

/// A broken line, or the outline of a surface, in the units of the box.
pub(crate) type Line = &'static [[i8; 2]];

struct Shape {
    /// Broken lines; when filled, the first is also a polygon.
    lines: &'static [Line],
    /// The first line is always filled.
    solid: bool,
    /// Centre and radius.
    rings: &'static [[i8; 3]],
    /// Centre and radius.
    dots: &'static [[i8; 3]],
}

const fn s(lines: &'static [Line], rings: &'static [[i8; 3]], dots: &'static [[i8; 3]]) -> Shape {
    Shape { lines, solid: false, rings, dots }
}

/// In the order of [`Icon`].
#[rustfmt::skip]
static SHAPES: [Shape; 63] = [
    s(&[&[[-14, -10], [14, -10]], &[[-14, 0], [14, 0]], &[[-14, 10], [14, 10]]], &[], &[]),
    s(&[&[[-12, 12], [-12, 6], [6, -12], [12, -6], [-6, 12], [-12, 12]]], &[], &[]),
    s(&[&[[-14, -12], [14, -12], [14, 12], [-14, 12], [-14, -12]], &[[-14, 2], [-6, 2], [-4, 7], [4, 7], [6, 2], [14, 2]]], &[], &[]),
    s(&[&[[-12, -14], [12, -14], [12, 14], [-12, 14], [-12, -14]], &[[-6, -6], [6, -6]], &[[-6, 0], [6, 0]], &[[-6, 6], [2, 6]]], &[], &[]),
    s(&[&[[-14, -12], [14, -12], [14, 8], [-2, 8], [-8, 14], [-8, 8], [-14, 8], [-14, -12]]], &[], &[]),
    s(&[&[[-14, -9], [6, -9], [6, 9], [-14, 9], [-14, -9]], &[[6, -2], [14, -8], [14, 8], [6, 2]]], &[], &[]),
    s(&[&[[0, -14], [0, -10]], &[[0, 10], [0, 14]], &[[-14, 0], [-10, 0]], &[[10, 0], [14, 0]], &[[-10, -10], [-7, -7]], &[[7, 7], [10, 10]], &[[-10, 10], [-7, 7]], &[[7, -7], [10, -10]]], &[[0, 0, 5]], &[]),
    s(&[&[[4, 4], [13, 13]]], &[[-3, -3, 9]], &[]),
    s(&[&[[0, -14], [4, -4], [14, -4], [6, 3], [9, 13], [0, 8], [-9, 13], [-6, 3], [-14, -4], [-4, -4], [0, -14]]], &[], &[]),
    s(&[&[[-12, -8], [12, -8]], &[[-4, -8], [-4, -12], [4, -12], [4, -8]], &[[-10, -8], [-8, 14], [8, 14], [10, -8]], &[[0, -3], [0, 9]]], &[], &[]),
    s(&[&[[-8, -4], [0, 4], [8, -4]]], &[], &[]),
    s(&[&[[-10, 0], [-3, 7], [10, -7]]], &[], &[]),
    s(&[&[[-14, -14], [-3, -14], [-3, -3], [-14, -3], [-14, -14]], &[[3, -14], [14, -14], [14, -3], [3, -3], [3, -14]], &[[-14, 3], [-3, 3], [-3, 14], [-14, 14], [-14, 3]], &[[3, 3], [14, 3], [14, 14], [3, 14], [3, 3]]], &[], &[]),
    s(&[], &[], &[[0, -11, 3], [0, 0, 3], [0, 11, 3]]),
    s(&[&[[-10, -10], [10, 10]], &[[10, -10], [-10, 10]]], &[], &[]),
    s(&[&[[-10, 0], [10, 0]]], &[], &[]),
    s(&[&[[-10, -10], [10, -10], [10, 10], [-10, 10], [-10, -10]]], &[], &[]),
    s(&[&[[-2, -10], [-12, 0], [-2, 10]], &[[-12, 0], [4, 0], [9, 2], [12, 6], [12, 10]]], &[], &[]),
    s(&[&[[-8, -10], [-15, 0], [-8, 10]], &[[2, -10], [-8, 0], [2, 10]], &[[-8, 0], [6, 0], [11, 2], [14, 6], [14, 10]]], &[], &[]),
    s(&[&[[2, -10], [12, 0], [2, 10]], &[[12, 0], [-4, 0], [-9, 2], [-12, 6], [-12, 10]]], &[], &[]),
    s(&[&[[-8, -6], [-8, -14], [8, -14], [8, -6]], &[[-8, 6], [-14, 6], [-14, -6], [14, -6], [14, 6], [8, 6]], &[[-8, 2], [8, 2], [8, 14], [-8, 14], [-8, 2]]], &[], &[]),
    s(&[&[[-14, -10], [-4, -10], [0, -6], [14, -6], [14, 12], [-14, 12], [-14, -10]]], &[], &[]),
    s(&[&[[-14, -4], [-8, -4], [0, -12], [0, 12], [-8, 4], [-14, 4], [-14, -4]], &[[6, -6], [14, 6]], &[[14, -6], [6, 6]]], &[], &[]),
    s(&[&[[-14, 12], [-14, -4], [0, -14], [14, -4], [14, 12], [-14, 12]], &[[-14, -4], [0, 6], [14, -4]]], &[], &[]),
    s(&[&[[-12, -12], [8, -12], [12, -8], [12, 12], [-12, 12], [-12, -12]], &[[-6, -12], [-6, -4], [6, -4], [6, -12]], &[[-6, 12], [-6, 2], [6, 2], [6, 12]]], &[], &[]),
    s(&[&[[2, -12], [-12, -12], [-12, 12], [2, 12]], &[[-4, 0], [14, 0]], &[[8, -6], [14, 0], [8, 6]]], &[], &[]),
    s(&[&[[-6, -12], [-14, -4], [-6, 4]], &[[-14, -4], [4, -4], [10, -2], [12, 4], [10, 10], [4, 12], [-4, 12]]], &[], &[]),
    s(&[&[[6, -12], [14, -4], [6, 4]], &[[14, -4], [-4, -4], [-10, -2], [-12, 4], [-10, 10], [-4, 12], [4, 12]]], &[], &[]),
    s(&[&[[-12, -12], [8, 10]], &[[12, -12], [-8, 10]]], &[[-10, 10, 4], [10, 10, 4]], &[]),
    s(&[&[[-6, -6], [12, -6], [12, 14], [-6, 14], [-6, -6]], &[[-12, 6], [-12, -14], [6, -14]]], &[], &[]),
    s(&[&[[-10, -10], [10, -10], [10, 14], [-10, 14], [-10, -10]], &[[-4, -14], [4, -14], [4, -8], [-4, -8], [-4, -14]]], &[], &[]),
    s(&[&[[0, -2], [0, 8]]], &[[0, 0, 14]], &[[0, -7, 2]]),
    s(&[&[[-14, -10], [14, -10], [14, 10], [-14, 10], [-14, -10]], &[[-6, 3], [6, 3]]], &[], &[[-7, -4, 2], [0, -4, 2], [7, -4, 2]]),
    s(&[&[[13, 0], [-12, 0]], &[[-2, -10], [-12, 0], [-2, 10]]], &[], &[]),
    s(&[&[[0, -12], [0, 0], [12, 0]]], &[[0, 0, 12]], &[]),
    s(&[&[[0, -13], [13, -6], [0, 1], [-13, -6], [0, -13]], &[[-13, 0], [0, 7], [13, 0]], &[[-13, 6], [0, 13], [13, 6]]], &[], &[]),
    s(&[&[[-7, -12], [11, 0], [-7, 12], [-7, -12]]], &[], &[]),
    s(&[&[[-11, 8], [-8, 5], [-8, -3], [-6, -8], [-2, -11], [2, -11], [6, -8], [8, -3], [8, 5], [11, 8], [-11, 8]], &[[-3, 12], [3, 12]]], &[], &[]),
    s(&[&[[-11, -7], [11, -7], [14, -4], [14, 4], [11, 7], [-11, 7], [-14, 4], [-14, -4], [-11, -7]], &[[-9, 2], [-2, 2]]], &[], &[[8, 2, 2]]),
    s(&[&[[-14, -8], [-4, -8], [-2, -4], [14, -4], [14, 10], [-14, 10], [-14, -8]]], &[], &[]),
    s(&[&[[0, -7], [0, 0], [5, 4]]], &[[0, 0, 13]], &[]),
    s(&[&[[-10, -11], [10, -11], [13, -8], [13, 8], [10, 11], [-10, 11], [-13, 8], [-13, -8], [-10, -11]], &[[-13, -4], [13, -4]]], &[], &[]),
    s(&[&[[0, -14], [11, -9], [11, -1], [10, 4], [8, 8], [4, 11], [0, 14], [-4, 11], [-8, 8], [-10, 4], [-11, -1], [-11, -9], [0, -14]]], &[], &[]),
    s(&[&[[12, -12], [-1, 1]], &[[-1, 1], [-4, 0], [-6, 1], [-7, 3], [-8, 5], [-8, 7], [-9, 9], [-11, 10], [-13, 11], [-8, 11], [-5, 11], [-2, 8], [-1, 4]]], &[], &[]),
    s(&[&[[-5, -7], [-13, 0], [-5, 7]], &[[5, -7], [13, 0], [5, 7]]], &[], &[]),
    Shape { solid: true, ..s(&[&[[0, -13], [5, -12], [9, -9], [12, -5], [13, 0], [12, 5], [9, 9], [5, 12], [0, 13], [0, -13]]], &[[0, 0, 13]], &[]) },
    s(&[&[[-13, -4], [-13, -13], [-4, -13]], &[[13, 4], [13, 13], [4, 13]], &[[-13, -13], [-2, -2]], &[[13, 13], [2, 2]]], &[], &[]),
    s(&[&[[-11, -12], [11, -12], [14, -9], [14, 9], [11, 12], [-11, 12], [-14, 9], [-14, -9], [-11, -12]], &[[-14, -5], [14, -5]], &[[4, -9], [5, -9]], &[[8, -9], [10, -9]]], &[], &[]),
    s(&[&[[-10, -7], [10, -7], [14, -4], [14, 4], [10, 7], [-10, 7], [-14, 4], [-14, -4], [-10, -7]], &[[-5, 0], [5, 0]]], &[], &[]),
    s(&[&[[-13, 11], [-4, -11], [-3, -11], [5, 11]], &[[-9, 4], [2, 4]], &[[7, 11], [7, 1]], &[[7, 4], [8, 3], [10, 2], [12, 3], [13, 4]]], &[], &[]),
    s(&[&[[0, -13], [-4, -12], [-7, -10], [-10, -7], [-12, -4], [-13, 0], [-12, 4], [-10, 7], [-7, 10], [-4, 12], [0, 13], [1, 12], [2, 12], [2, 11], [2, 10], [1, 8], [2, 7], [3, 6], [4, 5], [9, 5], [11, 5], [12, 4], [13, 3], [14, 1], [13, -3], [12, -6], [10, -9], [7, -11], [4, -12], [0, -13]]], &[], &[[-6, -2, 2], [-2, -7, 2], [5, -6, 2]]),
    s(&[&[[-9, -14], [3, -14], [9, -7], [9, 14], [-9, 14], [-9, -14]], &[[2, -14], [2, -6], [9, -6]]], &[], &[]),
    s(&[&[[-12, -14], [12, -14], [14, -12], [14, -9], [12, -7], [-12, -7], [-14, -9], [-14, -12], [-12, -14]], &[[-12, -1], [12, -1], [14, 1], [14, 4], [12, 6], [-12, 6], [-14, 4], [-14, 1], [-12, -1]], &[[-14, 12], [14, 12]]], &[], &[]),
    s(&[&[[-4, -10], [5, 0], [-4, 10]]], &[], &[]),
    s(&[&[[-8, 4], [0, -4], [8, 4]]], &[], &[]),
    s(&[&[[-11, 11], [0, 0]], &[[4, -11], [0, -10], [-3, -7], [-4, -4], [-3, 0], [0, 3], [4, 4], [7, 3], [10, 0], [11, -4], [7, -4], [4, -7], [4, -11]]], &[], &[]),
    s(&[&[[-11, 0], [11, 0]], &[[0, -11], [0, 11]]], &[], &[]),
    s(&[&[[4, -10], [-5, 0], [4, 10]]], &[], &[]),
    s(&[&[[-6, -4], [0, -10], [6, -4]], &[[-6, 4], [0, 10], [6, 4]]], &[], &[]),
    s(&[&[[-14, -11], [14, -11], [14, 11], [-14, 11], [-14, -11]], &[[-5, -11], [-5, 11]]], &[], &[]),
    s(&[&[[-13, -10], [13, -10], [13, 13], [-13, 13], [-13, -10]], &[[-13, -3], [13, -3]], &[[-7, -14], [-7, -8]], &[[7, -14], [7, -8]]], &[], &[]),
    s(&[&[[0, -13], [14, 12], [-14, 12], [0, -13]], &[[0, -4], [0, 4]]], &[], &[[0, 8, 1]]),
    s(&[&[[-12, -10], [12, -10], [3, 1], [3, 11], [-3, 7], [-3, 1], [-12, -10]]], &[], &[]),
];

/// Draws an icon in a square of `size` pixels in the middle of `r`. `filled`
/// also fills its outline (a marked star).
///
/// The thickness of the strokes comes from the scale and from the step `size`
/// belongs to, never from the place: the icons of a side bar, of the rows beside
/// it and of a tool bar have one weight. The horizontal and vertical
/// strokes start and end between two pixels, so they are never grey, and both
/// halves of the drawing are equal. An icon with such a stroke through its
/// middle (a plus sign) goes half a pixel to the start when it cannot be both
/// sharp and in the exact middle.
///
/// In a window from right to left only those that [mirror](Icon::mirrors) turn over; to keep one
/// as it is, call this inside [`upright`].
pub fn draw_icon(t: &mut dyn Target, icon: Icon, r: Rect, size: i32, color: Rgb, filled: bool) {
    if icon.mirrors() || !t.mirrored() {
        draw(t, icon, r, size, color, filled);
    } else {
        upright(t, r, |t| draw(t, icon, r, size, color, filled));
    }
}

/// The mark at the end of a chip, in the middle of `q`, as a button of its own: with a place around it that shows its state. `ink` is
/// the colour of the chip, for the mark at rest.
pub fn draw_mark_button(cx: &mut Paint<'_>, icon: Icon, q: Rect, state: State, ink: Rgb) {
    let part = Common::IconButton(IconButtonKind::Standard);
    let (icon_side, high, ring) = (q[2] - q[0], q[3] - q[1], cx.env.scale().px(cx.env.style.reach(Part::Common(part))));
    let side = match ring {
        // the ring is inside, clear of the mark
        0 => (icon_side + cx.px(10)).min(high - 2 * cx.px(1)),
        // around it, and it stays in the chip, off the text
        _ if state.has(State::FOCUSED) => (icon_side + 2 * (cx.env.chip().gap - ring)).min(high - 2 * ring).max(icon_side - cx.px(2)),
        _ => (icon_side + cx.px(10)).min(high - 2 * cx.px(2)),
    };
    let (x, y) = (mid(q[0], q[2], side), mid(q[1], q[3], side));
    cx.common(part, [x, y, x + side, y + side], state);
    let color = if state.has(State::HOT) || state.has(State::PUSHED) { cx.label(part, state) } else { ink };
    let size = icon_side - cx.px(2);
    draw_icon(cx.target, icon, q, size, color, false);
}

fn draw(t: &mut dyn Target, icon: Icon, r: Rect, size: i32, color: Rgb, filled: bool) {
    let shape = &SHAPES[icon as usize];
    let width = stroke(t.scale(), size);
    let Some(box_) = Box18::new(t, r, size, width, || [crosses(shape.lines, 0), crosses(shape.lines, 1)]) else { return };
    if (filled || shape.solid) && let Some(line) = shape.lines.first() {
        box_.surface(t, line, color);
    }
    box_.lines(t, shape.lines, color);
    box_.rings(t, shape.rings, color);
    box_.dots(t, shape.dots, color);
}

/// The box of 18 of a drawing where it is on the screen, and how its strokes are made: what icons and the drawings of
/// an app have in common.
pub(crate) struct Box18 {
    size: i32,
    width: i32,
    across: Axis,
    down: Axis,
}

impl Box18 {
    /// A square of `size` pixels in the middle of `r`, with strokes of `width`; `None` when nothing of it would be painted. `through` says, of
    /// each axis, whether a straight stroke goes through the middle.
    pub(crate) fn new(t: &mut dyn Target, r: Rect, size: i32, width: i32, through: impl FnOnce() -> [bool; 2]) -> Option<Box18> {
        let half = (size + 1) / 2 + 1;
        // in sixteenths of a pixel
        let middle = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
        // half a pixel of a curve may leave the box
        let around = [(middle.0 >> 4) - half, (middle.1 >> 4) - half, (middle.0 >> 4) + half + 1, (middle.1 >> 4) + half + 1];
        if size <= 0 || is_empty(intersect(around, t.clip())) {
            return None;
        }
        let through = through();
        Some(Box18 { size, width, across: Axis::new(middle.0, width, through[0]), down: Axis::new(middle.1, width, through[1]) })
    }

    /// Point `i` of a line: where it is sharp, when a straight stroke ends there.
    fn at(&self, line: Line, i: usize) -> (i32, i32) {
        // half a unit of the box of 18, in sixteenths of a pixel
        let exact = |v: i8| i32::from(v) * self.size * 4 / 9;
        let (x, y) = if touches_straight(line, i) { (self.across.edge(line[i][0], self.size), self.down.edge(line[i][1], self.size)) } else { (exact(line[i][0]), exact(line[i][1])) };
        (self.across.centre + x, self.down.centre + y)
    }

    /// The surface inside an outline, of at most 32 points.
    pub(crate) fn surface(&self, t: &mut dyn Target, line: Line, color: Rgb) {
        let mut points = [(0, 0); 32];
        let n = line.len().min(points.len());
        for (i, o) in points[..n].iter_mut().enumerate() {
            *o = self.at(line, i);
        }
        if n > 2 {
            polygon16(t, &points[..n], color, Smoothing::Smooth);
        }
    }

    pub(crate) fn lines(&self, t: &mut dyn Target, lines: &[Line], color: Rgb) {
        for line in lines {
            for i in 1..line.len() {
                line16(t, self.at(line, i - 1), self.at(line, i), self.width * 16, color, Smoothing::Smooth);
            }
        }
    }

    pub(crate) fn rings(&self, t: &mut dyn Target, rings: &[[i8; 3]], color: Rgb) {
        for &[x, y, radius] in rings {
            // the sides of the ring are between two pixels too
            let (x0, x1) = (self.across.edge(x - radius, self.size), self.across.edge(x + radius, self.size));
            let (y0, y1) = (self.down.edge(y - radius, self.size), self.down.edge(y + radius, self.size));
            ring16(t, self.across.centre + (x0 + x1) / 2, self.down.centre + (y0 + y1) / 2, (x1 - x0) / 2, self.width * 16, color, Smoothing::Smooth);
        }
    }

    pub(crate) fn dots(&self, t: &mut dyn Target, dots: &[[i8; 3]], color: Rgb) {
        for &[x, y, radius] in dots {
            // whole pixels apart, to be all alike
            let radius = (i32::from(radius) * self.size * 4 / 9).max(self.width * 8);
            disc16(t, self.across.centre + nearest(x, self.size), self.down.centre + nearest(y, self.size), radius, color, Smoothing::Smooth);
        }
    }

    /// The middle of the point `at` in whole pixels, near enough for a letter.
    pub(crate) fn pixel(&self, at: [i8; 2]) -> (i32, i32) {
        ((self.across.centre + nearest(at[0], self.size) + 8) >> 4, (self.down.centre + nearest(at[1], self.size) + 8) >> 4)
    }
}

/// Draws the arrow of something that folds, `share` of the way from `from` to `to`: from
/// [`Icon::Right`] to [`Icon::Chevron`] it turns, and from there to [`Icon::Up`] it turns over.
/// At both ends it is the icon. In a window from right to left all of it turns over.
#[allow(clippy::too_many_arguments)]
pub fn draw_turning(t: &mut dyn Target, from: Icon, to: Icon, share: i32, r: Rect, size: i32, color: Rgb) {
    let (a, b) = (SHAPES[from as usize].lines, SHAPES[to as usize].lines);
    let same = a.len() == 1 && b.len() == 1 && a[0].len() == b[0].len();
    if share <= 0 || share >= ONE || !same {
        return draw(t, if share < ONE / 2 { from } else { to }, r, size, color, false);
    }
    let (a, b, last) = (a[0], b[0], a[0].len() - 1);
    // the top of the one is the end of the other when it turns
    let turns = from == Icon::Right || to == Icon::Right;
    let middle = ((r[0] + r[2]) * 8, (r[1] + r[3]) * 8);
    let at = |i: usize| {
        let q = b[if turns { last - i } else { i }];
        let on = |k: usize| between(i32::from(a[i][k]) * 64, i32::from(q[k]) * 64, share) * size / 144;
        (middle.0 + on(0), middle.1 + on(1))
    };
    let width = stroke(t.scale(), size) * 16;
    for i in 1..=last {
        line16(t, at(i - 1), at(i), width, color, Smoothing::Smooth);
    }
}

/// Thickness of every stroke of an icon of `size`, in pixels. In logical pixels
/// there is one weight for the small icons (up to 17) and one for those of 18 to
/// 24, then a tenth of the side. The weight is scaled and not the side, so two
/// sizes of a step never come apart. The thin one goes to the nearest pixel, and
/// the others down, to leave room inside the drawing.
const fn stroke(scale: Scale, size: i32) -> i32 {
    let side = scale.logical(size);
    if side < 18 { scale.px(1) } else { scale.stroke((side + 5) / 10) }
}

/// The same for a [`crate::Drawing`], which has more in it than an icon: one weight up to 25, and then an eighteenth of the side.
pub(crate) const fn fine_stroke(scale: Scale, size: i32) -> i32 {
    let side = scale.logical(size);
    if side < 26 { scale.px(1) } else { scale.stroke((side + 8) / 18) }
}

/// Half a unit of the box of 18 to the nearest pixel, in sixteenths.
fn nearest(v: i8, size: i32) -> i32 {
    (i32::from(v).abs() * size + 18) / 36 * 16 * i32::from(v.signum())
}

/// Where the sharp strokes may be along one axis, in sixteenths of a pixel.
struct Axis {
    centre: i32,
    /// They are half a pixel off the whole pixels counted from the centre.
    half: bool,
}

impl Axis {
    /// `through` when a stroke goes through the middle.
    fn new(centre: i32, width: i32, through: bool) -> Axis {
        // a stroke is sharp when its edge is between two pixels
        let half = (centre + width * 8) & 15 != 0;
        if half && through { Axis { centre: centre - 8, half: false } } else { Axis { centre, half } }
    }

    /// The nearest place for the middle of a stroke, the same on both sides of
    /// the centre.
    fn edge(&self, v: i8, size: i32) -> i32 {
        if self.half { (i32::from(v).abs() * size / 36 * 16 + 8) * i32::from(v.signum()) } else { nearest(v, size) }
    }
}

/// Whether a straight stroke goes through the middle, across an axis.
pub(crate) fn crosses(lines: &[Line], axis: usize) -> bool {
    lines.iter().flat_map(|l| l.windows(2)).any(|p| p[0][axis] == 0 && p[1][axis] == 0)
}

/// Whether point `i` of a line is an end of a horizontal or vertical stroke.
fn touches_straight(line: Line, i: usize) -> bool {
    let (p, last) = (line[i], line.len() - 1);
    let closed = line[0] == line[last];
    let before = if i > 0 { Some(i - 1) } else { closed.then(|| last - 1) };
    let after = if i < last { Some(i + 1) } else { closed.then_some(1) };
    [before, after].into_iter().flatten().any(|k| line[k][0] == p[0] || line[k][1] == p[1])
}
