// SPDX-License-Identifier: MPL-2.0

//! What a theme answers to the common components, beyond the chrome a
//! personality asks for: extra parts, text styles, measures, semantic colours
//! and the shape of the window caption.

use uui_scene::shape::{Corners, mix};

use alloc::vec::Vec;

use crate::token::listed;
use crate::{Animation, CaptionButton, Change, ColorRef, Corner, Distance, Drawn, Effect, Fade, Glass, Label, Moving, Move, Part, Passage, Rect, Rgb, Scale, State, Target, Theme, Token, Tuning, Value, rgb};

/// `n / d` of a measure, rounded.
const fn part_in(v: i32, n: i32, d: i32) -> i32 {
    (v * n + d / 2) / d
}

/// Emphasis of a button (`docs/temas.md` §3.2). Only [`ButtonKind::Standard`] is
/// the button of the system; the others are of Material, in the colours of each
/// theme.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    /// The ordinary button of the theme: in a system theme, the push button of
    /// that system. Material has none, and draws the outlined one.
    #[default]
    Standard,
    /// The main action, filled with the accent. Flat.
    Filled,
    /// Secondary, filled with a soft colour. Flat.
    Tonal,
    /// A line around. Flat.
    Outlined,
    /// No container at rest.
    Text,
    /// Light, with the relief or the shadow of the theme and a label in the accent.
    Elevated,
}

/// Emphasis of an icon button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconButtonKind {
    /// No container at rest: the tool-bar button of system themes.
    #[default]
    Standard,
    /// Filled with the accent.
    Filled,
    /// Filled with a soft colour.
    Tonal,
    /// With an outline.
    Outlined,
}

impl IconButtonKind {
    /// The button with text that looks like it. The standard one is that of
    /// text, with the same answer to the pointer and to a press.
    pub const fn button(self) -> ButtonKind {
        match self {
            IconButtonKind::Standard => ButtonKind::Text,
            IconButtonKind::Filled => ButtonKind::Filled,
            IconButtonKind::Tonal => ButtonKind::Tonal,
            IconButtonKind::Outlined => ButtonKind::Outlined,
        }
    }
}

/// How many colours the screen can show, as far as a theme asks: one that was made
/// for few has others there, which the screen has.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ScreenColors {
    /// Thousands or more.
    #[default]
    Many,
    /// 256: the twenty of the system, and those of [`Style::palette`].
    C256,
    /// The sixteen of the system.
    C16,
}

/// Size of a button, by the names Material publishes. A button that was given
/// none has the one the theme takes as its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonSize {
    /// Extra small.
    XSmall,
    /// Small: the size of the ordinary button of a system theme.
    Small,
    /// Medium.
    Medium,
    /// Large.
    Large,
    /// Extra large.
    XLarge,
}

impl ButtonSize {
    /// Every one, the smallest first.
    pub const ALL: [ButtonSize; 5] = [ButtonSize::XSmall, ButtonSize::Small, ButtonSize::Medium, ButtonSize::Large, ButtonSize::XLarge];
}

/// Width of an icon button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconButtonWidth {
    /// Narrower than it is high.
    Narrow,
    /// The width of the theme, usually square.
    #[default]
    Default,
    /// Wider than it is high.
    Wide,
}

/// What a button has besides its emphasis. A theme without it draws the
/// ordinary button in the same rectangle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ButtonForm {
    /// The size it was given; the corners and the outline go with it.
    pub size: Option<ButtonSize>,
    /// Square with rounded corners, where the theme has round buttons.
    pub square: bool,
    /// It stays on or off, so its two states have to be told apart.
    pub toggle: bool,
}

/// Measures of a button of some size, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonMeasures {
    /// Height.
    pub height: i32,
    /// Space on each side of the contents.
    pub pad: i32,
    /// Side of the icon.
    pub icon: i32,
    /// Space between the icon and the label.
    pub gap: i32,
    /// Role of the label.
    pub text: TextRole,
}

/// Measures of an icon button of some size, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IconButtonMeasures {
    /// Height.
    pub height: i32,
    /// Width.
    pub width: i32,
    /// Side of the icon.
    pub icon: i32,
}

/// What the buttons that touch are together.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Joint {
    /// Choices, in a connected group.
    Group,
    /// A button and the one that opens the menu of more like it; `OPEN` marks
    /// the second one while the menu is there.
    Split,
}

/// Measures of a group of buttons of some size, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupMeasures {
    /// Space between two buttons.
    pub gap: i32,
    /// How much wider a button gets under a press, in thousandths; those beside
    /// it make the room.
    pub grow: i32,
}

/// Measures of a split button of some size, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitMeasures {
    /// Space before and after what is in the first button.
    pub lead: [i32; 2],
    /// Space between the two.
    pub gap: i32,
    /// Space on each side of the mark in the second one.
    pub pad: i32,
    /// Side of the mark.
    pub mark: i32,
    /// How far the mark is from the middle, towards the first button, while the menu is closed.
    pub off: i32,
}

/// The line between the two parts of a split button that is one button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SplitLine {
    /// Its colour.
    pub color: Rgb,
    /// Its opacity.
    pub alpha: u8,
    /// How far its ends are from the edges of the button, in logical pixels.
    pub inset: i32,
    /// The mark of the menu, when it has not the colour of the label.
    pub mark: Option<Rgb>,
}

/// Colours of a floating action button, by the names Material publishes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FabKind {
    /// The quiet version of the main colour.
    #[default]
    PrimaryContainer,
    /// The quiet version of the second one.
    SecondaryContainer,
    /// The quiet version of the third one.
    TertiaryContainer,
    /// The main colour.
    Primary,
    /// The second one.
    Secondary,
    /// The third one.
    Tertiary,
}

/// Size of a floating action button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FabSize {
    /// The usual one.
    #[default]
    Regular,
    /// Medium.
    Medium,
    /// Large.
    Large,
}

/// Measures of a floating action button of some size, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FabMeasures {
    /// Its height, and its width without a label.
    pub side: i32,
    /// Side of the icon.
    pub icon: i32,
    /// Space on each side of the contents of one with a label.
    pub pad: i32,
    /// Space between the icon and the label.
    pub gap: i32,
    /// Role of the label.
    pub text: TextRole,
}

/// Measures of the actions that a floating action button opens over it, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FabMenuMeasures {
    /// Side of the button that closes them.
    pub close: i32,
    /// Side of its icon.
    pub close_icon: i32,
    /// Space between it and the last action.
    pub space: i32,
    /// Height of an action.
    pub item: i32,
    /// Space between two.
    pub gap: i32,
    /// Space on each side of what is in one.
    pub pad: i32,
    /// Side of its icon.
    pub icon: i32,
    /// Space between the icon and the label.
    pub icon_gap: i32,
    /// Role of the label.
    pub text: TextRole,
}

/// Where a row of a list is, and how the list keeps its rows apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowForm {
    /// The first and the last one have the corners of the list.
    pub place: Place,
    /// Each row has a surface of its own, with a space after it.
    pub segmented: bool,
}

/// Measures of what is in a row of a list, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowMeasures {
    /// Side of an icon.
    pub icon: i32,
    /// Side of the picture of a person.
    pub picture: i32,
    /// Space between what is in the row.
    pub gap: i32,
    /// Space between two rows with surfaces of their own; `None` in a theme without them, which has lines.
    pub apart: Option<i32>,
    /// A line between rows starts and ends at this space from the sides; `None` starts it with the text.
    pub line: Option<i32>,
}

/// What a chip has besides its text. A theme without it draws the ordinary chip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChipForm {
    /// Raised by a shadow, in the place of the outline.
    pub elevated: bool,
    /// It stands for a person, with a picture or initials at the start.
    pub person: bool,
    /// It stays chosen or not.
    pub toggle: bool,
}

/// Measures of a chip, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChipMeasures {
    /// Height.
    pub height: i32,
    /// Space beside the text of a filter or an action.
    pub pad: i32,
    /// Space beside the text of an entered value.
    pub pad_input: i32,
    /// Space beside an icon.
    pub pad_icon: i32,
    /// Space before a picture.
    pub pad_picture: i32,
    /// Space between two of the things in it.
    pub gap: i32,
    /// Side of an icon.
    pub icon: i32,
    /// Side of a picture.
    pub picture: i32,
}

/// Look of a text field.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldKind {
    /// Filled container (Material).
    Filled,
    /// Outline; the field of system themes.
    #[default]
    Outlined,
    /// Search field.
    Search,
}

/// Look of a card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardKind {
    /// Told by its colour, apart from the window and from the contents. A group of settings on a screen is a group box, and not this.
    #[default]
    Filled,
    /// Surface with a shadow.
    Elevated,
    /// Surface with an outline.
    Outlined,
    /// The card behind a pane of the screen, over [`ColorRole::Backdrop`]: each
    /// theme sets it apart in its own way.
    Pane,
}

/// Place of a segment, a caption button or a column header among its
/// neighbours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Alone.
    Only,
    /// First of the row.
    First,
    /// Between two others.
    Middle,
    /// Last of the row.
    Last,
}

impl Place {
    /// Place of item `i` of `n`.
    pub const fn of(i: usize, n: usize) -> Place {
        match (i, n) {
            (_, 0 | 1) => Place::Only,
            (0, _) => Place::First,
            (i, n) if i + 1 == n => Place::Last,
            _ => Place::Middle,
        }
    }

    /// Whether nothing comes after it in the row.
    pub const fn is_last(self) -> bool {
        matches!(self, Place::Only | Place::Last)
    }

    /// The same for a member of a joined column when `column`: a half of a split tool may be over the other.
    pub const fn joined(self, radius: i32, column: bool) -> Corners {
        match (self, column) {
            (Place::First, true) => Corners::top(radius),
            (Place::Last, true) => Corners::bottom(radius),
            _ => self.corners(radius),
        }
    }

    /// Rounds only the outer corners of a member of a joined row.
    pub const fn corners(self, radius: i32) -> Corners {
        match self {
            Place::Only => Corners::all(radius),
            Place::First => Corners::left(radius),
            Place::Middle => Corners::NONE,
            Place::Last => Corners::right(radius),
        }
    }
}

/// Parts of the common components. Values are in thousandths. What is
/// busy gets the time, and the theme says how it moves ([`turn`]).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Common {
    /// A part of a menu in the baseline look ([`Style::baseline_menu`]).
    BaselineMenu(MenuPart),
    /// Button container.
    Button(ButtonKind),
    /// Icon button container.
    IconButton(IconButtonKind),
    /// Button container with a [`ButtonForm`]. Without a drawing of its own it is
    /// the [`Common::Button`].
    FormedButton(ButtonKind, ButtonForm),
    /// The same for an icon button.
    FormedIconButton(IconButtonKind, ButtonForm),
    /// One of the buttons that touch. Without a drawing of its own it is the
    /// [`Common::Segment`] of a group, and the [`Common::Button`] of a split one.
    JoinedButton {
        /// The emphasis of all of them.
        kind: ButtonKind,
        /// The size and the shape of all of them.
        form: ButtonForm,
        /// Where it is.
        place: Place,
        /// What they are together.
        joint: Joint,
    },
    /// Floating action button container.
    Fab,
    /// The same of other colours or another size. Without a drawing of its own it is the [`Common::Fab`].
    FormedFab(FabKind, FabSize),
    /// The button that closes the actions of a floating one ([`Style::fab_menu`]).
    FabMenuClose(FabKind),
    /// One of those actions.
    FabMenuItem(FabKind),
    /// Background behind a group of tool-bar buttons.
    ToolGroup,
    /// The whole switch; `position` is where the thumb is, 0 off to 1000 on.
    Switch {
        /// Thumb position.
        position: u16,
    },
    /// The whole track of a horizontal slider, filled up to `value`.
    SliderTrack {
        /// Filled part.
        value: u16,
    },
    /// Slider thumb.
    SliderThumb,
    /// Progress bar, track and filled part.
    Progress {
        /// Filled part.
        value: u16,
    },
    /// Progress bar with no known end.
    ProgressBusy {
        /// The time, in milliseconds.
        clock: u32,
    },
    /// Circular progress.
    ProgressRing {
        /// Filled part.
        value: u16,
    },
    /// Circular progress with no known end.
    ProgressRingBusy {
        /// The time, in milliseconds.
        clock: u32,
    },
    /// The done part of a bar as a wave, which moves; the rest of the bar as
    /// in [`Common::Progress`], which is what a theme without waves draws.
    ProgressWave {
        /// Filled part.
        value: u16,
        /// How much of a wave it is: 0 is a straight line.
        swing: u16,
        /// The time, in milliseconds.
        clock: u32,
    },
    /// The same around a ring.
    ProgressRingWave {
        /// Filled part.
        value: u16,
        /// How much of a wave it is.
        swing: u16,
        /// The time, in milliseconds.
        clock: u32,
    },
    /// The mark of a short wait: a shape that turns into others. Without a
    /// drawing of its own it is the busy ring.
    LoadingBusy {
        /// On a container of its own.
        contained: bool,
        /// The time, in milliseconds.
        clock: u32,
    },
    /// The same with a value: how far a pull to refresh has gone.
    Loading {
        /// On a container of its own.
        contained: bool,
        /// How far.
        value: u16,
    },
    /// One of the two buttons that step a number, one above the other inside a
    /// field. A theme that draws it draws its arrow too, as in the drop button;
    /// without a drawing of its own it is a standard icon button.
    SpinButton {
        /// The upper one, which adds.
        up: bool,
    },
    /// Container of a text field, border included.
    Field {
        /// Its look.
        kind: FieldKind,
        /// Start and width, from the start of the rectangle, of the gap a label
        /// opens in the top border. Themes with the label above ignore it.
        notch: Option<(i16, i16)>,
    },
    /// Everything of a window that is not the client area, behind the title:
    /// border, title band and corners. The rectangle is the whole window.
    WindowBack {
        /// Height of the title band below the border.
        caption: i32,
        /// Thickness of the border; 0 when maximized.
        border: i32,
    },
    /// Background and border behind the group of caption buttons.
    CaptionGroup,
    /// A caption button and its place in the group.
    CaptionButton(CaptionButton, Place),
    /// Background behind a row of tabs.
    TabStrip,
    /// The closed face of a drop-down list whose text cannot be edited. A theme
    /// that draws it paints it as a button, and gets its states: `FOCUSED` only
    /// when the focus is to be shown, `PUSHED`, and `OPEN` with the list open.
    /// Without a drawing of its own it is the [`Common::Field`].
    Select {
        /// Look of the field in its place.
        kind: FieldKind,
        /// As in [`Common::Field`].
        notch: Option<(i16, i16)>,
    },
    /// The box of a combo box or of a date, whose text can be edited. Without a drawing of
    /// its own it is the [`Common::Field`].
    Combo {
        /// Look of the field in its place.
        kind: FieldKind,
        /// As in [`Common::Field`].
        notch: Option<(i16, i16)>,
    },
    /// Background and border of a list, a tree or a table; the rows go inside
    /// the border. Without a drawing of its own it is an outlined field.
    ListFrame,
    /// One tab; `SELECTED` marks the current one, and `AFTER_SELECTED` the one
    /// that comes after it.
    Tab(Place),
    /// The panel below the tabs.
    TabPanel,
    /// Background behind a row of segments.
    SegmentTrack,
    /// One segment; `SELECTED` marks the chosen one, and `AFTER_SELECTED` the
    /// one that comes after it.
    Segment(Place),
    /// Chip; `CHECKED` marks a chosen filter.
    Chip,
    /// The same with a [`ChipForm`]. Without a drawing of its own it is the [`Common::Chip`].
    FormedChip(ChipForm),
    /// The round surface behind the initials of a person. Without a drawing of its own it is a tonal icon button.
    Avatar,
    /// Badge; without text it is a dot.
    Badge,
    /// Card; `NESTED` when it stands on another.
    Card(CardKind),
    /// List row; `SELECTED` marks the chosen one.
    ListRow,
    /// The same with a [`RowForm`]. Without a drawing of its own it is the [`Common::ListRow`].
    FormedRow(RowForm),
    /// Line between two rows of a list. Without a drawing of its own it is the [`Common::Divider`].
    RowDivider,
    /// A row of the data grid, or of a list with more than one line of text. Without a drawing of its own it is the [`Common::ListRow`].
    GridRow,
    /// The header of a column of the data grid. Without a drawing of its own it is the [`Common::ColumnHeader`].
    GridHeader(Place),
    /// Column header cell. One with nothing after it ([`Place::is_last`]) has
    /// no divider at its end; a raised one keeps its bevel.
    ColumnHeader(Place),
    /// Separator line between contents.
    Divider,
    /// Tool-bar or app-bar band.
    ToolBar,
    /// Status bar band.
    StatusBar,
    /// Side bar or navigation rail background.
    SideBar,
    /// Item of a side bar, in a row; `SELECTED` marks the current one.
    SideItem,
    /// Item of a rail, icon above the label.
    RailItem,
    /// Navigation bar at the bottom of small screens.
    NavigationBar,
    /// Item of a navigation bar.
    NavigationItem,
    /// Tooltip box.
    Tooltip,
    /// Dialog surface, without a window frame.
    Dialog {
        /// Height of the strip of the buttons, from the bottom and in display
        /// pixels: one row of them, or as many as there are below each other. 0
        /// when there is none.
        foot: i32,
    },
    /// Snackbar surface.
    Snackbar,
    /// Dims what is behind a modal layer.
    Scrim,
    /// Header of an expansion panel; `OPEN` when expanded, and `MIXED` too while
    /// the body is on its way and high enough to have the corners of the foot in it.
    ExpanderHeader,
    /// Body of an expansion panel.
    ExpanderBody,
    /// Expand mark of a tree node; `OPEN` when expanded.
    TreeToggle,
    /// Day of a calendar; `SELECTED` the chosen one, `DEFAULT` today.
    CalendarDay,
    /// Side pane with collapsible groups (XP-like).
    TaskPane,
    /// Header of a task pane group.
    TaskPaneHeader,
    /// Body of a task pane group.
    TaskPaneBody,
    /// Round back or forward button (7-like).
    NavButton,
    /// Address field made of segments (7-like).
    Breadcrumb,
    /// Segment of an address field.
    BreadcrumbSegment,
    /// Command band above the contents (7-like).
    CommandBar,
    /// Title of a menu in the menu bar; `OPEN` while its menu is open.
    MenuTitle,
    /// The list that drops from a select or a combo box.
    PopupList,
    /// The surface of the groups of a ribbon. The chosen [`Common::Tab`] stands on its first line, in the same colour.
    Ribbon {
        /// It is over the document, and casts a shadow.
        over: bool,
    },
    /// A tool of a ribbon or of a movable toolbar, or a half of a split one: only the outer corners are round.
    /// [`State::HOT`], [`State::PUSHED`], [`State::OPEN`] and [`State::CHECKED`].
    Tool {
        /// Which half it is.
        place: Place,
        /// The halves are one over the other.
        column: bool,
    },
    /// The closed box of a list in a toolbar, with its arrow. The text goes in [`Style::content`].
    ToolBox,
    /// Between tools, across its longer side.
    ToolSeparator,
    /// What a toolbar is moved by, along its longer side.
    ToolHandle,
    /// Behind the toolbars of a side of the window.
    ToolDock {
        /// The side.
        side: DockSide,
    },
    /// A toolbar in its row.
    MovableBar {
        /// A locked row, which is one bar, or the bar of menus over the toolbars.
        whole: bool,
    },
    /// The window of a loose toolbar.
    LooseBar {
        /// Height of its title, in display pixels.
        title: i32,
    },
    /// The button that hides a loose toolbar, with its cross.
    LooseClose,
    /// The frame of the tiles of a gallery.
    Gallery {
        /// Opened over itself.
        open: bool,
    },
    /// A tile. What the app draws in it is on a light page in every scheme. [`State::HOT`] and [`State::SELECTED`].
    GalleryTile,
    /// The mark of the chosen item as a thing of its own; the rectangle is that of
    /// the item. It is asked only of a theme that says so in [`Style::slides`].
    Mark(Mark),
}

impl Common {
    /// Only a few themes have it; the others leave it to the [`nearest`] part.
    pub const fn is_rare(self) -> bool {
        matches!(self, Common::BaselineMenu(_) | Common::FormedButton(..) | Common::FormedIconButton(..) | Common::FormedFab(..) | Common::JoinedButton { .. } | Common::FabMenuClose(_) | Common::FabMenuItem(_) | Common::FormedChip(_) | Common::Avatar | Common::FormedRow(_) | Common::GridRow | Common::GridHeader(_) | Common::RowDivider | Common::ProgressWave { .. } | Common::ProgressRingWave { .. } | Common::Loading { .. } | Common::LoadingBusy { .. })
    }
}

/// A side of a window that has toolbars. `Start` is where the window reads from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum DockSide {
    Top,
    Bottom,
    Start,
    End,
}

impl DockSide {
    /// Every one of them.
    pub const ALL: [DockSide; 4] = [DockSide::Top, DockSide::Bottom, DockSide::Start, DockSide::End];

    /// Its toolbars go from top to bottom.
    pub const fn is_vertical(self) -> bool {
        matches!(self, DockSide::Start | DockSide::End)
    }
}

/// How the tabs of a ribbon stand over the surface of its groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RibbonTabs {
    /// The tabs of the theme over a line, which the chosen one covers: it is one surface with the groups.
    Joined,
    /// The tabs of the theme alone over the window, without a line.
    Alone,
    /// Segments as wide as their texts, alone over the window: the chosen one has the font of [`TextRole::Strong`] and a
    /// mark, [`Mark::RibbonTab`] where the theme slides it, or else that of a segment.
    Marked,
}

/// How the groups of a tab take the place of those of another in a ribbon, where the theme moves them: [`Animation::Selection`]
/// of [`Common::Ribbon`], on for those that come and off for those that go. The groups that come begin on the side of the new tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabTurn {
    /// How far those that go move.
    pub go: Distance,
    /// How far from their place those that come begin. They are not seen before they move.
    pub come: Distance,
    /// The ones fade out and the others in.
    pub fades: bool,
    /// Those of the tab that is further on are in front, and hide the others: they come over them, and uncover them as they
    /// go. Then `come` and the movement that is on are of those in front, and `go` and the other of those behind, both ways.
    pub covers: bool,
}

impl TabTurn {
    /// They are where they are.
    pub const NONE: TabTurn = TabTurn { go: Distance::Px(0), come: Distance::Px(0), fades: false, covers: false };
}

/// Measures of the ribbon and of the movable toolbars that no token has (`docs/ribbon.md` §3), in logical pixels. Four
/// sides are start, top, end and bottom; those of a toolbar at a side are turned: its start is its top.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolShape {
    /// How the tabs stand over the surface of the groups.
    pub tabs: RibbonTabs,
    /// Height of the row of the tabs, and of the menus over the toolbars; with 0 it is that of the tabs, and that of a
    /// menu bar, of the theme.
    pub tabs_height: i32,
    /// Space inside a toolbar, border included.
    pub bar_pad: [i32; 4],
    /// Space around the toolbars of a side.
    pub dock_pad: [i32; 4],
    /// Space between two toolbars of a row, and between two rows.
    pub bar_gap: i32,
    /// Space between two tools.
    pub gap: i32,
    /// Thickness and length of the handle, and the space after it.
    pub handle: [i32; 3],
    /// Width of what a separator takes, and its length.
    pub separator: [i32; 2],
    /// Width of the half of a split tool that has the arrow; its height, when the halves are one over the other.
    pub arrow: i32,
    /// Space after a box with a list, inside what it takes.
    pub box_end: i32,
    /// Space around the surface of a ribbon.
    pub panel_margin: [i32; 4],
    /// How the groups change when another tab is chosen.
    pub turn: TabTurn,
    /// Space inside it.
    pub panel_pad: [i32; 4],
    /// Space on each side of a group.
    pub group_pad: i32,
    /// Border of a loose toolbar.
    pub loose_border: i32,
    /// Space around the tools of a loose toolbar, inside its border and below its title.
    pub loose_pad: [i32; 4],
    /// Width and height of the button of its title.
    pub loose_close: [i32; 2],
    /// Space before its title and after that button, clear of its corners where they are round.
    pub loose_ends: i32,
    /// Space around the tiles of a gallery, and between them.
    pub gallery_pad: i32,
    /// A locked row goes from side to side.
    pub locked_fills: bool,
    /// The bar of menus over the toolbars is painted as a locked row.
    pub menus_in_bar: bool,
    /// The arrow of a tool that opens something is a small solid triangle, as in the boxes of the old systems.
    pub solid_arrow: bool,
    /// A group that opens from its button, or beside a menu, is on the surface of a menu, and not on that of the ribbon over the document.
    pub groups_in_menu: bool,
}

impl ToolShape {
    /// Starting point for a theme.
    pub const BASE: ToolShape = ToolShape {
        tabs: RibbonTabs::Joined,
        tabs_height: 0,
        bar_pad: [2; 4],
        dock_pad: [4, 2, 4, 2],
        bar_gap: 3,
        gap: 2,
        handle: [7, 16, 4],
        separator: [7, 18],
        arrow: 13,
        box_end: 0,
        panel_margin: [0; 4],
        turn: TabTurn::NONE,
        panel_pad: [4, 4, 4, 2],
        group_pad: 6,
        loose_border: 1,
        loose_pad: [3; 4],
        loose_close: [15, 14],
        loose_ends: 0,
        gallery_pad: 2,
        locked_fills: true,
        menus_in_bar: false,
        solid_arrow: false,
        groups_in_menu: false,
    };

    /// The same with its measures in display pixels.
    pub fn scaled(self, s: Scale) -> ToolShape {
        let of = |v: i32| s.px(v);
        ToolShape {
            tabs: self.tabs,
            tabs_height: of(self.tabs_height),
            bar_pad: self.bar_pad.map(of),
            dock_pad: self.dock_pad.map(of),
            bar_gap: of(self.bar_gap),
            gap: of(self.gap),
            handle: self.handle.map(of),
            separator: self.separator.map(of),
            arrow: of(self.arrow),
            box_end: of(self.box_end),
            panel_margin: self.panel_margin.map(of),
            turn: TabTurn { go: self.turn.go.scaled(s), come: self.turn.come.scaled(s), ..self.turn },
            panel_pad: self.panel_pad.map(of),
            group_pad: of(self.group_pad),
            loose_border: of(self.loose_border),
            loose_pad: self.loose_pad.map(of),
            loose_close: self.loose_close.map(of),
            loose_ends: of(self.loose_ends),
            gallery_pad: of(self.gallery_pad),
            locked_fills: self.locked_fills,
            menus_in_bar: self.menus_in_bar,
            solid_arrow: self.solid_arrow,
            groups_in_menu: self.groups_in_menu,
        }
    }
}

/// The inks of a drawing of the app in a tool. What is `None` is not drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DrawingInks {
    /// Its lines.
    pub line: Rgb,
    /// The lines that stand out.
    pub accent: Rgb,
    /// Surfaces that stand out.
    pub fill: Option<Rgb>,
    /// Paper: white, in the old systems.
    pub paper: Option<Rgb>,
    /// Something bright: yellow, in the old systems.
    pub bright: Option<Rgb>,
}

/// The parts of a menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(missing_docs)]
pub enum MenuPart {
    Popup,
    Item,
    Separator,
    Check,
    Arrow,
}

impl MenuPart {
    /// The same in the usual look.
    pub const fn usual(self) -> Part {
        match self {
            MenuPart::Popup => Part::MenuPopup,
            MenuPart::Item => Part::MenuItem,
            MenuPart::Separator => Part::MenuSeparator,
            MenuPart::Check => Part::MenuCheck,
            MenuPart::Arrow => Part::MenuArrow,
        }
    }
}

/// Measures of a menu, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuShape {
    /// Height of an entry.
    pub item: i32,
    /// Space above the first entry and below the last one.
    pub pad: i32,
    /// Space at the sides of the highlight.
    pub side: i32,
    /// Radius of the corners of the popup.
    pub corner: i32,
}

/// Whose chosen item a [`Common::Mark`] is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    /// A tab. It is painted after the tabs and their labels.
    Tab,
    /// A segment, or a tab in a theme with [`TabLayout::Segmented`]. It is painted after the
    /// track and before the segments.
    Segment,
    /// An item of an open side bar. It is painted after the items.
    Side,
    /// An item of a rail. It is painted after the items.
    Rail,
    /// An item of a navigation bar. It is painted after the items.
    Navigation,
    /// A tab of a ribbon whose tabs are [`RibbonTabs::Marked`]. It is painted after them, and its rectangle is the mark
    /// itself, of the size that [`Theme::preferred`] gives, and not the tab.
    RibbonTab,
}

impl Mark {
    /// Every one of them.
    pub const ALL: [Mark; 6] = [Mark::Tab, Mark::Segment, Mark::Side, Mark::Rail, Mark::Navigation, Mark::RibbonTab];
}

listed! {
    /// Role of a text, from which the theme picks the font.
    TextRole {
        /// Text of controls and rows.
        Body = "body",
        /// Body with emphasis.
        Strong = "strong",
        /// Label of buttons.
        Button = "button",
        /// Label of a medium button.
        ButtonMedium = "button-medium",
        /// Label of a medium floating action button.
        FabMedium = "fab-medium",
        /// Label of a large button.
        ButtonLarge = "button-large",
        /// Label of an extra large button.
        ButtonXLarge = "button-xlarge",
        /// Secondary text.
        Small = "small",
        /// Title of a pane, a dialog or a card.
        Title = "title",
        /// Large heading.
        Headline = "headline",
        /// Title of a window.
        Caption = "caption",
        /// Menu items.
        Menu = "menu",
        /// Label of a tab.
        Tab = "tab",
        /// Label of a segment.
        Segment = "segment",
        /// Text of a chip.
        Chip = "chip",
        /// First line of a row of a list.
        Row = "row",
        /// The same when it stands out.
        RowStrong = "row-strong",
        /// The other lines of a row.
        RowDetail = "row-detail",
        /// A few words over a row or at its end.
        RowNote = "row-note",
        /// Label below the icon in a rail or in a navigation bar.
        Navigation = "navigation",
    }
}

impl TextRole {
    /// The role this one takes its font from, with what the app changed in it,
    /// while the theme gives both the same.
    pub const fn parent(self) -> Option<TextRole> {
        match self {
            TextRole::Tab | TextRole::Segment | TextRole::ButtonMedium | TextRole::FabMedium | TextRole::ButtonLarge | TextRole::ButtonXLarge => Some(TextRole::Button),
            TextRole::Navigation | TextRole::RowDetail | TextRole::RowNote => Some(TextRole::Small),
            TextRole::Chip | TextRole::Row => Some(TextRole::Body),
            TextRole::RowStrong => Some(TextRole::Strong),
            _ => None,
        }
    }

    /// Its size where the theme has only that of its parent, as a fraction of it: the
    /// labels of the larger buttons keep the proportions of Material's.
    const fn grown(self) -> (i32, i32) {
        match self {
            TextRole::ButtonMedium => (16, 14),
            TextRole::FabMedium => (22, 14),
            TextRole::ButtonLarge => (24, 14),
            TextRole::ButtonXLarge => (32, 14),
            _ => (1, 1),
        }
    }
}

/// A font as the theme asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextStyle {
    /// Face names in order of preference; the host's sans serif comes after.
    pub faces: &'static [&'static str],
    /// Character height in logical pixels.
    pub size: i32,
    /// Weight, 1 to 1000.
    pub weight: u16,
    /// Distance between lines in logical pixels.
    pub line: i32,
    /// Glyphs with grey levels; false for the era look.
    pub smooth: bool,
}

listed! {
    #[non_exhaustive]
    /// Measures of the common components, in logical pixels.
    Size {
        /// Height of a button.
        Button = "button",
        /// Space on each side of a button's label.
        ButtonPad = "button-pad",
        /// Side of the icon in a button.
        ButtonIcon = "button-icon",
        /// Space between the icon of a button and its label.
        ButtonGap = "button-gap",
        /// Smallest width of a button.
        ButtonMin = "button-min",
        /// Side of an icon button.
        IconButton = "icon-button",
        /// Width of an icon button, when it is not square.
        IconButtonWidth = "icon-button-width",
        /// Side of the icon in an icon button.
        IconButtonIcon = "icon-button-icon",
        /// Side of the icon of an item of a navigation bar.
        NavigationIcon = "navigation-icon",
        /// Side of an icon.
        Icon = "icon",
        /// Side of a floating action button.
        Fab = "fab",
        /// Space on each side of the contents of a floating action button with a label.
        FabPad = "fab-pad",
        /// Space between the icon and the label of a floating action button.
        FabGap = "fab-gap",
        /// Height of a field, without a label above it.
        Field = "field",
        /// Height of a drop-down list.
        Select = "select",
        /// Space on each side of a field's text.
        FieldPad = "field-pad",
        /// Side of the box of a check box.
        Check = "check",
        /// Side of the circle of a radio button.
        Radio = "radio",
        /// Smallest height of the row of a check box, a radio button or a switch.
        CheckRow = "check-row",
        /// Space between the box of a check box or a radio button and its label.
        LabelGap = "label-gap",
        /// Width of a switch.
        SwitchWidth = "switch-width",
        /// Height of a switch.
        SwitchHeight = "switch-height",
        /// Diameter or width of a slider thumb.
        SliderThumb = "slider-thumb",
        /// Height of a slider thumb.
        SliderThumbHeight = "slider-thumb-height",
        /// Height of the area of a slider track.
        SliderTrack = "slider-track",
        /// Height of a progress bar.
        Progress = "progress",
        /// Side of a progress ring.
        ProgressRing = "progress-ring",
        /// Side of a loading indicator, with its container.
        Loading = "loading",
        /// Height of a tab.
        Tab = "tab",
        /// Space on each side of a tab's label.
        TabPad = "tab-pad",
        /// Height of a segment.
        Segment = "segment",
        /// Height of a chip.
        Chip = "chip",
        /// Height of a list row with one line.
        Row = "row",
        /// Height of a list row with two lines.
        Row2 = "row-2",
        /// Height of a list row with three lines.
        Row3 = "row-3",
        /// Height of a tree row.
        TreeRow = "tree-row",
        /// Height of a table row.
        TableRow = "table-row",
        /// Space between the highlight of a row and the sides of its list.
        ListInset = "list-inset",
        /// Space on each side of what is in a row of a list, a tree or a table,
        /// inside its highlight.
        RowPad = "row-pad",
        /// Height of a column header.
        ColumnHeader = "column-header",
        /// Height of a menu item.
        MenuItem = "menu-item",
        /// Height of a menu separator.
        MenuSeparator = "menu-separator",
        /// Space between the border of a menu and its items, above and below.
        MenuPad = "menu-pad",
        /// Space between the border of a menu and its items, at the sides; 0 when
        /// the highlight goes from edge to edge.
        MenuPadX = "menu-pad-x",
        /// Column before the label of a menu item (check mark, icon).
        MenuLead = "menu-lead",
        /// Height of a menu bar.
        MenuBar = "menu-bar",
        /// Height of a tool bar or app bar.
        ToolBar = "tool-bar",
        /// Space inside a group of tool-bar buttons.
        ToolGroupPad = "tool-group-pad",
        /// Space between two groups of tool-bar buttons; 0 when a line separates them.
        ToolGroupGap = "tool-group-gap",
        /// Height of a status bar.
        StatusBar = "status-bar",
        /// Height of a side-bar item.
        SideItem = "side-item",
        /// Height of the title of a section of a side bar.
        SideSection = "side-section",
        /// Space between the highlight of a side-bar item and the sides of the bar.
        SideInset = "side-inset",
        /// Indent of each level of a side bar or a tree.
        SideIndent = "side-indent",
        /// Height of a rail item.
        RailItem = "rail-item",
        /// Width of a rail.
        Rail = "rail",
        /// Width of an open side bar.
        SideBar = "side-bar",
        /// Height of a navigation bar.
        NavigationBar = "navigation-bar",
        /// Thickness of a scroll bar.
        ScrollBar = "scroll-bar",
        /// Height of the header of an expansion panel.
        ExpanderHeader = "expander-header",
        /// Space inside a card or a panel.
        CardPad = "card-pad",
        /// Space inside a dialog.
        DialogPad = "dialog-pad",
        /// Space between related controls.
        Gap = "gap",
        /// Space around the panes of a window and between its cards: the
        /// `scaffold-spacing` of `docs/scaffold.md` (P2).
        Spacing = "spacing",
        /// Height of a calendar day.
        CalendarDay = "calendar-day",
        /// Width of a calendar day, when it is not square.
        CalendarDayWidth = "calendar-day-width",
        /// Height of a tool of a ribbon or of a movable toolbar.
        Tool = "tool",
        /// Width of a tool with an icon alone, when it is not square.
        ToolWidth = "tool-width",
        /// Side of the icon of a tool.
        ToolIcon = "tool-icon",
        /// Side of the icon of a large tool.
        ToolIconLarge = "tool-icon-large",
        /// Height of the names of the groups of a ribbon.
        RibbonTitle = "ribbon-title",
        /// Height of the title of a loose toolbar.
        LooseTitle = "loose-title",
    }
}

impl Size {
    /// The measure to use when a theme has none of its own for this one;
    /// `None` when it is then 0.
    pub const fn parent(self) -> Option<Size> {
        Some(match self {
            Size::ButtonIcon | Size::IconButtonIcon | Size::NavigationIcon => Size::Icon,
            Size::IconButtonWidth => Size::IconButton,
            Size::ProgressRing => Size::IconButton,
            Size::Loading => Size::ProgressRing,
            Size::FabPad => Size::ButtonPad,
            Size::FabGap => Size::ButtonGap,
            Size::Select => Size::Field,
            Size::Radio => Size::Check,
            Size::ButtonGap | Size::LabelGap | Size::RowPad => Size::Gap,
            Size::TreeRow | Size::TableRow => Size::Row,
            Size::MenuPadX => Size::MenuPad,
            Size::SideSection | Size::ExpanderHeader => Size::SideItem,
            Size::SideIndent => Size::Icon,
            Size::DialogPad => Size::CardPad,
            Size::CalendarDayWidth => Size::CalendarDay,
            Size::Tool => Size::IconButton,
            Size::ToolWidth => Size::Tool,
            Size::ToolIcon => Size::IconButtonIcon,
            Size::ToolIconLarge => Size::ToolIcon,
            Size::RibbonTitle | Size::LooseTitle => Size::SideItem,
            _ => return None,
        })
    }
}

listed! {
    #[non_exhaustive]
    /// Semantic colours.
    ColorRole {
        /// Background of a window.
        Window = "window",
        /// Background of a window whose panes are cards.
        Backdrop = "backdrop",
        /// Background of contents (lists, documents).
        View = "view",
        /// Text of controls and contents.
        Text = "text",
        /// Secondary text.
        TextDim = "text-dim",
        /// Hint in an empty field.
        Placeholder = "placeholder",
        /// Disabled text.
        TextDisabled = "text-disabled",
        /// Accent: main buttons, marks that are on, progress.
        Accent = "accent",
        /// Text and icons on the accent.
        OnAccent = "on-accent",
        /// Links and text buttons.
        Link = "link",
        /// Separators and quiet borders.
        Line = "line",
        /// Selection background.
        Selection = "selection",
        /// Text on the selection.
        OnSelection = "on-selection",
        /// Errors and destructive actions.
        Error = "error",
        /// Text on the error colour.
        OnError = "on-error",
        /// Side bar background.
        SideBar = "side-bar",
        /// The action of a snackbar: a link on a surface that may be the
        /// reverse of the window.
        InverseLink = "inverse-link",
    }
}

/// Where the label of a field goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldLabel {
    /// Above the field.
    Above,
    /// Inside it, floating to the top when there is text or focus.
    Inside,
}

/// How a tab strip looks, for the component to lay it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabLayout {
    /// Tabs next to each other from the start, joined to the panel.
    Attached,
    /// Equal tabs over the whole width.
    Spread,
    /// A centred group of segments.
    Segmented,
}

/// Where the title of a group box goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupTitle {
    /// On the line of the frame, which opens for it.
    OnLine,
    /// Above the frame.
    Above {
        /// Its text.
        text: TextRole,
        /// Space before it, in logical pixels.
        indent: i32,
    },
}

/// Side of the window where the caption buttons go, in one that reads from left to right. From right to
/// left it is the other one: `Left` is the start, and `Right` the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// The start.
    Left,
    /// The end.
    Right,
}

/// How caption buttons sit in a row taller than they are (`docs/scaffold.md`
/// T1, A9).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptionAlign {
    /// Centred in the row (macOS).
    Centre,
    /// With their own height, at the place they have in the separate title bar:
    /// centred in its height.
    Top,
    /// At the top; in a unified bar as tall as the row up to a limit. Only the
    /// height stretches: the width stays.
    Stretch {
        /// The limit.
        most: i32,
    },
}

/// Shape of a window caption. The buttons belong to the frame, not to the
/// host or to the controls (`docs/temas.md` §2.1). The measures are in logical
/// pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptionShape {
    /// Height of the separate title bar.
    pub height: i32,
    /// Side of the buttons.
    pub side: Side,
    /// Buttons from the start to the end.
    pub order: &'static [CaptionButton],
    /// A lone system-menu box at the start (3.11).
    pub system_box: bool,
    /// Width of a button.
    pub width: i32,
    /// Width of the close button.
    pub close_width: i32,
    /// Height of a button.
    pub button_height: i32,
    /// Space between two buttons.
    pub gap: i32,
    /// Space between the buttons and the client edge, in the separate bar.
    pub margin: i32,
    /// The same, in the unified bar.
    pub unified_margin: i32,
    /// Vertical place of the buttons.
    pub align: CaptionAlign,
    /// Title in the middle of the window.
    pub centre_title: bool,
    /// Icon of the app before the title.
    pub icon: bool,
    /// Space at the start of the title bar, besides the one between its parts.
    pub title_margin: i32,
    /// The contents may go up behind the buttons (a unified title bar). False in
    /// a frame whose title bar is always its own: the older Windows.
    pub joins: bool,
    /// Radius of the top corners of the window.
    pub radius: i32,
    /// Radius of its bottom corners.
    pub bottom_radius: i32,
    /// Thickness of the resizable border.
    pub border: i32,
    /// The pointer over one button lights the whole group (macOS).
    pub group_hover: bool,
}

impl CaptionShape {
    /// Starting point for a theme: `CaptionShape { height: 28, ..BASE }`.
    pub const BASE: CaptionShape = CaptionShape {
        height: 30,
        side: Side::Right,
        order: &[CaptionButton::Minimize, CaptionButton::Maximize, CaptionButton::Close],
        system_box: false,
        width: 24,
        close_width: 24,
        button_height: 20,
        gap: 0,
        margin: 0,
        unified_margin: 0,
        align: CaptionAlign::Top,
        centre_title: false,
        icon: true,
        title_margin: 0,
        joins: true,
        radius: 0,
        bottom_radius: 0,
        border: 4,
        group_hover: false,
    };
}

impl CaptionShape {
    /// The same shape with its measures in display pixels.
    pub const fn scaled(self, s: Scale) -> CaptionShape {
        CaptionShape {
            height: s.px(self.height),
            width: s.px(self.width),
            close_width: s.px(self.close_width),
            button_height: s.px(self.button_height),
            gap: s.px(self.gap),
            margin: s.px(self.margin),
            unified_margin: s.px(self.unified_margin),
            title_margin: s.px(self.title_margin),
            align: match self.align {
                CaptionAlign::Stretch { most } => CaptionAlign::Stretch { most: s.px(most) },
                other => other,
            },
            radius: s.px(self.radius),
            bottom_radius: s.px(self.bottom_radius),
            border: s.px(self.border),
            ..self
        }
    }
}

/// A press being shown, for the themes that draw it moving (the ripple of
/// Material).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ink {
    /// Where it started, in display pixels; `None` from the keyboard: the
    /// middle.
    pub at: Option<(i32, i32)>,
    /// Milliseconds since the press.
    pub age: u32,
    /// Milliseconds since the release; `None` while held.
    pub left: Option<u32>,
}

/// What an [`Ink`] still has to show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InkStep {
    /// The next frame is different.
    Moving,
    /// Nothing changes until the release.
    Held,
    /// It is over.
    Done,
}

/// A theme for the common components.
///
/// **Units.** What a theme answers as a number ([`Style::size`],
/// [`Style::text`], [`Style::caption`], [`Theme::preferred`]...) is in logical
/// pixels, and the engine converts it. The rectangles a theme receives are in
/// display pixels: when it paints, it converts its own constants with the
/// [`Scale`] of its [`Tuning`].
///
/// A theme says in [`Style::draws`] which [`Common`] parts it paints; for the
/// others the [`nearest`] part is used.
pub trait Style: Theme {
    /// Whether the theme has a drawing for this part. When false, the
    /// [`nearest`] part is drawn and gives the label its colour.
    fn draws(&self, part: Common) -> bool {
        !part.is_rare()
    }

    /// Name shown to the user.
    fn name(&self) -> &'static str;

    /// The scale and the tokens the app changed.
    fn tuning(&self) -> &Tuning;

    /// The same, to be changed: use [`Style::set_scale`] and
    /// [`Style::set_token`].
    fn tuning_mut(&mut self) -> &mut Tuning;

    /// Changes the scale the theme paints at.
    fn set_scale(&mut self, scale: Scale) {
        self.tuning_mut().scale = scale;
    }

    /// Changes a token by its name, or gives the theme's value back with
    /// `None`. False when the theme does not have it or the value is of another
    /// kind.
    fn set_token(&mut self, name: &str, value: Option<Value>) -> bool {
        Token::parse(name).is_some_and(|t| self.tuning_mut().set(t, value))
    }

    /// The value of a token now.
    fn token(&self, name: &str) -> Option<Value> {
        Some(match Token::parse(name)? {
            Token::Size(s) => Value::Px(self.size(s)),
            Token::Corner(c) => Value::Px(self.corner(c)),
            Token::Color(c) => Value::Color(self.color(c)),
            Token::TextSize(r) => Value::Px(self.text(r).size),
            Token::TextLine(r) => Value::Px(self.text(r).line),
            Token::TextWeight(r) => Value::Number(i32::from(self.text(r).weight)),
            Token::Effect(e) => Value::Number(self.effect(e)),
            t @ (Token::Motion | Token::Animation(_)) => Value::Motion(self.tuning().motion(t)),
        })
    }

    /// Names of the tokens this theme has beyond those of [`Token::all`].
    fn own_tokens(&self) -> Vec<&'static str> {
        Vec::new()
    }

    /// Dark scheme.
    fn dark(&self) -> bool {
        false
    }

    /// Font the theme gives to a role; ask with [`Style::text`]. A role with a
    /// [`TextRole::parent`] gets that of its parent when the theme has nothing
    /// else for it.
    fn own_text(&self, role: TextRole) -> TextStyle;

    /// Font of a role, with what the app changed.
    fn text(&self, role: TextRole) -> TextStyle {
        let own = self.own_text(role);
        let own = match role.parent() {
            Some(parent) if self.own_text(parent) == own => {
                let ((n, d), own) = (role.grown(), self.text(parent));
                TextStyle { size: (own.size * n + d / 2) / d, line: (own.line * n + d / 2) / d, ..own }
            }
            _ => own,
        };
        self.tuning().text_or(role, own)
    }

    /// The theme's own value of a measure, if it has one; ask with
    /// [`Style::size`].
    fn own_size(&self, size: Size) -> Option<i32>;

    /// A measure, with what the app changed. One the theme does not have is
    /// that of [`Size::parent`], or 0.
    fn size(&self, size: Size) -> i32 {
        match self.tuning().get(Token::Size(size)) {
            Some(Value::Px(v)) => v,
            _ => self.own_size(size).unwrap_or_else(|| size.parent().map_or(0, |p| self.size(p))),
        }
    }

    /// Measures of a button of a size, or of the one the theme takes as its own.
    /// A theme without sizes grows its button in the proportions of Material's.
    fn button(&self, size: Option<ButtonSize>) -> ButtonMeasures {
        let own = [Size::Button, Size::ButtonPad, Size::ButtonIcon, Size::ButtonGap].map(|s| self.size(s));
        let ([height, pad, icon, gap], text) = match size.unwrap_or(ButtonSize::Small) {
            ButtonSize::XSmall => ([32, 12, 20, 4], TextRole::Button),
            ButtonSize::Small => ([40, 16, 20, 8], TextRole::Button),
            ButtonSize::Medium => ([56, 24, 24, 8], TextRole::ButtonMedium),
            ButtonSize::Large => ([96, 48, 32, 12], TextRole::ButtonLarge),
            ButtonSize::XLarge => ([136, 64, 40, 16], TextRole::ButtonXLarge),
        };
        ButtonMeasures { height: part_in(own[0], height, 40), pad: part_in(own[1], pad, 16), icon: part_in(own[2], icon, 20), gap: part_in(own[3], gap, 8), text }
    }

    /// The same for an icon button.
    fn icon_button(&self, size: Option<ButtonSize>, width: IconButtonWidth) -> IconButtonMeasures {
        let own = [Size::IconButton, Size::IconButtonWidth, Size::IconButtonIcon].map(|s| self.size(s));
        let (height, widths, icon) = match size.unwrap_or(ButtonSize::Small) {
            ButtonSize::XSmall => (32, [28, 32, 40], 20),
            ButtonSize::Small => (40, [32, 40, 52], 24),
            ButtonSize::Medium => (56, [48, 56, 72], 24),
            ButtonSize::Large => (96, [64, 96, 128], 32),
            ButtonSize::XLarge => (136, [104, 136, 184], 40),
        };
        IconButtonMeasures { height: part_in(own[0], height, 40), width: part_in(own[1], widths[width as usize], 40), icon: part_in(own[2], icon, 24) }
    }

    /// Measures of a row of a list.
    fn row(&self) -> RowMeasures {
        let [icon, gap, row] = [Size::Icon, Size::Gap, Size::Row].map(|s| self.size(s));
        RowMeasures { icon, picture: (row - 4).max(icon), gap, apart: None, line: None }
    }

    /// Measures of a chip.
    fn chip(&self) -> ChipMeasures {
        let [height, gap, icon] = [Size::Chip, Size::Gap, Size::ButtonIcon].map(|s| self.size(s));
        ChipMeasures { height, pad: gap, pad_input: gap, pad_icon: gap, pad_picture: gap / 2, gap: gap / 2, icon, picture: (height - 6).max(icon) }
    }

    /// The actions of a floating action button come over it, each on its own; without it they are a menu.
    fn fab_menu(&self) -> Option<FabMenuMeasures> {
        None
    }

    /// Measures of a group of buttons of a size.
    fn group(&self, size: Option<ButtonSize>) -> GroupMeasures {
        let _ = size;
        GroupMeasures { gap: self.size(Size::Gap), grow: 0 }
    }

    /// Measures of a split button of a size.
    fn split(&self, size: Option<ButtonSize>) -> SplitMeasures {
        let m = self.button(size);
        // one button has the line in the first pixel of its second part, and nothing between the two
        let gap = i32::from(self.split_line(ButtonKind::Standard, State::NONE).is_none());
        SplitMeasures { lead: [m.pad; 2], gap, pad: part_in(m.pad, 1, 2), mark: m.icon, off: 0 }
    }

    /// A split button is one button with a line in it, and each part shows its own state: the line. `None` where it is two buttons side by
    /// side, and in a theme that draws [`Common::JoinedButton`] itself.
    fn split_line(&self, kind: ButtonKind, state: State) -> Option<SplitLine> {
        let _ = (kind, state);
        None
    }

    /// The same for a floating action button.
    fn fab(&self, size: FabSize) -> FabMeasures {
        let own = [Size::Fab, Size::Icon, Size::FabPad, Size::FabGap].map(|s| self.size(s));
        let ([side, icon, pad, gap], text) = match size {
            FabSize::Regular => ([56, 24, 16, 8], TextRole::Button),
            FabSize::Medium => ([80, 28, 26, 12], TextRole::FabMedium),
            FabSize::Large => ([96, 36, 28, 16], TextRole::ButtonLarge),
        };
        FabMeasures { side: part_in(own[0], side, 56), icon: part_in(own[1], icon, 24), pad: part_in(own[2], pad, 16), gap: part_in(own[3], gap, 8), text }
    }

    /// The theme's own colour for a role; ask with [`Style::color`].
    fn own_color(&self, role: ColorRole) -> Rgb;

    /// A semantic colour, with what the app changed.
    fn color(&self, role: ColorRole) -> Rgb {
        self.tuning().color_or(role, self.own_color(role))
    }

    /// The theme's own radius of a corner; ask with [`Style::corner`].
    fn own_corner(&self, corner: Corner) -> i32;

    /// A corner radius, with what the app changed; `i32::MAX` is "as round as
    /// possible".
    fn corner(&self, corner: Corner) -> i32 {
        self.tuning().or(Token::Corner(corner), self.own_corner(corner))
    }

    /// How much of an effect the theme has on its own; ask with
    /// [`Style::effect`].
    fn own_effect(&self, effect: Effect) -> i32 {
        let _ = effect;
        1
    }

    /// How much of an effect; 0 is off.
    fn effect(&self, effect: Effect) -> i32 {
        self.tuning().or(Token::Effect(effect), self.own_effect(effect))
    }

    /// How a change is shown, or `None` when it is there at once. It is asked at
    /// every frame, so it only answers from tables. A theme of an old system
    /// answers `None` for all; the slide of a switch is the one every theme has
    /// had.
    fn moves(&self, change: Change) -> Option<Move> {
        const SLIDE: Move = Move::linear(120);
        matches!(change.part, Part::Common(Common::Switch { .. })).then_some(SLIDE).filter(|_| change.animation == Animation::Toggle && change.state == State::NONE)
    }

    /// Whether the mark of the chosen item is a part of its own, [`Common::Mark`], that
    /// goes from one item to the other. A theme that says so leaves it out of the
    /// `SELECTED` look of the item, also at rest, and says how it goes in
    /// [`Style::moves`], with [`Animation::Selection`]: asked with `on` for the sides that go
    /// in front, and without it for those that come behind, so that it can stretch.
    fn slides(&self, mark: Mark) -> bool {
        let _ = mark;
        false
    }

    /// How a layer whose surface is `part` comes (`on`) and goes.
    fn passage(&self, part: Part, on: bool) -> Passage {
        let _ = (part, on);
        Passage::NONE
    }

    /// Paints a part while something of it moves, in place of [`Theme::draw`]:
    /// its state changes ([`Moving::fade`]), a press moves over it
    /// ([`Moving::inks`]), or both. The engine calls it only then, so at rest a
    /// part is always what `draw` paints; [`Fade::mix`] helps the frame before
    /// that to be the same. The rules of [`Style::draw_ink`] hold.
    fn draw_moving(&self, t: &mut dyn Target, part: Part, r: Rect, moving: &Moving<'_>) {
        if moving.inks.is_empty() {
            let drawn = self.draw(t, part, r, moving.state(), self.default_colors());
            debug_assert!(drawn == Drawn::Done);
        } else {
            self.draw_ink(t, part, r, moving.state(), moving.inks);
        }
    }

    /// The label of a part whose state changes. Here the colour goes from that
    /// of one state to that of the other, with the part.
    fn label_moving(&self, part: Part, fade: &Fade, colors: &[ColorRef]) -> Label {
        let look = self.label(part, fade.state(), colors);
        // the order of the components does not matter to a mix
        Label { color: rgb(fade.mix(|s| rgb(self.label(part, s, colors).color))), ..look }
    }

    /// Whether a press on this part is drawn moving, by [`Style::draw_ink`].
    fn takes_ink(&self, part: Part, state: State) -> bool {
        let _ = (part, state);
        false
    }

    /// What a press on this part still has to show.
    fn ink_step(&self, part: Part, r: Rect, ink: &Ink) -> InkStep {
        let _ = (part, r, ink);
        InkStep::Done
    }

    /// Paints a part with presses moving over it, the oldest first, in place of
    /// [`Theme::draw`]: the container, the inks clipped to its shape, and not the
    /// label. It never paints outside of what the part itself does. A press that
    /// is over is not given.
    fn draw_ink(&self, t: &mut dyn Target, part: Part, r: Rect, state: State, inks: &[Ink]) {
        let drawn = self.draw(t, part, r, state, self.default_colors());
        debug_assert!(drawn == Drawn::Done);
        let _ = inks;
    }

    /// Thickness, in logical pixels, of the line around the card of a pane: what
    /// goes up to the edges of the card stays inside it.
    fn pane_line(&self) -> i32 {
        1
    }

    /// The corner of the frame of a list, a tree or a table.
    fn list_corner(&self) -> Corner {
        Corner::Field
    }

    /// Thickness, in logical pixels, of the line of that frame, which its rows
    /// stay inside; `None` is that of a field.
    fn list_line(&self) -> Option<i32> {
        None
    }

    /// The row under the pointer looks different ([`State::HOT`] of [`Common::ListRow`]). A theme that says no saves
    /// its paint at every move of the pointer.
    fn lights_rows(&self) -> bool {
        true
    }

    /// Tells the theme how many colours the screen has; true when it draws with others from here on.
    fn set_screen(&mut self, colors: ScreenColors) -> bool {
        let _ = colors;
        false
    }

    /// The colours of its own, beyond the twenty of the system, that the theme uses on a screen of 256: the host asks for them.
    fn palette(&self) -> &'static [Rgb] {
        &[]
    }

    /// The text of a button of a kind, whose text is `usual` in the others.
    fn button_text(&self, kind: ButtonKind, usual: TextRole) -> TextRole {
        let _ = kind;
        usual
    }

    /// The line between the rows of a data grid.
    fn row_line(&self) -> Rgb {
        self.color(ColorRole::Line)
    }

    /// What every other row of a data grid has behind it; `None` in a theme whose
    /// rows are all the same.
    fn stripe(&self) -> Option<Rgb> {
        Some(mix(self.color(ColorRole::View), self.color(ColorRole::Text), 14))
    }

    /// The line that shows where something that is dragged will go is of dots, and not of the accent colour.
    fn dotted_marks(&self) -> bool {
        false
    }

    /// Secondary text over a selected row whose label keeps its colour; `None`
    /// is [`ColorRole::TextDim`] there too.
    fn selected_dim(&self) -> Option<Rgb> {
        None
    }

    /// A dialog of the Windows shape has a line over its buttons, inside the
    /// padding. False in a theme that paints the strip of the buttons itself.
    fn dialog_line(&self) -> bool {
        true
    }

    /// Where the title of a group box goes.
    fn group_title(&self) -> GroupTitle {
        GroupTitle::OnLine
    }

    /// Shape of the caption when this theme is the frame.
    fn caption(&self) -> CaptionShape;

    /// How far, in logical pixels, a part may be painted outside its rectangle:
    /// shadows and focus rings.
    fn spill(&self) -> i32 {
        4
    }

    /// The same for one part, in any state. A theme where only a few parts have
    /// a shadow or a ring outside answers less for the others, and a hover
    /// paints less again.
    fn reach(&self, part: Part) -> i32 {
        let _ = part;
        self.spill()
    }

    /// Where the label of a field goes.
    fn field_label(&self) -> FieldLabel {
        FieldLabel::Above
    }

    /// How tabs are laid out.
    fn tabs(&self) -> TabLayout {
        TabLayout::Attached
    }

    /// The keyboard focus of a check box, radio button or switch is a mark
    /// around its label. False when the theme shows it on the box itself.
    fn focus_on_label(&self) -> bool {
        true
    }

    /// The current value of a drop-down list has a check mark, in a column of
    /// its own. False when the highlight is enough.
    fn list_check(&self) -> bool {
        true
    }

    /// The surface of a layer (a menu, a tooltip) when what is below it shows through. It is painted with [`Target::glass`]; `None` is a
    /// solid one.
    fn glass(&self, part: Part) -> Option<Glass> {
        let _ = part;
        None
    }

    /// A list opens with its current value over the box it drops from, and goes both ways from there. False when it drops below it. A list
    /// of suggestions is always below what is typed.
    fn list_opens_over(&self) -> bool {
        false
    }

    /// The body of an expansion panel comes from under its header, with the edge that moves. False when it is at its place and only
    /// uncovered.
    fn panel_slides(&self) -> bool {
        false
    }

    /// Measures of the ribbon and of the movable toolbars.
    fn tools(&self) -> ToolShape {
        ToolShape::BASE
    }

    /// The inks of a drawing of the app in this tool. By default its lines have the colour of the label, and what
    /// stands out has the accent.
    fn drawing(&self, part: Common, state: State) -> DrawingInks {
        // a label has its colour as the system does, with red and blue the other way round
        let line = rgb(self.label(Part::Common(part), state, &[]).color);
        let accent = if state.has(State::DISABLED) { line } else { self.color(ColorRole::Accent) };
        DrawingInks { line, accent, fill: Some(mix(self.color(ColorRole::View), accent, 97)), paper: None, bright: None }
    }

    /// A second look for menus, for an app that asks for it: Material has the vertical menu and the baseline one. `None` in a theme with one look, where such
    /// a menu is as the others.
    fn baseline_menu(&self) -> Option<MenuShape> {
        None
    }

    /// The done part of a progress indicator is a wave from one value to
    /// another, in thousandths; straight before and after them. `None` in a
    /// theme without waves.
    fn waves(&self) -> Option<(u16, u16)> {
        None
    }

    /// Colour of the icon of an item of a side bar or a rail in this state; `None` is the colour
    /// of the label.
    fn side_icon(&self, part: Common, state: State) -> Option<Rgb> {
        let _ = (part, state);
        None
    }

    /// Text of the label of a side-bar item in this state.
    fn side_text(&self, state: State) -> TextRole {
        let _ = state;
        TextRole::Body
    }

    /// Colour of the mark that folds an expansion panel, in the state of its
    /// header; `None` is the colour of the title.
    fn expander_icon(&self, state: State) -> Option<Rgb> {
        let _ = state;
        None
    }

    /// Text of the title of a column header.
    fn header_text(&self) -> TextRole {
        TextRole::Strong
    }

    /// The rail is drawn inside a side bar of its own (`docs/scaffold.md` R2).
    fn own_side_bar(&self) -> bool {
        false
    }
}

/// The nearest part to draw when a theme has no drawing for `part`
/// (`docs/temas.md` §3.1). The behaviour of the component does not change.
pub fn nearest(part: Part, state: State) -> Option<(Part, State)> {
    let Part::Common(common) = part else { return None };
    Some(match common {
        Common::Button(ButtonKind::Filled) | Common::Fab => (Part::PushButton, state.with(State::DEFAULT)),
        Common::Button(_)
        | Common::IconButton(_)
        | Common::Segment(_)
        | Common::Chip
        | Common::NavButton
        | Common::SliderThumb
        | Common::ColumnHeader(_) => (Part::PushButton, state.when(state.has(State::SELECTED) || state.has(State::CHECKED), State::PUSHED)),
        Common::SpinButton { .. } => (Part::Common(Common::IconButton(IconButtonKind::Standard)), state),
        // a filled one that is off cannot be the one that is on
        Common::FormedButton(kind, form) => {
            let off = form.toggle && kind == ButtonKind::Filled && !state.has(State::CHECKED);
            (Part::Common(Common::Button(if off { ButtonKind::Outlined } else { kind })), state)
        }
        Common::FormedChip(_) => (Part::Common(Common::Chip), state),
        Common::FormedRow(_) | Common::GridRow => (Part::Common(Common::ListRow), state),
        Common::GridHeader(place) => (Part::Common(Common::ColumnHeader(place)), state),
        Common::RowDivider => (Part::Common(Common::Divider), state),
        Common::Avatar => (Part::Common(Common::IconButton(IconButtonKind::Tonal)), state),
        Common::FormedFab(..) | Common::FabMenuClose(_) => (Part::Common(Common::Fab), state),
        Common::FabMenuItem(_) => (Part::Common(Common::Button(ButtonKind::Filled)), state),
        Common::JoinedButton { place, joint: Joint::Group, .. } => (Part::Common(Common::Segment(place)), state),
        Common::JoinedButton { kind, .. } => (Part::Common(Common::Button(kind)), state.when(state.has(State::OPEN), State::PUSHED)),
        Common::FormedIconButton(kind, form) => {
            let off = form.toggle && kind == IconButtonKind::Filled && !state.has(State::CHECKED);
            (Part::Common(Common::IconButton(if off { IconButtonKind::Outlined } else { kind })), state)
        }
        Common::CaptionButton(button, _) => (Part::CaptionButton(button), state),
        Common::BaselineMenu(part) => (part.usual(), state),
        Common::ProgressWave { value, .. } => (Part::Common(Common::Progress { value }), state),
        Common::ProgressRingWave { value, .. } | Common::Loading { value, .. } => (Part::Common(Common::ProgressRing { value }), state),
        Common::LoadingBusy { clock, .. } => (Part::Common(Common::ProgressRingBusy { clock }), state),
        Common::Switch { position } => (Part::CheckBox, state.when(position >= 500, State::CHECKED)),
        Common::Select { kind, notch } | Common::Combo { kind, notch } => (Part::Common(Common::Field { kind, notch }), state),
        Common::ListFrame => (Part::Common(Common::Field { kind: FieldKind::Outlined, notch: None }), state),
        Common::Field { .. } | Common::Breadcrumb => (Part::FieldFrame, state),
        Common::ListRow | Common::SideItem | Common::RailItem | Common::NavigationItem | Common::BreadcrumbSegment | Common::CalendarDay => {
            (Part::MenuItem, state)
        }
        // an open title keeps the look of a pointed one
        Common::MenuTitle => (Part::MenuItem, state.when(state.has(State::OPEN), State::SELECTED.with(State::HOT))),
        Common::PopupList => (Part::Common(Common::Card(CardKind::Elevated)), state),
        Common::Ribbon { .. } => (Part::Common(Common::TabPanel), state),
        Common::Tool { .. } | Common::LooseClose => (Part::Common(Common::IconButton(IconButtonKind::Standard)), state),
        Common::ToolBox => (Part::Common(Common::Select { kind: FieldKind::Outlined, notch: None }), state),
        Common::ToolSeparator | Common::ToolHandle => (Part::Common(Common::Divider), state),
        Common::ToolDock { .. } => (Part::DialogFace, state),
        Common::MovableBar { .. } => (Part::Common(Common::ToolBar), state),
        Common::LooseBar { .. } => (Part::Common(Common::Card(CardKind::Elevated)), state),
        Common::Gallery { open } => (Part::Common(if open { Common::PopupList } else { Common::ListFrame }), state),
        Common::GalleryTile => (Part::Common(Common::ListRow), state),
        Common::TabPanel | Common::Card(_) | Common::Tooltip | Common::Dialog { .. } | Common::Snackbar | Common::ExpanderBody => (Part::MenuPopup, state),
        Common::ToolBar | Common::StatusBar | Common::SideBar | Common::NavigationBar | Common::CommandBar | Common::TaskPane => (Part::DialogFace, state),
        _ => return None,
    })
}
