// SPDX-License-Identifier: MPL-2.0

//! The groups of a tab, in the ribbon and in the popups; and the popup of the tools of a ».

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use uui_core::*;

use crate::bar;
use crate::fit::{self, Level};
use crate::model::{ToolKind, ToolSize};
use crate::ribbon::{Seen, Shared, moved};
use crate::tools::{Deco, Glyph, Host, Layout, Look, Metrics, Piece, What, box_width, check_width, large_width, medium_width, tile_width};

/// How large a tool is in a group at a level.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    Large,
    Medium,
    Icon,
}

fn shown(size: ToolSize, level: Level) -> Shown {
    match (size, level) {
        (ToolSize::Large, Level::Full) => Shown::Large,
        (ToolSize::Large, Level::Medium) | (ToolSize::Medium, Level::Full | Level::Medium) => Shown::Medium,
        _ => Shown::Icon,
    }
}

/// The height of a group: its tools and its name.
fn group_height(env: &Env, m: &Metrics) -> i32 {
    m.body(env) + env.px(2) + m.title
}

/// The parts of a tool in a cell at `(x, y)`; gives the width it takes. With `width` it is stretched to that.
#[allow(clippy::too_many_arguments)]
fn cell(shared: &Shared, env: &mut Env, m: &Metrics, at: (usize, usize), how: Shown, (x, y): (i32, i32), width: Option<i32>, out: &mut Vec<Piece>) -> i32 {
    let t = shared.tool(at);
    let what = What::Tool(at);
    let bottom = y + m.tool;
    match &t.kind {
        ToolKind::Box(c) | ToolKind::Gallery(c) => {
            let w = box_width(env, m, c);
            out.push(Piece { what, rect: [x, y, x + w, bottom], look: Look::Box });
            w
        }
        ToolKind::Check => {
            let w = check_width(env, &t.label);
            out.push(Piece { what, rect: [x, y, x + width.unwrap_or(w), bottom], look: Look::Check });
            w
        }
        ToolKind::Split(_) => {
            let main = if how == Shown::Icon { m.wide } else { medium_width(env, m, &t.label) - env.px(2) };
            let w = main + m.shape.arrow - m.stroke;
            let main = width.map_or(main, |all| all - m.shape.arrow + m.stroke);
            let look = if how == Shown::Icon { Look::Main } else { Look::MainMedium };
            out.push(Piece { what, rect: [x, y, x + main, bottom], look });
            out.push(Piece { what: What::Arrow(at), rect: [x + main - m.stroke, y, x + main - m.stroke + m.shape.arrow, bottom], look: Look::Side(false) });
            w
        }
        kind => {
            let drop = matches!(kind, ToolKind::Drop(_));
            let (w, look) = if how == Shown::Icon {
                (m.wide + if drop { m.shape.arrow } else { 0 }, Look::Small { drop })
            } else {
                (medium_width(env, m, &t.label) + if drop { m.more() } else { 0 }, Look::Medium { drop })
            };
            let stretched = if how == Shown::Icon { w } else { width.unwrap_or(w) };
            out.push(Piece { what, rect: [x, y, x + stretched, bottom], look });
            w
        }
    }
}

/// The height of the arrow half of a large split tool.
fn under_height(env: &Env, m: &Metrics) -> i32 {
    (m.line + env.px(8)).max(m.tool)
}

/// The tools of a group of columns of three.
fn columns(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, level: Level, tiles: usize) -> Layout {
    let mut lay = Layout::default();
    let body = m.body(env);
    let (gap, between) = (m.shape.gap, env.px(3));
    // three rows in the middle of the body
    let top = (body - 3 * m.tool - 2 * gap) / 2;
    let mut x = 0;
    // the tools of the column being filled
    let mut column: Vec<(usize, Shown)> = Vec::new();
    let group = shared.group(g);
    let flush = |lay: &mut Layout, env: &mut Env, column: &mut Vec<(usize, Shown)>, x: &mut i32| {
        if column.is_empty() {
            return;
        }
        let mut scratch = Vec::new();
        let width = column.iter().map(|&(i, how)| cell(shared, env, m, (g, i), how, (0, 0), None, &mut scratch)).max().unwrap_or(0);
        for (row, &(i, how)) in column.iter().enumerate() {
            cell(shared, env, m, (g, i), how, (*x, top + row as i32 * (m.tool + gap)), Some(width), &mut lay.pieces);
        }
        *x += width + between;
        column.clear();
    };
    for (i, t) in group.tools.iter().enumerate() {
        let at = (g, i);
        let how = shown(t.size, level);
        if t.is_separator() {
            flush(&mut lay, env, &mut column, &mut x);
        } else if let ToolKind::Gallery(c) = &t.kind {
            flush(&mut lay, env, &mut column, &mut x);
            let tile = tile_width(env, c);
            let gp = m.shape.gallery_pad;
            let n = tiles.min(c.names.len());
            let mut tx = x + gp;
            for slot in 0..n {
                lay.pieces.push(Piece { what: What::Tile(at, slot), rect: [tx, gp, tx + tile, body - gp], look: Look::Tile(n) });
                tx += tile + gp;
            }
            let arrow = env.px(16);
            lay.pieces.push(Piece { what: What::Expand(at), rect: [tx, gp, tx + arrow, body - gp], look: Look::Glyph(Glyph::Expand) });
            let end = tx + arrow + gp;
            lay.decos.push(Deco::Frame([x, 0, end, body], t.command));
            x = end + between;
        } else if how == Shown::Large {
            flush(&mut lay, env, &mut column, &mut x);
            let what = What::Tool(at);
            let mut w = large_width(env, m, &t.label);
            let drop = matches!(t.kind, ToolKind::Drop(_));
            if matches!(t.kind, ToolKind::Split(_)) {
                w = w.max(env.width(TextRole::Body, &t.label) + m.more() + env.px(8)).min(env.px(76));
                let under = body - under_height(env, m);
                lay.pieces.push(Piece { what, rect: [x, 0, x + w, under], look: Look::MainLarge });
                lay.pieces.push(Piece { what: What::Arrow(at), rect: [x, under - m.stroke, x + w, body], look: Look::Under });
            } else {
                lay.pieces.push(Piece { what, rect: [x, 0, x + w, body], look: Look::Large { drop } });
            }
            x += w + between;
        } else {
            column.push((i, how));
            if column.len() == 3 {
                flush(&mut lay, env, &mut column, &mut x);
            }
        }
    }
    flush(&mut lay, env, &mut column, &mut x);
    lay.size = ((x - between).max(0), body);
    lay
}

/// The tools of a group of rows.
fn rows(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, level: Level) -> Layout {
    let mut lay = Layout::default();
    let body = m.body(env);
    let group = shared.group(g);
    let n = group.rows.len() as i32;
    let space = ((body - n * m.tool) / (n + 1)).max(0);
    let mut width = 0;
    for (row, range) in group.rows.iter().enumerate() {
        let y = space + row as i32 * (m.tool + space);
        let mut x = 0;
        for (k, i) in range.clone().enumerate() {
            if k > 0 {
                x += m.shape.gap;
            }
            let t = &group.tools[i];
            if t.is_separator() {
                let (w, long) = (m.shape.separator[0], m.shape.separator[1].min(m.tool));
                let top = y + (m.tool - long) / 2;
                lay.decos.push(Deco::Separator([x, top, x + w, top + long]));
                x += w;
                continue;
            }
            let how = match shown(t.size, level) {
                Shown::Large => Shown::Medium,
                how => how,
            };
            x += cell(shared, env, m, (g, i), how, (x, y), None, &mut lay.pieces);
        }
        width = width.max(x);
    }
    lay.size = (width, body);
    lay
}

/// A group at a level, `tiles` of its gallery in sight.
fn group_layout(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, level: Level, tiles: usize) -> Layout {
    let group = shared.group(g);
    let pad = m.shape.group_pad;
    let height = group_height(env, m);
    let mut lay = Layout::default();
    if level >= Level::Button {
        let icon_only = level == Level::Icon;
        let w = if icon_only { m.wide + env.px(4) } else { large_width(env, m, &group.label) };
        lay.pieces.push(Piece { what: What::Group(g), rect: [pad, 0, pad + w, height], look: Look::Group(icon_only) });
        lay.size = (w + 2 * pad, height);
        return lay;
    }
    let tools = if group.rows.is_empty() { columns(shared, env, m, g, level, tiles) } else { rows(shared, env, m, g, level) };
    let body = tools.size.1;
    let corner = if group.settings.is_some() { m.title } else { 0 };
    let name = env.width(TextRole::Small, &group.label) + env.px(4);
    let inner = tools.size.0.max(name + corner);
    let by = pad + (inner - tools.size.0) / 2;
    lay.add(tools, (by, 0));
    let y = body + env.px(2);
    lay.decos.push(Deco::Label([pad, y, pad + inner - corner, y + m.title], group.label.clone()));
    if group.settings.is_some() {
        lay.pieces.push(Piece { what: What::Settings(g), rect: [pad + inner - corner, y, pad + inner, y + m.title], look: Look::Glyph(Glyph::Corner) });
    }
    lay.size = (inner + 2 * pad, height);
    lay
}

/// The groups side by side in a surface `width` wide, as many of their things as fit.
pub(crate) fn layout(shared: &Shared, env: &mut Env, m: &Metrics, groups: &[usize], width: i32, surface: bool) -> Layout {
    let border = if surface { m.stroke } else { 0 };
    let pad = m.shape.panel_pad;
    let room = width - 2 * border - pad[0] - pad[2];
    let gallery = groups.iter().enumerate().find_map(|(k, g)| {
        shared.group(*g).tools.iter().find_map(|t| match &t.kind {
            ToolKind::Gallery(c) => Some(fit::Tiles { group: k, count: c.names.len(), size: tile_width(env, c) + m.shape.gallery_pad }),
            _ => None,
        })
    });
    let widths: Vec<[i32; 5]> = groups.iter().map(|g| Level::ALL.map(|level| group_layout(shared, env, m, *g, level, 0).size.0)).collect();
    let (levels, tiles) = fit::groups(&widths, gallery, room);
    let height = group_height(env, m);
    let mut lay = Layout::default();
    let (mut x, y) = (border + pad[0], border + pad[1]);
    for (k, g) in groups.iter().enumerate() {
        if k > 0 {
            let w = m.shape.separator[0];
            lay.decos.push(Deco::Separator([x - w / 2, y + env.px(3), x - w / 2 + w, y + height - env.px(3)]));
        }
        let n = if levels[k] == Level::Small { tiles.min(fit_tiles(shared, *g)) } else { tiles };
        let group = group_layout(shared, env, m, *g, levels[k], n);
        let w = group.size.0;
        lay.add(group, (x, y));
        x += w;
    }
    lay.size = (width, y + height + pad[3] + border);
    lay
}

fn fit_tiles(shared: &Shared, g: usize) -> usize {
    shared.group(g).tools.iter().find_map(|t| match &t.kind {
        ToolKind::Gallery(c) => Some(c.names.len()),
        _ => None,
    }).unwrap_or(0)
}

/// What a panel shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shows {
    /// The groups of a tab, in the ribbon.
    Tab(usize),
    /// The same over the document.
    Over(usize),
    /// One group, from its button.
    Group(usize),
    /// The tools behind the » of a toolbar, from this one on.
    Overflow(usize, usize),
}

/// Groups or tools on a surface.
pub(crate) struct Panel {
    shared: Rc<Shared>,
    shows: Shows,
    host: Host,
    /// The layout of a popup.
    own: RefCell<Rc<Layout>>,
}

/// The groups that come in the place of those of another tab, for the tree; those that go have the next number.
const TURN: u8 = 1;
const SURFACE: Part = Part::Common(Common::Ribbon { over: false });
/// A tab chosen this long ago, in ms, does not come any more: its panel was not in sight.
const LATE: u32 = 500;

impl Panel {
    /// Paints the groups of a tab while they come in the place of those of another; false when they are there. The pointer
    /// and the keyboard find them at their places from the first moment.
    fn paint_turn(&self, cx: &mut Paint<'_>, m: &Metrics, lay: &Layout, tab: usize, surface: Rect) -> bool {
        let turn = self.shared.turn.borrow();
        let Some(turn) = turn.as_ref().filter(|t| t.to == tab) else { return false };
        let r = cx.rect;
        let area = shape::intersect(shape::inset(surface, m.stroke), r);
        let comes = cx.env.clock.wrapping_sub(turn.since) < LATE;
        let how = m.shape.turn;
        // what goes is in front of what comes
        let uncovers = how.covers && !turn.later;
        let come = cx.enter(TURN, Animation::Selection, SURFACE, !uncovers, comes, area);
        let gone = cx.enter(TURN + 1, Animation::Selection, SURFACE, uncovers, comes, area);
        if come == ONE && gone == ONE {
            turn.seen.set(Some(Seen::END));
            return false;
        }
        let (way, wide) = (if turn.later { 1 } else { -1 }, area[2] - area[0]);
        let (mut go, mut from) = (how.go.of(wide), how.come.of(wide));
        if uncovers {
            core::mem::swap(&mut go, &mut from);
        }
        // side by side they stay so
        let beside = if go == from { turn.from.0 } else { 0 };
        let old_x = between(turn.from.0, -way * go, gone);
        let start = turn.at.unwrap_or((way * from + beside, 0));
        let new_x = between(start.0, 0, come);
        let old = match () {
            () if gone == ONE => 0,
            () if how.fades => between(turn.from.1, 0, gone),
            () => ONE,
        };
        let new = match () {
            () if how.fades => between(start.1, ONE, come),
            () if come > 0 || gone == ONE || start.1 > 0 => ONE,
            () => 0,
        };
        turn.seen.set(Some(Seen { gone: (old_x, old), come: (new_x, new), late: gone == ONE || come >= ONE / 2 }));
        // each only where the one in front does not hide it
        let edge = area[0] + if turn.later { new_x } else { old_x };
        let (behind, front) = ([area[0], area[1], edge.min(area[2]), area[3]], [edge.max(area[0]), area[1], area[2], area[3]]);
        let (old_clip, new_clip) = match (how.covers, turn.later) {
            (false, _) => (area, area),
            (true, true) => (behind, front),
            (true, false) => (front, behind),
        };
        let own = Host::default();
        for (host, lay, x, share, clip) in [(&own, &*turn.gone, old_x, old, old_clip), (&self.host, lay, new_x, new, new_clip)] {
            if share <= 0 || shape::is_empty(clip) {
                continue;
            }
            cx.in_clips(&[clip], |cx| {
                let group = share < ONE && cx.target.begin_group(clip);
                // where nothing is translucent the new ones are there
                if group || share >= ONE || core::ptr::eq(host, &self.host) {
                    host.paint(&self.shared, cx, m, lay, moved(r, (x, 0)));
                }
                if group {
                    cx.target.end_group(((i64::from(share) * 255 + i64::from(ONE) / 2) / i64::from(ONE)) as u8);
                }
            });
        }
        true
    }

    pub fn of_tab(shared: Rc<Shared>, tab: usize) -> Panel {
        Panel { shared, shows: Shows::Tab(tab), host: Host::default(), own: RefCell::default() }
    }

    fn popup(shared: Rc<Shared>, shows: Shows) -> Panel {
        Panel { shared, shows, host: Host { popup: true, ..Host::default() }, own: RefCell::default() }
    }

    pub fn over(shared: Rc<Shared>, tab: usize) -> Panel {
        Panel::popup(shared, Shows::Over(tab))
    }

    fn docked(&self) -> bool {
        matches!(self.shows, Shows::Tab(_))
    }

    fn layout(&self) -> Rc<Layout> {
        if self.docked() { self.shared.geo.borrow().panel_layout.clone() } else { self.own.borrow().clone() }
    }

    /// Works out the layout of a popup, at most `room` wide.
    fn work_out(&self, env: &mut Env, room: i32) -> Rc<Layout> {
        let s = &*self.shared;
        let m = Metrics::of(env);
        let lay = match self.shows {
            Shows::Tab(_) => return self.layout(),
            Shows::Over(t) => {
                let groups: Vec<usize> = s.groups_of(t).collect();
                let width = s.geo.borrow().size.0;
                layout(s, env, &m, &groups, width, true)
            }
            Shows::Group(g) => {
                let pad = env.px(4) + m.stroke;
                // the gallery with 4 tiles, and less of all where there is no room
                let most = fit_tiles(s, g).clamp(1, 4);
                let mut group = Layout::default();
                'fits: for level in [Level::Full, Level::Medium, Level::Small] {
                    for tiles in (1..=most).rev() {
                        group = group_layout(s, env, &m, g, level, tiles);
                        if group.size.0 + 2 * pad <= room {
                            break 'fits;
                        }
                    }
                }
                let mut lay = Layout { size: (group.size.0 + 2 * pad, group.size.1 + 2 * pad), ..Layout::default() };
                lay.add(group, (pad, pad));
                lay
            }
            Shows::Overflow(b, from) => {
                let unit = s.row_of(b).unwrap_or_else(|| alloc::vec![b]);
                bar::overflow(s, env, &m, &unit, from)
            }
        };
        let lay = Rc::new(lay);
        *self.own.borrow_mut() = lay.clone();
        lay
    }

    fn tab(&self) -> Option<usize> {
        match self.shows {
            Shows::Tab(t) | Shows::Over(t) => Some(t),
            _ => None,
        }
    }

    fn name(&self) -> String {
        match self.shows {
            Shows::Tab(t) | Shows::Over(t) => self.shared.tabs[t].label.clone(),
            Shows::Group(g) => self.shared.group(g).label.clone(),
            Shows::Overflow(b, _) => self.shared.bar_label(b),
        }
    }

    /// The group that a part is in.
    fn group_of(&self, p: &Piece) -> Option<usize> {
        match p.what {
            What::Tool(at) | What::Arrow(at) | What::Tile(at, _) | What::Expand(at) => Some(at.0),
            What::Settings(g) => Some(g),
            _ => None,
        }
    }
}

/// Opens the group `g` below `r`, from its button.
pub(crate) fn open_group(shared: &Rc<Shared>, cx: &mut EventCx<'_>, g: usize, r: Rect) {
    cx.close_owned();
    let layer = Layer { anchor: Anchor::Below { r, match_width: false }, modal: false, light: true, takes_focus: true };
    cx.open_boxed(Box::new(Panel::popup(shared.clone(), Shows::Group(g))), Vec::new(), layer);
}

/// Opens the tools behind the » of toolbar `b`.
pub(crate) fn open_overflow(shared: &Rc<Shared>, cx: &mut EventCx<'_>, b: usize, r: Rect, side: bool) {
    let from = shared.geo.borrow().layouts.get(b).map_or(0, |l| l.shown);
    cx.close_owned();
    cx.open_boxed(Box::new(Panel::popup(shared.clone(), Shows::Overflow(b, from))), Vec::new(), crate::tools::place_of(r, side, false));
}

impl Widget for Panel {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let lay = self.work_out(cx.env, max.0);
        (lay.size.0.min(max.0), lay.size.1.min(max.1))
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.work_out(cx.env, r[2] - r[0]);
    }

    fn surface(&self) -> Option<Part> {
        match self.shows {
            Shows::Tab(_) => None,
            Shows::Over(_) | Shows::Group(_) => Some(Part::Common(Common::Ribbon { over: true })),
            Shows::Overflow(..) => Some(Part::MenuPopup),
        }
    }

    fn paint(&self, cx: &mut Paint<'_>) {
        let r = cx.rect;
        let lay = self.layout();
        let m = Metrics::of(cx.env);
        let still = cx.state.at_rest();
        match self.shows {
            Shows::Tab(t) => {
                let (surface, panel) = {
                    let geo = self.shared.geo.borrow();
                    (geo.surface, geo.panel)
                };
                let surface = moved(surface, (r[0] - panel[0], r[1] - panel[1]));
                let back = cx.color(ColorRole::Window);
                cx.target.fill(r, back);
                cx.in_clips(&[r], |cx| cx.part(SURFACE, surface, still));
                if self.paint_turn(cx, &m, &lay, t, surface) {
                    return;
                }
            }
            Shows::Over(_) | Shows::Group(_) => cx.common(Common::Ribbon { over: true }, r, still),
            Shows::Overflow(..) => cx.part(Part::MenuPopup, r, still),
        }
        if let Shows::Over(t) = self.shows {
            // the chosen tab stands on the first line of the surface, which is over the last one of the strip
            let tab = self.shared.over_tab.get();
            if tab.0 == t && !shape::is_empty(tab.1) && cx.env.style.tools().tabs == RibbonTabs::Joined {
                let strip = moved(tab.1, self.shared.geo.borrow().origin);
                // and over the shadow that the surface casts on its foot, below its text
                let foot = [r[0], r[1] - cx.px(4), r[2], r[3]];
                cx.in_clips(&[foot], |cx| cx.common(Common::Tab(uui_core::Place::Middle), strip, still.with(State::SELECTED)));
            }
        }
        self.host.paint(&self.shared, cx, &m, &lay, r);
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        let lay = self.layout();
        if let Event::Focus(on) = event
            && self.docked()
        {
            if on {
                self.shared.focused.set(Some(cx.id));
                if !self.shared.stays(cx.id)
                    && let Some(heir) = self.shared.heir(cx.id)
                {
                    cx.focus(heir);
                }
            } else if self.shared.focused.get() == Some(cx.id) {
                self.shared.focused.set(None);
            }
        }
        let used = self.host.event(&self.shared, cx, &lay, event);
        if !used && matches!(event, Event::Down { .. }) {
            cx.no_ink();
            return true;
        }
        used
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
        Some(bar::changed_area(&self.shared, env, &self.layout(), r, painted as u32))
    }

    fn tip_at(&self, env: &Env, r: Rect, x: i32, y: i32) -> Option<(usize, String)> {
        self.host.tip_at(&self.shared, env, &self.layout(), r, x, y)
    }

    fn access(&self) -> Access {
        let lay = self.layout();
        let role = match self.shows {
            Shows::Tab(_) | Shows::Over(_) => Role::TabPanel,
            Shows::Group(_) => Role::Dialog,
            Shows::Overflow(..) => Role::ToolBar,
        };
        Access { active_item: (!lay.pieces.is_empty()).then_some(self.host.at(&self.shared, &lay)), ..Access::new(role, &self.name()) }
    }

    fn access_items(&self, env: &mut Env, r: Rect) -> Vec<AccessItem> {
        let lay = self.layout();
        let items = self.host.access_items(&self.shared, env, &lay, r);
        if self.tab().is_none() {
            return items;
        }
        // each group, and its tools below it
        let mut out: Vec<AccessItem> = Vec::with_capacity(items.len() + 8);
        let mut group = None;
        for (item, p) in items.into_iter().zip(&lay.pieces) {
            let g = self.group_of(p);
            if let Some(g) = g
                && group != Some(g)
            {
                let rect = lay
                    .pieces
                    .iter()
                    .filter(|q| self.group_of(q) == Some(g))
                    .fold(item.rect, |a, q| {
                        let q = moved(q.rect, (r[0], r[1]));
                        [a[0].min(q[0]), a[1].min(q[1]), a[2].max(q[2]), a[3].max(q[3])]
                    });
                let access = Access::new(Role::Group, &self.shared.group(g).label);
                out.push(AccessItem { index: lay.pieces.len() + g, rect, depth: 0, access });
            }
            group = g;
            out.push(AccessItem { depth: usize::from(g.is_some()), ..item });
        }
        out
    }
}
