# Origin: uui-bidi

> Licence: MPL-2.0 (`../../LICENSE`); the data in `src/tables.rs`, and in `tests/sample.txt`, are under the
> Unicode License V3, below. No dependency, and no code of another project read or used.

| What | Source |
|---|---|
| Levels and order (`src/uax9.rs`) | the text of Unicode Standard Annex #9, revision 52 (Unicode 18.0.0), https://www.unicode.org/reports/tr9/, read on 2026-12-24. Its reference implementations were not opened. The names of the rules are in the comments |
| Rules by which Arabic letters join, the ligature of lam and alef, the marks between the two (`src/forms.rs`) | the Unicode Standard, 9.2; UAX #9, 3.5, for the letters forced to the other direction |
| Class of each character, forms of each letter | the Unicode Character Database, version 18.0.0: `DerivedBidiClass.txt`, `UnicodeData.txt`; the forms checked against `ArabicShaping.txt` (`tables.py FOLDER`) |
| Mirrored characters and pairs of brackets | `BidiMirroring.txt` and `BidiBrackets.txt`, version 18.0.0 |
| The bytes that `plain` looks for | the encoding of UTF-8 and the blocks of Hebrew, Arabic and the others written from right to left |
| The units of `src/unit.rs`, the direction of a text without letters, the lines | ours (`docs/rtl.md` §2 and §3) |
| The examples in `tests/rules.rs` and in the tests of `src/uax9.rs` | those of the text of UAX #9, and others made from its rules |

## The files of Unicode

Seven files of `https://www.unicode.org/Public/18.0.0/ucd/` (`DerivedBidiClass.txt` in `extracted/`), downloaded on 2026-12-24 with Eric's word; they
stay out of the repository. With them in a folder, `python -I tables.py FOLDER` makes the tables and `tests/sample.txt`, and this runs
the whole of the two files of tests, and checks the class and the mirrored character of every character the files name:

    UUI_UCD=FOLDER cargo test -p uui-bidi --release --test conformance -- --ignored --nocapture

2026-12-24, Unicode 18.0.0, **without an exception**: `BidiTest.txt`, 770,241 cases (each line in the directions it asks for);
`BidiCharacterTest.txt`, 91,707 cases; the class of 314,176 characters; 438 mirrored characters. The levels and the order had passed
with the tables of Unicode 13 too.

## Open question of the text of UAX #9

The last paragraph of N0 changes the marks that had "original bidirectional character type NSM" before W1. When an override (X6) had already changed the type of
such a mark, the text does not say what holds. Here "original" is the class of the character, as rule L1 says of the same word, so the mark goes with
the bracket: in `RLE a(b) PDF RLO U+0301 PDF` it has level 2 and not 1. Only an override that starts right after a bracket shows the difference.
`BidiCharacterTest.txt` does not settle it: on 2026-12-24 the whole of both files passed with either reading.

## Measured

2026-12-24, on Windows 11 26300, against the ICU of the system (`icu.dll`, Unicode 15.1), only through its published functions
(`ubidi_setPara`, `ubidi_getLevels`, `ubidi_getVisualMap`, `u_charDirection`, `u_charMirror`, `u_getBidiPairedBracket`,
`u_getIntPropertyValue`); the program is not in the repository:

- 3,101,472 texts: every one of up to three characters out of 35, and three million by chance of up to 400, in both directions and
  by the first letter. 865 differ, all of them by chance. Those looked at are of three kinds, and in each the text of the rule is
  what is here: the marks after a bracket that N0 changes; U+2329 and U+232A with U+3008 and U+3009 in the same text; a PDI alone
  under an override (X6a). Without these characters 1 of 898,951 differs, and it is the last kind.
- Where all of a text goes one way, ICU gives it the level of the paragraph and not the one of rules I1 and I2; the order is the same.
- No mirrored character that is in our table has another pair in ICU.

## Our choices, to be reviewed

- The characters that rule X9 removes are left out of the work, and take the level of the one before them.
- A separator inside a paragraph ends what is open, and what follows starts again with the same direction.
- The controls of direction are not drawn, but they still part the line: two isolates one after the other keep their order.
- U+0677 and U+06BA join on one side more than their presentation forms show: they go by the forms they have.
- A lam and an alef forced from left to right are two glyphs.
- `to_shape` cannot tell which marks of a lam-alef are of each letter: from a tanween of fatha on they go to the alef, the others to the lam. That this tanween is the one written over an alef is prior knowledge of Arabic spelling.
- A mark over what is no Hebrew or Arabic letter (a hyphen, a dotted circle, U+00A0) is a glyph of its own that stays after it in a line from right to
  left (L3), and no line is broken between the two. A mark over nothing (at the start, after a tab or a control) is drawn over a U+00A0 of its own,
  which keeps it off the letter beside it in the line.
- The marks are the characters of class NSM. Five vowel signs of Indic scripts are marks too and have another class; none
  is written over a Hebrew or Arabic letter.

## Prior knowledge declared

- That a mark alone is written over U+00A0 to be shown (the Unicode Standard, on combining characters; not read again for this).
- The layout of the forms U+FE80 to U+FEFC (alone, end, start, middle), checked against the data by `tables.py`.
- The form of the lines of the data files, from UAX #44 and from what is known of them; `tables.py` reads the real files of 18.0.0.
- The two constants of the random numbers of `tests/text.rs` are those of a common linear congruential generator (prior knowledge).

## Licence of the data

https://www.unicode.org/license.txt, read as a page on 2026-12-24.

```text
UNICODE LICENSE V3

COPYRIGHT AND PERMISSION NOTICE

Copyright © 1991-2026 Unicode, Inc.

NOTICE TO USER: Carefully read the following legal agreement. BY
DOWNLOADING, INSTALLING, COPYING OR OTHERWISE USING DATA FILES, AND/OR
SOFTWARE, YOU UNEQUIVOCALLY ACCEPT, AND AGREE TO BE BOUND BY, ALL OF THE
TERMS AND CONDITIONS OF THIS AGREEMENT. IF YOU DO NOT AGREE, DO NOT
DOWNLOAD, INSTALL, COPY, DISTRIBUTE OR USE THE DATA FILES OR SOFTWARE.

Permission is hereby granted, free of charge, to any person obtaining a
copy of data files and any associated documentation (the "Data Files") or
software and any associated documentation (the "Software") to deal in the
Data Files or Software without restriction, including without limitation
the rights to use, copy, modify, merge, publish, distribute, and/or sell
copies of the Data Files or Software, and to permit persons to whom the
Data Files or Software are furnished to do so, provided that either (a)
this copyright and permission notice appear with all copies of the Data
Files or Software, or (b) this copyright and permission notice appear in
associated Documentation.

THE DATA FILES AND SOFTWARE ARE PROVIDED "AS IS", WITHOUT WARRANTY OF ANY
KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF
THIRD PARTY RIGHTS.

IN NO EVENT SHALL THE COPYRIGHT HOLDER OR HOLDERS INCLUDED IN THIS NOTICE
BE LIABLE FOR ANY CLAIM, OR ANY SPECIAL INDIRECT OR CONSEQUENTIAL DAMAGES,
OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS OF USE, DATA OR PROFITS,
WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER TORTIOUS ACTION,
ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF THE DATA
FILES OR SOFTWARE.

Except as contained in this notice, the name of a copyright holder shall
not be used in advertising or otherwise to promote the sale, use or other
dealings in these Data Files or Software without prior written
authorization of the copyright holder.
```
