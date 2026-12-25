# SPDX-License-Identifier: MPL-2.0
"""Makes src/tables.rs, and tests/sample.txt when it has the test files.

    python -I tables.py FOLDER     from the files of the Unicode Character Database in FOLDER
    python -I tables.py --python   from the unicodedata module of this Python, which has less (see below)

FOLDER has, all of one version and without subfolders: UnicodeData.txt, DerivedBidiClass.txt, BidiMirroring.txt,
BidiBrackets.txt, ArabicShaping.txt, BidiTest.txt, BidiCharacterTest.txt. Nothing is downloaded.

What unicodedata does not have, and what stands in for it with --python:
  - the classes of characters not assigned: those between Hebrew or Arabic characters take the class of the strong one
    before them, the others are L;
  - the pairs of mirrored characters: two mirrored characters whose names differ only in LEFT and RIGHT and the like;
  - the pairs of brackets: the above, one of category Ps and the other Pe;
  - the joining types: a letter joins on the sides its presentation forms show.
With FOLDER the last one is checked against ArabicShaping.txt.
"""
import os
import re
import sys
import unicodedata

HERE = os.path.dirname(os.path.abspath(__file__))
# the order of `Class` in src/lib.rs
CLASSES = 'L R AL EN ES ET AN CS NSM BN B S WS ON LRE LRO RLE RLO PDF LRI RLI FSI PDI'.split()
LONG = dict(zip('''Left_To_Right Right_To_Left Arabic_Letter European_Number European_Separator European_Terminator Arabic_Number
Common_Separator Nonspacing_Mark Boundary_Neutral Paragraph_Separator Segment_Separator White_Space Other_Neutral
Left_To_Right_Embedding Left_To_Right_Override Right_To_Left_Embedding Right_To_Left_Override Pop_Directional_Format
Left_To_Right_Isolate Right_To_Left_Isolate First_Strong_Isolate Pop_Directional_Isolate'''.split(), CLASSES))
LAST = 0x110000
ALEFS = [0x622, 0x623, 0x625, 0x627]
SAMPLE_ROOM = 40 * 1000


def lines(path):
    """The fields of each line, and those of each `@missing` line."""
    with open(path, encoding='utf-8') as f:
        for line in f:
            missing = line.startswith('# @missing:')
            line = line[len('# @missing:'):] if missing else line.split('#', 1)[0]
            if line.strip():
                yield missing, [v.strip() for v in line.split(';')]


def span(v):
    a, _, b = v.partition('..')
    return range(int(a, 16), int(b or a, 16) + 1)


def from_files(folder):
    path = lambda name: os.path.join(folder, name)
    versions = set()
    for name in ['DerivedBidiClass', 'BidiMirroring', 'BidiBrackets', 'ArabicShaping', 'BidiTest', 'BidiCharacterTest']:
        with open(path(name + '.txt'), encoding='utf-8') as f:
            found = re.search(name + r'-(\d+\.\d+\.\d+)\.txt', f.readline())
        if not found:
            sys.exit(name + '.txt does not say its version in the first line')
        versions.add(found[1])
    if len(versions) != 1:
        sys.exit('files of more than one version: ' + ', '.join(sorted(versions)))

    bidi = ['L'] * LAST
    given = [(m, f) for m, f in lines(path('DerivedBidiClass.txt'))]
    # a later default is stronger than an earlier one, and a value than any default
    for missing, (chars, value, *_) in sorted(given, key=lambda g: not g[0]):
        value = LONG.get(value, value)
        for c in span(chars):
            bidi[c] = value
    mirror = {int(f[0], 16): int(f[1], 16) for missing, f in lines(path('BidiMirroring.txt')) if not missing}
    brackets = {int(f[0], 16): int(f[1], 16) for _, f in lines(path('BidiBrackets.txt')) if f[2] == 'o'}
    decomposition = {int(f[0], 16): f[5] for _, f in lines(path('UnicodeData.txt')) if f[5].startswith('<')}
    joining = {int(f[0], 16): f[2] for _, f in lines(path('ArabicShaping.txt'))}
    return versions.pop(), bidi, mirror, brackets, decomposition, joining


def from_python():
    def right_to_left(c):
        return 0x590 <= c < 0x900 or 0xFB1D <= c < 0xFDD0 or 0xFDF0 <= c < 0xFE00 or 0xFE70 <= c < 0xFF00 or 0x10800 <= c < 0x11000 or 0x1E800 <= c < 0x1F000

    bidi, strong = [], 'R'
    for c in range(LAST):
        value = unicodedata.bidirectional(chr(c))
        if not value:
            value = strong if right_to_left(c) else 'L'
        elif right_to_left(c) and value in ('R', 'AL'):
            strong = value
        elif not right_to_left(c):
            strong = 'R'
        bidi.append(value)
    mirror = {}
    for c in range(0x10000):
        if not unicodedata.mirrored(chr(c)):
            continue
        name = unicodedata.name(chr(c))
        for a, b in [('LEFT', 'RIGHT'), ('LESS-THAN', 'GREATER-THAN'), ('LESS THAN', 'GREATER THAN'), ('SUBSET', 'SUPERSET'), ('PRECEDES', 'SUCCEEDS')]:
            # both at once, by whole words
            other = re.sub(r'\b(%s|%s)\b' % (a, b), lambda m: b if m[1] == a else a, name)
            try:
                d = ord(unicodedata.lookup(other))
            except (KeyError, TypeError):
                continue
            if d != c and unicodedata.mirrored(chr(d)):
                mirror[c] = d
                break
    brackets = {c: d for c, d in mirror.items() if unicodedata.category(chr(c)) == 'Ps' and unicodedata.category(chr(d)) == 'Pe'}
    decomposition = {c: unicodedata.decomposition(chr(c)) for c in range(0xFB50, 0xFF00)}
    return unicodedata.unidata_version, bidi, mirror, brackets, decomposition, None


def forms(decomposition, joining):
    """Of each letter from U+0621 on: its first form, as an offset from U+FB50, times 4, and how many sides join, plus one."""
    of, ligatures = {}, {}
    for c, d in decomposition.items():
        d = d.split()
        if not 0xFB50 <= c < 0xFF00 or d[:1] not in (['<isolated>'], ['<final>'], ['<initial>'], ['<medial>']):
            continue
        if len(d) == 2:
            of.setdefault(int(d[1], 16), {})[d[0]] = c
        elif len(d) == 3 and int(d[1], 16) == 0x644 and int(d[2], 16) in ALEFS:
            ligatures[c] = (d[0], int(d[2], 16))
    # the ligatures of lam and alef have no table: two for each alef
    for i, alef in enumerate(ALEFS):
        assert ligatures[0xFEF5 + 2 * i] == ('<isolated>', alef) and ligatures[0xFEF6 + 2 * i] == ('<final>', alef)
    of = {c: f for c, f in of.items() if 0x621 <= c < 0x700}
    out = [0] * (max(of) - 0x621 + 1)
    for c, f in of.items():
        places = [f[k] for k in ('<isolated>', '<final>', '<initial>', '<medial>') if k in f]
        first, count = places[0], len(places)
        assert count in (1, 2, 4), hex(c)
        if c == 0x649:
            # the only one whose forms are apart, as src/forms.rs knows
            assert places == [first, first + 1, 0xFBE8, 0xFBE9]
        else:
            assert places == list(range(first, first + count)), hex(c)
        kind = {1: 1, 2: 2, 4: 3}[count]
        out[c - 0x621] = (first - 0xFB50) * 4 + kind
        if joining:
            expected = {1: 'U', 2: 'R', 4: 'D'}[count]
            # these two join on one side more, but no form of them shows it: they go by the forms they have
            assert joining.get(c, 'U') == expected or c in (0x677, 0x6BA), (hex(c), joining.get(c), expected)
    return out


def numbers(values, per):
    rows = [values[i:i + per] for i in range(0, len(values), per)]
    return ''.join('    ' + ' '.join(v + ',' for v in row) + '\n' for row in rows)


def write(name, text):
    with open(os.path.join(HERE, name), 'w', encoding='utf-8', newline='\n') as f:
        f.write(text)


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    folder = None if sys.argv[1] == '--python' else sys.argv[1]
    version, bidi, mirror, brackets, decomposition, joining = from_files(folder) if folder else from_python()
    runs = [(c, bidi[c]) for c in range(LAST) if c == 0 or bidi[c] != bidi[c - 1]]
    pairs = sorted(mirror.items())
    # the table has 16 bits: the few mirrored characters of the block U+1DB00 stand as U+E000 on, which is private; so does src/lib.rs
    assert not any(0xE000 <= c < 0xE100 for p in pairs for c in p)
    pairs = sorted(tuple(c - 0x1DB00 + 0xE000 if 0x1DB00 <= c < 0x1DC00 else c for c in p) for p in pairs)
    assert max(c for p in pairs for c in p) < 0x10000, 'a mirrored character has no place in 16 bits'
    assert all(mirror[a] == b and mirror[b] == a for a, b in brackets.items())
    source = 'files of the Unicode Character Database' if folder else 'the unicodedata module of Python: NOT the final tables, see tables.py'
    hexes = lambda values, width: ['0x%0*X' % (width, v) for v in values]
    write('src/tables.rs', f'''// SPDX-License-Identifier: MPL-2.0 AND Unicode-3.0
// Copyright © 1991-2026 Unicode, Inc. Data of Unicode {version}; the licence is in ORIGEM.md.

//! Made by tables.py, not by hand, from {source}.

/// The class of each character of ASCII.
pub const ASCII: [u8; 128] = [
{numbers([str(CLASSES.index(v)) for v in bidi[:128]], 32)}];

/// Where a class starts, times 256, and the class; it goes on up to the next.
pub const CLASS: [u32; {len(runs)}] = [
{numbers(hexes([c * 256 + CLASSES.index(v) for c, v in runs], 7), 14)}];

/// Characters and the one that is drawn in their place from right to left.
pub const MIRROR: [(u16, u16); {len(pairs)}] = [
{numbers(['(0x%04X, 0x%04X)' % p for p in pairs], 8)}];

/// The brackets that open a pair; the one that closes it is in `MIRROR`.
pub const OPEN: [u16; {len(brackets)}] = [
{numbers(hexes(sorted(brackets), 4), 18)}];

/// From U+0621: the first presentation form, from U+FB50, times 4, and 1 for a
/// letter that does not join, 2 for one that joins to the right, 3 to both sides.
pub const FORMS: [u16; {len(forms(decomposition, joining))}] = [
{numbers(hexes(forms(decomposition, joining), 4), 18)}];
''')
    print(f'Unicode {version}: {len(runs)} runs of classes, {len(pairs)} mirrored, {len(brackets)} pairs of brackets')
    if folder:
        write('tests/sample.txt', sample(folder, version))


def sample(folder, version):
    """Lines of the two files of tests, as they are: as many as there is room for."""
    head = f'# SPDX-License-Identifier: MPL-2.0 AND Unicode-3.0\n# Copyright © 1991-2026 Unicode, Inc. Lines of BidiTest.txt and BidiCharacterTest.txt of Unicode {version}, picked by tables.py.\n'
    texts = [open(os.path.join(folder, name), encoding='utf-8').read().splitlines() for name in ('BidiTest.txt', 'BidiCharacterTest.txt')]
    chosen, sets, state = [], set(), []
    # one for each set of classes with isolates, and for each length with brackets
    cases = [[], []]
    for line in texts[0]:
        if line.startswith('@'):
            state = (state if line.startswith('@Reorder') else []) + [line]
        elif line and line[0] != '#':
            kinds = frozenset(line.split(';')[0].split())
            special = bool(kinds & {'LRI', 'RLI', 'FSI', 'PDI'}) and kinds not in sets and not sets.add(kinds)
            cases[0].append((tuple(state), line, special))
    for line in texts[1]:
        if line and line[0] != '#':
            codes = [int(c, 16) for c in line.split(';')[0].split()]
            kinds = (len(codes), frozenset(c for c in codes if c in (0x28, 0x29, 0x5B, 0x5D, 0x2329, 0x232A, 0x3008, 0x3009)))
            special = bool(kinds[1]) and kinds not in sets and not sets.add(kinds)
            cases[1].append(((), line, special))
    step, keep = 400, 1
    while True:
        out, last, special = [], (), 0
        for group in cases:
            for i, (state, line, rare) in enumerate(group):
                special += rare
                if i % step == 0 or (rare and special % keep == 0):
                    if state != last and state:
                        out += state
                        last = state
                    out.append(line)
        text = head + '\n'.join(out) + '\n'
        if len(text.encode()) <= SAMPLE_ROOM:
            print(f'sample: {len(out)} lines, every {step}th and one of {keep} of the special ones')
            return text
        # what does not fit is taken from the most numerous first
        keep, step = (keep + 1, step) if keep < 40 else (keep, step + 100)


main()
