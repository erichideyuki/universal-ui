// SPDX-License-Identifier: MPL-2.0

//! The words the components say by themselves.

use alloc::string::String;

/// Every word that is not given by the app: names of the buttons a component
/// draws by itself, states told to assistive technology, messages. They start
/// in English; the app puts its own in [`crate::Env::words`], before building
/// the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// Closes a window, a dialog or a message.
    pub close: String,
    /// Opens what did not fit in a bar.
    pub more: String,
    /// Window button.
    pub minimize: String,
    /// Window button.
    pub maximize: String,
    /// Window button.
    pub restore: String,
    /// Window button.
    pub system_menu: String,
    /// Window button.
    pub help: String,
    /// Name of a menu bar the app gave none; the role is told after it.
    pub menu_bar: String,
    /// Name of a context menu the app gave none; the role is told after it.
    pub context_menu: String,
    /// Order of a column.
    pub ascending: String,
    /// Order of a column.
    pub descending: String,
    /// Opens and closes the side bar.
    pub toggle_navigation: String,
    /// To the previous screen.
    pub back: String,
    /// Empties a search field.
    pub clear: String,
    /// Takes a chip out of a field; the text of the chip is told after it.
    pub remove: String,
    /// What a chip that can be removed tells about its key.
    pub delete_removes: String,
    /// The day it is, in a calendar.
    pub today: String,
    /// Button of a calendar.
    pub previous_month: String,
    /// Button of a calendar.
    pub next_month: String,
    /// What was typed is no date.
    pub not_a_date: String,
    /// The date typed is not one of those accepted.
    pub date_out_of_range: String,
    /// In the place of a cell whose value did not come yet.
    pub loading: String,
    /// Name of a field that filters a column; the title of the column is told after it.
    pub filter: String,
    /// Name of the strip of a grid with the columns that group its rows.
    pub grouping: String,
    /// What it says while there is none.
    pub drag_to_group: String,
    /// The group of the rows without a value.
    pub blank: String,
    /// What a total is of the values of a column.
    pub sum: String,
    /// The same.
    pub average: String,
    /// The smallest value.
    pub least: String,
    /// The largest value.
    pub most: String,
    /// How many rows.
    pub count: String,
    /// Name of a list of the values of a column, and of what opens it; the title of the column is told after it.
    pub values_of: String,
    /// The first line of a list of values with boxes.
    pub select_all: String,
    /// Name of a field that looks for something in a list.
    pub search: String,
    /// Button that takes what was chosen.
    pub accept: String,
    /// Button that leaves all as it was.
    pub cancel: String,
    /// What the header of a column with a filter says.
    pub filtered: String,
    /// What the bar at the foot of a grid says while nothing is filtered.
    pub no_filter: String,
    /// Button that takes all the filters away.
    pub clear_filters: String,
    /// Between two filters that are asked together.
    pub and: String,
    /// Between two filters of which one is enough.
    pub or: String,
    /// Before a filter that is turned over.
    pub not: String,
    /// Between a column and a text that has to be in it.
    pub contains: String,
    /// The same, at its start.
    pub starts_with: String,
    /// The same, at its end.
    pub ends_with: String,
    /// Between a column and the values of which it may have any.
    pub is_one_of: String,
    /// After a column that has to be empty.
    pub is_blank: String,
    /// How many more there are than those that are told; the number goes before it.
    pub others: String,
}

impl Default for Words {
    fn default() -> Words {
        Words {
            close: "Close".into(),
            more: "More".into(),
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            system_menu: "System menu".into(),
            help: "Help".into(),
            menu_bar: "Application".into(),
            context_menu: "Context".into(),
            ascending: "ascending".into(),
            descending: "descending".into(),
            toggle_navigation: "Toggle navigation".into(),
            back: "Back".into(),
            clear: "Clear".into(),
            remove: "Remove".into(),
            delete_removes: "Delete removes it".into(),
            today: "Today".into(),
            previous_month: "Previous month".into(),
            next_month: "Next month".into(),
            not_a_date: "Not a date".into(),
            date_out_of_range: "Date out of range".into(),
            loading: "Loading".into(),
            filter: "Filter".into(),
            grouping: "Grouping".into(),
            drag_to_group: "Drag a column header here to group by it".into(),
            blank: "(Blank)".into(),
            sum: "Sum".into(),
            average: "Average".into(),
            least: "Min".into(),
            most: "Max".into(),
            count: "Count".into(),
            values_of: "Values of".into(),
            select_all: "(Select all)".into(),
            search: "Search".into(),
            accept: "OK".into(),
            cancel: "Cancel".into(),
            filtered: "Filtered".into(),
            no_filter: "No filter".into(),
            clear_filters: "Clear the filters".into(),
            and: "and".into(),
            or: "or".into(),
            not: "not".into(),
            contains: "contains".into(),
            starts_with: "starts with".into(),
            ends_with: "ends with".into(),
            is_one_of: "is one of".into(),
            is_blank: "is blank".into(),
            others: "more".into(),
        }
    }
}
