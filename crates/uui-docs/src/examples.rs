// SPDX-License-Identifier: MPL-2.0

//! The examples. Each one is a file with a `build` function; the page shows
//! the source of the file next to the running example.

use uui_core::{NodeId, Ui, UiEvent};

/// What an example does with the events of its components.
pub type Handler = Box<dyn FnMut(&mut Ui, UiEvent)>;

/// An example.
pub struct Example {
    /// File name.
    pub id: &'static str,
    /// Page it is on.
    pub area: &'static str,
    /// Heading.
    pub title: &'static str,
    /// What to look at.
    pub note: &'static str,
    /// It is a whole window, shown over a desktop.
    pub desktop: bool,
    /// Largest width, and smallest height: lists and dialogs need the room.
    pub size: (i32, i32),
    /// Its source.
    pub code: &'static str,
    /// Fills the tree under a node.
    pub build: fn(&mut Ui, NodeId) -> Handler,
}

/// The source without the licence line.
const fn source(text: &'static str) -> &'static str {
    let bytes = text.as_bytes();
    let mut i = 0;
    while bytes[i] != b'\n' {
        i += 1;
    }
    while bytes[i] == b'\n' || bytes[i] == b'\r' {
        i += 1;
    }
    text.split_at(i).1
}

macro_rules! examples {
    ($($area:literal { $($kind:ident $id:ident, $title:literal, $size:expr, $note:literal;)* })*) => {
        $($(mod $id;)*)*

        /// Every example, in page order.
        pub const EXAMPLES: &[Example] = &[$($(Example {
            id: stringify!($id),
            area: $area,
            title: $title,
            note: $note,
            desktop: examples!(@ $kind),
            size: $size,
            code: source(include_str!(concat!("examples/", stringify!($id), ".rs"))),
            build: |ui, at| Box::new($id::build(ui, at)),
        },)*)*];
    };
    (@ window) => { true };
    (@ part) => { false };
}

examples! {
    "Buttons" {
        part buttons, "Buttons", (720, 0), "Five kinds, with an optional icon. The default button answers Enter in a dialog. Themes without a kind draw the nearest one they have.";
        part icon_buttons, "Icon buttons", (720, 0), "Plain or toggle. The name is the tooltip and what a screen reader says.";
        part fabs, "Floating action buttons", (720, 0), "Plain and extended.";
    }
    "Choices" {
        part check_boxes, "Check boxes", (720, 0), "The first box has three states and follows the ones below it.";
        part radios, "Radio buttons", (720, 0), "One stop in the Tab order; the arrow keys move the choice.";
        part switches, "Switches", (720, 0), "Space or Enter toggles.";
        part sliders, "Slider", (720, 0), "Arrow keys move one step, Page Up and Page Down a larger one.";
    }
    "Status" {
        part progress, "Progress", (720, 0), "Bar and ring, with a value or busy. With reduced motion the busy ones stand still.";
        part badges, "Badges, avatars and dividers", (720, 0), "Small marks.";
        part labels, "Text", (720, 0), "The text roles of the theme.";
    }
    "Surfaces" {
        part cards, "Cards", (720, 0), "Filled, elevated and outlined; the last one is clickable.";
        part groups, "Group box", (720, 0), "Settings that belong together.";
        part expanders, "Expanders", (720, 300), "Opening one closes the others.";
    }
    "Text and selection" {
        part text_fields, "Text fields", (720, 0), "Caret, selection, clipboard, helper and error text. Type an address without an @ to see the error.";
        part text_areas, "Text area", (720, 0), "Several lines.";
        part selects, "Select, combo box and number", (720, 340), "The lists are drawn by us. The combo box filters while you type.";
        part chips, "Chips and segments", (720, 0), "Filters, actions, a chip that can be removed, a segmented button and a field of chips.";
        part dates, "Dates", (720, 380), "Arrow keys move by day and week, Page Up and Page Down by month.";
    }
    "Lists" {
        part lists, "List", (720, 0), "The second list has 10,000 rows and allows several choices, with Ctrl and Shift.";
        part tables, "Table", (720, 0), "Click a header to sort; drag its edge to resize. This is the simple table, not the data grid.";
        part trees, "Tree", (720, 0), "Left and Right close and open a branch.";
    }
    "Navigation" {
        part tabs, "Tabs", (720, 0), "Attached, spread or segmented: the theme says which.";
        part bars, "Menu bar, tool bar, path and status bar", (720, 340), "A narrow tool bar moves its last buttons to a menu.";
        part side_bars, "Side bar, rail, task pane and navigation bar", (900, 0), "The same destinations in the shapes a screen may need.";
    }
    "Overlays" {
        part menus, "Menus", (720, 320), "Submenus, check marks, shortcuts and disabled entries. The square button is the overflow menu.";
        part dialogs, "Dialogs", (720, 320), "The shape gives the order and the arrangement of the buttons. It is data: the app, or the host, chooses it.";
        part snackbars, "Snackbar", (720, 180), "Goes away by itself, or with its action.";
    }
    "Windows" {
        window window, "Window", (720, 420), "The frame, the title bar and the window buttons come from the frame theme; the rest, from the theme of the controls.";
        window window_unified, "Unified title bar", (960, 460), "The window title goes away and the panes reach the top. The side bar button follows the scaffold rules.";
        window window_reserved, "Reserved title bar", (960, 460), "The first row stays free, so that a card never sits behind the window buttons.";
        part settings, "Settings", (720, 0), "Many components together, to compare themes.";
    }
}
