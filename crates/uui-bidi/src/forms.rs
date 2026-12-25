// SPDX-License-Identifier: MPL-2.0

//! The joined forms of the Arabic letters, one character for each
//! (U+FB50 to U+FDFF and U+FE70 to U+FEFC). The rules of joining are those of the
//! Unicode Standard, 9.2.

use alloc::string::String;
use alloc::vec::Vec;

use crate::Class;
use crate::tables::FORMS;
use crate::uax9::{Levels, is_removed};
use crate::unit::is_mark;

const FIRST: u32 = 0x621;
const LAM: char = '\u{644}';
/// The alefs that make one glyph with a lam, each with two forms from U+FEF5 on.
const ALEFS: [char; 4] = ['\u{622}', '\u{623}', '\u{625}', '\u{627}'];
const LAM_ALEF: u32 = 0xFEF5;

/// Joined on the side of what is at its right, and at its left, as it is seen.
const RIGHT: u8 = 1;
const LEFT: u8 = 2;

/// The first form of a letter and how it joins: 1 not at all, 2 to the right, 3 to both sides.
fn letter(c: char) -> Option<(u32, u16)> {
    let entry = *FORMS.get((c as usize).checked_sub(FIRST as usize)?)?;
    (entry != 0).then_some((0xFB50 + u32::from(entry >> 2), entry & 3))
}

/// The sides on which each character is joined; empty when none is.
pub(crate) fn joined(chars: &[char], bidi: &Levels) -> Vec<u8> {
    let mut out = Vec::new();
    // the last character that was not transparent: where, and the sides it could join
    let mut before: Option<(usize, u8)> = None;
    let mut run = bidi.base;
    for (i, c) in chars.iter().enumerate() {
        let class = bidi.classes[i];
        // letters join inside one level run (UAX #9, 3.5)
        if !is_removed(class) && bidi.levels[i] != run {
            (run, before) = (bidi.levels[i], None);
        }
        let sides = match c {
            '\u{640}' | '\u{200D}' => RIGHT | LEFT,
            '\u{200C}' => 0,
            '\u{200E}' | '\u{200F}' | '\u{61C}' => continue,
            _ if class == Class::NSM || is_removed(class) => continue,
            _ => match letter(*c) {
                Some((_, 3)) => RIGHT | LEFT,
                Some((_, 2)) => RIGHT,
                _ => 0,
            },
        };
        // from right to left, this one is at the left of the one before
        let (here, there) = if run & 1 == 1 { (RIGHT, LEFT) } else { (LEFT, RIGHT) };
        if let Some((j, others)) = before
            && sides & here != 0
            && others & there != 0
        {
            out.resize(chars.len(), 0);
            out[i] |= here;
            out[j] |= there;
        }
        before = Some((i, sides));
    }
    out
}

/// The form of a letter; the character itself when it has none.
pub(crate) fn form(c: char, joined: u8) -> char {
    let Some((first, kind)) = letter(c) else { return c };
    let n = match (kind, joined) {
        (2 | 3, RIGHT) => 1,
        (3, LEFT) => 2,
        (3, 3) => 3,
        _ => 0,
    };
    // the only letter whose forms are not together
    let first = if c == '\u{649}' && n > 1 { 0xFBE8 - 2 } else { first };
    char::from_u32(first + n).unwrap_or(c)
}

/// The ligature of a lam, joined so, and the alef after it.
pub(crate) fn lam_alef(lam: char, alef: char, joined: u8) -> Option<char> {
    let n = ALEFS.iter().position(|a| *a == alef).filter(|_| lam == LAM && joined & LEFT != 0)?;
    char::from_u32(LAM_ALEF + 2 * n as u32 + u32::from(joined & RIGHT != 0))
}

/// The letter of a form, the alef when it is the ligature of a lam, and the sides on which it is joined.
fn letters(c: char) -> Option<(char, Option<char>, u8)> {
    const SIDES: [u8; 4] = [0, RIGHT, LEFT, RIGHT | LEFT];
    let code = c as u32;
    if (LAM_ALEF..LAM_ALEF + 8).contains(&code) {
        let n = (code - LAM_ALEF) as usize;
        return Some((LAM, Some(ALEFS[n / 2]), SIDES[n % 2]));
    }
    if matches!(code, 0xFBE8 | 0xFBE9) {
        return Some(('\u{649}', None, SIDES[(code - 0xFBE8) as usize + 2]));
    }
    let mut all = (FIRST..).zip(&FORMS).filter(|(_, e)| **e != 0);
    all.find_map(|(c, e)| {
        let count = if c == 0x649 { 2 } else { [0, 1, 2, 4][usize::from(e & 3)] };
        let n = code.checked_sub(0xFB50 + u32::from(e >> 2)).filter(|n| *n < count)?;
        Some((char::from_u32(c)?, None, SIDES[n as usize]))
    })
}

/// The same letters without their joined forms, in the order they are written,
/// for a font that has the letters and not the forms. None when there is no form
/// in the text.
pub fn base_of(text: &str) -> Option<String> {
    if !text.chars().any(|c| letters(c).is_some()) {
        return None;
    }
    let mut out = String::new();
    for c in text.chars() {
        let (first, alef, _) = letters(c).unwrap_or((c, None, 0));
        out.push(first);
        out.extend(alef);
    }
    debug_assert!(out.chars().filter(|c| is_mark(*c)).eq(text.chars().filter(|c| is_mark(*c))));
    Some(out)
}

/// A form with marks after it as the letter itself, between joiners that ask for the same form: a system that shapes
/// the letters places the marks better over these. None when it does not start with a form.
///
/// The text does not tell which marks of a lam with an alef are of each: from a tanween of fatha on they go to the alef,
/// where it is mostly written, and the others to the lam.
pub fn to_shape(text: &str) -> Option<String> {
    let (letter, alef, sides) = letters(text.chars().next()?)?;
    let marks = text.trim_start_matches(|c| !is_mark(c));
    let (own, others) = marks.split_at(alef.and_then(|_| marks.find('\u{64B}')).unwrap_or(marks.len()));
    let mut out = String::with_capacity(text.len() + 6);
    let mut put = |c: char, on: bool| if on { out.push(c) };
    put('\u{200D}', sides & RIGHT != 0);
    put(letter, true);
    own.chars().for_each(|c| put(c, true));
    put(alef.unwrap_or(LAM), alef.is_some());
    others.chars().for_each(|c| put(c, true));
    put('\u{200D}', sides & LEFT != 0);
    Some(out)
}
