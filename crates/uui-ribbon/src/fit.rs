// SPDX-License-Identifier: MPL-2.0

//! What gives way when there is no room (`docs/ribbon.md` §1.5). It takes widths
//! and gives answers: nothing is measured or painted here. What goes from top to bottom, as a toolbar
//! at a side, gives its heights.

use alloc::vec::Vec;
use core::cmp::Reverse;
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
/// and over; of two as long, the first. The first tool of each stays while another has more than one, because a toolbar with only its » tells
/// nothing of what it is. With no room at all only the » are left.
pub fn row(bars: &[Bar], gap: i32, room: i32) -> Vec<usize> {
    let mut shown: Vec<usize> = bars.iter().map(|b| b.items.len()).collect();
    let gaps = gap * (bars.len() as i32 - 1).max(0);
    loop {
        let sizes: Vec<i32> = bars.iter().zip(&shown).map(|(b, n)| b.size(*n)).collect();
        if sizes.iter().sum::<i32>() + gaps <= room {
            return shown;
        }
        let longest = |least: usize| (0..bars.len()).filter(|i| shown[*i] > 0 && bars[*i].less(shown[*i]) >= least).reduce(|a, b| if sizes[b] > sizes[a] { b } else { a });
        let Some(i) = longest(1).or_else(|| longest(0)) else { return shown };
        shown[i] = bars[i].less(shown[i]);
    }
}

/// The most rows of toolbars that a side has by [`flow`]: more would leave little of the document.
pub const ROWS: usize = 4;

/// How many rows may come with what is chosen, below those that are there already, which stay as they are: two, and a third one where it would be
/// more than half full. `lines` are the rows that these toolbars would take, with 0 for what is left of the last one there is, and `sizes` how long they are.
pub fn rows_of_choice(sizes: &[i32], gap: i32, room: i32, lines: &[usize]) -> usize {
    let third: i32 = sizes.iter().zip(lines).filter(|(_, l)| **l >= 3).map(|(s, _)| s + gap).sum();
    if 2 * third > room { 3 } else { 2 }
}

/// In how many rows toolbars this long stand when none gives a tool away: a new one begins where the next does not fit whole. Gives the
/// row of each, of which the first has `taken` of its room already. No more than `most`: the last one has all that is left, and there they
/// give way as in [`row`].
pub fn flow(sizes: &[i32], gap: i32, room: i32, most: usize, taken: i32) -> Vec<usize> {
    let (mut row, mut used) = (0, taken);
    let place = |size: &i32| {
        if used > 0 && used + gap + size > room && row + 1 < most {
            (row, used) = (row + 1, 0);
        }
        used += size + if used > 0 { gap } else { 0 };
        row
    };
    sizes.iter().map(place).collect()
}

/// What a group gives for room, in the order it is asked for over all the groups of a tab.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gives {
    /// Large tools stand one over the other in a column, as the others do.
    Stack,
    /// The texts of a column.
    Texts,
    /// Its galleries have fewer tiles still.
    Fewer,
    /// All of it: one button opens it.
    Close,
    /// The text of that button.
    Name,
}

impl Gives {
    /// Every one of them, in order.
    pub const ALL: [Gives; 5] = [Gives::Stack, Gives::Texts, Gives::Fewer, Gives::Close, Gives::Name];
}

/// One thing that a group gives, and what the group takes after it, without its tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    /// What it is.
    pub gives: Gives,
    /// What the group takes then.
    pub size: i32,
}

/// What a group takes, and the steps it gives way by, each with less than the one before.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Group {
    /// With everything, without its tiles.
    pub full: i32,
    /// In the order of [`Gives`].
    pub steps: Vec<Step>,
    /// How much it is used: a group gives nothing of a kind while one with less of this has it.
    pub keep: u8,
}

impl Group {
    /// What it takes after `n` of its steps.
    pub fn size(&self, n: usize) -> i32 {
        n.checked_sub(1).map_or(self.full, |i| self.steps[i].size)
    }

    /// Whether it gave this, or something after it, with `n` of its steps.
    pub fn gave(&self, n: usize, what: Gives) -> bool {
        self.steps[..n].last().is_some_and(|s| s.gives >= what)
    }
}

/// The tiles of a gallery in a ribbon, or the steps of a slot that grows by them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Tiles {
    /// The group it is in.
    pub group: usize,
    /// How many there are.
    pub count: usize,
    /// What one takes, with the space after it.
    pub size: i32,
    /// Fewest of them while the group has its texts, and when it does not.
    pub least: [usize; 2],
}

impl Tiles {
    /// Fewest tiles of a gallery.
    pub const GALLERY: [usize; 2] = [3, 2];
}

/// How many steps each group takes in `room`, and how many tiles each gallery shows.
///
/// First the galleries lose tiles: the one that has the most over its fewest, the last of those that have as many. Then the groups give what
/// [`Gives`] has, one step at a time, from the last group to the first, those with less [`Group::keep`] before. Those that are kept the most
/// close only when the others gave all they have. A large group does not close while it is enough that smaller ones that are kept as much do, which are
/// there again once it closes. A step may leave more room than was asked for, as when a large group closes:
/// what gave less than that comes back, of those that are kept the most first, and of these the smallest. It does only when it gave at least `stay`, and is there for as many of the
/// widths of the window: nothing comes and goes under a hand that drags its edge. The tiles have what is left.
pub fn elastic(groups: &[Group], tiles: &[Tiles], room: i32, stay: i32) -> (Vec<usize>, Vec<usize>) {
    let mut taken = alloc::vec![0; groups.len()];
    let least = |t: &Tiles, taken: &[usize]| t.least[usize::from(groups[t.group].gave(taken[t.group], Gives::Fewer))].min(t.count);
    let open = |t: &Tiles, taken: &[usize]| !groups[t.group].gave(taken[t.group], Gives::Close);
    let of_groups = |taken: &[usize]| groups.iter().zip(taken).map(|(g, n)| g.size(*n)).sum::<i32>();
    let size = |taken: &[usize], n: &[usize]| of_groups(taken) + tiles.iter().zip(n).filter(|(t, _)| open(t, taken)).map(|(t, n)| t.size * *n as i32).sum::<i32>();
    let fewest = |taken: &[usize]| tiles.iter().map(|t| least(t, taken)).collect::<Vec<usize>>();
    let mut n: Vec<usize> = tiles.iter().map(|t| t.count).collect();
    let few = fewest(&taken);
    while size(&taken, &n) > room {
        let Some(i) = (0..n.len()).filter(|i| n[*i] > few[*i]).max_by_key(|i| n[*i] - few[*i]) else { break };
        n[i] -= 1;
    }
    if size(&taken, &n) <= room {
        return (taken, n);
    }
    // what takes the least room is what it takes with the fewest tiles
    let whole = |taken: &[usize]| size(taken, &fewest(taken));
    let (mut freed, mut gave) = (0, None);
    let mut order: Vec<usize> = (0..groups.len()).rev().collect();
    order.sort_by_key(|i| groups[*i].keep);
    // what is given, by the groups that are kept less than the most, by those, or by all
    let most = groups.iter().map(|g| g.keep).max().unwrap_or(0);
    let all = [Gives::Stack, Gives::Texts, Gives::Fewer].map(|gives| (gives, 0..=most));
    let (less, last) = (most.checked_sub(1).map(|less| [Gives::Close, Gives::Name].map(|gives| (gives, 0..=less))), [Gives::Close, Gives::Name].map(|gives| (gives, most..=most)));
    'steps: for (gives, keeps) in all.into_iter().chain(less.into_iter().flatten()).chain(last) {
        for (k, &i) in order.iter().enumerate() {
            let g = &groups[i];
            if !keeps.contains(&g.keep) {
                continue;
            }
            while g.steps.get(taken[i]).is_some_and(|s| s.gives == gives) {
                let mut before = whole(&taken);
                if before <= room {
                    break 'steps;
                }
                let mut next = taken.clone();
                next[i] += 1;
                let after = whole(&next);
                if gives == Gives::Close {
                    // smaller ones, with no more than half of what this one gives
                    let gain = |j: usize| {
                        let mut one = taken.clone();
                        one[j] += 1;
                        before - whole(&one)
                    };
                    let closes = |j: &usize| groups[*j].steps.get(taken[*j]).is_some_and(|s| s.gives == gives);
                    let mut small: Vec<(i32, usize)> = order[k + 1..].iter().copied().filter(|j| groups[*j].keep == g.keep).filter(closes).map(|j| (gain(j), j)).filter(|(gain, _)| *gain >= stay).collect();
                    small.sort_by_key(|(gain, _)| *gain);
                    let (whole_gain, mut instead) = (before - after, taken.clone());
                    let mut given = 0;
                    for (gain, j) in small {
                        given += gain;
                        if 2 * given > whole_gain {
                            break;
                        }
                        instead[j] += 1;
                        let now = whole(&instead);
                        (freed, before) = (before - now, now);
                        if now <= room {
                            taken = instead;
                            break 'steps;
                        }
                    }
                }
                taken = next;
                (freed, gave) = (before - after, Some(i));
            }
        }
    }
    // the next one that comes back is always the same, whatever the room: more room only adds to what is there
    let mut back = 0;
    loop {
        let now = whole(&taken);
        let more = |i: usize| {
            let mut taken = taken.clone();
            taken[i] -= 1;
            whole(&taken) - now
        };
        // the last that gave has no room, or it would not have
        let next = (0..groups.len()).filter(|i| taken[*i] > 0 && Some(*i) != gave).map(|i| (more(i), i)).filter(|(size, _)| *size >= stay).min_by_key(|(size, i)| (Reverse(groups[*i].keep), *size, *i));
        let Some((size, i)) = next.filter(|(size, _)| now + size <= room && back + size + stay <= freed) else { break };
        taken[i] -= 1;
        back += size;
    }
    // what is left goes to the tiles, first to those that have the fewest over their fewest
    let few = fewest(&taken);
    n.clone_from(&few);
    loop {
        let left = room - size(&taken, &n);
        let next = (0..n.len()).filter(|i| open(&tiles[*i], &taken) && n[*i] < tiles[*i].count && tiles[*i].size <= left).min_by_key(|i| n[*i] - few[*i]);
        let Some(i) = next else { return (taken, n) };
        n[i] += 1;
    }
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

/// What the items `r` take with the gaps between them.
fn length(items: &[Item], gap: i32, r: &Range<usize>) -> i32 {
    items[r.clone()].iter().map(|i| i.size).sum::<i32>() + gap * (r.len() as i32 - 1).max(0)
}

/// The same with as many rows, all of about the same length: no tool is alone in the last one while the others are full. A row
/// rather ends where a separator is.
pub fn balanced(items: &[Item], gap: i32, width: i32) -> Vec<Range<usize>> {
    let mut rows = wrap(items, gap, width);
    let count = rows.len();
    if count < 2 {
        return rows;
    }
    // the narrowest with no more rows
    let widest = |rows: &[Range<usize>]| rows.iter().map(|r| length(items, gap, r)).max().unwrap_or(0);
    let most = widest(&rows);
    let mut narrow = most;
    loop {
        let less = wrap(items, gap, narrow - 1);
        if less.len() > count || widest(&less) >= narrow {
            break;
        }
        narrow = widest(&less);
        rows = less;
    }
    // or a little wider, where that has a row end at a separator
    let lines: Vec<usize> = (0..=items.len()).filter(|i| items.get(*i).is_none_or(|i| i.separator)).collect();
    let mut widths = alloc::vec![narrow];
    for (k, &to) in lines.iter().enumerate() {
        for from in core::iter::once(0).chain(lines[..k].iter().map(|l| l + 1)).filter(|f| *f < to) {
            let w = length(items, gap, &(from..to));
            if w > narrow && w <= most.min(narrow + narrow / 4) && !widths.contains(&w) {
                widths.push(w);
            }
        }
    }
    let best = widths.into_iter().filter_map(|w| evenly(items, gap, w, rows.len())).min_by_key(|b| b.0);
    best.map_or(rows, |b| b.1)
}

/// Of the ways to have `count` rows at most `width` wide, the one that leaves the least empty, and how good it is.
fn evenly(items: &[Item], gap: i32, width: i32, count: usize) -> Option<(i64, Vec<Range<usize>>)> {
    let tools: Vec<usize> = (0..items.len()).filter(|i| !items[*i].separator).collect();
    let row = |from: usize, to: usize| tools[from]..tools[to - 1] + 1;
    let parts = i64::from(width / 2);
    // `best[k][n]` is that of the first `n` tools in `k` rows, with where its last row begins
    let mut best = alloc::vec![alloc::vec![(i64::MAX, 0usize); tools.len() + 1]; count + 1];
    best[0][0] = (0, 0);
    for k in 1..=count {
        for to in 1..=tools.len() {
            for from in 0..to {
                let empty = i64::from(width - length(items, gap, &row(from, to)));
                let before = best[k - 1][from].0;
                if empty < 0 || before == i64::MAX {
                    continue;
                }
                // between two tools that nothing separates
                let cut = if to < tools.len() && tools[to] == tools[to - 1] + 1 { parts * parts } else { 0 };
                let all = before + empty * empty + cut;
                if all <= best[k][to].0 {
                    best[k][to] = (all, from);
                }
            }
        }
    }
    let all = Some(best[count][tools.len()].0).filter(|all| *all < i64::MAX)?;
    let (mut rows, mut to) = (Vec::with_capacity(count), tools.len());
    for k in (1..=count).rev() {
        let from = best[k][to].1;
        rows.push(row(from, to));
        to = from;
    }
    rows.reverse();
    Some((all, rows))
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

    fn group(full: i32, steps: &[(Gives, i32)]) -> Group {
        Group { full, steps: steps.iter().map(|&(gives, size)| Step { gives, size }).collect(), keep: 0 }
    }

    #[test]
    fn the_groups_give_way_from_the_last_one() {
        use Gives::*;
        // three groups, the second with a gallery of 8 tiles of 50
        let groups = [
            group(200, &[(Stack, 150), (Texts, 90), (Close, 60), (Name, 30)]),
            group(40, &[(Fewer, 40), (Close, 60), (Name, 30)]),
            group(120, &[(Texts, 60), (Name, 30)]),
        ];
        let tiles = [Tiles { group: 1, count: 8, size: 50, least: Tiles::GALLERY }];
        let of = |room| elastic(&groups, &tiles, room, 10);
        assert_eq!(of(760), (vec![0, 0, 0], vec![8]));
        assert_eq!(of(759), (vec![0, 0, 0], vec![7]));
        assert_eq!(of(510), (vec![0, 0, 0], vec![3]));
        assert_eq!(of(509), (vec![1, 0, 0], vec![3]), "only what is needed: 150 + 40 + 120, and 3 tiles");
        assert_eq!(of(459), (vec![0, 0, 1], vec![3]), "the texts of the last one give 60, and the large tools of the first need 50 of them");
        assert_eq!(of(449), (vec![1, 0, 1], vec![3]));
        assert_eq!(of(399), (vec![2, 0, 1], vec![4]), "what nothing needs goes to the gallery");
        assert_eq!(of(339), (vec![2, 1, 1], vec![2]));
        assert_eq!(of(289), (vec![3, 1, 1], vec![2]), "it is enough that the first one closes");
        assert_eq!(of(259), (vec![2, 2, 1], vec![2]), "now the gallery has to, and the first one is open again");
        assert_eq!(of(100), (vec![4, 3, 2], vec![2]));
        assert_eq!(of(0), (vec![4, 3, 2], vec![2]));
    }

    #[test]
    fn several_that_give_way_do_it_by_turns() {
        use Gives::*;
        let one = group(100, &[(Stack, 90), (Texts, 80), (Close, 50), (Name, 30)]);
        let groups = [one.clone(), one];
        let tiles = [Tiles { group: 0, count: 6, size: 10, least: [2, 2] }, Tiles { group: 1, count: 4, size: 10, least: [1, 1] }];
        let of = |room| elastic(&groups, &tiles, room, 10);
        assert_eq!(of(300), (vec![0, 0], vec![6, 4]));
        assert_eq!(of(290), (vec![0, 0], vec![5, 4]));
        assert_eq!(of(280), (vec![0, 0], vec![5, 3]), "of two that have as many, the last");
        assert_eq!(of(230), (vec![0, 0], vec![2, 1]));
        assert_eq!(of(229), (vec![0, 1], vec![2, 1]));
        assert_eq!(elastic(&groups, &[], 200, 10), (vec![0, 0], vec![]));
        for room in 0..300 {
            let (taken, n) = of(room);
            assert!((2..=6).contains(&n[0]) && (1..=4).contains(&n[1]));
            let size: i32 = (0..2).map(|i| groups[i].size(taken[i]) + if groups[i].gave(taken[i], Close) { 0 } else { n[i] as i32 * 10 }).sum();
            assert!(size <= room || taken == [4, 4], "{room}");
        }
    }

    /// Groups as those of an editor of texts, with all that they may give.
    fn many() -> Vec<Group> {
        use Gives::*;
        vec![
            group(283, &[(Stack, 195), (Texts, 100), (Close, 78), (Name, 42)]),
            group(140, &[(Stack, 118), (Texts, 60), (Name, 42)]),
            group(330, &[(Close, 78), (Name, 42)]),
            group(150, &[(Close, 78), (Name, 42)]),
            group(225, &[(Stack, 150), (Texts, 126), (Close, 98), (Name, 42)]),
            group(270, &[(Texts, 200), (Texts, 120), (Close, 78), (Name, 42)]),
        ]
    }

    #[test]
    fn a_small_group_closes_before_a_large_one_and_opens_again() {
        use Gives::*;
        let groups = [group(155, &[(Close, 80)]), group(360, &[(Close, 80)]), group(100, &[])];
        let of = |room| elastic(&groups, &[], room, 32).0;
        assert_eq!([of(615), of(614), of(540)], [[0, 0, 0], [1, 0, 0], [1, 0, 0]]);
        assert_eq!([of(539), of(335), of(334), of(260)], [[0, 1, 0], [0, 1, 0], [1, 1, 0], [1, 1, 0]]);
    }

    #[test]
    fn what_is_used_the_most_gives_way_last() {
        use Gives::*;
        // a small one that is used little, the largest one, that is used the most, and one between
        let mut groups = [group(150, &[(Close, 80)]), group(360, &[(Texts, 330), (Close, 80)]), group(200, &[(Texts, 160), (Close, 80)])];
        for (g, keep) in groups.iter_mut().zip([3, 8, 5]) {
            g.keep = keep;
        }
        let of = |room| elastic(&groups, &[], room, 10).0;
        assert_eq!([of(710), of(709), of(669)], [[0, 0, 0], [0, 0, 1], [0, 1, 1]], "the texts of the last one are enough at first");
        assert_eq!(of(639), [1, 0, 1], "one closes, and the texts that gave less come back");
        assert_eq!(of(520), [1, 0, 2]);
        assert_eq!(of(489), [0, 2, 0], "it closes when nothing else is left, and the others have the room");
        assert_eq!(of(239), [1, 2, 2]);
    }

    #[test]
    fn toolbars_go_on_in_the_next_row() {
        assert_eq!(flow(&[100, 200, 100, 50], 10, 460, 3, 0), [0, 0, 0, 1]);
        assert_eq!(flow(&[100, 200, 100, 50], 10, 490, 3, 0), [0, 0, 0, 0]);
        assert_eq!(flow(&[100, 200, 100, 50], 10, 300, 3, 0), [0, 1, 2, 2], "no more than three rows");
        assert_eq!(flow(&[100, 200, 100, 50], 10, 60, 3, 0), [0, 1, 2, 2], "one that is longer than the row stands in it alone");
        assert_eq!(flow(&[100, 200], 10, 309, 3, 0), [0, 1]);
        assert_eq!(flow(&[], 10, 300, 3, 0), Vec::<usize>::new());
        // the first row has something already
        assert_eq!(flow(&[100, 200], 10, 310, 3, 200), [0, 1]);
        assert_eq!(flow(&[100, 200], 10, 310, 3, 201), [1, 1]);
        assert_eq!(flow(&[100, 200], 10, 309, 3, 201), [1, 2]);
        assert_eq!(flow(&[100, 200], 10, 309, 1, 201), [0, 0]);
    }

    #[test]
    fn a_toolbar_shows_its_first_tool_while_another_has_two() {
        // a long box first, and small tools after it
        let mut font = bar("ooooo");
        font.items[0].size = 140;
        let bars = [bar("oooo"), font];
        // 14 + 140 + 15 = 169
        assert_eq!(row(&bars, 3, 169 + 3 + 100), [4, 1]);
        assert_eq!(row(&bars, 3, 169 + 3 + 99), [3, 1], "and not the box, though it is in the longest one");
        assert_eq!(row(&bars, 3, 169 + 3 + 49), [1, 1]);
        assert_eq!(row(&bars, 3, 169 + 3 + 48), [1, 0]);
    }

    #[test]
    fn the_room_that_is_left_is_too_small_for_what_could_come_back() {
        const STAY: i32 = 32;
        let groups = many();
        for room in 252..1410 {
            let (taken, _) = elastic(&groups, &[], room, STAY);
            let left = room - groups.iter().zip(&taken).map(|(g, n)| g.size(*n)).sum::<i32>();
            assert!(left >= 0, "{room}");
            let back = groups.iter().zip(&taken).filter(|(_, n)| **n > 0).map(|(g, n)| g.size(*n - 1) - g.size(*n)).filter(|b| *b >= STAY).min();
            assert!(back.is_none_or(|b| left < b + STAY), "{room}: {taken:?} leaves {left} and {back:?} would do");
        }
    }

    #[test]
    fn nothing_comes_and_goes_under_a_hand_that_drags_the_edge() {
        drag_the_edge(&many());
        let mut groups = many();
        for keeps in [[3, 8, 7, 5, 4, 6], [1, 2, 3, 4, 5, 6], [9, 1, 9, 1, 9, 1]] {
            groups.iter_mut().zip(keeps).for_each(|(g, keep)| g.keep = keep);
            drag_the_edge(&groups);
        }
    }

    fn drag_the_edge(groups: &[Group]) {
        const STAY: i32 = 32;
        // where each group changed last, and which way
        let mut last = vec![(i32::MIN / 2, 0i32); groups.len()];
        let mut before = elastic(groups, &[], 252, STAY).0;
        for room in 253..1410 {
            let now = elastic(groups, &[], room, STAY).0;
            for i in 0..groups.len() {
                let way = (before[i] as i32 - now[i] as i32).signum();
                if way != 0 {
                    assert!(way == last[i].1 || room - last[i].0 >= STAY, "{room}: the group {i} turned back after {}", room - last[i].0);
                    last[i] = (room, way);
                }
            }
            before = now;
        }
        assert_eq!(before, [0; 6]);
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
    fn no_tool_is_alone_below_a_full_row() {
        let rows = |what: &str, width| balanced(&items(what), 2, width);
        // six of 20 fit in 130, and the seventh does not
        assert_eq!(rows("ooooooo", 130), [0..4, 4..7]);
        assert_eq!(rows("ooooooo", 152).len(), 1);
        assert_eq!(rows("ooooooo", 64), [0..3, 3..5, 5..7], "and not 3, 3 and 1");
        assert_eq!(rows("ooo|oooo", 150), [0..4, 5..8].map(|r: Range<usize>| if r.start == 0 { 0..3 } else { 4..8 }), "a line between two rows is not seen");
        assert_eq!(rows("ooo", 1), [0..1, 1..2, 2..3]);
        // two boxes, three tools and one more: the line is a better place than the narrowest one, between the boxes
        let font: Vec<Item> = [124, 52, 6, 22, 22, 22, 6, 35].map(|size| Item { size, separator: size == 6 }).into();
        assert_eq!(balanced(&font, 2, 190), [0..2, 3..8]);
        assert_eq!(rows("oooooo|o", 130), [0..4, 4..8], "but not to leave one alone");
        assert_eq!(rows("", 10), Vec::<Range<usize>>::new());
        for width in 1..260 {
            for what in ["ooooooooooo", "oo|oooo|ooooo", "|o|o|"] {
                let (all, rows) = (items(what), rows(what, width));
                let tools: Vec<usize> = rows.iter().flat_map(Clone::clone).filter(|i| !all[*i].separator).collect();
                assert_eq!(tools, (0..all.len()).filter(|i| !all[*i].separator).collect::<Vec<_>>(), "{what} {width}");
                assert!(rows.len() <= wrap(&all, 2, width).len(), "{what} {width}");
                assert!(rows.iter().all(|r| !all[r.start].separator && !all[r.end - 1].separator), "{what} {width}");
            }
        }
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
