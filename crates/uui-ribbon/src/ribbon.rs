// SPDX-License-Identifier: MPL-2.0

//! The container, the state that it shares with its parts, and the public functions.

use alloc::collections::BTreeMap;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell, RefCell};

use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};

use crate::bar::{self, Bar, Drag};
use crate::dock::{Content, Dock, Line, Screen};
use crate::ends::Ends;
use crate::fit;
use crate::live::{Hidden, Wanted};
use crate::model::*;
use crate::panel::{self, Panel};
use crate::place::{Arrangement, DockSeen, Docked, DropAt, Place};
use crate::strip::Strip;
use crate::tools::{At, Deco, Layout, Look, Metrics, Opened, What, rows_name};

/// The first of the numbers that the ribbon keeps for itself.
pub(crate) const BASE: u32 = 0xFFF0_0000;
/// The first of those that choose an item of a choice.
const CHOOSE: u32 = BASE + 0x9_0000;

/// The key that changes the form, which what the ribbon opens hears too.
pub(crate) const FORM_KEY: (Key, Mods) = (Key::Function(1), Mods { shift: false, ctrl: true, alt: false, meta: false });

/// What a number of the ribbon does, in a menu of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Act {
    Tab(usize),
    ShowBar(usize),
    Flip(usize),
    HideBar(usize),
    Lock,
    First,
    Form,
    /// Opens the live menu of a tool, by its place among all of them, or asks the app to.
    Ask(usize),
}

impl Act {
    pub fn command(self) -> u32 {
        let (kind, arg) = match self {
            Act::Tab(i) => (1, i),
            Act::ShowBar(i) => (2, i),
            Act::Flip(i) => (3, i),
            Act::HideBar(i) => (4, i),
            Act::Lock => (5, 0),
            Act::First => (6, 0),
            Act::Form => (7, 0),
            Act::Ask(i) => (8, i),
        };
        BASE + (kind << 16) + arg as u32
    }

    pub fn read(command: u32) -> Option<Act> {
        let (kind, arg) = (command.checked_sub(BASE)? >> 16, (command & 0xFFFF) as usize);
        Some(match kind {
            1 => Act::Tab(arg),
            2 => Act::ShowBar(arg),
            3 => Act::Flip(arg),
            4 => Act::HideBar(arg),
            5 => Act::Lock,
            6 => Act::First,
            7 => Act::Form,
            8 => Act::Ask(arg),
            _ => return None,
        })
    }
}

/// The state of a command.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CmdState {
    pub on: bool,
    pub enabled: bool,
    pub chosen: Option<usize>,
    pub swatch: Option<Rgb>,
}

const PLAIN: CmdState = CmdState { on: false, enabled: true, chosen: None, swatch: None };

/// One toolbar there can be.
#[derive(Debug)]
pub(crate) struct BarDef {
    pub id: String,
    pub label: String,
    pub groups: Vec<usize>,
}

/// The nodes of the tree.
#[derive(Clone, Debug, Default)]
pub(crate) struct Nodes {
    pub root: Option<NodeId>,
    pub strip: Option<NodeId>,
    pub ends: Option<NodeId>,
    pub panels: Vec<NodeId>,
    pub content: Option<NodeId>,
    pub bars: Vec<NodeId>,
    pub docks: Vec<NodeId>,
    pub screens: Vec<(usize, NodeId)>,
    pub line: Option<NodeId>,
}

impl Nodes {
    fn screen(&self, tab: usize) -> Option<NodeId> {
        self.screens.iter().find(|s| s.0 == tab).map(|s| s.1)
    }
}

/// What the layout worked out. Rectangles are from the corner of the ribbon.
#[derive(Debug, Default)]
pub(crate) struct Geo {
    /// Where the ribbon was arranged.
    pub origin: (i32, i32),
    pub size: Extent,
    pub strip: Rect,
    pub ends: Rect,
    pub panel: Rect,
    /// The surface of the groups, also where it goes into the strip.
    pub surface: Rect,
    pub screen: Rect,
    pub docks: [Rect; 4],
    /// The rows of each side: the rectangle of the row and its toolbars.
    pub rows: [Vec<(Rect, Vec<usize>)>; 4],
    /// Which row of the arrangement each of them is: those with nothing in sight are not there.
    pub lines: [Vec<usize>; 4],
    /// Where the content of the app begins.
    pub top: i32,
    /// Where each toolbar is painted; empty when it is not.
    pub bars: Vec<Rect>,
    /// Where a docked one stays, also while it is carried.
    pub homes: Vec<Rect>,
    pub layouts: Vec<Rc<Layout>>,
    pub panel_layout: Rc<Layout>,
    pub ends_layout: Rc<Layout>,
    pub seen_tabs: Vec<bool>,
    pub line: Rect,
    pub band: bool,
    /// How far the content of a screen is from its place, while it comes in.
    pub slide: i32,
}

/// The groups of a tab in the place of those of another, in the themes that move them (`docs/ribbon.md` §2.2).
pub(crate) struct Turn {
    /// The tab that comes.
    pub to: usize,
    /// It is after the one that goes.
    pub later: bool,
    /// The groups that go, as they were, how far from their place, and how much of them was seen, up to `ONE`.
    pub gone: Rc<Layout>,
    pub from: (i32, i32),
    /// Where those that come begin and how much of them is seen, when they take the place of others that were coming.
    pub at: Option<(i32, i32)>,
    /// When the tab was chosen.
    pub since: u32,
    /// What was painted last.
    pub seen: Cell<Option<Seen>>,
}

/// Where the groups of two tabs are while the ones take the place of the others: how far from their place, and how much
/// of them is seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    pub gone: (i32, i32),
    pub come: (i32, i32),
    /// Those that come are more of it.
    pub late: bool,
}

impl Seen {
    /// The ones are there and the others gone.
    pub const END: Seen = Seen { gone: (0, 0), come: (0, ONE), late: true };
}

pub(crate) struct Shared {
    pub name: String,
    pub tabs: Vec<RibbonTab>,
    /// Every group: the tab and the place in it.
    pub groups: Vec<(usize, usize)>,
    pub bars: Vec<BarDef>,
    state: RefCell<BTreeMap<u32, CmdState>>,
    pub form: Cell<Form>,
    pub tab: Cell<usize>,
    pub screen: Cell<Option<usize>>,
    pub locked: Cell<bool>,
    pub arrangement: RefCell<Arrangement>,
    first: Arrangement,
    /// Toolbars that do not fit go on in the next row, while the user moved none; and the first arrangement in the rows it has now.
    flows: bool,
    flowed: RefCell<Option<Arrangement>>,
    /// What the app has instead of the menu of a tool opens beside its entry in a menu.
    pub menus_beside: bool,
    /// The sides where toolbars may be, and whether they may be loose.
    pub docks: Vec<DockSide>,
    pub may_be_loose: bool,
    /// Nothing is painted where the content of the app goes.
    open_content: bool,
    /// What the app put out of sight.
    pub hidden: RefCell<Hidden>,
    /// Menus that the app is to open, and who shows them as open.
    pub asked: RefCell<Vec<Wanted>>,
    pub askers: RefCell<Vec<NodeId>>,
    /// The lines of the live menu that opened last, and how many of the first are of the ribbon itself.
    pub last_live: RefCell<(Vec<(u32, String)>, usize)>,
    /// What the menu of a tab has, asked for an instant before it opens.
    pub answered: RefCell<Option<(usize, Option<Vec<MenuEntry>>)>>,
    /// Where the menu was that told the command which is being done.
    pub menu_at: Cell<Option<Rect>>,
    pub geo: RefCell<Geo>,
    pub nodes: RefCell<Nodes>,
    /// Which of the ribbon has the focus.
    pub focused: Cell<Option<NodeId>>,
    pub drag: RefCell<Option<Drag>>,
    /// The toolbar that the arrows carry, and where all were before.
    pub carried: RefCell<Option<(usize, Arrangement)>>,
    /// What is told to assistive technology.
    pub said: RefCell<String>,
    /// The command whose tools are to be painted again, for `changed`.
    pub dirty: Cell<u32>,
    /// Goes up with each change of the state of a command.
    pub version: Cell<u32>,
    /// The tab that the keyboard goes back to after a screen.
    pub came_from: Cell<Option<usize>>,
    /// The tab of the groups that are over the document, and where it is.
    pub over_tab: Cell<(usize, Rect)>,
    /// What a number that chose a tab opened, for the owner of the menu it was in.
    pub reopened: Cell<Option<Opened>>,
    /// The last tab that was chosen in the place of another.
    pub turn: RefCell<Option<Turn>>,
}

/// A rectangle moved.
pub(crate) fn moved(r: Rect, by: (i32, i32)) -> Rect {
    [r[0] + by.0, r[1] + by.1, r[2] + by.0, r[3] + by.1]
}

impl Shared {
    pub fn tool(&self, at: At) -> &Tool {
        &self.group(at.0).tools[at.1]
    }

    pub fn group(&self, g: usize) -> &RibbonGroup {
        let (tab, i) = self.groups[g];
        &self.tabs[tab].groups_of()[i]
    }

    pub fn groups_of(&self, tab: usize) -> impl Iterator<Item = usize> + '_ {
        (0..self.groups.len()).filter(move |g| self.groups[*g].0 == tab)
    }

    /// The tools, in order.
    pub fn all_tools(&self) -> impl Iterator<Item = At> + '_ {
        (0..self.groups.len()).flat_map(move |g| (0..self.group(g).tools.len()).map(move |t| (g, t)))
    }

    pub fn first_with(&self, command: u32) -> Option<At> {
        self.all_tools().find(|at| !self.tool(*at).is_separator() && self.tool(*at).command == command)
    }

    pub fn bar_label(&self, b: usize) -> String {
        match self.row_of(b) {
            Some(row) if row.len() > 1 => row.iter().map(|b| self.bars[*b].label.as_str()).collect::<Vec<_>>().join(", "),
            _ => self.bars[b].label.clone(),
        }
    }

    /// The toolbars that are one with `b`, when the rows are locked.
    pub fn row_of(&self, b: usize) -> Option<Vec<usize>> {
        if !self.locked.get() {
            return None;
        }
        self.geo.borrow().rows.iter().flatten().find(|r| r.1.first() == Some(&b)).map(|r| r.1.clone())
    }

    /// The rows of a side with a toolbar in sight: which of the arrangement each is, and those toolbars.
    pub fn rows_seen(&self, side: DockSide) -> Vec<(usize, Vec<usize>)> {
        let a = self.arrangement.borrow();
        let rows = a.rows(side).iter().map(|row| row.iter().filter_map(|id| self.bar_index(id)).filter(|b| self.shows_bar(*b)).collect::<Vec<_>>());
        rows.enumerate().filter(|r| !r.1.is_empty()).collect()
    }

    /// The arrangement of what is in sight.
    pub fn arrangement_seen(&self) -> Arrangement {
        let mut a = self.arrangement.borrow().clone();
        a.keep(|id| self.bar_index(id).is_some_and(|b| self.shows_bar(b)));
        a
    }

    /// The place in the arrangement of a drop of toolbar `b` among those in sight.
    pub fn real_drop(&self, to: DropAt, b: usize) -> DropAt {
        let geo = self.geo.borrow();
        let side = to.at.side as usize;
        let lines = &geo.lines[side];
        let Some(&last) = lines.last() else { return to };
        let line = lines.get(to.at.line).copied().unwrap_or(last + 1);
        if to.fresh {
            return DropAt { at: Docked { line, ..to.at }, fresh: true };
        }
        let a = self.arrangement.borrow();
        let Some(row) = a.rows(to.at.side).get(line) else { return to };
        let own = &self.bars[b].id;
        // the place in the row is counted without itself
        let others: Vec<&String> = row.iter().filter(|id| *id != own).collect();
        let place = |b: usize| others.iter().position(|id| **id == self.bars[b].id);
        let seen: Vec<usize> = geo.rows[side].get(to.at.line).map_or_else(Vec::new, |r| r.1.iter().copied().filter(|o| *o != b).collect());
        let index = match (seen.get(to.at.index), seen.last()) {
            (Some(next), _) => place(*next),
            (None, Some(before)) => place(*before).map(|i| i + 1),
            (None, None) => row.iter().position(|id| id == own),
        };
        DropAt { at: Docked { line, index: index.unwrap_or(0), ..to.at }, fresh: false }
    }

    /// Nobody moved, hid or let loose a toolbar.
    fn is_first(&self) -> bool {
        let a = self.arrangement.borrow();
        a.is_as(&self.first) || self.flowed.borrow().as_ref().is_some_and(|f| a.is_as(f))
    }

    /// How long a row of toolbars is with all their tools, and the room there is for it.
    fn row_length(&self, env: &mut Env, m: &Metrics, bars: &[usize]) -> (i32, i32) {
        let sizes: i32 = bars.iter().map(|b| bar::whole(self, env, m, &[*b], false)).sum();
        (sizes + m.shape.bar_gap * (bars.len() as i32 - 1).max(0), self.geo.borrow().size.0 - m.shape.dock_pad[0] - m.shape.dock_pad[2])
    }

    /// The toolbars of the first arrangement in as many rows as they need. Those of a tab that is only there sometimes go on after the
    /// others, so that what comes with a choice takes no more of the document than it has to.
    fn in_rows(&self, env: &mut Env, m: &Metrics) -> Arrangement {
        let (gap, room) = (m.shape.bar_gap, self.geo.borrow().size.0 - m.shape.dock_pad[0] - m.shape.dock_pad[2]);
        let mut a = Arrangement::new();
        for side in DockSide::ALL {
            let first = self.first.rows(side);
            let bars_of = |row: &[String]| row.iter().map(|id| self.bar_index(id).filter(|b| self.shows_bar(*b))).collect::<Vec<Option<usize>>>();
            let is_seen = |row: &Vec<String>| bars_of(row).iter().any(Option::is_some);
            let is_choice = |row: &[String]| row.iter().filter_map(|id| self.bar_index(id)).all(|b| self.bars[b].groups.iter().all(|g| self.tabs[self.groups[*g].0].contextual));
            let mut rows: Vec<Vec<&str>> = Vec::new();
            // the rows with something in sight, those with what is always there, the last of them, and what is taken of it
            let (mut used, mut always, mut end) = (0, 0, None);
            let mut comes = 0;
            for (k, row) in first.iter().enumerate() {
                if side.is_vertical() || !is_seen(row) {
                    rows.push(row.iter().map(String::as_str).collect());
                    continue;
                }
                let bars = bars_of(row);
                let sizes: Vec<i32> = bars.iter().flatten().map(|b| bar::whole(self, env, m, &[*b], false)).collect();
                let choice = is_choice(row);
                let after: Option<(usize, i32)> = end.filter(|_| choice);
                // one is left for all of those that come after it, also while what brings them is not chosen: when they come nothing else moves
                let next = usize::from(!choice && first[k + 1..].iter().any(|row| is_choice(row) || is_seen(row)));
                let taken = after.map_or(0, |a| a.1);
                if choice && comes == 0 {
                    // of all that come together
                    let all: Vec<i32> = first[k..].iter().filter(|row| is_choice(row)).flat_map(|row| bars_of(row)).flatten().map(|b| bar::whole(self, env, m, &[b], false)).collect();
                    comes = fit::rows_of_choice(&all, gap, room, &fit::flow(&all, gap, room, usize::MAX, taken));
                }
                let there = if choice { always + comes } else { fit::ROWS };
                let left = there.min(fit::ROWS + usize::from(choice)).saturating_sub(used + next);
                let most = if after.is_some() { left + 1 } else { left.max(1) };
                let lines = fit::flow(&sizes, gap, room, most, taken);
                let base = rows.len();
                let index = |line: usize| match after {
                    Some((at, _)) if line == 0 => at,
                    Some(_) => base + line - 1,
                    None => base + line,
                };
                let last = lines.last().copied().unwrap_or(0);
                rows.resize_with(rows.len().max(index(last) + 1), Vec::new);
                // one that is out of sight stays beside the one before it
                let (mut next, mut line) = (lines.iter(), lines.first().copied().unwrap_or(0));
                for (id, bar) in row.iter().zip(&bars) {
                    if bar.is_some() {
                        line = next.next().copied().unwrap_or(line);
                    }
                    rows[index(line)].push(id);
                }
                let on_last: i32 = sizes.iter().zip(&lines).filter(|(_, l)| **l == last).map(|(s, _)| s + gap).sum::<i32>() - gap;
                let taken = match after {
                    Some((_, taken)) if last == 0 => taken + gap + on_last,
                    _ => on_last,
                };
                used += rows.len() - base;
                if !choice {
                    always = used;
                }
                end = Some((index(last), taken));
            }
            for row in rows {
                a = a.row(side, &row);
            }
        }
        for (id, at) in self.first.over() {
            a = a.loose(id, *at);
        }
        a
    }

    /// Puts the toolbars of the first arrangement in the rows they need now.
    fn flow(&self, env: &mut Env, m: &Metrics) {
        if !self.flows || !self.is_first() {
            return;
        }
        let a = self.in_rows(env, m).remembering(&self.arrangement.borrow());
        if *self.arrangement.borrow() != a {
            self.arrangement.replace(a.clone());
        }
        self.flowed.replace(Some(a));
    }

    /// How high the ribbon would be, at most, with one more of the tabs that are only there sometimes.
    fn most_height(&self, env: &mut Env, m: &Metrics) -> i32 {
        let now = self.geo.borrow().top;
        if self.is_ribbon() || self.screen.get().is_some() || self.drag.borrow().as_ref().is_some_and(|d| d.moving) {
            return now;
        }
        let rows = |s: &Shared, env: &mut Env| {
            let flowed = (s.flows && s.is_first()).then(|| s.in_rows(env, m));
            let a = flowed.unwrap_or_else(|| s.arrangement.borrow().clone());
            let seen = |row: &&Vec<String>| row.iter().any(|id| s.bar_index(id).is_some_and(|b| s.shows_bar(b)));
            a.rows(DockSide::Top).iter().filter(seen).count() as i32
        };
        let [_, before, _, after] = m.shape.dock_pad;
        let across = m.shape.bar_pad[1] + m.tool + m.shape.bar_pad[3];
        let thick = |n: i32| if n == 0 { 0 } else { before + n * across + (n - 1) * m.shape.bar_gap + after };
        let there = rows(self, env);
        let more = (0..self.tabs.len()).filter(|t| self.tabs[*t].contextual && !self.shows_tab(*t)).map(|t| self.with_tab(t, || rows(self, env))).max().unwrap_or(0);
        now + thick(more.max(there)) - thick(there)
    }

    /// Where a toolbar goes that is let go over a row without room for it, among those in sight: to a row of its own below, with the line
    /// that shows it. `None` where the row has the room, or has it already.
    pub fn beside_full(&self, env: &mut Env, to: DropAt, b: usize) -> Option<(DropAt, Rect)> {
        if !self.flows || to.fresh || to.at.side.is_vertical() {
            return None;
        }
        let (row, bars) = self.geo.borrow().rows[to.at.side as usize].get(to.at.line).cloned()?;
        if bars.contains(&b) {
            return None;
        }
        let m = Metrics::of(env);
        let (length, room) = self.row_length(env, &m, &bars.iter().copied().chain([b]).collect::<Vec<_>>());
        let line = env.px(3).max(1);
        let own = DropAt { at: Docked { line: to.at.line + 1, index: 0, ..to.at }, fresh: true };
        (length > room).then_some((own, [row[0], row[3], row[2], row[3] + line]))
    }

    pub fn state(&self, command: u32) -> CmdState {
        self.state.borrow().get(&command).copied().unwrap_or(PLAIN)
    }

    pub fn set_state(&self, command: u32, f: impl FnOnce(&mut CmdState)) {
        f(self.state.borrow_mut().entry(command).or_insert(PLAIN));
        self.version.set(self.version.get().wrapping_add(1));
    }

    pub fn is_ribbon(&self) -> bool {
        self.form.get() == Form::Ribbon
    }

    /// Shows the groups of `tab` in the place of those that are there.
    pub fn turn_to(&self, env: &Env, tab: usize) {
        let before = self.tab.replace(tab);
        let mut turn = self.turn.borrow_mut();
        let mut gone = self.geo.borrow().panel_layout.clone();
        let (later, mut from, mut at) = (tab > before, (0, ONE), None);
        if let Some(t) = turn.take().filter(|t| t.to == before) {
            // it was still on its way: what is seen goes on from where it is
            match t.seen.get() {
                Some(seen) if seen.late => from = seen.come,
                seen => {
                    from = seen.map_or(t.from, |s| s.gone);
                    at = seen.map_or(t.at, |s| Some(s.come)).filter(|_| t.later == later);
                    gone = t.gone;
                }
            }
        }
        *turn = Some(Turn { to: tab, later, gone, from, at, since: env.clock, seen: Cell::new(None) });
    }

    pub fn bar_index(&self, id: &str) -> Option<usize> {
        self.bars.iter().position(|b| b.id == id)
    }

    /// A tab with no groups and nothing else to open: it opens nothing.
    pub fn is_empty_tab(&self, tab: usize) -> bool {
        let t = &self.tabs[tab];
        match &t.what {
            Opening::Groups(g) if self.is_ribbon() => g.is_empty(),
            Opening::Groups(_) => t.menu.is_empty() && self.groups_seen(tab).is_empty(),
            _ => false,
        }
    }

    /// The tab opens its screen, and not a menu.
    pub fn opens_screen(&self, tab: usize) -> bool {
        let t = &self.tabs[tab];
        matches!(t.what, Opening::Screen(_)) && (self.is_ribbon() || t.over == OverBars::Open || t.menu.is_empty())
    }

    /// The tabs over the toolbars are menus: not every tab with groups opens its ribbon.
    pub fn menu_bar(&self) -> bool {
        !self.is_ribbon() && !self.tabs.iter().filter(|t| matches!(t.what, Opening::Groups(_))).all(|t| t.over == OverBars::Open)
    }

    // ----- what a command does -----

    /// The state of `command` after it was used: toggles turn over, and one of a set is on.
    pub fn turn(&self, command: u32) -> Vec<u32> {
        let Some(at) = self.first_with(command) else { return Vec::new() };
        match self.tool(at).kind {
            ToolKind::Toggle | ToolKind::Check => {
                self.set_state(command, |s| s.on = !s.on);
                alloc::vec![command]
            }
            ToolKind::Radio(set) => {
                let all: Vec<u32> = self.all_tools().filter(|a| matches!(self.tool(*a).kind, ToolKind::Radio(s) if s == set)).map(|a| self.tool(a).command).collect();
                all.iter().for_each(|c| self.set_state(*c, |s| s.on = *c == command));
                all
            }
            _ => Vec::new(),
        }
    }

    pub fn apply(&self, cx: &mut EventCx<'_>, command: u32) {
        for c in self.turn(command) {
            self.redraw_command(cx, c);
        }
    }

    pub fn choose(&self, cx: &mut EventCx<'_>, at: At, item: usize) {
        let t = self.tool(at);
        let color = t.choice().and_then(|c| c.colors.get(item).copied());
        self.set_state(t.command, |s| {
            s.chosen = Some(item);
            s.swatch = color.or(s.swatch);
        });
        self.redraw_command(cx, t.command);
        cx.emit(Action::Command(t.command));
    }

    /// A number that a menu or a list told. True when the menu stays open.
    pub fn perform(self: &Rc<Self>, cx: &mut EventCx<'_>, command: u32, menu_of: Option<At>) -> bool {
        if command >= CHOOSE {
            let mut row = (command - CHOOSE) as usize;
            for at in self.all_tools() {
                let rows = self.rows_in_menu(at);
                if row < rows {
                    if let Some(item) = self.tool(at).choice().and_then(|c| rows_name(c, row)) {
                        self.choose(cx, at, item);
                    }
                    break;
                }
                row -= rows;
            }
            return false;
        }
        if command >= BASE {
            return Act::read(command).is_some_and(|a| self.act(cx, a));
        }
        // the colour of the entry is what the tool shows from now on
        let swatch = |at: At| match &self.tool(at).kind {
            ToolKind::Drop(Opens::Menu(entries)) | ToolKind::Split(Opens::Menu(entries)) => swatch_of(entries, command).map(|c| (at, c)),
            _ => None,
        };
        if let Some((at, color)) = menu_of.and_then(swatch).or_else(|| self.all_tools().find_map(swatch)) {
            self.set_state(self.tool(at).command, |s| s.swatch = Some(color));
            self.redraw_command(cx, self.tool(at).command);
        }
        if self.first_with(command).is_none() && self.has_tick(command) {
            self.set_state(command, |s| s.on = !s.on);
        }
        self.apply(cx, command);
        cx.emit(Action::Command(command));
        false
    }

    /// A menu has an entry with this number that is ticked and stays.
    fn has_tick(&self, command: u32) -> bool {
        self.tabs.iter().any(|t| ticked(&t.menu, command))
            || self.all_tools().any(|at| {
                let t = self.tool(at);
                matches!(&t.kind, ToolKind::Drop(Opens::Menu(m)) | ToolKind::Split(Opens::Menu(m)) if ticked(m, command))
                    || t.choice().is_some_and(|c| ticked(&c.actions, command))
            })
    }

    /// The rows of the list of a tool, headings included.
    fn rows_in_menu(&self, at: At) -> usize {
        self.tool(at).choice().map_or(0, |c| c.names.len() + c.titles.len())
    }

    /// The number that chooses the first row of the list of the tool `at` in a menu.
    pub fn choose_command(&self, at: At) -> u32 {
        CHOOSE + self.all_tools().take_while(|a| *a != at).map(|a| self.rows_in_menu(a)).sum::<usize>() as u32
    }

    fn act(self: &Rc<Self>, cx: &mut EventCx<'_>, act: Act) -> bool {
        match act {
            Act::Tab(i) => {
                let anchor = cx.rect;
                self.reopened.set(crate::strip::select_tab(self, cx, i, anchor, false));
            }
            Act::Ask(i) => {
                let anchor = self.menu_at.take().unwrap_or(cx.rect);
                if let Some(at) = self.all_tools().nth(i) {
                    self.reopened.set(self.open_live(cx, at, anchor));
                }
            }
            Act::ShowBar(b) => {
                let shown = self.arrangement.borrow().place(&self.bars[b].id).is_some();
                if shown {
                    self.arrangement.borrow_mut().hide(&self.bars[b].id);
                } else {
                    self.show_bar(cx.env, b);
                }
                // the menu stays, to tick others
                self.laid_out_anew(cx);
                return true;
            }
            Act::Flip(b) => self.flip(cx, b),
            Act::HideBar(b) => self.hide_bar(cx, b),
            Act::Lock => {
                self.locked.set(!self.locked.get());
                self.changed(cx);
            }
            Act::First => {
                *self.arrangement.borrow_mut() = self.first.clone();
                self.changed(cx);
            }
            Act::Form => self.toggle_form(cx),
        }
        false
    }

    /// Lets a docked toolbar loose, or puts a loose one back.
    pub fn flip(&self, cx: &mut EventCx<'_>, b: usize) {
        let docked = matches!(self.arrangement.borrow().place(&self.bars[b].id), Some(Place::Docked(_)));
        if self.locked.get() || docked && !self.may_be_loose {
            return;
        }
        let near = {
            let geo = self.geo.borrow();
            let r = geo.bars.get(b).copied().unwrap_or_default();
            let s = cx.env.scale();
            (s.logical(r[0]) + 20, s.logical(r[3]) + 24)
        };
        self.arrangement.borrow_mut().flip(&self.bars[b].id, near);
        self.limit();
        self.changed(cx);
    }

    /// Every toolbar is where it may be.
    fn limit(&self) {
        self.arrangement.borrow_mut().limit(&self.docks, self.may_be_loose);
    }

    pub fn hide_bar(&self, cx: &mut EventCx<'_>, b: usize) {
        self.arrangement.borrow_mut().hide(&self.bars[b].id);
        self.changed(cx);
    }

    /// Shows a hidden toolbar where it was, and a new one where it fits.
    pub fn show_bar(&self, env: &mut Env, b: usize) {
        let new = self.arrangement.borrow_mut().show(&self.bars[b].id);
        if new {
            let row = match self.arrangement.borrow().place(&self.bars[b].id) {
                Some(Place::Docked(at)) => self.arrangement.borrow().rows(at.side)[at.line].clone(),
                _ => return,
            };
            let m = Metrics::of(env);
            let bars: Vec<usize> = row.iter().filter_map(|id| self.bar_index(id)).filter(|b| self.shows_bar(*b)).collect();
            let (taken, room) = self.row_length(env, &m, &bars);
            if taken > room {
                self.arrangement.borrow_mut().own_row(&self.bars[b].id);
            }
        }
        self.limit();
    }

    /// Leaves the screen that another thing takes the place of; true when there was one. The focus goes to the tabs.
    pub fn leave_screen(&self, cx: &mut EventCx<'_>) -> bool {
        if self.screen.take().is_none() {
            return false;
        }
        cx.emit(Action::Command(Ribbon::LEFT));
        if let Some(strip) = self.nodes.borrow().strip {
            cx.focus(strip);
        }
        true
    }

    pub fn toggle_form(&self, cx: &mut EventCx<'_>) {
        self.leave_screen(cx);
        self.form.set(if self.is_ribbon() { Form::Toolbars } else { Form::Ribbon });
        self.changed(cx);
    }

    /// Opens the screen of a tab.
    pub fn visit(&self, cx: &mut EventCx<'_>, tab: usize) {
        let Some(slot) = self.nodes.borrow().screen(tab) else { return };
        self.screen.set(Some(tab));
        cx.close_owned();
        cx.emit(Action::Command(Ribbon::VISITED));
        self.touch(cx);
        cx.relayout();
        cx.focus(slot);
        cx.focus_in(slot);
    }

    /// Leaves the screen; the focus goes back to its tab.
    pub fn back(&self, cx: &mut EventCx<'_>) {
        let Some(tab) = self.screen.take() else { return };
        self.came_from.set(Some(tab));
        cx.close_owned();
        cx.emit(Action::Command(Ribbon::LEFT));
        self.touch(cx);
        cx.relayout();
        if let Some(strip) = self.nodes.borrow().strip {
            cx.focus(strip);
        }
    }

    // ----- changes -----

    /// The corner of the ribbon, told by one of its parts, or as it was last arranged.
    pub fn origin(&self, cx: &EventCx<'_>) -> (i32, i32) {
        let nodes = self.nodes.borrow();
        let geo = self.geo.borrow();
        let at = |r: Rect| (cx.rect[0] - r[0], cx.rect[1] - r[1]);
        if Some(cx.id) == nodes.strip {
            at(geo.strip)
        } else if Some(cx.id) == nodes.ends {
            at(geo.ends)
        } else if Some(cx.id) == nodes.root {
            (cx.rect[0], cx.rect[1])
        } else if let Some(b) = nodes.bars.iter().position(|n| *n == cx.id) {
            geo.bars.get(b).map_or(geo.origin, |r| at(*r))
        } else {
            geo.origin
        }
    }

    /// Asks for the paint of all of the ribbon but the content of the app.
    pub fn touch(&self, cx: &mut EventCx<'_>) {
        let by = self.origin(cx);
        let geo = self.geo.borrow();
        let rects = [geo.strip, geo.ends, geo.panel, geo.screen].into_iter().chain(geo.docks).chain(geo.bars.iter().copied());
        for r in rects.filter(|r| !shape::is_empty(*r)) {
            cx.redraw_in(shape::inset(moved(r, by), -cx.spill()));
        }
    }

    /// The form, the lock or the places changed.
    pub fn changed(&self, cx: &mut EventCx<'_>) {
        cx.close_owned();
        self.laid_out_anew(cx);
    }

    /// Puts the loose toolbars over the docked ones, the last of the arrangement in front, and the line of a drop over
    /// all. It is called after every change of the arrangement.
    pub fn restack(&self, mut raise: impl FnMut(NodeId)) {
        let nodes = self.nodes.borrow();
        let loose: Vec<NodeId> = self.arrangement.borrow().over().iter().filter_map(|l| self.bar_index(&l.0)).filter_map(|b| nodes.bars.get(b).copied()).collect();
        loose.into_iter().chain(nodes.line).for_each(&mut raise);
    }

    /// The same, leaving open what is.
    fn laid_out_anew(&self, cx: &mut EventCx<'_>) {
        self.restack(|n| cx.raise(n));
        self.touch(cx);
        cx.relayout();
        cx.emit(Action::Command(Ribbon::CHANGED));
        if let Some(f) = self.focused.get()
            && !self.stays(f)
            && let Some(heir) = self.heir(f)
        {
            cx.focus(heir);
        }
    }

    /// The bar of the row of `b` when the rows are locked, by the arrangement.
    fn head(&self, b: usize) -> Option<usize> {
        let a = self.arrangement.borrow();
        match a.place(&self.bars[b].id)? {
            Place::Docked(at) if self.locked.get() => a.rows(at.side)[at.line].iter().filter_map(|id| self.bar_index(id)).find(|b| self.shows_bar(*b)),
            _ => Some(b),
        }
    }

    /// The part with this node will still be seen.
    pub fn stays(&self, node: NodeId) -> bool {
        let nodes = self.nodes.borrow();
        let screen = self.screen.get();
        let window = screen.is_some_and(|t| matches!(self.tabs[t].what, Opening::Screen(Cover::Window)));
        if Some(node) == nodes.strip || Some(node) == nodes.ends {
            !window
        } else if let Some(t) = nodes.panels.iter().position(|n| *n == node) {
            self.is_ribbon() && self.tab.get() == t && screen.is_none() && self.shows_tab(t)
        } else if let Some(b) = nodes.bars.iter().position(|n| *n == node) {
            !self.is_ribbon() && screen.is_none() && self.shows_bar(b) && self.head(b) == Some(b)
        } else {
            true
        }
    }

    /// Who gets the focus of a part that goes.
    pub fn heir(&self, node: NodeId) -> Option<NodeId> {
        let nodes = self.nodes.borrow();
        if let Some(b) = nodes.bars.iter().position(|n| *n == node)
            && !self.is_ribbon()
            && let Some(head) = self.head(b).filter(|h| *h != b)
        {
            return Some(nodes.bars[head]);
        }
        nodes.strip
    }

    /// Asks for the paint of every tool that shows `command`.
    pub fn redraw_command(&self, cx: &mut EventCx<'_>, command: u32) {
        let by = self.origin(cx);
        let geo = self.geo.borrow();
        let mut rects = Vec::new();
        let mut look = |lay: &Layout, at: Rect| {
            rects.extend(self.rects_of(lay, command).map(|r| moved(r, (at[0], at[1]))));
        };
        for (b, lay) in geo.layouts.iter().enumerate() {
            if !shape::is_empty(geo.bars[b]) {
                look(lay, geo.bars[b]);
            }
        }
        if !shape::is_empty(geo.panel) {
            look(&geo.panel_layout, geo.panel);
        }
        let checks = self.all_tools().any(|at| self.tool(at).command == command && matches!(self.tool(at).kind, ToolKind::Check));
        let wide = if checks { cx.spill().max(crate::tools::around(cx.env, Look::Check)) } else { cx.spill() };
        for r in rects {
            cx.redraw_in(shape::inset(moved(r, by), -wide));
        }
    }

    /// The command that an entry of a menu is of. One that opens something is of the tool that opens it.
    fn command_of_entry(&self, e: &MenuEntry) -> Option<u32> {
        if let Some(Act::Ask(i)) = Act::read(e.command) {
            return self.all_tools().nth(i).map(|at| self.tool(at).command);
        }
        (!e.separator && (e.is_command() || self.first_with(e.command).is_some())).then_some(e.command)
    }

    /// Gives the entries of an open menu the state of these commands.
    fn follow(&self, entries: &mut [MenuEntry], commands: &[u32]) {
        for e in entries {
            if let Some(command) = self.command_of_entry(e).filter(|c| commands.contains(c)) {
                let state = self.state(command);
                e.enabled = state.enabled;
                if e.is_command() {
                    e.checked = e.checked.map(|_| state.on);
                }
            }
            self.follow(&mut e.submenu, commands);
        }
    }

    /// The rectangles of a layout that show `command`.
    pub fn rects_of<'a>(&'a self, lay: &'a Layout, command: u32) -> impl Iterator<Item = Rect> + 'a {
        // what opens the tools of a group is as they are
        let has = move |g: usize| self.group(g).settings == Some(command) || self.group(g).tools.iter().any(|t| t.command == command);
        let shows = move |what| match what {
            What::Group(g) => has(g),
            // in a locked row, the one of all its toolbars
            What::Overflow(b) => self.row_of(b).unwrap_or_else(|| alloc::vec![b]).iter().flat_map(|b| &self.bars[*b].groups).any(|g| has(*g)),
            what => self.command_of(what) == Some(command),
        };
        let pieces = lay.pieces.iter().filter(move |p| shows(p.what)).map(|p| p.rect);
        pieces.chain(lay.decos.iter().filter_map(move |d| match d {
            Deco::Frame(r, c) if *c == command => Some(*r),
            _ => None,
        }))
    }

    /// Tells where a toolbar is.
    pub fn tell(&self, env: &Env, b: usize) {
        let w = &env.words;
        let name = &self.bars[b].label;
        let text = match self.arrangement_seen().place(&self.bars[b].id) {
            Some(Place::Docked(at)) => {
                let (side, line) = match at.side {
                    DockSide::Top => (&w.side_top, &w.row),
                    DockSide::Bottom => (&w.side_bottom, &w.row),
                    DockSide::Start => (&w.side_start, &w.column),
                    DockSide::End => (&w.side_end, &w.column),
                };
                format!("{name}: {side}, {line} {}, {} {}", at.line + 1, w.place, at.index + 1)
            }
            Some(Place::Loose(_)) => format!("{name}: {}", w.loose),
            None => String::new(),
        };
        *self.said.borrow_mut() = text;
    }

    /// The bar menu at a point, or at a rectangle, owned by the component of `cx`. `of` is the toolbar it is over.
    pub fn open_bars_menu(&self, cx: &mut EventCx<'_>, how: Layer, of: Option<usize>) {
        let entries = crate::menus::bars_menu(self, cx.env, of);
        cx.close_owned();
        cx.open(hearing(MenuPopup::new(entries).named(&cx.env.words.toolbars)), how);
    }
}

/// A menu of the ribbon, which hears its key.
pub(crate) fn hearing(menu: MenuPopup) -> MenuPopup {
    menu.on_key(FORM_KEY.0, FORM_KEY.1, Act::Form.command())
}

/// The state that the entries of a menu begin with.
fn seed(state: &mut BTreeMap<u32, CmdState>, entries: &[MenuEntry]) {
    for e in entries {
        if e.is_command() {
            state.entry(e.command).or_insert(CmdState { on: e.checked == Some(true), enabled: e.enabled, ..PLAIN });
        }
        seed(state, &e.submenu);
    }
}

/// A check entry that stays, with this number.
fn ticked(entries: &[MenuEntry], command: u32) -> bool {
    entries.iter().any(|e| e.is_command() && e.command == command && e.stays && e.checked.is_some() || ticked(&e.submenu, command))
}

fn swatch_of(entries: &[MenuEntry], command: u32) -> Option<Rgb> {
    entries.iter().find_map(|e| if e.command == command && e.swatch.is_some() { e.swatch } else { swatch_of(&e.submenu, command) })
}

/// The ribbon. [`Ribbon::build`] puts it in the tree with all its parts.
///
/// It emits `Command(n)` for a command, after its state changed, and [`Ribbon::CHANGED`], [`Ribbon::VISITED`] and
/// [`Ribbon::LEFT`] for what happens to itself; [`RibbonNodes::is_from`] tells its events.
pub struct Ribbon {
    pub(crate) shared: Rc<Shared>,
}

/// The nodes of a ribbon that the app uses.
#[derive(Clone, Debug)]
pub struct RibbonNodes {
    /// The ribbon.
    pub ribbon: NodeId,
    /// Where the document of the app goes.
    pub content: NodeId,
    screens: Vec<(usize, NodeId)>,
    all: Vec<NodeId>,
}

impl RibbonNodes {
    /// Where the content of the screen of tab `i` goes.
    pub fn screen(&self, i: usize) -> Option<NodeId> {
        self.screens.iter().find(|s| s.0 == i).map(|s| s.1)
    }

    /// An event with this source is of the ribbon.
    pub fn is_from(&self, source: NodeId) -> bool {
        self.all.contains(&source)
    }
}

impl Ribbon {
    /// Told for a new form, tab, arrangement or lock.
    pub const CHANGED: u32 = BASE;
    /// Told when a screen opens.
    pub const VISITED: u32 = BASE + 1;
    /// Told when a screen closes.
    pub const LEFT: u32 = BASE + 2;

    /// A ribbon with these tabs.
    pub fn new(name: &str, tabs: Vec<RibbonTab>) -> Ribbon {
        let mut groups = Vec::new();
        for (t, tab) in tabs.iter().enumerate() {
            groups.extend((0..tab.groups_of().len()).map(|i| (t, i)));
        }
        let mut state = BTreeMap::new();
        for (t, i) in &groups {
            for tool in tabs[*t].groups_of()[*i].tools.iter().filter(|t| !t.is_separator()) {
                let s: &mut CmdState = state.entry(tool.command).or_insert(PLAIN);
                s.on |= tool.on;
                s.enabled &= tool.enabled;
                s.swatch = s.swatch.or(tool.swatch);
                if let Some(c) = tool.choice() {
                    s.chosen = s.chosen.or(c.chosen);
                    s.swatch = s.swatch.or_else(|| c.chosen.and_then(|i| c.colors.get(i).copied()));
                }
            }
        }
        // and what only a menu has; a tool says it first
        for (t, i) in &groups {
            for tool in &tabs[*t].groups_of()[*i].tools {
                if let ToolKind::Drop(Opens::Menu(m)) | ToolKind::Split(Opens::Menu(m)) = &tool.kind {
                    seed(&mut state, m);
                }
                if let Some(c) = tool.choice() {
                    seed(&mut state, &c.actions);
                }
            }
        }
        tabs.iter().for_each(|t| seed(&mut state, &t.menu));
        let has_groups = |t: &RibbonTab| !t.groups_of().is_empty() && !t.hidden;
        let tab = tabs.iter().position(has_groups).unwrap_or(0);
        let hidden = Hidden::at_first(&tabs, &groups);
        let shared = Shared {
            name: name.into(),
            tabs,
            groups,
            bars: Vec::new(),
            state: RefCell::new(state),
            form: Cell::new(Form::Ribbon),
            tab: Cell::new(tab),
            screen: Cell::new(None),
            locked: Cell::new(false),
            arrangement: RefCell::new(Arrangement::new()),
            first: Arrangement::new(),
            flows: false,
            flowed: RefCell::default(),
            menus_beside: false,
            docks: DockSide::ALL.to_vec(),
            may_be_loose: true,
            open_content: false,
            hidden: RefCell::new(hidden),
            asked: RefCell::default(),
            askers: RefCell::default(),
            last_live: RefCell::default(),
            answered: RefCell::default(),
            menu_at: Cell::new(None),
            geo: RefCell::new(Geo::default()),
            nodes: RefCell::new(Nodes::default()),
            focused: Cell::new(None),
            drag: RefCell::new(None),
            carried: RefCell::new(None),
            said: RefCell::new(String::new()),
            dirty: Cell::new(0),
            version: Cell::new(0),
            came_from: Cell::new(None),
            over_tab: Cell::new((0, [0; 4])),
            reopened: Cell::new(None),
            turn: RefCell::new(None),
        };
        let mut ribbon = Ribbon { shared: Rc::new(shared) };
        ribbon.set_bars(BarsPer::Group);
        ribbon
    }

    fn setup(&mut self) -> &mut Shared {
        // only `build` hands out more references
        Rc::get_mut(&mut self.shared).expect("the ribbon is not in the tree yet")
    }

    fn set_bars(&mut self, per: BarsPer) {
        let s = self.setup();
        s.bars = match per {
            BarsPer::Group => (0..s.groups.len()).map(|g| BarDef { id: s.group(g).id.clone(), label: s.group(g).label.clone(), groups: alloc::vec![g] }).collect(),
            BarsPer::Tab => (0..s.tabs.len())
                .filter(|t| !s.tabs[*t].groups_of().is_empty())
                .map(|t| BarDef { id: s.tabs[t].id.clone(), label: s.tabs[t].label.clone(), groups: s.groups_of(t).collect() })
                .collect(),
        };
        // without an arrangement of the app: the toolbars of the first tab with groups, in one row
        let first = s.tab.get();
        let ids: Vec<&str> = s.bars.iter().filter(|b| b.groups.iter().any(|g| s.groups[*g].0 == first)).map(|b| b.id.as_str()).collect();
        let a = Arrangement::new().top(&ids);
        s.arrangement = RefCell::new(a.clone());
        s.first = a;
    }

    /// What makes one toolbar. Say it before the arrangement.
    pub fn bars(mut self, per: BarsPer) -> Ribbon {
        self.set_bars(per);
        self
    }

    /// Where the toolbars are at first.
    pub fn arrangement(mut self, arrangement: Arrangement) -> Ribbon {
        let s = self.setup();
        let mut a = arrangement;
        a.keep(|id| s.bars.iter().any(|b| b.id == id));
        s.arrangement = RefCell::new(a.clone());
        s.first = a;
        self
    }

    /// The form at first.
    pub fn form_at_first(mut self, form: Form) -> Ribbon {
        self.setup().form.set(form);
        self
    }

    /// The tab at first.
    pub fn tab_at_first(mut self, tab: usize) -> Ribbon {
        let s = self.setup();
        if s.tabs.get(tab).is_some_and(|t| matches!(t.what, Opening::Groups(_)) && !t.hidden) {
            s.tab.set(tab);
        }
        self
    }

    /// The sides where a toolbar may be; every one when not said. A toolbar that an arrangement has somewhere else goes to the top, or
    /// to the first of these when that is not one of them.
    pub fn docks(mut self, sides: &[DockSide]) -> Ribbon {
        self.setup().docks = sides.to_vec();
        self
    }

    /// Whether a toolbar may be loose over the document; it may when not said. When not, one that is let go over it goes back.
    pub fn loose(mut self, on: bool) -> Ribbon {
        self.setup().may_be_loose = on;
        self
    }

    /// Paints nothing where the content of the app goes, for a host that has the document somewhere below the ribbon and shows only
    /// [`Ribbon::surfaces`].
    pub fn open_content(mut self) -> Ribbon {
        self.setup().open_content = true;
        self
    }

    /// The toolbars of a row that do not fit in it go on in the next one, up to four rows in all, for as long as the user moves none: the rows are
    /// those of the first arrangement again in a wider window. One that is let go over a full row gets its own. When not said, a row stays one, and
    /// its toolbars give their tools away.
    pub fn flow(mut self, on: bool) -> Ribbon {
        self.setup().flows = on;
        self
    }

    /// In the menu of a tab, what the app has instead of the menu of a tool ([`Opens::Live`] that answers `None`) opens beside its entry and the
    /// menu stays. It is not told by [`Ribbon::take_asked`]: the host asks each menu for [`uui_overlays::MenuPopup::beside`].
    pub fn menus_beside(mut self, on: bool) -> Ribbon {
        self.setup().menus_beside = on;
        self
    }

    /// The toolbars locked at first.
    pub fn locked_at_first(mut self, on: bool) -> Ribbon {
        self.setup().locked.set(on);
        self
    }

    /// Puts the ribbon under `parent`, with all its parts.
    pub fn build(mut self, ui: &mut Ui, parent: NodeId) -> RibbonNodes {
        let s = self.setup();
        s.first.limit(&s.docks, s.may_be_loose);
        s.limit();
        let s = self.shared.clone();
        let root = ui.add(parent, self);
        let mut nodes = Nodes { root: Some(root), ..Nodes::default() };
        // in the order they are painted
        nodes.docks = DockSide::ALL.into_iter().map(|side| ui.add(root, Dock::new(s.clone(), side))).collect();
        nodes.strip = Some(ui.add(root, Strip::new(s.clone())));
        nodes.ends = Some(ui.add(root, Ends::new(s.clone())));
        nodes.panels = (0..s.tabs.len()).map(|t| ui.add(root, Panel::of_tab(s.clone(), t))).collect();
        nodes.content = Some(ui.add(root, Content { open: s.open_content }));
        nodes.bars = (0..s.bars.len()).map(|b| ui.add(root, Bar::new(s.clone(), b))).collect();
        for t in 0..s.tabs.len() {
            if matches!(s.tabs[t].what, Opening::Screen(_)) {
                nodes.screens.push((t, ui.add(root, Screen::new(s.clone(), t))));
            }
        }
        nodes.line = Some(ui.add(root, Line::new(s.clone())));
        let all: Vec<NodeId> = [nodes.root, nodes.strip, nodes.ends].into_iter().flatten().chain(nodes.panels.iter().copied()).chain(nodes.bars.iter().copied()).chain(nodes.docks.iter().copied()).collect();
        let out = RibbonNodes { ribbon: root, content: nodes.content.unwrap_or(root), screens: nodes.screens.clone(), all };
        *s.nodes.borrow_mut() = nodes;
        s.restack(|n| ui.raise(n));
        out
    }

    // ----- getters -----

    /// The form it has.
    pub fn form(&self) -> Form {
        self.shared.form.get()
    }

    /// The tab whose groups the ribbon shows.
    pub fn tab(&self) -> usize {
        self.shared.tab.get()
    }

    /// The tab whose screen is open.
    pub fn screen(&self) -> Option<usize> {
        self.shared.screen.get()
    }

    /// Where the toolbars are.
    pub fn arrangement_now(&self) -> Arrangement {
        self.shared.arrangement.borrow().clone()
    }

    /// How high the ribbon may still get, in display pixels: with the toolbars of one more of the tabs that are only there sometimes
    /// ([`RibbonTab::contextual`]). It is its height where no row would come, and with the groups in sight. For a host that keeps that room, so that
    /// what is chosen in its document does not move with it.
    pub fn most_height(ui: &mut Ui, id: NodeId) -> i32 {
        ui.layout();
        let Some(s) = Ribbon::shared_of(ui, id) else { return 0 };
        let m = Metrics::of(&ui.env);
        s.most_height(&mut ui.env, &m)
    }

    /// The same for the app to keep: while the user moved none, the first arrangement and not the rows it has in this window
    /// ([`Ribbon::flow`]).
    pub fn arrangement_kept(&self) -> Arrangement {
        if self.shared.is_first() { self.shared.first.clone() } else { self.arrangement_now() }
    }

    /// Where the toolbars were at first, and go back to when the user asks for it.
    pub fn first_arrangement(&self) -> Arrangement {
        self.shared.first.clone()
    }

    /// The toolbars are locked.
    pub fn is_locked(&self) -> bool {
        self.shared.locked.get()
    }

    /// The command is on.
    pub fn is_on(&self, command: u32) -> bool {
        self.shared.state(command).on
    }

    /// The command can be used.
    pub fn is_enabled(&self, command: u32) -> bool {
        self.shared.state(command).enabled
    }

    /// What the box, the gallery or the list of the command has chosen.
    pub fn chosen(&self, command: u32) -> Option<usize> {
        self.shared.state(command).chosen
    }

    /// The colour the command shows.
    pub fn swatch(&self, command: u32) -> Option<Rgb> {
        self.shared.state(command).swatch
    }

    // ----- changes by the app -----

    pub(crate) fn shared_of(ui: &Ui, id: NodeId) -> Option<Rc<Shared>> {
        ui.get::<Ribbon>(id).map(|r| r.shared.clone())
    }

    /// Paints again the tools that show `commands`, and nothing else: those in sight, and those of what the ribbon has
    /// open. The menus of the tabs are made when they open.
    fn show_state(ui: &mut Ui, s: &Shared, commands: &[u32]) {
        let nodes = s.nodes.borrow().clone();
        for &c in commands {
            s.dirty.set(c);
            for (b, node) in nodes.bars.iter().enumerate() {
                let shows = {
                    let geo = s.geo.borrow();
                    geo.bars.get(b).is_some_and(|r| !shape::is_empty(*r)) && geo.layouts.get(b).is_some_and(|l| s.rects_of(l, c).next().is_some())
                };
                if shows {
                    ui.get_mut::<Bar>(*node);
                }
            }
            let panel = {
                let geo = s.geo.borrow();
                (!shape::is_empty(geo.panel) && s.rects_of(&geo.panel_layout, c).next().is_some()).then(|| s.tab.get())
            };
            if let Some(node) = panel.and_then(|t| nodes.panels.get(t)) {
                ui.get_mut::<Panel>(*node);
            }
        }
        let owners = if ui.layer_count() > 0 { Ribbon::owners(s) } else { Vec::new() };
        for owner in owners {
            // the entries of a live menu, and of those opened from it, say themselves how they are; but for the first ones of that of a
            // split tool, which are its other half
            let (mut at, mut live) = (owner, false);
            while let Some(layer) = ui.owned_layer(at) {
                if ui.get::<Panel>(layer).is_some() {
                    for &c in commands {
                        s.dirty.set(c);
                        ui.get_mut::<Panel>(layer);
                    }
                } else if let Some(menu) = ui.get::<MenuPopup>(layer) {
                    let ours = if live { Some(0) } else { s.last_live(menu.entries()) };
                    live = ours.is_some();
                    if ours != Some(0)
                        && let Some(menu) = ui.get_mut::<MenuPopup>(layer)
                    {
                        let entries = menu.entries_mut();
                        let n = ours.unwrap_or(entries.len());
                        s.follow(&mut entries[..n], commands);
                    }
                } else {
                    crate::popup::repaint(ui, layer);
                }
                at = layer;
            }
        }
    }

    /// Turns a toggle, a check or one of a set on or off.
    pub fn set_on(ui: &mut Ui, id: NodeId, command: u32, on: bool) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if s.state(command).on == on {
            return;
        }
        let mut told = alloc::vec![command];
        if on && s.first_with(command).is_some_and(|at| matches!(s.tool(at).kind, ToolKind::Radio(_))) {
            told = s.turn(command);
        } else {
            s.set_state(command, |c| c.on = on);
        }
        Ribbon::show_state(ui, &s, &told);
    }

    /// Chooses the item of a box, a gallery or a list.
    pub fn set_chosen(ui: &mut Ui, id: NodeId, command: u32, chosen: Option<usize>) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if s.state(command).chosen == chosen {
            return;
        }
        let there = |i: usize| s.all_tools().any(|at| s.tool(at).command == command && s.tool(at).choice().is_some_and(|c| i < c.names.len()));
        if chosen.is_some_and(|i| !there(i)) {
            return;
        }
        let color = chosen.and_then(|i| s.first_with(command).and_then(|at| s.tool(at).choice()).and_then(|c| c.colors.get(i).copied()));
        s.set_state(command, |c| {
            c.chosen = chosen;
            c.swatch = color.or(c.swatch);
        });
        Ribbon::show_state(ui, &s, &[command]);
    }

    /// Enables or disables a command, wherever it is.
    pub fn set_enabled(ui: &mut Ui, id: NodeId, command: u32, on: bool) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if s.state(command).enabled == on {
            return;
        }
        s.set_state(command, |c| c.enabled = on);
        Ribbon::show_state(ui, &s, &[command]);
    }

    /// Sets the colour that a command shows; `None` for none.
    pub fn set_swatch(ui: &mut Ui, id: NodeId, command: u32, color: impl Into<Option<Rgb>>) {
        let (Some(s), color) = (Ribbon::shared_of(ui, id), color.into()) else { return };
        if s.state(command).swatch == color {
            return;
        }
        s.set_state(command, |c| c.swatch = color);
        Ribbon::show_state(ui, &s, &[command]);
    }

    /// The nodes of the ribbon that may own a layer.
    pub(crate) fn owners(s: &Shared) -> Vec<NodeId> {
        let n = s.nodes.borrow();
        [n.strip, n.ends].into_iter().flatten().chain(n.panels.iter().copied()).chain(n.bars.iter().copied()).chain(n.docks.iter().copied()).collect()
    }

    /// Closes what the ribbon has open, and nothing of the app. Before the change, for the owners to hear it as they
    /// are.
    fn close_ours(ui: &mut Ui, s: &Shared) {
        for owner in Ribbon::owners(s) {
            if let Some(layer) = ui.owned_layer(owner) {
                ui.close_layer(layer);
                ui.send(owner, Event::Layer(Action::Dismiss));
            }
        }
    }

    /// A change of places by the app: what is open closes, a toolbar on its way stays where the app says, all is laid
    /// out and painted again, and the focus does not stay on what went.
    pub(crate) fn change(ui: &mut Ui, id: NodeId, s: &Shared, make: impl FnOnce()) {
        Ribbon::close_ours(ui, s);
        let left = s.screen.get();
        make();
        *s.drag.borrow_mut() = None;
        *s.carried.borrow_mut() = None;
        ui.get_mut::<Ribbon>(id);
        s.restack(|n| ui.raise(n));
        let focus = ui.focus();
        let gone = focus.filter(|f| s.focused.get() == Some(*f) && !s.stays(*f));
        ui.layout();
        if let Some(f) = gone {
            ui.focus_on(s.heir(f));
        }
        // a screen that is left gives the focus back to the tabs, unless it is with the app
        if left.is_some() && s.screen.get() != left && ui.focus().is_none_or(|f| within(ui, id, f)) {
            let strip = s.nodes.borrow().strip;
            ui.focus_on(strip);
        }
    }

    /// Changes the form.
    pub fn set_form(ui: &mut Ui, id: NodeId, form: Form) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if s.form.get() == form && s.screen.get().is_none() {
            return;
        }
        Ribbon::change(ui, id, &s, || {
            s.screen.set(None);
            s.form.set(form);
        });
    }

    /// Shows the groups of a tab.
    pub fn set_tab(ui: &mut Ui, id: NodeId, tab: usize) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if s.tabs.get(tab).is_none_or(|t| t.groups_of().is_empty()) || !s.shows_tab(tab) {
            return;
        }
        if s.is_ribbon() && s.screen.get().is_none() && s.tab.get() != tab {
            s.turn_to(&ui.env, tab);
        }
        Ribbon::change(ui, id, &s, || {
            s.screen.set(None);
            s.tab.set(tab);
        });
    }

    /// Puts the toolbars in these places. Ids that there are not are left out.
    pub fn set_arrangement(ui: &mut Ui, id: NodeId, mut arrangement: Arrangement) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        arrangement.keep(|id| s.bars.iter().any(|b| b.id == id));
        arrangement.limit(&s.docks, s.may_be_loose);
        Ribbon::change(ui, id, &s, || *s.arrangement.borrow_mut() = arrangement);
    }

    /// Locks or unlocks the toolbars.
    pub fn set_locked(ui: &mut Ui, id: NodeId, on: bool) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if s.locked.get() != on {
            Ribbon::change(ui, id, &s, || s.locked.set(on));
        }
    }

    /// Opens the screen of a tab, and gives it the focus.
    pub fn visit(ui: &mut Ui, id: NodeId, tab: usize) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        let Some(slot) = s.nodes.borrow().screen(tab).filter(|_| s.shows_tab(tab)) else { return };
        Ribbon::change(ui, id, &s, || s.screen.set(Some(tab)));
        ui.focus_on(Some(slot));
        ui.focus_in(slot);
    }

    /// Leaves the screen; the focus goes back to its tab.
    pub fn back(ui: &mut Ui, id: NodeId) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        let Some(tab) = s.screen.get() else { return };
        Ribbon::change(ui, id, &s, || {
            s.screen.set(None);
            s.came_from.set(Some(tab));
        });
        let strip = s.nodes.borrow().strip;
        ui.focus_on(strip);
    }

    /// For the app to pass on the keys of the ribbon when the focus is outside of it: Ctrl+F1 changes the form, and
    /// Escape leaves a screen. True when it was one of them.
    pub fn key(ui: &mut Ui, id: NodeId, key: Key, mods: Mods) -> bool {
        let Some(s) = Ribbon::shared_of(ui, id) else { return false };
        match key {
            _ if (key, mods) == FORM_KEY => {
                let form = if s.is_ribbon() { Form::Toolbars } else { Form::Ribbon };
                Ribbon::set_form(ui, id, form);
                true
            }
            Key::Escape if s.screen.get().is_some() => {
                Ribbon::back(ui, id);
                true
            }
            _ => false,
        }
    }
}

// ----- the layout -----

struct Frame {
    m: Metrics,
    size: Extent,
    strip_h: i32,
    /// The children that the app did not hide. One that is hidden is not placed, and takes no room.
    shown: Vec<NodeId>,
}

impl Frame {
    fn shows(&self, node: NodeId) -> bool {
        self.shown.contains(&node)
    }
}

/// The values of the movements.
const FORM: u8 = 1;
const SCREEN: u8 = 2;

/// A change of form on its way: how much of the toolbars there is, and where the groups of the tab in sight are.
struct Way {
    share: i32,
    groups: Vec<(usize, (i32, i32))>,
}

impl Way {
    /// Where the toolbar of these groups is now, between the place of the first of them that is in sight and its own.
    fn place(&self, groups: &[usize], own: Rect) -> Option<Rect> {
        if self.share >= ONE {
            return Some(own);
        }
        let from = self.groups.iter().find(|g| groups.contains(&g.0))?.1;
        let at = (between(from.0, own[0], self.share), between(from.1, own[1], self.share));
        Some(moved(own, (at.0 - own[0], at.1 - own[1])))
    }
}

fn strip_height(env: &Env, shared: &Shared, m: &Metrics) -> i32 {
    let own = m.shape.tabs_height;
    let row = match shared.menu_bar() {
        true if own > 0 => own.max(env.line(TextRole::Menu) + 2 * env.px(4)),
        true => env.row(Size::MenuBar, TextRole::Menu),
        // the mark of a segment is below its text
        false if own > 0 => own.max(env.line(TextRole::Segment) + 2 * env.px(8)),
        false => env.size(Size::Tab).max(env.line(TextRole::Tab) + 2 * env.px(2)),
    };
    row.max(m.tool + env.px(4))
}

/// The height of the surface of the groups.
fn surface_height(env: &Env, m: &Metrics) -> i32 {
    let p = m.shape.panel_pad;
    2 * m.stroke + p[1] + m.body(env) + env.px(2) + m.title + p[3]
}

impl Ribbon {
    /// Places the tabs, their buttons and the groups or the toolbars, and gives the room left to the app.
    fn layout(&self, cx: &mut Arrange<'_>, r: Rect) {
        let s = &*self.shared;
        let m = Metrics::of(cx.env);
        let (w, h) = (r[2] - r[0], r[3] - r[1]);
        let nodes = s.nodes.borrow().clone();
        let shown = cx.children();
        // with the tabs and their buttons hidden, their row is not there
        let top = [nodes.strip, nodes.ends].into_iter().flatten().any(|n| shown.contains(&n));
        let f = Frame { m, size: (w, h), strip_h: if top { strip_height(cx.env, s, &m).min(h) } else { 0 }, shown };
        let at = |q: Rect| moved(q, (r[0], r[1]));
        {
            let mut geo = s.geo.borrow_mut();
            (geo.origin, geo.size) = ((r[0], r[1]), f.size);
            geo.bars = alloc::vec![[0; 4]; s.bars.len()];
            geo.homes = geo.bars.clone();
            geo.layouts.resize_with(s.bars.len(), Default::default);
            geo.rows = Default::default();
            geo.lines = Default::default();
            geo.docks = [[0; 4]; 4];
            (geo.strip, geo.ends, geo.panel, geo.surface, geo.screen, geo.line) = Default::default();
        }
        let screen = s.screen.get();
        if screen.is_some() || !s.is_ribbon() {
            s.turn.take();
        }
        let window = screen.is_some_and(|t| matches!(s.tabs[t].what, Opening::Screen(Cover::Window)));
        // asked at every layout, for a change to start from where it was
        let part = Part::Common(Common::MovableBar { whole: false });
        let share = cx.share(FORM, Animation::Expand, part, !s.is_ribbon());
        let come = cx.share(SCREEN, Animation::Expand, Part::Common(Common::SideBar), screen.is_some());
        if !window {
            self.tabs_row(cx, &f, &nodes, r);
        }
        let mut content = [0, f.strip_h, w, h];
        if let Some(t) = screen {
            let area = [0, if window { 0 } else { f.strip_h }, w, h];
            {
                let slide = -cx.px(14) * (ONE - come) / ONE;
                let mut geo = s.geo.borrow_mut();
                (geo.screen, geo.slide) = (area, slide);
            }
            if let Some(node) = nodes.screen(t).filter(|n| f.shows(*n)) {
                cx.arrange_again(node);
                cx.place(node, at(area));
            }
            content = [0; 4];
        } else if s.is_ribbon() {
            content[1] = self.groups_row(cx, &f, &nodes, r);
            // the toolbars are still on their way back to their groups
            if share > 0 {
                let way = self.way(cx, &f, share);
                self.toolbars(cx, &f, &nodes, r, way, true);
            }
        } else {
            let way = if share < ONE { self.way(cx, &f, share) } else { Way { share, groups: Vec::new() } };
            content = self.toolbars(cx, &f, &nodes, r, way, false);
        }
        s.geo.borrow_mut().top = if screen.is_some() { f.strip_h } else { content[1] };
        if let Some(node) = nodes.content.filter(|n| f.shows(*n))
            && !shape::is_empty(content)
        {
            cx.place(node, at(content));
        }
    }

    fn tabs_row(&self, cx: &mut Arrange<'_>, f: &Frame, nodes: &Nodes, r: Rect) {
        let s = &*self.shared;
        let at = |q: Rect| moved(q, (r[0], r[1]));
        let m = &f.m;
        let (w, pad, gap) = (f.size.0, cx.px(4), cx.px(2));
        let buttons = if s.is_ribbon() { 1 } else { 2 };
        let mut ends_w = 2 * pad + buttons * m.wide + (buttons - 1) * gap;
        // the tabs that do not fit, unless the menu bar takes care of its own
        let there = s.tabs_seen();
        let mut fits = alloc::vec![true; there.len()];
        if !s.menu_bar() {
            let side = cx.size(Size::TabPad);
            let tabs: Vec<fit::Tab> = there
                .iter()
                .map(|&t| {
                    let size = uui_navigation::Tabs::bare_width(cx.env, &s.tabs[t].label);
                    fit::Tab { size, tight: size - side }
                })
                .collect();
            let chosen = s.screen.get().or_else(|| s.is_ribbon().then_some(s.tab.get()));
            let chosen = chosen.and_then(|c| there.iter().position(|t| *t == c));
            fits = fit::tabs(&tabs, chosen, m.wide + gap, w - ends_w - cx.px(6)).0;
        }
        let more = fits.contains(&false);
        let mut seen = alloc::vec![false; s.tabs.len()];
        there.iter().zip(fits).for_each(|(t, fits)| seen[*t] = fits);
        if more {
            ends_w += m.wide + gap;
        }
        let ends_w = ends_w.min(w);
        let strip = [0, 0, w - ends_w, f.strip_h];
        let ends = [w - ends_w, 0, w, f.strip_h];
        let lay = crate::ends::layout(s, cx.env, m, (ends_w, f.strip_h), more);
        {
            let mut geo = s.geo.borrow_mut();
            (geo.strip, geo.ends, geo.ends_layout, geo.seen_tabs) = (strip, ends, Rc::new(lay), seen);
        }
        // the surface under the tabs, for the strip and the buttons to paint what of it goes into them
        let surface = {
            let under = s.screen.get().is_some() || s.is_ribbon();
            let margin = m.shape.panel_margin;
            if !under {
                [0; 4]
            } else if margin[1] == 0 {
                let h = if s.screen.get().is_some() { f.size.1 - f.strip_h } else { surface_height(cx.env, m) };
                let x = if s.screen.get().is_some() { (0, w) } else { (margin[0], w - margin[2]) };
                [x.0, f.strip_h - m.stroke, x.1, f.strip_h - m.stroke + h]
            } else {
                [0; 4]
            }
        };
        s.geo.borrow_mut().surface = surface;
        for (node, rect) in [(nodes.strip, strip), (nodes.ends, ends)] {
            if let Some(node) = node.filter(|n| f.shows(*n)) {
                cx.arrange_again(node);
                cx.place(node, at(rect));
            }
        }
    }

    /// The panel of the chosen tab; gives where the content of the app begins.
    fn groups_row(&self, cx: &mut Arrange<'_>, f: &Frame, nodes: &Nodes, r: Rect) -> i32 {
        let s = &*self.shared;
        let m = &f.m;
        let margin = m.shape.panel_margin;
        let tab = s.tab.get();
        if s.tabs.get(tab).is_none_or(|t| t.groups_of().is_empty()) || !s.shows_tab(tab) || !nodes.panels.get(tab).is_some_and(|n| f.shows(*n)) {
            return f.strip_h;
        }
        let top = if margin[1] == 0 { f.strip_h - m.stroke } else { f.strip_h + margin[1] };
        let surface = [margin[0], top, f.size.0 - margin[2], top + surface_height(cx.env, m)];
        let node_rect = [0, f.strip_h, f.size.0, (surface[3] + margin[3]).min(f.size.1).max(f.strip_h)];
        let lay = panel::layout(s, cx.env, m, &s.groups_seen(tab), surface[2] - surface[0], true);
        {
            let mut geo = s.geo.borrow_mut();
            let by = (surface[0], surface[1] - node_rect[1]);
            let mut moved_lay = Layout { size: lay.size, ..Layout::default() };
            moved_lay.add(lay, by);
            geo.panel = node_rect;
            geo.surface = surface;
            geo.panel_layout = Rc::new(moved_lay);
        }
        if let Some(node) = nodes.panels.get(tab) {
            cx.arrange_again(*node);
            cx.place(*node, moved(node_rect, (r[0], r[1])));
        }
        node_rect[3]
    }

    fn way(&self, cx: &mut Arrange<'_>, f: &Frame, share: i32) -> Way {
        let s = &*self.shared;
        let m = &f.m;
        let tab = s.tab.get();
        let margin = m.shape.panel_margin;
        let top = if margin[1] == 0 { f.strip_h - m.stroke } else { f.strip_h + margin[1] };
        let all: Vec<usize> = s.groups_seen(tab);
        let lay = panel::layout(s, cx.env, m, &all, f.size.0 - margin[0] - margin[2], true);
        let groups = all
            .iter()
            .filter_map(|&g| {
                let of = lay.pieces.iter().filter(|p| matches!(p.what, What::Tool((a, _)) | What::Tile((a, _), _) if a == g) || p.what == What::Group(g));
                of.map(|p| (p.rect[0], p.rect[1])).reduce(|a, b| (a.0.min(b.0), a.1.min(b.1))).map(|p| (g, (p.0 + margin[0], p.1 + top)))
            })
            .collect();
        Way { share, groups }
    }

    /// The docks and the toolbars; gives the room of the content of the app. `leaving` ones are only seen, on their
    /// way back into the ribbon.
    #[allow(clippy::too_many_arguments)]
    fn toolbars(&self, cx: &mut Arrange<'_>, f: &Frame, nodes: &Nodes, r: Rect, way: Way, leaving: bool) -> Rect {
        let s = &*self.shared;
        let at = |q: Rect| moved(q, (r[0], r[1]));
        let m = &f.m;
        let (w, h) = f.size;
        let shape = m.shape;
        let dragged = s.drag.borrow().as_ref().and_then(|d| d.moving.then_some(d.bar));
        let locked = s.locked.get();
        s.flow(cx.env, m);
        // the space around the toolbars of a side: across its rows before and after, then along them. At a side it is
        // turned, which comes to the same here
        let [start, before, end, after] = shape.dock_pad;
        let mut area = [0, f.strip_h, w, h];
        let mut placed: Vec<(usize, Rect, Layout)> = Vec::new();
        for side in [DockSide::Top, DockSide::Bottom, DockSide::Start, DockSide::End] {
            let vertical = side.is_vertical();
            let there = |b: &usize| nodes.bars.get(*b).is_some_and(|n| f.shows(*n));
            let rows = s.rows_seen(side).into_iter().map(|(line, row)| (line, row.into_iter().filter(there).collect::<Vec<_>>())).filter(|r| !r.1.is_empty());
            let (lines, rows): (Vec<usize>, Vec<Vec<usize>>) = rows.unzip();
            s.geo.borrow_mut().lines[side as usize] = lines;
            let across = if vertical { shape.bar_pad[1] + m.wide + shape.bar_pad[3] } else { shape.bar_pad[1] + m.tool + shape.bar_pad[3] };
            let n = rows.len() as i32;
            let thick = if n == 0 { 0 } else { before + n * across + (n - 1) * shape.bar_gap + after };
            let dock = match side {
                DockSide::Top => [area[0], area[1], area[2], area[1] + thick],
                DockSide::Bottom => [area[0], area[3] - thick, area[2], area[3]],
                DockSide::Start => [area[0], area[1], area[0] + thick, area[3]],
                DockSide::End => [area[2] - thick, area[1], area[2], area[3]],
            };
            match side {
                DockSide::Top => area[1] = dock[3],
                DockSide::Bottom => area[3] = dock[1],
                DockSide::Start => area[0] = dock[2],
                DockSide::End => area[2] = dock[0],
            }
            s.geo.borrow_mut().docks[side as usize] = dock;
            let room = if vertical { dock[3] - dock[1] } else { dock[2] - dock[0] } - start - end;
            for (line, row) in rows.iter().enumerate() {
                let off = before + line as i32 * (across + shape.bar_gap);
                let row_rect = if vertical { [dock[0] + off, dock[1], dock[0] + off + across, dock[3]] } else { [dock[0], dock[1] + off, dock[2], dock[1] + off + across] };
                s.geo.borrow_mut().rows[side as usize].push((row_rect, row.clone()));
                let units: Vec<Vec<usize>> = if locked { alloc::vec![row.clone()] } else { row.iter().map(|b| alloc::vec![*b]).collect() };
                let measured: Vec<fit::Bar> = units.iter().map(|u| bar::fit_bar(s, cx.env, m, u, vertical, !locked)).collect();
                let shown = fit::row(&measured, shape.bar_gap, room);
                let mut x = start;
                for (i, unit) in units.iter().enumerate() {
                    let fill = (locked && shape.locked_fills).then_some(room);
                    let lay = bar::layout(s, cx.env, m, unit, shown[i], vertical, !locked, fill);
                    let (bw, bh) = lay.size;
                    let rect = if vertical {
                        [row_rect[0], dock[1] + x, row_rect[0] + bw, dock[1] + x + bh]
                    } else {
                        [dock[0] + x, row_rect[1], dock[0] + x + bw, row_rect[1] + bh]
                    };
                    x += if vertical { bh } else { bw } + shape.bar_gap;
                    s.geo.borrow_mut().homes[unit[0]] = rect;
                    if dragged != Some(unit[0]) {
                        placed.push((unit[0], rect, lay));
                    }
                }
            }
        }
        // the loose ones, pushed into the window, and the one that is carried
        let there = |b: usize| s.shows_bar(b) && nodes.bars.get(b).is_some_and(|n| f.shows(*n));
        let dragged = dragged.filter(|b| there(*b));
        let loose: Vec<(usize, crate::place::Loose)> = s.arrangement.borrow().over().iter().filter_map(|(id, l)| Some((s.bar_index(id)?, *l))).filter(|l| there(l.0)).collect();
        let mut over: Vec<(usize, Rect, Layout)> = Vec::new();
        for (b, l) in loose.iter().copied().filter(|l| dragged != Some(l.0)) {
            let width = bar::loose_width(s, cx.env, m, b, w);
            let lay = bar::loose(s, cx.env, m, b, width);
            let (bw, bh) = lay.size;
            let x = cx.px(l.x).min(w - bw).max(0);
            let y = cx.px(l.y).min(h - bh).max(f.strip_h);
            over.push((b, [x, y, x + bw, y + bh], lay));
        }
        let drag = s.drag.borrow().clone();
        if let (Some(b), Some(d)) = (dragged, drag) {
            let width = bar::loose_width(s, cx.env, m, b, w);
            let lay = bar::loose(s, cx.env, m, b, width);
            let (bw, bh) = lay.size;
            let (x, y) = d.at;
            over.push((b, [x, y, x + bw, y + bh], lay));
            if let Some((_, mark, band)) = d.drop {
                let mut geo = s.geo.borrow_mut();
                (geo.line, geo.band) = (mark, band);
            }
        }
        for (side, node) in DockSide::ALL.into_iter().zip(&nodes.docks) {
            let dock = s.geo.borrow().docks[side as usize];
            if !shape::is_empty(dock) && !leaving && f.shows(*node) {
                cx.place(*node, at(dock));
            }
        }
        for (b, rect, lay) in placed.into_iter().chain(over) {
            let Some(rect) = way.place(&s.bars[b].groups, rect) else { continue };
            {
                let mut geo = s.geo.borrow_mut();
                geo.bars[b] = rect;
                geo.layouts[b] = Rc::new(lay);
            }
            if let Some(node) = nodes.bars.get(b) {
                cx.arrange_again(*node);
                if leaving {
                    cx.place_leaving(*node, at(rect));
                } else {
                    cx.place(*node, at(rect));
                }
            }
        }
        // the sides that have nothing still open where one is carried to them
        let line = s.geo.borrow().line;
        if let Some(node) = nodes.line.filter(|n| f.shows(*n))
            && !shape::is_empty(line)
            && !leaving
        {
            cx.place(node, at(line));
        }
        area
    }

    /// The toolbars as the drop of one of them sees them, without the one that is carried.
    pub(crate) fn sides(shared: &Shared, carried: usize) -> [DockSeen; 4] {
        let geo = shared.geo.borrow();
        let strip_bottom = geo.strip[3];
        let (w, h) = geo.size;
        DockSide::ALL.map(|side| {
            if !shared.docks.contains(&side) {
                // no point is near it
                return DockSeen { area: [1 << 28; 4], rows: Vec::new() };
            }
            let mut area = geo.docks[side as usize];
            if shape::is_empty(area) {
                let top = geo.docks[DockSide::Top as usize];
                let bottom = geo.docks[DockSide::Bottom as usize];
                let y0 = if shape::is_empty(top) { strip_bottom } else { top[3] };
                let y1 = if shape::is_empty(bottom) { h } else { bottom[1] };
                area = match side {
                    DockSide::Top => [0, strip_bottom, w, strip_bottom],
                    DockSide::Bottom => [0, h, w, h],
                    DockSide::Start => [0, y0, 0, y1],
                    DockSide::End => [w, y0, w, y1],
                };
            }
            let rows = geo.rows[side as usize]
                .iter()
                .map(|(r, bars)| (*r, bars.iter().map(|b| if *b == carried { [0; 4] } else { geo.homes[*b] }).collect()))
                .collect();
            DockSeen { area, rows }
        })
    }
}

impl Widget for Ribbon {
    fn measure(&self, cx: &mut Measure<'_>, max: Extent) -> Extent {
        let w = if max.0 >= UNBOUNDED { cx.px(600) } else { max.0 };
        if max.1 < UNBOUNDED {
            return (w, max.1);
        }
        // as high as its tabs and groups, and the content of the app
        let s = &*self.shared;
        let m = Metrics::of(cx.env);
        let mut h = strip_height(cx.env, s, &m);
        if s.is_ribbon() {
            h += surface_height(cx.env, &m) + m.shape.panel_margin[1] + m.shape.panel_margin[3];
        } else {
            let row = m.shape.bar_pad[1] + m.tool + m.shape.bar_pad[3];
            for side in [DockSide::Top, DockSide::Bottom] {
                let n = s.rows_seen(side).len() as i32;
                if n > 0 {
                    h += m.shape.dock_pad[1] + n * row + (n - 1) * m.shape.bar_gap + m.shape.dock_pad[3];
                }
            }
        }
        if let Some(content) = s.nodes.borrow().content {
            h += cx.child(content, (w, UNBOUNDED)).1;
        }
        (w, h)
    }

    fn arrange(&self, cx: &mut Arrange<'_>, r: Rect) {
        self.layout(cx, r);
    }

    fn paints(&self) -> bool {
        false
    }

    fn event(&mut self, cx: &mut EventCx<'_>, event: Event) -> bool {
        match event {
            Event::Key(key, mods) if (key, mods) == FORM_KEY => {
                self.shared.toggle_form(cx);
                true
            }
            Event::Key(Key::Escape, _) if self.shared.screen.get().is_some() => {
                self.shared.back(cx);
                true
            }
            _ => false,
        }
    }

    fn children_order(&self) -> Option<Vec<NodeId>> {
        let s = &self.shared;
        let n = s.nodes.borrow();
        let a = s.arrangement.borrow();
        let docked = |side: DockSide| a.rows(side).iter().flatten().filter_map(|id| s.bar_index(id)).map(|b| n.bars[b]).collect::<Vec<_>>();
        let mut out: Vec<NodeId> = [n.strip, n.ends].into_iter().flatten().collect();
        out.extend(n.panels.iter().copied());
        out.extend(docked(DockSide::Top));
        out.extend(docked(DockSide::Start));
        out.extend(n.content);
        out.extend(docked(DockSide::End));
        out.extend(docked(DockSide::Bottom));
        out.extend(a.over().iter().filter_map(|l| s.bar_index(&l.0)).map(|b| n.bars[b]));
        out.extend(n.screens.iter().map(|s| s.1));
        out.extend(n.docks.iter().copied());
        out.extend(n.line);
        Some(out)
    }

    fn access(&self) -> Access {
        Access::new(Role::Group, &self.shared.name)
    }

    fn access_items(&self, _: &mut Env, r: Rect) -> Vec<AccessItem> {
        let said = self.shared.said.borrow();
        if said.is_empty() {
            return Vec::new();
        }
        let access = Access { live: Some(Live::Polite), ..Access::new(Role::Status, &said) };
        alloc::vec![AccessItem { index: 0, rect: [r[0], r[1], r[0] + 1, r[1] + 1], depth: 0, access }]
    }
}

/// `id` is `root` or under it.
fn within(ui: &Ui, root: NodeId, id: NodeId) -> bool {
    root == id || ui.children(root).iter().any(|c| within(ui, *c, id))
}

/// `What` of a part of a toolbar, for the menus.
pub(crate) fn bar_of(what: What) -> Option<usize> {
    match what {
        What::Handle(b) | What::Title(b) | What::Close(b) | What::Overflow(b) => Some(b),
        _ => None,
    }
}
