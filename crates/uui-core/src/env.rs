// SPDX-License-Identifier: MPL-2.0

//! What every pass shares: the theme, the frame theme and the text engine.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use uui_text::{FontId, FontMetrics, FontSpec, Smoothing, Text, TextEngine};

use crate::shape::{contains, inset, intersect, is_empty};
use crate::motion::{NodeMotion, same_kind};
use crate::{Animation, CaptionShape, ColorRef, Drawn, Fade, Ink, InkStep, Moving, NodeId, Part, Rect, Rgb, Scale, Size, State, Style, Target, TextRole, TextStyle, Token, Value, Words, ONE, between, mid, nearest, rgb};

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

/// Most presses shown at a time.
pub(crate) const INKS: usize = 6;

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
    /// Where its node was before the layout.
    pub place: Rect,
}

impl LiveInk {
    /// What was pressed is `by` pixels away.
    pub fn follow(&mut self, by: (i32, i32)) {
        self.at = self.at.map(|(x, y)| (x + by.0, y + by.1));
    }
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
    /// Those of the node being painted, the oldest first.
    pub(crate) inks: RefCell<Vec<LiveInk>>,
    /// Rectangle of the node being painted, and how far its parts went.
    watched: Cell<(Rect, Reach)>,
    text: Box<dyn TextEngine>,
    /// Lists used again, so that drawing a text asks no memory.
    spare: (Vec<i32>, String),
    /// Those of the controls, and then those of the frame.
    fonts: [Option<FontId>; 2 * TextRole::ALL.len()],
    /// Those of a text on its way from the size of a role to that of another, with
    /// the role it has the face of and the height in pixels.
    between: Vec<(TextRole, i32, FontId)>,
    /// Milliseconds, for animations.
    pub clock: u32,
    /// The system wants things to move ([`crate::Ui::set_system_motion`]).
    pub(crate) system_motion: bool,
    /// The clock was given once: a host that never does sees everything at its
    /// end.
    pub(crate) ticked: bool,
    /// The machine cannot show a movement ([`crate::Ui::hurry`]).
    pub(crate) hurried: bool,
    /// Number of the frame.
    pub(crate) frames: u32,
    /// What moves in the node being painted, or that handles an event.
    pub(crate) motion: RefCell<Option<Box<NodeMotion>>>,
    /// While a node is painted: its corner, and whether what is in it may be
    /// there for the first time.
    pub(crate) painting: Cell<Option<((i32, i32), bool)>>,
    /// The last parts painted there that are on their way, for their labels: a row and
    /// the mark in it.
    faded: Cell<[Option<(Part, Fade)>; 2]>,
    /// Nodes with something on its way.
    pub(crate) moving: RefCell<Vec<NodeId>>,
    /// What stands still is only looked for ([`crate::still`]): nothing that moves changes.
    pub(crate) probing: Cell<bool>,
    /// What the node being painted scrolls has these ([`Target::anchored`]).
    pub(crate) anchored: Cell<u8>,
    /// The container of a layer that grows: where it will be, where it is, and
    /// the clip around it.
    pub(crate) grown: Cell<Option<(Rect, Rect, Rect)>>,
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
        Env { style, frame, scale: Scale::ONE, inks: RefCell::default(), watched: Cell::default(), text, spare: Default::default(), fonts: [None; 2 * TextRole::ALL.len()], between: Vec::new(), clock: 0, system_motion: true, ticked: false, hurried: false, frames: 1, motion: RefCell::default(), painting: Cell::default(), faded: Cell::default(), moving: RefCell::default(), probing: Cell::default(), anchored: Cell::default(), grown: Cell::default(), active: true, joined_caption: None, words: Words::default(), window: (0, 0) }
    }

    /// Replaces both themes; fonts are opened again when used.
    /// What the app or the user said of movement stays, where the new ones say
    /// nothing.
    pub fn set_styles(&mut self, style: Box<dyn Style>, frame: Box<dyn Style>) {
        self.close_fonts();
        let old = [core::mem::replace(&mut self.style, style), core::mem::replace(&mut self.frame, frame)];
        self.style.tuning_mut().keep_motion(old[0].tuning());
        self.frame.tuning_mut().keep_motion(old[1].tuning());
        self.style.set_scale(self.scale);
        self.frame.set_scale(self.scale);
    }

    fn close_fonts(&mut self) {
        for font in self.fonts.iter_mut().filter_map(Option::take).chain(self.between.drain(..).map(|f| f.2)) {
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

    /// Whether a sort of movement moves: as the app or the user said of it, or
    /// of all, or as the system says (`uui.motion.*`, `uui.motion`). What a
    /// component moves with [`crate::Paint::share`] and the like asks it by
    /// itself.
    pub fn moves(&self, animation: Animation) -> bool {
        self.style.tuning().moves(animation, self.system_motion)
    }

    /// The setting of all, which the system decides when it is auto.
    pub fn motion(&self) -> crate::Motion {
        self.style.tuning().motion(Token::Motion)
    }

    /// Where a value that this component moves is now, by the key it gave to
    /// [`crate::Paint::share`] and the like: for an event, or for what it tells
    /// assistive technology. `None` when it was never asked, or does not move
    /// in this theme.
    pub fn moved(&self, key: u8) -> Option<i32> {
        self.motion.borrow().as_ref().and_then(|m| m.now(self, key))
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
        let font = self.open_font(&look, self.scale.px64(look.size));
        self.fonts[slot] = Some(font);
        font
    }

    /// The font of a role in another height, whole pixels: as many sizes as can be told apart.
    fn font_between(&mut self, role: TextRole, height: i32) -> FontId {
        if let Some(f) = self.between.iter().find(|f| (f.0, f.1) == (role, height)) {
            return f.2;
        }
        if self.between.len() == Env::BETWEEN {
            let old = self.between.remove(0).2;
            self.text.close(old);
        }
        let look = self.look(role, false);
        let font = self.open_font(&look, height * 64);
        self.between.push((role, height, font));
        font
    }

    /// Most sizes kept for [`Env::draw_between`].
    const BETWEEN: usize = 16;

    fn open_font(&mut self, look: &TextStyle, height64: i32) -> FontId {
        // the engine receives the whole preference list, separated by commas
        let faces = look.faces.join(",");
        self.text.open(&FontSpec {
            face: Text::Utf8(&faces),
            height64: -height64,
            weight: look.weight,
            italic: false,
            underline: false,
            strike: false,
            fixed_pitch: false,
            smoothing: if look.smooth { Smoothing::Gray } else { Smoothing::Mono },
        })
    }

    /// How far a component may paint outside its rectangle.
    pub fn spill(&self) -> i32 {
        self.scale.px(self.style.spill().max(self.frame.spill()))
    }

    /// Starts to note how far the parts of a node go.
    pub(crate) fn watch(&self, r: Rect) {
        self.faded.set([None; 2]);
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
        self.advances_of(font, text)
    }

    fn advances_of(&mut self, font: FontId, text: &str) -> Vec<i32> {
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
        let baseline = self.baseline_in(role, r, frame);
        self.draw_font(t, font, baseline, text, r, align, color);
    }

    /// Draws a label on its way from one place and role to another, `share` of it, both at the
    /// start of their rectangles: its size goes in whole pixels, and its place with it. At the ends it is
    /// [`Env::draw_text`].
    pub fn draw_between(&mut self, t: &mut dyn Target, from: (TextRole, Rect), to: (TextRole, Rect), share: i32, text: &str, color: Rgb) {
        if share <= 0 || share >= ONE {
            let (role, r) = if share <= 0 { from } else { to };
            return self.draw_text(t, role, text, r, Align::Start, color);
        }
        let height = |env: &Env, role| env.scale.px64(env.look(role, false).size);
        let height = (between(height(self, from.0), height(self, to.0), share) + 32) >> 6;
        let baseline = between(self.baseline(from.0, from.1), self.baseline(to.0, to.1), share);
        let r = core::array::from_fn(|i| between(from.1[i], to.1[i], share));
        let font = self.font_between(if share < ONE / 2 { from.0 } else { to.0 }, height.max(1));
        self.draw_font(t, font, baseline, text, r, Align::Start, color);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_font(&mut self, t: &mut dyn Target, font: FontId, baseline: i32, text: &str, r: Rect, align: Align, color: Rgb) {
        let m = self.text.metrics(font);
        let old = t.clip();
        // accents and descenders may leave a tight rectangle, and still show
        let clip = intersect(old, [r[0], r[1].min(baseline - m.ascent), r[2], r[3].max(baseline + m.descent)]);
        if is_empty(r) || is_empty(clip) || text.is_empty() {
            return;
        }
        let room = r[2] - r[0];
        let adv = self.advances_of(font, text);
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

    /// Paints a part of the control theme, or the nearest one it has. One whose
    /// state changed goes to the new look little by little, as the theme says.
    pub fn part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) {
        if let Some((_, r, old)) = self.grows(t, r) {
            paint_part(&*self.style, t, part, r, state);
            return t.set_clip(old);
        }
        self.note_reach(&*self.style, resolve(&*self.style, part, state).0, r, t.clip());
        let (own, at) = resolve(&*self.style, part, state);
        let fade = self.fade_of(own, r, at, false);
        let mut inks = self.inks.borrow_mut();
        if !inks.is_empty() {
            let mut show = [Ink { at: None, age: 0, left: None }; INKS];
            let mut n = 0;
            for ink in inks.iter_mut() {
                let here = match ink.area {
                    // it may have another size than when it was pressed
                    Some((part, area)) => area[..2] == r[..2] && same_kind(part, own),
                    // from the keyboard it goes to the item with the focus
                    None => ink.at.map_or(at.has(State::FOCUSED), |(x, y)| contains(intersect(r, t.clip()), x, y)) && self.style.takes_ink(own, at),
                };
                if here {
                    let one = Ink { at: ink.at, age: self.clock.wrapping_sub(ink.down), left: ink.up.map(|up| self.clock.wrapping_sub(up)) };
                    let step = self.style.ink_step(own, r, &one);
                    (ink.area, ink.step) = (Some((own, r)), Some(step));
                    // the last frame is the one that stays: exactly what the part is without it
                    if step != InkStep::Done {
                        show[n] = one;
                        n += 1;
                    }
                }
            }
            if n > 0 {
                return self.style.draw_moving(t, own, r, &Moving { fade, inks: &show[..n] });
            }
        }
        drop(inks);
        if !fade.is_rest() {
            return self.style.draw_moving(t, own, r, &Moving { fade, inks: &[] });
        }
        paint_part(&*self.style, t, part, r, state);
    }

    /// The container of a layer that grows is painted where it is now. The
    /// answer has the clip to put back.
    fn grows(&self, t: &mut dyn Target, r: Rect) -> Option<(Rect, Rect, Rect)> {
        let (whole, now, around) = self.grown.get().filter(|g| g.0 == r)?;
        let old = t.clip();
        t.set_clip(around);
        Some((whole, now, old))
    }

    /// How far the state of a part has come, which its label asks next.
    fn fade_of(&self, part: Part, r: Rect, state: State, frame: bool) -> Fade {
        let fade = self.fade(part, r, state, frame);
        let [a, b] = self.faded.get();
        let other = |f: &(Part, Fade)| !same_kind(f.0, part);
        if !fade.is_rest() {
            self.faded.set([Some((part, fade)), a.filter(other).or(b.filter(other))]);
        } else if a.is_some() || b.is_some() {
            self.faded.set([a.filter(other), b.filter(other)]);
        }
        fade
    }

    /// A part that the theme draws in place of an icon; false when it does not.
    pub(crate) fn own_part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) -> bool {
        let style = &*self.style;
        if matches!(part, Part::Common(c) if !style.draws(c)) {
            return false;
        }
        let fade = self.fade_of(part, r, state, false);
        let drawn = if fade.is_rest() {
            style.draw(t, part, r, state, style.default_colors()) == Drawn::Done
        } else {
            // it said how it moves
            style.draw_moving(t, part, r, &Moving { fade, inks: &[] });
            true
        };
        if drawn {
            self.note_reach(style, part, r, t.clip());
        }
        drawn
    }

    /// The label of a part, on its way when the part is.
    fn look_of(&self, part: Part, state: State) -> (crate::Label, bool) {
        let (part, state) = resolve(&*self.style, part, state);
        let colors = self.style.default_colors();
        match self.faded.get().into_iter().flatten().find(|f| same_kind(f.0, part)).map(|f| f.1.to(state)).filter(|f| !f.is_rest()) {
            Some(fade) => (self.style.label_moving(part, &fade, colors), true),
            None => (self.style.label(part, state, colors), false),
        }
    }

    /// Paints a part of the frame theme, with the background colours of the
    /// frame theme.
    pub fn frame_part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) {
        if let Some((_, r, old)) = self.grows(t, r) {
            paint_part(&*self.frame, t, part, r, state);
            return t.set_clip(old);
        }
        let (own, at) = resolve(&*self.frame, part, state);
        self.note_reach(&*self.frame, own, r, t.clip());
        let fade = self.fade(own, r, at, true);
        if !fade.is_rest() {
            return self.frame.draw_moving(t, own, r, &Moving { fade, inks: &[] });
        }
        paint_part(&*self.frame, t, part, r, state);
    }

    /// Colour of the label of a part. Right after the part was painted, and
    /// while its state is on its way, so is the colour: use it for what is
    /// inside the rectangle of the part, which is what is painted again.
    pub fn label(&self, part: Part, state: State) -> Rgb {
        rgb(self.look_of(part, state).0.color)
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
        let (look, moves) = self.look_of(part, state);
        let r = [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy];
        if moves {
            let (top, bottom) = self.letters(role, r);
            self.note_label([r[0], r[1].min(top), r[2], r[3].max(bottom)]);
        }
        if let Some(light) = look.emboss {
            let d = self.scale.stroke(1);
            self.draw_text(t, role, text, [r[0] + d, r[1] + d, r[2] + d, r[3] + d], align, rgb(light));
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

/// 1/64 of a pixel to the nearest pixel, as the text engine places glyphs.
const fn nearest64(v: i32) -> i32 {
    (v + 32) >> 6
}

fn width64(advances: &[i32]) -> i32 {
    (advances.iter().sum::<i32>() + 63) >> 6
}
