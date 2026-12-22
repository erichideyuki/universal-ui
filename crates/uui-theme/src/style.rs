// SPDX-License-Identifier: MPL-2.0

//! What a theme answers to the common components, beyond the chrome a
//! personality asks for: extra parts, text styles, measures, semantic colours
//! and the shape of the window caption.

use uui_scene::shape::Corners;

use crate::{CaptionButton, Part, Rgb, State, Theme};

/// Emphasis of a button. A system theme maps it to its own buttons
/// (`docs/temas.md` §3.2).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    /// The main action; the default button in system themes.
    Filled,
    /// Secondary, filled with a soft colour.
    Tonal,
    /// The ordinary button.
    #[default]
    Outlined,
    /// No container at rest.
    Text,
    /// Raised by a shadow.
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
    /// Filled surface.
    #[default]
    Filled,
    /// Surface with a shadow.
    Elevated,
    /// Surface with an outline.
    Outlined,
}

/// Place of a segment among its neighbours.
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

/// Parts of the common components. Values are in thousandths; phases are
/// 0 to 255 and wrap around.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Common {
    /// Button container.
    Button(ButtonKind),
    /// Icon button container.
    IconButton(IconButtonKind),
    /// Floating action button container.
    Fab,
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
        /// Animation phase.
        phase: u8,
    },
    /// Circular progress.
    ProgressRing {
        /// Filled part.
        value: u16,
    },
    /// Circular progress with no known end.
    ProgressRingBusy {
        /// Animation phase.
        phase: u8,
    },
    /// Container of a text field, border included.
    Field {
        /// Its look.
        kind: FieldKind,
        /// Start and width, from the left of the rectangle, of the gap a label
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
    /// One tab; `SELECTED` marks the current one.
    Tab,
    /// The panel below the tabs.
    TabPanel,
    /// Background behind a row of segments.
    SegmentTrack,
    /// One segment; `SELECTED` marks the chosen one.
    Segment(Place),
    /// Chip; `CHECKED` marks a chosen filter.
    Chip,
    /// Badge; without text it is a dot.
    Badge,
    /// Card.
    Card(CardKind),
    /// List row; `SELECTED` marks the chosen one.
    ListRow,
    /// Column header cell.
    ColumnHeader,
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
    Dialog,
    /// Snackbar surface.
    Snackbar,
    /// Dims what is behind a modal layer.
    Scrim,
    /// Header of an expansion panel; `OPEN` when expanded.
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
}

/// Role of a text, from which the theme picks the font.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextRole {
    /// Text of controls and rows.
    Body,
    /// Body with emphasis.
    Strong,
    /// Label of buttons.
    Button,
    /// Secondary text.
    Small,
    /// Title of a pane, a dialog or a card.
    Title,
    /// Large heading.
    Headline,
    /// Title of a window.
    Caption,
    /// Menu items.
    Menu,
}

impl TextRole {
    /// Every role, in the order of its number.
    pub const ALL: [TextRole; 8] = [
        TextRole::Body,
        TextRole::Strong,
        TextRole::Button,
        TextRole::Small,
        TextRole::Title,
        TextRole::Headline,
        TextRole::Caption,
        TextRole::Menu,
    ];
}

/// A font as the theme asks for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextStyle {
    /// Face names in order of preference; the host's sans serif comes after.
    pub faces: &'static [&'static str],
    /// Character height in pixels.
    pub size: i32,
    /// Weight, 1 to 1000.
    pub weight: u16,
    /// Distance between lines in pixels.
    pub line: i32,
    /// Glyphs with grey levels; false for the era look.
    pub smooth: bool,
}

/// Measures of the common components, in pixels.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// Height of a button.
    Button,
    /// Space on each side of a button's label.
    ButtonPad,
    /// Smallest width of a button.
    ButtonMin,
    /// Side of an icon button.
    IconButton,
    /// Side of an icon.
    Icon,
    /// Side of a floating action button.
    Fab,
    /// Height of a field, without a label above it.
    Field,
    /// Space on each side of a field's text.
    FieldPad,
    /// Side of the box of a check box and of a radio button.
    Check,
    /// Width of a switch.
    SwitchWidth,
    /// Height of a switch.
    SwitchHeight,
    /// Diameter or width of a slider thumb.
    SliderThumb,
    /// Height of a slider thumb.
    SliderThumbHeight,
    /// Height of the area of a slider track.
    SliderTrack,
    /// Height of a progress bar.
    Progress,
    /// Height of a tab.
    Tab,
    /// Space on each side of a tab's label.
    TabPad,
    /// Height of a segment.
    Segment,
    /// Height of a chip.
    Chip,
    /// Height of a list row with one line.
    Row,
    /// Height of a column header.
    ColumnHeader,
    /// Height of a menu item.
    MenuItem,
    /// Height of a menu separator.
    MenuSeparator,
    /// Space between the border of a menu and its items.
    MenuPad,
    /// Column before the label of a menu item (check mark, icon).
    MenuLead,
    /// Height of a menu bar.
    MenuBar,
    /// Height of a tool bar or app bar.
    ToolBar,
    /// Height of a status bar.
    StatusBar,
    /// Height of a side-bar item.
    SideItem,
    /// Height of a rail item.
    RailItem,
    /// Width of a rail.
    Rail,
    /// Width of an open side bar.
    SideBar,
    /// Height of a navigation bar.
    NavigationBar,
    /// Thickness of a scroll bar.
    ScrollBar,
    /// Space inside a card or a panel.
    CardPad,
    /// Space between related controls.
    Gap,
    /// `scaffold-spacing` (`docs/scaffold.md` P2).
    Spacing,
    /// Side of a calendar day.
    CalendarDay,
}

/// Semantic colours.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ColorRole {
    /// Background of a window.
    Window,
    /// Background of contents (lists, documents).
    View,
    /// Text.
    Text,
    /// Secondary text.
    TextDim,
    /// Hint in an empty field.
    Placeholder,
    /// Disabled text.
    TextDisabled,
    /// Accent.
    Accent,
    /// Text and icons on the accent.
    OnAccent,
    /// Links and text buttons.
    Link,
    /// Separators and quiet borders.
    Line,
    /// Selection background.
    Selection,
    /// Text on the selection.
    OnSelection,
    /// Errors and destructive actions.
    Error,
    /// Text on the error colour.
    OnError,
    /// Side bar background.
    SideBar,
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

/// Side of the window where the caption buttons go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Left.
    Left,
    /// Right.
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
    /// At the top; in a unified bar as tall as the row up to a limit, and the
    /// width scales.
    Stretch {
        /// The limit.
        most: i32,
    },
}

/// Shape of a window caption. The buttons belong to the frame, not to the
/// host or to the controls (`docs/temas.md` §2.1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CaptionShape {
    /// Height of the separate title bar.
    pub height: i32,
    /// Side of the buttons.
    pub side: Side,
    /// Buttons from left to right.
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
    /// The unified bar is the default (macOS).
    pub unified: bool,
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
        unified: false,
        radius: 0,
        bottom_radius: 0,
        border: 4,
        group_hover: false,
    };
}

/// A theme for the common components.
///
/// A theme says in [`Style::draws`] which [`Common`] parts it paints; for the
/// others the [`nearest`] part is used.
pub trait Style: Theme {
    /// Whether the theme has a drawing for this part. When false, the
    /// [`nearest`] part is drawn and gives the label its colour.
    fn draws(&self, part: Common) -> bool {
        let _ = part;
        true
    }

    /// Name shown to the user.
    fn name(&self) -> &'static str;

    /// Dark scheme.
    fn dark(&self) -> bool {
        false
    }

    /// Font of a role.
    fn text(&self, role: TextRole) -> TextStyle;

    /// A measure.
    fn size(&self, size: Size) -> i32;

    /// A semantic colour.
    fn color(&self, role: ColorRole) -> Rgb;

    /// Shape of the caption when this theme is the frame.
    fn caption(&self) -> CaptionShape;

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
        | Common::ColumnHeader => (Part::PushButton, state.when(state.has(State::SELECTED) || state.has(State::CHECKED), State::PUSHED)),
        Common::CaptionButton(button, _) => (Part::CaptionButton(button), state),
        Common::Switch { position } => (Part::CheckBox, state.when(position >= 500, State::CHECKED)),
        Common::Field { .. } | Common::Breadcrumb => (Part::FieldFrame, state),
        Common::ListRow | Common::SideItem | Common::RailItem | Common::NavigationItem | Common::BreadcrumbSegment | Common::CalendarDay => {
            (Part::MenuItem, state)
        }
        // an open title keeps the look of a pointed one
        Common::MenuTitle => (Part::MenuItem, state.when(state.has(State::OPEN), State::SELECTED.with(State::HOT))),
        Common::PopupList => (Part::Common(Common::Card(CardKind::Elevated)), state),
        Common::TabPanel | Common::Card(_) | Common::Tooltip | Common::Dialog | Common::Snackbar | Common::ExpanderBody => (Part::MenuPopup, state),
        Common::ToolBar | Common::StatusBar | Common::SideBar | Common::NavigationBar | Common::CommandBar | Common::TaskPane => (Part::DialogFace, state),
        _ => return None,
    })
}
