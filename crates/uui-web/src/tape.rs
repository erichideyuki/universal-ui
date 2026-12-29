// SPDX-License-Identifier: MPL-2.0

//! The tape: what the page tells as bytes, little endian and with nothing between them. It begins with the version (`u16`) and the
//! kind (`u8`: 1 a ribbon, 2 changes of its state, 3 a menu), and then each thing is a number (`u8`) with what it has. A text is its
//! length in bytes (`u32`) and itself in UTF-8; a colour is an `i32`, `0xRRGGBB` or -1.
//!
//! What is not as it should be refuses all of it, with a message for who writes the page. Nothing here panics.

use std::collections::HashSet;
use std::ops::RangeInclusive;
use std::rc::Rc;

use uui_core::{DockSide, Rgb, Words};
use uui_overlays::MenuEntry;
use uui_ribbon::{Arrangement, AskMenu, Cell, Form, Opens, Ribbon, RibbonGroup, RibbonTab, SlotWidth, Tool, ToolIcon, ToolKind};

/// The version of the tape, and of the functions of the module.
pub const VERSION: u16 = 1;

/// The numbers of the commands.
pub const COMMANDS: RangeInclusive<u32> = 1..=0x0FFF_FFFF;
/// Those of the places: what opens a menu, and the slots.
pub const PLACES: RangeInclusive<u32> = 0x1000_0000..=0x1FFF_FFFF;
/// Those of the entries of the menus that the app gives.
pub const ENTRIES: RangeInclusive<u32> = 0x4000_0000..=0x4FFF_FFFF;
/// The characters that are icons.
pub const ICONS: RangeInclusive<u32> = 0xE000..=0xF8FF;

/// Menus inside menus, at most.
const DEEPEST: usize = 32;
/// The widest slot, in logical pixels, and the most steps: far more than a screen has.
const WIDEST: u32 = 1 << 14;
const STEPS: u32 = 1 << 10;

/// Why a tape was refused.
pub type Refused = String;
type Read<T> = Result<T, Refused>;

struct Reader<'a> {
    left: &'a [u8],
    /// The number of what is being read, for the message.
    op: u8,
}

impl<'a> Reader<'a> {
    fn new(tape: &'a [u8], kind: u8) -> Read<Reader<'a>> {
        let mut r = Reader { left: tape, op: 0 };
        let version = u16::from_le_bytes(r.bytes()?);
        if version != VERSION {
            return Err(format!("the tape has version {version}, and the module version {VERSION}"));
        }
        match r.u8()? {
            k if k == kind => Ok(r),
            k => Err(format!("a tape of kind {k} came where one of kind {kind} goes")),
        }
    }

    /// The number of the next thing, if there is one.
    fn next(&mut self) -> Option<u8> {
        let (first, rest) = self.left.split_first()?;
        (self.op, self.left) = (*first, rest);
        Some(self.op)
    }

    fn slice(&mut self, len: usize) -> Read<&'a [u8]> {
        let Some((it, rest)) = self.left.split_at_checked(len) else { return Err(format!("the tape ends in the middle of op {}", self.op)) };
        self.left = rest;
        Ok(it)
    }

    fn bytes<const N: usize>(&mut self) -> Read<[u8; N]> {
        let mut out = [0; N];
        out.copy_from_slice(self.slice(N)?);
        Ok(out)
    }

    fn u8(&mut self) -> Read<u8> {
        Ok(self.bytes::<1>()?[0])
    }

    fn u32(&mut self) -> Read<u32> {
        Ok(u32::from_le_bytes(self.bytes()?))
    }

    fn text(&mut self) -> Read<&'a str> {
        let len = self.u32()? as usize;
        std::str::from_utf8(self.slice(len)?).map_err(|_| format!("a text of op {} is not UTF-8", self.op))
    }

    /// The same, `None` when it is empty.
    fn some_text(&mut self) -> Read<Option<&'a str>> {
        Ok(Some(self.text()?).filter(|t| !t.is_empty()))
    }

    fn color(&mut self) -> Read<Option<Rgb>> {
        let v = self.u32()?;
        Ok((v != u32::MAX).then_some(v & 0x00FF_FFFF))
    }

    fn icon(&mut self) -> Read<Option<char>> {
        match self.u32()? {
            0 => Ok(None),
            n => char::from_u32(n).filter(|_| ICONS.contains(&n)).map(Some).ok_or_else(|| format!("{n:#x} is not the number of an icon")),
        }
    }

    /// A number that is one of `all`, or 0 for none.
    fn some(&mut self, all: &RangeInclusive<u32>, what: &str) -> Read<Option<u32>> {
        match self.u32()? {
            0 => Ok(None),
            n if all.contains(&n) => Ok(Some(n)),
            n => Err(format!("{n:#x} is not the number of {what}")),
        }
    }

    fn number(&mut self, all: &RangeInclusive<u32>, what: &str) -> Read<u32> {
        self.some(all, what)?.ok_or_else(|| format!("op {} has no number of {what}", self.op))
    }

    /// The number of a command or of a place.
    fn tool(&mut self) -> Read<u32> {
        self.number(&(*COMMANDS.start()..=*PLACES.end()), "a command or a place")
    }

    fn width(&mut self) -> Read<SlotWidth> {
        let [base, step, least, most, small] = [self.u32()?, self.u32()?, self.u32()?, self.u32()?, self.u32()?];
        let wide = |v: u32| v.min(WIDEST) as i32;
        let least = least.min(STEPS) as usize;
        Ok(SlotWidth { base: wide(base), step: wide(step), least, most: (most.min(STEPS) as usize).max(least), small: wide(small) })
    }

    fn unknown<T>(&self) -> Read<T> {
        Err(format!("there is no op {} here", self.op))
    }

    fn form(&mut self) -> Read<Form> {
        match self.u8()? {
            0 => Ok(Form::Ribbon),
            1 => Ok(Form::Toolbars),
            n => Err(format!("there is no form {n}")),
        }
    }
}

macro_rules! words {
    ($($field:ident)*) => {
        /// A word by the name of its field.
        fn word<'a>(words: &'a mut Words, name: &str) -> Option<&'a mut String> {
            match name {
                $(stringify!($field) => Some(&mut words.$field),)*
                _ => None,
            }
        }
    };
}

words! {
    close more minimize maximize restore system_menu help menu_bar context_menu ascending descending toggle_navigation back clear remove delete_removes
    today previous_month next_month not_a_date date_out_of_range loading filter grouping drag_to_group blank sum average least most count values_of
    select_all search accept cancel filtered no_filter clear_filters and or not contains starts_with ends_with is_one_of is_blank others move_bar more_tabs
    toolbars let_loose put_back hide lock_toolbars first_arrangement show_ribbon collapse_to_toolbars settings loose side_top side_bottom side_start side_end row column place
}

/// The menu of a split tool: the command of the tool, the place of the menu, and the tab and the group it is in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuPlace {
    /// The command.
    pub command: u32,
    /// The place.
    pub place: u32,
    /// The index of the tab.
    pub tab: usize,
    /// The id of the group.
    pub group: String,
}

/// A ribbon as the page tells it.
pub struct Description {
    /// The ribbon, to be put in a tree.
    pub ribbon: Ribbon,
    /// What it says by itself.
    pub words: Words,
    /// The tab it asks for, when it says one.
    pub tab: Option<String>,
    /// Where the toolbars are now, when that is told.
    pub places: Option<Arrangement>,
    /// The menus whose place is not the number of their tool.
    pub menus: Vec<MenuPlace>,
}

#[derive(Default)]
struct Group<'a> {
    id: &'a str,
    label: &'a str,
    icon: Option<char>,
    launcher: Option<u32>,
    /// Its tip and its shortcut.
    launcher_text: (Option<&'a str>, Option<&'a str>),
    keep: u8,
    hidden: bool,
    cells: Vec<Cell>,
}

struct Tab<'a> {
    id: &'a str,
    label: &'a str,
    place: Option<u32>,
    hidden: bool,
    contextual: bool,
    color: Option<Rgb>,
    groups: Vec<Group<'a>>,
}

/// Where the next tool goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Nowhere,
    Cell,
    Row,
}

/// What has no icon keeps its place empty: no app gives this number to an icon.
fn icon_or_blank(icon: Option<char>) -> ToolIcon {
    ToolIcon::Glyph(icon.unwrap_or(' '))
}

const HIDDEN: u8 = 4;
/// Of a tab that is only there with what is chosen in the document.
const CONTEXTUAL: u8 = 8;

/// Reads a ribbon. `ask` gives what is asked for the menu of a place.
pub fn description(tape: &[u8], ask: impl Fn(u32) -> AskMenu) -> Read<Description> {
    let mut r = Reader::new(tape, 1)?;
    if r.next() != Some(1) {
        return Err("a ribbon begins with op 1".into());
    }
    let (name, form, locked, tab) = (r.text()?, r.form()?, r.u8()? != 0, r.some_text()?);
    let (places, first) = (r.some_text()?, r.some_text()?);
    let (sides, loose) = (r.u8()?, r.u8()? != 0);
    // in the order of their bits
    let docks: Vec<DockSide> = [DockSide::Top, DockSide::Bottom, DockSide::Start, DockSide::End].into_iter().enumerate().filter(|(i, _)| sides >> i & 1 != 0).map(|d| d.1).collect();
    if docks.is_empty() || sides > 15 {
        return Err(format!("{sides} is not a set of sides for the toolbars"));
    }
    let (mut words, mut tabs, mut menus) = (Words::default(), Vec::<Tab>::new(), Vec::new());
    let (mut at, mut ids) = (At::Nowhere, HashSet::new());
    while let Some(op) = r.next() {
        if at == At::Cell && !matches!(op, 8 | 9) {
            return Err("a large cell has nothing in it".into());
        }
        match op {
            2 => {
                let (field, text) = (r.text()?, r.text()?);
                if let Some(word) = word(&mut words, field) {
                    *word = text.into();
                }
            }
            3 => {
                let (id, label, place, flags) = (r.text()?, r.text()?, r.some(&PLACES, "a place")?, r.u8()?);
                if tabs.iter().any(|t| t.id == id) {
                    return Err(format!("the tab {id} is there twice"));
                }
                tabs.push(Tab { id, label, place, hidden: flags & HIDDEN != 0, contextual: flags & CONTEXTUAL != 0, color: None, groups: Vec::new() });
                at = At::Nowhere;
            }
            4 => {
                let (id, label, icon, launcher, flags) = (r.text()?, r.text()?, r.icon()?, r.some(&COMMANDS, "a command")?, r.u8()?);
                let Some(tab) = tabs.last_mut().filter(|t| t.place.is_none()) else { return Err(format!("the group {id} is in no tab that has groups")) };
                if !ids.insert(id) {
                    return Err(format!("the group {id} is there twice"));
                }
                tab.groups.push(Group { id, label, icon, launcher, hidden: flags & HIDDEN != 0, ..Group::default() });
                at = At::Nowhere;
            }
            11 => {
                let text = (r.some_text()?, r.some_text()?);
                let group = tabs.last_mut().and_then(|t| t.groups.last_mut()).filter(|g| g.launcher.is_some() && g.cells.is_empty() && at == At::Nowhere);
                let Some(group) = group else { return Err("op 11 is not after a group with a launcher".into()) };
                group.launcher_text = text;
            }
            12 => {
                let color = r.color()?;
                let Some(tab) = tabs.last_mut().filter(|t| t.groups.is_empty()) else { return Err("op 12 is not after a tab".into()) };
                tab.color = color;
            }
            13 => {
                let keep = r.u8()?;
                let group = tabs.last_mut().and_then(|t| t.groups.last_mut()).filter(|g| g.cells.is_empty() && at == At::Nowhere);
                let Some(group) = group else { return Err("op 13 is not after a group".into()) };
                group.keep = keep;
            }
            14 => {
                let (entry, menu) = (r.some_text()?, r.some_text()?);
                let tool = match tabs.last_mut().and_then(|t| t.groups.last_mut()).and_then(|g| g.cells.last_mut()) {
                    Some(Cell::Large(tool)) => Some(tool),
                    Some(Cell::Rows(rows)) => rows.last_mut().and_then(|r| r.last_mut()),
                    None => None,
                };
                let Some(tool) = tool else { return Err("op 14 is not after a tool".into()) };
                let mut named = tool.clone();
                if let Some(entry) = entry {
                    named = named.entry_name(entry);
                }
                if let Some(menu) = menu {
                    named = named.menu_name(menu);
                }
                *tool = named;
            }
            5..=10 => {
                let index = tabs.len().wrapping_sub(1);
                let Some(group) = tabs.last_mut().and_then(|t| t.groups.last_mut()) else { return Err(format!("op {op} is in no group")) };
                let tool = match op {
                    5 => {
                        at = At::Cell;
                        continue;
                    }
                    6 => {
                        group.cells.push(Cell::Rows(vec![Vec::new()]));
                        at = At::Row;
                        continue;
                    }
                    7 => {
                        let Some(Cell::Rows(rows)) = group.cells.last_mut().filter(|_| at == At::Row) else { return Err("a row is in no cell of rows".into()) };
                        rows.push(Vec::new());
                        continue;
                    }
                    8 => {
                        let (tool, menu) = tool(&mut r, &ask)?;
                        menus.extend(menu.map(|(command, place)| MenuPlace { command, place, tab: index, group: group.id.into() }));
                        tool
                    }
                    9 => slot(&mut r)?,
                    _ => Tool::separator(),
                };
                match (at, group.cells.last_mut()) {
                    (At::Cell, _) => {
                        group.cells.push(Cell::Large(tool));
                        at = At::Nowhere;
                    }
                    (At::Row, Some(Cell::Rows(rows))) => {
                        if let Some(row) = rows.last_mut() {
                            row.push(tool);
                        }
                    }
                    _ => return Err(format!("op {op} is in no cell")),
                }
            }
            _ => return r.unknown(),
        }
    }
    if at == At::Cell {
        return Err("a large cell has nothing in it".into());
    }
    if tabs.is_empty() {
        return Err("the ribbon has no tab".into());
    }
    let wanted = tab.and_then(|id| tabs.iter().position(|t| t.id == id));
    let mut ribbon = Ribbon::new(name, tabs.into_iter().map(|t| made(t, &ask)).collect()).form_at_first(form).locked_at_first(locked).docks(&docks).loose(loose).open_content().flow(true).menus_beside(true);
    if let Some(at) = wanted {
        ribbon = ribbon.tab_at_first(at);
    }
    if let Some(first) = first {
        ribbon = ribbon.arrangement(Arrangement::from_text(first));
    }
    Ok(Description { ribbon, words, tab: tab.map(String::from), places: places.map(Arrangement::from_text), menus })
}

fn made(t: Tab<'_>, ask: &impl Fn(u32) -> AskMenu) -> RibbonTab {
    let tab = match t.place {
        Some(place) => RibbonTab::live(t.label, place, ask(place)),
        None => RibbonTab::groups(t.label, t.groups.into_iter().map(group).collect()),
    };
    let tab = tab.id(t.id).colored(t.color);
    let tab = if t.contextual { tab.contextual() } else { tab };
    if t.hidden { tab.hidden() } else { tab }
}

fn group(g: Group<'_>) -> RibbonGroup {
    let mut group = RibbonGroup::cells(g.id, g.label, icon_or_blank(g.icon), g.cells).keep(g.keep);
    if let Some(command) = g.launcher {
        group = group.settings(command).settings_text(g.launcher_text.0, g.launcher_text.1);
    }
    if g.hidden { group.hidden() } else { group }
}

/// A tool, and its command with the place of its menu when that is not its number.
fn tool(r: &mut Reader<'_>, ask: &impl Fn(u32) -> AskMenu) -> Read<(Tool, Option<(u32, u32)>)> {
    let (n, kind, menu, size, icon) = (r.tool()?, r.u8()?, r.some(&PLACES, "a place")?, r.u8()?, r.icon()?);
    let (label, tip, shortcut, flags, color) = (r.text()?, r.some_text()?, r.some_text()?, r.u8()?, r.color()?);
    // a menu button is told by its place
    let place = menu.or(Some(n).filter(|n| kind == 3 && PLACES.contains(n)));
    let live = || place.map(|p| Opens::Live(ask(p))).ok_or_else(|| format!("the tool {n:#x} opens a menu that has no place"));
    let kind = match kind {
        0 => ToolKind::Button,
        1 => ToolKind::Toggle,
        2 => ToolKind::Check,
        3 => ToolKind::Drop(live()?),
        4 => ToolKind::Split(live()?),
        k => return Err(format!("there is no kind of tool {k}")),
    };
    let opens = matches!(kind, ToolKind::Drop(_) | ToolKind::Split(_));
    let mut tool = Tool::new(n, label, icon_or_blank(icon), kind).enabled(flags & 1 != 0).on(flags & 2 != 0);
    tool = match size {
        // without its text nobody would know what it is
        0 if icon.is_none() => tool.medium(),
        0 => tool,
        1 => tool.medium(),
        2 => tool.large(),
        s => return Err(format!("there is no size of tool {s}")),
    };
    if let Some(tip) = tip {
        tool = tool.tip(tip);
    }
    if let Some(shortcut) = shortcut {
        tool = tool.shortcut(shortcut);
    }
    if let Some(color) = color {
        tool = tool.swatch(color);
    }
    if flags & HIDDEN != 0 {
        tool = tool.hidden();
    }
    Ok((tool, place.filter(|p| opens && *p != n).map(|p| (n, p))))
}

fn slot(r: &mut Reader<'_>) -> Read<Tool> {
    let (place, label, tall) = (r.number(&PLACES, "a place")?, r.text()?, r.u8()? != 0);
    let SlotWidth { base, step, least, most, small } = r.width()?;
    let tool = Tool::new(place, label, icon_or_blank(None), ToolKind::Slot { tall, base, step, least, most, small });
    Ok(if r.u8()? & HIDDEN != 0 { tool.hidden() } else { tool })
}

/// A change of a ribbon.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change<'a> {
    /// The command can be used or not.
    Enabled(u32, bool),
    /// It is on or off.
    On(u32, bool),
    /// The colour it shows.
    Swatch(u32, Option<Rgb>),
    /// A tab is in sight or not, by its id.
    ShowTab(&'a str, bool),
    /// A group is.
    ShowGroup(&'a str, bool),
    /// A command, or a slot, is.
    ShowTool(u32, bool),
    /// Its name, and its tip when that is another text.
    Label(u32, &'a str, Option<&'a str>),
    /// How wide a slot is.
    Slot(u32, SlotWidth),
    /// The tab that is chosen.
    Tab(&'a str),
    /// The form.
    Form(Form),
    /// The toolbars are locked or not.
    Lock(bool),
    /// Where they are.
    Places(&'a str),
    /// The colour of the title of a tab.
    TabColor(&'a str, Option<Rgb>),
}

/// Reads changes, in their order.
pub fn changes(tape: &[u8]) -> Read<Vec<Change<'_>>> {
    let mut r = Reader::new(tape, 2)?;
    let mut out = Vec::new();
    while let Some(op) = r.next() {
        out.push(match op {
            32 => Change::Enabled(r.tool()?, r.u8()? != 0),
            33 => Change::On(r.tool()?, r.u8()? != 0),
            34 => Change::Swatch(r.tool()?, r.color()?),
            35 => Change::ShowTab(r.text()?, r.u8()? != 0),
            36 => Change::ShowGroup(r.text()?, r.u8()? != 0),
            37 => Change::ShowTool(r.tool()?, r.u8()? != 0),
            38 => Change::Label(r.tool()?, r.text()?, r.some_text()?),
            39 => Change::Slot(r.number(&PLACES, "a place")?, r.width()?),
            40 => Change::Tab(r.text()?),
            41 => Change::Form(r.form()?),
            42 => Change::Lock(r.u8()? != 0),
            43 => Change::Places(r.text()?),
            44 => Change::TabColor(r.text()?, r.color()?),
            _ => return r.unknown(),
        });
    }
    Ok(out)
}

/// Reads the entries of a menu.
pub fn menu(tape: &[u8]) -> Read<Vec<MenuEntry>> {
    let mut r = Reader::new(tape, 3)?;
    entries(&mut r, 0)
}

fn entries(r: &mut Reader<'_>, depth: usize) -> Read<Vec<MenuEntry>> {
    let mut out = Vec::new();
    while let Some(op) = r.next() {
        match op {
            64 => {
                let (n, flags, icon, color) = (r.number(&ENTRIES, "an entry")?, r.u8()?, r.icon()?, r.color()?);
                let mut e = MenuEntry::new(n, r.text()?).enabled(flags & 1 != 0);
                if let Some(shortcut) = r.some_text()? {
                    e = e.shortcut(shortcut);
                }
                if flags & 2 != 0 {
                    e = e.checked(flags & 4 != 0);
                }
                if let Some(icon) = icon {
                    e = e.glyph(icon);
                }
                if let Some(color) = color {
                    e = e.swatch(color);
                }
                if flags & 16 != 0 {
                    // the app has what opens there, and the menu says when
                    e = e.live(Rc::new(|| None)).beside();
                } else if flags & 8 != 0 {
                    if depth == DEEPEST {
                        return Err(format!("a menu has more than {DEEPEST} menus one inside the other"));
                    }
                    e = e.submenu(entries(r, depth + 1)?);
                }
                out.push(e);
            }
            65 => out.push(MenuEntry::separator()),
            66 if depth > 0 => return Ok(out),
            _ => return r.unknown(),
        }
    }
    if depth > 0 { Err("a submenu has no end".into()) } else { Ok(out) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_word_has_its_name() {
        // `{:?}` has the name of each field before its text
        let all = format!("{:?}", Words::default());
        let names: Vec<&str> = all.trim_start_matches("Words {").split("\", ").filter_map(|p| p.split_once(": \"")).map(|p| p.0.trim()).collect();
        assert!(names.len() > 50 && names.contains(&"lock_toolbars"), "{names:?}");
        let mut words = Words::default();
        for name in names {
            *word(&mut words, name).unwrap_or_else(|| panic!("{name} is not in the list")) = "new".into();
        }
        assert!(format!("{words:?}").split("\", ").all(|p| p.contains(": \"new")), "{words:?}");
        assert!(word(&mut words, "nothing").is_none());
    }
}
