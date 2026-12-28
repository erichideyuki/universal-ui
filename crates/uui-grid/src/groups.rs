// SPDX-License-Identifier: MPL-2.0

//! The groups of the rows that are shown: where each one starts, which are open, and what each line of the grid is.

use alloc::collections::BTreeSet;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::ops::Range;

use crate::arrange::Sort;
use crate::summary::{Answer, Summary};

/// What a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Line {
    /// The one that stands for a group: its level, from 0, and which one of the level it is.
    Group(usize, usize),
    /// A row, by its place among those that are shown without groups.
    Row(usize),
}

/// The line of a group that is seen.
#[derive(Clone, Copy, Debug)]
struct Head {
    place: u32,
    level: u32,
    at: u32,
}

/// The groups of each level cover all the rows, so where one ends is where the next one starts. It takes 4 bytes for each group,
/// and 12 for each one that is seen.
#[derive(Clone, Debug, Default)]
pub(crate) struct Groups {
    /// The columns, the outermost first.
    pub by: Vec<Sort>,
    starts: Vec<Vec<u32>>,
    rows: usize,
    /// So many levels are open, but for the groups in `turned`, which are the other way.
    open: usize,
    turned: BTreeSet<(usize, usize)>,
    heads: Vec<Head>,
    lines: usize,
    /// What is told of each group, and the answers: by that, by level, and by group.
    pub summaries: Vec<Summary>,
    pub answers: Vec<Vec<Vec<Answer>>>,
}

impl Groups {
    /// `starts` has the first row of each group, for each level.
    pub fn new(by: Vec<Sort>, starts: Vec<Vec<u32>>, rows: usize) -> Groups {
        Groups { by, starts, rows, ..Groups::default() }
    }

    /// With what is told of each one.
    pub fn telling(self, summaries: Vec<Summary>, answers: Vec<Vec<Vec<Answer>>>) -> Groups {
        Groups { summaries, answers, ..self }
    }

    /// Which ones are open; the lines are others then.
    pub fn unfold(&mut self, open: usize, turned: BTreeSet<(usize, usize)>) {
        (self.open, self.turned) = (open, turned);
        self.heads.clear();
        self.lines = 0;
        let all = 0..self.starts.first().map_or(0, Vec::len);
        self.lay(0, all);
        self.heads.shrink_to_fit();
    }

    fn lay(&mut self, level: usize, all: Range<usize>) {
        for at in all {
            self.heads.push(Head { place: self.lines as u32, level: level as u32, at: at as u32 });
            self.lines += 1;
            if !self.is_open(level, at) {
                continue;
            }
            if level + 1 < self.by.len() {
                self.lay(level + 1, self.inner(level, at));
            } else {
                self.lines += self.span(level, at).len();
            }
        }
    }

    pub fn lines(&self) -> usize {
        self.lines
    }

    pub fn is_open(&self, level: usize, at: usize) -> bool {
        (level < self.open) != self.turned.contains(&(level, at))
    }

    /// How many there are of a level.
    pub fn count(&self, level: usize) -> usize {
        self.starts.get(level).map_or(0, Vec::len)
    }

    /// The rows of a group.
    pub fn span(&self, level: usize, at: usize) -> Range<usize> {
        let all = &self.starts[level];
        all[at] as usize..all.get(at + 1).map_or(self.rows, |next| *next as usize)
    }

    /// The groups right inside of one.
    fn inner(&self, level: usize, at: usize) -> Range<usize> {
        let (span, all) = (self.span(level, at), &self.starts[level + 1]);
        let before = |row: usize| all.partition_point(|s| (*s as usize) < row);
        before(span.start)..before(span.end)
    }

    /// The group of a level that a row is in.
    pub fn of_row(&self, level: usize, row: usize) -> usize {
        self.starts[level].partition_point(|s| *s as usize <= row).saturating_sub(1)
    }

    pub fn line(&self, place: usize) -> Option<Line> {
        if place >= self.lines {
            return None;
        }
        let head = self.heads[self.heads.partition_point(|h| h.place as usize <= place).checked_sub(1)?];
        let (level, at) = (head.level as usize, head.at as usize);
        Some(match place - head.place as usize {
            0 => Line::Group(level, at),
            // only the rows of a group of the last level come after a line of a group
            past => Line::Row(self.span(level, at).start + past - 1),
        })
    }

    /// Where a line is, or the innermost group around it that is seen; true when it is the line itself.
    pub fn nearest(&self, line: Line) -> Option<(usize, bool)> {
        let (row, last) = match line {
            Line::Group(level, at) => (self.span(level, at).start, level),
            Line::Row(row) => (row, self.by.len().checked_sub(1)?),
        };
        // the outer ones have to be open
        let level = (0..last).find(|l| !self.is_open(*l, self.of_row(*l, row))).unwrap_or(last);
        let at = self.of_row(level, row);
        let order = |h: &Head| (self.starts[h.level as usize][h.at as usize] as usize, h.level as usize);
        let head = self.heads.binary_search_by_key(&(self.span(level, at).start, level), order).ok()?;
        let place = self.heads[head].place as usize;
        Some(match line {
            Line::Row(row) if level == last && self.is_open(level, at) => (place + 1 + row - self.span(level, at).start, true),
            Line::Group(..) => (place, level == last),
            Line::Row(_) => (place, false),
        })
    }

    pub fn place(&self, line: Line) -> Option<usize> {
        self.nearest(line).filter(|n| n.1).map(|n| n.0)
    }

    /// The group by its values from the outermost level on; `order` compares the value of a level for a row with the one looked for.
    /// The groups of a level are in the order of their values, unless `mixed`.
    pub fn find(&self, levels: usize, mixed: bool, order: impl Fn(usize, usize) -> Ordering) -> Option<(usize, usize)> {
        let mut all = 0..self.starts.first()?.len();
        let mut found = None;
        for level in 0..levels.min(self.by.len()) {
            if let Some((level, at)) = found {
                all = self.inner(level, at);
            }
            let starts = &self.starts[level][all.clone()];
            let at = if mixed {
                starts.iter().position(|s| order(level, *s as usize) == Ordering::Equal)?
            } else {
                let up = self.by[level].ascending;
                starts.binary_search_by(|s| { let o = order(level, *s as usize); if up { o } else { o.reverse() } }).ok()?
            };
            found = Some((level, all.start + at));
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn sample() -> Groups {
        let by = [0, 1].map(|column| Sort { column, ascending: true }).into();
        // 9 rows: a group of 5 with two inside, one of 1, and one of 3 with three inside
        Groups::new(by, vec![vec![0, 5, 6], vec![0, 2, 5, 6, 7, 8]], 9)
    }

    #[test]
    fn a_line_has_its_place_and_a_place_its_line() {
        for open in 0..3 {
            for turned in [vec![], vec![(0, 0)], vec![(0, 0), (0, 2), (1, 1)], vec![(1, 0), (1, 5)]] {
                let mut g = sample();
                g.unfold(open, turned.iter().copied().collect());
                // as a plain walk has them
                let mut plain = Vec::new();
                for top in 0..3 {
                    plain.push(Line::Group(0, top));
                    for sub in (0..6).filter(|s| g.is_open(0, top) && g.of_row(0, g.span(1, *s).start) == top) {
                        plain.push(Line::Group(1, sub));
                        plain.extend(g.span(1, sub).filter(|_| g.is_open(1, sub)).map(Line::Row));
                    }
                }
                assert_eq!((0..g.lines()).map(|p| g.line(p).unwrap()).collect::<Vec<_>>(), plain, "{open}, {turned:?}");
                assert_eq!(g.line(g.lines()), None);
                let all = (0..3).map(|i| Line::Group(0, i)).chain((0..6).map(|i| Line::Group(1, i))).chain((0..9).map(Line::Row));
                for line in all {
                    assert_eq!(g.place(line), plain.iter().position(|l| *l == line), "{line:?}, {open}, {turned:?}");
                    assert!(g.nearest(line).is_some());
                }
            }
        }
    }

    #[test]
    fn a_group_is_found_by_its_values() {
        let g = sample();
        let values = [[1, 1], [1, 1], [1, 4], [1, 4], [1, 4], [2, 1], [5, 1], [5, 2], [5, 3]];
        let find = |path: &[i32], mixed| g.find(path.len(), mixed, |level, row| values[row][level].cmp(&path[level]));
        for mixed in [false, true] {
            assert_eq!(find(&[1, 4], mixed), Some((1, 1)));
            assert_eq!(find(&[5, 3], mixed), Some((1, 5)));
            assert_eq!(find(&[5], mixed), Some((0, 2)));
            assert_eq!((find(&[2, 4], mixed), find(&[3], mixed), find(&[], mixed)), (None, None, None));
        }
        let none = Groups::new(g.by.clone(), vec![vec![], vec![]], 0);
        assert_eq!((none.find(1, false, |_, _| Ordering::Equal), none.line(0)), (None, None));
    }
}
