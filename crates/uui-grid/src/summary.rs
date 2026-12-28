// SPDX-License-Identifier: MPL-2.0

//! Sums, averages, the smallest and the largest of the rows that are shown and of each group, in one pass over them.

use alloc::string::String;
use alloc::vec::Vec;
use core::cmp::Ordering;

use crate::arrange::in_column;
use crate::column::GridColumn;
use crate::filter::Data;
use crate::value::CellValue;

/// What is told of the values of a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SummaryKind {
    /// Its numbers together, exactly; without any it is 0.
    Sum,
    /// Their average, by how many numbers there are and not how many rows, with two places at least.
    Average,
    /// The smallest value, in the order the column is sorted by. Cells without a value do not count.
    Min,
    /// The largest one.
    Max,
    /// How many rows there are.
    Count,
}

/// A line under a column, for all the rows ([`crate::Grid::totals`]) or for each group ([`crate::Grid::group_summaries`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The column.
    pub column: usize,
    /// What is told of it.
    pub kind: SummaryKind,
    /// What is written before the value; `None` is the name of the kind, and an empty one leaves the value alone.
    pub label: Option<String>,
}

impl Summary {
    /// One of a column.
    pub fn new(column: usize, kind: SummaryKind) -> Summary {
        Summary { column, kind, label: None }
    }

    /// What is written before the value.
    pub fn label(mut self, label: &str) -> Summary {
        self.label = Some(label.into());
        self
    }
}

/// An answer, small: there is one for each group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Answer {
    Nothing,
    Number(i64, u8),
    /// The value of this row.
    Row(u32),
}

/// What is known so far of the values of a column.
#[derive(Clone, Copy, Debug, Default)]
struct Sofar {
    sum: i128,
    places: u8,
    numbers: u32,
    /// Past what can be told.
    lost: bool,
    least: Option<u32>,
    most: Option<u32>,
}

fn ten(places: u8) -> Option<i128> {
    10i128.checked_pow(places.into())
}

impl Sofar {
    #[inline(never)]
    fn add(&mut self, units: i128, places: u8, numbers: u32) {
        if self.numbers == 0 {
            self.places = places;
        }
        let units = if places == self.places {
            Some(units)
        } else if places < self.places {
            ten(self.places - places).and_then(|by| units.checked_mul(by))
        } else {
            let sum = ten(places - self.places).and_then(|by| self.sum.checked_mul(by));
            self.lost |= sum.is_none();
            (self.sum, self.places) = (sum.unwrap_or(0), places);
            Some(units)
        };
        match units.and_then(|u| self.sum.checked_add(u)) {
            Some(sum) => self.sum = sum,
            None => self.lost = true,
        }
        self.numbers += numbers;
    }

    #[inline(never)]
    fn answer(&self, kind: SummaryKind, rows: usize, column: &GridColumn) -> Answer {
        let row = |r: Option<u32>| r.map_or(Answer::Nothing, Answer::Row);
        match kind {
            SummaryKind::Count => Answer::Number(rows as i64, 0),
            SummaryKind::Min => row(self.least),
            SummaryKind::Max => row(self.most),
            _ if self.lost => Answer::Nothing,
            SummaryKind::Sum => small(self.sum, self.places),
            SummaryKind::Average if self.numbers == 0 => Answer::Nothing,
            SummaryKind::Average => {
                let places = self.places.max(column.decimals.unwrap_or(0)).max(2);
                let by = i128::from(self.numbers);
                ten(places - self.places).and_then(|t| self.sum.checked_mul(t)).map_or(Answer::Nothing, |units| small(rounded(units, by), places))
            }
        }
    }
}

/// Half away from zero.
fn rounded(units: i128, by: i128) -> i128 {
    units / by + if (units % by).abs() * 2 >= by { units.signum() } else { 0 }
}

/// With fewer places when it is too large for those it has.
fn small(mut units: i128, mut places: u8) -> Answer {
    loop {
        match i64::try_from(units) {
            Ok(units) => return Answer::Number(units, places),
            Err(_) if places == 0 => return Answer::Nothing,
            Err(_) => (units, places) = (rounded(units, 10), places - 1),
        }
    }
}

/// A column that is read, once for all that is asked of it.
#[derive(Clone, Copy, Debug)]
struct Want {
    column: usize,
    sum: bool,
    ends: bool,
}

/// The work of one pass.
#[derive(Debug, Default)]
pub(crate) struct Summing {
    wants: Vec<Want>,
    /// What is asked of each group, and of all: its place in `wants`.
    groups: Vec<(usize, SummaryKind)>,
    totals: Vec<(usize, SummaryKind)>,
    /// Of all the rows, and then of the group of each level that is being read.
    sofar: Vec<Vec<Sofar>>,
    /// Where the group of each level started, and which one comes next.
    since: Vec<usize>,
    next: Vec<usize>,
    /// By what is asked and then by level.
    pub answers: Vec<Vec<Vec<Answer>>>,
    pub all: Vec<Answer>,
}

impl Summing {
    pub fn new(groups: &[Summary], totals: &[Summary], columns: usize) -> Summing {
        let mut wants: Vec<Want> = Vec::new();
        let mut place = |s: &Summary| {
            let at = wants.iter().position(|w| w.column == s.column).unwrap_or_else(|| {
                wants.push(Want { column: s.column, sum: false, ends: false });
                wants.len() - 1
            });
            // one of a column that is not there has no values
            let there = s.column < columns;
            wants[at].sum |= there && matches!(s.kind, SummaryKind::Sum | SummaryKind::Average);
            wants[at].ends |= there && matches!(s.kind, SummaryKind::Min | SummaryKind::Max);
            (at, s.kind)
        };
        let (groups, totals) = (groups.iter().map(&mut place).collect(), totals.iter().map(&mut place).collect());
        Summing { wants, groups, totals, ..Summing::default() }
    }

    pub fn is_empty(&self) -> bool {
        self.groups.is_empty() && self.totals.is_empty()
    }

    /// Reads the rows of these places; `row` tells which ones they are, and `starts` where the groups of each level start. False without enough memory.
    pub fn read(&mut self, data: &Data<'_>, part: core::ops::Range<usize>, count: usize, row: impl Fn(usize) -> usize, starts: &[Vec<u32>]) -> bool {
        let levels = starts.len();
        if part.start == 0 {
            self.sofar = alloc::vec![alloc::vec![Sofar::default(); self.wants.len()]; levels + 1];
            (self.since, self.next) = (alloc::vec![0; levels], alloc::vec![1; levels]);
            self.answers = alloc::vec![alloc::vec![Vec::new(); levels]; self.groups.len()];
        }
        let start_of = |next: &[usize], level: usize| starts[level].get(next[level]).map(|s| *s as usize);
        let mut at = part.start;
        while at < part.end {
            // the groups that end here
            if let Some(outer) = (0..levels).find(|l| start_of(&self.next, *l) == Some(at))
                && !self.close(data, outer, at)
            {
                return false;
            }
            let end = levels.checked_sub(1).and_then(|l| start_of(&self.next, l)).unwrap_or(part.end).min(part.end);
            for (want, sofar) in self.wants.iter().zip(&mut self.sofar[levels]) {
                run(data, *want, sofar, (at..end).map(&row));
            }
            at = end;
        }
        if part.end == count {
            if count > 0 && levels > 0 && !self.close(data, 0, count) {
                return false;
            }
            let columns = data.columns;
            self.all = self.totals.iter().map(|(want, kind)| columns.get(self.wants[*want].column).map_or(Answer::Nothing, |c| self.sofar[0][*want].answer(*kind, count, c))).collect();
        }
        true
    }

    /// The groups of the levels from `outer` on end before the row `at`; each goes into the one around it.
    fn close(&mut self, data: &Data<'_>, outer: usize, at: usize) -> bool {
        for level in (outer..self.next.len()).rev() {
            let rows = at - self.since[level];
            for ((want, kind), answers) in self.groups.iter().zip(&mut self.answers) {
                if answers[level].try_reserve(1).is_err() {
                    return false;
                }
                let answer = data.columns.get(self.wants[*want].column).map_or(Answer::Nothing, |c| self.sofar[level + 1][*want].answer(*kind, rows, c));
                answers[level].push(answer);
            }
            for (i, want) in self.wants.iter().enumerate() {
                let inner = core::mem::take(&mut self.sofar[level + 1][i]);
                let around = &mut self.sofar[level][i];
                if inner.numbers > 0 {
                    around.add(inner.sum, inner.places, inner.numbers);
                }
                around.lost |= inner.lost;
                let value = |row: u32| data.source.value(row as usize, want.column);
                let better = |new: Option<u32>, old: Option<u32>, wanted: Ordering| match (new, old) {
                    (Some(n), Some(o)) if in_column(data.columns[want.column].compares(), &value(n), &value(o)) == wanted => Some(n),
                    (n, o) => o.or(n),
                };
                (around.least, around.most) = (better(inner.least, around.least, Ordering::Less), better(inner.most, around.most, Ordering::Greater));
            }
            self.since[level] = at;
            self.next[level] += 1;
        }
        true
    }
}

/// The values of a column in rows that follow each other. One copy of it is enough: there are many rows each time.
#[inline(never)]
fn run(data: &Data<'_>, want: Want, sofar: &mut Sofar, rows: impl Iterator<Item = usize>) {
    if !want.sum && !want.ends {
        return;
    }
    let read = |row: u32| data.source.value(row as usize, want.column);
    let (mut least, mut most) = (sofar.least.map(read), sofar.most.map(read));
    // of numbers with the places there are: 64 bits are enough for long, and an old processor has half of them at a time
    let (mut sum, mut numbers, mut usual) = (0i64, 0u32, (sofar.numbers > 0).then_some(sofar.places));
    for row in rows {
        let value = data.source.value(row, want.column);
        if want.sum && let CellValue::Number(units, places) = value {
            if usual == Some(places) && let Some(more) = sum.checked_add(units) {
                (sum, numbers) = (more, numbers + 1);
            } else {
                sofar.add(sum.into(), usual.unwrap_or(places), numbers);
                sofar.add(units.into(), places, 1);
                (sum, numbers, usual) = (0, 0, Some(sofar.places));
            }
        }
        if want.ends && !matches!(value, CellValue::Empty | CellValue::Pending) {
            let own = data.columns[want.column].compares();
            if most.as_ref().is_none_or(|m| in_column(own, &value, m) == Ordering::Greater) {
                (most, sofar.most) = (Some(value.clone()), Some(row as u32));
            }
            if least.as_ref().is_none_or(|l| in_column(own, &value, l) == Ordering::Less) {
                (least, sofar.least) = (Some(value), Some(row as u32));
            }
        }
    }
    if numbers > 0 {
        sofar.add(sum.into(), usual.unwrap_or(0), numbers);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_are_exact_and_averages_rounded() {
        let column = GridColumn::new("a");
        let of = |numbers: &[(i64, u8)], kind| {
            let mut s = Sofar::default();
            numbers.iter().for_each(|(n, p)| s.add((*n).into(), *p, 1));
            s.answer(kind, 7, &column)
        };
        assert_eq!(of(&[(1, 0), (25, 2), (-5, 1)], SummaryKind::Sum), Answer::Number(75, 2));
        assert_eq!(of(&[], SummaryKind::Sum), Answer::Number(0, 0));
        assert_eq!(of(&[], SummaryKind::Average), Answer::Nothing);
        assert_eq!(of(&[(1, 0), (1, 0), (0, 0)], SummaryKind::Average), Answer::Number(67, 2));
        assert_eq!(of(&[(-1, 0), (-1, 0), (0, 0)], SummaryKind::Average), Answer::Number(-67, 2));
        assert_eq!(of(&[(1, 3), (2, 3)], SummaryKind::Average), Answer::Number(2, 3));
        assert_eq!(of(&[], SummaryKind::Count), Answer::Number(7, 0));
        // past what a number can be: a place less, or nothing
        assert_eq!(of(&[(i64::MAX, 1), (i64::MAX, 1)], SummaryKind::Sum), Answer::Number(1_844_674_407_370_955_161, 0));
        assert_eq!(of(&[(i64::MAX, 0), (i64::MAX, 0)], SummaryKind::Sum), Answer::Nothing);
        assert_eq!(of(&[(i64::MAX, 0), (1, 255)], SummaryKind::Sum), Answer::Nothing);
    }
}
