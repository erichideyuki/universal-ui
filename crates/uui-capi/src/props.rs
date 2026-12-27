// SPDX-License-Identifier: MPL-2.0

//! The properties by number, the same as in `include/uui.h`, and the bag where
//! the ones given to a component are kept.

use std::collections::BTreeMap;

macro_rules! props {
    ($($name:ident = $n:literal,)*) => {
        $(pub const $name: u32 = $n;)*
        /// Every number, with its name in the header.
        #[cfg(test)]
        pub const NAMES: &[(&str, u32)] = &[$((stringify!($name), $n)),*];
        pub fn known(prop: u32) -> bool {
            matches!(prop, $($n)|*)
        }
    };
}

props! {
    // texts
    TEXT = 1,
    NAME = 2,
    LABEL = 3,
    PLACEHOLDER = 4,
    HELPER = 5,
    ERROR = 6,
    ITEMS = 7,
    COLUMNS = 8,
    SELECTION = 9,
    // numbers
    ENABLED = 32,
    VISIBLE = 33,
    CHECKED = 34,
    VALUE = 35,
    MIN = 36,
    MAX = 37,
    STEP = 38,
    PAGE = 39,
    SELECTED = 40,
    VARIANT = 41,
    ICON = 42,
    DEFAULT = 43,
    OPEN = 44,
    BUSY = 45,
    READ_ONLY = 46,
    PASSWORD = 47,
    REQUIRED = 48,
    MAX_LENGTH = 49,
    ROWS = 50,
    WIDTH = 51,
    HEIGHT = 52,
    GROW = 53,
    MULTIPLE = 54,
    HORIZONTAL = 55,
    SEPARATORS = 56,
    BORDERLESS = 57,
    RESIZABLE = 58,
    TOGGLE = 59,
    REMOVABLE = 60,
    RESTRICTED = 61,
    TODAY = 62,
    TEXT_ROLE = 63,
    COLOR_ROLE = 64,
    WRAP = 65,
    ALIGN = 66,
    HEADING = 67,
    SORT = 68,
    FOCUSED = 69,
    GAP = 70,
    PAD = 71,
    CLICKABLE = 72,
    FIRST_WEEKDAY = 73,
    TOGGLED = 74,
    BUTTON_SIZE = 75,
    SQUARE = 76,
    BUTTON_WIDTH = 77,
    FAB_COLOR = 78,
    FAB_SIZE = 79,
    ELEVATED = 80,
    PERSON = 81,
    ROW_SURFACES = 82,
    ROW_MARK = 83,
    MARK_AT_END = 84,
    // of the surface, component 0
    THEME = 100,
    DARK = 101,
    ACCENT = 102,
    SCALE = 103,
    BACKGROUND = 104,
    ACTIVE = 105,
    INSET = 106,
    MOTION = 107,
    POPUP_OPEN = 108,
    DIRECTION = 109,
}

/// What a wrapper gave to a component, and what the user changed since.
#[derive(Clone, Default)]
pub struct Props {
    texts: BTreeMap<u32, String>,
    numbers: BTreeMap<u32, i32>,
}

impl Props {
    pub fn text(&self, prop: u32) -> &str {
        self.texts.get(&prop).map_or("", String::as_str)
    }

    pub fn int(&self, prop: u32) -> Option<i32> {
        self.numbers.get(&prop).copied()
    }

    pub fn on(&self, prop: u32) -> bool {
        self.int(prop).unwrap_or(0) != 0
    }

    /// An index, when it is one: -1 is none.
    pub fn index(&self, prop: u32) -> Option<usize> {
        self.int(prop).and_then(|v| usize::try_from(v).ok())
    }

    pub fn set_text(&mut self, prop: u32, text: &str) {
        self.texts.insert(prop, text.into());
    }

    pub fn set_int(&mut self, prop: u32, value: i32) {
        self.numbers.insert(prop, value);
    }

    pub fn set_index(&mut self, prop: u32, value: Option<usize>) {
        self.set_int(prop, value.and_then(|v| i32::try_from(v).ok()).unwrap_or(-1));
    }
}
