// SPDX-License-Identifier: MPL-2.0

//! The text being edited: caret, selection and the editing keys, with no
//! pixels. What an arrow crosses and what a word is are those of [`uui_core::unit`].

use alloc::borrow::Cow;
use alloc::string::String;

use uui_core::{Direction, Env, EventCx, Key, Mods, ParagraphSpan, unit};

/// Where the caret goes: a byte, and whether it is by the side of the character at it, or of the one
/// before. They are apart only where text of two directions meets.
pub(crate) type Place = (usize, bool);

/// A text with a caret and an anchor, both byte positions at `char`
/// boundaries.
#[derive(Clone, Debug, Default)]
pub(crate) struct Editor {
    text: String,
    caret: usize,
    anchor: usize,
    /// The caret is by the character at it: it came back over it, or was put there.
    leading: bool,
    /// The direction of the paragraph the arrows started in. They keep their sense through
    /// the others until something else moves the caret.
    arrows: Option<bool>,
    /// The direction of the text, when its letters do not tell it.
    pub direction: Direction,
    /// Line breaks are kept.
    pub multiline: bool,
    /// Most characters it takes.
    pub max: Option<usize>,
    /// What is written becomes capital letters, or small ones.
    pub case: Option<Case>,
    /// How it was before the last change, and what of it went; to undo twice is to do it again.
    before: Option<(String, usize, usize)>,
    /// What came in its place.
    came: (usize, usize),
    /// Where the next letter goes on with the change of now: what is typed in a row is undone at once.
    typing: Option<usize>,
}

/// The letters a field makes of those written in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// Capital letters.
    Upper,
    /// Small letters.
    Lower,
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

    pub fn place(&self) -> Place {
        (self.caret, self.leading)
    }

    /// The other end of the selection.
    pub fn anchor(&self) -> usize {
        self.anchor
    }

    /// The paragraph is drawn against the window: an arrow to the start of the window goes on in the text.
    /// The bullets of a secret text never are, and an empty line has no direction.
    fn turned(&self, env: &mut Env, secret: bool) -> bool {
        let rtl = env.is_rtl();
        let drawn = || {
            let p = ParagraphSpan::at(&self.text, self.caret);
            if p.from == p.to && self.direction == Direction::Auto { rtl } else { env.is_text_rtl(p.line(&self.text, (p.from, p.to)).direction(self.direction)) }
        };
        !secret && self.arrows.unwrap_or_else(drawn) != rtl
    }

    /// Only a caret, at the side of the text where the line of the window starts.
    pub fn at_start(&self, env: &mut Env) -> bool {
        self.caret == self.anchor && self.caret == if self.turned(env, false) { self.text.len() } else { 0 }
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
        self.move_to((self.text.len(), false), false);
        self.forget();
    }

    /// There is nothing to undo from here on.
    pub fn forget(&mut self) {
        (self.before, self.typing) = (None, None);
    }

    pub fn can_undo(&self) -> bool {
        self.before.is_some()
    }

    /// Takes back the last change, or does it again. True when there was one.
    pub fn undo(&mut self) -> bool {
        let Some((text, from, to)) = self.before.take() else { return false };
        self.before = Some((core::mem::replace(&mut self.text, text), self.came.0, self.came.1));
        self.came = (from, to);
        // what comes back is selected, as in the field of Windows
        self.select(from, to);
        self.typing = None;
        true
    }

    fn boundary(&self, mut at: usize) -> usize {
        at = at.min(self.text.len());
        while !self.text.is_char_boundary(at) {
            at -= 1;
        }
        at
    }

    pub fn move_to(&mut self, (at, leading): Place, extend: bool) {
        self.caret = self.boundary(at);
        self.leading = leading;
        self.arrows = None;
        if !extend {
            self.anchor = self.caret;
        }
    }

    pub fn select(&mut self, from: usize, to: usize) {
        self.anchor = self.boundary(from);
        self.move_to((to, to < from), true);
    }

    /// A press of the pointer at `at`: one places the caret (or extends the
    /// selection), two select the word, three the text. A second press on a
    /// secret text selects it all, because words would tell where the spaces
    /// are. True when a drag goes on extending the selection.
    pub fn press(&mut self, at: Place, count: u8, extend: bool, secret: bool) -> bool {
        match count {
            0 | 1 => self.move_to(at, extend),
            2 if !secret => {
                let (from, to) = unit::word_around(&self.text, at.0);
                self.select(from, to);
            }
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
        let new = match self.case {
            Some(Case::Upper) => Cow::Owned(new.to_uppercase()),
            Some(Case::Lower) => Cow::Owned(new.to_lowercase()),
            None => Cow::Borrowed(new),
        };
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
        if changed {
            // the first of them may take the place of something
            let letter = !new.is_empty() && new.chars().nth(1).is_none();
            if !letter || a != b || self.typing != Some(a) {
                self.before = Some((self.text.clone(), a, b));
                self.came.0 = a;
            }
            self.came.1 = a + new.len();
            self.typing = letter.then_some(a + new.len());
        }
        self.text.replace_range(a..b, &new);
        self.move_to((a + new.len(), false), false);
        changed
    }

    /// The stop of the caret beside it. The bullets of a secret text are crossed one by one: its marks are not told either.
    fn beside(&self, back: bool, secret: bool) -> usize {
        match (back, secret) {
            (true, false) => unit::prev(&self.text, self.caret),
            (false, false) => unit::next(&self.text, self.caret),
            (true, true) => self.boundary(self.caret.saturating_sub(1)),
            (false, true) => self.caret + self.text[self.caret..].chars().next().map_or(0, char::len_utf8),
        }
    }

    /// Backspace (`back`) or Delete.
    fn delete(&mut self, back: bool, word: bool, secret: bool) -> bool {
        if self.caret == self.anchor {
            let to = match (back, word) {
                // of a letter with marks, only the last one
                (true, false) => self.beside(true, true),
                (true, true) => unit::prev_word(&self.text, self.caret),
                (false, false) => self.beside(false, secret),
                (false, true) => unit::next_word(&self.text, self.caret),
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
                let turned = self.turned(cx.env, secret);
                let back = (key == Key::Left) != turned;
                let to = if mods.meta {
                    if back { 0 } else { self.text.len() }
                } else if word {
                    if back { unit::prev_word(&self.text, self.caret) } else { unit::next_word(&self.text, self.caret) }
                } else if a != b && !mods.shift {
                    if back { a } else { b }
                } else {
                    self.beside(back, secret)
                };
                self.move_to((to, back), mods.shift);
                self.arrows = Some(turned != cx.env.is_rtl());
                Edited::Moved
            }
            Key::Home | Key::End => {
                self.move_to(if key == Key::Home { (0, true) } else { (self.text.len(), false) }, mods.shift);
                Edited::Moved
            }
            Key::Backspace | Key::Delete => changed(!read_only && self.delete(key == Key::Backspace, word, secret)),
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
            Key::Letter('z') if command && !mods.shift => changed(!read_only && self.undo()),
            // the character comes as text; the key must not reach a parent
            Key::Space => Edited::Moved,
            _ => return None,
        })
    }
}
