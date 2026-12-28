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

impl CellValue<'_> {
    /// The same with a text of its own.
    pub fn into_owned(self) -> CellValue<'static> {
        match self {
            CellValue::Empty => CellValue::Empty,
            CellValue::Pending => CellValue::Pending,
            CellValue::Text(text) => CellValue::Text(Cow::Owned(text.into_owned())),
            CellValue::Number(units, places) => CellValue::Number(units, places),
            CellValue::Bool(on) => CellValue::Bool(on),
            CellValue::Date(day) => CellValue::Date(day),
        }
    }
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

    /// What tells a row from all the others and stays the same when it goes to another place, as its number in a data base. With it the
    /// rows that are chosen are found again in other data; all the rows have one, or none.
    fn key(&self, row: usize) -> Option<u64> {
        let _ = row;
        None
    }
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
        let mut out = String::new();
        self.push_number(&mut out, units, places, show, grouped);
        out
    }

    /// The same at the end of a text. An old processor divides 32 bits at a time: with more, each digit would take a call.
    pub(crate) fn push_number(&self, out: &mut String, units: i64, places: u8, show: Option<u8>, grouped: bool) {
        let (places, show) = (usize::from(places), usize::from(show.unwrap_or(places)));
        let mut n = units.unsigned_abs();
        if show < places {
            // past these places nothing is left of any number
            n = 10u64.checked_pow((places - show) as u32).map_or(0, |by| n / by + u64::from(n % by >= by.div_ceil(2)));
        }
        let negative = units < 0 && n != 0;
        // from the last one
        let (mut digits, mut len) = ([0u8; 20], 0);
        let mut push = |mut part: u32, least: usize| {
            let from = len;
            while part > 0 || len - from < least {
                digits[len] = b'0' + (part % 10) as u8;
                part /= 10;
                len += 1;
            }
        };
        while n > u32::MAX.into() {
            push((n % 1_000_000_000) as u32, 9);
            n /= 1_000_000_000;
        }
        push(n as u32, 0);
        let kept = places.min(show);
        let total = len.max(kept + 1);
        let digit = |place: usize| if place < len { char::from(digits[place]) } else { '0' };
        out.reserve(total + total / 3 + 2 + show - kept);
        if negative {
            out.push('-');
        }
        for place in (kept..total).rev() {
            out.push(digit(place));
            if grouped && place > kept && (place - kept).is_multiple_of(3) {
                out.push(self.group);
            }
        }
        if show > 0 {
            out.push(self.decimal);
            (0..kept).rev().for_each(|place| out.push(digit(place)));
            out.extend(core::iter::repeat_n('0', show - kept));
        }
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
            (i64::MAX, 19, Some(0), false, "1"),
            (4_294_967_296, 0, None, true, "4,294,967,296"),
            (1_000_000_005, 9, None, false, "1.000000005"),
            (7_000_000_000_000_000_012, 3, Some(4), true, "7,000,000,000,000,000.0120"),
        ] {
            assert_eq!(f.number(units, places, show, grouped), text);
        }
        assert_eq!(br.number(-123_456, 2, None, true), "-1.234,56");
    }
}
