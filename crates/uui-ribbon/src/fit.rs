// SPDX-License-Identifier: MPL-2.0

//! What gives way when there is no room (`docs/ribbon.md` §1.5). It takes widths
//! and gives answers: nothing is measured or painted here. What goes from top to bottom, as a toolbar
//! at a side, gives its heights.

use alloc::vec::Vec;
use core::ops::Range;

/// A tool, or a separator, and what it takes along its toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Item {
    /// What it takes.
    pub size: i32,
    /// It is only between two others.
    pub separator: bool,
}

/// What a toolbar takes along its row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bar {
    /// All that is not a tool: its handle and the space inside its border.
    pub fixed: i32,
    /// What its » takes, with the space before it.
    pub more: i32,
    /// Space between two tools.
    pub gap: i32,
    /// Its tools.
    pub items: Vec<Item>,
}

impl Bar {
    /// What it takes with its first `n` items; with fewer than all it has a ».
    pub fn size(&self, n: usize) -> i32 {
        let shown = self.items[..n].iter().map(|i| i.size).sum::<i32>() + self.gap * (n as i32 - 1).max(0);
        self.fixed + shown + if n < self.items.len() { self.more } else { 0 }
    }

    /// With one tool less, and no separator at the end.
    fn less(&self, n: usize) -> usize {
        let last = self.items[..n - 1].iter().rposition(|i| !i.separator);
        last.map_or(0, |i| i + 1)
    }
}

/// How many items each toolbar of a row shows in `room`: the longest one gives its last tool to its », over
/// and over; of two as long, the first. With no room at all only the » are left.
pub fn row(bars: &[Bar], gap: i32, room: i32) -> Vec<usize> {
    let mut shown: Vec<usize> = bars.iter().map(|b| b.items.len()).collect();
    let gaps = gap * (bars.len() as i32 - 1).max(0);
    loop {
        let sizes: Vec<i32> = bars.iter().zip(&shown).map(|(b, n)| b.size(*n)).collect();
        if sizes.iter().sum::<i32>() + gaps <= room {
            return shown;
        }
        let longest = (0..bars.len()).filter(|i| shown[*i] > 0).reduce(|a, b| if sizes[b] > sizes[a] { b } else { a });
        let Some(i) = longest else { return shown };
        shown[i] = bars[i].less(shown[i]);
    }
}

/// How much of a group a ribbon shows, each one with less than the one before.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// As the app wrote it.
    #[default]
    Full,
    /// Its large tools are as the others.
    Medium,
    /// Without the texts.
    Small,
    /// One button that opens it.
    Button,
    /// The same, without its text.
    Icon,
}

impl Level {
    /// Every one of them, in order.
    pub const ALL: [Level; 5] = [Level::Full, Level::Medium, Level::Small, Level::Button, Level::Icon];
}

/// The tiles of a gallery in a ribbon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tiles {
    /// The group it is in.
    pub group: usize,
    /// How many there are.
    pub count: usize,
    /// What one takes, with the space after it.
    pub size: i32,
}

/// Fewest tiles while the group has its texts.
const FEW: usize = 3;
/// How many there are when it does not.
const FEWEST: usize = 2;

/// What each group shows in `room`, and how many tiles the gallery does. `widths` has what each group takes at each
/// [`Level`], without the tiles.
pub fn groups(widths: &[[i32; 5]], tiles: Option<Tiles>, room: i32) -> (Vec<Level>, usize) {
    let mut levels = alloc::vec![Level::Full; widths.len()];
    let all = tiles.map_or(0, |t| t.count);
    let fits = |levels: &[Level], n: usize| {
        let of_tiles = tiles.filter(|t| levels[t.group] < Level::Button).map_or(0, |t| t.size * n as i32);
        widths.iter().zip(levels).map(|(w, l)| w[*l as usize]).sum::<i32>() + of_tiles <= room
    };
    let mut n = all;
    while n > FEW.min(all) && !fits(&levels, n) {
        n -= 1;
    }
    'steps: for level in &Level::ALL[1..] {
        for i in (0..levels.len()).rev() {
            if fits(&levels, n) {
                break 'steps;
            }
            levels[i] = *level;
            if *level == Level::Small && tiles.is_some_and(|t| t.group == i) {
                n = FEWEST.min(all);
            }
        }
    }
    // what the steps left over goes to the tiles
    if tiles.is_some_and(|t| levels[t.group] < Level::Button) {
        while n < all && fits(&levels, n + 1) {
            n += 1;
        }
    }
    (levels, n)
}

/// The first tile in sight, of `n`, for the chosen one to be among them.
pub fn first_tile(chosen: Option<usize>, n: usize, count: usize) -> usize {
    match n {
        0 => 0,
        _ => (chosen.unwrap_or(0) / n * n).min(count.saturating_sub(n)),
    }
}

/// The rows of a loose toolbar at most `width` wide, or as wide as its widest tool. A separator is only between
/// two tools of a row.
pub fn wrap(items: &[Item], gap: i32, width: i32) -> Vec<Range<usize>> {
    let width = items.iter().map(|i| i.size).max().unwrap_or(0).max(width);
    let (mut rows, mut from) = (Vec::new(), 0);
    while from < items.len() {
        if items[from].separator {
            from += 1;
            continue;
        }
        let (mut to, mut used) = (from, -gap);
        while to < items.len() && used + gap + items[to].size <= width {
            used += gap + items[to].size;
            to += 1;
        }
        let end = items[from..to].iter().rposition(|i| !i.separator).map_or(to, |i| from + i + 1);
        rows.push(from..end);
        from = to;
    }
    rows
}

/// What the tabs of a strip take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tab {
    /// With all the space at its sides.
    pub size: i32,
    /// With less of it.
    pub tight: i32,
}

/// Which tabs are seen in `room`, and whether with less space at their sides. When some are not, a » of `more` is beside them. The last ones go
/// first, never `chosen` nor the first.
pub fn tabs(tabs: &[Tab], chosen: Option<usize>, more: i32, room: i32) -> (Vec<bool>, bool) {
    let mut seen = alloc::vec![true; tabs.len()];
    if tabs.iter().map(|t| t.size).sum::<i32>() <= room {
        return (seen, false);
    }
    let mut left: i32 = tabs.iter().map(|t| t.tight).sum();
    if left > room {
        for i in (1..tabs.len()).rev().filter(|i| Some(*i) != chosen) {
            if left + more <= room {
                break;
            }
            seen[i] = false;
            left -= tabs[i].tight;
        }
    }
    (seen, true)
}

#[cfg(test)]
mod tests {
    use alloc::vec;

    use super::*;

    fn items(what: &str) -> Vec<Item> {
        what.chars().map(|c| Item { size: if c == '|' { 6 } else { 20 }, separator: c == '|' }).collect()
    }

    fn bar(what: &str) -> Bar {
        Bar { fixed: 14, more: 15, gap: 2, items: items(what) }
    }

    #[test]
    fn the_longest_toolbar_gives_way_first() {
        // 14 + 4 * 20 + 3 * 2 and 14 + 6 * 20 + 6 + 6 * 2
        let bars = [bar("oooo"), bar("ooo|ooo")];
        assert_eq!((bars[0].size(4), bars[1].size(7)), (100, 152));
        assert_eq!(row(&bars, 3, 255), [4, 7]);
        assert_eq!(row(&bars, 3, 254), [4, 6], "one tool goes, and the » takes 15");
        assert_eq!(row(&bars, 3, 220), [4, 3], "no separator before the »");
        // 100 + 93 + 3
        assert_eq!(row(&bars, 3, 196), [4, 3]);
        assert_eq!(row(&bars, 3, 195), [3, 3], "now the first one is the longest");
        assert_eq!(row(&bars, 3, 150), [2, 2], "71 + 71 + 3");
        assert_eq!(row(&bars, 3, 0), [0, 0]);
        assert_eq!(row(&[], 3, 0), Vec::<usize>::new());
        // whatever the room, less of it never shows more
        let mut before = usize::MAX;
        for room in (0..260).rev() {
            let shown = row(&bars, 3, room);
            let size: i32 = bars.iter().zip(&shown).map(|(b, n)| b.size(*n)).sum::<i32>() + 3;
            assert!(size <= room || shown == [0, 0], "{room}");
            assert!(shown.iter().sum::<usize>() <= before);
            before = shown.iter().sum();
        }
    }

    #[test]
    fn the_groups_give_way_from_the_last_one() {
        use Level::*;
        // three groups, the second with a gallery of 8 tiles of 50
        let widths = [[200, 150, 90, 60, 30], [40, 40, 40, 60, 30], [120, 120, 60, 50, 30]];
        let tiles = Some(Tiles { group: 1, count: 8, size: 50 });
        let of = |room| groups(&widths, tiles, room);
        assert_eq!(of(760), (vec![Full, Full, Full], 8));
        assert_eq!(of(759), (vec![Full, Full, Full], 7));
        assert_eq!(of(510), (vec![Full, Full, Full], 3));
        // 150 + 40 + 120, and 3 tiles; a group takes the step also when it saves nothing by it
        assert_eq!(of(509), (vec![Medium, Medium, Medium], 3));
        assert_eq!(of(459), (vec![Medium, Medium, Small], 4), "what is left goes back to the gallery");
        assert_eq!(of(399), (vec![Medium, Small, Small], 2), "150 + 40 + 60 and 2 tiles");
        assert_eq!(of(340), (vec![Small, Small, Small], 3));
        assert_eq!(of(290), (vec![Small, Small, Small], 2));
        assert_eq!(of(280), (vec![Small, Small, Button], 2));
        assert_eq!(of(200), (vec![Small, Button, Button], 2));
        assert_eq!(of(170), (vec![Button, Button, Button], 2));
        assert_eq!(of(100), (vec![Icon, Icon, Icon], 2));
        assert_eq!(of(0), (vec![Icon, Icon, Icon], 2));
        assert_eq!(groups(&widths, None, 360), (vec![Full, Full, Full], 0));
    }

    #[test]
    fn the_chosen_tile_is_in_sight_and_nothing_else_counts() {
        assert_eq!([0, 3, 4, 7, 8, 11].map(|c| first_tile(Some(c), 4, 12)), [0, 0, 4, 4, 8, 8]);
        // the last page is full
        assert_eq!([9, 10, 11].map(|c| first_tile(Some(c), 5, 12)), [5, 7, 7]);
        assert_eq!((first_tile(None, 4, 12), first_tile(Some(3), 0, 12), first_tile(Some(1), 5, 3)), (0, 0, 0));
        for n in 1..14 {
            for c in 0..12 {
                let first = first_tile(Some(c), n, 12);
                assert!((first..first + n).contains(&c));
            }
        }
    }

    #[test]
    fn a_loose_toolbar_has_rows_with_no_separator_at_their_ends() {
        let rows = |what: &str, width| wrap(&items(what), 2, width);
        let one = |r: Range<usize>| vec![r.start, r.end];
        let flat = |what: &str| rows(what, 200).into_iter().flat_map(one).collect::<Vec<_>>();
        assert_eq!(flat("oo|oo"), [0, 5]);
        // 20 2 20 2 6 = 50: the separator fits, and is not seen
        assert_eq!(rows("oo|oo", 50), [0..2, 3..5]);
        assert_eq!(rows("oo|oo", 45), [0..2, 3..5]);
        assert_eq!(rows("ooo", 1), [0..1, 1..2, 2..3]);
        assert_eq!(flat("|oo|"), [1, 3]);
        assert_eq!(rows("", 10), Vec::<Range<usize>>::new());
    }

    #[test]
    fn the_chosen_tab_stays() {
        let t = [Tab { size: 60, tight: 40 }; 6];
        assert_eq!(tabs(&t, Some(1), 16, 360), (vec![true; 6], false));
        assert_eq!(tabs(&t, Some(1), 16, 359), (vec![true; 6], true));
        assert_eq!(tabs(&t, Some(1), 16, 239).0, [true, true, true, true, true, false]);
        assert_eq!(tabs(&t, Some(5), 16, 239).0, [true, true, true, true, false, true]);
        assert_eq!(tabs(&t, Some(5), 16, 0).0, [true, false, false, false, false, true]);
        assert_eq!(tabs(&t, None, 16, 0).0, [true, false, false, false, false, false]);
    }
}
