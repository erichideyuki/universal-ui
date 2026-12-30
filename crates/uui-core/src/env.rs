// SPDX-License-Identifier: MPL-2.0

//! What every pass shares: the theme, the frame theme and the text engine.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use uui_bidi::Direction;
use uui_text::{FontId, FontMetrics, FontSpec, Smoothing, Text, TextEngine};

use crate::line::{LineMap, Resolved, Run};
use crate::shape::{contains, inset, intersect, is_empty};
use crate::motion::{NodeMotion, same_kind};
use crate::{Animation, ButtonMeasures, ButtonSize, CaptionShape, ChipMeasures, FabMeasures, FabMenuMeasures, FabSize, GroupMeasures, SplitMeasures, IconButtonMeasures, RowMeasures, IconButtonWidth, ColorRef, Drawn, Fade, Ink, InkStep, Moving, NodeId, Part, Rect, Rgb, Scale, Size, State, Style, Target, TextRole, TextStyle, Token, Value, Words, ONE, between, mid, nearest, rgb, upright};

/// Horizontal alignment. The start is the side the window reads from, whatever the
/// direction of the text: the right one from right to left.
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

/// Most fonts of [`Face`] kept open.
const FACES: usize = 32;

/// A font of the app, apart from the roles of the theme: for a list that shows each font in its own letters, or a style
/// as it looks ([`Env::draw_face`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Face<'a> {
    /// Names of fonts, separated by commas, the preferred one first.
    pub faces: &'a str,
    /// Size of the letters, in logical pixels.
    pub size: i32,
    /// 400 is the usual one, 700 is bold.
    pub weight: u16,
    /// Slanted letters.
    pub italic: bool,
}

/// A font of a [`Face`] that is open.
struct OpenFace {
    faces: String,
    size: i32,
    weight: u16,
    italic: bool,
    font: FontId,
}

/// How many paragraphs that are not plain are kept: a layout measures the texts of a row more than once.
const KEPT: usize = 8;

/// A text that is not plain, broken in lines.
struct Wrapped {
    text: String,
    /// The direction it was given, that of the window, the font and the width.
    how: (Direction, bool, FontId, i32),
    lines: Vec<(usize, usize)>,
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
    /// Theme of the controls. Ask measures to [`Env::size`], not to it, and
    /// change it with [`Env::set_styles`].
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
    /// What the theme answered: its sizes, and then the lines of its roles, in display pixels. They are asked again
    /// and again, and stay until the theme, a token or the scale changes ([`Env::close_fonts`]).
    measures: [Cell<i32>; Env::MEASURES],
    /// Lists used again, so that drawing a text asks no memory.
    spare: (Vec<i32>, String),
    /// The last texts that are not drawn as they are written; none until there is one.
    #[allow(clippy::vec_box)] // each text takes one out and puts it back
    resolved: Vec<Box<Resolved>>,
    /// The last text of several paragraphs broken in lines that is not plain.
    wrapped: Option<Box<Wrapped>>,
    /// How many were worked out.
    resolves: u32,
    /// The window goes from right to left ([`crate::Ui::set_direction`]).
    pub(crate) rtl: bool,
    /// Those of the controls, and then those of the frame.
    fonts: [Option<FontId>; 2 * TextRole::ALL.len()],
    /// Those of a text on its way from the size of a role to that of another, with
    /// the role it has the face of and the height in pixels.
    between: Vec<(TextRole, i32, FontId)>,
    /// Those of [`Face`], the one used last at the end.
    faces: Vec<OpenFace>,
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
    /// There is one in it, which is seldom.
    fading: Cell<bool>,
    /// Nodes with something on its way.
    pub(crate) moving: RefCell<Vec<NodeId>>,
    /// What stands still is only looked for ([`crate::still`]): nothing that moves changes.
    pub(crate) probing: Cell<bool>,
    /// The same for its colours: what scrolls is drawn too.
    pub(crate) sampling: Cell<bool>,
    /// The mark that is being painted is one of several, and goes nowhere.
    pub(crate) stands: Cell<bool>,
    /// What is painted is of this group ([`crate::Paint::apart`]).
    pub(crate) group: Cell<u8>,
    /// A place in the part that is being painted that takes its own presses.
    pub(crate) aside: Cell<Option<Rect>>,
    /// The focus is going to the one before.
    pub(crate) back: Cell<bool>,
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
    const MEASURES: usize = Size::ALL.len() + TextRole::ALL.len();
    const UNKNOWN: i32 = i32::MIN;

    /// One of [`Env::measures`].
    #[inline]
    fn measure(&self, at: usize) -> i32 {
        match self.measures[at].get() {
            Env::UNKNOWN => self.ask(at),
            known => {
                debug_assert_eq!(known, self.told(at), "the theme was changed without `Env::set_styles` or `Env::set_token`");
                known
            }
        }
    }

    /// Asks the theme for it, and keeps it.
    #[cold]
    #[inline(never)]
    fn ask(&self, at: usize) -> i32 {
        let v = self.told(at);
        self.measures[at].set(v);
        v
    }

    /// What the theme answers now.
    fn told(&self, at: usize) -> i32 {
        self.scale.px(match Size::ALL.get(at) {
            Some(size) => self.style.size(*size),
            None => self.style.text(TextRole::ALL[at - Size::ALL.len()]).line,
        })
    }

    /// The controls and the frame may use different themes.
    pub fn new(style: Box<dyn Style>, frame: Box<dyn Style>, text: Box<dyn TextEngine>) -> Env {
        Env { style, frame, scale: Scale::ONE, measures: [const { Cell::new(Env::UNKNOWN) }; Env::MEASURES], inks: RefCell::default(), watched: Cell::default(), text, spare: Default::default(), resolved: Vec::new(), wrapped: None, resolves: 0, rtl: false, fonts: [None; 2 * TextRole::ALL.len()], between: Vec::new(), faces: Vec::new(), clock: 0, system_motion: true, ticked: false, hurried: false, frames: 1, motion: RefCell::default(), painting: Cell::default(), faded: Cell::default(), fading: Cell::default(), moving: RefCell::default(), probing: Cell::default(), sampling: Cell::default(), stands: Cell::default(), group: Cell::default(), aside: Cell::default(), back: Cell::default(), anchored: Cell::default(), grown: Cell::default(), active: true, joined_caption: None, words: Words::default(), window: (0, 0) }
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

    /// The same names are of other fonts now: they are opened again as they are needed.
    pub(crate) fn reopen_fonts(&mut self) {
        self.close_fonts();
    }

    /// The theme changes: nothing that it answered stays.
    fn close_fonts(&mut self) {
        self.measures.iter().for_each(|m| m.set(Env::UNKNOWN));
        for font in self.fonts.iter_mut().filter_map(Option::take).chain(self.between.drain(..).map(|f| f.2)).chain(self.faces.drain(..).map(|f| f.font)) {
            self.text.close(font);
        }
        self.forget_advances();
    }

    /// The number of a font that was closed may be given to another.
    fn forget_advances(&mut self) {
        self.resolved.iter_mut().for_each(|r| r.font = None);
        self.wrapped = None;
    }

    /// The window goes from right to left. What a component sees does not
    /// change with it: small x is always the start.
    pub fn is_rtl(&self) -> bool {
        self.rtl
    }

    /// How many texts with letters from right to left had their order worked out until
    /// now: a measure of what they cost.
    pub fn resolves(&self) -> u32 {
        self.resolves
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
        self.measure(size as usize)
    }

    /// Measures of a button of a size, or of the one the theme takes as its own.
    pub fn button(&self, size: Option<ButtonSize>) -> ButtonMeasures {
        let m = self.style.button(size);
        ButtonMeasures { height: self.scale.px(m.height), pad: self.scale.px(m.pad), icon: self.scale.px(m.icon), gap: self.scale.px(m.gap), text: m.text }
    }

    /// The same for an icon button.
    pub fn icon_button(&self, size: Option<ButtonSize>, width: IconButtonWidth) -> IconButtonMeasures {
        let m = self.style.icon_button(size, width);
        IconButtonMeasures { height: self.scale.px(m.height), width: self.scale.px(m.width), icon: self.scale.px(m.icon) }
    }

    /// Measures of what is in a row of a list; the row itself is in [`Env::size`].
    pub fn row_parts(&self) -> RowMeasures {
        let (m, px) = (self.style.row(), |v| self.scale.px(v));
        RowMeasures { icon: px(m.icon), picture: px(m.picture), gap: px(m.gap), apart: m.apart.map(px), line: m.line.map(px) }
    }

    /// In [`crate::Event::Focus`], whether it came from what is after, with Shift+Tab: for a component with
    /// several places for the keyboard, that then starts at the last one.
    pub fn comes_back(&self) -> bool {
        self.back.get()
    }

    /// Measures of a chip.
    pub fn chip(&self) -> ChipMeasures {
        let (m, px) = (self.style.chip(), |v| self.scale.px(v));
        ChipMeasures { height: px(m.height), pad: px(m.pad), pad_input: px(m.pad_input), pad_icon: px(m.pad_icon), pad_picture: px(m.pad_picture), gap: px(m.gap), icon: px(m.icon), picture: px(m.picture) }
    }

    /// Measures of the actions of a floating action button, in a theme that has them.
    pub fn fab_menu(&self) -> Option<FabMenuMeasures> {
        let (m, px) = (self.style.fab_menu()?, |v| self.scale.px(v));
        Some(FabMenuMeasures { close: px(m.close), close_icon: px(m.close_icon), space: px(m.space), item: px(m.item), gap: px(m.gap), pad: px(m.pad), icon: px(m.icon), icon_gap: px(m.icon_gap), text: m.text })
    }

    /// Measures of a group of buttons.
    pub fn group(&self, size: Option<ButtonSize>) -> GroupMeasures {
        let m = self.style.group(size);
        GroupMeasures { gap: self.scale.px(m.gap), grow: m.grow }
    }

    /// Measures of a split button.
    pub fn split(&self, size: Option<ButtonSize>) -> SplitMeasures {
        let (m, px) = (self.style.split(size), |v| self.scale.px(v));
        SplitMeasures { lead: m.lead.map(px), gap: px(m.gap), pad: px(m.pad), mark: px(m.mark), off: px(m.off) }
    }

    /// The same for a floating action button.
    pub fn fab(&self, size: FabSize) -> FabMeasures {
        let m = self.style.fab(size);
        FabMeasures { side: self.scale.px(m.side), icon: self.scale.px(m.icon), pad: self.scale.px(m.pad), gap: self.scale.px(m.gap), text: m.text }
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
            self.forget_advances();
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
        self.open_spec(&look.faces.join(","), height64, look.weight, false, look.smooth)
    }

    fn open_spec(&mut self, faces: &str, height64: i32, weight: u16, italic: bool, smooth: bool) -> FontId {
        self.text.open(&FontSpec {
            face: Text::Utf8(faces),
            height64: -height64,
            weight,
            italic,
            underline: false,
            strike: false,
            fixed_pitch: false,
            smoothing: if smooth { Smoothing::Gray } else { Smoothing::Mono },
        })
    }

    /// The font of a face, smoothed as the text of the theme is. It stays open until others push it out, or the theme or
    /// the scale changes.
    fn face_font(&mut self, face: &Face<'_>) -> FontId {
        let is = |f: &OpenFace| (f.size, f.weight, f.italic) == (face.size, face.weight, face.italic) && f.faces == face.faces;
        if let Some(at) = self.faces.iter().rposition(is) {
            let used = self.faces.remove(at);
            let font = used.font;
            self.faces.push(used);
            return font;
        }
        if self.faces.len() == FACES {
            let old = self.faces.remove(0).font;
            self.text.close(old);
            self.forget_advances();
        }
        let smooth = self.look(TextRole::Body, false).smooth;
        let font = self.open_spec(face.faces, self.scale.px64(face.size), face.weight, face.italic, smooth);
        self.faces.push(OpenFace { faces: face.faces.into(), size: face.size, weight: face.weight, italic: face.italic, font });
        font
    }

    /// Width of a line of text in a face of the app, rounded up.
    pub fn face_width<'a>(&mut self, face: &Face<'_>, text: impl Into<Run<'a>>) -> i32 {
        let font = self.face_font(face);
        self.width_of(font, &text.into())
    }

    /// Draws one line in a face of the app, as [`Env::draw_text`] does: its capitals centred vertically in `r`, cut with
    /// an ellipsis when it does not fit.
    pub fn draw_face<'a>(&mut self, t: &mut dyn Target, face: &Face<'_>, text: impl Into<Run<'a>>, r: Rect, align: Align, color: Rgb) {
        let font = self.face_font(face);
        let baseline = self.baseline_of(font, r);
        self.draw_font(t, font, baseline, &text.into(), r, align, color);
    }

    /// How far a component may paint outside its rectangle.
    pub fn spill(&self) -> i32 {
        self.scale.px(self.style.spill().max(self.frame.spill()))
    }

    /// Starts to note how far the parts of a node go.
    pub(crate) fn watch(&self, r: Rect) {
        if self.fading.replace(false) {
            self.faded.set([None; 2]);
        }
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
        // what is left of another text does not matter: `TextEngine::advances` writes all of it
        out.resize(text.len(), 0);
        if cfg!(debug_assertions) {
            out.fill(i32::MIN);
        }
        self.text.advances(font, Text::Utf8(text), &mut out);
        debug_assert!(!out.contains(&i32::MIN), "the text engine did not write every advance of {text:?}");
        out
    }

    /// The paragraph of a text that is not plain, with the advances in `font`. It is to be put back.
    fn resolve(&mut self, font: FontId, run: &Run<'_>) -> Box<Resolved> {
        let mut r = self.paragraph(run);
        if r.font != Some(font) {
            let advances = self.advances_of(font, r.paragraph.shown());
            r.advances.clear();
            r.advances.extend(r.paragraph.glyphs().iter().map(|g| advances[g.from as usize..g.to as usize].iter().sum::<i32>()));
            r.font = Some(font);
            self.spare.0 = advances;
        }
        r
    }

    fn paragraph(&mut self, run: &Run<'_>) -> Box<Resolved> {
        let (text, direction) = run.paragraph();
        if let Some(i) = self.resolved.iter().position(|r| r.is(text, direction, self.rtl)) {
            return self.resolved.remove(i);
        }
        if self.resolved.len() == KEPT {
            self.resolved.remove(0);
        }
        self.resolves = self.resolves.wrapping_add(1);
        Box::new(Resolved::new(text, direction, self.rtl))
    }

    /// The text is drawn from right to left: its first letter is of a script that is, or
    /// it was told so.
    pub fn is_text_rtl<'a>(&mut self, text: impl Into<Run<'a>>) -> bool {
        self.run_is_rtl(&text.into())
    }

    fn run_is_rtl(&mut self, run: &Run<'_>) -> bool {
        if run.is_plain() {
            return false;
        }
        let r = self.paragraph(run);
        let rtl = r.paragraph.is_rtl();
        self.resolved.push(r);
        rtl
    }

    /// Where the characters of a line are, for a caret, a press and a
    /// selection: where [`Env::draw_text`] puts them. `room` is the width of the area of a
    /// [`Run::line`], for what hangs.
    pub fn line_map<'a>(&mut self, role: TextRole, text: impl Into<Run<'a>>, room: i32) -> LineMap {
        self.map_run(role, &text.into(), room)
    }

    fn map_run(&mut self, role: TextRole, run: &Run<'_>, room: i32) -> LineMap {
        let font = self.font(role, false);
        if run.is_plain() {
            let advances = self.advances_of(font, run.as_str());
            let map = LineMap::plain(run, &advances, room, self.rtl);
            self.spare.0 = advances;
            return map;
        }
        let mut r = self.resolve(font, run);
        let map = r.map(run, room);
        self.resolved.push(r);
        map
    }

    /// Width of a line of text, rounded up.
    pub fn width<'a>(&mut self, role: TextRole, text: impl Into<Run<'a>>) -> i32 {
        self.width_in(role, &text.into(), false)
    }

    /// Width in the fonts of the frame theme.
    pub fn frame_width<'a>(&mut self, role: TextRole, text: impl Into<Run<'a>>) -> i32 {
        self.width_in(role, &text.into(), true)
    }

    fn width_in(&mut self, role: TextRole, run: &Run<'_>, frame: bool) -> i32 {
        let font = self.font(role, frame);
        self.width_of(font, run)
    }

    fn width_of(&mut self, font: FontId, run: &Run<'_>) -> i32 {
        if run.is_plain() {
            let advances = self.advances_of(font, run.as_str());
            let width = width64(&advances);
            self.spare.0 = advances;
            return width;
        }
        let r = self.resolve(font, run);
        let width = up64(r.width64(r.glyphs(run)));
        self.resolved.push(r);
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
        self.baseline_of(font, r)
    }

    fn baseline_of(&mut self, font: FontId, r: Rect) -> i32 {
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
        self.measure(Size::ALL.len() + role as usize)
    }

    /// Height of what holds one line of text: the measure of the theme, or the
    /// line when the letters are larger than it was made for.
    pub fn row(&self, size: Size, role: TextRole) -> i32 {
        self.size(size).max(self.line(role))
    }

    /// Breaks `text` in lines of at most `width` pixels, at spaces and at the
    /// line breaks it already has. A word wider than a line is broken too. The
    /// lines are byte ranges without the line break; the space where a line was
    /// broken stays at its end, and may hang past the edge. Draw each with [`Run::line`].
    pub fn wrap<'a>(&mut self, role: TextRole, text: impl Into<Run<'a>>, width: i32) -> Vec<(usize, usize)> {
        self.wrap_run(role, &text.into(), width.saturating_mul(64))
    }

    fn wrap_run(&mut self, role: TextRole, run: &Run<'_>, width: i32) -> Vec<(usize, usize)> {
        if run.is_plain() {
            return self.wrap_plain(role, run.as_str(), width);
        }
        let (whole, direction, font) = (run.as_str(), run.paragraph().1, self.font(role, false));
        let how = (direction, self.rtl, font, width);
        if let Some(w) = self.wrapped.as_ref().filter(|w| w.how == how && w.text == whole) {
            return w.lines.clone();
        }
        let (mut lines, mut start) = (Vec::new(), 0);
        for text in whole.split('\n') {
            let part = Run::from(text).direction(direction);
            if part.is_plain() {
                lines.extend(self.wrap_plain(role, text, width).iter().map(|l| (start + l.0, start + l.1)));
            } else {
                let r = self.resolve(font, &part);
                r.wrap(width, |a, b| lines.push((start + a, start + b)));
                self.resolved.push(r);
            }
            start += text.len() + 1;
        }
        // a text area breaks its text again at each event and at each paint
        if whole.contains('\n') {
            self.wrapped = Some(Box::new(Wrapped { text: whole.into(), how, lines: lines.clone() }));
        }
        lines
    }

    fn wrap_plain(&mut self, role: TextRole, text: &str, width: i32) -> Vec<(usize, usize)> {
        let advances = self.advances(role, text, false);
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
    /// when it does not fit. A text with letters from right to left is put in order first.
    pub fn draw_text<'a>(&mut self, t: &mut dyn Target, role: TextRole, text: impl Into<Run<'a>>, r: Rect, align: Align, color: Rgb) {
        self.draw_in(t, role, &text.into(), r, align, color, false);
    }

    /// The same, in the fonts of the frame theme.
    pub fn draw_frame_text<'a>(&mut self, t: &mut dyn Target, role: TextRole, text: impl Into<Run<'a>>, r: Rect, align: Align, color: Rgb) {
        self.draw_in(t, role, &text.into(), r, align, color, true);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_in(&mut self, t: &mut dyn Target, role: TextRole, run: &Run<'_>, r: Rect, align: Align, color: Rgb, frame: bool) {
        let font = self.font(role, frame);
        let baseline = self.baseline_in(role, r, frame);
        self.draw_font(t, font, baseline, run, r, align, color);
    }

    /// Draws a label on its way from one place and role to another, `share` of it, both at the
    /// start of their rectangles: its size goes in whole pixels, and its place with it. At the ends it is
    /// [`Env::draw_text`].
    pub fn draw_between<'a>(&mut self, t: &mut dyn Target, from: (TextRole, Rect), to: (TextRole, Rect), share: i32, text: impl Into<Run<'a>>, color: Rgb) {
        self.draw_on_its_way(t, from, to, share, &text.into(), color);
    }

    fn draw_on_its_way(&mut self, t: &mut dyn Target, from: (TextRole, Rect), to: (TextRole, Rect), share: i32, run: &Run<'_>, color: Rgb) {
        if share <= 0 || share >= ONE {
            let (role, r) = if share <= 0 { from } else { to };
            return self.draw_in(t, role, run, r, Align::Start, color, false);
        }
        let height = |env: &Env, role| env.scale.px64(env.look(role, false).size);
        let height = (between(height(self, from.0), height(self, to.0), share) + 32) >> 6;
        let baseline = between(self.baseline(from.0, from.1), self.baseline(to.0, to.1), share);
        let r = core::array::from_fn(|i| between(from.1[i], to.1[i], share));
        let font = self.font_between(if share < ONE / 2 { from.0 } else { to.0 }, height.max(1));
        self.draw_font(t, font, baseline, run, r, Align::Start, color);
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_font(&mut self, t: &mut dyn Target, font: FontId, baseline: i32, run: &Run<'_>, r: Rect, align: Align, color: Rgb) {
        let m = self.text.metrics(font);
        let old = t.clip();
        // accents and descenders may leave a tight rectangle, and still show
        let clip = intersect(old, [r[0], r[1].min(baseline - m.ascent), r[2], r[3].max(baseline + m.descent)]);
        if is_empty(r) || is_empty(clip) || run.as_str().is_empty() {
            return;
        }
        let (room, plain) = (r[2] - r[0], run.is_plain());
        let mut cut = core::mem::take(&mut self.spare.1);
        cut.clear();
        let width = if plain { self.fit(font, run, room, &mut cut) } else { self.order(font, run, room, &mut cut) };
        let shown = if cut.is_empty() && plain { run.as_str() } else { &cut };
        let x = match align {
            Align::Start | Align::Stretch => r[0],
            Align::Centre => mid(r[0], r[2], width),
            Align::End => r[2] - width,
        };
        t.set_clip(clip);
        upright(t, [x, r[1], x + width, r[3]], |t| self.text.draw(t, font, x, baseline, Text::Utf8(shown), None, color));
        t.set_clip(old);
        self.spare.1 = cut;
    }

    fn dots(&mut self, font: FontId) -> i32 {
        let mut dots = [0; "…".len()];
        self.text.advances(font, Text::Utf8("…"), &mut dots);
        dots.iter().sum()
    }

    /// The width of a plain run in `room`, and in `cut` what is drawn when that is not all of it.
    fn fit(&mut self, font: FontId, run: &Run<'_>, room: i32, cut: &mut String) -> i32 {
        let text = run.as_str();
        let adv = self.advances_of(font, text);
        let kept = run.kept(&adv, room);
        let mut width = width64(&adv[..kept]);
        if width > room {
            let mut used = self.dots(font);
            for (i, c) in text.char_indices() {
                if used + adv[i] > room * 64 {
                    break;
                }
                used += adv[i];
                cut.push(c);
            }
            cut.push('…');
            width = up64(used);
        } else if kept < text.len() {
            cut.push_str(&text[..kept]);
        }
        self.spare.0 = adv;
        width
    }

    /// The same for a run that is not: `out` has it in the order it is drawn, from left to right.
    fn order(&mut self, font: FontId, run: &Run<'_>, room: i32, out: &mut String) -> i32 {
        let mut r = self.resolve(font, run);
        let mut glyphs = r.kept(run, room);
        let mut width = r.width64(glyphs.clone());
        let cut = up64(width) > room;
        if cut {
            let dots = self.dots(font);
            (glyphs, width) = r.cut(glyphs, room * 64 - dots);
            width += dots;
        }
        r.paragraph.line(glyphs, &mut r.line);
        // the end of a text from right to left is at its left
        let rtl = r.paragraph.is_rtl();
        if cut && rtl {
            out.push('…');
        }
        out.push_str(r.line.text());
        if cut && !rtl {
            out.push('…');
        }
        self.resolved.push(r);
        up64(width)
    }

    /// Paints a part of the control theme, or the nearest one it has. One whose
    /// state changed goes to the new look little by little, as the theme says.
    pub fn part(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) {
        self.part_in(t, part, r, r, state);
    }

    /// The same with the look of its state at once, and nothing noted of it for another paint.
    pub fn part_at_rest(&self, t: &mut dyn Target, part: Part, r: Rect, state: State) {
        let (own, at) = resolve(&*self.style, part, state);
        self.note_reach(&*self.style, own, r, t.clip());
        paint_part(&*self.style, t, own, r, at);
    }

    /// The same of a part that changes its place or its width inside `cell`, which stays where it is: by the cell it is
    /// known from one paint to the next, and all of it is painted again while something moves in it.
    pub fn part_in(&self, t: &mut dyn Target, part: Part, cell: Rect, r: Rect, state: State) {
        if let Some((_, r, old)) = self.grows(t, r) {
            paint_part(&*self.style, t, part, r, state);
            return t.set_clip(old);
        }
        let ((own, at), clip) = (resolve(&*self.style, part, state), t.clip());
        self.note_reach(&*self.style, own, r, clip);
        let fade = self.fade_of(own, cell, at, false);
        let mut inks = self.inks.borrow_mut();
        if !inks.is_empty() {
            let mut show = [Ink { at: None, age: 0, left: None }; INKS];
            let mut n = 0;
            for ink in inks.iter_mut() {
                let here = match ink.area {
                    // it may have another size than when it was pressed
                    Some((part, area)) => area[..2] == cell[..2] && same_kind(part, own),
                    // from the keyboard it goes to the item with the focus
                    None => ink.at.map_or(at.has(State::FOCUSED), |(x, y)| contains(intersect(r, t.clip()), x, y) && !self.aside.get().is_some_and(|q| contains(q, x, y))) && self.style.takes_ink(own, at),
                };
                if here {
                    let one = Ink { at: ink.at, age: self.clock.wrapping_sub(ink.down), left: ink.up.map(|up| self.clock.wrapping_sub(up)) };
                    let step = self.style.ink_step(own, r, &one);
                    (ink.area, ink.step) = (Some((own, cell)), Some(step));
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
        // its state is noted, for when it shows
        if is_empty(clip) {
            return;
        }
        if !fade.is_rest() {
            return self.style.draw_moving(t, own, r, &Moving { fade, inks: &[] });
        }
        draw_own(&*self.style, t, own, r, at);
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
        if fade.is_rest() && !self.fading.get() {
            return fade;
        }
        self.fading.set(true);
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
        if !self.fading.get() {
            return (self.style.label(part, state, colors), false);
        }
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
        // a theme without the part may draw it as a pushed one
        let (part, state) = resolve(&*self.style, part, state);
        if !state.has(State::PUSHED) {
            return (0, 0);
        }
        let (rest, now) = (self.style.content(part, r, state.without(State::PUSHED)), self.style.content(part, r, state));
        (now[0] - rest[0], now[1] - rest[1])
    }

    /// Draws the label of a part with its colour and emboss, shifted as much
    /// as the theme shifts the content in this state.
    #[allow(clippy::too_many_arguments)]
    pub fn label_text<'a>(&mut self, t: &mut dyn Target, role: TextRole, part: Part, state: State, text: impl Into<Run<'a>>, r: Rect, align: Align) {
        self.label_run(t, role, part, state, &text.into(), r, align);
    }

    #[allow(clippy::too_many_arguments)]
    fn label_run(&mut self, t: &mut dyn Target, role: TextRole, part: Part, state: State, run: &Run<'_>, r: Rect, align: Align) {
        let (dx, dy) = self.label_shift(part, r, state);
        let (look, moves) = self.look_of(part, state);
        let r = [r[0] + dx, r[1] + dy, r[2] + dx, r[3] + dy];
        if moves {
            let (top, bottom) = self.letters(role, r);
            self.note_label([r[0], r[1].min(top), r[2], r[3].max(bottom)]);
        }
        if let Some(light) = look.emboss {
            let d = self.scale.stroke(1);
            self.draw_in(t, role, run, [r[0] + d, r[1] + d, r[2] + d, r[3] + d], align, rgb(light), false);
        }
        self.draw_in(t, role, run, r, align, rgb(look.color), false);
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
    let (part, state) = resolve(style, part, state);
    draw_own(style, t, part, r, state);
}

fn draw_own(style: &dyn Style, t: &mut dyn Target, part: Part, r: Rect, state: State) {
    let colors: &[ColorRef] = style.default_colors();
    let drawn = style.draw(t, part, r, state, colors);
    debug_assert!(drawn == Drawn::Done || !matches!(part, Part::Common(c) if style.draws(c) && nearest(part, state).is_some()), "{}: {part:?} is in `draws` but was not drawn", style.name());
}

/// 1/64 of a pixel to the nearest pixel, as the text engine places glyphs.
pub(crate) const fn nearest64(v: i32) -> i32 {
    (v + 32) >> 6
}

/// 1/64 of a pixel to pixels, up.
pub(crate) const fn up64(v: i32) -> i32 {
    (v + 63) >> 6
}

fn width64(advances: &[i32]) -> i32 {
    up64(advances.iter().sum())
}
