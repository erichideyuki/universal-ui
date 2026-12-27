// SPDX-License-Identifier: MPL-2.0

//! Texts without case and without accents, for sorting and for finding.

use alloc::vec::Vec;

/// The letter under a small one with an accent. The Latin letters of Western and Central Europe; the others stay.
fn base(c: char) -> char {
    match c {
        'à'..='å' | 'ā' | 'ă' | 'ą' | 'ǎ' => 'a',
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => 'c',
        'ď' | 'đ' => 'd',
        'è'..='ë' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => 'e',
        'ĝ' | 'ğ' | 'ġ' | 'ģ' => 'g',
        'ĥ' | 'ħ' => 'h',
        'ì'..='ï' | 'ĩ' | 'ī' | 'ĭ' | 'į' | 'ı' => 'i',
        'ĵ' => 'j',
        'ķ' => 'k',
        'ĺ' | 'ļ' | 'ľ' | 'ŀ' | 'ł' => 'l',
        'ñ' | 'ń' | 'ņ' | 'ň' => 'n',
        'ò'..='ö' | 'ø' | 'ō' | 'ŏ' | 'ő' => 'o',
        'ŕ' | 'ŗ' | 'ř' => 'r',
        'ś' | 'ŝ' | 'ş' | 'š' | 'ș' => 's',
        'ţ' | 'ť' | 'ŧ' | 'ț' => 't',
        'ù'..='ü' | 'ũ' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => 'u',
        'ŵ' => 'w',
        'ý' | 'ÿ' | 'ŷ' => 'y',
        'ź' | 'ż' | 'ž' => 'z',
        _ => c,
    }
}

/// An accent that comes after its letter.
fn is_mark(c: char) -> bool {
    ('\u{300}'..='\u{36F}').contains(&c)
}

/// The letters of a text as they are compared, each with where its own starts.
pub fn folded(text: &str) -> impl Iterator<Item = (usize, char)> + Clone + '_ {
    text.char_indices().filter(|(_, c)| !is_mark(*c)).flat_map(|(i, c)| c.to_lowercase().filter(|c| !is_mark(*c)).map(move |c| (i, base(c))))
}

/// What is looked for in many texts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Needle {
    letters: Vec<char>,
    ascii: Option<Vec<u8>>,
}

impl Needle {
    pub fn new(text: &str) -> Needle {
        let letters: Vec<char> = folded(text).map(|(_, c)| c).collect();
        let ascii = letters.iter().map(|c| u8::try_from(*c).ok().filter(u8::is_ascii)).collect();
        Needle { letters, ascii }
    }

    pub fn is_empty(&self) -> bool {
        self.letters.is_empty()
    }

    /// Where it is in a text, in bytes of it: the first place from `from` on.
    pub fn find(&self, text: &str, from: usize) -> Option<(usize, usize)> {
        if self.is_empty() {
            return None;
        }
        if text.is_ascii() {
            // no letter here can be one of the others
            let word = self.ascii.as_ref()?;
            let bytes = text.as_bytes().get(from..)?;
            // most places are ruled out by the first letter, which is a small one in the word
            let last = bytes.len().checked_sub(word.len())?;
            let at = (0..=last).find(|at| bytes[*at].to_ascii_lowercase() == word[0] && bytes[*at + 1..][..word.len() - 1].eq_ignore_ascii_case(&word[1..]))? + from;
            return Some((at, at + word.len()));
        }
        let mut rest = folded(text.get(from..)?);
        loop {
            let mut here = rest.clone();
            if self.letters.iter().all(|l| here.next().is_some_and(|(_, c)| c == *l)) {
                let start = rest.next()?.0;
                // up to the next letter, with the accents that follow
                return Some((from + start, here.next().map_or(text.len(), |(i, _)| from + i)));
            }
            rest.next()?;
        }
    }

    pub fn starts(&self, text: &str) -> bool {
        let mut here = folded(text);
        self.letters.iter().all(|l| here.next().is_some_and(|(_, c)| c == *l))
    }

    pub fn ends(&self, text: &str) -> bool {
        let count = folded(text).count();
        count >= self.letters.len() && folded(text).skip(count - self.letters.len()).map(|(_, c)| c).eq(self.letters.iter().copied())
    }

    pub fn is(&self, text: &str) -> bool {
        folded(text).map(|(_, c)| c).eq(self.letters.iter().copied())
    }
}

/// A text as bytes whose order is that of the text: digits that follow each other are one number, before any letter.
pub fn ordered(text: &str) -> Ordered<'_> {
    Ordered { rest: text, bytes: [0; 4], at: 0, end: 0, digits: 0 }
}

/// See [`ordered`].
pub struct Ordered<'a> {
    rest: &'a str,
    bytes: [u8; 4],
    at: usize,
    end: usize,
    digits: usize,
}

impl Iterator for Ordered<'_> {
    type Item = u8;

    fn next(&mut self) -> Option<u8> {
        if self.at < self.end {
            self.at += 1;
            return Some(self.bytes[self.at - 1]);
        }
        if self.digits > 0 {
            self.digits -= 1;
            let digit = self.rest.as_bytes()[0];
            self.rest = &self.rest[1..];
            return Some(digit);
        }
        if self.rest.starts_with(|c: char| c.is_ascii_digit()) {
            let end = self.rest.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(self.rest.len());
            // zeros before a number say nothing; one is left of a zero
            let zeros = self.rest.bytes().take(end - 1).take_while(|b| *b == b'0').count();
            self.rest = &self.rest[zeros..];
            // a longer number is a larger one
            self.digits = end - zeros;
            (self.bytes[0], self.at, self.end) = (self.digits.min(255) as u8, 0, 1);
            return Some(b'0');
        }
        loop {
            let c = self.rest.chars().next()?;
            self.rest = &self.rest[c.len_utf8()..];
            if is_mark(c) {
                continue;
            }
            let small = c.to_lowercase().next().map_or(c, base);
            (self.at, self.end) = (0, small.encode_utf8(&mut self.bytes).len());
            return self.next();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::string::String;

    #[test]
    fn a_text_is_found_without_case_and_accents() {
        let find = |what: &str, text: &str| Needle::new(what).find(text, 0).map(|(a, b)| &text[a..b]).map(String::from);
        assert_eq!(find("sao", "Em São Paulo").as_deref(), Some("São"));
        assert_eq!(find("SÃO", "em sao paulo").as_deref(), Some("sao"));
        assert_eq!(find("e", "cafe\u{301}s").as_deref(), Some("e\u{301}"));
        assert_eq!(find("zz", "pizza").as_deref(), Some("zz"));
        assert_eq!(find("xyz", "xy"), None);
        assert_eq!(find("", "xy"), None);
        assert_eq!(find("ção", "acao"), Some("cao".into()));
        let twice = Needle::new("an");
        assert_eq!(twice.find("banana", 2), Some((3, 5)));
        assert!(Needle::new("são").starts("SAO X") && Needle::new("x").ends("SAO X") && Needle::new("acao").is("AÇÃO"));
        assert!(!Needle::new("abc").ends("bc"));
        assert_eq!(folded("ÀÉÎõü").map(|(_, c)| c).collect::<String>(), "aeiou");
    }

    #[test]
    fn texts_are_in_their_order() {
        let mut names = ["Row 10", "row 9", "Row 010b", "Érica", "erva", "Zoe", "Ana", "", "2", "10", "águia", "Row 0"];
        names.sort_by(|a, b| ordered(a).cmp(ordered(b)));
        assert_eq!(names, ["", "2", "10", "águia", "Ana", "Érica", "erva", "Row 0", "row 9", "Row 10", "Row 010b", "Zoe"]);
    }
}
