// SPDX-License-Identifier: MPL-2.0
// Every op of the tape, byte by byte, as the contract of version 1 lays them out.
import assert from 'node:assert/strict';
import { test } from 'node:test';
import { ABI, color, describe, menu, state } from '../src/tape.js';

const hex = (bytes) => Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join(' ');
const same = (bytes, ...lines) => assert.equal(hex(bytes), lines.join(' ').replace(/\s+/g, ' ').trim());
const icon = (name) => ({ bold: 0xe000, page: 0xe001 })[name] || 0;
const NONE = 'ff ff ff ff', EMPTY = '00 00 00 00';

test('the example of the contract', () => {
  assert.equal(ABI, 1);
  same(state([{ op: 'on', n: 5, v: true }]), '01 00 02 21 05 00 00 00 01');
});

test('every change of the state', () => {
  same(state([]), '01 00 02');
  same(state([{ op: 'enabled', n: 0x0fffffff, v: false }]), '01 00 02 20 ff ff ff 0f 00');
  same(state([{ op: 'swatch', n: 1, v: '#FF8001' }, { op: 'swatch', n: 1, v: null }]), '01 00 02 22 01 00 00 00 01 80 ff 00 22 01 00 00 00', NONE);
  same(state([{ op: 'tabShown', id: 'a', v: true }]), '01 00 02 23 01 00 00 00 61 01');
  same(state([{ op: 'groupShown', id: 'a/b', v: false }]), '01 00 02 24 03 00 00 00 61 2f 62 00');
  same(state([{ op: 'toolShown', n: 0x10000002, v: true }]), '01 00 02 25 02 00 00 10 01');
  same(state([{ op: 'label', n: 2, label: 'é' }]), '01 00 02 26 02 00 00 00 02 00 00 00 c3 a9', EMPTY);
  same(state([{ op: 'label', n: 2, label: 'a', tip: 'b' }]), '01 00 02 26 02 00 00 00 01 00 00 00 61 01 00 00 00 62');
  same(state([{ op: 'slot', place: 0x10000001, base: 10.4, step: 60, least: 2, most: 7, small: 300 }]),
    '01 00 02 27 01 00 00 10 0a 00 00 00 3c 00 00 00 02 00 00 00 07 00 00 00 2c 01 00 00');
  same(state([{ op: 'tab', id: 'x' }, { op: 'form', v: 1 }, { op: 'lock', v: true }, { op: 'places', v: 'y' }]),
    '01 00 02 28 01 00 00 00 78 29 01 2a 01 2b 01 00 00 00 79');
  assert.throws(() => state([{ op: 'nothing' }]), RangeError);
});

test('a description', () => {
  const tool = { n: 1, kind: 'button', size: 2, icon: 'bold', label: 'B' };
  const d = {
    name: 'R', form: 1, locked: true, tab: 'h', places: '', firstPlaces: 'p', docks: ['top', 'end'], loose: true,
    tabs: [
      { id: 'f', label: 'F', menu: 0x10000001 },
      { id: 'h', label: 'H', hidden: true, groups: [{ id: 'h/g', label: 'G', icon: 'page', launcher: 9, cells: [
        { large: tool },
        { rows: [
          [{ n: 2, kind: 'split', menu: 0x10000002, size: 0, icon: 'none', label: 'S', tip: 'T', shortcut: 'K', enabled: false, on: true, hidden: true, swatch: '#010203' }, 'separator'],
          [{ place: 0x10000003, label: 'L', tall: true, base: 1, step: 2, least: 3, most: 4, small: 5 }],
        ] },
      ] }] },
    ],
  };
  same(describe(d, { more: 'M' }, icon),
    '01 00 01',
    '01 01 00 00 00 52 01 01 01 00 00 00 68', EMPTY, '01 00 00 00 70 09 01',
    '02 04 00 00 00 6d 6f 72 65 01 00 00 00 4d',
    '03 01 00 00 00 66 01 00 00 00 46 01 00 00 10 00',
    '03 01 00 00 00 68 01 00 00 00 48 00 00 00 00 04',
    '04 03 00 00 00 68 2f 67 01 00 00 00 47 01 e0 00 00 09 00 00 00 00',
    '05',
    '08 01 00 00 00 00 00 00 00 00 02 00 e0 00 00 01 00 00 00 42', EMPTY, EMPTY, '01', NONE,
    '06',
    '08 02 00 00 00 04 02 00 00 10 00 00 00 00 00 01 00 00 00 53 01 00 00 00 54 01 00 00 00 4b 06 03 02 01 00',
    '0a',
    '07',
    '09 03 00 00 10 01 00 00 00 4c 01 01 00 00 00 02 00 00 00 03 00 00 00 04 00 00 00 05 00 00 00 00');
});

test('a launcher that says something says it after its group', () => {
  const of = (more) => Array.from(describe({ name: '', form: 0, docks: ['top'], tabs: [{ id: 't', label: '', groups: [{ id: 'g', label: '', cells: [], ...more }] }] }, {}, icon));
  const plain = of({ launcher: 9 });
  assert.deepEqual(of({ launcher: 9, launcherTip: 'F', launcherShortcut: 'K' }), [...plain, 11, 1, 0, 0, 0, 0x46, 1, 0, 0, 0, 0x4b]);
  assert.deepEqual(of({ launcher: 9, launcherShortcut: 'K' }), [...plain, 11, 0, 0, 0, 0, 1, 0, 0, 0, 0x4b]);
  assert.deepEqual(of({ launcherTip: 'F' }), of({}));
});

test('a tab says its colour and a group how much it is kept, only when they have it', () => {
  const of = (tab, group) => Array.from(describe({ name: '', form: 0, docks: ['top'], tabs: [{ id: 't', label: '', groups: [{ id: 'g', label: '', cells: [], ...group }], ...tab }] }, {}, icon));
  const plain = of({}, {}), group = 1 + (4 + 1) + 4 + 4 + 4 + 1;
  assert.deepEqual(of({ color: '#102030' }, { keep: 7 }), [...plain.slice(0, -group), 12, 0x30, 0x20, 0x10, 0, ...plain.slice(-group), 13, 7]);
  assert.deepEqual(of({ color: '' }, { keep: 0 }), plain);
  same(state([{ op: 'tabColor', id: 't', v: '#102030' }, { op: 'tabColor', id: 't', v: null }]), '01 00 02', '2c 01 00 00 00 74 30 20 10 00', '2c 01 00 00 00 74', NONE);
});

test('a tab that comes and goes says so, and a split tool the names it has in the menu of its tab', () => {
  const of = (tab, tool) => Array.from(describe({ name: '', form: 0, docks: ['top'], tabs: [{ id: 't', label: '', ...tab, groups: [{ id: 'g', label: '', cells: [{ rows: [[{ n: 1, kind: 'split', menu: 0x10000001, size: 0, icon: '', label: '', ...tool }]] }] }] }] }, {}, icon));
  const plain = of({}, {}), flags = plain.findIndex((b, i) => b === 3 && plain[i + 5] === 't'.charCodeAt(0)) + 1 + 5 + 4 + 4;
  for (const [tab, flag] of [[{ contextual: true }, 8], [{ contextual: true, hidden: true }, 12], [{ hidden: true }, 4]]) assert.deepEqual(of(tab, {}), plain.with(flags, flag));
  assert.deepEqual(of({}, { entryLabel: 'E', menuLabel: 'M' }), [...plain, 14, 1, 0, 0, 0, 0x45, 1, 0, 0, 0, 0x4d]);
  assert.deepEqual(of({}, { menuLabel: 'M' }), [...plain, 14, 0, 0, 0, 0, 1, 0, 0, 0, 0x4d]);
});

test('each kind of tool has its number, and what is not one is refused', () => {
  const of = (tool) => describe({ name: '', form: 0, docks: ['bottom', 'start'], tabs: [{ id: '', label: '', groups: [{ id: '', label: '', cells: [{ large: tool }] }] }] }, {}, icon);
  const kinds = ['button', 'toggle', 'check', 'drop', 'split'].map((kind) => of({ n: 1, kind, size: 0, icon: '', label: '' }));
  // after the head: the op, and the number of the command
  const at = kinds[0].length - (4 * 4 + 1 + 4 + 1 + 4 + 1);
  assert.deepEqual(kinds.map((k) => k[at]), [0, 1, 2, 3, 4]);
  // 2 bytes of the version, the kind, the op, the name, the form, the lock and three texts: then the docks
  assert.equal(kinds[0][3 + 1 + 4 + 2 + 12], 6);
  assert.throws(() => of({ n: 1, kind: 'gallery', size: 0 }), RangeError);
  assert.throws(() => of('separator'), RangeError);
});

test('a menu, with the entries of another inside', () => {
  same(menu([], icon), '01 00 03');
  same(menu([
    { n: 0x40000000, label: 'A', enabled: true, icon: 'bold', shortcut: 'C' }, { sep: true },
    { n: 0x40000001, label: 'B', enabled: false, checked: true, swatch: '#0000ff', submenu: [{ n: 0x40000002, label: 'D', enabled: true, checked: false }] },
  ], icon),
  '01 00 03',
  '40 00 00 00 40 01 00 e0 00 00', NONE, '01 00 00 00 41 01 00 00 00 43',
  '41',
  '40 01 00 00 40 0e 00 00 00 00 ff 00 00 00 01 00 00 00 42', EMPTY,
  '40 02 00 00 40 03 00 00 00 00', NONE, '01 00 00 00 44', EMPTY,
  '42');
  // what the app opens beside an entry has no entries here
  same(menu([{ n: 0x40000003, label: 'E', enabled: true, beside: true }], icon), '01 00 03', '40 03 00 00 40 11 00 00 00 00', NONE, '01 00 00 00 45', EMPTY);
});

test('only #rrggbb is a colour', () => {
  assert.deepEqual(['#000000', '#a0B0c0', '#fff', 'red', '', null, undefined].map(color), [0, 0xa0b0c0, -1, -1, -1, -1, -1]);
});
