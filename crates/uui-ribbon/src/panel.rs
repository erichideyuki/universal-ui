// SPDX-License-Identifier: MPL-2.0

//! The groups of a tab, in the ribbon and in the popups; and the popup of the tools of a ».

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;

use uui_core::*;

use crate::bar;
use crate::fit::{self, Gives};
use crate::live::{BlockSeen, LineKey};
use crate::model::{Tool, ToolKind, ToolSize};
use crate::ribbon::{Seen, Shared, moved};
use crate::tools::{At, Deco, Glyph, Host, Layout, Look, Metrics, Piece, What, box_width, check_width, large_width, medium_width, slot_steps, tile_width};

/// How a tool that stands with others is shown.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    Medium,
    Icon,
}

/// A tool that is not a large one, in a column with its texts or without them.
fn shown(size: ToolSize, texts: bool) -> Shown {
    if texts && size != ToolSize::Small { Shown::Medium } else { Shown::Icon }
}

/// How much of a group is seen.
#[derive(Clone, Debug)]
enum Form {
    /// Its columns, from the start.
    Open(Vec<Unit>),
    /// The rows it was written in, with their texts or not.
    Rows(bool),
    /// One button that opens it, with its text or not.
    Closed(bool),
}

/// One thing after another in a group.
#[derive(Clone, Debug)]
enum Unit {
    /// As high as the group.
    Large(usize),
    /// Up to three tools, one over the other, with their texts or not. `spread`: fewer than three have the same space around them.
    Column { tools: Vec<usize>, texts: bool, spread: bool },
    /// Up to three rows of tools.
    Rows { rows: Vec<Vec<usize>>, texts: bool },
    /// A slot as high as the group.
    Tall(usize),
    Gallery(usize),
    /// Nothing stands with what is on the other side.
    Break,
}

/// The columns of a group as the app wrote it.
fn units(shared: &Shared, g: usize) -> Vec<Unit> {
    let group = shared.group(g);
    let mut out = Vec::new();
    // the tools of the column being filled
    let mut column = Vec::new();
    let flush = |out: &mut Vec<Unit>, column: &mut Vec<usize>| {
        if !column.is_empty() {
            out.push(Unit::Column { tools: core::mem::take(column), texts: true, spread: false });
        }
    };
    for block in shared.blocks_seen(g) {
        let unit = match block {
            BlockSeen::Rows(rows) => {
                flush(&mut out, &mut column);
                for rows in rows.chunks(3) {
                    out.push(match rows.iter().all(|r| r.len() == 1) {
                        true => Unit::Column { tools: rows.iter().map(|r| r[0]).collect(), texts: true, spread: true },
                        false => Unit::Rows { rows: rows.to_vec(), texts: true },
                    });
                }
                continue;
            }
            BlockSeen::One(i) => match &group.tools[i].kind {
                ToolKind::Separator => Unit::Break,
                ToolKind::Slot { tall: true, .. } => Unit::Tall(i),
                ToolKind::Gallery(_) => Unit::Gallery(i),
                kind if group.tools[i].size == ToolSize::Large && !matches!(kind, ToolKind::Slot { .. }) => Unit::Large(i),
                _ => {
                    column.push(i);
                    if column.len() == 3 {
                        flush(&mut out, &mut column);
                    }
                    continue;
                }
            },
        };
        flush(&mut out, &mut column);
        out.push(unit);
    }
    flush(&mut out, &mut column);
    out
}

/// A group with everything.
fn whole(shared: &Shared, g: usize) -> Form {
    if shared.group(g).rows.is_empty() { Form::Open(units(shared, g)) } else { Form::Rows(true) }
}

/// The ways for large tools beside each other to stand in one column, with the few that are in a column already: those of three from
/// the last to the first, and then those of two, which are what is left.
fn stacks(units: &[Unit]) -> Vec<Vec<Unit>> {
    let mut out = Vec::new();
    for tall in [3, 2] {
        for end in (0..units.len()).rev() {
            let (mut tools, mut large, mut from) = (Vec::new(), false, end + 1);
            while tools.len() < tall && from > 0 {
                match &units[from - 1] {
                    Unit::Large(i) => {
                        tools.insert(0, *i);
                        large = true;
                    }
                    Unit::Column { tools: these, texts: true, .. } if tools.len() + these.len() <= tall => _ = tools.splice(0..0, these.iter().copied()),
                    _ => break,
                }
                from -= 1;
            }
            if large && tools.len() == tall {
                let column = Unit::Column { tools, texts: true, spread: true };
                out.push(units[..from].iter().cloned().chain([column]).chain(units[end + 1..].iter().cloned()).collect());
            }
        }
    }
    out
}

/// The ways for one column to lose its texts, from the last to the first.
fn without_texts(shared: &Shared, g: usize, units: &[Unit]) -> Vec<Vec<Unit>> {
    let has = |i: &usize| shared.group(g).tools[*i].size != ToolSize::Small && !shared.group(g).tools[*i].is_text();
    let less = |i: usize| {
        let mut out = units.to_vec();
        match &mut out[i] {
            Unit::Column { tools, texts, .. } if *texts && tools.iter().any(has) => *texts = false,
            Unit::Rows { rows, texts } if *texts && rows.iter().flatten().any(has) => *texts = false,
            _ => return None,
        }
        Some(out)
    };
    (0..units.len()).rev().filter_map(less).collect()
}

/// What gives way gives at least this, in logical pixels, or it would change the looks for nothing; and what comes back stays for as many of
/// the widths of the window.
const LEAST: i32 = 32;

/// How a group gives way, form by form. The last one, without its text, is taken for anything it gives.
fn ladder(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, tiles: &[fit::Tiles]) -> (fit::Group, Vec<Form>) {
    let much = env.px(LEAST);
    let mut width = |form: &Form| group_layout(shared, env, m, g, form, &[]).size.0;
    let first = whole(shared, g);
    let full = width(&first);
    let (mut now, mut forms, mut steps) = (full, alloc::vec![first], Vec::new());
    for gives in Gives::ALL {
        loop {
            // what its tiles take goes with it
            let by_tiles: i32 = if gives == Gives::Close { tiles.iter().map(|t| t.size * t.least[1].min(t.count) as i32).sum() } else { 0 };
            let last = forms.last().cloned().unwrap_or(Form::Closed(true));
            let ways = match (gives, &last) {
                (Gives::Stack, Form::Open(units)) => stacks(units).into_iter().map(Form::Open).collect(),
                (Gives::Texts, Form::Open(units)) => without_texts(shared, g, units).into_iter().map(Form::Open).collect(),
                (Gives::Texts, Form::Rows(true)) => alloc::vec![Form::Rows(false)],
                (Gives::Fewer, _) if tiles.iter().any(|t| t.least[1] < t.least[0].min(t.count)) => {
                    steps.push(fit::Step { gives, size: now });
                    forms.push(last);
                    break;
                }
                (Gives::Close, Form::Open(_) | Form::Rows(_)) => alloc::vec![Form::Closed(true)],
                (Gives::Name, _) => alloc::vec![Form::Closed(false)],
                _ => Vec::new(),
            };
            let least = if gives == Gives::Name { 1 } else { much };
            let Some((size, form)) = ways.into_iter().map(|f| (width(&f), f)).find(|(w, _)| w + least <= now + by_tiles) else { break };
            now = size;
            steps.push(fit::Step { gives, size });
            forms.push(form);
            if gives >= Gives::Close {
                break;
            }
        }
    }
    (fit::Group { full, steps, keep: shared.group(g).keep }, forms)
}

/// The height of a group: its tools and its name.
fn group_height(env: &Env, m: &Metrics) -> i32 {
    m.body(env) + env.px(2) + m.title
}

/// How many tiles of each gallery, and steps of each slot that grows, are in sight; none of those that are not in it.
type Counts = [(At, usize)];

fn count_of(counts: &Counts, at: At) -> usize {
    counts.iter().find(|c| c.0 == at).map_or(0, |c| c.1)
}

/// What gives way in the group `g`, which is the `k`th in sight.
fn elastic(shared: &Shared, env: &Env, m: &Metrics, k: usize, g: usize) -> Vec<(At, fit::Tiles)> {
    let group = shared.group(g);
    let tiles = |(i, t): (usize, &Tool)| {
        let tiles = match &t.kind {
            ToolKind::Gallery(c) if !group.in_a_row(i) => fit::Tiles { group: k, count: c.names.len(), size: tile_width(env, c) + m.shape.gallery_pad, least: fit::Tiles::GALLERY },
            _ => {
                let (_, size, steps) = slot_steps(env, t)?;
                (size > 0 && steps.start() < steps.end()).then_some(fit::Tiles { group: k, count: *steps.end(), size, least: [*steps.start(); 2] })?
            }
        };
        Some(((g, i), tiles))
    };
    group.tools.iter().enumerate().filter(|(i, _)| shared.shows_tool((g, *i))).filter_map(tiles).collect()
}

/// The room of a slot at `(x, y)`; gives its width. One that does not grow has its fewest steps.
#[allow(clippy::too_many_arguments)]
fn slot(shared: &Shared, env: &Env, at: At, (x, y): (i32, i32), high: i32, counts: &Counts, out: &mut Vec<Piece>) -> i32 {
    let Some((base, step, steps)) = slot_steps(env, shared.tool(at)) else { return 0 };
    let count = if step > 0 && steps.start() < steps.end() { count_of(counts, at) } else { *steps.start() };
    let w = base + step * count as i32;
    out.push(Piece { what: What::Tool(at), rect: [x, y, x + w, y + high], look: Look::Slot { count, small: false } });
    w
}

/// The parts of a tool in a cell at `(x, y)`; gives the width it takes. With `width` it is stretched to that.
#[allow(clippy::too_many_arguments)]
fn cell(shared: &Shared, env: &mut Env, m: &Metrics, at: At, how: Shown, (x, y): (i32, i32), width: Option<i32>, counts: &Counts, out: &mut Vec<Piece>) -> i32 {
    let t = shared.tool(at);
    let what = What::Tool(at);
    let bottom = y + m.tool;
    let how = if t.is_text() { Shown::Medium } else { how };
    match &t.kind {
        ToolKind::Slot { .. } => slot(shared, env, at, (x, y), m.tool, counts, out),
        ToolKind::Box(c) | ToolKind::Gallery(c) => {
            let w = box_width(env, m, t, c);
            let stretched = if c.caption.is_empty() { w } else { width.unwrap_or(w) };
            out.push(Piece { what, rect: [x, y, x + stretched, bottom], look: Look::Box });
            w
        }
        ToolKind::Check => {
            let w = check_width(env, &t.label());
            out.push(Piece { what, rect: [x, y, x + width.unwrap_or(w), bottom], look: Look::Check });
            w
        }
        ToolKind::Split(_) => {
            let main = if how == Shown::Icon { m.wide } else { medium_width(env, m, t) - env.px(2) };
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
                (medium_width(env, m, t) + if drop { m.more() } else { 0 }, Look::Medium { drop })
            };
            let stretched = if how == Shown::Icon { w } else { width.unwrap_or(w) };
            out.push(Piece { what, rect: [x, y, x + stretched, bottom], look });
            w
        }
    }
}

/// The tools of a group, one unit after another.
fn columns(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, units: &[Unit], counts: &Counts) -> Layout {
    let mut lay = Layout::default();
    let body = m.body(env);
    let (gap, between) = (m.shape.gap, env.px(3));
    // three rows in the middle of the body
    let top = (body - 3 * m.tool - 2 * gap) / 2;
    let mut x = 0;
    let group = shared.group(g);
    // beside others one tool alone is on their first line, or it would seem to be of the one in the middle
    let lines = |u: &Unit| match u {
        Unit::Column { tools, .. } => tools.len(),
        Unit::Rows { rows, .. } => rows.len(),
        _ => 0,
    };
    let others = units.iter().filter(|u| !matches!(u, Unit::Break)).count() > 1;
    let of_two = others && units.iter().map(lines).max() == Some(2);
    for unit in units {
        let w = match unit {
            Unit::Break => continue,
            Unit::Column { tools, texts, spread } => {
                let alone = others && tools.len() == 1;
                let top = if alone && of_two { two_rows(env, m).0 } else { top };
                let rows: Vec<Vec<usize>> = tools.iter().map(|i| alloc::vec![*i]).collect();
                block_of_rows(shared, env, m, g, &rows, *texts, x, top, *spread && !alone, counts, &mut lay)
            }
            Unit::Rows { rows, texts } => block_of_rows(shared, env, m, g, rows, *texts, x, top, true, counts, &mut lay),
            Unit::Tall(i) => slot(shared, env, (g, *i), (x, 0), body, counts, &mut lay.pieces),
            Unit::Gallery(i) => {
                let (at, t) = ((g, *i), &group.tools[*i]);
                let Some(c) = t.choice() else { continue };
                let tile = tile_width(env, c);
                let gp = m.shape.gallery_pad;
                let n = count_of(counts, at).min(c.names.len());
                let mut tx = x + gp;
                for slot in 0..n {
                    lay.pieces.push(Piece { what: What::Tile(at, slot), rect: [tx, gp, tx + tile, body - gp], look: Look::Tile(n) });
                    tx += tile + gp;
                }
                let arrow = env.px(16);
                lay.pieces.push(Piece { what: What::Expand(at), rect: [tx, gp, tx + arrow, body - gp], look: Look::Glyph(Glyph::Expand) });
                let end = tx + arrow + gp;
                lay.decos.push(Deco::Frame([x, 0, end, body], t.command));
                end - x
            }
            Unit::Large(i) => {
                let (at, t) = ((g, *i), &group.tools[*i]);
                let what = What::Tool(at);
                let w = large_width(env, m, &t.label());
                if matches!(t.kind, ToolKind::Split(_)) {
                    // the arrow half begins where the text does, which is on the line of those beside it
                    let under = m.large_text(env);
                    lay.pieces.push(Piece { what, rect: [x, 0, x + w, under], look: Look::MainLarge });
                    lay.pieces.push(Piece { what: What::Arrow(at), rect: [x, under - m.stroke, x + w, body], look: Look::Under });
                } else {
                    let drop = matches!(t.kind, ToolKind::Drop(_));
                    lay.pieces.push(Piece { what, rect: [x, 0, x + w, body], look: Look::Large { drop } });
                }
                w
            }
        };
        x += w + between;
    }
    lay.size = ((x - between).max(0), body);
    lay
}

/// The tools of a row at `(x, y)`; gives its width. With `width` the tools with text are stretched to that.
#[allow(clippy::too_many_arguments)]
fn row_of_tools(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, row: &[usize], texts: bool, (left, y): (i32, i32), width: Option<i32>, counts: &Counts, lay: &mut Layout) -> i32 {
    let group = shared.group(g);
    let mut x = left;
    for (k, &i) in row.iter().enumerate() {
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
        x += cell(shared, env, m, (g, i), shown(t.size, texts), (x, y), width, counts, &mut lay.pieces);
    }
    x - left
}

/// Where the first of two rows is that have the same space around them, and how far the second is from it.
fn two_rows(env: &Env, m: &Metrics) -> (i32, i32) {
    let space = ((m.body(env) - 2 * m.tool) / 3).max(0);
    (space, m.tool + space)
}

/// Up to three rows of a cell, from `x` on; gives their width. Three are from `top` on, and fewer have the same space around them when
/// `spread`. Rows of one tool each are as wide as the widest.
#[allow(clippy::too_many_arguments)]
fn block_of_rows(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, rows: &[Vec<usize>], texts: bool, x: i32, top: i32, spread: bool, counts: &Counts, lay: &mut Layout) -> i32 {
    let n = rows.len() as i32;
    let space = ((m.body(env) - n * m.tool) / (n + 1)).max(0);
    let (first, step) = if n < 3 && spread { (space, m.tool + space) } else { (top, m.tool + m.shape.gap) };
    let mut scratch = Layout::default();
    let width = rows.iter().map(|r| row_of_tools(shared, env, m, g, r, texts, (0, 0), None, counts, &mut scratch)).max().unwrap_or(0);
    let stretch = rows.iter().all(|r| r.len() == 1).then_some(width);
    for (row, tools) in rows.iter().enumerate() {
        row_of_tools(shared, env, m, g, tools, texts, (x, first + row as i32 * step), stretch, counts, lay);
    }
    width
}

/// The tools of a group of rows.
fn rows(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, texts: bool, counts: &Counts) -> Layout {
    let mut lay = Layout::default();
    let body = m.body(env);
    let rows = shared.group_rows(g);
    let n = rows.len() as i32;
    let space = ((body - n * m.tool) / (n + 1)).max(0);
    let mut width = 0;
    for (row, tools) in rows.iter().enumerate() {
        let y = space + row as i32 * (m.tool + space);
        width = width.max(row_of_tools(shared, env, m, g, tools, texts, (0, y), None, counts, &mut lay));
    }
    lay.size = (width, body);
    lay
}

/// A group in a form, with these tiles and steps in sight.
fn group_layout(shared: &Shared, env: &mut Env, m: &Metrics, g: usize, form: &Form, counts: &Counts) -> Layout {
    let group = shared.group(g);
    let pad = m.shape.group_pad;
    let height = group_height(env, m);
    let mut lay = Layout::default();
    if let Form::Closed(named) = form {
        let icon_only = !named;
        let w = if icon_only { m.wide + env.px(4) } else { large_width(env, m, &group.label) };
        lay.pieces.push(Piece { what: What::Group(g), rect: [pad, 0, pad + w, height], look: Look::Group(icon_only) });
        lay.size = (w + 2 * pad, height);
        return lay;
    }
    let tools = match form {
        Form::Open(units) => columns(shared, env, m, g, units, counts),
        Form::Rows(texts) => rows(shared, env, m, g, *texts, counts),
        Form::Closed(_) => Layout::default(),
    };
    let body = tools.size.1;
    let settings = shared.settings_of(g).is_some();
    let corner = if settings { m.title } else { 0 };
    let name = env.width(TextRole::Small, &group.label) + env.px(4);
    let inner = tools.size.0.max(name + corner);
    let by = pad + (inner - tools.size.0) / 2;
    lay.add(tools, (by, 0));
    let y = body + env.px(2);
    lay.decos.push(Deco::Label([pad, y, pad + inner - corner, y + m.title], group.label.clone()));
    if settings {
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
    let (places, tiles): (Vec<At>, Vec<fit::Tiles>) = groups.iter().enumerate().flat_map(|(k, g)| elastic(shared, env, m, k, *g)).unzip();
    // most of the time everything fits, and how each group would give way is not worked out
    let whole: Vec<Form> = groups.iter().map(|g| whole(shared, *g)).collect();
    let width: i32 = groups.iter().zip(&whole).map(|(g, form)| group_layout(shared, env, m, *g, form, &[]).size.0).sum();
    let all: i32 = tiles.iter().map(|t| t.size * t.count as i32).sum();
    let (forms, shown) = if width + all <= room {
        (whole, tiles.iter().map(|t| t.count).collect())
    } else {
        let of = |k: usize| tiles.iter().filter(|t| t.group == k).copied().collect::<Vec<_>>();
        let (ways, mut forms): (Vec<fit::Group>, Vec<Vec<Form>>) = groups.iter().enumerate().map(|(k, g)| ladder(shared, env, m, *g, &of(k))).unzip();
        let (taken, shown) = fit::elastic(&ways, &tiles, room, env.px(LEAST));
        (forms.iter_mut().zip(taken).map(|(f, n)| f.swap_remove(n)).collect(), shown)
    };
    let counts: Vec<(At, usize)> = places.into_iter().zip(shown).collect();
    let height = group_height(env, m);
    let mut lay = Layout::default();
    let (mut x, y) = (border + pad[0], border + pad[1]);
    for (k, g) in groups.iter().enumerate() {
        if k > 0 {
            let w = m.shape.separator[0];
            lay.decos.push(Deco::Separator([x - w / 2, y + env.px(3), x - w / 2 + w, y + height - env.px(3)]));
        }
        let group = group_layout(shared, env, m, *g, &forms[k], &counts);
        let w = group.size.0;
        lay.add(group, (x, y));
        x += w;
    }
    lay.size = (width, y + height + pad[3] + border);
    lay
}

/// The space around what a popup of a group shows.
fn popup_pad(env: &Env, m: &Metrics) -> i32 {
    env.px(4) + m.stroke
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
    /// One slot, from the menu of its tab.
    Slot(At),
}

/// Groups or tools on a surface.
pub(crate) struct Panel {
    shared: Rc<Shared>,
    shows: Shows,
    pub host: Host,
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
        // the focus of what is at its edge goes out of it, and is only there once nothing moves
        let around = shape::intersect(shape::inset(surface, -cx.env.spill()), r);
        let come = cx.enter(TURN, Animation::Selection, SURFACE, !uncovers, comes, around);
        let gone = cx.enter(TURN + 1, Animation::Selection, SURFACE, uncovers, comes, around);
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

    pub fn of_group(shared: Rc<Shared>, g: usize) -> Panel {
        Panel::popup(shared, Shows::Group(g))
    }

    pub fn of_slot(shared: Rc<Shared>, at: At) -> Panel {
        Panel::popup(shared, Shows::Slot(at))
    }

    pub fn over(shared: Rc<Shared>, tab: usize) -> Panel {
        Panel::popup(shared, Shows::Over(tab))
    }

    fn docked(&self) -> bool {
        matches!(self.shows, Shows::Tab(_))
    }

    pub fn layout(&self) -> Rc<Layout> {
        if self.docked() { self.shared.geo.borrow().panel_layout.clone() } else { self.own.borrow().clone() }
    }

    /// Works out the layout of a popup, at most `room` wide.
    fn work_out(&self, env: &mut Env, room: i32) -> Rc<Layout> {
        let s = &*self.shared;
        let m = Metrics::of(env);
        let lay = match self.shows {
            Shows::Tab(_) => return self.layout(),
            Shows::Over(t) => {
                let groups = s.groups_seen(t);
                let width = s.geo.borrow().size.0;
                layout(s, env, &m, &groups, width, true)
            }
            Shows::Group(g) => {
                let pad = popup_pad(env, &m);
                // a gallery with 4 tiles and a slot with all its steps, and less of all where there is no room
                let most: Vec<(At, usize, usize)> = elastic(s, env, &m, 0, g)
                    .into_iter()
                    .map(|(at, t)| if s.tool(at).is_slot() { (at, t.least[0], t.count) } else { (at, 1, t.count.clamp(1, 4)) })
                    .collect();
                let steps = most.iter().map(|(_, least, most)| most - least).max().unwrap_or(0);
                let mut group = Layout::default();
                let tiles: Vec<fit::Tiles> = elastic(s, env, &m, 0, g).into_iter().map(|t| t.1).collect();
                let forms = ladder(s, env, &m, g, &tiles).1;
                'fits: for form in forms.iter().filter(|f| !matches!(f, Form::Closed(_))) {
                    for less in 0..=steps {
                        let counts: Vec<(At, usize)> = most.iter().map(|&(at, least, most)| (at, most.saturating_sub(less).max(least))).collect();
                        group = group_layout(s, env, &m, g, form, &counts);
                        if group.size.0 + 2 * pad <= room {
                            break 'fits;
                        }
                    }
                }
                let mut lay = Layout { size: (group.size.0 + 2 * pad, group.size.1 + 2 * pad), ..Layout::default() };
                lay.add(group, (pad, pad));
                lay
            }
            Shows::Slot(at) => {
                let pad = popup_pad(env, &m);
                let Some((base, step, steps)) = slot_steps(env, s.tool(at)) else { return self.layout() };
                let high = if matches!(s.tool(at).kind, ToolKind::Slot { tall: true, .. }) { m.body(env) } else { m.tool };
                let count = steps.clone().rev().find(|n| base + step * *n as i32 + 2 * pad <= room).unwrap_or(*steps.start());
                let mut lay = Layout::default();
                let w = slot(s, env, at, (pad, pad), high, &[(at, count)], &mut lay.pieces);
                lay.size = (w + 2 * pad, high + 2 * pad);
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
            Shows::Slot(at) => self.shared.tool(at).label().as_ref().into(),
        }
    }

    /// What it is of, for a host.
    pub fn key(&self) -> Option<LineKey> {
        let s = &*self.shared;
        Some(match self.shows {
            Shows::Tab(t) | Shows::Over(t) => LineKey::Tab(s.tabs[t].id.clone()),
            Shows::Group(g) => LineKey::Group(s.group(g).id.clone()),
            Shows::Overflow(b, _) => LineKey::Group(s.bars[b].id.clone()),
            Shows::Slot(at) => LineKey::Command(s.tool(at).command),
        })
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
            Shows::Over(_) | Shows::Group(_) | Shows::Slot(_) => Some(Part::Common(Common::Ribbon { over: true })),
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
            Shows::Group(_) | Shows::Slot(_) if cx.env.style.tools().groups_in_menu => cx.part(Part::MenuPopup, r, still),
            Shows::Over(_) | Shows::Group(_) | Shows::Slot(_) => cx.common(Common::Ribbon { over: true }, r, still),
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
        Some(bar::changed_area(&self.shared, env, &self.host, &self.layout(), r, painted as u32))
    }

    fn tip_at(&self, env: &Env, r: Rect, x: i32, y: i32) -> Option<(usize, String)> {
        self.host.tip_at(&self.shared, env, &self.layout(), r, x, y)
    }

    fn access(&self) -> Access {
        let lay = self.layout();
        let role = match self.shows {
            Shows::Tab(_) | Shows::Over(_) => Role::TabPanel,
            Shows::Group(_) | Shows::Slot(_) => Role::Dialog,
            Shows::Overflow(..) => Role::ToolBar,
        };
        Access { active_item: self.host.active(&self.shared, &lay), ..Access::new(role, &self.name()) }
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
