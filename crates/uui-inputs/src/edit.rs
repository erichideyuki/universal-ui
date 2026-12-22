// SPDX-License-Identifier: MPL-2.0

//! The text being edited: caret, selection and the editing keys, with no
//! pixels. The caret moves by `char`, not by grapheme cluster.

use alloc::string::String;

use uui_core::{EventCx, Key, Mods};

/// A text with a caret and an anchor, both byte positions at `char`
/// boundaries.
#[derive(Clone, Debug, Default)]
pub(crate) struct Editor {
    text: String,
    caret: usize,
    anchor: usize,
    /// Line breaks are kept.
    pub multiline: bool,
    /// Most characters it takes.
    pub max: Option<usize>,
}

/// What a key did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Edited {
    /// Only the caret or the selection, or nothing.
    Moved,
    /// The text.
    Changed,
}

impl Editor {
    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn caret(&self) -> usize {
        self.caret
    }

    /// Start and end of the selection; equal when there is none.
    pub fn selection(&self) -> (usize, usize) {
        (self.caret.min(self.anchor), self.caret.max(self.anchor))
    }

    pub fn selected(&self) -> &str {
        let (a, b) = self.selection();
        &self.text[a..b]
    }

    /// Replaces everything; the caret goes to the end.
    pub fn set(&mut self, text: &str) {
        self.text = text.into();
        self.caret = self.text.len();
        self.anchor = self.caret;
    }

    fn boundary(&self, mut at: usize) -> usize {
        at = at.min(self.text.len());
        while !self.text.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    pub fn move_to(&mut self, at: usize, extend: bool) {
        self.caret = self.boundary(at);
        if !extend {
            self.anchor = self.caret;
        }
    }

    pub fn select(&mut self, from: usize, to: usize) {
        self.anchor = self.boundary(from);
        self.caret = self.boundary(to);
    }

    pub fn prev(&self, at: usize) -> usize {
        self.text[..at].char_indices().next_back().map_or(0, |c| c.0)
    }

    pub fn next(&self, at: usize) -> usize {
        self.text[at..].chars().next().map_or(at, |c| at + c.len_utf8())
    }

    /// Start of the word before `at`.
    fn word_left(&self, at: usize) -> usize {
        let head = self.text[..at].trim_end_matches(|c: char| !c.is_alphanumeric());
        head.trim_end_matches(char::is_alphanumeric).len()
    }

    /// Start of the word after `at`.
    fn word_right(&self, at: usize) -> usize {
        let tail = self.text[at..].trim_start_matches(char::is_alphanumeric);
        self.text.len() - tail.trim_start_matches(|c: char| !c.is_alphanumeric()).len()
    }

    /// Selects the run of letters and digits, or of other characters, at `at`.
    pub fn select_word(&mut self, at: usize) {
        let at = self.boundary(at);
        let kind = self.text[at..].chars().next().or_else(|| self.text.chars().next_back()).is_some_and(char::is_alphanumeric);
        let same = |c: char| c.is_alphanumeric() == kind && c != '\n';
        let from = self.text[..at].trim_end_matches(same).len();
        let to = self.text.len() - self.text[at..].trim_start_matches(same).len();
        self.select(from, to);
    }

    /// A press of the pointer at `at`: one places the caret (or extends the
    /// selection), two select the word, three the text. A second press on a
    /// secret text selects it all, because words would tell where the spaces
    /// are. True when a drag goes on extending the selection.
    pub fn press(&mut self, at: usize, count: u8, extend: bool, secret: bool) -> bool {
        match count {
            0 | 1 => self.move_to(at, extend),
            2 if !secret => self.select_word(at),
            _ => self.select(0, self.text.len()),
        }
        count <= 1
    }

    /// Puts `new` in place of the selection, without what a field cannot hold
    /// and cut at the limit. True when the text changed.
    pub fn insert(&mut self, new: &str) -> bool {
        let (a, b) = self.selection();
        let kept = self.text.chars().count() - self.text[a..b].chars().count();
        let room = self.max.map_or(usize::MAX, |m| m.saturating_sub(kept));
        let multiline = self.multiline;
        let new: String = new
            .chars()
            .filter_map(|c| match c {
                '\n' if multiline => Some('\n'),
                '\r' if multiline => None,
                '\n' | '\r' | '\t' => Some(' '),
                c if c.is_control() => None,
                c => Some(c),
            })
            .take(room)
            .collect();
        if new.is_empty() && a == b {
            return false;
        }
        let changed = self.text[a..b] != new;
        self.text.replace_range(a..b, &new);
        self.move_to(a + new.len(), false);
        changed
    }

    /// Backspace (`back`) or Delete.
    fn delete(&mut self, back: bool, word: bool) -> bool {
        if self.caret == self.anchor {
            let to = match (back, word) {
                (true, false) => self.prev(self.caret),
                (true, true) => self.word_left(self.caret),
                (false, false) => self.next(self.caret),
                (false, true) => self.word_right(self.caret),
            };
            self.anchor = to;
        }
        self.insert("")
    }

    /// The keys every field shares, clipboard included; `None` when the key is
    /// not an editing one. Lines (Up, Down, Home, End of a wrapped line) are
    /// the multiline field's own business.
    pub fn key(&mut self, cx: &mut EventCx<'_>, key: Key, mods: Mods, read_only: bool, secret: bool) -> Option<Edited> {
        let command = (mods.ctrl || mods.meta) && !mods.alt;
        let word = mods.ctrl || mods.alt;
        let (a, b) = self.selection();
        let changed = |on: bool| if on { Edited::Changed } else { Edited::Moved };
        Some(match key {
            Key::Left | Key::Right => {
                let back = key == Key::Left;
                let to = if mods.meta {
                    if back { 0 } else { self.text.len() }
                } else if word {
                    if back { self.word_left(self.caret) } else { self.word_right(self.caret) }
                } else if a != b && !mods.shift {
                    if back { a } else { b }
                } else if back {
                    self.prev(self.caret)
                } else {
                    self.next(self.caret)
                };
                self.move_to(to, mods.shift);
                Edited::Moved
            }
            Key::Home | Key::End => {
                self.move_to(if key == Key::Home { 0 } else { self.text.len() }, mods.shift);
                Edited::Moved
            }
            Key::Backspace | Key::Delete => changed(!read_only && self.delete(key == Key::Backspace, word)),
            Key::Letter('a') if command => {
                self.select(0, self.text.len());
                Edited::Moved
            }
            Key::Letter(l @ ('c' | 'x')) if command => {
                // a password never leaves the field
                let mut out = Edited::Moved;
                if !secret && a != b {
                    cx.copy(self.selected().into());
                    if l == 'x' && !read_only {
                        out = changed(self.insert(""));
                    }
                }
                out
            }
            Key::Letter('v') if command => {
                if !read_only {
                    cx.request_paste();
                }
                Edited::Moved
            }
            // the character comes as text; the key must not reach a parent
            Key::Space => Edited::Moved,
            _ => return None,
        })
    }
}
