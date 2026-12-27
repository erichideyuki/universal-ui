// SPDX-License-Identifier: MPL-2.0

//! The rows that will be in view, found before the others are in order: one pass tells how many go before a row, and
//! keeps those nearest to it.

use alloc::vec::Vec;
use core::cmp::Ordering;

/// What to look for: the rows around one, or the first ones, and how many are in view.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Look {
    pub around: Option<usize>,
    pub rows: usize,
}

/// Rows that follow each other in the new order, from a place on.
#[derive(Clone, Debug)]
pub(crate) struct Page {
    pub first: usize,
    pub rows: Vec<u32>,
}

impl Page {
    pub fn row(&self, place: usize) -> Option<usize> {
        self.rows.get(place.checked_sub(self.first)?).map(|r| *r as usize)
    }
    pub fn place(&self, row: usize) -> Option<usize> {
        self.rows.iter().position(|r| *r as usize == row).map(|at| self.first + at)
    }
}

/// The nearest ones so far, by where they are in the order there was.
#[derive(Default)]
pub(crate) struct Nearest {
    around: Option<usize>,
    rows: usize,
    /// How many go before the one looked for.
    before: usize,
    /// In order: the last ones before it, and it with those after it.
    below: Vec<usize>,
    above: Vec<usize>,
}

impl Nearest {
    pub fn new(around: Option<usize>, rows: usize) -> Nearest {
        Nearest { around, rows, ..Nearest::default() }
    }

    /// Looks at some rows, in the order there was. `order` compares two by their values; those that are alike stay as they were.
    pub fn see(&mut self, part: core::ops::Range<usize>, order: impl Fn(usize, usize) -> Ordering) {
        let goes_before = |a: usize, b: usize| order(a, b).then(a.cmp(&b)) == Ordering::Less;
        for at in part {
            if self.around.is_some_and(|x| x != at && goes_before(at, x)) {
                self.before += 1;
                if self.below.len() < self.rows || goes_before(self.below[0], at) {
                    let to = self.below.partition_point(|b| goes_before(*b, at));
                    self.below.insert(to, at);
                    if self.below.len() > self.rows {
                        self.below.remove(0);
                    }
                }
            } else if self.above.len() < self.rows || self.above.last().is_some_and(|last| goes_before(at, *last)) {
                let to = self.above.partition_point(|a| goes_before(*a, at));
                self.above.insert(to, at);
                self.above.truncate(self.rows);
            }
        }
    }

    /// The same by keys in 32 bits, of which nearly all are told apart from what is kept by one look.
    pub fn see_keys(&mut self, part: core::ops::Range<usize>, keys: &[u32], told: impl Fn(u32) -> u32) {
        let key = |at: usize| told(keys[at]);
        let order = |a: usize, b: usize| key(a).cmp(&key(b));
        // a later one with the same key goes after those that are kept, so it has to be smaller than the last of them
        let last = |near: &Nearest| if near.above.len() < near.rows { u32::MAX } else { near.above.last().map_or(u32::MAX, |a| key(*a)) };
        let first = |near: &Nearest| if near.below.len() < near.rows { 0 } else { near.below.first().map_or(0, |b| key(*b)) };
        let around = self.around.map(key);
        let (mut most, mut least) = (last(self), first(self));
        for (at, own) in part.clone().zip(&keys[part]) {
            let own = told(*own);
            match around {
                Some(x) if own < x => {
                    if own < least {
                        self.before += 1;
                        continue;
                    }
                }
                _ if own >= most && around != Some(own) => continue,
                _ => {}
            }
            self.see(at..at + 1, order);
            (most, least) = (last(self), first(self));
        }
    }

    /// `row` tells which one is at a place of the order there was.
    pub fn page(self, row: impl Fn(usize) -> u32) -> Page {
        Page { first: self.before - self.below.len(), rows: self.below.into_iter().chain(self.above).map(row).collect() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_that_of_the_whole_order() {
        let values: Vec<u32> = (0..3000u32).map(|i| i.wrapping_mul(2_654_435_761) >> 25).collect();
        let mut whole: Vec<u32> = (0..3000).collect();
        whole.sort_by_key(|r| values[*r as usize]);
        for around in [None, Some(0), Some(2999), Some(1234), Some(whole[0] as usize), Some(whole[2999] as usize)] {
            for rows in [1, 7, 40] {
                let mut near = Nearest::new(around, rows);
                (0..3000).step_by(700).for_each(|from| near.see(from..(from + 700).min(3000), |a, b| values[a].cmp(&values[b])));
                let page = near.page(|at| at as u32);
                let mut quick = Nearest::new(around, rows);
                (0..3000).step_by(700).for_each(|from| quick.see_keys(from..(from + 700).min(3000), &values, |k| k));
                let quick = quick.page(|at| at as u32);
                assert_eq!((quick.first, &quick.rows), (page.first, &page.rows));
                assert_eq!(page.rows, whole[page.first..][..page.rows.len()], "{around:?}, {rows}");
                if let Some(row) = around {
                    let place = whole.iter().position(|r| *r as usize == row).unwrap();
                    assert_eq!((page.place(row), page.row(place)), (Some(place), Some(row)));
                    // enough on both sides, or up to the ends
                    assert!(page.first == place.saturating_sub(rows) && page.first + page.rows.len() == (place + rows).min(3000));
                } else {
                    assert_eq!((page.first, page.rows.len()), (0, rows));
                }
            }
        }
    }
}
