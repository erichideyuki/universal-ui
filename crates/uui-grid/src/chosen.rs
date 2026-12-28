// SPDX-License-Identifier: MPL-2.0

//! Which rows are chosen: a bit for each row of the source, and their keys where the source has them.

use alloc::vec::Vec;

use crate::value::GridSource;

#[derive(Clone, Debug, Default)]
pub(crate) struct Chosen {
    bits: Vec<u32>,
    count: usize,
    /// In order; for the rows to be found again in other data.
    keys: Vec<u64>,
}

impl Chosen {
    pub fn has(&self, row: usize) -> bool {
        self.bits.get(row / 32).is_some_and(|b| b >> (row % 32) & 1 != 0)
    }

    /// How many there are.
    pub fn len(&self) -> usize {
        self.count
    }

    pub fn set(&mut self, row: usize, on: bool) {
        if self.has(row) == on {
            return;
        }
        if self.bits.len() <= row / 32 {
            self.bits.resize(row / 32 + 1, 0);
        }
        self.bits[row / 32] ^= 1 << (row % 32);
        self.count = if on { self.count + 1 } else { self.count - 1 };
    }

    pub fn clear(&mut self) {
        *self = Chosen::default();
    }

    /// All of so many rows.
    pub fn all(&mut self, rows: usize) {
        self.clear();
        self.bits = alloc::vec![u32::MAX; rows / 32];
        if !rows.is_multiple_of(32) {
            self.bits.push((1 << (rows % 32)) - 1);
        }
        self.count = rows;
    }

    /// In the order of the source.
    pub fn rows(&self) -> impl Iterator<Item = usize> + '_ {
        self.bits.iter().enumerate().flat_map(|(i, b)| (0..32).filter(move |n| b >> n & 1 != 0).map(move |n| i * 32 + n))
    }

    /// Notes the keys of the rows, while they are the ones that were chosen.
    pub fn note(&mut self, source: &dyn GridSource) {
        if source.rows() == 0 || source.key(0).is_none() {
            return;
        }
        let mut keys: Vec<u64> = self.rows().filter_map(|row| source.key(row)).collect();
        keys.sort_unstable();
        self.keys = keys;
    }

    /// The same rows by their keys, wherever they are now, and the row of the key `one`. A source without keys keeps the numbers when
    /// `same`, and else nothing. A row that is not there is not chosen any more.
    pub fn find_again(&mut self, source: &dyn GridSource, one: Option<u64>, same: bool) -> Option<usize> {
        let (rows, old) = (source.rows(), core::mem::take(self));
        let keyed = rows > 0 && source.key(0).is_some();
        if !keyed {
            if same {
                old.rows().take_while(|r| *r < rows).for_each(|r| self.set(r, true));
            }
            return None;
        }
        let mut found = None;
        if !old.keys.is_empty() || one.is_some() {
            for row in 0..rows {
                let Some(key) = source.key(row) else { continue };
                if old.keys.binary_search(&key).is_ok() {
                    self.set(row, true);
                    self.keys.push(key);
                }
                if one == Some(key) {
                    found = Some(row);
                }
            }
            self.keys.sort_unstable();
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_of_them_are_as_many_one_by_one() {
        for count in [0, 1, 31, 32, 33, 100] {
            let (mut all, mut each) = (Chosen::default(), Chosen::default());
            all.all(count);
            (0..count).for_each(|r| each.set(r, true));
            assert_eq!((all.len(), all.rows().collect::<Vec<_>>()), (count, (0..count).collect()));
            assert!(each.rows().eq(all.rows()) && !all.has(count));
        }
    }
}
