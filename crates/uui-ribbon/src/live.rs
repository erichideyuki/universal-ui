// SPDX-License-Identifier: MPL-2.0

//! What changes while the ribbon runs: what is in sight, texts and widths, menus that the app gives as they open or opens
//! itself; and what a host that shows the ribbon over a document of somebody else asks: its surfaces, its slots, and whose
//! each line of assistive technology is.

use alloc::collections::BTreeSet;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::ops::Range;

use uui_core::shape::{inset, intersect, is_empty};
use uui_core::*;
use uui_overlays::{MenuEntry, MenuPopup};

use crate::bar::Bar;
use crate::ends::Ends;
use crate::model::{AskMenu, Block, Opens, RibbonTab, SlotWidth, ToolKind};
use crate::panel::Panel;
use crate::place::Place;
use crate::ribbon::{Act, BASE, Ribbon, Shared, hearing, moved};
use crate::strip::Strip;
use crate::tools::{At, Look, Metrics, Opened, Piece, What};

// ----- what is in sight -----

/// What the app put out of sight. A command is so in every place it has.
#[derive(Clone, Debug, Default)]
pub(crate) struct Hidden {
    tabs: BTreeSet<usize>,
    groups: BTreeSet<usize>,
    tools: BTreeSet<u32>,
}

impl Hidden {
    pub fn at_first(tabs: &[RibbonTab], groups: &[(usize, usize)]) -> Hidden {
        let mut h = Hidden { tabs: (0..tabs.len()).filter(|t| tabs[*t].hidden).collect(), ..Hidden::default() };
        for (g, (t, i)) in groups.iter().enumerate() {
            let group = &tabs[*t].groups_of()[*i];
            if group.hidden {
                h.groups.insert(g);
            }
            h.tools.extend(group.tools.iter().filter(|t| t.hidden && !t.is_separator()).map(|t| t.command));
        }
        h
    }
}

/// Puts `what` in the set of what is hidden, or takes it out; true when that is a change.
fn turn<T: Ord>(hidden: &mut BTreeSet<T>, what: T, shown: bool) -> bool {
    if shown { hidden.remove(&what) } else { hidden.insert(what) }
}

/// The parts of a group that are in sight, as [`Block`], by the places of its tools.
pub(crate) enum BlockSeen {
    One(usize),
    Rows(Vec<Vec<usize>>),
}

impl Shared {
    pub fn shows_tab(&self, tab: usize) -> bool {
        !self.hidden.borrow().tabs.contains(&tab)
    }

    /// The tabs in sight, with those that do not fit.
    pub fn tabs_seen(&self) -> Vec<usize> {
        (0..self.tabs.len()).filter(|t| self.shows_tab(*t)).collect()
    }

    fn shows_command(&self, command: u32) -> bool {
        !self.hidden.borrow().tools.contains(&command)
    }

    /// The group and its tab are in sight, and something of it is.
    pub fn shows_group(&self, g: usize) -> bool {
        let hidden = self.hidden.borrow();
        if hidden.tabs.contains(&self.groups[g].0) || hidden.groups.contains(&g) {
            return false;
        }
        let mut tools = self.group(g).tools.iter().filter(|t| !t.is_separator()).peekable();
        hidden.tools.is_empty() || tools.peek().is_none() || tools.any(|t| !hidden.tools.contains(&t.command))
    }

    pub fn groups_seen(&self, tab: usize) -> Vec<usize> {
        self.groups_of(tab).filter(|g| self.shows_group(*g)).collect()
    }

    pub fn shows_bar(&self, b: usize) -> bool {
        self.bars[b].groups.iter().any(|g| self.shows_group(*g))
    }

    /// The corner button of a group, when it is in sight.
    pub fn settings_of(&self, g: usize) -> Option<u32> {
        self.group(g).settings.filter(|c| self.shows_command(*c))
    }

    pub fn shows_tool(&self, at: At) -> bool {
        let t = self.tool(at);
        t.is_separator() || self.shows_command(t.command)
    }

    /// The tools of a part of a group that are in sight. Where some are not, no line is left at an end nor beside another.
    pub fn tools_seen(&self, g: usize, part: Range<usize>) -> Vec<usize> {
        let mut out: Vec<usize> = part.clone().filter(|i| self.shows_tool((g, *i))).collect();
        if out.len() < part.len() {
            let line = |i: &usize| self.group(g).tools[*i].is_separator();
            out.dedup_by(|a, b| line(a) && line(b));
            let from = out.iter().position(|i| !line(i)).unwrap_or(out.len());
            let to = out.iter().rposition(|i| !line(i)).map_or(from, |i| i + 1);
            out = out[from..to].to_vec();
        }
        out
    }

    fn rows_of_tools(&self, g: usize, rows: &[Range<usize>]) -> Vec<Vec<usize>> {
        rows.iter().map(|r| self.tools_seen(g, r.clone())).filter(|r| !r.is_empty()).collect()
    }

    /// The rows of a group of rows that have something in sight.
    pub fn group_rows(&self, g: usize) -> Vec<Vec<usize>> {
        self.rows_of_tools(g, &self.group(g).rows)
    }

    /// The cells of a group; where the app did not say them every tool is one.
    pub fn blocks_seen(&self, g: usize) -> Vec<BlockSeen> {
        let group = self.group(g);
        if group.blocks.is_empty() {
            return (0..group.tools.len()).filter(|i| self.shows_tool((g, *i))).map(BlockSeen::One).collect();
        }
        let seen = |b: &Block| match b {
            Block::One(i) => self.shows_tool((g, *i)).then_some(BlockSeen::One(*i)),
            Block::Rows(rows) => Some(BlockSeen::Rows(self.rows_of_tools(g, rows))).filter(|r| !matches!(r, BlockSeen::Rows(r) if r.is_empty())),
        };
        group.blocks.iter().filter_map(seen).collect()
    }

    /// What `ask` answers with a tab that is hidden in sight.
    pub fn with_tab<R>(&self, tab: usize, ask: impl FnOnce() -> R) -> R {
        let was = self.hidden.borrow_mut().tabs.remove(&tab);
        let answer = ask();
        if was {
            self.hidden.borrow_mut().tabs.insert(tab);
        }
        answer
    }

    /// The first tab in sight with groups, for when the one that is chosen goes.
    fn first_tab(&self) -> Option<usize> {
        self.tabs_seen().into_iter().find(|t| !self.tabs[*t].groups_of().is_empty())
    }
}

// ----- live menus -----

/// A menu that the app is to open.
#[derive(Clone, Debug)]
pub(crate) struct Wanted {
    command: u32,
    /// As the components see it: from the start side of the window.
    rect: Rect,
    on: SurfaceKey,
    keyboard: bool,
}

/// A menu that the app is to open itself, because its [`AskMenu`] answered `None`: [`Ribbon::take_asked`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The number of the tool, or the one that [`RibbonTab::live`] was given.
    pub command: u32,
    /// What it goes below, in window coordinates.
    pub rect: Rect,
    /// Where that is.
    pub on: SurfaceKey,
    /// A key asked for it, or assistive technology. It is false for one that is asked for in a menu of the ribbon, which does not say how.
    pub keyboard: bool,
}

/// What tells one live menu from another.
fn lines_of(entries: &[MenuEntry]) -> impl Iterator<Item = (u32, &str)> {
    entries.iter().map(|e| (e.command, &*e.label))
}

impl Shared {
    /// What a live menu has now.
    pub fn entries_now(&self, live: &AskMenu) -> Option<Vec<MenuEntry>> {
        let entries = live();
        if let Some(entries) = &entries {
            self.note_live(entries, 0);
        }
        entries
    }

    /// These are the lines of the live menu that opened last; the first `ours` of them are of the ribbon, and not of the app.
    pub fn note_live(&self, entries: &[MenuEntry], ours: usize) {
        *self.last_live.borrow_mut() = (lines_of(entries).map(|l| (l.0, l.1.into())).collect(), ours);
    }

    /// How many lines of the ribbon the menu with these entries begins with, when it is the live one that opened last.
    pub fn last_live(&self, entries: &[MenuEntry]) -> Option<usize> {
        let last = self.last_live.borrow();
        (!last.0.is_empty() && last.0.iter().map(|l| (l.0, &*l.1)).eq(lines_of(entries))).then_some(last.1)
    }

    /// The surface that the component `id` is on.
    fn surface_of(&self, id: NodeId) -> SurfaceKey {
        let nodes = self.nodes.borrow();
        if let Some(b) = nodes.bars.iter().position(|n| *n == id) {
            return if self.is_over(b) { SurfaceKey::Bar(self.bars[b].id.clone()) } else { SurfaceKey::Strip };
        }
        let fixed = [nodes.root, nodes.strip, nodes.ends].into_iter().flatten().any(|n| n == id) || nodes.panels.contains(&id) || nodes.docks.contains(&id);
        if fixed { SurfaceKey::Strip } else { SurfaceKey::Layer(id) }
    }

    /// The toolbar is loose, or is carried by the pointer.
    fn is_over(&self, b: usize) -> bool {
        matches!(self.arrangement.borrow().place(&self.bars[b].id), Some(Place::Loose(_))) || self.drag.borrow().as_ref().is_some_and(|d| d.moving && d.bar == b)
    }

    /// Notes that the app is to open the menu `command` below `rect`; the component of `cx` shows it as open until the app says that
    /// it closed.
    pub fn want(&self, cx: &EventCx<'_>, command: u32, rect: Rect, keyboard: bool) {
        self.asked.borrow_mut().push(Wanted { command, rect, on: self.surface_of(cx.id), keyboard });
        let mut askers = self.askers.borrow_mut();
        askers.retain(|a| *a != cx.id);
        askers.push(cx.id);
    }

    /// The number that opens the live menu of a tool, for an entry of a menu of the ribbon.
    pub fn ask_command(&self, at: At) -> u32 {
        Act::Ask(self.all_tools().take_while(|a| *a != at).count()).command()
    }

    /// Opens the live menu of a tool below `anchor`, or asks the app to.
    pub fn open_live(self: &Rc<Self>, cx: &mut EventCx<'_>, at: At, anchor: Rect) -> Option<Opened> {
        let t = self.tool(at);
        let (ToolKind::Drop(Opens::Live(live)) | ToolKind::Split(Opens::Live(live))) = &t.kind else { return None };
        self.open_entries(cx, self.entries_now(live), (t.command, &t.label()), (MenuPopup::layer_below(anchor), anchor), false)
    }

    /// Opens a menu with these entries, or asks the app to where there are none to show. Gives what is open.
    pub fn open_entries(&self, cx: &mut EventCx<'_>, entries: Option<Vec<MenuEntry>>, (command, name): (u32, &str), (how, anchor): (Layer, Rect), keyboard: bool) -> Option<Opened> {
        cx.close_owned();
        match entries {
            Some(entries) if entries.is_empty() => None,
            Some(entries) => {
                cx.open(hearing(MenuPopup::new(entries).named(name).marked(keyboard.then_some(true))), how);
                Some(Opened::Menu(None))
            }
            None => {
                self.want(cx, command, anchor, keyboard);
                Some(Opened::Host)
            }
        }
    }
}

// ----- what a host asks -----

/// A surface that shows something of a ribbon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SurfaceKey {
    /// The tabs, with the groups or the docked toolbars.
    Strip,
    /// A toolbar that is loose, or carried by the pointer, by its id.
    Bar(String),
    /// The line that shows where a carried toolbar will stay.
    Line,
    /// A menu, a list or a panel: the root of its layer, as [`Ui::popups`] tells it.
    Layer(NodeId),
}

/// A part of the window where the ribbon paints: [`Ribbon::surfaces`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    /// Which it is. The same thing has the same key while it is there.
    pub key: SurfaceKey,
    /// All it paints, with the shadow around it, in window coordinates and inside the window.
    pub rect: Rect,
    /// The part of it that is known to be opaque; empty when none is.
    pub solid: Rect,
    /// It is only seen, on its way out, and takes no pointer.
    pub leaving: bool,
}

/// The room of a slot in sight: [`Ribbon::slots`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotSeen {
    /// The number of its tool.
    pub command: u32,
    /// Its room, in window coordinates.
    pub rect: Rect,
    /// The surface it is on.
    pub on: SurfaceKey,
    /// It is in a toolbar, or behind a », with [`SlotWidth::small`].
    pub small: bool,
    /// How many of its steps it has.
    pub count: usize,
}

/// What a line of assistive technology is of: [`Ribbon::key_of`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineKey {
    /// A tab, or its title over the toolbars, by its id.
    Tab(String),
    /// A group, its toolbar, or the button it became, by its id.
    Group(String),
    /// A command, in the ribbon or in a menu.
    Command(u32),
    /// The part of the tool of this command that opens something: the arrow of a split one or of a gallery.
    Menu(u32),
}

fn union(a: Rect, b: Rect) -> Rect {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// A rectangle as the window shows it, from one as the components see it, and back.
fn turned(ui: &Ui, r: Rect) -> Rect {
    if ui.is_rtl() && !is_empty(r) {
        let all = ui.rect(ui.root());
        return [all[2] - r[2], r[1], all[2] - r[0], r[3]];
    }
    r
}

/// The component shows as open a menu of the app.
fn waits(ui: &Ui, id: NodeId) -> bool {
    let open = |host: &crate::tools::Host| host.open.is_some_and(|o| o.1 == Opened::Host);
    ui.get::<Strip>(id).is_some_and(Strip::waits_for_app)
        || ui.get::<Ends>(id).is_some_and(|e| open(&e.host))
        || ui.get::<Bar>(id).is_some_and(|b| open(&b.host))
        || ui.get::<Panel>(id).is_some_and(|p| open(&p.host))
}

impl Shared {
    /// Every toolbar that is painted, the ones in front last, and whether it is over the document.
    fn bars_painted(&self) -> Vec<(usize, bool)> {
        let geo = self.geo.borrow();
        let there = |b: &usize| geo.bars.get(*b).is_some_and(|r| !is_empty(*r));
        let mut out: Vec<(usize, bool)> = (0..self.bars.len()).filter(there).filter(|b| !self.is_over(*b)).map(|b| (b, false)).collect();
        let carried = self.drag.borrow().as_ref().filter(|d| d.moving).map(|d| d.bar);
        let a = self.arrangement.borrow();
        let loose = a.over().iter().filter_map(|l| self.bar_index(&l.0)).filter(|b| Some(*b) != carried);
        out.extend(loose.chain(carried).filter(there).map(|b| (b, true)));
        out
    }

    fn key_of_part(&self, what: What) -> Option<LineKey> {
        match what {
            What::Tool(at) | What::Tile(at, _) => Some(LineKey::Command(self.tool(at).command)),
            What::Arrow(at) | What::Expand(at) => Some(LineKey::Menu(self.tool(at).command)),
            What::Settings(g) => self.group(g).settings.map(LineKey::Command),
            What::Group(g) => Some(LineKey::Group(self.group(g).id.clone())),
            _ => None,
        }
    }

    fn key_of_entry(&self, e: &MenuEntry) -> Option<LineKey> {
        if let Some(Act::Ask(i)) = Act::read(e.command) {
            let t = self.tool(self.all_tools().nth(i)?);
            return Some(if matches!(t.kind, ToolKind::Split(_)) { LineKey::Menu(t.command) } else { LineKey::Command(t.command) });
        }
        (!e.separator && e.command > 0 && e.command < BASE).then_some(LineKey::Command(e.command))
    }
}

impl Ribbon {
    // ----- changes by the app -----

    /// A tab, a group or a tool goes or comes. What is open closes when that is seen; the rest is only noted.
    fn show(ui: &mut Ui, id: NodeId, s: &Shared, seen: bool, make: impl FnOnce()) {
        // the menus of the bar are made again after it: what closes before still sees all as it was
        let make = || {
            make();
            s.version.set(s.version.get().wrapping_add(1));
        };
        if seen { Ribbon::change(ui, id, s, make) } else { make() }
    }

    /// Something of the group is, or would be, in what the ribbon shows now.
    fn in_sight(s: &Shared, g: usize) -> bool {
        let tab = s.groups[g].0;
        s.shows_tab(tab) && (!s.is_ribbon() || s.tab.get() == tab)
    }

    /// Shows a tab, or takes it out of sight with its groups, its toolbars and its menu. The toolbars keep their places for when it comes
    /// back. When it is the chosen one the first with groups takes its place, and its screen is left.
    pub fn set_tab_shown(ui: &mut Ui, id: NodeId, tab: usize, on: bool) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if tab >= s.tabs.len() || s.shows_tab(tab) == on {
            return;
        }
        let (now, before) = (s.tab.get(), s.hidden.borrow().clone());
        turn(&mut s.hidden.borrow_mut().tabs, tab, on);
        let heir = if s.shows_tab(now) { None } else { s.first_tab() };
        // as it was, for what is open to be closed as it is
        *s.hidden.borrow_mut() = before;
        if let Some(heir) = heir
            && s.is_ribbon()
            && s.screen.get().is_none()
        {
            s.turn_to(&ui.env, heir);
        }
        Ribbon::show(ui, id, &s, true, || {
            turn(&mut s.hidden.borrow_mut().tabs, tab, on);
            if let Some(heir) = heir {
                s.tab.set(heir);
            }
            if !on && s.screen.get() == Some(tab) {
                s.screen.set(None);
            }
        });
    }

    /// Shows a group, or takes it out of sight in both forms. Its toolbar keeps its place.
    pub fn set_group_shown(ui: &mut Ui, id: NodeId, group: &str, on: bool) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        let Some(g) = (0..s.groups.len()).find(|g| s.group(*g).id == group) else { return };
        if s.hidden.borrow().groups.contains(&g) != on {
            return;
        }
        Ribbon::show(ui, id, &s, Ribbon::in_sight(&s, g), || {
            turn(&mut s.hidden.borrow_mut().groups, g, on);
        });
    }

    /// Shows a command, or takes it out of sight in every place it has. A group with none in sight is not seen either; its corner button
    /// alone does not keep it.
    pub fn set_tool_shown(ui: &mut Ui, id: NodeId, command: u32, on: bool) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if s.shows_command(command) == on {
            return;
        }
        let of = |g: usize| s.group(g).settings == Some(command) || s.group(g).tools.iter().any(|t| !t.is_separator() && t.command == command);
        let seen = (0..s.groups.len()).any(|g| of(g) && Ribbon::in_sight(&s, g));
        Ribbon::show(ui, id, &s, seen, || {
            turn(&mut s.hidden.borrow_mut().tools, command, on);
        });
    }

    /// The tools of a command are laid out again, and what is open stays.
    fn resized(ui: &mut Ui, id: NodeId, s: &Shared) {
        s.version.set(s.version.get().wrapping_add(1));
        if ui.layer_count() > 0 {
            // what is open may have it too
            ui.relayout();
        } else {
            ui.get_mut::<Ribbon>(id);
        }
    }

    /// Gives a command another name, and another tip; `None` is that the tip is the name.
    pub fn set_label(ui: &mut Ui, id: NodeId, command: u32, label: &str, tip: Option<&str>) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        let mut other = false;
        for t in s.all_tools().map(|at| s.tool(at)).filter(|t| !t.is_separator() && t.command == command) {
            other |= t.set_texts(label, tip);
        }
        if other {
            Ribbon::resized(ui, id, &s);
        }
    }

    /// Gives a slot another width.
    pub fn set_slot(ui: &mut Ui, id: NodeId, command: u32, width: SlotWidth) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        let mut other = false;
        for t in s.all_tools().map(|at| s.tool(at)).filter(|t| t.is_slot() && t.command == command) {
            other |= t.set_width(width);
        }
        if other {
            Ribbon::resized(ui, id, &s);
        }
    }

    /// The colour of the title of a tab, as [`RibbonTab::colored`] says it at first.
    pub fn set_tab_color(ui: &mut Ui, id: NodeId, tab: usize, color: Option<Rgb>) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        if s.tabs.get(tab).is_some_and(|t| t.color.replace(color) != color)
            && let Some(strip) = s.nodes.borrow().strip
        {
            ui.get_mut::<Strip>(strip);
        }
    }

    // ----- menus of the app -----

    /// The next menu that the app is to open: its live entries were asked for an instant before, and answered `None`. The host asks after
    /// each input. What the menu is of looks open until [`Ribbon::host_closed`]; a second press on it only closes it.
    pub fn take_asked(ui: &Ui, id: NodeId) -> Option<Asked> {
        let s = Ribbon::shared_of(ui, id)?;
        let mut asked = s.asked.borrow_mut();
        if asked.is_empty() {
            return None;
        }
        let Wanted { command, rect, on, keyboard } = asked.remove(0);
        Some(Asked { command, rect: turned(ui, rect), on, keyboard })
    }

    /// The menu of the app closed: what asked for it does not look open any more. It does no harm when none was open.
    pub fn host_closed(ui: &mut Ui, id: NodeId) {
        let Some(s) = Ribbon::shared_of(ui, id) else { return };
        for node in s.askers.take() {
            // it may have opened something of the ribbon since
            if waits(ui, node) {
                ui.send(node, Event::Layer(Action::Dismiss));
            }
        }
    }

    // ----- what a host asks -----

    /// The tab with this id.
    pub fn tab_named(&self, id: &str) -> Option<usize> {
        self.shared.tabs.iter().position(|t| t.id == id)
    }

    /// The id of a tab.
    pub fn tab_id(&self, tab: usize) -> Option<&str> {
        self.shared.tabs.get(tab).map(|t| &*t.id)
    }

    /// How high the ribbon is above the content of the app, and its row of tabs alone, in display pixels after the last layout.
    pub fn heights(&self) -> (i32, i32) {
        let geo = self.shared.geo.borrow();
        (geo.top, geo.strip[3].max(geo.ends[3]))
    }

    /// Where the ribbon paints in its window, from the lowest to the highest: the strip, the loose toolbars, and the line of a drop. With
    /// [`Ribbon::open_content`] it paints nothing anywhere else. What is in layers is told by [`Ui::popups`].
    ///
    /// They are parts of one picture: where two of them meet both show the same, so a host that shows them one over the other
    /// paints what is translucent there in one of them only.
    ///
    /// The strip goes below what is opaque of it for the shadow of the docked toolbars, for the toolbars at the other sides, and
    /// while they fly from one form to the other.
    pub fn surfaces(ui: &mut Ui, id: NodeId) -> Vec<Surface> {
        ui.layout();
        let Some(s) = Ribbon::shared_of(ui, id) else { return Vec::new() };
        let geo = s.geo.borrow();
        let (origin, (w, h)) = (geo.origin, geo.size);
        let leaving = s.is_ribbon();
        let m = Metrics::of(&ui.env);
        let around = |part: Common| {
            let reach = |part: Part| ui.env.scale().px(ui.env.style.reach(part));
            // the tools at its edge have their own
            reach(Part::Common(part)).max(reach(Part::FocusRect)).max(ui.env.px(2))
        };
        let window = ui.rect(ui.root());
        let shown = |r: Rect| turned(ui, intersect(moved(r, origin), window));
        let whole = [0, 0, w, h];
        if s.screen.get().is_some() {
            return alloc::vec![Surface { key: SurfaceKey::Strip, rect: shown(whole), solid: shown(whole), leaving: false }];
        }
        let solid = [0, 0, w, geo.top];
        let (mut strip, mut over) = (solid, Vec::new());
        if !leaving {
            geo.docks.iter().filter(|d| !is_empty(**d)).for_each(|d| strip = union(strip, *d));
        }
        for (b, loose) in s.bars_painted() {
            if loose {
                let rect = inset(geo.bars[b], -around(Common::LooseBar { title: m.loose_title }));
                over.push(Surface { key: SurfaceKey::Bar(s.bars[b].id.clone()), rect: shown(rect), solid: [0; 4], leaving });
            } else {
                strip = union(strip, inset(geo.bars[b], -around(Common::MovableBar { whole: s.locked.get() })));
            }
        }
        if !is_empty(geo.line) && !leaving {
            over.push(Surface { key: SurfaceKey::Line, rect: shown(geo.line), solid: [0; 4], leaving: false });
        }
        let strip = Surface { key: SurfaceKey::Strip, rect: shown(intersect(strip, whole)), solid: shown(solid), leaving: false };
        core::iter::once(strip).chain(over).filter(|s| s.key == SurfaceKey::Strip || !is_empty(s.rect)).collect()
    }

    /// The room of every slot in sight. One that is in two places at once, as in a toolbar and in the menu of its tab, is told in the one
    /// in front.
    pub fn slots(ui: &mut Ui, id: NodeId) -> Vec<SlotSeen> {
        ui.layout();
        let Some(s) = Ribbon::shared_of(ui, id) else { return Vec::new() };
        let mut out: Vec<SlotSeen> = Vec::new();
        let mut put = |pieces: &[Piece], at: (i32, i32), on: &SurfaceKey| {
            for p in pieces {
                let (What::Tool(tool), Look::Slot { count, small }) = (p.what, p.look) else { continue };
                let command = s.tool(tool).command;
                out.retain(|o| o.command != command);
                out.push(SlotSeen { command, rect: turned(ui, moved(p.rect, at)), on: on.clone(), small, count });
            }
        };
        {
            let geo = s.geo.borrow();
            let from = |r: Rect| (geo.origin.0 + r[0], geo.origin.1 + r[1]);
            if s.screen.get().is_none() && s.is_ribbon() && !is_empty(geo.panel) {
                put(&geo.panel_layout.pieces, from(geo.panel), &SurfaceKey::Strip);
            }
            if !s.is_ribbon() {
                for (b, loose) in s.bars_painted() {
                    let on = if loose { SurfaceKey::Bar(s.bars[b].id.clone()) } else { SurfaceKey::Strip };
                    put(&geo.layouts[b].pieces, from(geo.bars[b]), &on);
                }
            }
        }
        for mut at in Ribbon::owners(&s) {
            while let Some(layer) = ui.owned_layer(at) {
                if let Some(panel) = ui.get::<Panel>(layer) {
                    let r = turned(ui, ui.rect(layer));
                    put(&panel.layout().pieces, (r[0], r[1]), &SurfaceKey::Layer(layer));
                }
                at = layer;
            }
        }
        out
    }

    /// The tab, the group or the command that a line of [`Ui::access`] is of; `None` for the parts of the ribbon itself.
    pub fn key_of(ui: &Ui, id: NodeId, node: NodeId, item: Option<usize>) -> Option<LineKey> {
        let s = Ribbon::shared_of(ui, id)?;
        let tab = |t: usize| LineKey::Tab(s.tabs[t].id.clone());
        if let Some(strip) = ui.get::<Strip>(node) {
            return strip.tab_of(item?).map(tab);
        }
        if let Some(menu) = ui.get::<MenuPopup>(node) {
            return s.key_of_entry(menu.entries().get(item?)?);
        }
        let layout = match (ui.get::<Bar>(node), ui.get::<Panel>(node)) {
            (Some(bar), _) => bar.layout(),
            (_, Some(panel)) => panel.layout(),
            _ => return None,
        };
        if let Some(item) = item {
            return match item.checked_sub(layout.pieces.len()) {
                // the groups of a panel are after its parts
                Some(g) => (g < s.groups.len()).then(|| LineKey::Group(s.group(g).id.clone())),
                None => s.key_of_part(layout.pieces[item].what),
            };
        }
        if let Some(b) = s.nodes.borrow().bars.iter().position(|n| *n == node) {
            return Some(LineKey::Group(s.bars[b].id.clone()));
        }
        ui.get::<Panel>(node)?.key()
    }
}
