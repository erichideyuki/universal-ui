// SPDX-License-Identifier: MPL-2.0

//! One tool in each form: its size, its painting, what it says to assistive technology; and [`Host`], what a
//! component that shows tools does with the pointer, the keyboard and what opens from them.

use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::items::{Pointer, Track, key_step};
use uui_controls::{Drawing, Icon, ListItem, draw_drawing, draw_icon};
use uui_core::shape::{contains, inset, is_empty};
use uui_core::*;
use uui_overlays::{ItemPainter, ItemPlace, MenuEntry, MenuPopup, PaintedItem, PopupList, draw_glyph};

use crate::fit::first_tile;
use crate::model::{Choice, Opens, SlotWidth, Tool, ToolIcon, ToolKind};
use crate::ribbon::{Act, BASE, FORM_KEY, Shared, hearing, moved};

/// A group and a tool in it.
pub(crate) type At = (usize, usize);

/// What a part that takes the pointer or the keyboard is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum What {
    /// A tool, or the button half of a split one.
    Tool(At),
    /// The arrow half of a split one.
    Arrow(At),
    /// A tile of a gallery, by its place among those in sight.
    Tile(At, usize),
    /// The arrow of a gallery.
    Expand(At),
    /// The button at the corner of a group.
    Settings(usize),
    /// A group that is one button.
    Group(usize),
    /// The » of a toolbar.
    Overflow(usize),
    /// What a toolbar is carried by.
    Handle(usize),
    /// The title of a loose toolbar.
    Title(usize),
    /// Its button that hides it.
    Close(usize),
    /// The » of the tabs.
    MoreTabs,
    /// The button of the menu of the toolbars.
    Toolbars,
    /// The button that changes the form.
    Collapse,
}

/// How a part is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Look {
    /// The icon, with the arrow of what opens beside it when `drop`.
    Small { drop: bool },
    /// The icon and the text.
    Medium { drop: bool },
    /// The text below a large icon.
    Large { drop: bool },
    /// The button half of a split tool: icon.
    Main,
    /// The same with its text beside.
    MainMedium,
    /// The same, large, over the arrow half.
    MainLarge,
    /// The same, small, over the arrow half, in a toolbar at a side.
    MainColumn,
    /// The arrow half, beside (`false`) or below (`true`) the other.
    Side(bool),
    /// The arrow half of a large one, with the text.
    Under,
    /// A check box with its text.
    Check,
    /// A closed box with a list.
    Box,
    /// A tile of a gallery of `n`.
    Tile(usize),
    /// A tool with a drawing of the library.
    Glyph(Glyph),
    /// A group that is one button, without its text when `true`.
    Group(bool),
    /// The handle.
    Handle,
    /// The title of a loose toolbar, of this height.
    Title,
    /// Its button.
    Close,
    /// Room for what the app shows, with this many of its steps; `small` in a toolbar.
    Slot { count: usize, small: bool },
}

/// The drawings of the library on buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Glyph {
    Expand,
    Overflow,
    Corner,
    Toolbars,
    Collapse,
    Show,
}

/// A part with its rectangle.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Piece {
    pub what: What,
    pub rect: Rect,
    pub look: Look,
}

impl Piece {
    /// Where it takes the pointer and is told to assistive technology. The arrow half of a split tool is painted over
    /// the line of the other half, which is of that one; `line` is a stroke.
    pub fn hit(&self, line: i32) -> Rect {
        let r = self.rect;
        match self.look {
            Look::Side(false) => [r[0] + line, r[1], r[2], r[3]],
            Look::Side(true) | Look::Under => [r[0], r[1] + line, r[2], r[3]],
            _ => r,
        }
    }
}

/// How far what a part paints for the pointer goes out of its rectangle: the layer around a check box is wider than
/// its cell, and is as far as the theme ever goes.
pub(crate) fn around(env: &Env, look: Look) -> i32 {
    if look == Look::Check { env.spill().max(env.px(12)) } else { 0 }
}

/// What is painted and takes nothing.
#[derive(Clone, Debug)]
pub(crate) enum Deco {
    Separator(Rect),
    /// The name of a group.
    Label(Rect, String),
    /// The frame of the tiles of a gallery, with its command.
    Frame(Rect, u32),
}

/// The parts of a component, relative to its corner.
#[derive(Clone, Debug, Default)]
pub(crate) struct Layout {
    pub size: Extent,
    pub pieces: Vec<Piece>,
    pub decos: Vec<Deco>,
    /// Its parts go from top to bottom.
    pub vertical: bool,
    /// How many of the tools of a toolbar are in sight.
    pub shown: usize,
    /// Width of the end side of a loose toolbar that is dragged to shape it.
    pub edge: i32,
}

impl Layout {
    pub fn find(&self, what: What) -> Option<usize> {
        self.pieces.iter().position(|p| p.what == what)
    }

    /// Adds the parts of `other`, moved by this.
    pub fn add(&mut self, other: Layout, by: (i32, i32)) {
        self.pieces.extend(other.pieces.into_iter().map(|p| Piece { rect: moved(p.rect, by), ..p }));
        self.decos.extend(other.decos.into_iter().map(|d| match d {
            Deco::Separator(r) => Deco::Separator(moved(r, by)),
            Deco::Label(r, t) => Deco::Label(moved(r, by), t),
            Deco::Frame(r, c) => Deco::Frame(moved(r, by), c),
        }));
    }

}

/// The measures, in display pixels.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Metrics {
    pub tool: i32,
    pub wide: i32,
    pub icon: i32,
    pub large: i32,
    pub shape: ToolShape,
    pub title: i32,
    pub loose_title: i32,
    pub stroke: i32,
    pub line: i32,
}

impl Metrics {
    pub fn of(env: &Env) -> Metrics {
        Metrics {
            tool: env.size(Size::Tool),
            wide: env.size(Size::ToolWidth),
            icon: env.size(Size::ToolIcon),
            large: env.size(Size::ToolIconLarge),
            shape: env.style.tools().scaled(env.scale()),
            title: env.size(Size::RibbonTitle).max(env.line(TextRole::Small)),
            loose_title: env.size(Size::LooseTitle).max(env.line(TextRole::Small)),
            stroke: env.stroke(1),
            line: env.line(TextRole::Body),
        }
    }

    /// Height of the tools of a group: three rows, and room for a large one.
    pub fn body(&self, env: &Env) -> i32 {
        (3 * self.tool + 2 * self.shape.gap).max(self.large + 2 * self.line + env.px(12))
    }

    /// Where the text of a large tool begins, from the top of the group: below its icon.
    pub fn large_text(&self, env: &Env) -> i32 {
        env.px(3) + self.large + env.px(1)
    }

    /// Width of the » and of the arrow of a gallery.
    pub fn more(&self) -> i32 {
        self.shape.arrow
    }
}

// ----- the text -----

/// The label in one line, or in two when it is wider than `room` and has a space.
fn two_lines<'a>(env: &mut Env, label: &'a str, room: i32) -> (&'a str, Option<&'a str>) {
    if env.width(TextRole::Body, label) <= room {
        return (label, None);
    }
    let mut best: Option<(i32, usize)> = None;
    for (i, _) in label.match_indices(' ') {
        let w = env.width(TextRole::Body, &label[..i]).max(env.width(TextRole::Body, &label[i + 1..]));
        if best.is_none_or(|b| w < b.0) {
            best = Some((w, i));
        }
    }
    best.map_or((label, None), |(_, i)| (&label[..i], Some(&label[i + 1..])))
}

/// The text of a large tool: one line, or two broken where they are the narrowest.
fn large_lines<'a>(env: &mut Env, label: &'a str) -> (&'a str, Option<&'a str>) {
    let room = env.px(66);
    two_lines(env, label, room)
}

/// Width of a large button with this label: no word of it is ever cut.
pub(crate) fn large_width(env: &mut Env, m: &Metrics, label: &str) -> i32 {
    let (a, b) = large_lines(env, label);
    let text = env.width(TextRole::Body, a).max(b.map_or(0, |b| env.width(TextRole::Body, b)));
    (text + env.px(10)).max(2 * m.tool)
}

/// Width of a button with its icon, if it has one, and its text beside it.
pub(crate) fn medium_width(env: &mut Env, m: &Metrics, t: &Tool) -> i32 {
    let icon = if t.is_text() { env.px(2) } else { m.icon + env.px(4) };
    env.px(4) + icon + env.width(TextRole::Body, &*t.label()) + env.px(6)
}

/// Width of a check box with its text.
pub(crate) fn check_width(env: &mut Env, label: &str) -> i32 {
    env.px(2) + env.size(Size::Check) + env.size(Size::LabelGap) + env.width(TextRole::Body, label) + env.px(4)
}

/// Where the caption of a closed box begins, after the icon of its tool.
fn caption_start(env: &Env, m: &Metrics, t: &Tool) -> i32 {
    env.px(4) + if t.is_text() { 0 } else { m.icon + env.px(4) }
}

/// Width of the closed box of a choice, with its caption and the space after it.
pub(crate) fn box_width(env: &mut Env, m: &Metrics, t: &Tool, c: &Choice) -> i32 {
    let caption = if c.caption.is_empty() { 0 } else { caption_start(env, m, t) + env.width(TextRole::Body, c.caption.as_str()) + env.px(6) };
    caption + env.px(c.width) + m.shape.box_end
}

/// The closed box alone, in the rectangle of its part: a caption is before it.
fn box_in(env: &Env, m: &Metrics, c: &Choice, r: Rect) -> Rect {
    let right = r[2] - m.shape.box_end;
    [if c.caption.is_empty() { r[0] } else { (right - env.px(c.width)).max(r[0]) }, r[1], right, r[3]]
}

/// The two arrows of a closed box at `r` that has them: the upper one and the lower one, with a row between them when the height is odd.
fn step_arrows(env: &Env, r: Rect) -> [Rect; 2] {
    let line = env.stroke(1);
    let [left, top, right, bottom] = inset(r, line);
    let (left, half) = (left.max(right - env.px(18)), (bottom - top) / 2);
    [[left, top, right, top + half], [left, bottom - half, right, bottom]]
}

/// A width of the app, no less than what it asks for at any scale.
fn at_least(env: &Env, v: i32) -> i32 {
    (env.scale().px64(v) + 63) >> 6
}

/// What a slot takes in the ribbon with no steps, what each step does, and how many there can be.
pub(crate) fn slot_steps(env: &Env, t: &Tool) -> Option<(i32, i32, core::ops::RangeInclusive<usize>)> {
    let SlotWidth { base, step, least, most, .. } = t.width();
    t.is_slot().then(|| (at_least(env, base), at_least(env, step), least..=most.max(least)))
}

/// Width of a slot in a toolbar.
pub(crate) fn slot_small(env: &Env, small: i32) -> i32 {
    at_least(env, small).max(1)
}

/// Width of a tile.
pub(crate) fn tile_width(env: &Env, c: &Choice) -> i32 {
    env.px(c.tile)
}

// ----- drawings of the library -----

static OVERFLOW: Drawing = Drawing { lines: &[&[[-8, -6], [-2, 0], [-8, 6]], &[[1, -6], [7, 0], [1, 6]]], mirrors: true, ..Drawing::EMPTY };
static CORNER: Drawing = Drawing { lines: &[&[[-8, -1], [-8, -8], [-1, -8]], &[[8, 1], [8, 8], [1, 8]], &[[-2, -2], [8, 8]]], mirrors: true, ..Drawing::EMPTY };
static TOOLBARS: Drawing = Drawing { lines: &[&[[-13, -10], [13, -10], [13, -2], [-13, -2], [-13, -10]], &[[-13, 4], [3, 4], [3, 12], [-13, 12], [-13, 4]]], mirrors: true, ..Drawing::EMPTY };

// ----- what a tool says -----

impl Shared {
    /// The name of what a part does, with its shortcut.
    fn tip_text(&self, what: What) -> Option<String> {
        let at = match what {
            What::Tool(at) | What::Arrow(at) | What::Tile(at, _) | What::Expand(at) => at,
            _ => return None,
        };
        let t = self.tool(at);
        let text = t.own_tip().unwrap_or_else(|| t.label());
        Some(match &t.shortcut {
            Some(s) => format!("{text} ({s})"),
            None => text.as_ref().into(),
        })
    }

    /// The name of the button at the corner of a group.
    pub(crate) fn settings_name(&self, env: &Env, g: usize) -> String {
        format!("{}: {}…", self.group(g).label, env.words.settings)
    }

    pub(crate) fn name(&self, env: &Env, what: What) -> String {
        let words = &env.words;
        match what {
            What::Tool(at) | What::Arrow(at) | What::Expand(at) | What::Tile(at, _) => self.tool(at).label().as_ref().into(),
            What::Settings(g) => self.settings_name(env, g),
            What::Group(g) => self.group(g).label.clone(),
            What::Overflow(b) => format!("{}: {}", self.bar_label(b), words.more),
            What::Handle(b) | What::Title(b) => format!("{} {}", words.move_bar, self.bar_label(b)),
            What::Close(b) => format!("{} {}", words.hide, self.bar_label(b)),
            What::MoreTabs => words.more_tabs.clone(),
            What::Toolbars => words.toolbars.clone(),
            What::Collapse => {
                if self.is_ribbon() { words.collapse_to_toolbars.clone() } else { words.show_ribbon.clone() }
            }
        }
    }

    /// Which name the tile at `slot` shows.
    pub(crate) fn tile(&self, at: At, slot: usize, n: usize) -> Option<usize> {
        let count = self.tool(at).choice()?.names.len();
        let i = first_tile(self.state(self.tool(at).command).chosen, n, count) + slot;
        (i < count).then_some(i)
    }

    /// Something in a group can be used: there is no use in opening one where nothing can.
    fn any_usable(&self, g: usize) -> bool {
        let group = self.group(g);
        let tools = self.tools_seen(g, 0..group.tools.len());
        self.usable(What::Settings(g)) || tools.into_iter().map(|i| &group.tools[i]).any(|t| t.is_slot() || !t.is_separator() && self.state(t.command).enabled)
    }

    /// It can be used.
    pub(crate) fn usable(&self, what: What) -> bool {
        match what {
            // what is in a slot is of the app
            What::Tool(at) if self.tool(at).is_slot() => false,
            What::Tool(at) | What::Arrow(at) | What::Expand(at) => self.state(self.tool(at).command).enabled,
            What::Tile(at, _) => self.state(self.tool(at).command).enabled,
            What::Settings(g) => self.group(g).settings.is_some_and(|c| self.state(c).enabled),
            What::Handle(_) | What::Title(_) => !self.locked.get(),
            What::Group(g) => self.any_usable(g),
            What::Overflow(b) => self.row_of(b).unwrap_or_else(|| alloc::vec![b]).iter().flat_map(|b| &self.bars[*b].groups).any(|g| self.any_usable(*g)),
            _ => true,
        }
    }

    /// The command whose state a part shows.
    pub(crate) fn command_of(&self, what: What) -> Option<u32> {
        match what {
            What::Tool(at) | What::Arrow(at) | What::Tile(at, _) | What::Expand(at) => Some(self.tool(at).command),
            What::Settings(g) => self.group(g).settings,
            _ => None,
        }
    }

    /// The choice of a box with two arrows.
    fn steps(&self, what: What) -> Option<(At, &Choice)> {
        let What::Tool(at) = what else { return None };
        match &self.tool(at).kind {
            ToolKind::Box(c) if c.steps => Some((at, c)),
            _ => None,
        }
    }

    /// The name after the one chosen, or the one before.
    fn step(&self, cx: &mut EventCx<'_>, at: At, c: &Choice, up: bool) {
        let to = match self.state(self.tool(at).command).chosen {
            None => Some(0),
            Some(i) if up => Some(i + 1),
            Some(i) => i.checked_sub(1),
        };
        if let Some(to) = to.filter(|i| *i < c.names.len()) {
            self.choose(cx, at, to);
        }
    }

    /// The part opens something.
    fn opens(&self, what: What, look: Look) -> Option<Popup> {
        match what {
            _ if self.steps(what).is_some() => None,
            What::Tool(at) => match (&self.tool(at).kind, look) {
                (ToolKind::Drop(Opens::Menu(_) | Opens::Live(_)), _) => Some(Popup::Menu),
                (ToolKind::Drop(Opens::Own(_)), _) => Some(Popup::Dialog),
                (ToolKind::Drop(Opens::List(_)) | ToolKind::Box(_) | ToolKind::Gallery(_), _) => Some(Popup::List),
                _ => None,
            },
            What::Arrow(at) => match &self.tool(at).kind {
                ToolKind::Split(Opens::Menu(_) | Opens::Live(_)) => Some(Popup::Menu),
                ToolKind::Split(Opens::Own(_)) => Some(Popup::Dialog),
                _ => Some(Popup::List),
            },
            What::Expand(_) => Some(Popup::List),
            What::Group(_) | What::Overflow(_) => Some(Popup::Dialog),
            What::MoreTabs | What::Toolbars => Some(Popup::Menu),
            _ => None,
        }
    }

    /// The value of a choice, by name.
    fn value(&self, at: At) -> Option<String> {
        let t = self.tool(at);
        t.choice().and_then(|c| self.state(t.command).chosen.and_then(|i| c.names.get(i).cloned()))
    }

    pub(crate) fn access_of(&self, env: &Env, piece: &Piece, open: bool) -> Access {
        let what = piece.what;
        let name = self.name(env, what);
        if matches!(piece.look, Look::Slot { .. }) {
            return Access::new(Role::Group, &name);
        }
        let mut a = Access::new(Role::Button, &name);
        a.disabled = !self.usable(what);
        if let Some(popup) = self.opens(what, piece.look) {
            (a.popup, a.expanded) = (Some(popup), Some(open));
        }
        match what {
            What::Tool(at) => {
                let t = self.tool(at);
                let state = self.state(t.command);
                a.shortcut = t.shortcut.clone().unwrap_or_default();
                a.description = t.own_tip().as_deref().unwrap_or_default().into();
                match &t.kind {
                    ToolKind::Toggle => a.checked = Some(state.on.into()),
                    ToolKind::Check => (a.role, a.checked) = (Role::CheckBox, Some(state.on.into())),
                    ToolKind::Radio(_) => (a.role, a.checked) = (Role::Radio, Some(state.on.into())),
                    ToolKind::Box(_) | ToolKind::Gallery(_) => {
                        a.role = if self.steps(what).is_some() { Role::SpinButton } else { Role::ComboBox };
                        a.value = self.value(at);
                    }
                    ToolKind::Drop(_) => a.value = self.value(at),
                    _ => {}
                }
                // one that opens something is not a toggle: it only tells when it is on
                if state.on && matches!(t.kind, ToolKind::Drop(_) | ToolKind::Split(_)) {
                    a.checked = Some(Checked::On);
                }
            }
            What::Arrow(at) => a.value = self.value(at),
            What::Settings(g) => {
                let (tip, shortcut) = self.group(g).settings_text.clone();
                (a.description, a.shortcut) = (tip.unwrap_or_default(), shortcut.unwrap_or_default());
            }
            What::Tile(at, slot) => {
                let t = self.tool(at);
                let n = match piece.look {
                    Look::Tile(n) => n,
                    _ => 1,
                };
                let i = self.tile(at, slot, n);
                a.role = Role::Radio;
                a.checked = Some((i.is_some() && i == self.state(t.command).chosen).into());
                if let (Some(i), Some(c)) = (i, t.choice()) {
                    a.name = c.names[i].clone();
                    a.position = Some((i as u32 + 1, c.names.len() as u32));
                }
            }
            _ => {}
        }
        a
    }
}

// ----- painting -----

/// Draws the icon of a tool, `size` pixels in the middle of `r`, in the inks of the theme.
pub(crate) fn draw_tool_icon(env: &mut Env, t: &mut dyn Target, icon: ToolIcon, part: Common, state: State, r: Rect, size: i32) {
    match icon {
        ToolIcon::Icon(i) => {
            let color = env.label(Part::Common(part), state);
            draw_icon(t, i, r, size, color, false);
        }
        ToolIcon::Drawing(d) => {
            let inks = env.style.drawing(part, state);
            draw_drawing(env, t, d, r, size, &inks);
        }
        ToolIcon::Glyph(c) => {
            let color = env.label(Part::Common(part), state);
            draw_glyph(env, t, c, r, size, color);
        }
    }
}

/// How far what a tool holds goes in this state: pushed and checked ones go down in some themes.
fn shift(env: &Env, part: Part, r: Rect, state: State) -> (i32, i32) {
    let now = env.content(part, r, state);
    let rest = env.content(part, r, state.without(State::PUSHED.with(State::CHECKED).with(State::OPEN)));
    (now[0] - rest[0], now[1] - rest[1])
}

fn label(cx: &mut Paint<'_>, part: Common, state: State, text: &str, r: Rect, align: Align) {
    // `label_text` moves a pushed one by itself; a checked one is moved here
    let by = if state.has(State::PUSHED) { (0, 0) } else { shift(cx.env, Part::Common(part), r, state) };
    cx.label_text(TextRole::Body, part, state, text, moved(r, by), align);
}

/// Paints the two arrows of a box; gives where its text goes.
fn paint_arrows(cx: &mut Paint<'_>, r: Rect, state: State) -> Rect {
    let arrows = step_arrows(cx.env, r);
    let state = state.without(State::HOT.with(State::PUSHED).with(State::FOCUSED));
    for (q, up) in arrows.into_iter().zip([true, false]) {
        let part = Common::SpinButton { up };
        if !cx.try_part(Part::Common(part), q, state) {
            let (color, side) = (cx.label(part, state), (q[3] - q[1]).min(cx.px(12)));
            draw_icon(cx.target, if up { Icon::Up } else { Icon::Chevron }, q, side, color, false);
        }
    }
    [r[0] + cx.px(5), r[1], arrows[0][0], r[3]]
}

fn chevron(cx: &mut Paint<'_>, part: Common, state: State, r: Rect) {
    let color = cx.label(part, state);
    if cx.env.style.tools().solid_arrow {
        // rows of 5, 3 and 1
        let n = cx.px(3);
        let (x, y) = (mid(r[0], r[2], 2 * n - 1), mid(r[1], r[3], n));
        (0..n).for_each(|i| cx.target.fill([x + i, y + i, x + 2 * n - 1 - i, y + i + 1], color));
        return;
    }
    let size = cx.px(9).min(r[2] - r[0]).max(cx.px(5));
    let size = size + cx.px(2);
    draw_icon(cx.target, Icon::Chevron, r, size, color, false);
}

/// Where the text of a tool or the drawing of the app goes, in an item of a list of choices.
pub(crate) fn paint_item(cx: &mut Paint<'_>, c: &Choice, i: usize, place: ItemPlace, r: Rect, color: Rgb, strong: bool) -> bool {
    let Some(name) = c.names.get(i) else { return false };
    let painted = PaintedItem { index: i, name, place, rect: r, color, strong };
    let mut done = false;
    if let Some(p) = &c.painter {
        cx.in_clips(&[r], |cx| done = p.paint(cx, &painted));
    } else if !c.colors.is_empty() {
        cx.in_clips(&[r], |cx| done = Swatches(c.colors.clone()).paint(cx, &painted));
    }
    done
}

/// Paints a swatch before the name of a colour.
struct Swatches(Vec<Rgb>);

impl ItemPainter for Swatches {
    fn paint(&self, cx: &mut Paint<'_>, item: &PaintedItem<'_>) -> bool {
        let Some(&color) = self.0.get(item.index) else { return false };
        let r = item.rect;
        let side = (r[3] - r[1] - cx.px(4)).min(cx.px(14));
        let y = mid(r[1], r[3], side);
        let line = cx.color(ColorRole::TextDim);
        cx.target.fill([r[0], y, r[0] + side, y + side], line);
        cx.target.fill(inset([r[0], y, r[0] + side, y + side], cx.env.stroke(1)), color);
        let text = [r[0] + side + cx.px(6), r[1], r[2], r[3]];
        cx.env.draw_text(cx.target, TextRole::Body, item.name, text, Align::Start, item.color);
        true
    }
}

impl Shared {
    /// Paints one part at `r`. `state` has the pointer, the focus and what is open.
    pub(crate) fn paint_piece(&self, cx: &mut Paint<'_>, m: &Metrics, piece: &Piece, r: Rect, state: State) {
        let what = piece.what;
        if matches!(piece.look, Look::Slot { .. }) {
            return;
        }
        let cmd = self.command_of(what);
        let cs = cmd.map(|c| self.state(c));
        let at = match what {
            What::Tool(at) | What::Arrow(at) | What::Expand(at) | What::Tile(at, _) => Some(at),
            _ => None,
        };
        let checked = matches!(what, What::Tool(at) if matches!(self.tool(at).kind, ToolKind::Toggle | ToolKind::Check | ToolKind::Radio(_) | ToolKind::Split(_) | ToolKind::Drop(_)))
            && cs.is_some_and(|s| s.on);
        let mut st = state.when(!self.usable(what), State::DISABLED).when(checked, State::CHECKED);
        if st.has(State::DISABLED) {
            st = st.without(State::HOT.with(State::PUSHED));
        }
        let half = |place, column| Common::Tool { place, column };
        let part = match piece.look {
            Look::Main | Look::MainMedium => half(uui_core::Place::First, false),
            Look::MainLarge | Look::MainColumn => half(uui_core::Place::First, true),
            Look::Side(column) => half(uui_core::Place::Last, column),
            Look::Under => half(uui_core::Place::Last, true),
            _ => half(uui_core::Place::Only, false),
        };
        match piece.look {
            Look::Handle => {
                cx.common(Common::ToolHandle, r, st);
                return;
            }
            Look::Close => {
                cx.common(Common::LooseClose, r, st);
                return;
            }
            Look::Title => {
                let title = Common::LooseBar { title: m.loose_title };
                let color = cx.label(title, st);
                let text = [r[0] + cx.px(3), r[1], r[2], r[3]];
                let What::Title(b) = what else { return };
                cx.in_clips(&[text], |cx| cx.env.draw_text(cx.target, TextRole::Small, &self.bar_label(b), text, Align::Start, color));
                if st.has(State::FOCUSED) {
                    cx.part(Part::FocusRect, r, st);
                }
                return;
            }
            Look::Check => {
                let Some(at) = at else { return };
                let side = cx.size(Size::Check);
                let y = mid(r[1], r[3], side);
                let x = r[0] + cx.px(2);
                cx.part(Part::CheckBox, [x, y, x + side, y + side], st);
                let color = cx.env.label(Part::CheckBox, st);
                let text = [x + side + cx.size(Size::LabelGap), r[1], r[2], r[3]];
                cx.env.label_text(cx.target, TextRole::Body, Part::CheckBox, st, &*self.tool(at).label(), text, Align::Start);
                let _ = color;
                if st.has(State::FOCUSED) {
                    cx.part(Part::FocusRect, r, st);
                }
                return;
            }
            Look::Box => {
                let Some(at) = at else { return };
                let whole = r;
                let r = self.tool(at).choice().map_or([r[0], r[1], r[2] - m.shape.box_end, r[3]], |c| box_in(cx.env, m, c, r));
                if let Some(c) = self.tool(at).choice().filter(|c| !c.caption.is_empty()) {
                    let tool = self.tool(at);
                    let text = [whole[0] + caption_start(cx.env, m, tool), r[1], r[0], r[3]];
                    let plain = Common::Tool { place: uui_core::Place::Only, column: false };
                    let rest = st.without(State::HOT.with(State::PUSHED).with(State::OPEN));
                    let color = cx.label(plain, rest);
                    if !tool.is_text() {
                        let left = whole[0] + cx.px(4);
                        draw_tool_icon(cx.env, cx.target, tool.icon, plain, rest, [left, r[1], left + m.icon, r[3]], m.icon);
                    }
                    cx.in_clips(&[text], |cx| cx.env.draw_text(cx.target, TextRole::Body, c.caption.as_str(), text, Align::Start, color));
                }
                let steps = self.steps(what).is_some();
                let part = if steps { Common::Field { kind: FieldKind::Outlined, notch: None } } else { Common::ToolBox };
                cx.common(part, r, st);
                let mut room = cx.env.content(Part::Common(part), r, st);
                if steps {
                    room = paint_arrows(cx, r, st);
                } else if !cx.env.style.draws(Common::ToolBox) {
                    let arrow = [room[2] - m.more(), r[1], room[2], r[3]];
                    chevron(cx, part, st, arrow);
                    room[2] = arrow[0];
                }
                let t = self.tool(at);
                let (Some(c), Some(i)) = (t.choice(), self.state(t.command).chosen) else { return };
                let color = cx.label(part, st);
                if let Some(name) = c.names.get(i)
                    && !paint_item(cx, c, i, ItemPlace::Box, room, color, false)
                {
                    cx.in_clips(&[room], |cx| cx.env.draw_text(cx.target, TextRole::Body, name.as_str(), room, Align::Start, color));
                }
                return;
            }
            Look::Tile(n) => {
                let What::Tile(at, slot) = what else { return };
                let Some(i) = self.tile(at, slot, n) else { return };
                let t = self.tool(at);
                let Some(c) = t.choice() else { return };
                self.paint_tile(cx, c, i, r, st.when(self.state(t.command).chosen == Some(i), State::SELECTED));
                return;
            }
            _ => {}
        }
        cx.common(part, r, st);
        let by = shift(cx.env, Part::Common(part), r, st);
        let inner = moved(r, by);
        match piece.look {
            Look::Small { drop } => {
                let Some(at) = at else { return };
                let t = self.tool(at);
                let icon = if drop { [inner[0], inner[1], inner[0] + m.wide, inner[3]] } else { inner };
                if drop {
                    chevron(cx, part, st, [icon[2] - cx.px(2), inner[1], inner[2] - cx.px(1), inner[3]]);
                }
                draw_tool_icon(cx.env, cx.target, t.icon, part, st, icon, m.icon);
                self.paint_swatch(cx, t, icon, m.icon);
            }
            Look::Main | Look::MainColumn => {
                let Some(at) = at else { return };
                let t = self.tool(at);
                draw_tool_icon(cx.env, cx.target, t.icon, part, st, inner, m.icon);
                self.paint_swatch(cx, t, inner, m.icon);
            }
            Look::Medium { .. } | Look::MainMedium => {
                let Some(at) = at else { return };
                let t = self.tool(at);
                let left = r[0] + cx.px(4);
                let icon = moved([left, r[1], left + m.icon, r[3]], by);
                draw_tool_icon(cx.env, cx.target, t.icon, part, st, icon, m.icon);
                self.paint_swatch(cx, t, icon, m.icon);
                let mut right = r[2] - cx.px(2);
                if matches!(piece.look, Look::Medium { drop: true }) {
                    chevron(cx, part, st, moved([right - m.more(), r[1], right, r[3]], by));
                    right -= m.more();
                }
                let text = [left + if t.is_text() { cx.px(2) } else { m.icon + cx.px(4) }, r[1], right, r[3]];
                label(cx, part, st, &t.label(), text, Align::Start);
            }
            Look::Large { .. } | Look::MainLarge => {
                let Some(at) = at else { return };
                let t = self.tool(at);
                let drop = matches!(piece.look, Look::Large { drop: true });
                let top = r[1] + cx.px(3);
                let icon = moved([r[0], top, r[2], top + m.large], by);
                draw_tool_icon(cx.env, cx.target, t.icon, part, st, icon, m.large);
                self.paint_swatch(cx, t, icon, m.large);
                // that of a split one is on the other half
                if piece.look != Look::MainLarge {
                    self.paint_large_text(cx, m, part, st, &t.label(), r, r[1] + m.large_text(cx.env), drop);
                }
            }
            Look::Under => {
                let Some(at) = at else { return };
                let t = self.tool(at);
                self.paint_large_text(cx, m, part, st, &t.label(), r, r[1] + m.stroke, true);
            }
            Look::Side(_) => chevron(cx, part, st, inner),
            Look::Glyph(g) => {
                let icon = match g {
                    Glyph::Expand => return chevron(cx, part, st, inner),
                    Glyph::Overflow => ToolIcon::Drawing(&OVERFLOW),
                    Glyph::Corner => ToolIcon::Drawing(&CORNER),
                    Glyph::Toolbars => ToolIcon::Drawing(&TOOLBARS),
                    Glyph::Collapse => ToolIcon::Icon(Icon::Up),
                    Glyph::Show => ToolIcon::Icon(Icon::Chevron),
                };
                let size = match g {
                    Glyph::Corner => cx.px(9),
                    Glyph::Overflow => cx.px(10),
                    _ => m.icon,
                };
                draw_tool_icon(cx.env, cx.target, icon, part, st, inner, size);
            }
            Look::Group(icon_only) => {
                let What::Group(g) = what else { return };
                let g = self.group(g);
                if icon_only {
                    let y = mid(inner[1], inner[3], m.icon + cx.px(12));
                    let icon = [inner[0], y, inner[2], y + m.icon];
                    draw_tool_icon(cx.env, cx.target, g.icon, part, st, icon, m.icon);
                    chevron(cx, part, st, [inner[0], icon[3] + cx.px(1), inner[2], icon[3] + cx.px(12)]);
                } else {
                    let top = r[1] + cx.px(3);
                    draw_tool_icon(cx.env, cx.target, g.icon, part, st, moved([r[0], top, r[2], top + m.large], by), m.large);
                    self.paint_large_text(cx, m, part, st, &g.label, r, r[1] + m.large_text(cx.env), true);
                }
            }
            _ => {}
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_large_text(&self, cx: &mut Paint<'_>, m: &Metrics, part: Common, st: State, text: &str, r: Rect, top: i32, drop: bool) {
        let (a, b) = large_lines(cx.env, text);
        let line = m.line;
        cx.in_clips(&[r], |cx| {
            label(cx, part, st, a, [r[0], top, r[2], top + line], Align::Centre);
            if let Some(b) = b {
                label(cx, part, st, b, [r[0], top + line, r[2], top + 2 * line], Align::Centre);
            }
        });
        if drop {
            let y = top + line * if b.is_some() { 2 } else { 1 };
            let by = shift(cx.env, Part::Common(part), r, st);
            chevron(cx, part, st, moved([r[0], y, r[2], (y + cx.px(9)).min(r[3])], by));
        }
    }

    fn paint_swatch(&self, cx: &mut Paint<'_>, t: &Tool, icon: Rect, size: i32) {
        if let Some(color) = self.state(t.command).swatch {
            let (w, h) = (size, (size * 3 / 16).max(cx.px(2)));
            let x = mid(icon[0], icon[2], w);
            let y = mid(icon[1], icon[3], size) + size - h;
            cx.target.fill([x, y, x + w, y + h], color);
        }
    }

    /// A tile of a gallery: what the app draws, and the name under it.
    pub(crate) fn paint_tile(&self, cx: &mut Paint<'_>, c: &Choice, i: usize, r: Rect, st: State) {
        let part = Common::GalleryTile;
        cx.common(part, r, st);
        let color = cx.label(part, st);
        let inner = inset(r, cx.px(3));
        let name = Env::line(cx.env, TextRole::Small);
        let art = [inner[0], inner[1], inner[2], inner[3] - name];
        let own = paint_item(cx, c, i, ItemPlace::Tile, art, color, false);
        let text = if own { [r[0] + cx.px(2), art[3], r[2] - cx.px(2), inner[3]] } else { inner };
        cx.in_clips(&[text], |cx| cx.env.draw_text(cx.target, TextRole::Small, c.names[i].as_str(), text, Align::Centre, color));
        if st.has(State::FOCUSED) {
            cx.part(Part::FocusRect, inner, st);
        }
    }

    /// Paints what takes nothing.
    pub(crate) fn paint_deco(&self, cx: &mut Paint<'_>, d: &Deco, by: (i32, i32), state: State) {
        match d {
            Deco::Separator(r) => cx.common(Common::ToolSeparator, moved(*r, by), state),
            Deco::Label(r, text) => {
                let r = moved(*r, by);
                let color = cx.color(ColorRole::TextDim);
                cx.in_clips(&[r], |cx| cx.env.draw_text(cx.target, TextRole::Small, text.as_str(), r, Align::Centre, color));
            }
            Deco::Frame(r, _) => cx.common(Common::Gallery { open: false }, moved(*r, by), state),
        }
    }
}

// ----- what a component that shows tools does -----

/// What a component opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Opened {
    Menu(Option<At>),
    List(At),
    Gallery(At),
    Own,
    Panel,
    /// A menu that the app opens itself.
    Host,
}

/// The pointer, the keyboard and what is open, for a component that shows tools.
#[derive(Clone, Debug, Default)]
pub(crate) struct Host {
    pub track: Track<usize>,
    /// The part the keyboard is on. It is told by what it is, for the keyboard to stay on it when the parts change.
    pub mark: Option<What>,
    pub focused: bool,
    pub open: Option<(What, Opened)>,
    /// It is in a layer: what does something closes it.
    pub popup: bool,
    /// The part that the last picture shows the focus on.
    pub ringed: Cell<Option<What>>,
}

impl Host {
    /// Where the keyboard is in this layout: at the marked part, or else at the first that is not a handle, a title
    /// or its button.
    pub fn at(&self, shared: &Shared, lay: &Layout) -> usize {
        let usable = |i: &usize| shared.usable(lay.pieces[*i].what);
        let n = lay.pieces.len();
        self.mark
            .and_then(|w| lay.find(w))
            .filter(usable)
            .or_else(|| (0..n).find(|i| usable(i) && !matches!(lay.pieces[*i].what, What::Handle(_) | What::Title(_) | What::Close(_))))
            .or_else(|| (0..n).find(usable))
            .unwrap_or(0)
    }

    /// The part that has the keyboard, told to assistive technology: none where there are only slots.
    pub fn active(&self, shared: &Shared, lay: &Layout) -> Option<usize> {
        let i = self.at(shared, lay);
        lay.pieces.get(i).is_some_and(|p| !matches!(p.look, Look::Slot { .. })).then_some(i)
    }

    /// The state of part `i`.
    pub fn state(&self, cx: &Paint<'_>, i: usize, what: What, keyboard: usize) -> State {
        let still = cx.state.at_rest();
        let open = self.open.is_some_and(|o| o.0 == what);
        self.track
            .state(cx.state, still, i)
            .when(open, State::OPEN.with(State::PUSHED))
            .when(self.focused && keyboard == i && cx.state.has(State::FOCUSED), State::FOCUSED)
    }

    /// Paints the parts and what is around them, at the corner of `r`. The one with the focus is last.
    pub fn paint(&self, shared: &Shared, cx: &mut Paint<'_>, m: &Metrics, lay: &Layout, r: Rect) {
        let by = (r[0], r[1]);
        let still = cx.state.at_rest();
        for d in &lay.decos {
            shared.paint_deco(cx, d, by, still);
        }
        let spill = cx.env.spill();
        let keyboard = self.at(shared, lay);
        let focus = (self.focused && cx.state.has(State::FOCUSED)).then_some(keyboard);
        self.ringed.set(focus.and_then(|i| lay.pieces.get(i)).map(|p| p.what));
        for (i, p) in lay.pieces.iter().enumerate().filter(|(i, _)| Some(*i) != focus).chain(focus.and_then(|i| lay.pieces.get(i).map(|p| (i, p)))) {
            let q = moved(p.rect, by);
            if is_empty(shape::intersect(cx.target.clip(), inset(q, -spill))) {
                continue;
            }
            let st = self.state(cx, i, p.what, keyboard);
            shared.paint_piece(cx, m, p, q, st);
        }
    }

    pub fn access_items(&self, shared: &Shared, env: &Env, lay: &Layout, r: Rect) -> Vec<AccessItem> {
        let line = env.stroke(1);
        lay.pieces
            .iter()
            .enumerate()
            .map(|(index, p)| {
                let open = self.open.is_some_and(|o| o.0 == p.what);
                AccessItem { index, rect: moved(p.hit(line), (r[0], r[1])), depth: 0, access: shared.access_of(env, p, open) }
            })
            .collect()
    }

    pub fn tip_at(&self, shared: &Shared, env: &Env, lay: &Layout, r: Rect, x: i32, y: i32) -> Option<(usize, String)> {
        let line = env.stroke(1);
        let i = lay.pieces.iter().position(|p| contains(moved(p.hit(line), (r[0], r[1])), x, y))?;
        let p = &lay.pieces[i];
        let own_tip = matches!(p.what, What::Tool(at) | What::Arrow(at) if shared.tool(at).own_tip().is_some());
        let tip = match p.look {
            Look::Slot { .. } => None,
            _ if own_tip => shared.tip_text(p.what),
            Look::Medium { .. } | Look::Large { .. } | Look::Check | Look::Title | Look::Handle | Look::Group(false) | Look::Under => None,
            Look::Glyph(_) | Look::Close => {
                let (tip, shortcut) = if let What::Settings(g) = p.what { shared.group(g).settings_text.clone() } else { (None, None) };
                let text = tip.unwrap_or_else(|| shared.name(env, p.what));
                Some(shortcut.map_or(text.clone(), |s| format!("{text} ({s})")))
            }
            Look::Group(true) => Some(shared.name(env, p.what)),
            _ => shared.tip_text(p.what),
        };
        tip.map(|t| (i, t))
    }

    fn redraw_piece(&self, cx: &mut EventCx<'_>, lay: &Layout, i: usize) {
        if let Some(p) = lay.pieces.get(i) {
            let q = moved(p.rect, (cx.rect[0], cx.rect[1]));
            cx.redraw_in(inset(q, -cx.spill().max(around(cx.env, p.look))));
        }
    }

    /// Asks for the paint of the parts that show the tool `what` is of.
    pub fn redraw_tool(&self, cx: &mut EventCx<'_>, lay: &Layout, what: What) {
        for (i, p) in lay.pieces.iter().enumerate() {
            if p.what == what {
                self.redraw_piece(cx, lay, i);
            }
        }
    }

    /// Puts the keyboard on a part.
    pub fn put(&mut self, shared: &Shared, cx: &mut EventCx<'_>, lay: &Layout, i: usize) {
        let before = self.at(shared, lay);
        self.mark = lay.pieces.get(i).map(|p| p.what);
        if i != before {
            self.redraw_piece(cx, lay, before);
            self.redraw_piece(cx, lay, i);
        }
    }

    /// Forgets what it showed as open.
    pub fn closed(&mut self, cx: &mut EventCx<'_>, lay: &Layout) {
        if let Some((what, _)) = self.open.take() {
            self.redraw_tool(cx, lay, what);
        }
    }

    pub fn event(&mut self, shared: &Rc<Shared>, cx: &mut EventCx<'_>, lay: &Layout, event: Event) -> bool {
        let by = (cx.rect[0], cx.rect[1]);
        let line = cx.env.stroke(1);
        let at = |x, y| lay.pieces.iter().position(|p| contains(moved(p.hit(line), by), x, y) && shared.usable(p.what));
        let wide: Vec<i32> = lay.pieces.iter().map(|p| around(cx.env, p.look)).collect();
        let rect = |i: usize| lay.pieces.get(i).map_or([0; 4], |p| inset(moved(p.rect, by), -wide[i]));
        if let Some(pointer) = self.track.follow(cx, event, at, rect) {
            return match pointer {
                Pointer::Down(i) => {
                    let what = lay.pieces[i].what;
                    self.put(shared, cx, lay, i);
                    if let (Some((tool, c)), Event::Down { x, y, .. }) = (shared.steps(what), event) {
                        let r = box_in(cx.env, &Metrics::of(cx.env), c, moved(lay.pieces[i].rect, by));
                        let arrows = step_arrows(cx.env, r);
                        if let Some(n) = arrows.iter().position(|q| contains(*q, x, y)) {
                            shared.step(cx, tool, c, n == 0);
                        }
                    }
                    if shared.opens(what, lay.pieces[i].look).is_some() {
                        if self.open.is_some_and(|o| o.0 == what) {
                            cx.close_owned();
                            self.closed(cx, lay);
                        } else {
                            self.activate(shared, cx, lay, i, false);
                        }
                    }
                    true
                }
                Pointer::Activate(i) => {
                    let what = lay.pieces[i].what;
                    if shared.opens(what, lay.pieces[i].look).is_none() {
                        self.activate(shared, cx, lay, i, false);
                    }
                    true
                }
                Pointer::Pass => false,
                Pointer::Used => true,
            };
        }
        let n = lay.pieces.len();
        let can = |i: usize| shared.usable(lay.pieces[i].what);
        match event {
            Event::Focus(on) => {
                self.focused = on;
                true
            }
            Event::Item(i) if i < n && can(i) => {
                self.activate(shared, cx, lay, i, true);
                true
            }
            Event::Access(Some(i), what) if i < n => match what {
                // the keyboard cannot be on what is not to be used
                AccessAction::Focus if can(i) => {
                    self.put(shared, cx, lay, i);
                    true
                }
                AccessAction::Expand if can(i) && shared.opens(lay.pieces[i].what, lay.pieces[i].look).is_some() => {
                    if self.open.is_none_or(|o| o.0 != lay.pieces[i].what) {
                        self.activate(shared, cx, lay, i, true);
                    }
                    true
                }
                AccessAction::Increase | AccessAction::Decrease if can(i) => {
                    let Some((tool, c)) = shared.steps(lay.pieces[i].what) else { return false };
                    shared.step(cx, tool, c, what == AccessAction::Increase);
                    true
                }
                AccessAction::Collapse if self.open.is_some_and(|o| o.0 == lay.pieces[i].what) => {
                    cx.close_owned();
                    self.closed(cx, lay);
                    true
                }
                _ => false,
            },
            Event::Key(key, mods) if self.popup && (key, mods) == FORM_KEY => {
                cx.emit(Action::Command(Act::Form.command()));
                cx.close();
                true
            }
            Event::Key(key, mods) if !(mods.ctrl || mods.meta) && n > 0 => {
                let from = self.at(shared, lay);
                let here = &lay.pieces[from];
                if let Some((tool, c)) = shared.steps(here.what).filter(|_| matches!(key, Key::Up | Key::Down) && !lay.vertical && can(from)) {
                    shared.step(cx, tool, c, key == Key::Up);
                    return true;
                }
                let drops = shared.opens(here.what, here.look).is_some();
                let along = if lay.vertical { (Key::Up, Key::Down) } else { (Key::Left, Key::Right) };
                let down_opens = key == Key::Down && drops && !lay.vertical && (mods.alt || matches!(here.look, Look::Box | Look::Side(_) | Look::Under | Look::Glyph(Glyph::Expand)));
                if down_opens || matches!(key, Key::Enter | Key::Space) && !mods.alt {
                    if can(from) {
                        self.activate(shared, cx, lay, from, true);
                    }
                    return true;
                }
                if mods.alt {
                    return false;
                }
                let step = key_step(key, along.0, along.1, n, Some(from), can).or_else(|| {
                    // the other two arrows move too
                    let other = if lay.vertical { (Key::Left, Key::Right) } else { (Key::Up, Key::Down) };
                    key_step(key, other.0, other.1, n, Some(from), can)
                });
                match step {
                    Some(i) => {
                        self.put(shared, cx, lay, i);
                        true
                    }
                    None => false,
                }
            }
            Event::Layer(action) => {
                self.layer(shared, cx, lay, action);
                true
            }
            _ => false,
        }
    }

    /// What part `i` does.
    pub fn activate(&mut self, shared: &Rc<Shared>, cx: &mut EventCx<'_>, lay: &Layout, i: usize, keyboard: bool) {
        let piece = lay.pieces[i];
        let what = piece.what;
        let r = moved(piece.rect, (cx.rect[0], cx.rect[1]));
        // what is activated shows it, also by a key
        self.redraw_piece(cx, lay, i);
        match what {
            What::Tool(at) => {
                let t = shared.tool(at);
                match &t.kind {
                    ToolKind::Button | ToolKind::Split(_) => {
                        cx.emit(Action::Command(t.command));
                        self.done(cx);
                    }
                    ToolKind::Toggle | ToolKind::Check | ToolKind::Radio(_) => {
                        shared.apply(cx, t.command);
                        cx.emit(Action::Command(t.command));
                        self.redraw_tool(cx, lay, what);
                    }
                    ToolKind::Drop(opens) => self.open_from(shared, cx, lay, at, what, opens, r, keyboard),
                    ToolKind::Box(c) if c.steps => {}
                    ToolKind::Box(c) | ToolKind::Gallery(c) => self.open_list(shared, cx, lay, at, what, c, r),
                    ToolKind::Slot { .. } | ToolKind::Separator => {}
                }
            }
            What::Arrow(at) => {
                if let ToolKind::Split(opens) = &shared.tool(at).kind {
                    self.open_from(shared, cx, lay, at, what, opens, r, keyboard);
                }
            }
            What::Tile(at, slot) => {
                let n = match piece.look {
                    Look::Tile(n) => n,
                    _ => 1,
                };
                if let Some(item) = shared.tile(at, slot, n) {
                    shared.choose(cx, at, item);
                    self.done(cx);
                }
            }
            What::Expand(at) => {
                // the tiles opened stand on the first one of the gallery
                let tiles: Vec<Rect> = lay.pieces.iter().filter(|p| matches!(p.what, What::Tile(a, _) if a == at)).map(|p| moved(p.rect, (cx.rect[0], cx.rect[1]))).collect();
                if let Some(first) = tiles.first() {
                    crate::popup::open_gallery(shared, cx, at, *first, tiles.len());
                    self.opened(cx, lay, what, Opened::Gallery(at));
                }
            }
            What::Settings(g) => {
                if let Some(c) = shared.group(g).settings {
                    cx.emit(Action::Command(c));
                    self.done(cx);
                }
            }
            What::Collapse => shared.toggle_form(cx),
            What::Close(b) => shared.hide_bar(cx, b),
            What::Toolbars => {
                shared.open_bars_menu(cx, place_of(r, false, false), None);
                self.opened(cx, lay, what, Opened::Menu(None));
            }
            What::MoreTabs => {
                cx.close_owned();
                cx.open(hearing(MenuPopup::new(crate::menus::more_tabs(shared)).named(&cx.env.words.more_tabs)), place_of(r, false, false));
                self.opened(cx, lay, what, Opened::Menu(None));
            }
            What::Group(g) => {
                crate::panel::open_group(shared, cx, g, r);
                self.opened(cx, lay, what, Opened::Panel);
            }
            What::Overflow(b) => {
                crate::panel::open_overflow(shared, cx, b, r, lay.vertical);
                self.opened(cx, lay, what, Opened::Panel);
            }
            _ => {}
        }
    }

    /// Something was done: a popup closes.
    fn done(&self, cx: &mut EventCx<'_>) {
        if self.popup {
            cx.emit(Action::Open(false));
            cx.close();
        }
    }

    pub fn opened(&mut self, cx: &mut EventCx<'_>, lay: &Layout, what: What, kind: Opened) {
        let before = self.open.replace((what, kind));
        if let Some((b, _)) = before {
            self.redraw_tool(cx, lay, b);
        }
        self.redraw_tool(cx, lay, what);
    }

    #[allow(clippy::too_many_arguments)]
    fn open_from(&mut self, shared: &Rc<Shared>, cx: &mut EventCx<'_>, lay: &Layout, at: At, what: What, opens: &Opens, r: Rect, keyboard: bool) {
        let side = lay.vertical;
        match opens {
            Opens::Menu(entries) => {
                let entries = shared.checked_entries(entries);
                let popup = hearing(MenuPopup::new(entries).named(&shared.tool(at).label()).marked(keyboard.then_some(true)));
                cx.close_owned();
                cx.open(popup, place_of(r, side, false));
                self.opened(cx, lay, what, Opened::Menu(Some(at)));
            }
            Opens::Live(live) => {
                let t = shared.tool(at);
                let entries = shared.entries_now(live);
                match shared.open_entries(cx, entries, (t.command, &t.label()), (place_of(r, side, false), r), keyboard) {
                    Some(kind) => self.opened(cx, lay, what, kind),
                    None => self.closed(cx, lay),
                }
            }
            Opens::List(c) => self.open_list(shared, cx, lay, at, what, c, r),
            Opens::Own(own) => {
                cx.close_owned();
                cx.open_boxed(alloc::boxed::Box::new(crate::popup::Frame::new(&shared.tool(at).label())), alloc::vec![own()], place_of(r, side, false));
                self.opened(cx, lay, what, Opened::Own);
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn open_list(&mut self, shared: &Rc<Shared>, cx: &mut EventCx<'_>, lay: &Layout, at: At, what: What, c: &Choice, r: Rect) {
        let list = shared.list(at, c);
        cx.close_owned();
        // under its box, and not under what is written before it
        let r = if !c.caption.is_empty() && !lay.vertical { box_in(cx.env, &Metrics::of(cx.env), c, r) } else { r };
        cx.open(list, place_of(r, lay.vertical, true));
        self.opened(cx, lay, what, Opened::List(at));
    }

    /// What a layer this component opened told.
    pub fn layer(&mut self, shared: &Rc<Shared>, cx: &mut EventCx<'_>, lay: &Layout, action: Action) {
        let Some((what, kind)) = self.open else {
            // one that stayed open after its owner forgot it
            if let Action::Command(c) = action {
                shared.perform(cx, c, None);
            }
            return;
        };
        match (kind, action) {
            (_, Action::Dismiss | Action::Open(false)) => {
                if kind == Opened::Own {
                    cx.close_owned();
                }
                self.closed(cx, lay);
            }
            (Opened::List(at) | Opened::Gallery(at), Action::Select(i)) => {
                if let Some(c) = shared.tool(at).choice() {
                    let item = if kind == Opened::List(at) { rows_name(c, i) } else { Some(i) };
                    if let Some(item) = item {
                        shared.choose(cx, at, item);
                    }
                }
                self.closed(cx, lay);
                self.done(cx);
            }
            (Opened::Menu(at), Action::Command(c)) => {
                let stays = shared.perform(cx, c, at);
                if let Some(kind) = shared.reopened.take() {
                    self.open = Some((what, kind));
                } else if !stays {
                    self.closed(cx, lay);
                    self.done(cx);
                }
            }
            (Opened::List(at) | Opened::Gallery(at), Action::Command(c)) => {
                // one that stays leaves the list open
                let stays = shared.tool(at).choice().is_some_and(|l| l.actions.iter().any(|a| a.command == c && a.stays));
                shared.perform(cx, c, None);
                if !stays {
                    self.closed(cx, lay);
                    self.done(cx);
                }
            }
            // a key of the ribbon, heard by what it opened
            (Opened::Own | Opened::Panel, Action::Command(c)) if c >= BASE => {
                self.closed(cx, lay);
                shared.perform(cx, c, None);
            }
            (Opened::Own, Action::Command(c)) => {
                cx.emit(Action::Command(c));
                cx.close_owned();
                self.closed(cx, lay);
                self.done(cx);
            }
            // what a popup with tools did is done already
            (Opened::Panel, Action::Command(c)) => {
                cx.emit(Action::Command(c));
                self.redraw_tool(cx, lay, what);
                shared.redraw_command(cx, c);
            }
            _ => {}
        }
    }
}

/// Where a layer of a tool goes.
pub(crate) fn place_of(r: Rect, side: bool, wide: bool) -> Layer {
    let anchor = if side { Anchor::Beside(r) } else { Anchor::Below { r, match_width: wide } };
    Layer { anchor, modal: false, light: true, takes_focus: true }
}

/// The name that item `i` of the list of a choice is, headings not counted.
pub(crate) fn rows_name(c: &Choice, i: usize) -> Option<usize> {
    let mut row = 0;
    for name in 0..c.names.len() {
        row += c.titles.iter().filter(|t| t.0 == name).count();
        if row == i {
            return Some(name);
        }
        row += 1;
    }
    None
}

/// The rows of a list of a choice, and which of them are headings.
pub(crate) fn rows_of(c: &Choice) -> (Vec<ListItem>, Vec<usize>, Vec<usize>) {
    let (mut items, mut titles, mut names) = (Vec::new(), Vec::new(), Vec::new());
    for (i, name) in c.names.iter().enumerate() {
        for t in c.titles.iter().filter(|t| t.0 == i) {
            titles.push(items.len());
            items.push(ListItem::from(t.1.as_str()));
            names.push(usize::MAX);
        }
        items.push(ListItem::from(name.as_str()));
        names.push(i);
    }
    (items, titles, names)
}

/// Paints the rows of a list, told by the numbers of the names.
struct Rows {
    names: Vec<usize>,
    painter: Rc<dyn ItemPainter>,
}

impl ItemPainter for Rows {
    fn paint(&self, cx: &mut Paint<'_>, item: &PaintedItem<'_>) -> bool {
        let Some(&index) = self.names.get(item.index).filter(|i| **i != usize::MAX) else { return false };
        self.painter.paint(cx, &PaintedItem { index, ..*item })
    }
}

impl Shared {
    /// The list of a choice.
    pub(crate) fn list(&self, at: At, c: &Choice) -> PopupList {
        let (items, titles, names) = rows_of(c);
        let chosen = self.state(self.tool(at).command).chosen.and_then(|i| names.iter().position(|n| *n == i));
        let painter: Option<Rc<dyn ItemPainter>> = match &c.painter {
            Some(p) => Some(p.clone()),
            None if !c.colors.is_empty() => Some(Rc::new(Swatches(c.colors.clone()))),
            None => None,
        };
        let actions = self.checked_entries(&c.actions);
        let mut list = PopupList::new(items).titles(&titles).selected(chosen).actions(actions).named(&self.tool(at).label());
        list = list.on_key(FORM_KEY.0, FORM_KEY.1, Act::Form.command());
        if let Some(painter) = painter {
            list = list.painter(Rc::new(Rows { names, painter }), c.row, c.width);
        }
        list
    }

    /// The entries of a menu of the app with the state of their commands.
    pub(crate) fn checked_entries(&self, entries: &[MenuEntry]) -> Vec<MenuEntry> {
        entries
            .iter()
            .map(|e| {
                let mut e = e.clone();
                // what the state says, for every command
                if e.is_command() {
                    let state = self.state(e.command);
                    let toggles = self.first_with(e.command).is_some_and(|at| matches!(self.tool(at).kind, ToolKind::Toggle | ToolKind::Check | ToolKind::Radio(_)));
                    e.enabled = state.enabled;
                    e.checked = if toggles { Some(state.on) } else { e.checked.map(|_| state.on) };
                }
                e.submenu = self.checked_entries(&e.submenu);
                e
            })
            .collect()
    }
}
