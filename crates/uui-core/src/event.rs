// SPDX-License-Identifier: MPL-2.0

//! Input, component events and accessibility data.

use alloc::string::String;
use alloc::vec::Vec;

use crate::{NodeId, Rect};

/// Keys with a meaning of their own; characters come as [`Event::Text`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Key {
    Enter,
    Space,
    Escape,
    Tab,
    /// What a widget gets as `Left` goes towards the start of the window, and as `Right`
    /// towards its end: from right to left the tree changes the two over. Only a text turns
    /// them back, when its direction is not that of the window.
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    Backspace,
    Delete,
    /// A letter pressed with Ctrl, Alt or Cmd, in lower case.
    Letter(char),
    /// F1 to F12.
    Function(u8),
}

/// Modifier keys held down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub struct Mods {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    /// Cmd or the Windows key.
    pub meta: bool,
}

/// Pointer buttons.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Button {
    /// The main one.
    #[default]
    Main,
    /// The one that opens a context menu.
    Secondary,
}

/// Shape of the pointer.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Cursor {
    #[default]
    Arrow,
    Hand,
    Text,
    SizeHorizontal,
    SizeVertical,
    /// Top left to bottom right.
    SizeDown,
    /// Bottom left to top right.
    SizeUp,
    /// Four ways: over something that can be carried.
    Move,
}

/// What a widget receives. Positions are in window pixels, from the side the window
/// reads from: in one from right to left, x grows to the left.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Button down; `count` is 2 in a double click. The widget that handles it
    /// captures the pointer until the button is up.
    Down {
        /// Horizontal position.
        x: i32,
        /// Vertical position.
        y: i32,
        /// Clicks in a row.
        count: u8,
        /// Which button.
        button: Button,
        /// Modifier keys.
        mods: Mods,
    },
    /// The pointer moved over the widget, or anywhere while it is captured.
    Move {
        /// Horizontal position.
        x: i32,
        /// Vertical position.
        y: i32,
    },
    /// Button up after a captured press. When the press ends in another way (a
    /// layer opened, the widget was disabled), it comes with a point outside of
    /// everything: let go without acting.
    Up {
        /// Horizontal position.
        x: i32,
        /// Vertical position.
        y: i32,
        /// Still over the widget.
        inside: bool,
    },
    /// The pointer left the widget.
    Leave,
    /// Wheel, in pixels; positive scrolls down.
    Wheel(i32),
    /// Key down.
    Key(Key, Mods),
    /// A typed character.
    Text(char),
    /// Focus gained or lost.
    Focus(bool),
    /// The time asked with `EventCx::wake_at` has come.
    Tick,
    /// The time asked with `EventCx::repeat_at` has come, and the press still holds; with where the pointer is.
    Repeat {
        /// Horizontal position.
        x: i32,
        /// Vertical position.
        y: i32,
    },
    /// Bring this rectangle into view; only scrolling widgets use it.
    Reveal(Rect),
    /// Assistive technology activated an item of `Widget::access_items`.
    Item(usize),
    /// Assistive technology asks for something else, of the component (`None`)
    /// or of one of its items. A component answers true only to what it did;
    /// see [`crate::Ui::access_do`] for what the tree does by itself.
    Access(Option<usize>, AccessAction),
    /// Something happened in a layer this widget opened; `Action::Dismiss`
    /// when it was closed from outside.
    Layer(Action),
}

/// What happened in a component.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Pressed, by mouse or keyboard.
    Click,
    /// Turned on or off.
    Toggle(bool),
    /// New numeric value.
    Value(i32),
    /// Item chosen, by index.
    Select(usize),
    /// Text changed; read it from the widget.
    Edit,
    /// Expanded or collapsed.
    Open(bool),
    /// A command of a menu or a tool bar, by the number the app gave.
    Command(u32),
    /// Closed without a choice.
    Dismiss,
    /// The user carried an item to another place; read from and to where from the widget.
    Moved,
    /// Two clicks on an item, by index, where that is not to choose it: the app may let it be renamed.
    DoubleClick(usize),
    /// The menu of an item is asked for, with the secondary button or the keyboard.
    Menu {
        /// The item, by index; `None` where there is none.
        item: Option<usize>,
        /// Where to open it, as [`crate::Ui::rect`] tells places.
        x: i32,
        /// The same, from the top.
        y: i32,
    },
}

/// An [`Action`] and the component it came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiEvent {
    /// The component.
    pub source: NodeId,
    /// What happened.
    pub action: Action,
}

/// Accessibility role.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum Role {
    /// Not exposed; its children are.
    #[default]
    None,
    Text,
    Heading,
    Button,
    CheckBox,
    Radio,
    Switch,
    Slider,
    Progress,
    TextField,
    SearchField,
    ComboBox,
    List,
    ListItem,
    Tree,
    TreeItem,
    TabList,
    Tab,
    TabPanel,
    MenuBar,
    Menu,
    MenuItem,
    Dialog,
    Tooltip,
    Status,
    Navigation,
    ToolBar,
    Table,
    Grid,
    Group,
    Separator,
    Image,
    /// A row of a [`Role::Table`] or [`Role::Grid`]; its cells come after it,
    /// one level deeper.
    Row,
    Cell,
    ColumnHeader,
    /// A number typed or stepped.
    SpinButton,
    Link,
    /// A message that appeared by itself and has to be told at once.
    Alert,
    /// A window with a title bar.
    Window,
}

/// What opens from a component.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Popup {
    /// A menu.
    Menu,
    /// A list of values.
    List,
    /// A dialog, or something as rich, such as a calendar.
    Dialog,
}

/// How a change of a component that does not have the focus is told.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Live {
    /// When the user is idle.
    Polite,
    /// At once.
    Assertive,
}

/// What assistive technology asks of a component, besides pressing it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AccessAction {
    /// Take the keyboard focus; of an item, become the current one without
    /// being chosen, where the component can tell the two apart.
    Focus,
    /// Press it, or choose the item: what a click does.
    Activate,
    /// One step up.
    Increase,
    /// One step down.
    Decrease,
    /// A new number, in the units of [`Access::range`].
    SetValue(i32),
    /// Caret and selection of a text: the anchor and the caret, as byte
    /// positions in [`Access::value`].
    Select(usize, usize),
    /// Open it: a list, a menu, a branch, a section.
    Expand,
    /// Close it.
    Collapse,
    /// Scroll until it is seen.
    Reveal,
}

/// Text of a field as it is on the screen, for a screen reader to follow the
/// caret. Positions are bytes of [`Access::value`], which for a password is the
/// string of bullets.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccessText {
    /// Where the selection began; the same as the caret when there is none.
    pub anchor: usize,
    /// The caret.
    pub caret: usize,
    /// Where the caret is drawn, across. Where text of two directions meets it may be away from the edge of its byte.
    pub x: i32,
    /// The lines as wrapped; at least one.
    pub lines: Vec<AccessLine>,
}

/// A line of an [`AccessText`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccessLine {
    /// First byte.
    pub start: usize,
    /// One after the last, a line break included.
    pub end: usize,
    /// Its rectangle; it may be scrolled out of the field.
    pub rect: Rect,
    /// The place of the caret before each character and, last, after the last
    /// one. From left to right they are the left edge of each and the right edge of the last.
    pub edges: Vec<i32>,
    /// It is written from right to left.
    pub rtl: bool,
    /// Left and right of each character, those of one cluster the same; empty when they
    /// are between the edges, one after the other.
    pub cells: Vec<[i32; 2]>,
}

impl AccessLine {
    /// Left and right of the character `n` of the line. After the last one both are the place of the caret there.
    pub fn cell(&self, n: usize) -> (i32, i32) {
        if let Some(c) = self.cells.get(n) {
            return (c[0], c[1]);
        }
        let edge = |n| self.edges.get(n).or(self.edges.last()).copied().unwrap_or(self.rect[0]);
        let (a, b) = (edge(n), edge(n + 1));
        (a.min(b), a.max(b))
    }
}

/// State of a check box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Checked {
    /// Off.
    #[default]
    Off,
    /// On.
    On,
    /// Partly on.
    Mixed,
}

impl From<bool> for Checked {
    fn from(on: bool) -> Checked {
        if on { Checked::On } else { Checked::Off }
    }
}

/// An item a component paints by itself (a row, a tab, a menu item).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessItem {
    /// Its index, as in [`Access::active_item`] and [`Event::Item`].
    pub index: usize,
    /// Its rectangle.
    pub rect: Rect,
    /// Levels below the first items of the component: 0, or 1 for the cells of
    /// the row before them.
    pub depth: usize,
    /// Its data.
    pub access: Access,
}

/// A line of the accessibility tree, in reading order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessNode {
    /// The component.
    pub id: NodeId,
    /// The item of the component, or `None` for the component itself.
    pub item: Option<usize>,
    /// Depth among the exposed nodes.
    pub depth: usize,
    /// Its rectangle.
    pub rect: Rect,
    /// It has the focus, or holds the keyboard as a layer with nothing to focus.
    pub focused: bool,
    /// Its data.
    pub access: Access,
}

/// What a widget tells assistive technology.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Access {
    /// Role.
    pub role: Role,
    /// Name.
    pub name: String,
    /// Current value, as text.
    pub value: Option<String>,
    /// Current, smallest and largest number, in a component with a range.
    pub range: Option<(i32, i32, i32)>,
    /// State of a box or a switch; `None` when it cannot be checked.
    pub checked: Option<Checked>,
    /// Chosen among its siblings; `None` when it cannot be chosen.
    pub selected: Option<bool>,
    /// Disabled; the tree fills it for whole components.
    pub disabled: bool,
    /// Index of the item with the focus, in a component with items.
    pub active_item: Option<usize>,
    /// Position, from 1, and total, when not every item is exposed.
    pub position: Option<(u32, u32)>,
    /// Expanded, collapsed, or `None` when it cannot expand.
    pub expanded: Option<bool>,
    /// What the name does not say: the helper text, the message of a dialog, the
    /// reason of an error.
    pub description: String,
    /// The value is not accepted; [`Access::description`] says why.
    pub invalid: bool,
    /// It has to be filled.
    pub required: bool,
    /// It can be read and copied, not changed.
    pub read_only: bool,
    /// A text with several lines.
    pub multiline: bool,
    /// A text that is not shown.
    pub password: bool,
    /// Text shown while it is empty.
    pub placeholder: String,
    /// Level in a tree, from 1; of a heading, 1 to 6.
    pub level: Option<u32>,
    /// What opens from it.
    pub popup: Option<Popup>,
    /// The keys that activate it, as shown: `Ctrl+S`.
    pub shortcut: String,
    /// Several of its items can be chosen at once.
    pub multiselect: bool,
    /// Its items, or its range, go from top to bottom.
    pub vertical: Option<bool>,
    /// Direction of the order of a column: ascending or not.
    pub sorted: Option<bool>,
    /// Row and column of a cell, from 1; of a table, how many there are. Row 0
    /// is the header.
    pub cell: Option<(u32, u32)>,
    /// Its changes are told.
    pub live: Option<Live>,
    /// It is the current page or level among its siblings.
    pub current: bool,
    /// It keeps everything outside it from being used.
    pub modal: bool,
}

impl Access {
    /// A role and a name.
    pub fn new(role: Role, name: &str) -> Access {
        Access { role, name: name.into(), ..Access::default() }
    }
}
