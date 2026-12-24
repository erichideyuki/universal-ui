// SPDX-License-Identifier: MPL-2.0 AND Apache-2.0
//
// A state as a refinement over the base style, always in one order, is that of
// GPUI (crates/gpui/src/elements/div.rs, `compute_style_internal`), Copyright
// 2022 - 2025 Zed Industries, Inc., Apache-2.0: the text of the licence is in
// ORIGEM.md. This file was changed from it: the code was written here, for a
// tree that is kept, and with states and an order of its own.

//! The component a box becomes in the tree.

use alloc::boxed::Box;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::items::press;
use uui_core::shape::{Brush, Corners, Smoothing, blend_round, blend_stroke, fill_round, inset, intersect, is_empty, mix, shadow, stroke_round};
use uui_core::{
    Access, Action, Animation, Arrange, Checked, ColorRole, Cursor, Effect, Env, Event, EventCx, Extent, Inherited, Measure, Move, NodeId, ONE, Paint, Part, Rect, Rgb, Role, ScrollBar, State,
    UNBOUNDED, Widget, between,
};

use crate::color::Color;
use crate::layout::{HIDDEN, Layout, Noted, Patch, SCROLL, at, solve};
use crate::style::{Look, Surface};
use crate::text::Words;

/// When a [`Look`] is put over the ordinary one. The later ones win.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum When {
    Focus,
    GroupHover,
    Hover,
    Active,
    Disabled,
}

impl When {
    fn holds(self, state: State, group: State) -> bool {
        match self {
            When::Focus => state.has(State::FOCUSED),
            When::GroupHover => group.has(State::HOT) && !state.has(State::DISABLED),
            When::Hover => state.has(State::HOT),
            When::Active => state.has(State::PUSHED),
            When::Disabled => state.has(State::DISABLED),
        }
    }
}

/// What only some boxes have.
#[derive(Clone, Debug, Default)]
pub(crate) struct Extra {
    /// Sorted.
    pub looks: Vec<(When, Look)>,
    /// From a width of the window on, in logical pixels, sorted.
    pub wider: Vec<(i16, Patch)>,
    pub press: Option<Action>,
    pub group: bool,
    pub name: String,
    pub tip: String,
    pub role: Role,
    pub level: Option<u32>,
    /// How its colours go from one state to another; at once without it.
    pub transition: Option<Move>,
    pub checked: Option<bool>,
    focused: bool,
    bar: ScrollBar,
    /// Height of the contents, padding included.
    content: Noted,
}

/// A box in the tree: what [`crate::div`] builds. It is what
/// [`uui_core::Ui::get_mut`] gives for the id of a box; change its style with
/// [`crate::restyle`].
#[derive(Clone, Debug, Default)]
pub struct Styled {
    pub(crate) layout: Layout,
    pub(crate) look: Look,
    /// Those it says, and those together with the ones above it.
    pub(crate) words: Words,
    pub(crate) all_words: Words,
    /// Its container is another box, which looks after its size and its place.
    pub(crate) inside: bool,
    /// Its height does not come from its contents.
    pub(crate) known: Cell<bool>,
    /// What it does with what does not fit, in the width it was arranged for.
    pub(crate) overflow: Cell<u8>,
    pub(crate) extra: Option<Box<Extra>>,
}

impl Styled {
    /// The arrangement in the width the window has now.
    pub(crate) fn layout(&self, env: &Env) -> Layout {
        let mut layout = self.layout;
        for (from, patch) in self.wider() {
            if env.window.0 >= env.px((*from).into()) {
                patch.apply(&mut layout);
            }
        }
        layout
    }

    fn wider(&self) -> &[(i16, Patch)] {
        self.extra.as_ref().map_or(&[], |e| &e.wider)
    }

    fn looks(&self) -> &[(When, Look)] {
        self.extra.as_ref().map_or(&[], |e| &e.looks)
    }

    /// Tells a screen reader that it is on or off ([`crate::Div::checked`]).
    pub fn set_checked(&mut self, on: bool) {
        self.extra().checked = Some(on);
    }

    pub(crate) fn extra(&mut self) -> &mut Extra {
        self.extra.get_or_insert_default()
    }

    pub(crate) fn put_look(&mut self, when: When, look: Look) {
        let looks = &mut self.extra().looks;
        match looks.binary_search_by_key(&when, |l| l.0) {
            Ok(i) => looks[i].1 = look.over(looks[i].1),
            Err(i) => looks.insert(i, (when, look)),
        }
    }

    fn look_at(&self, state: State, group: State) -> Look {
        let group = if self.is_group() { state } else { group };
        self.looks().iter().fold(self.look, |below, (when, look)| if when.holds(state, group) { look.over(below) } else { below })
    }

    /// The background, the veil over it and the line as they are now, each a colour
    /// and how much of it there is.
    fn colors(&self, cx: &mut Paint<'_>, look: &Look) -> [(Rgb, u8); 3] {
        let of = |env: &Env, look: &Look| {
            let one = |c: Color| if c.is_set() { c.get(env) } else { (0, 0) };
            [one(look.back), one(look.tint), if look.line.is_set() { look.line.get(env) } else { (env.style.color(ColorRole::Line), 255) }]
        };
        let end = of(cx.env, look);
        let Some(how) = self.extra.as_ref().and_then(|e| e.transition) else { return end };
        let group = if self.is_group() { cx.state } else { cx.inherited.group };
        let (mut below, mut now) = (self.look, of(cx.env, &self.look));
        for (when, look) in self.looks() {
            let share = cx.share_along(how, *when as u8, Animation::State, when.holds(cx.state, group), cx.rect).clamp(0, ONE);
            if share == 0 {
                continue;
            }
            let over = look.over(below);
            let to = of(cx.env, &over);
            for (now, to) in now.iter_mut().zip(to) {
                *now = blend(*now, to, share);
            }
            if share == ONE {
                below = over;
            }
        }
        now
    }

    /// Nothing of it shows or answers, and its container is of another kind and
    /// does not know: a box hides the ones inside it.
    fn unseen(&self) -> bool {
        !self.inside && self.layout.is(at::INVISIBLE, 1)
    }

    fn is_group(&self) -> bool {
        self.extra.as_ref().is_some_and(|e| e.group)
    }

    fn pressed(&self) -> Option<Action> {
        self.extra.as_ref().filter(|_| !self.unseen()).and_then(|e| e.press)
    }

    fn surfaces(&self) -> impl Iterator<Item = Surface> {
        self.looks().iter().map(|l| l.1).chain([self.look]).filter_map(|l| l.surface)
    }

    /// The rectangle inside the border.
    fn view(&self, env: &Env, layout: &Layout, r: Rect) -> Rect {
        let b = layout.borders(env);
        [r[0] + b[0], r[1] + b[1], (r[2] - b[2]).max(r[0] + b[0]), (r[3] - b[3]).max(r[1] + b[1])]
    }

    fn paint_border(&self, cx: &mut Paint<'_>, (color, alpha): (Rgb, u8), corners: Corners, smooth: Smoothing) {
        // not that of the width of the window: a border drawn is a border arranged
        let b = self.layout(cx.env).borders(cx.env);
        if b == [0; 4] {
            return;
        }
        let r = cx.rect;
        if b[1..].iter().all(|v| *v == b[0]) && (alpha == 255 || !is_square(corners)) {
            return blend_stroke(cx.target, r, corners, b[0], color, alpha, smooth);
        }
        // the sides that are there, straight; the corners belong to top and bottom
        let sides = [
            [r[0], r[1], r[2], r[1] + b[1]],
            [r[0], r[3] - b[3], r[2], r[3]],
            [r[0], r[1] + b[1], r[0] + b[0], r[3] - b[3]],
            [r[2] - b[2], r[1] + b[1], r[2], r[3] - b[3]],
        ];
        for side in sides {
            blend_round(cx.target, side, Corners::NONE, color, alpha, Smoothing::Hard);
        }
    }

    /// The mark of the keyboard focus is one of the look for it, or the one the
    /// theme draws with its background: when it has one, and nothing covers it.
    fn own_focus(&self, cx: &Paint<'_>, look: &Look) -> bool {
        let covers = |c: Color| c.is_set() && c.get(cx.env).1 == 255;
        let clear = inset(cx.rect, cx.px(4));
        self.looks().iter().any(|l| l.0 == When::Focus)
            || (look.surface.is_some_and(Surface::shows_focus)
                && !covers(look.back)
                && !covers(look.tint)
                && cx.child_rects.iter().all(|r| is_empty(*r) || intersect(*r, clear) == *r))
    }

    /// The mark of the keyboard focus, inside the box.
    fn paint_focus(&self, cx: &mut Paint<'_>, look: &Look, corners: Corners, smooth: Smoothing) {
        if is_square(corners) && smooth == Smoothing::Hard {
            // the dotted line of the older systems
            return cx.part(Part::FocusRect, inset(cx.rect, cx.px(1)), State::NONE);
        }
        // the accent may not show on a background with a colour of its own
        let plain = !look.back.is_set() || matches!(look.back.role(), Some(ColorRole::Window | ColorRole::View | ColorRole::SideBar | ColorRole::Backdrop));
        let text = look.text.is_set().then(|| look.text.solid(cx.env)).or(cx.inherited.text);
        let color = if plain { cx.color(ColorRole::Accent) } else { text.unwrap_or_else(|| cx.color(ColorRole::Text)) };
        stroke_round(cx.target, cx.rect, corners, cx.env.stroke(2), color, smooth);
    }

    /// Paints the shadow where the box will not cover it.
    fn paint_shadow(&self, cx: &mut Paint<'_>, look: &Look, corners: Corners) {
        let (blur, down, alpha) = shadow_in(cx.env, look.shadow());
        let r = cx.rect;
        // the largest radius, which the rest of the box has inside
        let radius = [corners.tl, corners.tr, corners.br, corners.bl].into_iter().max().unwrap_or(0).min((r[2] - r[0]).min(r[3] - r[1]) / 2);
        let (outer, inner) = (inset(r, -blur - down), inset(r, radius));
        let clip = cx.target.clip();
        let opaque = look.surface.is_some() || (look.back.is_set() && look.back.get(cx.env).1 == 255);
        let bands = if opaque && !is_empty(inner) {
            [
                [outer[0], outer[1], outer[2], inner[1]],
                [outer[0], inner[1], inner[0], inner[3]],
                [inner[2], inner[1], outer[2], inner[3]],
                [outer[0], inner[3], outer[2], outer[3]],
            ]
        } else {
            [outer, [0; 4], [0; 4], [0; 4]]
        };
        for band in bands {
            let band = intersect(band, clip);
            if !is_empty(band) {
                cx.target.set_clip(band);
                shadow(cx.target, r, radius, blur, down, alpha);
            }
        }
        cx.target.set_clip(clip);
    }
}

/// From one colour to another; one that is not there takes the colour of the other.
fn blend(a: (Rgb, u8), b: (Rgb, u8), share: i32) -> (Rgb, u8) {
    if share == ONE || a == b {
        return b;
    }
    let color = match (a.1, b.1) {
        (0, _) => b.0,
        (_, 0) => a.0,
        _ => mix(a.0, b.0, ((share * 255 + ONE / 2) >> 16) as u8),
    };
    (color, between(a.1.into(), b.1.into(), share) as u8)
}

fn is_square(corners: Corners) -> bool {
    [corners.tl, corners.tr, corners.br, corners.bl] == [0; 4]
}

/// Blur, offset and strength in this theme: a theme without shadows, or with
/// the hard edges of the older systems, has none, and none goes farther than
/// the engine paints again.
fn shadow_in(env: &Env, (blur, down, alpha): (i32, i32, u8)) -> (i32, i32, u8) {
    if blur == 0 || env.style.effect(Effect::Shadow) == 0 || env.style.effect(Effect::Smooth) == 0 {
        return (0, 0, 0);
    }
    let most = env.spill();
    let down = env.px(down).min(most / 2);
    (env.px(blur).min(most - down), down, alpha)
}

impl Widget for Styled {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let me = self.layout(cx.env);
        let of = (max.0 < UNBOUNDED).then_some(max.0);
        let edges = me.inner(cx.env, of);
        let (x, y) = (edges[0] + edges[2], edges[1] + edges[3]);
        let inner = of.map(|w| (w - x).max(0));
        // a box around asks for the width alone, or for the height in a width
        // it has already chosen
        let (width, height) = match (inner, max.1) {
            (None, 0) => (Some(crate::layout::width(cx, &me, UNBOUNDED)), 0),
            (Some(w), _) if !self.inside => (Some(crate::layout::width(cx, &me, w).min(w)), solve(cx, &me, (inner, None), false).size.1),
            _ => {
                let size = solve(cx, &me, (inner, None), false).size;
                (Some(size.0), size.1)
            }
        };
        let height = height + y;
        // in a container of another kind it scrolls in what there is
        let height = if me.is(at::OVERFLOW, SCROLL) && !self.inside { height.min(max.1) } else { height };
        (width.unwrap_or(0) + x, height)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let me = self.layout(cx.env);
        self.overflow.set(me.bytes[at::OVERFLOW]);
        if self.unseen() {
            return;
        }
        let view = self.view(cx.env, &me, r);
        let edges = me.inner(cx.env, Some(r[2] - r[0]));
        let (left, top) = (r[0] + edges[0], r[1] + edges[1]);
        let (width, height) = ((r[2] - edges[2] - left).max(0), (r[3] - edges[3] - top).max(0));
        // another container does not tell whether it chose the height: it did
        // when it is not the one of the contents
        let known = if self.inside { self.known.get() } else { solve(cx, &me, (Some(width), None), false).size.1 != height };
        let mut solved = solve(cx, &me, (Some(width), Some(height)), known);
        let mut up = 0;
        if me.is(at::OVERFLOW, SCROLL)
            && let Some(extra) = &self.extra
        {
            let around = r[3] - r[1] - height - (r[3] - r[1] - (view[3] - view[1]));
            let thick = extra.bar.thickness(cx.env, view, solved.extent() + around);
            if thick > 0 {
                solved = solve(cx, &me, (Some((width - thick).max(0)), Some(height)), known);
            }
            let content = solved.extent() + around;
            extra.content.set(content);
            up = extra.bar.glide_to(cx, view, content);
        }
        for (id, c, known) in solved.placed() {
            if cx.widget::<Styled>(id).is_some_and(|v| v.known.replace(known) != known) {
                cx.arrange_again(id);
            }
            cx.place(id, [left + c[0], top + c[1] - up, left + c[2], top + c[3] - up]);
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        if self.unseen() {
            return;
        }
        let look = self.look_at(cx.state, cx.inherited.group);
        // the farthest shadow of all its states, so that a hover paints it all
        let far = self.looks().iter().map(|l| l.1).chain([self.look]).map(|l| shadow_in(cx.env, l.shadow())).map(|(blur, down, _)| blur + down).max().unwrap_or(0);
        if far > 0 {
            cx.reaches(inset(cx.rect, -far));
        }
        let (corners, r) = (look.radii(cx.env), cx.rect);
        let smooth = if cx.env.style.effect(Effect::Smooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth };
        if shadow_in(cx.env, look.shadow()).0 > 0 {
            self.paint_shadow(cx, &look, corners);
        }
        if let Some(surface) = look.surface {
            // what cannot be pressed does not light up
            let state = if self.pressed().is_some() { cx.state } else { cx.state.at_rest() };
            let state = if self.own_focus(cx, &look) { state } else { state.without(State::FOCUSED) };
            cx.common(surface.part(), r, state);
        }
        let [back, tint, line] = self.colors(cx, &look);
        for veil in [back, tint] {
            match veil {
                (_, 0) => {}
                (color, 255) => fill_round(cx.target, r, corners, Brush::Solid(color), smooth),
                (color, alpha) => blend_round(cx.target, r, corners, color, alpha, smooth),
            }
        }
        if !self.clips() {
            self.paint_border(cx, line, corners, smooth);
        }
    }

    fn paint_over(&self, cx: &mut Paint<'_>) {
        // over what is inside, which may cover it
        let focus = cx.state.has(State::FOCUSED) && self.pressed().is_some();
        if self.unseen() || !(focus || self.clips()) {
            return;
        }
        let look = self.look_at(cx.state, cx.inherited.group);
        let corners = look.radii(cx.env);
        let smooth = if cx.env.style.effect(Effect::Smooth) == 0 { Smoothing::Hard } else { Smoothing::Smooth };
        if let Some(extra) = &self.extra
            && self.layout(cx.env).is(at::OVERFLOW, SCROLL)
        {
            let view = self.view(cx.env, &self.layout(cx.env), cx.rect);
            // a box narrower than the bar
            let clip = cx.target.clip();
            cx.target.set_clip(intersect(clip, view));
            // the thumb goes along
            extra.bar.glide(cx, view, extra.content.get(), extra.bar.strip(cx.env, view, extra.content.get()));
            extra.bar.paint(cx, view, extra.content.get());
            cx.target.set_clip(clip);
        }
        if self.clips() {
            // what is inside is cut at the outer edge
            let line = self.colors(cx, &look)[2];
            self.paint_border(cx, line, corners, smooth);
        }
        if focus && !self.own_focus(cx, &look) {
            self.paint_focus(cx, &look, corners, smooth);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let layout = self.layout(cx.env);
        let view = self.view(cx.env, &layout, cx.rect);
        let Some(extra) = &mut self.extra else { return false };
        if let Event::Focus(on) = event {
            extra.focused = on;
        }
        if layout.is(at::OVERFLOW, SCROLL) {
            let content = extra.content.get();
            if let Event::Reveal(r) = event {
                let top = view[1] - extra.bar.offset(view, content);
                if extra.bar.show(view, content, r[1] - top, r[3] - top) {
                    cx.rearrange();
                    cx.redraw_in(extra.bar.strip(cx.env, view, content));
                }
                return true;
            }
            extra.bar.follow(cx, view, content, event);
            if let Some(used) = extra.bar.event(cx.env, view, content, event) {
                cx.rearrange();
                // the thumb may be held now, or not any more
                cx.redraw_in(extra.bar.strip(cx.env, view, content));
                return used;
            }
        }
        let Some(action) = extra.press else { return false };
        // keys that a child did not use pass through here and are not ours
        if matches!(event, Event::Key(..)) && !extra.focused {
            return false;
        }
        let Some(activate) = press(cx, event) else { return false };
        if activate {
            cx.emit(action);
        }
        true
    }

    fn focusable(&self) -> bool {
        self.pressed().is_some()
    }

    fn hoverable(&self) -> bool {
        self.focusable() || self.is_group() || self.overflow.get() == SCROLL || self.looks().iter().any(|l| matches!(l.0, When::Hover | When::Active))
    }

    fn cursor_in(&self, state: State, _: Rect, _: i32, _: i32) -> Option<Cursor> {
        if self.unseen() {
            return None;
        }
        // the pointer is over it, and so over a group around it
        let look = self.look_at(state, State::HOT);
        look.cursor.or(self.pressed().map(|_| if state.has(State::DISABLED) { Cursor::Arrow } else { Cursor::Hand }))
    }

    fn clips(&self) -> bool {
        matches!(self.overflow.get(), HIDDEN | SCROLL)
    }

    fn scrolls(&self) -> bool {
        self.overflow.get() == SCROLL
    }

    fn card_under(&self, _: &Env, _: Rect, _: NodeId) -> bool {
        matches!(self.look.surface, Some(Surface::Card(_)))
    }

    fn inherit(&self, env: &Env, state: State, from: Inherited) -> Inherited {
        let look = self.look_at(state, from.group);
        let text = match look.surface {
            _ if state.has(State::DISABLED) && !self.looks().iter().any(|(w, l)| *w == When::Disabled && l.text.is_set()) => {
                Some(look.surface.filter(|s| s.colors_text()).map_or_else(|| env.style.color(ColorRole::TextDisabled), |s| env.label(Part::Common(s.part()), state)))
            }
            _ if look.text.is_set() => Some(look.text.solid(env)),
            Some(s) if s.colors_text() => Some(env.label(Part::Common(s.part()), state)),
            _ => from.text,
        };
        Inherited { text, group: if self.is_group() { state.only(State::HOT.with(State::PUSHED)) } else { from.group } }
    }

    fn tints_children(&self) -> bool {
        self.is_group() || self.looks().iter().any(|l| l.1.text.is_set()) || self.surfaces().any(Surface::colors_text)
    }

    fn tip(&self) -> Option<&str> {
        self.extra.as_ref().map(|e| e.tip.as_str()).filter(|t| !t.is_empty() && !self.unseen())
    }

    fn named_by_content(&self) -> bool {
        self.pressed().is_some() || self.extra.as_ref().is_some_and(|e| e.level.is_some())
    }

    fn access(&self) -> Access {
        let Some(extra) = self.extra.as_ref().filter(|_| !self.unseen()) else { return Access::default() };
        let role = match extra.role {
            Role::None if extra.press.is_some() => Role::Button,
            Role::None if extra.level.is_some() => Role::Heading,
            Role::None if !extra.name.is_empty() => Role::Group,
            role => role,
        };
        Access { level: extra.level, checked: extra.checked.map(Checked::from), ..Access::new(role, &extra.name) }
    }
}
