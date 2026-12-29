// SPDX-License-Identifier: MPL-2.0

//! What the app declares: tabs, groups, tools and choices.

use alloc::boxed::Box;
use alloc::rc::Rc;
use alloc::string::String;
use alloc::vec::Vec;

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

    /// The app draws the items: `row` is the height of a row and `tile` the width of a tile of a gallery, in logical
    /// pixels.
    pub fn painter(mut self, painter: Rc<dyn ItemPainter>, row: i32, tile: i32) -> Choice {
        (self.painter, self.row, self.tile) = (Some(painter), row, tile);
        self
    }
}

/// Makes the component of the app that a tool opens.
pub type Own = Rc<dyn Fn() -> Box<dyn Widget>>;

/// What opens from a tool.
#[derive(Clone)]
pub enum Opens {
    /// A menu.
    Menu(Vec<MenuEntry>),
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
    /// A line between tools.
    Separator,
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
    pub(crate) label: String,
    pub(crate) icon: ToolIcon,
    pub(crate) kind: ToolKind,
    pub(crate) size: ToolSize,
    pub(crate) shortcut: Option<String>,
    pub(crate) enabled: bool,
    pub(crate) on: bool,
    pub(crate) swatch: Option<Rgb>,
}

impl Tool {
    /// A tool. A command that is in two places has one state.
    pub fn new(command: u32, label: &str, icon: impl Into<ToolIcon>, kind: ToolKind) -> Tool {
        Tool { command, label: label.into(), icon: icon.into(), kind, size: ToolSize::Small, shortcut: None, enabled: true, on: false, swatch: None }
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

    /// On at first.
    pub fn on(mut self, on: bool) -> Tool {
        self.on = on;
        self
    }

    /// The colour it shows at first, as a bar under its icon.
    pub fn swatch(mut self, color: Rgb) -> Tool {
        self.swatch = Some(color);
        self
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
    pub(crate) rows: Vec<core::ops::Range<usize>>,
    pub(crate) settings: Option<u32>,
}

impl RibbonGroup {
    /// A group whose tools go in columns of three; a large one takes the three.
    pub fn columns(id: &str, label: &str, icon: impl Into<ToolIcon>, tools: Vec<Tool>) -> RibbonGroup {
        RibbonGroup { id: id.into(), label: label.into(), icon: icon.into(), tools, rows: Vec::new(), settings: None }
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

    /// The button at its corner, which tells `Command(command)`.
    pub fn settings(mut self, command: u32) -> RibbonGroup {
        self.settings = Some(command);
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

/// One tab.
#[derive(Clone, Debug)]
pub struct RibbonTab {
    pub(crate) label: String,
    pub(crate) id: String,
    pub(crate) what: Opening,
    pub(crate) menu: Vec<MenuEntry>,
    pub(crate) over: OverBars,
}

impl RibbonTab {
    fn new(label: &str, what: Opening) -> RibbonTab {
        RibbonTab { label: label.into(), id: label.into(), what, menu: Vec::new(), over: OverBars::Menu }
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
