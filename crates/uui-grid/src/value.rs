// SPDX-License-Identifier: MPL-2.0

//! What a cell holds, where it comes from, and how it is written.

use alloc::borrow::Cow;
use alloc::string::String;
use alloc::vec::Vec;

use uui_pickers::{Date, DateFormat};

/// What a cell holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CellValue<'a> {
    /// Nothing.
    #[default]
    Empty,
    /// Not here yet: the source is fetching it. A bar is shown in its place; when it comes, the app
    /// tells with [`crate::Grid::refresh`].
    Pending,
    /// A text.
    Text(Cow<'a, str>),
    /// An exact decimal number: 1234.50 is `Number(123450, 2)`.
    Number(i64, u8),
    /// Yes or no.
    Bool(bool),
    /// A day.
    Date(Date),
}

impl<'a> From<&'a str> for CellValue<'a> {
    fn from(text: &'a str) -> CellValue<'a> {
        CellValue::Text(Cow::Borrowed(text))
    }
}

impl From<String> for CellValue<'_> {
    fn from(text: String) -> Self {
        CellValue::Text(Cow::Owned(text))
    }
}

impl From<i64> for CellValue<'_> {
    fn from(n: i64) -> Self {
        CellValue::Number(n, 0)
    }
}

impl From<i32> for CellValue<'_> {
    fn from(n: i32) -> Self {
        CellValue::Number(n.into(), 0)
    }
}

impl From<bool> for CellValue<'_> {
    fn from(on: bool) -> Self {
        CellValue::Bool(on)
    }
}

impl From<Date> for CellValue<'_> {
    fn from(day: Date) -> Self {
        CellValue::Date(day)
    }
}

/// Where the cells of a grid come from.
///
/// It is asked only for what is seen, and again at every paint: an answer has to be quick. One that has
/// to be fetched is answered with [`CellValue::Pending`], and noted by the source for the app to fetch.
pub trait GridSource {
    /// How many rows there are.
    fn rows(&self) -> usize;

    /// The value of a cell. `column` is the place of the column in the list the grid was made with.
    fn value(&self, row: usize, column: usize) -> CellValue<'_>;
}

/// Rows in memory; a cell that is missing is empty.
impl GridSource for Vec<Vec<CellValue<'static>>> {
    fn rows(&self) -> usize {
        self.len()
    }

    fn value(&self, row: usize, column: usize) -> CellValue<'_> {
        match self.get(row).and_then(|r| r.get(column)) {
            Some(CellValue::Text(text)) => CellValue::Text(Cow::Borrowed(text)),
            Some(other) => other.clone(),
            None => CellValue::Empty,
        }
    }
}

/// How the values are written; the app gives the user's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formats {
    /// Between the whole part of a number and the rest.
    pub decimal: char,
    /// Between each three digits of the whole part, in the columns that ask for it.
    pub group: char,
    /// Dates.
    pub date: DateFormat,
    /// A yes, also for assistive technology where a mark is drawn.
    pub yes: String,
    /// A no.
    pub no: String,
}

impl Default for Formats {
    fn default() -> Formats {
        Formats { decimal: '.', group: ',', date: DateFormat::default(), yes: "Yes".into(), no: "No".into() }
    }
}

impl Formats {
    /// `units` with `places` of them after the point, written with `show` places: more are rounded, half away from zero.
    pub fn number(&self, units: i64, places: u8, show: Option<u8>, grouped: bool) -> String {
        let (places, show) = (usize::from(places), usize::from(show.unwrap_or(places)));
        let mut n = u128::from(units.unsigned_abs());
        if show < places {
            // past these places nothing is left of any number
            let by = 10u128.checked_pow((places - show) as u32).unwrap_or(u128::MAX);
            n = n / by + u128::from(n % by >= by.div_ceil(2));
        }
        let kept = places.min(show);
        let digits = alloc::format!("{n:0>width$}", width = kept + 1);
        let (whole, rest) = digits.split_at(digits.len() - kept);
        let mut out = String::new();
        if units < 0 && n != 0 {
            out.push('-');
        }
        for (i, c) in whole.chars().enumerate() {
            if grouped && i > 0 && (whole.len() - i).is_multiple_of(3) {
                out.push(self.group);
            }
            out.push(c);
        }
        if show > 0 {
            out.push(self.decimal);
            out.push_str(rest);
            out.extend(core::iter::repeat_n('0', show - kept));
        }
        out
    }

    /// The text of a value; `show` and `grouped` are for numbers.
    pub fn write<'a>(&'a self, value: &'a CellValue<'_>, show: Option<u8>, grouped: bool) -> Cow<'a, str> {
        match value {
            CellValue::Empty | CellValue::Pending => Cow::Borrowed(""),
            CellValue::Text(text) => Cow::Borrowed(text),
            CellValue::Number(units, places) => Cow::Owned(self.number(*units, *places, show, grouped)),
            CellValue::Bool(on) => Cow::Borrowed(if *on { &self.yes } else { &self.no }),
            CellValue::Date(day) => Cow::Owned(self.date.write(*day)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_exact() {
        let f = Formats::default();
        let br = Formats { decimal: ',', group: '.', ..Formats::default() };
        for (units, places, show, grouped, text) in [
            (0, 0, None, true, "0"),
            (5, 2, None, false, "0.05"),
            (-5, 2, Some(1), false, "-0.1"),
            (-4, 2, Some(1), false, "0.0"),
            (123_456_789, 2, None, true, "1,234,567.89"),
            (999, 3, Some(2), false, "1.00"),
            (12, 0, Some(2), true, "12.00"),
            (100, 0, None, true, "100"),
            (i64::MIN, 0, None, false, "-9223372036854775808"),
            (i64::MAX, 255, Some(0), false, "0"),
        ] {
            assert_eq!(f.number(units, places, show, grouped), text);
        }
        assert_eq!(br.number(-123_456, 2, None, true), "-1.234,56");
    }
}
