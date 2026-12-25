// SPDX-License-Identifier: MPL-2.0

//! The rules of UAX #9 one by one, with the examples of its text and others
//! made from what it says.

use uui_bidi::uax9::{is_removed, reorder, reset, resolve};
use uui_bidi::{Class, class, mirror};

/// Capitals are Hebrew letters, as in the examples of the text.
fn letter(c: char) -> char {
    match c {
        'A'..='Z' => char::from_u32(0x5D0 + c as u32 - 'A' as u32).unwrap(),
        _ => c,
    }
}

const LRE: char = '\u{202A}';
const RLE: char = '\u{202B}';
const PDF: char = '\u{202C}';
const LRO: char = '\u{202D}';
const RLO: char = '\u{202E}';
const LRI: char = '\u{2066}';
const RLI: char = '\u{2067}';
const FSI: char = '\u{2068}';
const PDI: char = '\u{2069}';

/// The levels, one digit each, without the characters that X9 removes.
fn levels(text: &str, base: Option<u8>) -> String {
    let chars: Vec<char> = text.chars().map(letter).collect();
    let l = resolve(&chars, base);
    l.levels.iter().zip(&l.classes).filter(|(_, c)| !is_removed(**c)).map(|(l, _)| char::from_digit((*l).into(), 36).unwrap()).collect()
}

/// The line as it is seen, with the Hebrew back in capitals.
fn seen(text: &str, base: Option<u8>) -> String {
    let chars: Vec<char> = text.chars().map(letter).collect();
    let mut l = resolve(&chars, base);
    reset(&l.classes, &mut l.levels, l.base);
    let mut order: Vec<usize> = (0..chars.len()).filter(|i| !is_removed(l.classes[*i])).collect();
    reorder(&mut order, |i| l.levels[*i]);
    let back = |i: usize| text.chars().nth(i).unwrap();
    order.iter().map(|i| if l.levels[*i] & 1 == 1 { mirror(back(*i)).unwrap_or(back(*i)) } else { back(*i) }).filter(|c| !('\u{2066}'..='\u{2069}').contains(c)).collect()
}

#[test]
fn classes_and_their_defaults() {
    let of = [
        ('a', "L"), ('\u{5D0}', "R"), ('\u{628}', "AL"), ('\u{4E00}', "L"), ('\u{6F5}', "EN"), ('\u{665}', "AN"), ('\u{301}', "NSM"), ('\u{64E}', "NSM"),
        ('\u{670}', "NSM"), ('\u{61C}', "AL"), ('\u{200E}', "L"), ('\u{200F}', "R"), ('\u{FE8D}', "AL"), ('\u{FB2A}', "R"), ('\u{1E900}', "R"),
        // not assigned, in a block written from right to left
        ('\u{5FF}', "R"),
    ];
    for (c, expected) in of {
        assert_eq!(format!("{:?}", class(c)), expected, "{:X}", c as u32);
    }
}

#[test]
fn the_short_way_to_a_class_is_the_table() {
    // the arms of `class` without a search say the same as the characters around them in the source of the table
    for c in ('\u{5D0}'..='\u{5EA}').chain('\u{620}'..='\u{65F}').chain('\u{671}'..='\u{6D3}').chain('\u{FE80}'..='\u{FEFC}') {
        let expected = match c as u32 {
            0x5D0..=0x5EA => Class::R,
            0x64B..=0x65F => Class::NSM,
            _ => Class::AL,
        };
        assert_eq!(class(c), expected);
    }
}

#[test]
fn the_level_of_the_paragraph() {
    let base = |t: &str| resolve(&t.chars().map(letter).collect::<Vec<_>>(), None).base;
    assert_eq!([base("a"), base("A"), base("\u{628}"), base("1 a"), base("1 A"), base("12"), base("")], [0, 1, 1, 0, 1, 0, 0]);
    // P2: not what is inside an isolate, closed or not; what is inside an embedding, yes
    assert_eq!(base(&format!("{RLI}A{PDI}a")), 0);
    assert_eq!(base(&format!("{LRI}a{RLI}b{PDI}c{PDI}A")), 1);
    assert_eq!(base(&format!("{LRI}a A")), 0);
    assert_eq!(base(&format!("{RLI}A")), 0);
    assert_eq!(base(&format!("{LRE}A{PDF}a")), 1);
    assert_eq!(base(&format!("{PDI}A")), 1);
    // P1
    assert_eq!(base("1\u{2029}A"), 0);
}

#[test]
fn embeddings() {
    // the levels of the example of X10
    assert_eq!(levels(&format!("a{RLE}B{LRE}c{PDF}D{PDF}{RLE}E{PDF}f"), Some(0)), "012110");
    // its ends: 1 takes the direction of the higher level beside it
    assert_eq!(levels(&format!("a.{RLE}B{PDF}"), Some(0)), "001");
    assert_eq!(levels(&format!("A{RLE}.B{PDF}"), Some(0)), "111");
    assert_eq!(levels(&format!("{LRE}a{PDF}."), Some(1)), "21");
    // X7: a PDF alone does nothing, and none closes an isolate
    assert_eq!(levels(&format!("a{PDF}b"), Some(0)), "00");
    assert_eq!(levels(&format!("a{RLI}{PDF}b{PDI}c"), Some(0)), "00200");
    // X8: the end of a paragraph closes all
    assert_eq!(levels(&format!("{RLO}a\u{2029}b"), Some(0)), "100");
}

#[test]
fn overrides() {
    assert_eq!(levels(&format!("{RLO}a1.{PDF}b"), Some(0)), "1110");
    assert_eq!(levels(&format!("{LRO}A1.{PDF}B"), Some(1)), "2221");
    // it changes the type of an initiator, and not what is inside
    assert_eq!(levels(&format!("{RLO}{LRI}a{PDI}b{PDF}"), Some(0)), "1211");
    assert_eq!(seen(&format!("a {RLO}bc{PDF} d"), None), "a cb d");
}

#[test]
fn isolates() {
    // the second example of BD13: one sequence around two isolates
    assert_eq!(levels(&format!("a{RLI}B{PDI}{RLI}C{PDI}d"), Some(0)), "00100100");
    // the isolates are neutral for what is around them
    assert_eq!(levels(&format!("A{LRI}b{PDI}C"), Some(0)), "11211");
    assert_eq!(levels(&format!("A{LRI}b{PDI}."), Some(0)), "10200");
    // the third one: isolates and an embedding inside
    assert_eq!(levels(&format!("a{RLI}B{LRI}c{RLE}D{PDF}e{PDI}F{PDI}g"), Some(0)), "00112321100");
    // X5c
    assert_eq!(levels(&format!("a{FSI}B{PDI}{FSI}c{PDI}"), Some(0)), "0010020");
    assert_eq!(levels(&format!("{FSI}1{RLI}A{PDI}b{PDI}"), Some(0)), "0223220");
    // X6a: it closes the embeddings inside; without an initiator it is only neutral
    assert_eq!(levels(&format!("a{RLI}{LRE}b{PDI}c"), Some(0)), "00200");
    assert_eq!(levels(&format!("A{PDI}B"), Some(0)), "111");
    // and an override changes its type too: the second one here is L, the bracket after it R, so it is no bracket
    assert_eq!(levels(&format!("{LRE}(A{PDF}{LRO}{PDI}{RLO}{PDI})"), Some(0)), "23233");
    // X10: an initiator without a PDI looks at the paragraph
    assert_eq!(levels(&format!("A{RLI}B"), Some(0)), "101");
    assert_eq!(levels(&format!("a{LRI}b"), Some(1)), "212");
}

#[test]
fn how_deep_it_goes() {
    // 62 pairs of embeddings reach 124, one from right to left more 125, and what comes after is lost
    let mut text = String::new();
    for _ in 0..62 {
        text += &format!("{RLE}{LRE}");
    }
    let last = |t: &str| {
        let l = resolve(&t.chars().map(letter).collect::<Vec<_>>(), Some(0));
        *l.levels.last().unwrap()
    };
    assert_eq!(last(&format!("{text}a")), 124);
    assert_eq!(last(&format!("{text}{RLE}A")), 125);
    assert_eq!(last(&format!("{text}{LRE}a")), 124);
    // once one is lost, those that would fit are too, and each PDF closes a lost one first
    assert_eq!(last(&format!("{text}{LRE}{RLE}a")), 124);
    assert_eq!(last(&format!("{text}{LRE}{RLE}{PDF}{PDF}{RLE}A")), 125);
    // a lost isolate holds the PDF inside it, and its own PDI closes it
    assert_eq!(last(&format!("{text}{LRI}{PDF}{PDI}a")), 124);
    assert_eq!(last(&format!("{text}{LRI}{PDI}{PDF}A")), 123);
    // a PDI of an open one forgets the lost embeddings
    assert_eq!(last(&format!("{RLI}{text}{RLE}{RLE}{PDI}{RLE}A")), 1);
}

#[test]
fn numbers() {
    // W2 and W7: a digit after Arabic is in an Arabic number, and after Latin it is Latin
    assert_eq!(levels("\u{628} 1", None), "112");
    assert_eq!(levels("a 1", Some(1)), "222");
    assert_eq!(levels("1-2", Some(1)), "222");
    // between Arabic numbers the sign is not part of one
    assert_eq!(levels("\u{661}-\u{662}", Some(1)), "212");
    assert_eq!(levels("\u{661},\u{662}", Some(1)), "222");
    assert_eq!(levels("$1%", Some(1)), "222");
    assert_eq!(levels("A1%", Some(0)), "122");
    assert_eq!(levels("\u{628}1%", Some(0)), "120");
}

#[test]
fn brackets() {
    // the examples of N0
    assert_eq!(levels("AB(CD[&ef]!)gh", Some(1)), "11111112211122");
    assert_eq!(levels("smith (fabrikam ARABIC) HEBREW", Some(1)), "222221122222222111111111111111");
    assert_eq!(levels("ARABIC book(s)", Some(1)), "11111112222222");
    // N0 d: nothing strong inside, so as any neutral
    assert_eq!(levels("a(.)B", Some(1)), "21111");
    assert_eq!(levels("a(.)b", Some(1)), "22222");
    // c 2: the context before is the start of the sequence, or a number
    assert_eq!(levels("(b)A", Some(1)), "1211");
    assert_eq!(levels("b(A)", Some(0)), "0010");
    assert_eq!(levels("A(B)", Some(0)), "1111");
    // a number inside counts as from right to left
    assert_eq!(levels("a(1)", Some(1)), "2222");
    assert_eq!(levels("A(1)a", Some(0)), "11210");
    // the marks after a bracket that changes go with it
    assert_eq!(levels("b(A)\u{301}C", Some(0)), "001001");
    assert_eq!(levels("a(b)\u{301}B", Some(1)), "222221");
    assert_eq!(levels("a(-a!\u{AD})\u{301}", Some(1)), "2222222");
    assert_eq!(levels("\u{661}{\u{301}-\u{661}}\u{301}a", Some(0)), "21112110");
    // a bracket inside an isolate is not a pair with one outside, and an overridden one is none
    assert_eq!(levels(&format!("a({RLI}B){PDI}C"), Some(0)), "0001101");
}

/// BD16, with the pairs seen by what they do: in a paragraph from right to
/// left, after a Latin letter, a pair around a Latin letter is Latin.
#[test]
fn pairs_of_brackets() {
    // between two Hebrew letters inside there is nothing to tell a pair, so the letters are Latin and the text ends in
    // Hebrew: a bracket that is no pair is neutral, before Latin L, and at the end R
    let last = |t: &str| levels(&format!("{t}Z"), Some(1)).chars().rev().nth(1).unwrap();
    // a closed pair at the end is 2, a bracket alone 1
    for (text, expected) in [
        ("a(b)", '2'),
        ("a(b]", '1'),
        ("a)b(", '1'),
        ("a(b]c)", '2'),
        ("a(b)c)", '1'),
        ("a(b(c)", '2'),
        ("a(b(c)d)", '2'),
        ("a(b[c)d]", '1'),
        ("a(b{c}d)", '2'),
        // the equivalent ones
        ("a\u{2329}b\u{3009}", '2'),
        ("a\u{3008}b\u{232A}", '2'),
        ("a\u{2329}b\u{232A}", '2'),
        ("a\u{3008}b\u{300B}", '1'),
    ] {
        assert_eq!(last(text), expected, "{text}");
    }
    // 63 open ones fit; with one more there is no pair at all
    for (n, expected) in [(63, '2'), (64, '1')] {
        assert_eq!(last(&format!("a{}b{}", "(".repeat(n), ")".repeat(n))), expected);
    }
}

#[test]
fn lines() {
    // the example of L1: spaces at the end and separators
    let line = |t: &str, base| {
        let chars: Vec<char> = t.chars().map(letter).collect();
        let mut l = resolve(&chars, Some(base));
        reset(&l.classes, &mut l.levels, base);
        l.levels.iter().map(|l| char::from_digit((*l).into(), 36).unwrap()).collect::<String>()
    };
    assert_eq!(line("A  ", 0), "100");
    assert_eq!(line("A \tB", 0), "1001");
    assert_eq!(line("a \tb  ", 1), "211211");
    assert_eq!(line(&format!("A{RLI} {PDI} "), 0), "10000");
    // the examples of L2
    assert_eq!(seen("car means CAR.", None), "car means RAC.");
    assert_eq!(seen(&format!("{RLI}car MEANS CAR.{PDI}"), Some(0)), ".RAC SNAEM car");
    assert_eq!(seen(&format!("he said \u{201C}{RLI}car MEANS CAR{PDI}.\u{201D} \u{201C}{RLI}IT DOES{PDI},\u{201D} she agreed."), None), "he said \u{201C}RAC SNAEM car.\u{201D} \u{201C}SEOD TI,\u{201D} she agreed.");
    assert_eq!(seen(&format!("DID YOU SAY \u{2019}{LRI}he said \u{201C}{RLI}car MEANS CAR{PDI}\u{201D}{PDI}\u{2018}?"), None), "?\u{2018}he said \u{201C}RAC SNAEM car\u{201D}\u{2019} YAS UOY DID");
    // L4
    assert_eq!(seen("A(B)c<D", None), "D>c(B)A");
    assert_eq!((mirror('('), mirror('\u{FD3E}'), mirror('a')), (Some(')'), None, None));
}
