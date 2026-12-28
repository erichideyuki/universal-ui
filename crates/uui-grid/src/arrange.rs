// SPDX-License-Identifier: MPL-2.0

//! The order of the rows, made a piece at a time, and after it the rows that pass the filter.
//!
//! Most columns have few different values, or numbers near each other: their keys fit in 32 bits, and the rows are put in
//! place by the digits of the key, from the last to the first, without comparing any two (a radix sort). It goes over
//! them two or three times whatever their order. The others, as long names or an order of the app, take a merge
//! sort from the bottom up, by a longer key.

use alloc::borrow::Cow;
use alloc::collections::BTreeMap;
use alloc::rc::Rc;
use alloc::vec::Vec;
use core::cmp::Ordering;
use core::mem;

use crate::column::Compare;
use crate::filter::{Data, Ready};
use crate::fold::ordered;
use crate::groups::Groups;
use crate::peek::{Look, Nearest, Page};
use crate::summary::{Answer, Summary, Summing};
use crate::value::CellValue;

/// The rows by a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    /// The column.
    pub column: usize,
    /// From the smallest to the largest.
    pub ascending: bool,
}

/// Bits of a digit of a key in 32 bits: two or three digits for most columns.
const DIGIT: u32 = 11;
const MASK: u32 = (1 << DIGIT) - 1;
/// Rows sorted at once before they are merged.
const RUN: usize = 1024;

/// Where the next row with this digit goes.
#[inline]
fn next_of(places: &mut [u32; 1 << DIGIT], key: u32) -> usize {
    let place = &mut places[(key & MASK) as usize];
    *place += 1;
    *place as usize - 1
}

/// The number that is told as 0, for keys on both sides of the first one of a column.
fn before(first: i64) -> i64 {
    first.saturating_sub(1 << 31)
}

/// How far a number is from there, when that fits; 0 is of cells without a value, and the largest is no key.
#[inline]
fn near(from: i64, n: i64) -> Option<u32> {
    // the distance fits when it is not negative
    if n <= from { None } else { u32::try_from(n.wrapping_sub(from).cast_unsigned()).ok().filter(|k| *k < u32::MAX) }
}

/// What the values are before they are compared: nothing, then a yes or no, numbers, days and texts.
fn class(value: &CellValue<'_>) -> u8 {
    match value {
        CellValue::Empty | CellValue::Pending => 0,
        CellValue::Bool(_) => 1,
        CellValue::Number(..) => 2,
        CellValue::Date(_) => 3,
        CellValue::Text(_) => 4,
    }
}

/// Exact, with any number of places.
fn numbers((a, p): (i64, u8), (b, q): (i64, u8)) -> Ordering {
    if p == q {
        return a.cmp(&b);
    }
    // whole parts first, rounded down, and then what is left of them at the same place
    let split = |n: i64, places: u8| {
        let by = 10i128.checked_pow(places.into()).unwrap_or(i128::MAX);
        (i128::from(n).div_euclid(by), i128::from(n).rem_euclid(by))
    };
    let ((x, r), (y, s)) = (split(a, p), split(b, q));
    let most = p.max(q);
    // what is left has at most as many digits as its places; past 38 of them nothing is told apart
    let up = |rest: i128, places: u8| if rest == 0 { 0 } else { 10i128.checked_pow((most - places).into()).and_then(|by| rest.checked_mul(by)).unwrap_or(i128::MAX) };
    x.cmp(&y).then_with(|| up(r, p).cmp(&up(s, q)))
}

/// The order of two values: texts without case and accents, with the numbers in them as numbers.
pub(crate) fn compare(a: &CellValue<'_>, b: &CellValue<'_>) -> Ordering {
    match (a, b) {
        (CellValue::Number(a, p), CellValue::Number(b, q)) => numbers((*a, *p), (*b, *q)),
        (CellValue::Text(a), CellValue::Text(b)) => ordered(a).cmp(ordered(b)),
        (CellValue::Date(a), CellValue::Date(b)) => a.cmp(b),
        (CellValue::Bool(a), CellValue::Bool(b)) => a.cmp(b),
        _ => class(a).cmp(&class(b)),
    }
}

/// The same in a column, which may have an order of the app. Nothing is asked of it about cells without a value.
pub(crate) fn in_column(own: Option<&Compare>, a: &CellValue<'_>, b: &CellValue<'_>) -> Ordering {
    match own {
        Some(own) if class(a) > 0 && class(b) > 0 => own(a, b),
        _ => compare(a, b),
    }
}

/// The two go in one group. Most are told apart, or are the very same text, without a look at their letters.
fn go_together(own: Option<&Compare>, a: &CellValue<'_>, b: &CellValue<'_>) -> bool {
    if let (CellValue::Text(Cow::Borrowed(a)), CellValue::Text(Cow::Borrowed(b))) = (a, b)
        && core::ptr::eq(*a, *b)
    {
        return true;
    }
    in_column(own, a, b) == Ordering::Equal
}

/// Most rows that can be put in order: the number of one leaves 4 bits.
pub(crate) const MOST: usize = 1 << 28;

/// A row and a number whose order is that of its value. There is one for each row, so it is small: 12 bytes.
#[derive(Clone, Copy)]
struct Item {
    high: u32,
    low: u32,
    /// The class of the value, whether two with the same key are the same value, and the row.
    tag: u32,
}

impl Item {
    fn new((key, exact): (u64, bool), class: u8, row: u32) -> Item {
        Item { high: (key >> 32) as u32, low: key as u32, tag: u32::from(class) << 29 | u32::from(exact) << 28 | row }
    }
    fn key(&self) -> u64 {
        u64::from(self.high) << 32 | u64::from(self.low)
    }
    fn class(&self) -> u8 {
        (self.tag >> 29) as u8
    }
    fn exact(&self) -> bool {
        self.tag >> 28 & 1 != 0
    }
    fn row(&self) -> u32 {
        self.tag & (MOST as u32 - 1)
    }
    fn with(self, key: (u64, bool)) -> Item {
        Item::new(key, self.class(), self.row())
    }
}

/// The eight bytes of a text from `skip` on, and whether that is all of it.
fn head(bytes: &[u8], skip: usize) -> (u64, bool) {
    let rest = bytes.get(skip..).unwrap_or(&[]);
    let key = (0..8).fold(0, |key, i| key << 8 | u64::from(rest.get(i).copied().unwrap_or(0)));
    // a zero is in no text that is seen; one that has it is only compared once more
    (key, rest.len() <= 8 && !rest.contains(&0))
}

/// What is known of texts that the source lends, by their address and length; only while the source is lent, which is one
/// piece of work.
#[derive(Clone, Debug)]
pub(crate) struct Lent<T>([Option<(usize, usize, T)>; 32]);

impl<T: Copy> Default for Lent<T> {
    fn default() -> Lent<T> {
        Lent([None; 32])
    }
}

impl<T: Copy> Lent<T> {
    #[inline]
    fn first(text: &str) -> usize {
        ((text.as_ptr() as usize as u32).wrapping_mul(0x9E37_79B1) >> 27) as usize
    }
    /// The places where a text may be: the few that a column repeats should not take each other's.
    fn places(text: &str) -> impl Iterator<Item = usize> + use<T> {
        let first = Lent::<T>::first(text);
        (0..4).map(move |i| (first + i) % 32)
    }
    fn at(&self, place: usize, text: &str) -> Option<T> {
        self.0[place].as_ref().filter(|l| l.0 == text.as_ptr() as usize && l.1 == text.len()).map(|l| l.2)
    }
    #[inline]
    pub fn get(&self, text: &str) -> Option<T> {
        // nearly always it is in the first
        self.at(Lent::<T>::first(text), text).or_else(|| Lent::<T>::places(text).skip(1).find_map(|p| self.at(p, text)))
    }
    pub fn put(&mut self, text: &str, what: T) {
        let mut places = Lent::<T>::places(text);
        let first = places.next().unwrap_or(0);
        let place = if self.0[first].is_none() { first } else { places.find(|p| self.0[*p].is_none()).unwrap_or(first) };
        self.0[place] = Some((text.as_ptr() as usize, text.len(), what));
    }
}

/// Places of [`Texts::last`].
const LAST: usize = 256;
/// Most different texts that are kept while the rows are read.
const NAMES: usize = 1024;

/// The texts of a column, as [`ordered`] writes them. While there are few different ones, as names of cities, each has a number,
/// and nothing more is compared than numbers. With many, what all of them start with is skipped, or it would be the whole key.
#[derive(Default)]
struct Texts {
    buffer: Vec<u8>,
    /// Texts seen a moment ago, by what they look like, each with its number: the same few come again and again.
    last: Vec<(Vec<u8>, u32)>,
    /// The same for those that the source lends, by where they are: while it is lent nothing changes there.
    lent: Lent<u32>,
    names: BTreeMap<Vec<u8>, u32>,
    many: bool,
    /// That was just found out.
    turned: bool,
    first: Option<Vec<u8>>,
    same: usize,
    skip: usize,
    /// One was longer than its key.
    longer: bool,
}

impl Texts {
    fn key(&mut self, text: &str) -> (u64, bool) {
        if self.many {
            return self.new_key(text);
        }
        let b = text.as_bytes();
        let ends = |i: usize| usize::from(b.get(i).copied().unwrap_or(0));
        let place = (b.len() ^ ends(0) ^ ends(1) << 2 ^ ends(b.len() / 2) << 1 ^ ends(b.len().wrapping_sub(1)) << 3) % LAST;
        if self.last.is_empty() {
            self.last.resize(LAST, (Vec::new(), u32::MAX));
        }
        let (old, n) = &self.last[place];
        if *n != u32::MAX && old.len() == b.len() && old.iter().eq(b) {
            return ((*n).into(), true);
        }
        let key = self.new_key(text);
        if !self.many {
            let kept = &mut self.last[place];
            kept.0.clear();
            kept.0.extend_from_slice(b);
            kept.1 = key.0 as u32;
        }
        key
    }

    fn new_key(&mut self, text: &str) -> (u64, bool) {
        self.buffer.clear();
        self.buffer.extend(ordered(text));
        match &self.first {
            // it is before all the others, whatever they start with
            _ if self.buffer.is_empty() => {}
            Some(first) => self.same = first.iter().zip(&self.buffer).take(self.same).take_while(|(a, b)| a == b).count(),
            None => (self.same, self.first) = (self.buffer.len(), Some(self.buffer.clone())),
        }
        if !self.many {
            if let Some(n) = self.names.get(&self.buffer) {
                return ((*n).into(), true);
            }
            if self.names.len() < NAMES {
                let n = self.names.len() as u32;
                self.names.insert(self.buffer.clone(), n);
                return (n.into(), true);
            }
            (self.many, self.turned) = (true, true);
        }
        let (key, all) = head(&self.buffer, self.skip);
        self.longer |= !all;
        (key, all)
    }

    /// The numbers that were given, in the order of the texts.
    fn ranks(&self) -> Vec<u32> {
        let mut ranks = alloc::vec![0; self.names.len()];
        for (rank, n) in self.names.values().enumerate() {
            ranks[*n as usize] = rank as u32;
        }
        ranks
    }

    /// The keys that the texts with numbers have instead.
    fn heads(&mut self) -> Vec<(u64, bool)> {
        let mut heads = alloc::vec![(0, false); self.names.len()];
        for (name, n) in &self.names {
            heads[*n as usize] = head(name, self.skip);
        }
        self.longer |= heads.iter().any(|h| !h.1);
        self.names.clear();
        heads
    }
}

fn item(value: &CellValue<'_>, row: u32, places: &mut Option<u8>, texts: &mut Texts) -> Item {
    let signed = |n: i64| n.cast_unsigned() ^ (1 << 63);
    let key = match value {
        CellValue::Empty | CellValue::Pending => (0, true),
        CellValue::Bool(on) => (u64::from(*on), true),
        CellValue::Date(d) => (signed(d.days().into()), true),
        // by their units while all have the same places
        CellValue::Number(n, p) if *places.get_or_insert(*p) == *p => (signed(*n), true),
        CellValue::Number(..) => (0, false),
        CellValue::Text(t) => texts.key(t),
    };
    Item::new(key, class(value), row)
}

/// The bits of an item of an order that are the number of its row.
pub(crate) const ROW: u32 = MOST as u32 - 1;
/// The bit that says that it has the same value as the one before it, where [`Arranger::alike`] says that they tell.
const SAME: u32 = 1 << 31;

enum Stage {
    Keys,
    /// The keys are known: the rows that will be in view, before the others.
    Peek,
    /// The keys in `short`: how many rows have each digit, for all the digits.
    Count,
    /// To their place by one digit.
    Digit(u32),
    /// The same order from its end, but for the rows that are alike, which stay as they were.
    Turn,
    /// Runs of this many rows are in order. The pair that is being merged: its start, and how far each side is.
    Merge { width: usize, start: usize, left: usize, right: usize },
    Filter,
    /// Where the groups start.
    Group,
    /// The totals.
    Sum,
}

/// What was made: [`Arranger::done`].
#[derive(Default)]
pub(crate) struct Done {
    /// Of all the rows ([`ROW`] of each item); `None` is as in the source.
    pub order: Option<Rc<Vec<u32>>>,
    /// `None` is all of them.
    pub shown: Option<Vec<u32>>,
    pub groups: Option<Groups>,
    /// Of all that are shown.
    pub totals: Vec<Answer>,
}

/// The work of putting the rows in order.
pub(crate) struct Arranger {
    /// The last one comes first, as each keeps the order that was there.
    sorts: Vec<Sort>,
    filter: Ready,
    count: usize,
    stage: Stage,
    at: usize,
    items: Vec<Item>,
    spare: Vec<Item>,
    /// The keys of a column that fit in 32 bits, row by row in the order there was. While there is one that does not, `long` says that
    /// `items` are used.
    short: Vec<u32>,
    long: bool,
    /// The first number of the column, that the others are told from, and the smallest and the largest key.
    from: Option<i64>,
    ends: (u32, u32),
    /// How many have each digit and then where the next one goes, for each digit.
    digits: Vec<u32>,
    /// Key and row, by the digits so far, and where they go now.
    pairs: [Vec<(u32, u32)>; 2],
    places: Option<u8>,
    /// Numbers with other places: they cannot be told by their units.
    mixed: bool,
    /// The sort of the first value that is not empty.
    sort_of: Option<u8>,
    texts: Texts,
    /// In the order so far; `None` is that of the source.
    order: Option<Rc<Vec<u32>>>,
    /// The next order, while it is made.
    sorted: Vec<u32>,
    /// The order is by one column, and each item says whether it is as the one before it ([`SAME`]): to turn it over then takes one
    /// pass. And the last key that went to each place of the last digit.
    alike: bool,
    before: Vec<u32>,
    shown: Vec<u32>,
    /// The columns that group, and the first row of each group of each one of them.
    by: Vec<Sort>,
    starts: Vec<Vec<u32>>,
    /// What is told of the groups, and the work of it and of the totals.
    summaries: Vec<Summary>,
    summing: Summing,
    /// There was not enough memory.
    pub failed: bool,
    /// By how many columns there was to sort.
    all: usize,
    look: Option<Look>,
    near: Nearest,
    /// What was found of [`Look`], once.
    pub page: Option<Page>,
}

impl Arranger {
    /// `kept` is an order that was made before, for the rows that these sorts leave alike, and whether it says which ones are alike.
    pub fn new(count: usize, sorts: &[Sort], kept: Option<(Rc<Vec<u32>>, bool)>, filter: Ready) -> Arranger {
        let sorts = sorts.to_vec();
        let (kept, alike) = kept.map_or((None, false), |(order, alike)| (Some(order), alike && sorts.is_empty()));
        let stage = if sorts.is_empty() { Stage::Filter } else { Stage::Keys };
        Arranger { all: sorts.len(), look: None, near: Nearest::default(), page: None, sorts, filter, count, stage, at: 0, items: Vec::new(), spare: Vec::new(), short: Vec::new(), long: false, from: None, ends: (u32::MAX, 0), digits: Vec::new(), pairs: [Vec::new(), Vec::new()], places: None, mixed: false, sort_of: None, texts: Texts::default(), order: kept, sorted: Vec::new(), alike, before: Vec::new(), shown: Vec::new(), by: Vec::new(), starts: Vec::new(), summaries: Vec::new(), summing: Summing::default(), failed: false }
    }

    /// For the order `kept` the other way round.
    pub fn turned(count: usize, kept: Rc<Vec<u32>>, filter: Ready) -> Arranger {
        let new = Arranger::new(count, &[], Some((kept, true)), filter);
        Arranger { stage: Stage::Turn, at: count, ..new }
    }

    /// Finds these rows as soon as the values are known. With a filter there is no telling where they will be.
    pub fn looking(self, look: Option<Look>) -> Arranger {
        Arranger { look: look.filter(|_| self.filter.always()), ..self }
    }

    /// Finds where the groups of these columns start, in the order there will be.
    pub fn grouping(self, by: &[Sort]) -> Arranger {
        Arranger { by: by.to_vec(), starts: alloc::vec![Vec::new(); by.len()], ..self }
    }

    /// Finds these of the groups and of all the rows, when they are in order.
    pub fn summing(self, groups: &[Summary], totals: &[Summary], columns: usize) -> Arranger {
        Arranger { summaries: groups.to_vec(), summing: Summing::new(groups, totals, columns), ..self }
    }

    /// How much is done, in thousandths: about, by what each part took when it was measured.
    pub fn progress(&self) -> u32 {
        let part = |from: u32, to: u32, at: usize| from + ((to - from) as u64 * at as u64 / self.count.max(1) as u64) as u32;
        let now = match self.stage {
            // read twice at most, and compared for long after it
            Stage::Keys if self.long => part(0, 200, self.at),
            Stage::Keys => part(0, 600, self.at),
            Stage::Peek if self.long => part(200, 250, self.at),
            Stage::Peek => part(600, 640, self.at),
            Stage::Count => part(640, 720, self.at),
            Stage::Digit(d) => 720 + (280 * d + part(0, 280, self.at)) / self.digits().max(1),
            Stage::Turn => part(0, 1000, self.count - self.at),
            Stage::Merge { width: 0, start, .. } => part(250, 350, start),
            Stage::Merge { width, start, .. } => {
                let turns = (self.count.div_ceil(RUN) as u32).next_power_of_two().trailing_zeros().max(1);
                350 + (650 * (width / RUN).trailing_zeros() + part(0, 650, start)) / turns
            }
            Stage::Filter => part(0, 1000, self.at),
            Stage::Group => return 800 + part(0, 100, self.at),
            Stage::Sum => return 900 + part(0, 100, self.at),
        };
        let left = self.sorts.len() as u32;
        let done = if self.all == 0 || left == 0 { now.min(1000) } else { ((self.all as u32 - left) * 1000 + now.min(1000)) / self.all as u32 };
        if self.by.is_empty() && self.summing.is_empty() { done } else { done * 4 / 5 }
    }

    fn row(&self, at: usize) -> u32 {
        self.order.as_ref().map_or(at as u32, |o| o[at] & ROW)
    }

    fn by(data: &Data<'_>, sort: Sort, mixed: bool, a: &Item, b: &Item) -> Ordering {
        let own = data.columns[sort.column].compares();
        let read = |i: &Item| data.source.value(i.row() as usize, sort.column);
        let order = match own {
            // nothing is asked of the app about cells without a value
            Some(own) if a.class() > 0 && b.class() > 0 => own(&read(a), &read(b)),
            _ if a.class() != b.class() => a.class().cmp(&b.class()),
            _ if mixed && a.class() == 2 => compare(&read(a), &read(b)),
            _ => (a.high, a.low).cmp(&(b.high, b.low)).then_with(|| if a.exact() && b.exact() { Ordering::Equal } else { compare(&read(a), &read(b)) }),
        };
        if sort.ascending { order } else { order.reverse() }
    }

    /// The key of a value in 32 bits, when it has one: 0 is nothing, and all the values are of one sort.
    fn short_key(&mut self, value: &CellValue<'_>) -> Option<u32> {
        let class = class(value);
        if class > 0 && *self.sort_of.get_or_insert(class) != class {
            return None;
        }
        match value {
            CellValue::Empty | CellValue::Pending => Some(0),
            CellValue::Bool(on) => Some(1 + u32::from(*on)),
            CellValue::Date(d) => near(*self.from.get_or_insert(before(d.days().into())), d.days().into()),
            CellValue::Number(n, p) if *self.places.get_or_insert(*p) == *p => near(*self.from.get_or_insert(before(*n)), *n),
            CellValue::Number(..) => None,
            CellValue::Text(t) => {
                if let Cow::Borrowed(t) = t
                    && let Some(key) = self.texts.lent.get(t)
                {
                    return Some(key);
                }
                let key = self.texts.key(t).0 as u32 + 1;
                if self.texts.many {
                    return None;
                }
                if let Cow::Borrowed(t) = t {
                    self.texts.lent.put(t, key);
                }
                Some(key)
            }
        }
    }

    /// Reads the keys of some rows; false when one does not fit, and then all is read again for the other way.
    fn read_short(&mut self, data: &Data<'_>, column: usize, end: usize) -> bool {
        let order = self.order.clone();
        let (mut least, mut most) = self.ends;
        for at in self.at..end {
            let row = order.as_ref().map_or(at, |o| (o[at] & ROW) as usize);
            let value = data.source.value(row, column);
            // the most common one, without what is asked only of the first
            let key = match (&value, self.places, self.from) {
                (CellValue::Number(n, p), Some(places), Some(from)) if *p == places => near(from, *n),
                _ => self.short_key(&value),
            };
            let Some(key) = key else { return false };
            (least, most) = (least.min(key), most.max(key));
            self.short.push(key);
        }
        self.ends = (least, most);
        true
    }

    /// Ready for a column.
    fn fresh(&mut self) {
        (self.at, self.places, self.sort_of, self.from, self.ends) = (0, None, None, None, (u32::MAX, 0));
        (self.mixed, self.long) = (false, false);
        self.short = Vec::new();
        self.digits = Vec::new();
        self.pairs = [Vec::new(), Vec::new()];
        self.texts = Texts::default();
    }

    /// What comes when the values are known: only the last column says where the rows will be.
    fn after_keys(&mut self, next: Stage) -> Stage {
        let Some(look) = self.look.take_if(|_| self.sorts.len() == 1) else { return next };
        let around = look.around.and_then(|row| match &self.order {
            None => (row < self.count).then_some(row),
            Some(order) => order.iter().position(|r| (r & ROW) as usize == row),
        });
        if look.around.is_some() && around.is_none() {
            return next;
        }
        self.near = Nearest::new(around, look.rows);
        Stage::Peek
    }

    /// How many digits the keys have.
    fn digits(&self) -> u32 {
        (32 - (self.ends.1 - self.ends.0.min(self.ends.1)).leading_zeros()).div_ceil(DIGIT)
    }

    /// A key told from the smallest, or from the largest when the order is that way.
    fn told(&self, ascending: bool) -> impl Fn(u32) -> u32 + use<> {
        // backwards it is `largest - key`, which is `!key + largest + 1`
        let (turn, add) = if ascending { (0, self.ends.0.wrapping_neg()) } else { (u32::MAX, self.ends.1.wrapping_add(1)) };
        move |key| (key ^ turn).wrapping_add(add)
    }

    /// Does this much, counted in rows; true when all is done.
    pub fn step(&mut self, data: &Data<'_>, mut rows: usize) -> bool {
        // the source may have changed its texts since
        self.texts.lent = Lent::default();
        self.filter.forget();
        while rows > 0 {
            match self.stage {
                Stage::Keys => {
                    let Some(sort) = self.sorts.last().copied() else {
                        (self.stage, self.at) = (Stage::Filter, 0);
                        continue;
                    };
                    if !self.long && data.columns[sort.column].compares().is_none() {
                        if self.short.capacity() < self.count && self.short.try_reserve_exact(self.count).is_err() {
                            self.failed = true;
                            return true;
                        }
                        let end = (self.at + RUN).min(self.count);
                        if !self.read_short(data, sort.column, end) {
                            self.fresh();
                            self.long = true;
                            continue;
                        }
                        rows = rows.saturating_sub(end - self.at);
                        self.at = end;
                        if end == self.count {
                            if self.sort_of == Some(4) {
                                let ranks = self.texts.ranks();
                                self.short.iter_mut().filter(|k| **k > 0).for_each(|k| *k = ranks[*k as usize - 1] + 1);
                                self.ends = (self.ends.0.min(1), ranks.len() as u32);
                            }
                            self.texts = Texts::default();
                            (self.stage, self.at) = (self.after_keys(Stage::Count), 0);
                            self.digits = alloc::vec![0; (self.digits() as usize) << DIGIT];
                        }
                        continue;
                    }
                    if self.items.capacity() < self.count && self.items.try_reserve_exact(self.count).is_err() {
                        self.failed = true;
                        return true;
                    }
                    let end = (self.at + RUN).min(self.count);
                    for at in self.at..end {
                        let row = self.row(at);
                        let one = item(&data.source.value(row as usize, sort.column), row, &mut self.places, &mut self.texts);
                        if mem::take(&mut self.texts.turned) {
                            // too many: those that have a number get a key as this one
                            let heads = self.texts.heads();
                            for i in self.items.iter_mut().filter(|i| i.class() == 4) {
                                *i = i.with(heads[i.key() as usize]);
                            }
                        }
                        self.mixed |= one.class() == 2 && !one.exact();
                        self.items.push(one);
                    }
                    rows = rows.saturating_sub(end - self.at);
                    self.at = end;
                    if end == self.count && self.texts.many && self.texts.longer && self.texts.skip == 0 && self.texts.same > 0 {
                        // all start alike: once more, by what comes after it
                        self.texts = Texts { skip: self.texts.same, many: true, ..Texts::default() };
                        (self.at, self.places, self.mixed) = (0, None, false);
                        self.items.clear();
                    } else if end == self.count {
                        if !self.texts.many {
                            let ranks = self.texts.ranks();
                            self.items.iter_mut().filter(|i| i.class() == 4).for_each(|i| *i = i.with((ranks[i.key() as usize].into(), true)));
                        }
                        self.texts = Texts::default();
                        // only now it is known how the numbers are compared
                        (self.stage, self.at) = (self.after_keys(Stage::Merge { width: 0, start: 0, left: 0, right: 0 }), 0);
                    }
                }
                Stage::Peek => {
                    let sort = self.sorts[self.sorts.len() - 1];
                    let end = (self.at + 4 * RUN).min(self.count);
                    if self.long {
                        let (items, mixed) = (&self.items, self.mixed);
                        self.near.see(self.at..end, |a, b| Arranger::by(data, sort, mixed, &items[a], &items[b]));
                    } else {
                        let (short, told) = (&self.short, self.told(sort.ascending));
                        self.near.see_keys(self.at..end, short, told);
                    }
                    rows = rows.saturating_sub((end - self.at) / 4 + 1);
                    self.at = end;
                    if end == self.count {
                        self.page = Some(mem::take(&mut self.near).page(|at| self.row(at)));
                        self.at = 0;
                        self.stage = if self.long { Stage::Merge { width: 0, start: 0, left: 0, right: 0 } } else { Stage::Count };
                        // for the grid to show it now
                        return false;
                    }
                }
                Stage::Count => {
                    let sort = self.sorts[self.sorts.len() - 1];
                    let end = (self.at + 8 * RUN).min(self.count);
                    let count = self.digits();
                    let told = self.told(sort.ascending);
                    let mut left = 0;
                    for places in self.digits.as_chunks_mut::<{ 1 << DIGIT }>().0.iter_mut().take(count as usize) {
                        self.short[self.at..end].iter().for_each(|key| places[(told(*key) >> left & MASK) as usize] += 1);
                        left += DIGIT;
                    }
                    rows = rows.saturating_sub((end - self.at) / 8 + 1);
                    self.at = end;
                    if end == self.count {
                        // from how many to where the first of each goes
                        for places in self.digits.chunks_mut(1 << DIGIT) {
                            let mut next = 0;
                            places.iter_mut().for_each(|p| next += mem::replace(p, next));
                        }
                        (self.stage, self.at) = (Stage::Digit(0), 0);
                    }
                }
                Stage::Digit(d) if d >= self.digits() => {
                    // nothing to tell apart: the order there was is the order
                    if d == 0 && self.order.is_none() {
                        let mut order = Vec::new();
                        if order.try_reserve_exact(self.count).is_err() {
                            self.failed = true;
                            return true;
                        }
                        order.extend(0..self.count as u32);
                        self.order = Some(Rc::new(order));
                    }
                    self.fresh();
                    self.sorts.pop();
                    self.stage = Stage::Keys;
                }
                Stage::Digit(d) => {
                    let sort = self.sorts[self.sorts.len() - 1];
                    let last = d + 1 == self.digits();
                    if self.at == 0 {
                        // the last time only the rows go on, and the first one they come from the keys: 12 bytes for each row, or 16 with three digits
                        if last {
                            self.pairs[1] = Vec::new();
                        }
                        let ready = if last {
                            self.sorted.try_reserve_exact(self.count).is_ok()
                        } else {
                            // the same memory again, from the third digit on
                            self.pairs[1].len() == self.count || self.pairs[1].try_reserve_exact(self.count).is_ok()
                        };
                        if !ready {
                            self.failed = true;
                            return true;
                        }
                        // not zeros: those go byte by byte on an old processor
                        if last { self.sorted.resize(self.count, 1) } else { self.pairs[1].resize(self.count, (1, 2)) }
                        if last && self.sorts.len() == 1 && self.order.is_none() {
                            self.alike = true;
                            // no key is this one: they are told from the smallest, and there is one for no value
                            self.before = alloc::vec![u32::MAX; 1 << DIGIT];
                        }
                    }
                    let end = (self.at + 4 * RUN).min(self.count);
                    let (told, left, part) = (self.told(sort.ascending), d * DIGIT, self.at..end);
                    let places = &mut self.digits.as_chunks_mut::<{ 1 << DIGIT }>().0[d as usize];
                    // where they come from and where they go is asked once, and not for each row
                    let [from, next] = &mut self.pairs;
                    let sorted = &mut self.sorted;
                    match (&self.order, d) {
                        // rows with one key follow each other in the place of its last digit
                        (None, _) if last && self.alike && let Some(before) = self.before.first_chunk_mut::<{ 1 << DIGIT }>() => {
                            let mut put = |key: u32, row: u32| {
                                let digit = (key >> left & MASK) as usize;
                                let at = places[digit] as usize;
                                places[digit] += 1;
                                sorted[at] = row | if before[digit] == key { SAME } else { 0 };
                                before[digit] = key;
                            };
                            if d == 0 {
                                self.short[part.clone()].iter().zip(part.start as u32..).for_each(|(k, row)| put(told(*k), row));
                            } else {
                                from[part].iter().for_each(|(k, row)| put(*k, *row));
                            }
                        }
                        (None, 0) if last => self.short[part.clone()].iter().zip(part.start as u32..).for_each(|(k, row)| sorted[next_of(places, told(*k) >> left)] = row),
                        (Some(o), 0) if last => self.short[part.clone()].iter().zip(&o[part]).for_each(|(k, row)| sorted[next_of(places, told(*k) >> left)] = *row & ROW),
                        (None, 0) => self.short[part.clone()].iter().zip(part.start as u32..).for_each(|(k, row)| next[next_of(places, told(*k) >> left)] = (told(*k), row)),
                        (Some(o), 0) => self.short[part.clone()].iter().zip(&o[part]).for_each(|(k, row)| next[next_of(places, told(*k) >> left)] = (told(*k), *row & ROW)),
                        _ if last => from[part].iter().for_each(|(k, row)| sorted[next_of(places, *k >> left)] = *row),
                        _ => from[part].iter().for_each(|(k, row)| next[next_of(places, *k >> left)] = (*k, *row)),
                    }
                    rows = rows.saturating_sub((end - self.at) / 4 + 1);
                    self.at = end;
                    if end == self.count {
                        self.short = Vec::new();
                        self.at = 0;
                        self.pairs.swap(0, 1);
                        if last {
                            self.order = Some(Rc::new(mem::take(&mut self.sorted)));
                            self.before = Vec::new();
                        }
                        // the next one is past the last, or the next digit
                        self.stage = Stage::Digit(d + 1);
                    }
                }
                Stage::Turn => {
                    let Some(order) = self.order.clone() else { return true };
                    if self.at == self.count && self.sorted.try_reserve_exact(self.count).is_err() {
                        self.failed = true;
                        return true;
                    }
                    while self.at > 0 && rows > 0 {
                        let end = self.at;
                        self.at -= 1;
                        while order[self.at] & SAME != 0 {
                            self.at -= 1;
                        }
                        // those that are alike keep their places among them, and so what each says of the one before it
                        if end - self.at == 1 {
                            self.sorted.push(order[self.at]);
                        } else {
                            self.sorted.extend_from_slice(&order[self.at..end]);
                        }
                        rows = rows.saturating_sub((end - self.at) / 8 + 1);
                    }
                    if self.at == 0 {
                        self.order = Some(Rc::new(mem::take(&mut self.sorted)));
                        self.stage = Stage::Filter;
                    }
                }
                Stage::Merge { width: 0, start, .. } => {
                    let sort = self.sorts[self.sorts.len() - 1];
                    let end = (start + RUN).min(self.count);
                    self.items[start..end].sort_by(|a, b| Arranger::by(data, sort, self.mixed, a, b));
                    rows = rows.saturating_sub(end - start);
                    self.stage = if end < self.count { Stage::Merge { width: 0, start: end, left: 0, right: 0 } } else { Stage::Merge { width: RUN, start: 0, left: 0, right: 0 } };
                }
                Stage::Merge { width, .. } if width >= self.count => {
                    self.spare = Vec::new();
                    let mut order = Vec::new();
                    if order.try_reserve_exact(self.count).is_err() {
                        self.failed = true;
                        return true;
                    }
                    order.extend(self.items.iter().map(Item::row));
                    self.order = Some(Rc::new(order));
                    self.items.clear();
                    self.sorts.pop();
                    self.fresh();
                    self.stage = Stage::Keys;
                    if self.sorts.is_empty() {
                        self.items = Vec::new();
                    }
                }
                Stage::Merge { width, start, mut left, mut right } => {
                    let sort = self.sorts[self.sorts.len() - 1];
                    if start >= self.count {
                        self.stage = Stage::Merge { width: width * 2, start: 0, left: 0, right: 0 };
                        continue;
                    }
                    let (middle, end) = ((start + width).min(self.count), (start + 2 * width).min(self.count));
                    if left == 0 && right == 0 {
                        if middle == end || Arranger::by(data, sort, self.mixed, &self.items[middle - 1], &self.items[middle]) != Ordering::Greater {
                            // they are in order already
                            rows -= 1;
                            self.stage = Stage::Merge { width, start: end, left: 0, right: 0 };
                            continue;
                        }
                        // the first half goes out of the way, and both come back in order over it
                        self.spare.clear();
                        if self.spare.try_reserve_exact(width).is_err() {
                            self.failed = true;
                            return true;
                        }
                        self.spare.extend_from_slice(&self.items[start..middle]);
                    }
                    while rows > 0 && left < self.spare.len() && middle + right < end {
                        let to = start + left + right;
                        if Arranger::by(data, sort, self.mixed, &self.items[middle + right], &self.spare[left]) == Ordering::Less {
                            self.items[to] = self.items[middle + right];
                            right += 1;
                        } else {
                            self.items[to] = self.spare[left];
                            left += 1;
                        }
                        rows -= 1;
                    }
                    self.stage = if left < self.spare.len() && middle + right < end {
                        Stage::Merge { width, start, left, right }
                    } else {
                        // what is left of the second half is in its place
                        let to = start + left + right;
                        let rest = &self.spare[left..];
                        self.items[to..to + rest.len()].copy_from_slice(rest);
                        Stage::Merge { width, start: end, left: 0, right: 0 }
                    };
                }
                Stage::Filter => {
                    if self.filter.always() || self.at == self.count {
                        if self.by.is_empty() && self.summing.is_empty() {
                            return true;
                        }
                        (self.stage, self.at) = (if self.by.is_empty() { Stage::Sum } else { Stage::Group }, 0);
                        continue;
                    }
                    let end = (self.at + RUN).min(self.count);
                    if self.shown.try_reserve(end - self.at).is_err() {
                        self.failed = true;
                        return true;
                    }
                    for at in self.at..end {
                        let row = self.row(at);
                        if self.filter.takes(data, row as usize) {
                            self.shown.push(row);
                        }
                    }
                    rows = rows.saturating_sub(end - self.at);
                    self.at = end;
                }
                Stage::Group => {
                    let all = self.filter.always();
                    let count = if all { self.count } else { self.shown.len() };
                    let end = (self.at + RUN).min(count);
                    let mut starts = mem::take(&mut self.starts);
                    if starts.iter_mut().any(|s| s.try_reserve(end - self.at).is_err()) {
                        self.failed = true;
                        return true;
                    }
                    let row = |at: usize| if all { self.row(at) } else { self.shown[at] } as usize;
                    let value = |row: usize, level: usize| data.source.value(row, self.by[level].column);
                    // the values of the row before, or others that go together with them
                    let mut last: Vec<CellValue<'_>> = self.at.checked_sub(1).map_or(Vec::new(), |at| (0..self.by.len()).map(|l| value(row(at), l)).collect());
                    let alike = self.order.as_ref().filter(|_| all && self.alike);
                    for at in self.at..end {
                        let row = row(at);
                        let from = if last.is_empty() {
                            last.extend((0..self.by.len()).map(|l| value(row, l)));
                            0
                        } else {
                            let known = usize::from(alike.is_some_and(|o| o[at] & SAME != 0));
                            let Some(level) = (known..self.by.len()).find(|l| {
                                let now = value(row, *l);
                                let same = go_together(data.columns[self.by[*l].column].compares(), &last[*l], &now);
                                if !same {
                                    last[*l] = now;
                                }
                                !same
                            }) else { continue };
                            (level + 1..self.by.len()).for_each(|l| last[l] = value(row, l));
                            level
                        };
                        starts[from..].iter_mut().for_each(|s| s.push(at as u32));
                    }
                    drop(last);
                    self.starts = starts;
                    rows = rows.saturating_sub(end - self.at);
                    self.at = end;
                    if end == count {
                        if self.summing.is_empty() {
                            return true;
                        }
                        (self.stage, self.at) = (Stage::Sum, 0);
                    }
                }
                Stage::Sum => {
                    let all = self.filter.always();
                    let count = if all { self.count } else { self.shown.len() };
                    let end = (self.at + RUN).min(count);
                    let mut summing = mem::take(&mut self.summing);
                    let row = |at: usize| if all { self.row(at) } else { self.shown[at] } as usize;
                    self.failed = !summing.read(data, self.at..end, count, row, &self.starts);
                    self.summing = summing;
                    rows = rows.saturating_sub(end - self.at);
                    self.at = end;
                    if self.failed || end == count {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// The order that was made says which rows are alike, and can be [`Arranger::turned`].
    pub fn alike(&self) -> bool {
        self.alike
    }

    /// What was made.
    pub fn done(self) -> Done {
        let shown = (!self.filter.always()).then_some(self.shown);
        let rows = shown.as_ref().map_or(self.count, Vec::len);
        let groups = (!self.by.is_empty()).then(|| Groups::new(self.by, self.starts, rows).telling(self.summaries, self.summing.answers));
        Done { order: self.order, shown, groups, totals: self.summing.all }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;
    use crate::{Date, Filter, Formats, GridColumn, GridSource, Test};

    fn arranged(rows: &Vec<Vec<CellValue<'static>>>, columns: &[GridColumn], sorts: &[Sort], filter: Option<&Filter>, step: usize) -> Vec<u32> {
        let formats = Formats::default();
        let data = Data { source: rows, columns, formats: &formats };
        let mut a = Arranger::new(rows.len(), sorts, None, filter.map_or(Ready::Pass, Ready::new));
        while !a.step(&data, step) {}
        let Done { order, shown, .. } = a.done();
        shown.or(order.map(|o| o.iter().map(|r| r & ROW).collect())).unwrap_or_else(|| (0..rows.rows() as u32).collect())
    }

    /// Numbers that look random.
    fn dice(seed: &mut u64) -> u64 {
        *seed = seed.wrapping_mul(0x5851_F42D_4C95_7F2D).wrapping_add(0x1405_7B7E_F767_814F);
        *seed >> 33
    }

    #[test]
    fn the_order_is_that_of_a_plain_stable_sort() {
        let mut seed = 7;
        for count in [0, 1, 2, 1023, 1024, 1025, 5000] {
            let rows: Vec<Vec<CellValue<'static>>> = (0..count).map(|_| {
                let n = dice(&mut seed);
                let text = ["Ana", "ana 2", "ANA 10", "Zoe", "a long name that goes on 7", "a long name that goes on 12", ""][n as usize % 7];
                vec![
                    text.into(),
                    // of two sorts of places, with the same value in both
                    if n.is_multiple_of(5) { CellValue::Empty } else if n.is_multiple_of(3) { CellValue::Number(n as i64 % 90 * 10 - 300, 2) } else { CellValue::Number(n as i64 % 90 - 30, 1) },
                    Date::from_days(n as i32 % 9).into(),
                    n.is_multiple_of(2).into(),
                ]
            }).collect();
            let columns: Vec<GridColumn> = ["a", "b", "c", "d"].map(GridColumn::new).into();
            for sorts in [&[(0, true)][..], &[(1, false)], &[(1, true)], &[(2, true), (0, false)], &[(3, false), (2, true), (1, true)]] {
                let sorts: Vec<Sort> = sorts.iter().map(|(column, ascending)| Sort { column: *column, ascending: *ascending }).collect();
                let mut plain: Vec<u32> = (0..count as u32).collect();
                plain.sort_by(|a, b| {
                    sorts.iter().fold(Ordering::Equal, |o, s| o.then_with(|| {
                        let o = compare(&rows[*a as usize][s.column], &rows[*b as usize][s.column]);
                        if s.ascending { o } else { o.reverse() }
                    }))
                });
                for step in [1, 700, usize::MAX] {
                    assert_eq!(arranged(&rows, &columns, &sorts, None, step), plain, "{count} rows, {sorts:?}, {step} at a time");
                }
                let some = Filter::Column(3, Test::Is(true.into()));
                let kept: Vec<u32> = plain.iter().copied().filter(|r| rows[*r as usize][3] == CellValue::Bool(true)).collect();
                assert_eq!(arranged(&rows, &columns, &sorts, Some(&some), 900), kept);
            }
        }
    }

    #[test]
    fn numbers_near_and_far() {
        let mut seed = 11;
        // one digit, two, three; past 32 bits, and at the ends of what there is
        for spread in [1i64, 900, 90_000, 3_000_000_000, 1 << 40, i64::MAX] {
            for blanks in [0, 7] {
                let rows: Vec<Vec<CellValue<'static>>> = (0..4000).map(|i| {
                    let n = ((dice(&mut seed) << 33) as i64 ^ dice(&mut seed) as i64) % spread;
                    vec![if blanks > 0 && i % blanks == 0 { CellValue::Empty } else { CellValue::Number(n, 2) }, (i % 3 == 0).into()]
                }).collect();
                for ascending in [true, false] {
                    let mut plain: Vec<u32> = (0..4000).collect();
                    plain.sort_by(|a, b| {
                        let o = compare(&rows[*a as usize][0], &rows[*b as usize][0]);
                        compare(&rows[*a as usize][1], &rows[*b as usize][1]).then(if ascending { o } else { o.reverse() })
                    });
                    let columns = [GridColumn::new("a"), GridColumn::new("b")];
                    let sorts = [Sort { column: 1, ascending: true }, Sort { column: 0, ascending }];
                    for step in [1, 5000, usize::MAX] {
                        assert_eq!(arranged(&rows, &columns, &sorts, None, step), plain, "{spread}, {blanks}, {ascending}, {step}");
                    }
                }
            }
        }
    }

    #[test]
    fn an_order_is_turned_over() {
        let mut seed = 5;
        let columns = [GridColumn::new("a")];
        let formats = Formats::default();
        for (count, values) in [(0usize, 1u64), (1, 1), (5000, 1), (5000, 3), (5000, 4000), (5000, 1 << 30)] {
            let rows: Vec<Vec<CellValue<'static>>> = (0..count).map(|_| { let n = dice(&mut seed) % values; vec![if n == 2 { CellValue::Empty } else { (n as i64).into() }] }).collect();
            let data = Data { source: &rows, columns: &columns, formats: &formats };
            for step in [1, 3000, usize::MAX] {
                let mut first = Arranger::new(count, &[Sort { column: 0, ascending: true }], None, Ready::Pass);
                while !first.step(&data, step) {}
                let mut alike = first.alike();
                let mut order = first.done().order.unwrap();
                for ascending in [false, true, false] {
                    // with nothing to tell apart no digit was looked at
                    if !alike {
                        assert!(values == 1 || count < 2);
                        break;
                    }
                    let mut turned = Arranger::turned(count, order, Ready::Pass);
                    while !turned.step(&data, step) {}
                    alike = turned.alike();
                    order = turned.done().order.unwrap();
                    assert_eq!(order.iter().map(|r| r & ROW).collect::<Vec<u32>>(), arranged(&rows, &columns, &[Sort { column: 0, ascending }], None, usize::MAX), "{count}, {values}, {step}");
                }
            }
        }
    }

    #[test]
    fn the_ends_of_what_a_number_can_be() {
        for numbers in [[i64::MAX, i64::MIN, 0, i64::MIN + 1], [i64::MIN, i64::MAX, -1, i64::MIN + 5], [i64::MAX, i64::MAX - 1, i64::MAX - 9, i64::MAX], [i64::MIN + 3, i64::MIN, i64::MIN + 1, i64::MIN]] {
            let rows: Vec<Vec<CellValue<'static>>> = numbers.map(|n| vec![CellValue::Number(n, 0)]).into();
            let mut plain = [0u32, 1, 2, 3];
            plain.sort_by_key(|r| numbers[*r as usize]);
            assert_eq!(arranged(&rows, &[GridColumn::new("a")], &[Sort { column: 0, ascending: true }], None, 9), plain, "{numbers:?}");
        }
    }

    #[test]
    fn many_texts_that_start_alike() {
        let mut seed = 3;
        for (count, name) in [(900, "Customer"), (3000, "Customer"), (3000, "")] {
            let mut rows: Vec<Vec<CellValue<'static>>> = (0..count).map(|_| vec![alloc::format!("{name} number {} of the long list", dice(&mut seed) % 5000).into()]).collect();
            rows[7][0] = CellValue::Empty;
            rows[8][0] = "".into();
            rows[count - 1][0] = CellValue::Number(4, 0);
            if name.is_empty() {
                rows[2500][0] = "Éric".into();
            }
            let mut plain: Vec<u32> = (0..count as u32).collect();
            plain.sort_by(|a, b| compare(&rows[*a as usize][0], &rows[*b as usize][0]));
            for step in [600, usize::MAX] {
                assert_eq!(arranged(&rows, &[GridColumn::new("a")], &[Sort { column: 0, ascending: true }], None, step), plain, "{count} {name}");
            }
        }
    }

    #[test]
    fn numbers_are_compared_exactly() {
        for (a, b, order) in [
            ((150, 2), (15, 1), Ordering::Equal),
            ((-1, 2), (0, 0), Ordering::Less),
            ((-150, 2), (-1, 0), Ordering::Less),
            ((i64::MAX, 0), (i64::MAX, 1), Ordering::Greater),
            ((i64::MIN, 0), (i64::MIN, 255), Ordering::Less),
            ((1, 200), (0, 0), Ordering::Greater),
            ((3, 0), (299, 2), Ordering::Greater),
        ] {
            assert_eq!(numbers(a, b), order, "{a:?} {b:?}");
            assert_eq!(numbers(b, a), order.reverse());
        }
    }

    #[test]
    fn an_app_has_its_own_order() {
        let rows: Vec<Vec<CellValue<'static>>> = ["high", "low", "", "medium", "low"].map(|t| vec![if t.is_empty() { CellValue::Empty } else { t.into() }]).into();
        let place = |v: &CellValue<'_>| ["low", "medium", "high"].iter().position(|t| CellValue::from(*t) == *v);
        let columns = [GridColumn::new("Level").ordered(move |a, b| place(a).cmp(&place(b)))];
        assert_eq!(arranged(&rows, &columns, &[Sort { column: 0, ascending: true }], None, 1), [2, 1, 4, 3, 0]);
    }

    #[test]
    fn each_test_takes_its_rows() {
        let rows: Vec<Vec<CellValue<'static>>> = vec![
            vec!["São Paulo".into(), CellValue::Number(1250, 2), Date::new(2026, 5, 1).unwrap().into(), true.into()],
            vec!["Santos".into(), CellValue::Number(20, 0), Date::new(2026, 6, 1).unwrap().into(), false.into()],
            vec![CellValue::Empty, CellValue::Empty, CellValue::Empty, CellValue::Empty],
            vec!["Osasco 10".into(), CellValue::Number(-3, 0), Date::new(2025, 1, 9).unwrap().into(), true.into()],
        ];
        let columns = [GridColumn::new("City"), GridColumn::number("Value", 2), GridColumn::date("Day"), GridColumn::check("Paid")];
        let formats = Formats::default();
        let typed = |column: usize, text: &str| Filter::typed(column, columns[column].kind, &formats, text);
        let day = formats.date.write(Date::new(2026, 5, 1).unwrap());
        for (column, text, want) in [
            (0, "sa", &[0u32, 1, 3][..]),
            (0, "SAO", &[0]),
            (0, "=santos", &[1]),
            (0, "<>santos", &[0, 2, 3]),
            (0, ">=sant", &[1, 0]),
            (1, "12.5", &[0]),
            (1, ">12.4", &[0, 1]),
            (1, "<=0", &[3]),
            (1, "-3..12.50", &[0, 3]),
            (2, &day, &[0]),
            (2, &alloc::format!(">{day}"), &[1]),
            (3, "yes", &[0, 3]),
            (3, "n", &[1]),
        ] {
            let filter = typed(column, text).unwrap_or_else(|| panic!("{text}"));
            let mut want = want.to_vec();
            want.sort_unstable();
            assert_eq!(arranged(&rows, &columns, &[], Some(&filter), 1), want, "{text}");
        }
        for (column, text) in [(0, ""), (0, " "), (0, ">"), (1, "abc"), (1, "-"), (1, "1.2.3"), (2, "2026"), (3, "x"), (3, "")] {
            assert_eq!(typed(column, text), None, "{text}");
        }
        let take = |f: Filter| arranged(&rows, &columns, &[], Some(&f), 3);
        assert_eq!(take(Filter::Column(0, Test::Blank)), [2]);
        assert_eq!(take(Filter::Column(0, Test::StartsWith("sã".into()))), [0, 1]);
        assert_eq!(take(Filter::Column(0, Test::EndsWith("10".into()))), [3]);
        assert_eq!(take(Filter::Column(1, Test::OneOf(vec![CellValue::Number(200, 1), CellValue::Empty]))), [1, 2]);
        assert_eq!(take(Filter::Any(vec![Filter::Column(3, Test::Is(false.into())), Filter::Column(0, Test::Blank)])), [1, 2]);
        assert_eq!(take(Filter::All(vec![Filter::Column(3, Test::Is(true.into())), Filter::Column(0, Test::Contains("paulo".into())).not()])), [3]);
        // a column that is not there
        assert_eq!(take(Filter::Column(9, Test::Contains("a".into()))), [0u32; 0]);
    }
}
