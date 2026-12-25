// SPDX-License-Identifier: MPL-2.0

//! Levels and order, by the rules of UAX #9, revision 52. The names of the
//! rules are in the comments. The characters that rule X9 removes are left out
//! of the work, and have the level of the one before them.

use alloc::vec::Vec;

use crate::Class::{self, *};
use crate::{class, mirror, tables};

/// The deepest level (BD2).
const DEEPEST: u8 = 125;
/// Room of the stack of open brackets (BD16).
const BRACKETS: usize = 63;
const NONE: u32 = u32::MAX;

/// What the rules up to I2 say of a paragraph.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Levels {
    /// The level of the paragraph: 1 from right to left, 0 otherwise.
    pub base: u8,
    /// The class of each character.
    pub classes: Vec<Class>,
    /// The level of each character: from right to left when it is odd.
    pub levels: Vec<u8>,
}

/// The character is removed by rule X9.
pub fn is_removed(c: Class) -> bool {
    matches!(c, LRE | LRO | RLE | RLO | PDF | BN)
}

fn opens_isolate(c: Class) -> bool {
    matches!(c, LRI | RLI | FSI)
}

/// NI of the rules: neutral, or a control of isolates.
fn is_neutral(c: Class) -> bool {
    matches!(c, B | S | WS | ON | LRI | RLI | FSI | PDI)
}

/// The direction of a level (BD3).
fn direction(level: u8) -> Class {
    if level & 1 == 1 { R } else { L }
}

/// BD9: the place of the PDI of each initiator, and of the initiator of each
/// PDI. Empty when there is no isolate.
fn isolates(classes: &[Class]) -> Vec<u32> {
    let mut pairs = Vec::new();
    if !classes.iter().any(|c| opens_isolate(*c)) {
        return pairs;
    }
    pairs.resize(classes.len(), NONE);
    let mut open: Vec<usize> = Vec::new();
    for (i, c) in classes.iter().enumerate() {
        match c {
            LRI | RLI | FSI => open.push(i),
            PDI => {
                if let Some(from) = open.pop() {
                    (pairs[from], pairs[i]) = (i as u32, from as u32);
                }
            }
            B => open.clear(),
            _ => {}
        }
    }
    pairs
}

fn pair(pairs: &[u32], i: usize) -> Option<usize> {
    pairs.get(i).filter(|p| **p != NONE).map(|p| *p as usize)
}

/// P2 and P3: whether the first strong character out of the isolates is one
/// from right to left; none when there is none.
fn first_strong(classes: &[Class], pairs: &[u32], mut at: usize, end: usize) -> Option<bool> {
    while at < end {
        match classes[at] {
            L => return Some(false),
            R | AL => return Some(true),
            LRI | RLI | FSI => at = pair(pairs, at)?,
            B => return None,
            _ => {}
        }
        at += 1;
    }
    None
}

/// Finds the levels of a paragraph. Without a `base`, it is that of the first
/// strong character. A separator inside the text ends all that is open, and what comes after it starts again
/// with the same base.
pub fn resolve(chars: &[char], base: Option<u8>) -> Levels {
    resolve_as(chars, |strong, _| Some(base.unwrap_or(u8::from(strong == Some(true)))))
}

/// The same with the base that `choose` gives, or without the rules when it
/// gives none. It is told whether the first strong character is from right to left, if there is one, and whether
/// some control opens an embedding, an override or an isolate.
pub(crate) fn resolve_as(chars: &[char], choose: impl FnOnce(Option<bool>, bool) -> Option<u8>) -> Levels {
    let classes: Vec<Class> = chars.iter().map(|c| class(*c)).collect();
    let pairs = isolates(&classes);
    let strong = first_strong(&classes, &pairs, 0, classes.len());
    match choose(strong, classes.iter().any(opens)) {
        Some(base) => finish(chars, classes, &pairs, base),
        None => Levels { base: 0, levels: alloc::vec![0; classes.len()], classes },
    }
}

/// It opens an embedding, an override or an isolate.
fn opens(c: &Class) -> bool {
    matches!(c, LRE | LRO | RLE | RLO) || opens_isolate(*c)
}

fn finish(chars: &[char], classes: Vec<Class>, pairs: &[u32], base: u8) -> Levels {
    // the type of each character now: the rules change it
    let mut now = classes.clone();
    let mut levels = explicit(&classes, pairs, &mut now, base);
    let kept: Vec<u32> = (0..classes.len() as u32).filter(|i| !is_removed(classes[*i as usize])).collect();
    // BD7: from, to and level, in `kept`; a separator ends the last one
    let mut runs: Vec<(usize, usize, u8)> = Vec::new();
    for (k, i) in kept.iter().enumerate() {
        let level = levels[*i as usize];
        match runs.last_mut() {
            Some(r) if r.2 == level && classes[kept[k - 1] as usize] != B => r.1 = k + 1,
            _ => runs.push((k, k + 1, level)),
        }
    }
    let class_at = |k: usize| classes[kept[k] as usize];
    let (mut sequence, mut kinds): (Vec<u32>, Vec<Class>) = Default::default();
    for (r, &(from, _, level)) in runs.iter().enumerate() {
        // BD13: this one goes on from the run of its initiator
        if class_at(from) == PDI && pair(pairs, kept[from] as usize).is_some() {
            continue;
        }
        sequence.clear();
        let mut last = r;
        loop {
            let (from, to, _) = runs[last];
            sequence.extend_from_slice(&kept[from..to]);
            let i = kept[to - 1] as usize;
            let Some(close) = pair(pairs, i).filter(|_| opens_isolate(classes[i])) else { break };
            match runs.binary_search_by_key(&(close as u32), |r| kept[r.0]) {
                Ok(next) => last = next,
                Err(_) => break,
            }
        }
        // X10: the higher of the two levels at each end
        let before = if from == 0 || class_at(from - 1) == B { base } else { runs[r - 1].2 };
        let end = runs[last].1;
        let after = if end == kept.len() || class_at(end - 1) == B || opens_isolate(class_at(end - 1)) { base } else { runs[last + 1].2 };
        let edges = (direction(level.max(before)), direction(level.max(after)));
        kinds.clear();
        kinds.extend(sequence.iter().map(|i| now[*i as usize]));
        weak(&mut kinds, edges.0);
        brackets(&sequence, chars, &classes, &mut kinds, edges.0, direction(level));
        neutral(&mut kinds, edges, direction(level));
        // I1 and I2
        for (i, kind) in sequence.iter().zip(&kinds) {
            levels[*i as usize] += match (level & 1, *kind) {
                (0, R) | (1, L | EN | AN) => 1,
                (0, EN | AN) => 2,
                _ => 0,
            };
        }
    }
    let mut last = base;
    for (level, c) in levels.iter_mut().zip(&classes) {
        if is_removed(*c) { *level = last } else { last = *level }
    }
    Levels { base, classes, levels }
}

/// X1 to X8: the level of each character, and in `now` the type that an
/// override gives it.
fn explicit(classes: &[Class], pairs: &[u32], now: &mut [Class], base: u8) -> Vec<u8> {
    struct Open {
        level: u8,
        forced: Option<Class>,
        isolate: bool,
    }
    let bottom = Open { level: base, forced: None, isolate: false };
    let mut levels = alloc::vec![base; classes.len()];
    if !classes.iter().any(opens) {
        return levels;
    }
    let mut stack = alloc::vec![bottom];
    let (mut lost_isolates, mut lost_embeddings, mut open_isolates) = (0u32, 0u32, 0u32);
    for (i, c) in classes.iter().enumerate() {
        let (top, forced) = stack.last().map_or((base, None), |o| (o.level, o.forced));
        let right = match c {
            RLE | RLO | RLI => true,
            FSI => first_strong(classes, pairs, i + 1, pair(pairs, i).unwrap_or(classes.len())) == Some(true),
            _ => false,
        };
        // the least odd, or the least even, above the one in use
        let next = if right { (top + 1) | 1 } else { (top + 2) & !1 };
        let fits = next <= DEEPEST && lost_isolates == 0 && lost_embeddings == 0;
        match c {
            RLE | LRE | RLO | LRO => {
                if fits {
                    let forced = match c {
                        RLO => Some(R),
                        LRO => Some(L),
                        _ => None,
                    };
                    stack.push(Open { level: next, forced, isolate: false });
                } else if lost_isolates == 0 {
                    lost_embeddings += 1;
                }
            }
            RLI | LRI | FSI => {
                levels[i] = top;
                now[i] = forced.unwrap_or(*c);
                if fits {
                    open_isolates += 1;
                    stack.push(Open { level: next, forced: None, isolate: true });
                } else {
                    lost_isolates += 1;
                }
            }
            PDI => {
                if lost_isolates > 0 {
                    lost_isolates -= 1;
                } else if open_isolates > 0 {
                    lost_embeddings = 0;
                    while stack.pop().is_some_and(|o| !o.isolate) {}
                    open_isolates -= 1;
                }
                let (top, forced) = stack.last().map_or((base, None), |o| (o.level, o.forced));
                levels[i] = top;
                now[i] = forced.unwrap_or(PDI);
            }
            PDF => {
                if lost_isolates > 0 {
                } else if lost_embeddings > 0 {
                    lost_embeddings -= 1;
                } else if stack.len() > 1 && stack.last().is_some_and(|o| !o.isolate) {
                    stack.pop();
                }
            }
            B => {
                stack.truncate(1);
                (lost_isolates, lost_embeddings, open_isolates) = (0, 0, 0);
            }
            BN => {}
            _ => {
                levels[i] = top;
                now[i] = forced.unwrap_or(*c);
            }
        }
    }
    levels
}

/// W1 to W7.
fn weak(now: &mut [Class], start: Class) {
    // W1 to W3; `before` has the type that W1 left
    let (mut before, mut strong) = (start, start);
    for kind in now.iter_mut() {
        let mut t = *kind;
        if t == NSM {
            t = if opens_isolate(before) || before == PDI { ON } else { before };
        }
        before = t;
        *kind = match t {
            L | R | AL => {
                strong = t;
                if t == AL { R } else { t }
            }
            EN if strong == AL => AN,
            _ => t,
        };
    }
    // W4
    for k in 1..now.len().saturating_sub(1) {
        let (a, b) = (now[k - 1], now[k + 1]);
        if a == b && matches!((now[k], a), (ES, EN) | (CS, EN | AN)) {
            now[k] = a;
        }
    }
    // W5 and W6
    let (mut k, mut strong) = (0, start);
    while k < now.len() {
        match now[k] {
            ET => {
                let end = k + now[k..].iter().take_while(|c| **c == ET).count();
                let number = k > 0 && now[k - 1] == EN || now.get(end) == Some(&EN);
                now[k..end].fill(if number { EN } else { ON });
                k = end;
                continue;
            }
            ES | CS => now[k] = ON,
            _ => {}
        }
        k += 1;
    }
    for kind in now {
        match *kind {
            t @ (L | R) => strong = t,
            EN if strong == L => *kind = L,
            _ => {}
        }
    }
}

/// The direction that a type has for the neutral ones (N0 and N1).
fn strong(c: Class) -> Option<Class> {
    match c {
        L => Some(L),
        R | EN | AN => Some(R),
        _ => None,
    }
}

/// A bracket: whether it opens, and the character that closes it. The two
/// pairs that are canonically equivalent are one.
fn bracket(c: char) -> Option<(bool, char)> {
    let one = |c| if c == '\u{232A}' { '\u{3009}' } else { c };
    let other = mirror(c)?;
    let opens = |c: char| u16::try_from(c as u32).is_ok_and(|c| tables::OPEN.binary_search(&c).is_ok());
    if opens(c) {
        Some((true, one(other)))
    } else if opens(other) {
        Some((false, one(c)))
    } else {
        None
    }
}

/// N0.
fn brackets(sequence: &[u32], chars: &[char], classes: &[Class], now: &mut [Class], start: Class, embedding: Class) {
    // BD16
    let mut open: Vec<(char, usize)> = Vec::new();
    let mut pairs: Vec<(usize, usize)> = Vec::new();
    for (k, i) in sequence.iter().enumerate() {
        if now[k] != ON {
            continue;
        }
        match bracket(chars[*i as usize]) {
            Some((true, _)) if open.len() == BRACKETS => return,
            Some((true, close)) => open.push((close, k)),
            Some((false, close)) => {
                if let Some(n) = open.iter().rposition(|o| o.0 == close) {
                    // in the order of the opening ones: what is after its place is inside it
                    let from = open[n].1;
                    pairs.insert(pairs.partition_point(|p| p.0 < from), (from, k));
                    open.truncate(n);
                }
            }
            None => {}
        }
    }
    for (from, to) in pairs {
        let (mut same, mut other) = (false, false);
        for kind in &now[from + 1..to] {
            match strong(*kind) {
                Some(d) if d == embedding => {
                    same = true;
                    break;
                }
                Some(_) => other = true,
                None => {}
            }
        }
        if !same && !other {
            continue;
        }
        // only the other direction is inside: it holds when it comes before too, and otherwise the one of the
        // embedding, which is also what `same` asks
        let before = || now[..from].iter().rev().find_map(|c| strong(*c)).unwrap_or(start);
        let to_be = if same { embedding } else { before() };
        for k in [from, to] {
            let marks = sequence[k + 1..].iter().take_while(|i| classes[**i as usize] == NSM).count();
            now[k..=k + marks].fill(to_be);
        }
    }
}

/// N1 and N2.
fn neutral(now: &mut [Class], (start, end): (Class, Class), embedding: Class) {
    let (mut before, mut k) = (start, 0);
    while k < now.len() {
        if let Some(d) = strong(now[k]) {
            before = d;
            k += 1;
            continue;
        }
        let from = k;
        while k < now.len() && is_neutral(now[k]) {
            k += 1;
        }
        let after = now.get(k).and_then(|c| strong(*c)).unwrap_or(end);
        let to_be = if before == after { before } else { embedding };
        now[from..k].fill(to_be);
        // whatever is neither strong nor neutral would stop here for ever
        k = k.max(from + 1);
    }
}

/// L1: gives the level of the paragraph to the separators, and to the spaces
/// before them and at the end of the line. Both are of a whole line.
pub fn reset(classes: &[Class], levels: &mut [u8], base: u8) {
    let mut ends = true;
    for (c, level) in classes.iter().zip(levels).rev() {
        ends = match c {
            B | S => true,
            WS | LRI | RLI | FSI | PDI => ends,
            c if is_removed(*c) => ends,
            _ => false,
        };
        if ends {
            *level = base;
        }
    }
}

/// L2: turns over `items`, which come in the order they are written, by the
/// level of each one; then they go from left to right.
pub fn reorder<T>(items: &mut [T], level: impl Fn(&T) -> u8) {
    let highest = items.iter().map(&level).max().unwrap_or(0);
    let Some(lowest) = items.iter().map(&level).filter(|l| l & 1 == 1).min() else { return };
    for now in (lowest..=highest).rev() {
        items.chunk_by_mut(|a, b| (level(a) >= now) == (level(b) >= now)).filter(|run| level(&run[0]) >= now).for_each(<[T]>::reverse);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn all(names: &str) -> Vec<Class> {
        let of = |n: &str| match n {
            "NI" => ON,
            _ => *crate::CLASSES.iter().find(|c| alloc::format!("{c:?}") == n).unwrap(),
        };
        names.split_whitespace().map(of).collect()
    }

    /// The types that W1 to W7 leave.
    fn weak_of(start: Class, types: &str) -> Vec<Class> {
        let mut now = all(types);
        weak(&mut now, start);
        now
    }

    #[test]
    fn weak_types() {
        // the examples of the text for each rule; what a later rule changes too is as that rule leaves it
        for (start, before, after) in [
            // W1
            (R, "AL NSM NSM", "R R R"),
            (R, "NSM", "R"),
            (R, "LRI NSM", "LRI ON"),
            (R, "PDI NSM", "PDI ON"),
            (R, "EN NSM", "EN EN"),
            (R, "WS NSM", "WS WS"),
            // W2 and W3
            (R, "AL EN", "R AN"),
            (R, "AL NI EN", "R ON AN"),
            (R, "NI EN", "ON EN"),
            (R, "L NI EN", "L ON L"),
            (R, "R NI EN", "R ON EN"),
            (R, "AL NSM EN", "R R AN"),
            (R, "AL R EN", "R R EN"),
            // W4
            (R, "EN ES EN", "EN EN EN"),
            (R, "EN CS EN", "EN EN EN"),
            (R, "AN CS AN", "AN AN AN"),
            (R, "AN ES AN", "AN ON AN"),
            (R, "EN CS CS EN", "EN ON ON EN"),
            (R, "EN CS EN CS EN", "EN EN EN EN EN"),
            (R, "AL EN CS EN", "R AN AN AN"),
            // W5
            (R, "ET ET EN", "EN EN EN"),
            (R, "EN ET ET", "EN EN EN"),
            (R, "AN ET EN", "AN EN EN"),
            (R, "EN ET ET EN", "EN EN EN EN"),
            (R, "ET NSM EN", "EN EN EN"),
            // W6
            (R, "AN ET", "AN ON"),
            (R, "L ES EN", "L ON L"),
            (R, "EN CS AN", "EN ON AN"),
            (R, "ET AN", "ON AN"),
            // W7
            (L, "NI EN", "ON L"),
            (L, "ET EN", "L L"),
            (L, "R NI EN", "R ON EN"),
        ] {
            assert_eq!(weak_of(start, before), all(after), "{start:?} {before}");
        }
    }

    #[test]
    fn neutral_types() {
        // with L at the end, R at the start and an embedding from right to left or from left to right
        for (start, end, before, after) in [
            (L, L, "L NI L", "L L L"),
            (L, L, "R NI R", "R R R"),
            (L, L, "R NI AN", "R R AN"),
            (L, L, "R NI EN", "R R EN"),
            (L, L, "AN NI R", "AN R R"),
            (L, L, "AN NI AN", "AN R AN"),
            (L, L, "AN NI EN", "AN R EN"),
            (L, L, "EN NI R", "EN R R"),
            (L, L, "EN NI AN", "EN R AN"),
            (L, L, "EN NI EN", "EN R EN"),
            (R, L, "L NI", "L L"),
            (R, L, "NI R", "R R"),
            (R, L, "R NI", "R e"),
            (R, L, "NI L", "e L"),
            (R, L, "NI WS S B LRI PDI", "e e e e e e"),
            (R, L, "L NI WS R", "L e e R"),
        ] {
            for embedding in [L, R] {
                let mut now = all(before);
                neutral(&mut now, (start, end), embedding);
                assert_eq!(now, all(&after.replace('e', if embedding == L { "L" } else { "R" })), "{before}");
            }
        }
    }

    #[test]
    fn every_class_has_its_number() {
        for (n, c) in crate::CLASSES.iter().enumerate() {
            assert_eq!(*c as usize, n);
        }
    }
}
