// SPDX-License-Identifier: MPL-2.0

//! A drawing that the app has as data, for an icon of its own: the strokes of [`crate::Icon`], in up to five inks.

use uui_core::{Align, DrawingInks, Env, Face, Rect, Target, upright};

use crate::icon::{Box18, Line, crosses, fine_stroke};

/// The fonts of a letter in a drawing.
const SERIF: &str = "Times New Roman,Liberation Serif,DejaVu Serif,serif";

/// A letter in a drawing, such as that of bold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Letter {
    /// What is written.
    pub text: &'static str,
    /// 400 is the usual weight, 700 is bold.
    pub weight: u16,
    /// Slanted.
    pub italic: bool,
    /// Size of the letters, in the units of the box.
    pub size: i8,
    /// Where its middle goes.
    pub at: [i8; 2],
}

/// An icon of an app. Coordinates are those of [`crate::Icon`]: half units of a box of 18, from -18 to 18. It is drawn
/// from the back to the front: paper, fill, bright, lines, accent, letter; rings and dots go with the lines. A surface is
/// the inside of an outline of at most 32 points, and is sharpest when a line goes around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Drawing {
    /// Broken lines.
    pub lines: &'static [&'static [[i8; 2]]],
    /// The lines that stand out.
    pub accent: &'static [&'static [[i8; 2]]],
    /// Surfaces that stand out.
    pub fill: &'static [&'static [[i8; 2]]],
    /// Surfaces of paper: white, in the old systems.
    pub paper: &'static [&'static [[i8; 2]]],
    /// Bright surfaces: yellow, in the old systems.
    pub bright: &'static [&'static [[i8; 2]]],
    /// Circles: the centre and the radius.
    pub rings: &'static [[i8; 3]],
    /// Discs: the centre and the radius.
    pub dots: &'static [[i8; 3]],
    /// A letter, in a font with serifs.
    pub letter: Option<Letter>,
    /// It turns over in a window from right to left.
    pub mirrors: bool,
}

impl Drawing {
    /// Nothing: for what a drawing does not have.
    pub const EMPTY: Drawing = Drawing { lines: &[], accent: &[], fill: &[], paper: &[], bright: &[], rings: &[], dots: &[], letter: None, mirrors: false };
}

/// Draws a drawing in a square of `size` pixels in the middle of `r`, in the inks of a theme
/// ([`uui_core::Style::drawing`]); what has no ink is left out. In a window from right to left only one that
/// [mirrors](Drawing::mirrors) turns over.
pub fn draw_drawing(env: &mut Env, t: &mut dyn Target, drawing: &Drawing, r: Rect, size: i32, inks: &DrawingInks) {
    if drawing.mirrors || !t.mirrored() {
        draw(env, t, drawing, r, size, inks);
    } else {
        upright(t, r, |t| draw(env, t, drawing, r, size, inks));
    }
}

fn draw(env: &mut Env, t: &mut dyn Target, d: &Drawing, r: Rect, size: i32, inks: &DrawingInks) {
    let through = |axis| crosses(d.lines, axis) || crosses(d.accent, axis);
    let width = fine_stroke(t.scale(), size);
    let Some(area) = Box18::new(t, r, size, width, || [through(0), through(1)]) else { return };
    let surfaces = |t: &mut dyn Target, lines: &[Line], ink: Option<_>| {
        if let Some(ink) = ink {
            lines.iter().for_each(|line| area.surface(t, line, ink));
        }
    };
    surfaces(t, d.paper, inks.paper);
    surfaces(t, d.fill, inks.fill);
    surfaces(t, d.bright, inks.bright);
    area.lines(t, d.lines, inks.line);
    area.rings(t, d.rings, inks.line);
    area.dots(t, d.dots, inks.line);
    area.lines(t, d.accent, inks.accent);
    if let Some(l) = d.letter {
        let logical = env.scale().logical((i32::from(l.size) * size + 18) / 36).max(1);
        let face = Face { faces: SERIF, size: logical, weight: l.weight, italic: l.italic };
        let (x, y) = area.pixel(l.at);
        env.draw_face(t, &face, l.text, [x - size, y - size / 2, x + size, y + size / 2], Align::Centre, inks.line);
    }
}
