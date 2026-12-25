// SPDX-License-Identifier: MPL-2.0

//! Text written from right to left: the Unicode Bidirectional Algorithm
//! (UAX #9), the joined forms of the Arabic letters, and the units that a caret
//! and a text engine go by. No pixels, no fonts (`docs/rtl.md` §3).
//!
//! ```
//! use uui_bidi::{Direction, Line, Paragraph};
//! let text = "a שלום (1)";
//! assert!(!Direction::Auto.is_plain(text));
//! let (paragraph, mut line) = (Paragraph::new(text, Direction::Auto, false), Line::default());
//! paragraph.line(0..paragraph.glyphs().len(), &mut line);
//! assert_eq!(line.text(), "a (1) םולש");
//! ```

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

extern crate alloc;

mod forms;
mod paragraph;
mod tables;
pub mod uax9;
mod unit;

pub use forms::{base_of, to_shape};
pub use paragraph::{Glyph, Line, Paragraph, Place};
pub use unit::{is_base, is_direction_control, is_mark, marks, next, next_word, prev, prev_word, starts, starts_word, within_word, word_around};

/// Which way a text or a window goes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Direction {
    /// A text: that of its first letter. A window: what its host says.
    #[default]
    Auto,
    /// Left to right.
    Ltr,
    /// Right to left.
    Rtl,
}

impl Direction {
    /// The text is drawn as it is written, and [`Paragraph`] has nothing to say
    /// about it.
    pub fn is_plain(self, text: &str) -> bool {
        self != Direction::Rtl && plain(text)
    }
}

/// The text has no character of a script written from right to left, and none
/// that sets a direction. It looks at the bytes only, and may answer false for a
/// few other characters.
pub fn plain(text: &str) -> bool {
    let mut bytes = text.as_bytes();
    // most texts are ASCII, eight bytes at a time
    while let Some((eight, rest)) = bytes.split_first_chunk()
        && u64::from_ne_bytes(*eight) & 0x8080_8080_8080_8080 == 0
    {
        bytes = rest;
    }
    let mut at = 0;
    // the first byte of every character before U+0580 is less, as are the
    // bytes after the first one
    while let Some(skip) = bytes[at..].iter().position(|b| *b >= 0xD6) {
        at += skip;
        let after = |n: usize| bytes.get(at + n).copied().unwrap_or(0);
        let stop = match bytes[at] {
            0xD6 => after(1) >= 0x90,
            0xD7..=0xDF => true,
            0xE0 => after(1) <= 0xA3,
            0xE2 => matches!((after(1), after(2)), (0x80, 0x8F | 0xAA..=0xAE) | (0x81, 0xA6..=0xA9)),
            0xEF => matches!(after(1), 0xAC..=0xB7 | 0xB9..=0xBB),
            0xF0 => matches!((after(1), after(2)), (0x90 | 0x9E, 0xA0..=0xBF)),
            _ => false,
        };
        if stop {
            return false;
        }
        at += 1;
    }
    true
}

/// `Bidi_Class` of a character, by its short names in Unicode.
#[allow(missing_docs, clippy::upper_case_acronyms)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    L,
    R,
    AL,
    EN,
    ES,
    ET,
    AN,
    CS,
    NSM,
    BN,
    B,
    S,
    WS,
    ON,
    LRE,
    LRO,
    RLE,
    RLO,
    PDF,
    LRI,
    RLI,
    FSI,
    PDI,
}

use Class::*;

/// In the order of the numbers of the tables.
const CLASSES: [Class; 23] = [L, R, AL, EN, ES, ET, AN, CS, NSM, BN, B, S, WS, ON, LRE, LRO, RLE, RLO, PDF, LRI, RLI, FSI, PDI];

/// The class of a character.
pub fn class(c: char) -> Class {
    let c = c as u32;
    match c {
        0..=0x7F => CLASSES[usize::from(tables::ASCII[c as usize])],
        // most of what is written in Hebrew and Arabic, without a search
        0x5D0..=0x5EA => R,
        0x620..=0x64A | 0x671..=0x6D3 | 0xFE80..=0xFEFC => AL,
        0x64B..=0x65F => NSM,
        _ => {
            let after = tables::CLASS.partition_point(|e| e >> 8 <= c);
            CLASSES[(tables::CLASS[after - 1] & 0xFF) as usize]
        }
    }
}

/// The character drawn in place of `c` from right to left: the other
/// parenthesis for a parenthesis.
pub fn mirror(c: char) -> Option<char> {
    // the few beyond 16 bits have a place in the private area, as tables.py says
    let c = match c as u32 {
        c @ 0x1DB00..=0x1DBFF => c - 0x1DB00 + 0xE000,
        0xE000..=0xE0FF => return None,
        c => c,
    };
    let c = u16::try_from(c).ok()?;
    let at = tables::MIRROR.binary_search_by_key(&c, |p| p.0).ok()?;
    let other = u32::from(tables::MIRROR[at].1);
    char::from_u32(if other >> 8 == 0xE0 { other - 0xE000 + 0x1DB00 } else { other })
}
