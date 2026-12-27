// SPDX-License-Identifier: MPL-2.0

//! The data of a choice, the same for every component that lists choices.

use alloc::string::String;

use crate::Icon;

/// A button at the end of a row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowAction {
    /// What it shows.
    pub icon: Icon,
    /// Its name for assistive technology.
    pub name: String,
    /// The number told in `Action::Command`.
    pub command: u32,
}

/// One choice of a list, a select or a combo box. A drop-down list shows only
/// the first line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    /// First line.
    pub label: String,
    /// A few words over the first line, dimmed: a category, a date.
    pub overline: Option<String>,
    /// Second line, dimmed.
    pub secondary: Option<String>,
    /// Third line, dimmed, with an optional icon before it.
    pub tertiary: Option<(Option<Icon>, String)>,
    /// Text at the end of the first line, dimmed: a date, a size.
    pub trailing: Option<String>,
    /// The first line stands out: a message not read, a title.
    pub strong: bool,
    /// Icon before the text.
    pub icon: Option<Icon>,
    /// Someone whose initials come before the text, in the place of the icon.
    pub person: Option<String>,
    /// Something else to do with it: a button at the end of the row.
    pub action: Option<RowAction>,
    /// A disabled row cannot be chosen.
    pub enabled: bool,
}

impl ListItem {
    /// A row.
    pub fn new(label: &str) -> ListItem {
        ListItem { label: label.into(), overline: None, person: None, action: None, secondary: None, tertiary: None, trailing: None, strong: false, icon: None, enabled: true }
    }

    /// Sets the second line; every row of the list gets the two-line height.
    pub fn secondary(mut self, text: &str) -> ListItem {
        self.secondary = Some(text.into());
        self
    }

    /// Sets the third line; every row of the list gets the three-line height.
    pub fn tertiary(mut self, icon: Option<Icon>, text: &str) -> ListItem {
        self.tertiary = Some((icon, text.into()));
        self
    }

    /// Sets the text at the end of the first line.
    pub fn trailing(mut self, text: &str) -> ListItem {
        self.trailing = Some(text.into());
        self
    }

    /// The first line in the strong text of the theme.
    pub fn strong(mut self) -> ListItem {
        self.strong = true;
        self
    }

    /// Sets the words over the first line; they count as one more line.
    pub fn overline(mut self, text: &str) -> ListItem {
        self.overline = Some(text.into());
        self
    }

    /// The initials of someone before the text.
    pub fn person(mut self, name: &str) -> ListItem {
        self.person = Some(name.into());
        self
    }

    /// A button at the end of the row, which emits `Command(command)`; `name` is told to assistive technology.
    pub fn action(mut self, icon: Icon, name: &str, command: u32) -> ListItem {
        self.action = Some(RowAction { icon, name: name.into(), command });
        self
    }

    /// Sets the icon.
    pub fn icon(mut self, icon: Icon) -> ListItem {
        self.icon = Some(icon);
        self
    }

    /// Enables or disables it.
    pub fn enabled(mut self, on: bool) -> ListItem {
        self.enabled = on;
        self
    }
}

impl From<&str> for ListItem {
    fn from(label: &str) -> ListItem {
        ListItem::new(label)
    }
}
