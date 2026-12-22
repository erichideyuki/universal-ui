// SPDX-License-Identifier: MPL-2.0

//! The data of a choice, the same for every component that lists choices.

use alloc::string::String;

use crate::Icon;

/// One choice of a list, a select or a combo box. A drop-down list shows only
/// the first line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListItem {
    /// First line.
    pub label: String,
    /// Second line, dimmed.
    pub secondary: Option<String>,
    /// Icon before the text.
    pub icon: Option<Icon>,
    /// A disabled row cannot be chosen.
    pub enabled: bool,
}

impl ListItem {
    /// A row.
    pub fn new(label: &str) -> ListItem {
        ListItem { label: label.into(), secondary: None, icon: None, enabled: true }
    }

    /// Sets the second line; every row of the list gets the two-line height.
    pub fn secondary(mut self, text: &str) -> ListItem {
        self.secondary = Some(text.into());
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
