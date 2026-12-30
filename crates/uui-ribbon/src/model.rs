// SPDX-License-Identifier: MPL-2.0

//! What the app declares: tabs, groups, tools and choices.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::{Cell as Held, RefCell};
use core::ops::Range;

use uui_controls::{Drawing, Icon};
use uui_core::{Rgb, Widget};
use uui_overlays::{ItemPainter, MenuEntry};

/// The icon of a tool: one of the library, or a drawing of the app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToolIcon {
    /// An icon of the library.
    Icon(Icon),
    /// A drawing that the app has as data.
    Drawing(&'static Drawing),
    /// A glyph of the font of icons of the app, [`uui_overlays::APP_ICONS`], in the colour of the label.
    Glyph(char),
}

impl From<char> for ToolIcon {
    fn from(glyph: char) -> ToolIcon {
        ToolIcon::Glyph(glyph)
    }
}

impl From<Icon> for ToolIcon {
    fn from(icon: Icon) -> ToolIcon {
        ToolIcon::Icon(icon)
    }
}

impl From<&'static Drawing> for ToolIcon {
    fn from(drawing: &'static Drawing) -> ToolIcon {
        ToolIcon::Drawing(drawing)
    }
}

/// The values a box or a gallery chooses among, or those of a list that drops from a tool.
#[derive(Clone)]
pub struct Choice {
    pub(crate) names: Vec<String>,
    pub(crate) titles: Vec<(usize, String)>,
    pub(crate) actions: Vec<MenuEntry>,
    pub(crate) colors: Vec<Rgb>,
    pub(crate) caption: String,
    pub(crate) steps: bool,
    pub(crate) width: i32,
    pub(crate) row: i32,
    pub(crate) tile: i32,
    pub(crate) painter: Option<Rc<dyn ItemPainter>>,
    pub(crate) chosen: Option<usize>,
}

impl core::fmt::Debug for Choice {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "Choice({:?}, chosen {:?})", self.names, self.chosen)
    }
}

/// Width of a closed box that the app did not set, in logical pixels.
const BOX_WIDTH: i32 = 100;
/// Width of a tile.
const TILE_WIDTH: i32 = 66;

impl Choice {
    /// A choice among these names.
    pub fn new(names: &[&str]) -> Choice {
        Choice {
            names: names.iter().map(|n| String::from(*n)).collect(),
            titles: Vec::new(),
            actions: Vec::new(),
            colors: Vec::new(),
            caption: String::new(),
            steps: false,
            width: BOX_WIDTH,
            row: 0,
            tile: TILE_WIDTH,
            painter: None,
            chosen: None,
        }
    }

    /// A choice among colours, each with its name: a swatch goes before the name, and the tool shows the chosen one.
    pub fn colors(colors: &[(&str, Rgb)]) -> Choice {
        let mut c = Choice::new(&colors.iter().map(|c| c.0).collect::<Vec<_>>());
        c.colors = colors.iter().map(|c| c.1).collect();
        c
    }

    /// The one chosen at first.
    pub fn chosen(mut self, i: usize) -> Choice {
        self.chosen = (i < self.names.len()).then_some(i);
        self
    }

    /// A heading in the list, before the name `before`.
    pub fn title(mut self, before: usize, title: &str) -> Choice {
        self.titles.push((before, title.into()));
        self.titles.sort_by_key(|t| t.0);
        self
    }

    /// A command at the foot of the list.
    pub fn action(mut self, action: MenuEntry) -> Choice {
        self.actions.push(action);
        self
    }

    /// Width of the closed box, in logical pixels.
    pub fn width(mut self, width: i32) -> Choice {
        self.width = width;
        self
    }

    /// A text before the closed box, after the icon of the tool if it has one, where it is not in a toolbar at a side. The boxes of a column of
    /// them are in line at its end.
    pub fn caption(mut self, text: &str) -> Choice {
        self.caption = text.into();
        self
    }

    /// The box has two arrows, one over the other, in the place of its list: the upper one, and the key, go to the next name, and the lower
    /// one to the name before. For a measure. In the menu of a tab it is a list, as the others.
    pub fn steps(mut self) -> Choice {
        self.steps = true;
        self
    }

    /// The app draws the items: `row` is the height of a row and `tile` the width of a tile of a gallery, in logical
    /// pixels.
    pub fn painter(mut self, painter: Rc<dyn ItemPainter>, row: i32, tile: i32) -> Choice {
        (self.painter, self.row, self.tile) = (Some(painter), row, tile);
        self
    }
}

/// Makes the component of the app that a tool opens.
pub type Own = Rc<dyn Fn() -> Box<dyn Widget>>;

/// Gives the entries of a menu each time it opens. `None` says that the app opens one of its own: [`Ribbon::take_asked`] tells
/// where. It is called in the middle of an event, and more than once for a press.
///
/// [`Ribbon::take_asked`]: crate::Ribbon::take_asked
pub type AskMenu = Rc<dyn Fn() -> Option<Vec<MenuEntry>>>;

/// What opens from a tool.
#[derive(Clone)]
pub enum Opens {
    /// A menu.
    Menu(Vec<MenuEntry>),
    /// A menu as it is when it opens. Its entries say themselves what is enabled and checked: the state that the ribbon has of a
    /// command does not change them.
    Live(AskMenu),
    /// A list of values.
    List(Choice),
    /// A component of the app, in our frame. What it emits as `Action::Command` goes to the app and closes the
    /// frame; nothing else goes out.
    Own(Own),
}

impl core::fmt::Debug for Opens {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Opens::Menu(m) => write!(f, "Menu({} entries)", m.len()),
            Opens::Live(_) => f.write_str("Live"),
            Opens::List(c) => c.fmt(f),
            Opens::Own(_) => f.write_str("Own"),
        }
    }
}

/// What a tool is.
#[derive(Clone, Debug)]
pub enum ToolKind {
    /// It does something.
    Button,
    /// On or off; in a toolbar it stays down.
    Toggle,
    /// One of a set: the tools with the same number.
    Radio(u32),
    /// A check box in the ribbon, and a button that stays down in a toolbar.
    Check,
    /// It opens something.
    Drop(Opens),
    /// A button, and an arrow that opens something.
    Split(Opens),
    /// A closed box with a list.
    Box(Choice),
    /// Tiles in the ribbon; a box with a list in a toolbar.
    Gallery(Choice),
    /// Room for something that the app shows over the ribbon: nothing is painted there, and the pointer and the keyboard are for the
    /// app. The number of the tool is that of the slot, and its icon is not used. Widths are in logical pixels.
    ///
    /// In the ribbon it is `base + n * step` wide, with `n` from `least` to `most`: it gives way as the tiles of a gallery do,
    /// before the groups. In a toolbar, docked or loose, and behind its », it is one row high and `small` wide; at a side, as wide as the
    /// toolbar.
    Slot {
        /// As high as the group, and not one row.
        tall: bool,
        /// Its width without the steps.
        base: i32,
        /// The width of a step.
        step: i32,
        /// Fewest steps.
        least: usize,
        /// Most steps.
        most: usize,
        /// Its width in a toolbar.
        small: i32,
    },
    /// A line between tools.
    Separator,
}

/// How wide a slot is, in logical pixels: what [`ToolKind::Slot`] says of it, for [`Ribbon::set_slot`].
///
/// [`Ribbon::set_slot`]: crate::Ribbon::set_slot
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SlotWidth {
    /// Its width without the steps.
    pub base: i32,
    /// The width of a step.
    pub step: i32,
    /// Fewest steps.
    pub least: usize,
    /// Most steps.
    pub most: usize,
    /// Its width in a toolbar.
    pub small: i32,
}

/// How large a tool is in the ribbon.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ToolSize {
    #[default]
    Small,
    Medium,
    Large,
}

/// One command, as data.
#[derive(Clone, Debug)]
pub struct Tool {
    pub(crate) command: u32,
    /// It may change while the ribbon runs, and so may the tip and the width.
    label: RefCell<Rc<str>>,
    pub(crate) icon: ToolIcon,
    pub(crate) kind: ToolKind,
    width: Held<SlotWidth>,
    pub(crate) size: ToolSize,
    pub(crate) shortcut: Option<String>,
    pub(crate) enabled: bool,
    pub(crate) on: bool,
    pub(crate) swatch: Option<Rgb>,
    tip: RefCell<Option<Rc<str>>>,
    pub(crate) hidden: bool,
    /// What it is called in the menu of its tab, when that is not its name, and what its menu is.
    pub(crate) entry_name: Option<String>,
    pub(crate) menu_name: Option<String>,
}

impl Tool {
    /// A tool. A command that is in two places has one state.
    pub fn new(command: u32, label: &str, icon: impl Into<ToolIcon>, kind: ToolKind) -> Tool {
        let width = match kind {
            ToolKind::Slot { base, step, least, most, small, .. } => SlotWidth { base, step, least, most, small },
            _ => SlotWidth::default(),
        };
        Tool {
            command,
            label: RefCell::new(label.into()),
            icon: icon.into(),
            kind,
            width: Held::new(width),
            size: ToolSize::Small,
            shortcut: None,
            enabled: true,
            on: false,
            swatch: None,
            tip: RefCell::default(),
            hidden: false,
            entry_name: None,
            menu_name: None,
        }
    }

    /// A line between tools.
    pub fn separator() -> Tool {
        Tool::new(0, "", Icon::More, ToolKind::Separator)
    }

    /// The three rows of a group, with its text below the icon.
    pub fn large(mut self) -> Tool {
        self.size = ToolSize::Large;
        self
    }

    /// With its text beside the icon.
    pub fn medium(mut self) -> Tool {
        self.size = ToolSize::Medium;
        self
    }

    /// The shortcut text, in the convention of the host.
    pub fn shortcut(mut self, text: &str) -> Tool {
        self.shortcut = Some(text.into());
        self
    }

    /// Enables or disables it at first.
    pub fn enabled(mut self, on: bool) -> Tool {
        self.enabled = on;
        self
    }

    /// The tip, when it is not the label. It is shown also where the label is written.
    pub fn tip(self, text: &str) -> Tool {
        *self.tip.borrow_mut() = Some(text.into());
        self
    }

    /// The name of its entry in the menu of its tab, for a split tool whose own name is only that of what its button does: "Borders" for
    /// "Bottom border".
    pub fn entry_name(mut self, text: &str) -> Tool {
        self.entry_name = Some(text.into());
        self
    }

    /// The name of what its arrow opens, where that is an entry by itself. When not said it is "More".
    pub fn menu_name(mut self, text: &str) -> Tool {
        self.menu_name = Some(text.into());
        self
    }

    /// Out of sight at first: [`Ribbon::set_tool_shown`].
    ///
    /// [`Ribbon::set_tool_shown`]: crate::Ribbon::set_tool_shown
    pub fn hidden(mut self) -> Tool {
        self.hidden = true;
        self
    }

    /// On at first: a toggle, a check or one of a set, and also a tool that opens something, which shows it.
    pub fn on(mut self, on: bool) -> Tool {
        self.on = on;
        self
    }

    /// The colour it shows at first, as a bar under its icon.
    pub fn swatch(mut self, color: Rgb) -> Tool {
        self.swatch = Some(color);
        self
    }

    /// Its name now.
    pub(crate) fn label(&self) -> Rc<str> {
        self.label.borrow().clone()
    }

    /// Its tip now, when it is not the name.
    pub(crate) fn own_tip(&self) -> Option<Rc<str>> {
        self.tip.borrow().clone()
    }

    /// Other texts; true when they are.
    pub(crate) fn set_texts(&self, label: &str, tip: Option<&str>) -> bool {
        let label_before = self.label.replace(label.into());
        let tip_before = self.tip.replace(tip.map(Rc::from));
        &*label_before != label || tip_before.as_deref() != tip
    }

    /// How wide a slot is now.
    pub(crate) fn width(&self) -> SlotWidth {
        self.width.get()
    }

    pub(crate) fn set_width(&self, width: SlotWidth) -> bool {
        self.width.replace(width) != width
    }

    /// The choice of a box, a gallery or a list.
    pub(crate) fn choice(&self) -> Option<&Choice> {
        match &self.kind {
            ToolKind::Box(c) | ToolKind::Gallery(c) | ToolKind::Drop(Opens::List(c)) | ToolKind::Split(Opens::List(c)) => Some(c),
            _ => None,
        }
    }

    pub(crate) fn is_separator(&self) -> bool {
        matches!(self.kind, ToolKind::Separator)
    }

    pub(crate) fn is_slot(&self) -> bool {
        matches!(self.kind, ToolKind::Slot { .. })
    }

    /// It has no icon, and is never shown without its text: its icon is a space of the font of the app.
    pub(crate) fn is_text(&self) -> bool {
        matches!(self.icon, ToolIcon::Glyph(' '))
    }
}

/// A part of a group, beside the others: [`RibbonGroup::cells`].
#[derive(Clone, Debug)]
// it only lives while the app says its groups
#[allow(clippy::large_enum_variant)]
pub enum Cell {
    /// One tool as high as the group, or a slot. With little room it is as the others, in a column with its neighbours.
    Large(Tool),
    /// Up to three rows of tools, one over the other; more go beside them.
    Rows(Vec<Vec<Tool>>),
}

/// A [`Cell`] by the places of its tools.
#[derive(Clone, Debug)]
pub(crate) enum Block {
    One(usize),
    Rows(Vec<Range<usize>>),
}

/// Tools that belong together. It is a toolbar of its own when the app says [`BarsPer::Group`].
#[derive(Clone, Debug)]
pub struct RibbonGroup {
    pub(crate) id: String,
    pub(crate) label: String,
    pub(crate) icon: ToolIcon,
    /// All of them; in a group of rows, a separator is between two rows.
    pub(crate) tools: Vec<Tool>,
    /// The rows of a group of rows, as ranges of `tools`; none in a group of columns.
    pub(crate) rows: Vec<Range<usize>>,
    /// The cells of a group of cells; none in the others.
    pub(crate) blocks: Vec<Block>,
    pub(crate) settings: Option<u32>,
    /// The tip of that button, when it is not its name, and its shortcut.
    pub(crate) settings_text: (Option<String>, Option<String>),
    pub(crate) hidden: bool,
    pub(crate) keep: u8,
}

impl RibbonGroup {
    /// A group whose tools go in columns of three; a large one takes the three.
    pub fn columns(id: &str, label: &str, icon: impl Into<ToolIcon>, tools: Vec<Tool>) -> RibbonGroup {
        RibbonGroup { id: id.into(), label: label.into(), icon: icon.into(), tools, rows: Vec::new(), blocks: Vec::new(), settings: None, settings_text: (None, None), hidden: false, keep: 0 }
    }

    /// A group of rows of tools, one over the other.
    pub fn rows(id: &str, label: &str, icon: impl Into<ToolIcon>, rows: Vec<Vec<Tool>>) -> RibbonGroup {
        let mut g = RibbonGroup::columns(id, label, icon, Vec::new());
        for (i, row) in rows.into_iter().enumerate() {
            if i > 0 {
                g.tools.push(Tool::separator());
            }
            let from = g.tools.len();
            g.tools.extend(row);
            g.rows.push(from..g.tools.len());
        }
        g
    }

    /// A group of large tools and of rows of tools, side by side. In a toolbar there is a line between two rows that have more than
    /// one tool each.
    pub fn cells(id: &str, label: &str, icon: impl Into<ToolIcon>, cells: Vec<Cell>) -> RibbonGroup {
        let mut g = RibbonGroup::columns(id, label, icon, Vec::new());
        let mut before = 0;
        for cell in cells {
            match cell {
                Cell::Large(tool) => {
                    before = 1;
                    g.blocks.push(Block::One(g.tools.len()));
                    g.tools.push(tool.large());
                }
                Cell::Rows(rows) => {
                    let mut ranges = Vec::new();
                    for row in rows.into_iter().filter(|r| !r.is_empty()) {
                        if before > 1 && row.len() > 1 {
                            g.tools.push(Tool::separator());
                        }
                        before = row.len();
                        let from = g.tools.len();
                        g.tools.extend(row);
                        ranges.push(from..g.tools.len());
                    }
                    g.blocks.push(Block::Rows(ranges));
                }
            }
        }
        g
    }

    /// The tool `i` is in a row with others, one row high.
    pub(crate) fn in_a_row(&self, i: usize) -> bool {
        self.rows.iter().any(|r| r.contains(&i)) || self.blocks.iter().any(|b| matches!(b, Block::Rows(rows) if rows.iter().any(|r| r.contains(&i))))
    }

    /// The button at its corner, which tells `Command(command)`.
    pub fn settings(mut self, command: u32) -> RibbonGroup {
        self.settings = Some(command);
        self
    }

    /// The tip of the button at its corner, when it is not its name, which is that of the group and that these are its settings; and its
    /// shortcut.
    pub fn settings_text(mut self, tip: Option<&str>, shortcut: Option<&str>) -> RibbonGroup {
        self.settings_text = (tip.map(String::from), shortcut.map(String::from));
        self
    }

    /// How much it is used beside the others of its tab, 0 when not said: where room is missing, the groups with less of it give way first.
    pub fn keep(mut self, much: u8) -> RibbonGroup {
        self.keep = much;
        self
    }

    /// Out of sight at first: [`Ribbon::set_group_shown`].
    ///
    /// [`Ribbon::set_group_shown`]: crate::Ribbon::set_group_shown
    pub fn hidden(mut self) -> RibbonGroup {
        self.hidden = true;
        self
    }
}

/// Where a screen goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Cover {
    /// Over all of the ribbon.
    #[default]
    Window,
    /// Below the tabs.
    Below,
}

/// What a tab does over the toolbars.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OverBars {
    /// A menu.
    #[default]
    Menu,
    /// Its ribbon over the document, or its screen.
    Open,
}

/// What a tab opens.
#[derive(Clone, Debug)]
pub(crate) enum Opening {
    Groups(Vec<RibbonGroup>),
    Screen(Cover),
    Menu,
}

/// The menu of a tab that is asked for as it opens, with its number.
#[derive(Clone)]
pub(crate) struct LiveMenu(pub u32, pub AskMenu);

impl core::fmt::Debug for LiveMenu {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "LiveMenu({})", self.0)
    }
}

/// One tab.
#[derive(Clone, Debug)]
pub struct RibbonTab {
    pub(crate) label: String,
    pub(crate) id: String,
    pub(crate) what: Opening,
    pub(crate) menu: Vec<MenuEntry>,
    pub(crate) over: OverBars,
    pub(crate) live: Option<LiveMenu>,
    pub(crate) hidden: bool,
    pub(crate) contextual: bool,
    pub(crate) color: Held<Option<Rgb>>,
}

impl RibbonTab {
    fn new(label: &str, what: Opening) -> RibbonTab {
        RibbonTab { label: label.into(), id: label.into(), what, menu: Vec::new(), over: OverBars::Menu, live: None, hidden: false, contextual: false, color: Held::new(None) }
    }

    /// A tab that shows groups of tools.
    pub fn groups(label: &str, groups: Vec<RibbonGroup>) -> RibbonTab {
        RibbonTab::new(label, Opening::Groups(groups))
    }

    /// A tab that opens a screen, whose content the app adds ([`crate::RibbonNodes::screen`]).
    pub fn screen(label: &str, cover: Cover) -> RibbonTab {
        RibbonTab::new(label, Opening::Screen(cover))
    }

    /// A tab that only opens a menu.
    pub fn menu(label: &str, entries: Vec<MenuEntry>) -> RibbonTab {
        RibbonTab { menu: entries, ..RibbonTab::new(label, Opening::Menu) }
    }

    /// The same with a menu that is asked for as it opens, as [`Opens::Live`]. `command` is only its number in [`crate::Asked`].
    pub fn live(label: &str, command: u32, entries: AskMenu) -> RibbonTab {
        RibbonTab { live: Some(LiveMenu(command, entries)), ..RibbonTab::new(label, Opening::Menu) }
    }

    /// It is there with what is chosen in the document, as a table: its title has a colour of its own, `color` or, with `None`, that of the
    /// others.
    pub fn colored(self, color: Option<Rgb>) -> RibbonTab {
        self.color.set(color);
        self
    }

    /// It is only there with what is chosen in the document, and the app shows and hides it ([`Ribbon::set_tab_shown`]). Where the first
    /// arrangement flows ([`Ribbon::flow`]), a row with only toolbars of such tabs goes on in what is left of the one before it.
    ///
    /// [`Ribbon::set_tab_shown`]: crate::Ribbon::set_tab_shown
    /// [`Ribbon::flow`]: crate::Ribbon::flow
    pub fn contextual(mut self) -> RibbonTab {
        self.contextual = true;
        self
    }

    /// Out of sight at first: [`Ribbon::set_tab_shown`].
    ///
    /// [`Ribbon::set_tab_shown`]: crate::Ribbon::set_tab_shown
    pub fn hidden(mut self) -> RibbonTab {
        self.hidden = true;
        self
    }

    /// Its id in an [`crate::Arrangement`] with [`BarsPer::Tab`]; the label when not set.
    pub fn id(mut self, id: &str) -> RibbonTab {
        self.id = id.into();
        self
    }

    /// The menu it opens over the toolbars, in the place of the one made of its groups, or of its screen.
    pub fn with_menu(mut self, entries: Vec<MenuEntry>) -> RibbonTab {
        self.menu = entries;
        self
    }

    /// What it does over the toolbars.
    pub fn over_bars(mut self, over: OverBars) -> RibbonTab {
        self.over = over;
        self
    }

    pub(crate) fn groups_of(&self) -> &[RibbonGroup] {
        match &self.what {
            Opening::Groups(g) => g,
            _ => &[],
        }
    }
}

/// What makes one toolbar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BarsPer {
    /// Each group.
    #[default]
    Group,
    /// Each tab with groups.
    Tab,
}

/// The two forms.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Form {
    /// Tabs with their groups.
    #[default]
    Ribbon,
    /// Menus and movable toolbars.
    Toolbars,
}
