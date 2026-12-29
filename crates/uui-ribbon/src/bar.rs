// SPDX-License-Identifier: MPL-2.0

//! A toolbar: docked in a row or a column, one with its row when locked, or loose over the document; and how it is
//! moved.

use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

use uui_core::shape::{contains, inset, intersect, is_empty};
use uui_core::*;
use uui_overlays::MenuPopup;

use crate::fit;
use crate::model::{Opens, ToolKind};
use crate::place::{DropAt, Loose, Place, Sight, drop_at};
use crate::ribbon::{Ribbon, Shared, bar_of, moved};
use crate::tools::{At, Glyph, Host, Layout, Look, Metrics, Piece, What, box_width};

/// A toolbar being moved by the pointer.
#[derive(Clone, Debug)]
pub(crate) struct Drag {
    pub bar: usize,
    /// Where it was pressed.
    pub from: (i32, i32),
    /// From its corner to the pointer.
    pub offset: (i32, i32),
    /// Its corner now, from that of the ribbon.
    pub at: (i32, i32),
    /// The pointer went far enough: it moves.
    pub moving: bool,
    pub drop: Option<(DropAt, Rect, bool)>,
    /// Ctrl was held at the press: it stays loose.
    pub loose: bool,
}

/// One thing of a toolbar: a tool, or a line.
#[derive(Clone, Copy)]
struct Item {
    at: Option<At>,
    size: i32,
}

/// The tools of the toolbars `unit`, with what each takes along its toolbar.
fn items(shared: &Shared, env: &mut Env, m: &Metrics, unit: &[usize], vertical: bool) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    for &b in unit {
        for &g in &shared.bars[b].groups {
            if !out.is_empty() {
                out.push(Item { at: None, size: m.shape.separator[0] });
            }
            for (i, t) in shared.group(g).tools.iter().enumerate() {
                let size = match &t.kind {
                    ToolKind::Separator => {
                        out.push(Item { at: None, size: m.shape.separator[0] });
                        continue;
                    }
                    ToolKind::Split(_) if vertical => m.tool + m.shape.arrow - m.stroke,
                    ToolKind::Split(_) => m.wide + m.shape.arrow - m.stroke,
                    _ if vertical => m.tool,
                    ToolKind::Drop(_) => m.wide + m.shape.arrow,
                    ToolKind::Box(c) | ToolKind::Gallery(c) => box_width(env, m, c),
                    _ => m.wide,
                };
                out.push(Item { at: Some((g, i)), size });
            }
        }
    }
    // no line at the ends, nor two together
    out.dedup_by(|a, b| a.at.is_none() && b.at.is_none());
    while out.last().is_some_and(|i| i.at.is_none()) {
        out.pop();
    }
    while out.first().is_some_and(|i| i.at.is_none()) {
        out.remove(0);
    }
    out
}

/// Adds the parts of the tool `at`, at `(x, y)`, `across` wide across the toolbar.
pub(crate) fn tool_pieces(shared: &Shared, m: &Metrics, at: At, vertical: bool, (x, y): (i32, i32), size: i32, out: &mut Vec<Piece>) {
    let t = shared.tool(at);
    let what = What::Tool(at);
    if vertical {
        let right = x + m.wide;
        match &t.kind {
            ToolKind::Split(_) => {
                out.push(Piece { what, rect: [x, y, right, y + m.tool], look: Look::MainColumn });
                out.push(Piece { what: What::Arrow(at), rect: [x, y + m.tool - m.stroke, right, y + size], look: Look::Side(true) });
            }
            _ => out.push(Piece { what, rect: [x, y, right, y + size], look: Look::Small { drop: false } }),
        }
        return;
    }
    let bottom = y + m.tool;
    match &t.kind {
        ToolKind::Split(_) => {
            out.push(Piece { what, rect: [x, y, x + m.wide, bottom], look: Look::Main });
            out.push(Piece { what: What::Arrow(at), rect: [x + m.wide - m.stroke, y, x + size, bottom], look: Look::Side(false) });
        }
        ToolKind::Box(_) | ToolKind::Gallery(_) => out.push(Piece { what, rect: [x, y, x + size, bottom], look: Look::Box }),
        kind => {
            let drop = matches!(kind, ToolKind::Drop(Opens::Menu(_) | Opens::List(_) | Opens::Own(_)));
            out.push(Piece { what, rect: [x, y, x + size, bottom], look: Look::Small { drop } });
        }
    }
}

/// All that a toolbar is along its row that is not its tools.
fn fixed(m: &Metrics, handle: bool) -> i32 {
    let p = m.shape.bar_pad;
    p[0] + p[2] + if handle { m.shape.handle[0] + m.shape.handle[2] } else { 0 }
}

/// The length of the toolbars `unit` with all their tools.
pub(crate) fn whole(shared: &Shared, env: &mut Env, m: &Metrics, unit: &[usize], vertical: bool) -> i32 {
    let bar = fit_bar(shared, env, m, unit, vertical, true);
    bar.size(bar.items.len())
}

pub(crate) fn fit_bar(shared: &Shared, env: &mut Env, m: &Metrics, unit: &[usize], vertical: bool, handle: bool) -> fit::Bar {
    let items = items(shared, env, m, unit, vertical).iter().map(|i| fit::Item { size: i.size, separator: i.at.is_none() }).collect();
    fit::Bar { fixed: fixed(m, handle), more: m.more() + m.shape.gap, gap: m.shape.gap, items }
}

/// A rectangle given as along and across the toolbar.
fn turned(vertical: bool, a0: i32, c0: i32, a1: i32, c1: i32) -> Rect {
    if vertical { [c0, a0, c1, a1] } else { [a0, c0, a1, c1] }
}

/// The parts of a docked toolbar with the first `shown` of its items; `fill` is the length it takes when that is all
/// the row.
#[allow(clippy::too_many_arguments)]
pub(crate) fn layout(shared: &Shared, env: &mut Env, m: &Metrics, unit: &[usize], shown: usize, vertical: bool, handle: bool, fill: Option<i32>) -> Layout {
    let items = items(shared, env, m, unit, vertical);
    let pad = m.shape.bar_pad;
    // across the toolbar: the space before and after, and the tools
    let (c0, cross) = if vertical { (pad[1], m.wide) } else { (pad[1], m.tool) };
    let c1 = pad[3];
    let mut lay = Layout { vertical, ..Layout::default() };
    let mut a = pad[0];
    if handle {
        lay.pieces.push(Piece { what: What::Handle(unit[0]), rect: turned(vertical, a, c0, a + m.shape.handle[0], c0 + cross), look: Look::Handle });
        a += m.shape.handle[0] + m.shape.handle[2];
    }
    for (i, item) in items.iter().take(shown).enumerate() {
        if i > 0 {
            a += m.shape.gap;
        }
        match item.at {
            Some(at) => {
                let (x, y) = if vertical { (c0, a) } else { (a, c0) };
                tool_pieces(shared, m, at, vertical, (x, y), item.size, &mut lay.pieces);
            }
            None => {
                let long = m.shape.separator[1].min(cross);
                let c = c0 + (cross - long) / 2;
                lay.decos.push(crate::tools::Deco::Separator(turned(vertical, a, c, a + item.size, c + long)));
            }
        }
        a += item.size;
    }
    if shown < items.len() {
        a += if shown > 0 { m.shape.gap } else { 0 };
        lay.pieces.push(Piece { what: What::Overflow(unit[0]), rect: turned(vertical, a, c0, a + m.more(), c0 + cross), look: Look::Glyph(Glyph::Overflow) });
        a += m.more();
    }
    let along = (a + pad[2]).max(fill.unwrap_or(0));
    let across = c0 + cross + c1;
    lay.size = if vertical { (across, along) } else { (along, across) };
    lay.shown = shown;
    lay
}

/// The tools that are behind the », from the `shown`th on, across and in rows.
pub(crate) fn overflow(shared: &Shared, env: &mut Env, m: &Metrics, unit: &[usize], shown: usize) -> Layout {
    let all = items(shared, env, m, unit, false);
    let mut from = shown.min(all.len());
    while all.get(from).is_some_and(|i| i.at.is_none()) {
        from += 1;
    }
    let rest = &all[from..];
    let fit: Vec<fit::Item> = rest.iter().map(|i| fit::Item { size: i.size, separator: i.at.is_none() }).collect();
    let pad = env.px(4);
    let rows = fit::wrap(&fit, m.shape.gap, env.px(240));
    let mut lay = Layout::default();
    let (mut y, mut width) = (pad, 0);
    for row in &rows {
        let mut x = pad;
        for i in row.clone() {
            if i > row.start {
                x += m.shape.gap;
            }
            match rest[i].at {
                Some(at) => tool_pieces(shared, m, at, false, (x, y), rest[i].size, &mut lay.pieces),
                None => {
                    let long = m.shape.separator[1].min(m.tool);
                    let top = y + (m.tool - long) / 2;
                    lay.decos.push(crate::tools::Deco::Separator([x, top, x + rest[i].size, top + long]));
                }
            }
            x += rest[i].size;
        }
        width = width.max(x);
        y += m.tool + m.shape.gap;
    }
    lay.size = (width + pad, y - m.shape.gap + pad);
    lay
}

/// The parts of a loose toolbar whose tools take at most `width` across.
pub(crate) fn loose(shared: &Shared, env: &mut Env, m: &Metrics, b: usize, width: i32) -> Layout {
    let items = items(shared, env, m, &[b], false);
    let fit: Vec<fit::Item> = items.iter().map(|i| fit::Item { size: i.size, separator: i.at.is_none() }).collect();
    let rows = fit::wrap(&fit, m.shape.gap, width);
    let taken = |r: &core::ops::Range<usize>| fit[r.clone()].iter().map(|i| i.size).sum::<i32>() + m.shape.gap * (r.len() as i32 - 1).max(0);
    let [close_w, close_h] = m.shape.loose_close;
    let border = m.shape.loose_border;
    let pad = m.shape.loose_pad;
    let inner = rows.iter().map(taken).max().unwrap_or(0).max(close_w * 3);
    let w = inner + pad[0] + pad[2] + 2 * border;
    let title = m.loose_title;
    let mut lay = Layout::default();
    let close_x = w - border - m.stroke - close_w;
    lay.pieces.push(Piece { what: What::Title(b), rect: [border, border, close_x, border + title], look: Look::Title });
    let y = border + (title - close_h) / 2;
    lay.pieces.push(Piece { what: What::Close(b), rect: [close_x, y, close_x + close_w, y + close_h], look: Look::Close });
    let mut y = border + title + pad[1];
    for row in &rows {
        let mut x = border + pad[0];
        for i in row.clone() {
            if i > row.start {
                x += m.shape.gap;
            }
            match items[i].at {
                Some(at) => tool_pieces(shared, m, at, false, (x, y), items[i].size, &mut lay.pieces),
                None => {
                    let long = m.shape.separator[1].min(m.tool);
                    let top = y + (m.tool - long) / 2;
                    lay.decos.push(crate::tools::Deco::Separator([x, top, x + items[i].size, top + long]));
                }
            }
            x += items[i].size;
        }
        y += m.tool + m.shape.gap;
    }
    let rows_h = if rows.is_empty() { 0 } else { y - m.shape.gap - (border + title + pad[1]) };
    lay.size = (w, 2 * border + title + pad[1] + rows_h + pad[3]);
    lay.edge = env.px(5);
    lay
}

/// One toolbar.
pub(crate) struct Bar {
    shared: Rc<Shared>,
    index: usize,
    host: Host,
    /// The end side of a loose one is dragged.
    reshaping: bool,
}

impl Bar {
    pub fn new(shared: Rc<Shared>, index: usize) -> Bar {
        Bar { shared, index, host: Host::default(), reshaping: false }
    }

    fn layout(&self) -> Rc<Layout> {
        self.shared.geo.borrow().layouts.get(self.index).cloned().unwrap_or_default()
    }

    fn is_loose(lay: &Layout) -> bool {
        lay.pieces.first().is_some_and(|p| matches!(p.what, What::Title(_)))
    }

    fn carried(&self) -> bool {
        self.shared.carried.borrow().as_ref().is_some_and(|c| c.0 == self.index)
    }

    fn dragged(&self) -> bool {
        self.shared.drag.borrow().as_ref().is_some_and(|d| d.bar == self.index && d.moving)
    }

    /// The toolbar of the tool under a point, for the menu.
    fn under(&self, env: &Env, lay: &Layout, r: Rect, x: i32, y: i32) -> usize {
        let line = env.stroke(1);
        let hit = lay.pieces.iter().find(|p| contains(moved(p.hit(line), (r[0], r[1])), x, y));
        match hit.map(|p| p.what) {
            Some(What::Tool(at) | What::Arrow(at)) => self.shared.bars.iter().position(|b| b.groups.contains(&at.0)).unwrap_or(self.index),
            Some(w) => bar_of(w).unwrap_or(self.index),
            None => self.index,
        }
    }

    /// The point is on the end side of a loose one, clear of its button.
    fn resize_edge(&self, lay: &Layout, r: Rect, x: i32, y: i32) -> bool {
        let close = lay.pieces.iter().any(|p| matches!(p.what, What::Close(_)) && contains(moved(p.rect, (r[0], r[1])), x, y));
        Bar::is_loose(lay) && !self.shared.locked.get() && x >= r[2] - lay.edge && x < r[2] && !close
    }

    /// The keyboard takes it, to carry it with the arrows.
    fn pick_up(&mut self, cx: &mut EventCx<'_>) {
        let before = self.shared.arrangement.borrow().clone();
        *self.shared.carried.borrow_mut() = Some((self.index, before));
        *self.shared.said.borrow_mut() = self.shared.bars[self.index].label.clone();
        self.shared.touch(cx);
        cx.redraw();
        cx.relayout();
    }

    /// The name of the title and the handle carry it.
    fn holds(&self, lay: &Layout, r: Rect, x: i32, y: i32) -> bool {
        !self.shared.locked.get() && lay.pieces.iter().any(|p| matches!(p.what, What::Handle(_) | What::Title(_)) && contains(moved(p.rect, (r[0], r[1])), x, y))
    }

    fn logical(env: &Env, v: i32) -> i32 {
        env.scale().logical(v)
    }

    /// Ends a drag: the toolbar stays where the line was, or loose.
    fn drop_bar(&mut self, cx: &mut EventCx<'_>, done: bool) {
        let Some(d) = self.shared.drag.borrow_mut().take() else { return };
        if !d.moving {
            return;
        }
        if done {
            let id = &self.shared.bars[d.bar].id;
            match d.drop {
                Some((to, ..)) => {
                    self.shared.arrangement.borrow_mut().dock(id, to);
                    self.raise_loose(cx);
                }
                None => {
                    let width = self.shared.arrangement.borrow().loose_width(id);
                    let at = Loose { x: Bar::logical(cx.env, d.at.0), y: Bar::logical(cx.env, d.at.1), width };
                    self.shared.arrangement.borrow_mut().let_loose(id, at);
                }
            }
            self.shared.tell(cx.env, d.bar);
            self.shared.changed(cx);
        } else {
            self.raise_loose(cx);
            self.shared.touch(cx);
            cx.relayout();
        }
    }

    /// The loose ones are over the docked ones.
    fn raise_loose(&self, cx: &mut EventCx<'_>) {
        self.shared.restack(|n| cx.raise(n));
    }

    fn follow_drag(&mut self, cx: &mut EventCx<'_>, x: i32, y: i32) -> bool {
        let Some(mut d) = self.shared.drag.borrow().clone() else { return false };
        let origin = self.shared.origin(cx);
        if !d.moving {
            if (x - d.from.0).abs().max((y - d.from.1).abs()) < cx.px(4) {
                return true;
            }
            let lay = self.layout();
            let r = cx.rect;
            d.offset = if Bar::is_loose(&lay) {
                (d.from.0 - r[0], d.from.1 - r[1])
            } else {
                let m = Metrics::of(cx.env);
                let width = cx.px(self.shared.arrangement.borrow().loose_width(&self.shared.bars[self.index].id));
                let w = loose(&self.shared, cx.env, &m, self.index, width).size.0;
                ((d.from.0 - r[0] + cx.px(8)).min(w - cx.px(24)), cx.px(9))
            };
            d.moving = true;
            self.host.track = Default::default();
            self.shared.touch(cx);
            cx.raise(cx.id);
            cx.relayout();
        }
        d.at = (x - origin.0 - d.offset.0, y - origin.1 - d.offset.1);
        d.drop = if d.loose {
            None
        } else {
            let sides = Ribbon::sides(&self.shared, self.index);
            let env = &*cx.env;
            drop_at((x - origin.0, y - origin.1), &sides, |v| env.px(v))
        };
        *self.shared.drag.borrow_mut() = Some(d);
        cx.rearrange();
        true
    }

    /// The arrows carry it: one step.
    fn carry(&mut self, cx: &mut EventCx<'_>, across: i32, down: i32) {
        let origin = self.shared.origin(cx);
        let (w, h, top) = {
            let geo = self.shared.geo.borrow();
            (geo.size.0, geo.size.1, geo.strip[3])
        };
        let l = |v| Bar::logical(cx.env, v);
        let r = cx.rect;
        let sight = Sight {
            bar: [l(r[0] - origin.0), l(r[1] - origin.1), l(r[2] - origin.0), l(r[3] - origin.1)],
            room: [0, l(top), l(w), l(h)],
        };
        let id = self.shared.bars[self.index].id.clone();
        self.shared.arrangement.borrow_mut().carry(&id, across, down, sight);
        self.raise_loose(cx);
        self.shared.tell(cx.env, self.index);
        self.shared.touch(cx);
        cx.relayout();
    }

    /// Ends the carrying by keyboard; `keep` false takes it back.
    fn put_down(&mut self, cx: &mut EventCx<'_>, keep: bool) {
        let Some((_, before)) = self.shared.carried.borrow_mut().take() else { return };
        if !keep {
            *self.shared.arrangement.borrow_mut() = before;
        }
        self.shared.tell(cx.env, self.index);
        self.shared.changed(cx);
    }

    fn keys(&mut self, cx: &mut EventCx<'_>, lay: &Layout, key: Key, mods: Mods) -> Option<bool> {
        if self.shared.drag.borrow().is_some() {
            if key == Key::Escape {
                self.drop_bar(cx, false);
                return Some(true);
            }
            return None;
        }
        if self.carried() {
            match key {
                Key::Left => self.carry(cx, -1, 0),
                Key::Right => self.carry(cx, 1, 0),
                Key::Up => self.carry(cx, 0, -1),
                Key::Down => self.carry(cx, 0, 1),
                Key::Enter | Key::Space => self.put_down(cx, true),
                Key::Escape => self.put_down(cx, false),
                Key::Tab => {
                    self.put_down(cx, true);
                    return Some(false);
                }
                _ => {}
            }
            return Some(true);
        }
        let here = self.host.at(&self.shared, lay);
        let holding = lay.pieces.get(here).is_some_and(|p| matches!(p.what, What::Handle(_) | What::Title(_)));
        if holding && matches!(key, Key::Enter | Key::Space) && !self.shared.locked.get() && !(mods.ctrl || mods.alt || mods.meta) {
            self.pick_up(cx);
            return Some(true);
        }
        if key == Key::Function(10) && mods.shift {
            let r = lay.pieces.get(here).map_or(cx.rect, |p| moved(p.rect, (cx.rect[0], cx.rect[1])));
            let of = self.under(cx.env, lay, cx.rect, r[0], r[1]);
            self.host.closed(cx, lay);
            self.shared.open_bars_menu(cx, Layer { anchor: Anchor::Below { r, match_width: false }, modal: false, light: true, takes_focus: true }, Some(of));
            return Some(true);
        }
        None
    }
}

impl Widget for Bar {
    fn measure(&self, _: &mut Measure<'_>, max: Extent) -> Extent {
        let size = self.layout().size;
        (size.0.min(max.0), size.1.min(max.1))
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let lay = self.layout();
        let m = Metrics::of(cx.env);
        let r = cx.rect;
        let still = cx.state.at_rest();
        let part = if Bar::is_loose(&lay) { Common::LooseBar { title: m.loose_title } } else { Common::MovableBar { whole: self.shared.locked.get() } };
        cx.common(part, r, still);
        self.host.paint(&self.shared, cx, &m, &lay, r);
        if self.carried() {
            cx.part(Part::FocusRect, inset(r, cx.env.stroke(1)), still.with(State::FOCUSED));
        }
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let lay = self.layout();
        let r = cx.rect;
        match event {
            Event::Focus(on) => {
                if on {
                    self.shared.focused.set(Some(cx.id));
                    if !self.shared.stays(cx.id)
                        && let Some(heir) = self.shared.heir(cx.id)
                    {
                        cx.focus(heir);
                    }
                } else {
                    if self.shared.focused.get() == Some(cx.id) {
                        self.shared.focused.set(None);
                    }
                    if self.carried() {
                        self.put_down(cx, true);
                    }
                }
                self.host.event(&self.shared, cx, &lay, event)
            }
            Event::Down { x, y, count, button: Button::Main, mods } => {
                if Bar::is_loose(&lay) {
                    let id = &self.shared.bars[self.index].id;
                    self.shared.arrangement.borrow_mut().raise(id);
                    self.raise_loose(cx);
                }
                if self.resize_edge(&lay, r, x, y) {
                    self.reshaping = true;
                    return true;
                }
                if self.holds(&lay, r, x, y) {
                    if count == 2 {
                        self.shared.drag.borrow_mut().take();
                        self.shared.flip(cx, self.index);
                    } else {
                        *self.shared.drag.borrow_mut() = Some(Drag { bar: self.index, from: (x, y), offset: (0, 0), at: (0, 0), moving: false, drop: None, loose: mods.ctrl });
                    }
                    return true;
                }
                if !self.host.event(&self.shared, cx, &lay, event) {
                    cx.no_ink();
                }
                true
            }
            Event::Down { x, y, button: Button::Secondary, .. } => {
                let of = self.under(cx.env, &lay, r, x, y);
                self.host.closed(cx, &lay);
                self.shared.open_bars_menu(cx, MenuPopup::layer_at(x, y), Some(of));
                true
            }
            Event::Move { x, y } => {
                if self.reshaping {
                    let m = Metrics::of(cx.env);
                    let width = Bar::logical(cx.env, x - r[0] - m.shape.loose_border - m.shape.loose_pad[0]).max(1);
                    let id = self.shared.bars[self.index].id.clone();
                    let place = self.shared.arrangement.borrow().place(&id);
                    if let Some(Place::Loose(l)) = place
                        && l.width != width
                    {
                        self.shared.arrangement.borrow_mut().let_loose(&id, Loose { width, ..l });
                        self.shared.touch(cx);
                        cx.relayout();
                    }
                    return true;
                }
                if self.follow_drag(cx, x, y) {
                    return true;
                }
                self.host.event(&self.shared, cx, &lay, event)
            }
            Event::Up { x, y, .. } => {
                if core::mem::take(&mut self.reshaping) {
                    self.shared.changed(cx);
                    return true;
                }
                if self.shared.drag.borrow().is_some() {
                    // a point far from everything says that the press was taken away
                    self.drop_bar(cx, x > -(1 << 19) && y > -(1 << 19));
                    return true;
                }
                self.host.event(&self.shared, cx, &lay, event)
            }
            Event::Key(key, mods) => match self.keys(cx, &lay, key, mods) {
                Some(used) => used,
                None => self.host.event(&self.shared, cx, &lay, event),
            },
            // assistive technology picks it up, and puts it down, by its handle
            Event::Item(i) | Event::Access(Some(i), AccessAction::Activate)
                if lay.pieces.get(i).is_some_and(|p| matches!(p.what, What::Handle(_) | What::Title(_))) && !self.shared.locked.get() =>
            {
                self.host.put(&self.shared, cx, &lay, i);
                if self.carried() {
                    self.put_down(cx, true);
                } else {
                    self.pick_up(cx);
                }
                true
            }
            Event::Layer(action) => {
                self.host.layer(&self.shared, cx, &lay, action);
                true
            }
            _ => self.host.event(&self.shared, cx, &lay, event),
        }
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

    fn painted(&self) -> Option<i32> {
        Some(self.shared.dirty.get() as i32)
    }

    fn changed(&self, env: &Env, r: Rect, painted: i32) -> Option<Rect> {
        Some(changed_area(&self.shared, env, &self.layout(), r, painted as u32))
    }

    fn cursor(&self, r: Rect, x: i32, y: i32) -> Cursor {
        let lay = self.layout();
        if self.dragged() || self.holds(&lay, r, x, y) {
            Cursor::Move
        } else if self.resize_edge(&lay, r, x, y) {
            Cursor::SizeHorizontal
        } else {
            Cursor::Arrow
        }
    }

    fn tip_at(&self, env: &Env, r: Rect, x: i32, y: i32) -> Option<(usize, String)> {
        if self.shared.drag.borrow().is_some() {
            return None;
        }
        self.host.tip_at(&self.shared, env, &self.layout(), r, x, y)
    }

    fn access(&self) -> Access {
        let lay = self.layout();
        Access {
            active_item: (!lay.pieces.is_empty()).then_some(self.host.at(&self.shared, &lay)),
            vertical: Some(lay.vertical),
            ..Access::new(Role::ToolBar, &self.shared.bar_label(self.index))
        }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        self.host.access_items(&self.shared, env, &self.layout(), r)
    }
}

/// What to paint of a component at `r` for a change of `command`.
pub(crate) fn changed_area(shared: &Shared, env: &Env, lay: &Layout, r: Rect, command: u32) -> Rect {
    let union = shared.rects_of(lay, command).fold([0; 4], |a: Rect, b| {
        let b = moved(b, (r[0], r[1]));
        if is_empty(a) { b } else { [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])] }
    });
    // with the focus mark around a tool
    let around = lay.pieces.iter().filter(|p| shared.command_of(p.what) == Some(command)).map(|p| crate::tools::around(env, p.look)).max().unwrap_or(0).max(env.px(5));
    if is_empty(union) { union } else { intersect(inset(union, -around), inset(r, -around)) }
}
