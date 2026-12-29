// SPDX-License-Identifier: MPL-2.0

//! The tiles of a gallery opened over itself, and the frame of a component of the app.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::Cell;

use uui_controls::draw_icon;
use uui_controls::items::{Pointer, Track};
use uui_core::shape::contains;
use uui_core::*;

use crate::model::ToolKind;
use crate::ribbon::{Act, FORM_KEY, Shared};
use crate::tools::{At, Metrics, tile_width};

/// The frame of a component of the app that a tool opens.
pub(crate) struct Frame {
    name: String,
}

impl Frame {
    pub fn new(name: &str) -> Frame {
        Frame { name: name.into() }
    }
}

impl Widget for Frame {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let pad = cx.px(6);
        let room = ((max.0 - 2 * pad).max(0), (max.1 - 2 * pad).max(0));
        let size = cx.children().into_iter().map(|c| cx.child(c, room)).fold((0, 0), |a, b| (a.0.max(b.0), a.1.max(b.1)));
        (size.0 + 2 * pad, size.1 + 2 * pad)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        let inner = shape::inset(r, cx.px(6));
        for child in cx.kids() {
            cx.place(child, inner);
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let st = cx.state.only(State::ACTIVE);
        cx.part(Part::MenuPopup, r, st);
    }

    fn surface(&self) -> Option<Part> {
        Some(Part::MenuPopup)
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            // the key of the ribbon, that the component of the app did not use
            Event::Key(key, mods) if (key, mods) == FORM_KEY => {
                cx.emit(Action::Command(Act::Form.command()));
                cx.close();
                true
            }
            _ => false,
        }
    }

    fn access(&self) -> Access {
        Access::new(Role::Dialog, &self.name)
    }
}

/// Paints again a popup of the ribbon that shows a command: the gallery.
pub(crate) fn repaint(ui: &mut Ui, layer: NodeId) {
    if ui.get::<Gallery>(layer).is_some() {
        ui.get_mut::<Gallery>(layer);
    }
}

/// Fewest tiles in a row.
const COLUMNS: usize = 4;

/// All the tiles of a gallery, in rows, and its actions below.
struct Gallery {
    shared: Rc<Shared>,
    at: At,
    /// As many as the gallery showed, at least.
    columns: usize,
    /// How many there are, worked out by the measure.
    used: Cell<usize>,
    /// The tiles and then the actions.
    active: usize,
    track: Track,
    /// Scrolls the rows of tiles when they do not fit; the actions stay in sight.
    bar: ScrollBar,
    /// The chosen one was brought into view.
    revealed: bool,
}

/// Opens the gallery of `at` so that its first tile is at `first`.
pub(crate) fn open_gallery(shared: &Rc<Shared>, cx: &mut EventCx<'_>, at: At, first: Rect, shown: usize) {
    let m = Metrics::of(cx.env);
    let edge = m.stroke + m.shape.gallery_pad;
    let count = shared.tool(at).choice().map_or(0, |c| c.names.len());
    // another list of the command may have more names
    let chosen = shared.state(shared.tool(at).command).chosen.unwrap_or(0).min(count.saturating_sub(1));
    let columns = shown.max(COLUMNS);
    let popup = Gallery { shared: shared.clone(), at, columns, used: Cell::new(columns), active: chosen, track: Track::default(), bar: ScrollBar::default(), revealed: false };
    cx.close_owned();
    // the size of a tile is that of the ribbon
    let layer = Layer { anchor: Anchor::At(first[0] - edge, first[1] - edge), modal: false, light: true, takes_focus: true };
    cx.open_boxed(Box::new(popup), Vec::new(), layer);
}

impl Gallery {
    fn choice(&self) -> Option<&crate::model::Choice> {
        match &self.shared.tool(self.at).kind {
            ToolKind::Gallery(c) => Some(c),
            _ => None,
        }
    }

    fn count(&self) -> usize {
        self.choice().map_or(0, |c| c.names.len())
    }

    fn actions(&self) -> usize {
        self.choice().map_or(0, |c| c.actions.len())
    }

    fn tile(&self, env: &Env) -> Extent {
        let m = Metrics::of(env);
        let w = self.choice().map_or(0, |c| tile_width(env, c));
        (w, m.body(env) - 2 * m.shape.gallery_pad)
    }

    fn edge(env: &Env) -> i32 {
        let m = Metrics::of(env);
        m.stroke + m.shape.gallery_pad
    }

    fn rows(&self) -> usize {
        self.count().div_ceil(self.used.get().max(1))
    }

    /// Height of the actions and of the line over them.
    fn foot(&self, env: &Env) -> i32 {
        let Some(c) = self.choice().filter(|c| !c.actions.is_empty()) else { return 0 };
        let (row, sep) = (env.row(Size::MenuItem, TextRole::Body), env.size(Size::MenuSeparator));
        sep + c.actions.iter().map(|a| if a.separator { sep } else { row }).sum::<i32>()
    }

    /// Height of the rows of tiles.
    fn content(&self, env: &Env) -> i32 {
        let gp = Metrics::of(env).shape.gallery_pad;
        self.rows() as i32 * (self.tile(env).1 + gp) - gp
    }

    /// Where the rows of tiles show in a popup at `r`.
    fn view(&self, env: &Env, r: Rect) -> Rect {
        let edge = Gallery::edge(env);
        [r[0] + edge, r[1] + edge, r[2] - edge, (r[3] - edge - self.foot(env)).max(r[1] + edge)]
    }

    /// The bar as it is: before the first event, with the chosen one in view.
    fn scrolled_to_chosen(&self, env: &Env, r: Rect) -> ScrollBar {
        let mut bar = self.bar;
        if !self.revealed && self.active < self.count() {
            let (top, high) = self.row_of(env, self.active);
            bar.show(self.view(env, r), self.content(env), top, top + high);
        }
        bar
    }

    /// The top of the row of tile `i` in the content, and its height.
    fn row_of(&self, env: &Env, i: usize) -> (i32, i32) {
        let (_, h) = self.tile(env);
        let gp = Metrics::of(env).shape.gallery_pad;
        ((i / self.used.get().max(1)) as i32 * (h + gp), h)
    }

    fn tile_rect(&self, env: &Env, r: Rect, i: usize) -> Rect {
        let (w, _) = self.tile(env);
        let gp = Metrics::of(env).shape.gallery_pad;
        let (view, cols) = (self.view(env, r), self.used.get().max(1));
        let (top, h) = self.row_of(env, i);
        let offset = self.scrolled_to_chosen(env, r).now(env).offset(view, self.content(env));
        let (x, y) = (view[0] + (i % cols) as i32 * (w + gp), view[1] + top - offset);
        [x, y, x + w, y + h]
    }

    fn action_rect(&self, env: &Env, r: Rect, k: usize) -> Rect {
        let edge = Gallery::edge(env);
        let row = env.row(Size::MenuItem, TextRole::Body);
        let top = self.view(env, r)[3] + env.size(Size::MenuSeparator);
        let actions = self.choice().map(|c| &c.actions[..]).unwrap_or_default();
        let above: i32 = actions.iter().take(k).map(|a| if a.separator { env.size(Size::MenuSeparator) } else { row }).sum();
        let own = if actions.get(k).is_some_and(|a| a.separator) { env.size(Size::MenuSeparator) } else { row };
        [r[0] + edge, top + above, r[2] - edge, top + above + own]
    }

    fn rect(&self, env: &Env, r: Rect, i: usize) -> Rect {
        if i < self.count() { self.tile_rect(env, r, i) } else { self.action_rect(env, r, i - self.count()) }
    }

    /// Where item `i` is seen: a tile is cut at the view.
    fn seen(&self, env: &Env, r: Rect, i: usize) -> Rect {
        let q = self.rect(env, r, i);
        if i < self.count() { shape::intersect(q, self.view(env, r)) } else { q }
    }

    /// Scrolls so that tile `i` is in view.
    fn reveal(&mut self, cx: &mut EventCx<'_>, i: usize) {
        if i >= self.count() {
            return;
        }
        let (view, content, before) = (self.view(cx.env, cx.rect), self.content(cx.env), self.bar);
        let (top, high) = self.row_of(cx.env, i);
        if self.bar.show(view, content, top, top + high) {
            self.bar.jumped(cx, before.offset(view, content), view, content, view);
            cx.redraw();
        }
    }

    fn total(&self) -> usize {
        self.count() + self.actions()
    }

    fn can(&self, i: usize) -> bool {
        match i.checked_sub(self.count()) {
            None => true,
            Some(k) => self.choice().and_then(|c| c.actions.get(k)).is_some_and(|a| self.shared.state(a.command).enabled && !a.separator),
        }
    }

    fn choose(&mut self, cx: &mut EventCx<'_>, i: usize) {
        match i.checked_sub(self.count()) {
            None => cx.emit(Action::Select(i)),
            Some(k) => {
                let Some(a) = self.choice().and_then(|c| c.actions.get(k)) else { return };
                if !self.can(i) {
                    return;
                }
                cx.emit(Action::Command(a.command));
                if a.stays {
                    cx.redraw();
                    return;
                }
            }
        }
        cx.close();
    }

    fn mark(&mut self, cx: &mut EventCx<'_>, i: usize) {
        let before = core::mem::replace(&mut self.active, i);
        self.reveal(cx, i);
        for j in [before, i] {
            // with the focus mark around it
            let q = self.rect(cx.env, cx.rect, j);
            cx.redraw_in(shape::inset(q, -cx.spill()));
        }
    }

    /// Where an arrow takes the keyboard.
    fn step(&self, key: Key) -> Option<usize> {
        let (i, n, cols) = (self.active, self.count(), self.used.get().max(1));
        let next = match key {
            Key::Left => i.checked_sub(1),
            Key::Right => Some(i + 1),
            Key::Up if i >= n => Some(if i == n { n.checked_sub(1)? } else { i - 1 }),
            Key::Up => i.checked_sub(cols),
            Key::Down if i >= n => Some(i + 1),
            Key::Down => Some(if i + cols < n { i + cols } else { n }),
            Key::Home => Some(0),
            Key::End => Some(self.total().checked_sub(1)?),
            _ => return None,
        }?;
        let back = matches!(key, Key::Left | Key::Up | Key::End);
        let mut at = next;
        loop {
            if at >= self.total() {
                return None;
            }
            if self.can(at) {
                return Some(at);
            }
            at = if back { at.checked_sub(1)? } else { at + 1 };
        }
    }
}

impl Widget for Gallery {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let (w, h) = self.tile(cx.env);
        let gp = Metrics::of(cx.env).shape.gallery_pad;
        let edge = Gallery::edge(cx.env);
        let count = self.count();
        let foot = self.foot(cx.env);
        let mut cols = self.columns.min(count.max(1));
        let wide = |cols: usize| 2 * edge + cols as i32 * (w + gp) - gp;
        // more columns where it would be too high, and fewer where the window is narrow
        while cols < count && 2 * edge + count.div_ceil(cols) as i32 * (h + gp) + foot > max.1 && wide(cols + 1) <= max.0 {
            cols += 1;
        }
        while cols > 1 && wide(cols) > max.0 {
            cols -= 1;
        }
        self.used.set(cols);
        let label = self.choice().map_or(0, |c| c.actions.iter().map(|a| cx.env.width(TextRole::Body, &a.label) + cx.env.size(Size::MenuLead) + cx.env.px(24)).max().unwrap_or(0));
        let whole = 2 * edge + self.content(cx.env) + foot;
        // what does not fit scrolls, with a row in sight at least
        let height = whole.min(max.1.max(2 * edge + h + foot));
        let bar = if whole > height { cx.size(Size::ScrollBar) } else { 0 };
        (wide(cols).max(label + 2 * edge) + bar, height)
    }

    fn surface(&self) -> Option<Part> {
        Some(Part::Common(Common::Gallery { open: true }))
    }

    fn focusable(&self) -> bool {
        true
    }

    fn hoverable(&self) -> bool {
        true
    }

    fn repaints_items(&self) -> bool {
        true
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let base = cx.state.only(State::ACTIVE);
        cx.common(Common::Gallery { open: true }, r, base);
        let Some(c) = self.choice() else { return };
        let chosen = self.shared.state(self.shared.tool(self.at).command).chosen;
        let focused = cx.state.has(State::FOCUSED);
        let (view, content, bar) = (self.view(cx.env, r), self.content(cx.env), self.scrolled_to_chosen(cx.env, r));
        // with what goes around a tile at the sides of the view
        let around = shape::inset(view, -Gallery::edge(cx.env));
        let clip = [around[0], view[1], around[2], view[3]];
        let clip = if bar.thickness(cx.env, view, content) == 0 { around } else { clip };
        cx.in_clips(&[clip], |cx| cx.in_scroll(|cx| {
            for i in 0..c.names.len() {
                let q = self.tile_rect(cx.env, r, i);
                if shape::is_empty(shape::intersect(shape::inset(q, -cx.env.spill()), cx.target.clip())) {
                    continue;
                }
                let st = self
                    .track
                    .state(cx.state, base, i)
                    .when(chosen == Some(i), State::SELECTED)
                    .when(self.active == i && focused, State::FOCUSED.with(State::HOT));
                self.shared.paint_tile(cx, c, i, q, st);
            }
        }));
        bar.paint(cx, view, content);
        if c.actions.is_empty() {
            return;
        }
        let n = c.names.len();
        let first = self.action_rect(cx.env, r, 0);
        let sep = cx.size(Size::MenuSeparator);
        cx.part(MenuPart::Separator.usual(), [first[0], first[1] - sep, first[2], first[1]], base);
        for (k, a) in c.actions.iter().enumerate() {
            let q = self.action_rect(cx.env, r, k);
            if a.separator {
                cx.part(MenuPart::Separator.usual(), q, base);
                continue;
            }
            let st = base.when(!self.can(n + k), State::DISABLED).when(self.track.hot == Some(n + k) || self.active == n + k && focused, State::HOT.with(State::SELECTED));
            cx.part(Part::MenuItem, q, st);
            let color = cx.env.label(Part::MenuItem, st);
            let lead = cx.size(Size::MenuLead);
            if let Some(icon) = a.icon {
                let size = cx.size(Size::Icon).min(q[3] - q[1] - cx.px(2));
                draw_icon(cx.target, icon, [q[0], q[1], q[0] + lead, q[3]], size, color, false);
            }
            cx.env.label_text(cx.target, TextRole::Body, Part::MenuItem, st, &a.label, [q[0] + lead, q[1], q[2], q[3]], Align::Start);
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let r = cx.rect;
        let (view, content) = (self.view(cx.env, r), self.content(cx.env));
        (self.bar, self.revealed) = (self.scrolled_to_chosen(cx.env, r), true);
        self.bar.follow(cx, view, content, event);
        let before = self.bar;
        if !matches!(event, Event::Key(..) | Event::Tick | Event::Focus(_))
            && let Some(used) = self.bar.event(cx.env, view, content, event)
        {
            if used {
                self.bar.jumped(cx, before.offset(view, content), view, content, view);
                cx.redraw();
            }
            return used;
        }
        let rects: Vec<Rect> = (0..self.total()).map(|i| self.seen(cx.env, r, i)).collect();
        let at = |x, y| rects.iter().position(|q| contains(*q, x, y)).filter(|i| self.can(*i));
        let mut track = self.track;
        let pointer = track.follow(cx, event, at, |i| rects.get(i).copied().unwrap_or_default());
        self.track = track;
        if let Some(pointer) = pointer {
            if let Pointer::Activate(i) = pointer {
                self.choose(cx, i);
            }
            return true;
        }
        match event {
            Event::Item(i) if i < self.total() => {
                self.choose(cx, i);
                true
            }
            Event::Access(Some(i), AccessAction::Focus) if i < self.total() => {
                self.mark(cx, i);
                true
            }
            Event::Access(Some(i), AccessAction::Reveal) if i < self.count() => {
                self.reveal(cx, i);
                true
            }
            Event::Key(key, mods) if (key, mods) == FORM_KEY => {
                cx.emit(Action::Command(Act::Form.command()));
                cx.close();
                true
            }
            Event::Key(Key::Enter | Key::Space, _) => {
                self.choose(cx, self.active);
                true
            }
            Event::Key(Key::Tab, _) => {
                cx.emit(Action::Open(false));
                cx.close();
                true
            }
            Event::Key(key, _) => match self.step(key) {
                Some(i) => {
                    self.mark(cx, i);
                    true
                }
                None => matches!(key, Key::Left | Key::Right | Key::Up | Key::Down),
            },
            _ => false,
        }
    }

    fn access(&self) -> Access {
        Access { active_item: Some(self.active), ..Access::new(Role::List, &self.shared.tool(self.at).label()) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let Some(c) = self.choice() else { return Vec::new() };
        let chosen = self.shared.state(self.shared.tool(self.at).command).chosen;
        let n = c.names.len();
        let view = self.view(env, r);
        // one out of view takes Focus and Reveal by its index
        let mut out: Vec<AccessItem> = (0..n)
            .filter(|i| !shape::is_empty(shape::intersect(self.tile_rect(env, r, *i), view)))
            .map(|i| {
                let mut access = Access::new(Role::ListItem, &c.names[i]);
                access.selected = Some(chosen == Some(i));
                access.position = Some((i as u32 + 1, n as u32));
                AccessItem { index: i, rect: shape::intersect(self.tile_rect(env, r, i), view), depth: 0, access }
            })
            .collect();
        for (k, a) in c.actions.iter().enumerate().filter(|a| !a.1.separator) {
            let mut access = Access::new(Role::Button, &a.label);
            access.disabled = !self.shared.state(a.command).enabled;
            out.push(AccessItem { index: n + k, rect: self.action_rect(env, r, k), depth: 0, access });
        }
        out
    }
}
