// SPDX-License-Identifier: MPL-2.0

//! Which rows are shown.

use alloc::borrow::Cow;
use alloc::boxed::Box;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use core::cell::RefCell;
use core::cmp::Ordering;

use uui_core::Words;

use crate::arrange::{Lent, compare, in_column};
use crate::column::{ColumnKind, GridColumn};
use crate::fold::Needle;
use crate::value::{CellValue, Formats, GridSource};

/// What is asked of a value. Texts are compared without case and accents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Test {
    /// The same value; of a text, the text that is shown.
    Is(CellValue<'static>),
    /// Before it, or less.
    Less(CellValue<'static>),
    /// The same or less.
    AtMost(CellValue<'static>),
    /// After it, or more.
    More(CellValue<'static>),
    /// The same or more.
    AtLeast(CellValue<'static>),
    /// From one to the other, both included.
    Between(CellValue<'static>, CellValue<'static>),
    /// One of these, as a sort by the column takes them for alike.
    OneOf(Vec<CellValue<'static>>),
    /// The text that is shown has this in it.
    Contains(String),
    /// It starts with this.
    StartsWith(String),
    /// It ends with this.
    EndsWith(String),
    /// There is nothing in the cell.
    Blank,
}

/// The rows a grid shows: those that pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Filter {
    /// What a column has to be.
    Column(usize, Test),
    /// Not this.
    Not(Box<Filter>),
    /// All of these.
    All(Vec<Filter>),
    /// One of these at least.
    Any(Vec<Filter>),
}

impl Filter {
    /// Rows that do not pass this one.
    #[allow(clippy::should_implement_trait)]
    pub fn not(self) -> Filter {
        Filter::Not(Box::new(self))
    }

    /// How many values of a column are told by name.
    const TOLD: usize = 3;

    /// It in words, with the titles of the columns: `(City contains "Paulo")`.
    pub(crate) fn told(&self, columns: &[GridColumn], formats: &Formats, words: &Words) -> String {
        let join = |all: &[Filter], word: &str| {
            let each: Vec<String> = all.iter().map(|f| f.told(columns, formats, words)).collect();
            if each.len() == 1 { each.concat() } else { format!("({})", each.join(&format!(" {word} "))) }
        };
        let (c, test) = match self {
            Filter::Not(f) => {
                return match &**f {
                    // as it was typed
                    Filter::Column(c, Test::Is(v)) if columns.get(*c).is_some() => format!("({} <> {})", columns[*c].title, quoted(&columns[*c], formats, v)),
                    f => format!("{} {}", words.not, f.told(columns, formats, words)),
                };
            }
            Filter::All(all) => return join(all, &words.and),
            Filter::Any(all) => return join(all, &words.or),
            Filter::Column(c, test) => (*c, test),
        };
        let Some(column) = columns.get(c) else { return String::new() };
        let (title, value) = (&column.title, |v: &CellValue<'_>| quoted(column, formats, v));
        match test {
            Test::Is(v) => format!("({title} = {})", value(v)),
            Test::Less(v) => format!("({title} < {})", value(v)),
            Test::AtMost(v) => format!("({title} <= {})", value(v)),
            Test::More(v) => format!("({title} > {})", value(v)),
            Test::AtLeast(v) => format!("({title} >= {})", value(v)),
            Test::Between(a, b) => format!("({title} {}..{})", value(a), value(b)),
            Test::OneOf(all) if all.len() == 1 => format!("({title} = {})", value(&all[0])),
            Test::OneOf(all) => {
                let told: Vec<String> = all.iter().take(Filter::TOLD).map(value).collect();
                let more = all.len().saturating_sub(Filter::TOLD);
                let more = if more > 0 { format!(", {more} {}", words.others) } else { String::new() };
                format!("({title} {} {}{more})", words.is_one_of, told.join(", "))
            }
            Test::Contains(t) => format!("({title} {} \"{t}\")", words.contains),
            Test::StartsWith(t) => format!("({title} {} \"{t}\")", words.starts_with),
            Test::EndsWith(t) => format!("({title} {} \"{t}\")", words.ends_with),
            Test::Blank => format!("({title} {})", words.is_blank),
        }
    }

    /// What a user typed for a column, as the row of filters takes it; `None` when it says nothing, or not yet
    /// something that can be asked.
    ///
    /// `=`, `<>`, `<`, `<=`, `>` and `>=` go before a value, and `10..20` is from one to the other. Without them a text is looked
    /// for inside the texts, and a number or a day has to be the same.
    pub fn typed(column: usize, kind: ColumnKind, formats: &Formats, text: &str) -> Option<Filter> {
        let text = text.trim();
        let value = |t: &str| -> Option<CellValue<'static>> {
            let t = t.trim();
            match kind {
                ColumnKind::Text => (!t.is_empty()).then(|| CellValue::from(String::from(t))),
                ColumnKind::Number => number(formats, t),
                ColumnKind::Date => formats.date.read(t).map(CellValue::Date),
                ColumnKind::Check => {
                    // the first letters of the word are enough
                    let is = |word: &str| !t.is_empty() && Needle::new(t).starts(word);
                    if is(&formats.yes) { Some(true.into()) } else { is(&formats.no).then(|| false.into()) }
                }
            }
        };
        let test = if let Some(rest) = text.strip_prefix("<>") {
            return Some(Filter::Column(column, Test::Is(value(rest)?)).not());
        } else if let Some(rest) = text.strip_prefix("<=") {
            Test::AtMost(value(rest)?)
        } else if let Some(rest) = text.strip_prefix(">=") {
            Test::AtLeast(value(rest)?)
        } else if let Some(rest) = text.strip_prefix('<') {
            Test::Less(value(rest)?)
        } else if let Some(rest) = text.strip_prefix('>') {
            Test::More(value(rest)?)
        } else if let Some(rest) = text.strip_prefix('=') {
            Test::Is(value(rest)?)
        } else if let Some((a, b)) = text.split_once("..")
            && let (Some(a), Some(b)) = (value(a), value(b))
        {
            Test::Between(a, b)
        } else if kind == ColumnKind::Text {
            Test::Contains((!text.is_empty()).then(|| text.into())?)
        } else {
            Test::Is(value(text)?)
        };
        Some(Filter::Column(column, test))
    }
}

/// A value as the column shows it, a text between quotes.
fn quoted(column: &GridColumn, formats: &Formats, value: &CellValue<'_>) -> String {
    let text = column.text(formats, value);
    if matches!(value, CellValue::Text(_)) { format!("\"{text}\"") } else { text }
}

/// A number as a user writes it, with the marks of the formats.
fn number(formats: &Formats, text: &str) -> Option<CellValue<'static>> {
    let (minus, text) = text.strip_prefix('-').map_or((false, text), |t| (true, t));
    let (mut units, mut places, mut after, mut any) = (0i64, 0u8, false, false);
    for c in text.chars() {
        if let Some(d) = c.to_digit(10) {
            units = units.checked_mul(10)?.checked_add(d.into())?;
            places = places.checked_add(after.into())?;
            any = true;
        } else if c == formats.decimal && !after {
            after = true;
        } else if c != formats.group || after {
            return None;
        }
    }
    any.then_some(CellValue::Number(if minus { -units } else { units }, places))
}

/// A filter ready to be asked many times.
pub(crate) enum Ready {
    Pass,
    Is(usize, CellValue<'static>),
    IsText(usize, Needle),
    Range(usize, Option<(CellValue<'static>, bool)>, Option<(CellValue<'static>, bool)>),
    /// In their order, with what is known of the texts that the source lends.
    OneOf(usize, Vec<CellValue<'static>>, Box<RefCell<Lent<bool>>>),
    /// With what is known of the texts that the source lends.
    Contains(usize, Needle, Box<RefCell<Lent<bool>>>),
    Starts(usize, Needle),
    Ends(usize, Needle),
    Blank(usize),
    Not(Box<Ready>),
    All(Vec<Ready>),
    Any(Vec<Ready>),
}

impl Ready {
    pub fn new(filter: &Filter) -> Ready {
        let all = |f: &[Filter]| f.iter().map(Ready::new).collect();
        match filter {
            Filter::Not(f) => Ready::Not(Box::new(Ready::new(f))),
            Filter::All(f) => Ready::All(all(f)),
            Filter::Any(f) => Ready::Any(all(f)),
            Filter::Column(c, test) => match test {
                Test::Is(CellValue::Text(t)) => Ready::IsText(*c, Needle::new(t)),
                Test::Is(v) => Ready::Is(*c, v.clone()),
                Test::Less(v) => Ready::Range(*c, None, Some((v.clone(), false))),
                Test::AtMost(v) => Ready::Range(*c, None, Some((v.clone(), true))),
                Test::More(v) => Ready::Range(*c, Some((v.clone(), false)), None),
                Test::AtLeast(v) => Ready::Range(*c, Some((v.clone(), true)), None),
                Test::Between(a, b) => Ready::Range(*c, Some((a.clone(), true)), Some((b.clone(), true))),
                Test::OneOf(v) => {
                    let mut all = v.clone();
                    all.sort_by(compare);
                    Ready::OneOf(*c, all, Box::default())
                }
                Test::Contains(t) => Ready::Contains(*c, Needle::new(t), Box::default()),
                Test::StartsWith(t) => Ready::Starts(*c, Needle::new(t)),
                Test::EndsWith(t) => Ready::Ends(*c, Needle::new(t)),
                Test::Blank => Ready::Blank(*c),
            },
        }
    }

    /// Rows with this in one of the columns that are searched.
    pub fn search(columns: &[GridColumn], text: &str) -> Ready {
        let needle = Needle::new(text);
        if needle.is_empty() {
            return Ready::Pass;
        }
        Ready::Any(columns.iter().enumerate().filter(|(_, c)| c.filterable).map(|(i, _)| Ready::Contains(i, needle.clone(), Box::default())).collect())
    }

    /// Both; one that always passes costs nothing.
    pub fn and(self, other: Ready) -> Ready {
        match (self, other) {
            (Ready::Pass, one) | (one, Ready::Pass) => one,
            (a, b) => Ready::All([a, b].into()),
        }
    }

    pub fn always(&self) -> bool {
        matches!(self, Ready::Pass)
    }

    /// The texts of the source may be others from here on.
    pub fn forget(&mut self) {
        match self {
            Ready::Contains(_, _, lent) | Ready::OneOf(_, _, lent) => *lent.get_mut() = Lent::default(),
            Ready::Not(f) => f.forget(),
            Ready::All(f) | Ready::Any(f) => f.iter_mut().for_each(Ready::forget),
            _ => {}
        }
    }

    pub fn takes(&self, data: &Data<'_>, row: usize) -> bool {
        let text = |c: usize, ask: &dyn Fn(&str) -> bool| {
            let Some(column) = data.columns.get(c) else { return false };
            match data.source.value(row, c) {
                CellValue::Empty | CellValue::Pending => false,
                CellValue::Text(t) if !column.writes() => ask(&t),
                value => ask(&column.text(data.formats, &value)),
            }
        };
        let value = |c: usize| if c < data.columns.len() { data.source.value(row, c) } else { CellValue::Empty };
        match self {
            Ready::Pass => true,
            Ready::Is(c, v) => compare(&value(*c), v) == Ordering::Equal,
            Ready::IsText(c, n) => text(*c, &|t| n.is(t)),
            Ready::Range(c, from, to) => {
                let v = value(*c);
                if let CellValue::Number(n, p) = v {
                    // the most common one: an end with as many places, or none
                    let end = |end: &Option<(CellValue<'static>, bool)>| match end {
                        None => Some(None),
                        Some((CellValue::Number(m, q), with)) if *q == p => Some(Some((*m, *with))),
                        _ => None,
                    };
                    if let (Some(from), Some(to)) = (end(from), end(to)) {
                        return from.is_none_or(|(m, with)| n > m || with && n == m) && to.is_none_or(|(m, with)| n < m || with && n == m);
                    }
                }
                // nothing is neither more nor less, nor is a value of another sort
                let same = |other: &CellValue<'_>| core::mem::discriminant(&v) == core::mem::discriminant(other);
                let inside = |end: &Option<(CellValue<'static>, bool)>, side: Ordering| {
                    end.as_ref().is_none_or(|(end, with)| {
                        let o = compare(&v, end);
                        same(end) && (o == side || *with && o == Ordering::Equal)
                    })
                };
                inside(from, Ordering::Greater) && inside(to, Ordering::Less)
            }
            Ready::OneOf(c, all, lent) => {
                let v = value(*c);
                let known = if let CellValue::Text(Cow::Borrowed(t)) = v { lent.borrow().get(t) } else { None };
                known.unwrap_or_else(|| {
                    // as a sort by the column takes them, for its order may be of the app
                    let found = match data.columns.get(*c).and_then(|c| c.compares()) {
                        Some(own) => all.iter().any(|one| in_column(Some(own), &v, one) == Ordering::Equal),
                        None => all.binary_search_by(|one| compare(one, &v)).is_ok(),
                    };
                    if let CellValue::Text(Cow::Borrowed(t)) = v {
                        lent.borrow_mut().put(t, found);
                    }
                    found
                })
            }
            Ready::Contains(c, n, lent) => {
                if let Some(column) = data.columns.get(*c)
                    && !column.writes()
                    && let CellValue::Text(Cow::Borrowed(t)) = data.source.value(row, *c)
                {
                    let known = lent.borrow().get(t);
                    return known.unwrap_or_else(|| {
                        let found = n.find(t, 0).is_some();
                        lent.borrow_mut().put(t, found);
                        found
                    });
                }
                text(*c, &|t| n.find(t, 0).is_some())
            }
            Ready::Starts(c, n) => text(*c, &|t| n.starts(t)),
            Ready::Ends(c, n) => text(*c, &|t| n.ends(t)),
            Ready::Blank(c) => match value(*c) {
                CellValue::Empty | CellValue::Pending => true,
                CellValue::Text(t) => t.is_empty(),
                _ => false,
            },
            Ready::Not(f) => !f.takes(data, row),
            Ready::All(f) => f.iter().all(|f| f.takes(data, row)),
            Ready::Any(f) => f.iter().any(|f| f.takes(data, row)),
        }
    }
}

/// What is needed to read a row.
pub(crate) struct Data<'a> {
    pub source: &'a dyn GridSource,
    pub columns: &'a [GridColumn],
    pub formats: &'a Formats,
}
