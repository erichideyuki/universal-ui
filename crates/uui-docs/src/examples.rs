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
        part buttons, "Buttons", (720, 0), "Six kinds, with an optional icon; plain or toggle; five sizes, round or square. The default button answers Enter in a dialog. The standard one is the button of the system; the others follow Material in the colours of each theme. One without sizes grows its own button.";
        part icon_buttons, "Icon buttons", (720, 0), "Plain or toggle, in three widths and five sizes. The name is the tooltip and what a screen reader says.";
        part button_groups, "Button groups", (720, 0), "Beside each other, or joined. Tab goes to the group and the arrows from one button to another. In Material a button under a press gets wider; the other themes only show it pressed, and draw the joined ones as their segments.";
        part split_buttons, "Split buttons", (720, 260), "An action, and beside it more like it. Down opens the menu.";
        part fabs, "Floating action buttons", (720, 0), "Six colours and three sizes, plain or extended.";
        part fab_menu, "Floating action button menu", (720, 300), "It opens its actions over it, and becomes the button that closes them; in a theme that has no drawing for them, or without room, they are a menu.";
    }
    "Choices" {
        part check_boxes, "Check boxes", (720, 0), "The first box has three states and follows the ones below it.";
        part radios, "Radio buttons", (720, 0), "One stop in the Tab order; the arrow keys move the choice.";
        part switches, "Switches", (720, 0), "Space or Enter toggles.";
        part sliders, "Slider", (720, 0), "Arrow keys move one step, Page Up and Page Down a larger one.";
    }
    "Status" {
        part progress, "Progress", (720, 0), "Bar and ring, with a value or busy. With reduced motion the busy ones stand still.";
        part loading, "Loading", (720, 0), "For a short wait, in the place of what will come. Material has shapes that turn into each other; the other themes show their busy ring. With reduced motion it is one still shape.";
        part badges, "Badges, avatars and dividers", (720, 0), "Small marks.";
        part labels, "Text", (720, 0), "The text roles of the theme.";
    }
    "Surfaces" {
        part cards, "Cards", (720, 0), "Filled, elevated and outlined; the last one is clickable.";
        part groups, "Group box", (720, 0), "Settings that belong together.";
        part expanders, "Expanders", (720, 300), "Opening one closes the others.";
    }
    "Styling" {
        part view_cards, "A list of cards", (720, 0), "Boxes styled in the code, with the names of Tailwind. The round mark follows the pointer over its card.";
        part view_plans, "Plans", (720, 0), "The cards are the theme's own; the contents are boxes, texts and components together. They have one height, and wrap.";
        part view_toolbar, "A bar that follows the window", (720, 0), "In a row from 640 pixels on, and one part below the other in a narrower window.";
    }
    "Text and selection" {
        part text_fields, "Text fields", (720, 0), "Caret, selection, clipboard, helper and error text. Type an address without an @ to see the error.";
        part text_areas, "Text area", (720, 0), "Several lines.";
        part selects, "Select, combo box and number", (720, 340), "The lists are drawn by us. The combo box filters while you type; Escape closes its list and then gives up what was typed.";
        part chips, "Chips and segments", (720, 380), "Filters, plain, raised and with a menu; a set of them; entered values and people, which can be removed; a segmented button and a field of chips.";
        part numbers, "Numbers with decimals and units", (720, 0), "A measure is typed in the unit of the field or in another one, and is shown in that of the field. Home and End move in the text; with Ctrl they put the smallest and the largest number.";
        part colors, "Colours", (720, 420), "The colours of the theme of a document with their lighter and darker ones, the standard ones, and any other.";
        part dates, "Dates", (720, 380), "Arrow keys move by day and week, Page Up and Page Down by month.";
    }
    "Lists" {
        part lists, "List", (720, 0), "The first list has a second line, a text at the end and separators. The second one has 10,000 rows and allows several choices, with Ctrl and Shift.";
        part list_kinds, "Rows with more in them", (720, 0), "Rows on surfaces of their own, people, words over a row and a button in it, which the arrow to the end reaches; and marks for what is chosen. A theme without such surfaces has lines.";
        part list_moves, "Pictures, and rows that are carried", (720, 0), "The app draws the pictures. Drag a row to another place, or carry it with the keyboard.";
        part tables, "Table", (720, 0), "Click a header to sort; drag its edge to resize. This is the simple table; the data grid has a page of its own.";
        part trees, "Tree", (720, 0), "Left and Right close and open a branch.";
        part tree_moves, "Branches that are carried", (720, 0), "Drag a branch before, after or into another one, or carry it with the keyboard.";
    }
    "Data grid" {
        part grids, "A million rows", (720, 0), "A million rows, of which only the cells in view are asked for. The first and the last column stay while the others scroll. The arrows go from cell to cell and up into the header, where Shift with an arrow changes a width; a double click on an edge fits the column.";
        part grid_sorting, "Sorting", (720, 0), "A click on a header sorts, and another turns the order over; with Shift the column is one more, and its number tells its turn; with Ctrl it is taken out. Enter and Space do the same from the header. Numbers inside a text count as numbers, and accents do not count. The order of the priorities is the app's, and the notes do not sort.";
        part grid_filter, "Filtering and searching", (720, 0), "A million rows. A text is looked for without case or accents; a number, a day or yes and no have to be the same. Before a value there can be =, <>, <, <=, > or >=, and 100..200 is from one to the other. The funnel of a header, or Alt+Down on it, opens the values of the column to choose from: what is typed there finds some of them, and Enter takes what was found. The search is in all the columns, and marks what it found. The bar at the foot tells the filters in words, turns them off and on without losing them, and takes them away; its button is the app's, and here asks for two at once. While the rows are being looked at the page still answers. The box below says what stays after a sort: the bar, or the row, which is the current one or the first in view.";
        part grid_groups, "Grouping and totals", (720, 0), "A million rows in groups. Drag a header to the strip above them, and a column of the strip to another place in it, or down and out of it. A press on one turns the order of its groups over, and its mark takes it away. Ctrl+G on a header groups too; up in the strip, Ctrl with an arrow changes the place and Delete takes out. On the line of a group, Left and Right close and open it. The numbers of the orders do not group. Each group tells the sum of its totals, and the foot tells of all the rows; a filter or another group changes them.";
        part grid_choosing, "Choosing and copying", (720, 0), "Above, any number of rows: with the boxes, or with Ctrl and Shift. Space adds or takes out the row of the keyboard, Shift with an arrow goes on, and Ctrl+A takes all. They stay chosen when the rows are sorted. Below, rectangles of cells: drag over them, also out of the grid, or use Shift with a press or an arrow, and Ctrl to begin one more. Ctrl+C copies what is chosen, for a spreadsheet.";
        part grid_columns, "Columns", (720, 0), "The first two share the room that is left, two to one, within limits. The weight is written by the app, the last column keeps its width, and there are no lines. Drag a header to one side or the other of another to put it there, or press Alt+Shift with an arrow on it. Below is what the grid tells the app.";
        part grid_pending, "Values that arrive later", (720, 0), "A cell that is still being fetched shows a bar, and a screen reader hears that it is loading.";
    }
    "Navigation" {
        part tabs, "Tabs", (720, 0), "Attached, spread or segmented: the theme says which.";
        part bars, "Menu bar, tool bar, path and status bar", (720, 340), "A narrow tool bar moves its last buttons to a menu.";
        part tab_names, "Tabs that the app renames", (720, 200), "Two clicks on a tab put a field over it; the secondary button opens its menu.";
        part status_bars, "Status bar with controls", (720, 0), "The app puts what it wants in the bar, placed as in any other box. Texts given as fields of the bar are told to a screen reader when they change, unless the bar is quiet.";
        part splits, "Split view", (720, 420), "Two sides, one of a fixed length and the other with what is left, and what the app wants between them. Drag the division, or go to it with Tab and use the arrows, Home and End; two clicks bring back how it was. A side may be another split view, as the notes under the slide.";
        part side_bars, "Side bar, rail, task pane and navigation bar", (900, 0), "The first one has levels, counts and sections that fold. The others are the shapes a screen may need.";
    }
    "Ribbon" {
        window ribbon, "Ribbon and movable toolbars", (1080, 560), "The button at the end of the tabs, or Ctrl+F1, turns the ribbon into toolbars and back. Take a toolbar by its handle to another place, to any side of the window, or leave it over the letter; two clicks on the handle do that too, and Enter on it lets the arrows carry it. The button beside the last one, or the right button, tells which toolbars are seen and locks them: then the ones of a row are one. The fonts and the styles are drawn by the app, which also answers what the table opens. File is a screen of the app.";
    }
    "Overlays" {
        part menus, "Menus", (720, 380), "Submenus, check marks, shortcuts and disabled entries. The square button is the overflow menu. The last one asks for the baseline look, which Material still has beside the vertical menu; in the other themes it is as the first.";
        part dialogs, "Dialogs", (720, 320), "The shape gives the order and the arrangement of the buttons. It is data: the app, or the host, chooses it. One with controls in it can be given a width, and is never higher than the window: a scrolling area in it takes what is left.";
        part dialogs_open, "Dialog that stays open", (720, 380), "The window below can be used while it is open. It is carried by its title.";
        part snackbars, "Snackbar", (720, 180), "With an action, it stays until it is dismissed. Tab goes to it, and Escape closes it.";
    }
    "Windows" {
        window window, "Window", (720, 420), "The frame, the title bar and the window buttons come from the frame theme; the rest, from the theme of the controls.";
        window window_notes, "Notes", (1080, 560), "Flat panes with a line between them, up to the top of the window. The side bar has levels, counts and folding; the list, three lines.";
        window window_editor, "Editor with inspector", (1080, 560), "The last button of the bar hides the inspector, and the page takes its place. The filter stays at the bottom of the side bar.";
        window window_files, "Files", (1080, 620), "The bar is over the card, in the row of the window buttons: no title bar is needed. The frames up to Windows 7 always have one.";
        window window_cards, "Cards on one surface", (1080, 500), "Side bar and window are one surface, with the contents in cards. With the window buttons on the right the title bar is separate, because they would be half over a card; on macOS they are on the other side, and go into the bar of the first card when the side bar closes.";
        part settings, "Settings", (720, 0), "Many components together, to compare themes.";
    }
    "Motion" {
        part motion, "What moves", (720, 420), "All of it, or each sort alone: a sort that is on or off wins over the rest. How a thing moves is up to the theme, and the old systems hardly do.";
    }
    "Tokens" {
        part tokens, "Tokens from the app", (720, 0), "The app changes a value of the theme by its name; every component that uses it follows.";
    }
    "Right to left" {
        part hebrew, "Hebrew", (720, 0), "The window starts from the right, and so does each line of Hebrew. Numbers, brackets and Latin words keep their own order inside it, as do a path and a telephone number.";
        part arabic, "Arabic", (720, 0), "The letters join, also where a line breaks, and the digits are of both kinds. Direction, above, turns every example over, and these two back.";
    }
}
