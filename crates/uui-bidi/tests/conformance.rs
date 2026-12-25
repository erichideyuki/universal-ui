// SPDX-License-Identifier: MPL-2.0

//! The files of tests of the Unicode Character Database: BidiTest.txt and
//! BidiCharacterTest.txt. The whole of them is read from the folder in UUI_UCD:
//!
//!     UUI_UCD=folder cargo test -p uui-bidi --release --test conformance -- --ignored
//!
//! `sample.txt`, lines picked by `tables.py`, goes with the repository and is
//! read always.

use std::fs;
use std::path::Path;

use uui_bidi::uax9::{is_removed, reorder, reset, resolve};
use uui_bidi::{Class, class, mirror};

/// A character of a class, by its name in the files.
fn of_class(name: &str) -> char {
    match name {
        "L" => 'a',
        "R" => '\u{5D0}',
        "AL" => '\u{628}',
        "EN" => '1',
        "ES" => '-',
        "ET" => '$',
        "AN" => '\u{661}',
        "CS" => ',',
        "NSM" => '\u{301}',
        "BN" => '\u{AD}',
        "B" => '\u{2029}',
        "S" => '\t',
        "WS" => ' ',
        "ON" => '!',
        "LRE" => '\u{202A}',
        "RLE" => '\u{202B}',
        "PDF" => '\u{202C}',
        "LRO" => '\u{202D}',
        "RLO" => '\u{202E}',
        "LRI" => '\u{2066}',
        "RLI" => '\u{2067}',
        "FSI" => '\u{2068}',
        "PDI" => '\u{2069}',
        _ => panic!("the class {name}"),
    }
}

/// The base, the levels with `x` for what is removed, and the order.
fn run(chars: &[char], base: Option<u8>) -> (u8, String, String) {
    let mut l = resolve(chars, base);
    reset(&l.classes, &mut l.levels, l.base);
    let words = |v: Vec<String>| v.join(" ");
    let levels = l.levels.iter().zip(&l.classes).map(|(l, c)| if is_removed(*c) { "x".into() } else { l.to_string() }).collect();
    let mut order: Vec<usize> = (0..chars.len()).filter(|i| !is_removed(l.classes[*i])).collect();
    reorder(&mut order, |i| l.levels[*i]);
    (l.base, words(levels), words(order.iter().map(ToString::to_string).collect()))
}

/// Runs the lines of either file, mixed or not; how many cases there were.
fn check(text: &str) -> (usize, usize) {
    let one_space = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
    let (mut levels, mut order) = (String::new(), String::new());
    let (mut classes, mut characters, mut wrong) = (0, 0, Vec::new());
    for line in text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#')) {
        if let Some(v) = line.strip_prefix("@Levels:") {
            levels = one_space(v);
        } else if let Some(v) = line.strip_prefix("@Reorder:") {
            order = one_space(v);
        } else if !line.starts_with('@') {
            let f: Vec<&str> = line.split(';').map(str::trim).collect();
            if let [names, bases] = f[..] {
                let chars: Vec<char> = names.split_whitespace().map(of_class).collect();
                let bases: u8 = bases.parse().unwrap();
                for (_, base) in [(1, None), (2, Some(0)), (4, Some(1))].into_iter().filter(|b| bases & b.0 != 0) {
                    classes += 1;
                    let (_, l, o) = run(&chars, base);
                    if (&l, &o) != (&levels, &order) {
                        wrong.push(format!("{line} {base:?}: {l} / {o}, not {levels} / {order}"));
                    }
                }
            } else if let [codes, base, resolved, levels, order] = f[..] {
                characters += 1;
                let chars: Vec<char> = codes.split_whitespace().map(|c| char::from_u32(u32::from_str_radix(c, 16).unwrap()).unwrap()).collect();
                let base = [Some(0), Some(1), None][base.parse::<usize>().unwrap()];
                let (b, l, o) = run(&chars, base);
                if (b.to_string().as_str(), l, o) != (resolved, one_space(levels), one_space(order)) {
                    wrong.push(line.into());
                }
            } else {
                panic!("a line of no file: {line}");
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong of {}; the first ones:\n{}", wrong.len(), classes + characters, wrong[..wrong.len().min(20)].join("\n"));
    (classes, characters)
}

#[test]
fn the_characters_have_their_classes() {
    for name in "L R AL EN ES ET AN CS NSM BN B S WS ON LRE RLE PDF LRO RLO LRI RLI FSI PDI".split(' ') {
        assert_eq!(format!("{:?}", class(of_class(name))), name);
    }
    assert_eq!(class('\u{2029}'), Class::B);
}

/// The reader itself, with cases worked out by hand in the form of the files.
#[test]
fn both_kinds_of_line_are_read() {
    let text = "# a comment\n@Levels:\tx 0 1\n@Reorder:\t1 2\nLRE L R; 0\n@Levels:\t1 2 1\n@Reorder:\t2 1 0\nR EN R; 5\n\n05D0 0020 0031;2;1;1 1 2;2 1 0\n0061 202C 05D0;0;0;0 x 1;0 2\n";
    assert_eq!(check(text), (2, 2));
}

#[test]
fn sample() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sample.txt");
    let text = fs::read_to_string(path).expect("tests/sample.txt, made by tables.py");
    assert!(check(&text).0 > 0);
}

#[test]
#[ignore = "needs the files of unicode.org in the folder UUI_UCD"]
fn the_whole_files() {
    let folder = std::env::var("UUI_UCD").expect("UUI_UCD is the folder of the files");
    for name in ["BidiTest.txt", "BidiCharacterTest.txt"] {
        let text = fs::read_to_string(Path::new(&folder).join(name)).unwrap();
        println!("{name}: {:?} cases", check(&text));
    }
}

/// Each character of the files of data has here what they say, and no other has a mirrored one.
#[test]
#[ignore = "needs the files of unicode.org in the folder UUI_UCD"]
fn the_whole_data() {
    let folder = std::env::var("UUI_UCD").expect("UUI_UCD is the folder of the files");
    let read = |name: &str| fs::read_to_string(Path::new(&folder).join(name)).unwrap();
    let fields = |line: &str| line.split('#').next().unwrap().split(';').map(|v| v.trim().to_string()).collect::<Vec<_>>();
    let code = |v: &str| u32::from_str_radix(v, 16).unwrap();
    let text = read("BidiMirroring.txt");
    let pairs: std::collections::BTreeMap<u32, u32> = text.lines().map(fields).filter(|f| f.len() == 2).map(|f| (code(&f[0]), code(&f[1]))).collect();
    let mut seen = 0;
    for c in (0..0x11_0000).filter_map(char::from_u32) {
        let other = mirror(c).map(u32::from);
        assert_eq!(other, pairs.get(&u32::from(c)).copied(), "U+{:04X}", u32::from(c));
        seen += usize::from(other.is_some());
    }
    assert_eq!(seen, pairs.len());
    let mut classes = 0;
    for f in read("DerivedBidiClass.txt").lines().map(fields).filter(|f| f.len() == 2) {
        let (from, to) = f[0].split_once("..").unwrap_or((&f[0], &f[0]));
        for c in (code(from)..=code(to)).filter_map(char::from_u32) {
            assert_eq!(format!("{:?}", class(c)), f[1], "U+{:04X}", u32::from(c));
            classes += 1;
        }
    }
    println!("{seen} mirrored characters and the class of {classes}");
}
