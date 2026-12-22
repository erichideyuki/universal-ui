// SPDX-License-Identifier: MPL-2.0

//! What every pass shares: the theme, the frame theme and the text engine.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;

use uui_text::{FontId, FontMetrics, FontSpec, Smoothing, Text, TextEngine};

use crate::shape::{intersect, is_empty};
use crate::{ColorRef, Drawn, Part, Rect, Rgb, State, Style, Target, TextRole, nearest, rgb};

/// Horizontal alignment.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Align {
    #[default]
    Start,
    Centre,
    End,
    /// Fills the available space.
    Stretch,
}

/// The theme of the controls, the theme of the frame and the text engine.
pub struct Env {
    /// Theme of the controls.
    pub style: Box<dyn Style>,
    /// Theme of the window frame.
    pub frame: Box<dyn Style>,
    text: Box<dyn TextEngine>,
    fonts: [Option<FontId>; 16],
    /// Milliseconds, for animations.
    pub clock: u32,
    /// False when the user asked for less motion.
    pub motion: bool,
    /// The window is the active one.
    pub active: bool,
}

impl Env {
    /// The controls and the frame may use different themes.
    pub fn new(style: Box<dyn Style>, frame: Box<dyn Style>, text: Box<dyn TextEngine>) -> Env {
        Env { style, frame, text, fonts: [None; 16], clock: 0, motion: true, active: true }
    }

    /// Replaces both themes; fonts are opened again when used.
    pub fn set_styles(&mut self, style: Box<dyn Style>, frame: Box<dyn Style>) {
        for font in self.fonts.iter_mut().filter_map(Option::take) {
            self.text.close(font);
        }
        self.style = style;
        self.frame = frame;
    }

    fn font(&mut self, role: TextRole, frame: bool) -> FontId {
        let slot = role as usize + if frame { 8 } else { 0 };
        if let Some(font) = self.fonts[slot] {
            return font;
        }
        let look = if frame { self.frame.text(role) } else { self.style.text(role) };
        // the engine receives the whole preference list, separated by commas
        let faces = look.faces.join(",");
        let font = self.text.open(&FontSpec {
            face: Text::Utf8(&faces),
            height: -look.size,
            weight: look.weight,
            italic: false,
            underline: false,
            strike: false,
            fixed_pitch: false,
            smoothing: if look.smooth { Smoothing::Gray } else { Smoothing::Mono },
        });
        self.fonts[slot] = Some(font);
        font
    }

    /// Measures of the font of a role.
    pub fn metrics(&mut self, role: TextRole) -> FontMetrics {
        let font = self.font(role, false);
        self.text.metrics(font)
    }

    /// Advance of each byte of `text`; bytes inside a character get 0.
    pub fn advances(&mut self, role: TextRole, text: &str) -> Vec<i32> {
        self.advances_in(role, text, false)
    }

    fn advances_in(&mut self, role: TextRole, text: &str, frame: bool) -> Vec<i32> {
        let font = self.font(role, frame);
        let mut out = alloc::vec![0; text.len()];
        self.text.advances(font, Text::Utf8(text), &mut out);
        out
    }

    /// Width of a line of text.
    pub fn width(&mut self, role: TextRole, text: &str) -> i32 {
        self.advances(role, text).iter().sum()
    }

    /// Width in the fonts of the frame theme.
    pub fn frame_width(&mut self, role: TextRole, text: &str) -> i32 {
        self.advances_in(role, text, true).iter().sum()
    }

    /// Line height of a role.
    pub fn line(&self, role: TextRole) -> i32 {
        self.style.text(role).line
    }

    /// Breaks `text` in lines of at most `width` pixels, at spaces and at the
    /// line breaks it already has. A word wider than a line is broken too. The
    /// lines are byte ranges without the line break; the space where a line was
    /// broken stays at its end, and may hang past the edge.
    pub fn wrap(&mut self, role: TextRole, text: &str, width: i32) -> Vec<(usize, usize)> {
        let advances = self.advances(role, text);
        let mut lines = Vec::new();
        let (mut start, mut used, mut space) = (0, 0, None);
        for (i, c) in text.char_indices() {
            if c == '\n' {
                lines.push((start, i));
                (start, used, space) = (i + 1, 0, None);
                continue;
            }
            let w = advances[i];
            if used + w > width && i > start && c != ' ' {
                let at = space.filter(|s| *s > start).unwrap_or(i);
                lines.push((start, at));
                start = at;
                used = advances[start..i].iter().sum();
                space = None;
            }
            used += w;
            if c == ' ' {
                space = Some(i + 1);
            }
        }
        lines.push((start, text.len()));
        lines
    }

    /// Draws one line inside `r`, centred vertically, cut with an ellipsis
    /// when it does not fit.
    pub fn draw_text(&mut self, t: &mut dyn Target, role: TextRole, text: &str, r: Rect, align: Align, color: Rgb) {
        self.draw_in(t, role, text, r, align, color, false);
    }

    /// The same, in the fonts of the frame theme.
    pub fn draw_frame_text(&mut self, t: &mut dyn Target, role: TextRole, text: &str, r: Rect, align: Align, color: Rgb) {
        self.draw_in(t, role, text, r, align, color, true);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_in(&mut self, t: &mut dyn Target, role: TextRole, text: &str, r: Rect, align: Align, color: Rgb, frame: bool) {
        let font = self.font(role, frame);
        let m = self.text.metrics(font);
        let old = t.clip();
        // the font found may be taller than the line the theme asked for: its
        // descenders still show
        let over = (m.height - (r[3] - r[1]) + 1).max(0) / 2;
        let clip = intersect(old, [r[0], r[1] - over, r[2], r[3] + over]);
        if is_empty(r) || is_empty(clip) || text.is_empty() {
            return;
        }
        let room = r[2] - r[0];
        let adv = self.advances_in(role, text, frame);
        let mut width: i32 = adv.iter().sum();
        let mut cut = String::new();
        if width > room {
            let dots = self.advances_in(role, "…", frame).iter().sum::<i32>();
            width = 0;
            for (i, c) in text.char_indices() {
                if width + adv[i] + dots > room {
                    break;
                }
                width += adv[i];
                cut.push(c);
            }
            cut.push('…');
            width += dots;
        }
        let shown = if cut.is_empty() { text } else { &cut };
        let x = match align {
            Align::Start | Align::Stretch => r[0],
            Align::Centre => r[0] + (room - width) / 2,
            Align::End => r[2] - width,
        };
        let baseline = r[1] + (r[3] - r[1] - m.height + 1).div_euclid(2) + m.ascent;
        t.set_clip(clip);
        self.text.draw(t, font, x, baseline, Text::Utf8(shown), None, color);
        t.set_clip(old);
    }

    /// Paints a part of the control theme, or the nearest one it has.
    pub fn part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) {
        paint_part(&*self.style, t, part, r, state);
    }

    /// Paints a part of the frame theme, with the background colours of the
    /// frame theme.
    pub fn frame_part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) {
        paint_part(&*self.frame, t, part, r, state);
    }

    /// Colour of the label of a part.
    pub fn label(&self, part: Part, state: State) -> Rgb {
        let (part, state) = resolve(&*self.style, part, state);
        rgb(self.style.label(part, state, self.style.default_colors()).color)
    }

    /// Where the content of a part goes in `r` (a pushed button may shift it).
    pub fn content(&self, part: Part, r: Rect, state: State) -> Rect {
        let (part, state) = resolve(&*self.style, part, state);
        self.style.content(part, r, state)
    }

    /// How far the theme moves the label or the icon of a part in this state.
    pub fn label_shift(&self, part: Part, r: Rect, state: State) -> (i32, i32) {
        let (part, state) = resolve(&*self.style, part, state);
        let (rest, now) = (self.style.content(part, r, state.without(State::PUSHED)), self.style.content(part, r, state));
        (now[0] - rest[0], now[1] - rest[1])
    }

    /// Draws the label of a part with its colour and emboss, shifted as much
    /// as the theme shifts the content in this state.
    #[allow(clippy::too_many_arguments)]
    pub fn label_text(&mut self, t: &mut dyn Target, role: TextRole, part: Part, state: State, text: &str, r: Rect, align: Align) {
        let (dx, dy) = self.label_shift(part, r, state);
        let (part, state) = resolve(&*self.style, part, state);
        let look = self.style.label(part, state, self.style.default_colors());
        let r = [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy];
        if let Some(light) = look.emboss {
            self.draw_text(t, role, text, [r[0] + 1, r[1] + 1, r[2] + 1, r[3] + 1], align, rgb(light));
        }
        self.draw_text(t, role, text, r, align, rgb(look.color));
    }
}

/// The part and state the theme really draws for a common part.
fn resolve(style: &dyn Style, part: Part, state: State) -> (Part, State) {
    match part {
        Part::Common(common) if !style.draws(common) => nearest(part, state).unwrap_or((part, state)),
        _ => (part, state),
    }
}

fn paint_part(style: &dyn Style, t: &mut dyn Target, part: Part, r: Rect, state: State) {
    let colors: &[ColorRef] = style.default_colors();
    let (part, state) = resolve(style, part, state);
    let drawn = style.draw(t, part, r, state, colors);
    debug_assert!(drawn == Drawn::Done || !matches!(part, Part::Common(c) if style.draws(c) && nearest(part, state).is_some()), "{}: {part:?} is in `draws` but was not drawn", style.name());
}
