// SPDX-License-Identifier: MPL-2.0

//! What every pass shares: the theme, the frame theme and the text engine.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_text::{FontId, FontMetrics, FontSpec, Smoothing, Text, TextEngine};

use crate::shape::{contains, inset, intersect, is_empty};
use crate::{CaptionShape, ColorRef, Drawn, Ink, InkStep, Part, Rect, Rgb, Scale, Size, State, Style, Target, TextRole, TextStyle, Value, Words, mid, nearest, rgb};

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

/// A press being shown (see [`Style::draw_ink`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct LiveInk {
    pub at: Option<(i32, i32)>,
    pub down: u32,
    pub up: Option<u32>,
    /// The part it moves over: the first one, of the node pressed, that takes it.
    pub area: Option<(Part, Rect)>,
    /// `None` until it is painted.
    pub step: Option<InkStep>,
}

/// How far something is painted outside its place, in display pixels.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Reach {
    /// Outside the rectangle of the node.
    pub out: i32,
    /// Outside the rectangle of the part.
    pub item: i32,
}

impl Reach {
    pub fn join(self, other: Reach) -> Reach {
        Reach { out: self.out.max(other.out), item: self.item.max(other.item) }
    }
}

/// The theme of the controls, the theme of the frame and the text engine.
///
/// Everything it answers is in display pixels, unless it says otherwise. A
/// component converts its own constants, and the measures the app gave it, with
/// [`Env::px`] and [`Env::stroke`]: each one once, before adding.
pub struct Env {
    /// Theme of the controls. Ask measures to [`Env::size`], not to it.
    pub style: Box<dyn Style>,
    /// Theme of the window frame.
    pub frame: Box<dyn Style>,
    scale: Scale,
    /// The press of the node being painted; `None` when it has none.
    pub(crate) ink: Cell<Option<LiveInk>>,
    /// Rectangle of the node being painted, and how far its parts went.
    watched: Cell<(Rect, Reach)>,
    text: Box<dyn TextEngine>,
    /// Lists used again, so that drawing a text asks no memory.
    spare: (Vec<i32>, String),
    /// Those of the controls, and then those of the frame.
    fonts: [Option<FontId>; 2 * TextRole::ALL.len()],
    /// Milliseconds, for animations.
    pub clock: u32,
    /// False when the user asked for less motion.
    pub motion: bool,
    /// The window is the active one.
    pub active: bool,
    /// While a window frame places its content: what it did with its buttons.
    /// `None` outside a frame. It is for [`crate::Widget::arrange`]: the tree
    /// does not know that a measure depends on it.
    pub joined_caption: Option<JoinedCaption>,
    /// What the components say by themselves, in the language of the app.
    pub words: Words,
    /// Size of the window, in display pixels, for what is arranged by it.
    pub window: (i32, i32),
}

/// What a window frame tells the content it places.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JoinedCaption {
    /// The window buttons are over the first row of the content (a unified
    /// title bar).
    pub joined: bool,
    /// There is a minimize button.
    pub minimize: bool,
    /// There is a maximize or restore button.
    pub maximize: bool,
    /// The window is maximized.
    pub maximized: bool,
}

impl Env {
    /// The controls and the frame may use different themes.
    pub fn new(style: Box<dyn Style>, frame: Box<dyn Style>, text: Box<dyn TextEngine>) -> Env {
        Env { style, frame, scale: Scale::ONE, ink: Cell::new(None), watched: Cell::default(), text, spare: Default::default(), fonts: [None; 2 * TextRole::ALL.len()], clock: 0, motion: true, active: true, joined_caption: None, words: Words::default(), window: (0, 0) }
    }

    /// Replaces both themes; fonts are opened again when used.
    pub fn set_styles(&mut self, style: Box<dyn Style>, frame: Box<dyn Style>) {
        self.close_fonts();
        self.style = style;
        self.frame = frame;
        self.style.set_scale(self.scale);
        self.frame.set_scale(self.scale);
    }

    fn close_fonts(&mut self) {
        for font in self.fonts.iter_mut().filter_map(Option::take) {
            self.text.close(font);
        }
    }

    /// Display pixels per logical pixel.
    pub fn scale(&self) -> Scale {
        self.scale
    }

    pub(crate) fn set_scale(&mut self, scale: Scale) {
        self.close_fonts();
        self.scale = scale;
        self.style.set_scale(scale);
        self.frame.set_scale(scale);
    }

    /// Changes a token of the control theme and of the frame theme; true when
    /// one of them has it.
    pub(crate) fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        self.close_fonts();
        let (style, frame) = (self.style.set_token(name, value), self.frame.set_token(name, value));
        style || frame
    }

    /// Logical pixels in display pixels: a size, a gap or a padding.
    pub fn px(&self, v: i32) -> i32 {
        self.scale.px(v)
    }

    /// The thickness of a line of `v` logical pixels: never less than 1.
    pub fn stroke(&self, v: i32) -> i32 {
        self.scale.stroke(v)
    }

    /// A measure of the control theme.
    pub fn size(&self, size: Size) -> i32 {
        self.scale.px(self.style.size(size))
    }

    /// Shape of the caption of the frame theme.
    pub fn caption(&self) -> CaptionShape {
        self.frame.caption().scaled(self.scale)
    }

    /// Natural size of a part, when the theme has one.
    pub fn preferred(&self, part: Part) -> Option<(i32, i32)> {
        self.style.preferred(part).map(|(w, h)| (self.scale.px(w), self.scale.px(h)))
    }

    fn look(&self, role: TextRole, frame: bool) -> TextStyle {
        if frame { self.frame.text(role) } else { self.style.text(role) }
    }

    fn font(&mut self, role: TextRole, frame: bool) -> FontId {
        let slot = role as usize + if frame { TextRole::ALL.len() } else { 0 };
        if let Some(font) = self.fonts[slot] {
            return font;
        }
        let look = self.look(role, frame);
        // the engine receives the whole preference list, separated by commas
        let faces = look.faces.join(",");
        let font = self.text.open(&FontSpec {
            face: Text::Utf8(&faces),
            height64: -self.scale.px64(look.size),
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

    /// How far a component may paint outside its rectangle.
    pub fn spill(&self) -> i32 {
        self.scale.px(self.style.spill().max(self.frame.spill()))
    }

    /// Starts to note how far the parts of a node go.
    pub(crate) fn watch(&self, r: Rect) {
        self.watched.set((r, Reach::default()));
    }

    /// How far they went since [`Env::watch`].
    pub(crate) fn reach(&self) -> Reach {
        self.watched.get().1
    }

    /// A part is painted in `r`, inside `clip`.
    pub(crate) fn note_reach(&self, style: &dyn Style, part: Part, r: Rect, clip: Rect) {
        let item = self.scale.px(style.reach(part));
        let a = intersect(inset(r, -item), clip);
        if !is_empty(a) {
            let (node, seen) = self.watched.get();
            let out = (node[0] - a[0]).max(node[1] - a[1]).max(a[2] - node[2]).max(a[3] - node[3]).max(0);
            self.watched.set((node, seen.join(Reach { out, item })));
        }
    }

    /// A component paints by itself, with no part of the theme, up to the edges
    /// of `r`.
    pub(crate) fn note_extent(&self, r: Rect, clip: Rect) {
        let a = intersect(r, clip);
        if !is_empty(a) {
            let (node, seen) = self.watched.get();
            let out = (node[0] - a[0]).max(node[1] - a[1]).max(a[2] - node[2]).max(a[3] - node[3]).max(0);
            self.watched.set((node, seen.join(Reach { out, item: 0 })));
        }
    }

    /// Measures of the font of a role.
    pub fn metrics(&mut self, role: TextRole) -> FontMetrics {
        let font = self.font(role, false);
        self.text.metrics(font)
    }

    /// Advance of each byte of `text`, in 1/64 of a pixel; bytes inside a
    /// character get 0. The list goes back to `spare` when it is only for a
    /// moment.
    fn advances(&mut self, role: TextRole, text: &str, frame: bool) -> Vec<i32> {
        let font = self.font(role, frame);
        let mut out = core::mem::take(&mut self.spare.0);
        out.clear();
        out.resize(text.len(), 0);
        self.text.advances(font, Text::Utf8(text), &mut out);
        out
    }

    /// Where each byte of a line starts, from its left, and where the line
    /// ends: one more than the bytes of `text`. It is where [`Env::draw_text`]
    /// puts them, so a caret or a selection drawn from it fits the letters.
    pub fn edges(&mut self, role: TextRole, text: &str) -> Vec<i32> {
        let mut at = 0;
        let mut out = Vec::with_capacity(text.len() + 1);
        let advances = self.advances(role, text, false);
        for x in &advances {
            out.push(nearest64(at));
            at += *x;
        }
        out.push(nearest64(at));
        self.spare.0 = advances;
        out
    }

    /// Width of a line of text, rounded up.
    pub fn width(&mut self, role: TextRole, text: &str) -> i32 {
        self.width_in(role, text, false)
    }

    /// Width in the fonts of the frame theme.
    pub fn frame_width(&mut self, role: TextRole, text: &str) -> i32 {
        self.width_in(role, text, true)
    }

    fn width_in(&mut self, role: TextRole, text: &str, frame: bool) -> i32 {
        let advances = self.advances(role, text, frame);
        let width = width64(&advances);
        self.spare.0 = advances;
        width
    }

    /// Where the baseline of one line in `r` goes: the capitals are in the
    /// middle of it. What sits beside a label (the box of a check box, a caret,
    /// a selection) takes its place from here and not from the line height.
    ///
    /// The capitals and not the line box, because the share of a font above and
    /// below them changes between fonts, and even between builds of one font.
    pub fn baseline(&mut self, role: TextRole, r: Rect) -> i32 {
        self.baseline_in(role, r, false)
    }

    fn baseline_in(&mut self, role: TextRole, r: Rect, frame: bool) -> i32 {
        let font = self.font(role, frame);
        // to the nearest; a tie goes up
        ((r[1] + r[3]) * 32 + self.text.metrics(font).cap64 / 2 + 31) >> 6
    }

    /// Top and bottom of the letters of one line in `r`, ascent and descent
    /// included: the height of a caret and of a selection.
    pub fn letters(&mut self, role: TextRole, r: Rect) -> (i32, i32) {
        let (base, m) = (self.baseline(role, r), self.metrics(role));
        (base - m.ascent, base + m.descent)
    }

    /// Line height of a role.
    pub fn line(&self, role: TextRole) -> i32 {
        self.scale.px(self.style.text(role).line)
    }

    /// Height of what holds one line of text: the measure of the theme, or the
    /// line when the letters are larger than it was made for.
    pub fn row(&self, size: Size, role: TextRole) -> i32 {
        self.size(size).max(self.line(role))
    }

    /// Breaks `text` in lines of at most `width` pixels, at spaces and at the
    /// line breaks it already has. A word wider than a line is broken too. The
    /// lines are byte ranges without the line break; the space where a line was
    /// broken stays at its end, and may hang past the edge.
    pub fn wrap(&mut self, role: TextRole, text: &str, width: i32) -> Vec<(usize, usize)> {
        let advances = self.advances(role, text, false);
        let width = width.saturating_mul(64);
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
        self.spare.0 = advances;
        lines
    }

    /// Draws one line inside `r`, its capitals centred vertically, cut with an ellipsis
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
        let baseline = self.baseline_in(role, r, frame);
        // accents and descenders may leave a tight rectangle, and still show
        let clip = intersect(old, [r[0], r[1].min(baseline - m.ascent), r[2], r[3].max(baseline + m.descent)]);
        if is_empty(r) || is_empty(clip) || text.is_empty() {
            return;
        }
        let room = r[2] - r[0];
        let adv = self.advances(role, text, frame);
        let mut width = width64(&adv);
        let mut cut = core::mem::take(&mut self.spare.1);
        cut.clear();
        if width > room {
            let mut dots = [0; "…".len()];
            self.text.advances(font, Text::Utf8("…"), &mut dots);
            let mut used = dots.iter().sum::<i32>();
            for (i, c) in text.char_indices() {
                if used + adv[i] > room * 64 {
                    break;
                }
                used += adv[i];
                cut.push(c);
            }
            cut.push('…');
            width = (used + 63) >> 6;
        }
        let shown = if cut.is_empty() { text } else { &cut };
        let x = match align {
            Align::Start | Align::Stretch => r[0],
            Align::Centre => mid(r[0], r[2], width),
            Align::End => r[2] - width,
        };
        t.set_clip(clip);
        self.text.draw(t, font, x, baseline, Text::Utf8(shown), None, color);
        t.set_clip(old);
        self.spare = (adv, cut);
    }

    /// Paints a part of the control theme, or the nearest one it has.
    pub fn part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) {
        self.note_reach(&*self.style, resolve(&*self.style, part, state).0, r, t.clip());
        if let Some(mut ink) = self.ink.get() {
            let (own, at) = resolve(&*self.style, part, state);
            let here = match ink.area {
                Some((part, area)) => area == r && same_kind(part, own),
                // from the keyboard it goes to the item with the focus
                None => ink.at.map_or(at.has(State::FOCUSED), |(x, y)| contains(intersect(r, t.clip()), x, y)) && self.style.takes_ink(own, at),
            };
            if here {
                let show = Ink { at: ink.at, age: self.clock.wrapping_sub(ink.down), left: ink.up.map(|up| self.clock.wrapping_sub(up)) };
                ink.area = Some((own, r));
                ink.step = Some(self.style.draw_ink(t, own, r, at, &show));
                self.ink.set(Some(ink));
                return;
            }
        }
        paint_part(&*self.style, t, part, r, state);
    }

    /// Paints a part of the frame theme, with the background colours of the
    /// frame theme.
    pub fn frame_part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) {
        self.note_reach(&*self.frame, resolve(&*self.frame, part, state).0, r, t.clip());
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
            let d = self.scale.stroke(1);
            self.draw_text(t, role, text, [r[0] + d, r[1] + d, r[2] + d, r[3] + d], align, rgb(light));
        }
        self.draw_text(t, role, text, r, align, rgb(look.color));
    }
}

/// The same part, whatever its value or position.
fn same_kind(a: Part, b: Part) -> bool {
    use core::mem::discriminant;
    match (a, b) {
        (Part::Common(a), Part::Common(b)) => discriminant(&a) == discriminant(&b),
        _ => discriminant(&a) == discriminant(&b),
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

/// 1/64 of a pixel to the nearest pixel, as the text engine places glyphs.
const fn nearest64(v: i32) -> i32 {
    (v + 32) >> 6
}

fn width64(advances: &[i32]) -> i32 {
    (advances.iter().sum::<i32>() + 63) >> 6
}
