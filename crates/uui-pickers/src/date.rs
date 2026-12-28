// SPDX-License-Identifier: MPL-2.0

//! Dates of the proleptic Gregorian calendar, as whole numbers, and how they
//! are written.

use alloc::format;
use alloc::string::String;

/// A day of the Gregorian calendar, years 1 to 9999.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date {
    year: i32,
    month: u32,
    day: u32,
}

impl Date {
    /// First day that can be held.
    pub const MIN: Date = Date { year: 1, month: 1, day: 1 };
    /// Last day that can be held.
    pub const MAX: Date = Date { year: 9999, month: 12, day: 31 };

    /// A date that exists.
    pub fn new(year: i32, month: u32, day: u32) -> Option<Date> {
        let ok = (1..=9999).contains(&year) && (1..=12).contains(&month) && day >= 1 && day <= Self::length(year, month);
        ok.then_some(Date { year, month, day })
    }

    /// Days of a month.
    pub fn length(year: i32, month: u32) -> u32 {
        match month {
            2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
            2 => 28,
            4 | 6 | 9 | 11 => 30,
            _ => 31,
        }
    }

    /// The year.
    pub fn year(self) -> i32 {
        self.year
    }

    /// The month, 1 to 12.
    pub fn month(self) -> u32 {
        self.month
    }

    /// The day of the month, from 1.
    pub fn day(self) -> u32 {
        self.day
    }

    /// Days since 1970-01-01, the number the actions carry.
    pub fn days(self) -> i32 {
        // count in years that start in March, so that the leap day is last
        let y = if self.month <= 2 { self.year - 1 } else { self.year };
        let era = y.div_euclid(400);
        let of_era = y.rem_euclid(400);
        let month = (self.month as i32 + 9) % 12;
        let of_year = (153 * month + 2) / 5 + self.day as i32 - 1;
        era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
    }

    /// The date of a number of days since 1970-01-01, inside the limits.
    pub fn from_days(days: i32) -> Date {
        let z = days.clamp(Date::MIN.days(), Date::MAX.days()) + 719_468;
        let era = z.div_euclid(146_097);
        let of_era = z.rem_euclid(146_097);
        let years = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * years + years / 4 - years / 100);
        let month = (5 * of_year + 2) / 153;
        let day = (of_year - (153 * month + 2) / 5 + 1) as u32;
        let month = if month < 10 { month + 3 } else { month - 9 } as u32;
        Date { year: era * 400 + years + i32::from(month <= 2), month, day }
    }

    /// Day of the week: 0 is Monday.
    pub fn weekday(self) -> u32 {
        (self.days() + 3).rem_euclid(7) as u32
    }

    /// `by` days later.
    pub fn add_days(self, by: i32) -> Date {
        Date::from_days(self.days().saturating_add(by))
    }

    /// The same day `by` months later, or the last one of that month.
    pub fn add_months(self, by: i32) -> Date {
        let total = (self.year * 12 + self.month as i32 - 1).saturating_add(by).clamp(12, 9999 * 12 + 11);
        let (year, month) = (total / 12, (total % 12) as u32 + 1);
        Date { year, month, day: self.day.min(Self::length(year, month)) }
    }
}

/// Order of the three numbers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateOrder {
    /// Year, month, day.
    #[default]
    Ymd,
    /// Day, month, year.
    Dmy,
    /// Month, day, year.
    Mdy,
}

/// How a date is written; the app gives the user's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DateFormat {
    /// Order of the numbers.
    pub order: DateOrder,
    /// Character between them.
    pub separator: char,
}

impl Default for DateFormat {
    fn default() -> DateFormat {
        DateFormat { order: DateOrder::Ymd, separator: '-' }
    }
}

impl DateFormat {
    /// The date as text.
    pub fn write(self, d: Date) -> String {
        let (y, m, day) = ((d.year.unsigned_abs(), 4), (d.month, 2), (d.day, 2));
        let parts = match self.order {
            DateOrder::Ymd => [y, m, day],
            DateOrder::Dmy => [day, m, y],
            DateOrder::Mdy => [m, day, y],
        };
        let mut out = String::with_capacity(12);
        for (i, (number, digits)) in parts.into_iter().enumerate() {
            if i > 0 {
                out.push(self.separator);
            }
            // a grid writes many of them: the machinery of `format!` takes several times this
            let mut by = 10u32.pow(digits - 1);
            while by > 0 {
                out.push(char::from(b'0' + (number / by % 10) as u8));
                by /= 10;
            }
        }
        out
    }

    /// Reads three numbers in this order, with anything but digits between
    /// them; the year has four digits.
    pub fn read(self, text: &str) -> Option<Date> {
        let mut parts = text.trim().split(|c: char| !c.is_ascii_digit()).filter(|p| !p.is_empty());
        let (a, b, c) = (parts.next()?, parts.next()?, parts.next()?);
        if parts.next().is_some() {
            return None;
        }
        let (y, m, d) = match self.order {
            DateOrder::Ymd => (a, b, c),
            DateOrder::Dmy => (c, b, a),
            DateOrder::Mdy => (c, a, b),
        };
        if y.len() != 4 {
            return None;
        }
        Date::new(y.parse().ok()?, m.parse().ok()?, d.parse().ok()?)
    }

    /// The pattern, to tell the user what to type.
    pub fn pattern(self) -> String {
        let s = self.separator;
        match self.order {
            DateOrder::Ymd => format!("YYYY{s}MM{s}DD"),
            DateOrder::Dmy => format!("DD{s}MM{s}YYYY"),
            DateOrder::Mdy => format!("MM{s}DD{s}YYYY"),
        }
    }
}
