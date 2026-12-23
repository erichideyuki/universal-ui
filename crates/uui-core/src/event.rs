// SPDX-License-Identifier: MPL-2.0

//! Input, component events and accessibility data.

use alloc::string::String;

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
}

/// What a widget receives. Positions are in window pixels.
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
    /// Bring this rectangle into view; only scrolling widgets use it.
    Reveal(Rect),
    /// Assistive technology activated an item of `Widget::access_items`.
    Item(usize),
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
    /// It has the focus.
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
}

impl Access {
    /// A role and a name.
    pub fn new(role: Role, name: &str) -> Access {
        Access { role, name: name.into(), ..Access::default() }
    }
}
