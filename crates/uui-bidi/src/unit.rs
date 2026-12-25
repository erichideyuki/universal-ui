// SPDX-License-Identifier: MPL-2.0

//! What an arrow crosses, what a word is, and what an engine draws as one.

use crate::{Class, class};

/// A character that sets a direction and has no drawing.
pub fn is_direction_control(c: char) -> bool {
    matches!(c, '\u{61C}' | '\u{200E}' | '\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// A character of the Hebrew and Arabic blocks: the marks after it are drawn
/// with it.
pub fn is_base(c: char) -> bool {
    matches!(c, '\u{590}'..='\u{8FF}' | '\u{FB1D}'..='\u{FDFF}' | '\u{FE70}'..='\u{FEFC}') && c != '\u{61C}'
}

/// A mark that is drawn over the character before it.
pub fn is_mark(c: char) -> bool {
    c >= '\u{300}' && class(c) == Class::NSM
}

/// How many bytes of marks `text` starts with: what is drawn with the
/// [base](is_base) before it.
pub fn marks(text: &str) -> usize {
    text.find(|c| !is_mark(c)).unwrap_or(text.len())
}

/// It goes with a base: a mark, or what joins and parts letters.
pub(crate) fn extends(c: char) -> bool {
    matches!(c, '\u{200C}' | '\u{200D}') || is_mark(c)
}

/// An arrow stops at `at`, a place between two characters: it is not in the
/// middle of a cluster. A control of direction goes with what is before it in its line, a mark with its base when
/// that is of Hebrew or Arabic; anything else is alone.
pub fn starts(text: &str, at: usize) -> bool {
    let Some(c) = text[at..].chars().next() else { return true };
    if at == 0 || c < '\u{300}' {
        return true;
    }
    if is_direction_control(c) {
        // the first of a line goes with no break: it gives the line its direction
        return text[..at].ends_with('\n');
    }
    if !extends(c) {
        return true;
    }
    // back to a base, over what goes with one
    text[..at].chars().rev().find(|c| is_base(*c) || !(is_direction_control(*c) || extends(*c))).is_none_or(|c| !is_base(c))
}

/// The next stop of the caret after `at`; the end when there is none.
pub fn next(text: &str, at: usize) -> usize {
    text[at..].char_indices().skip(1).map(|(i, _)| at + i).find(|i| starts(text, *i)).unwrap_or(text.len())
}

/// The stop of the caret before `at`; the start when there is none.
pub fn prev(text: &str, at: usize) -> usize {
    text[..at].char_indices().rev().map(|(i, _)| i).find(|i| starts(text, *i)).unwrap_or(0)
}

/// The character at `at` belongs to a word: its cluster is of a letter or a
/// digit. False at the end of the text.
pub fn within_word(text: &str, at: usize) -> bool {
    let Some(c) = text[at..].chars().next() else { return false };
    if c.is_alphanumeric() || starts(text, at) {
        return c.is_alphanumeric();
    }
    text[prev(text, at)..].chars().next().is_some_and(char::is_alphanumeric)
}

/// A word starts at `at`.
pub fn starts_word(text: &str, at: usize) -> bool {
    starts(text, at) && within_word(text, at) && (at == 0 || !within_word(text, prev(text, at)))
}

/// Goes back over clusters while they are in a word, or while they are not.
fn back(text: &str, mut at: usize, word: bool) -> usize {
    while at > 0 {
        let to = prev(text, at);
        if within_word(text, to) != word {
            break;
        }
        at = to;
    }
    at
}

fn on(text: &str, mut at: usize, word: bool) -> usize {
    while at < text.len() && within_word(text, at) == word {
        at = next(text, at);
    }
    at
}

/// Start of the word before `at`.
pub fn prev_word(text: &str, at: usize) -> usize {
    back(text, back(text, at, false), true)
}

/// Start of the word after `at`.
pub fn next_word(text: &str, at: usize) -> usize {
    on(text, on(text, at, true), false)
}

/// The run of letters and digits, or of other characters, at `at`, inside a
/// line; at the end of the text, the last one.
pub fn word_around(text: &str, at: usize) -> (usize, usize) {
    let word = if at < text.len() { within_word(text, at) } else { at > 0 && within_word(text, prev(text, at)) };
    let from = text[..at].rfind('\n').map_or(0, |i| i + 1);
    let to = text[at..].find('\n').map_or(text.len(), |i| at + i);
    (from + back(&text[from..], at - from, word), on(&text[..to], at, word))
}
