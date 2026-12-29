// SPDX-License-Identifier: MPL-2.0
import assert from 'node:assert/strict';
import { test } from 'node:test';
import './page.mjs';
import { createText, cssFont } from '../src/text.js';

const memory = new WebAssembly.Memory({ initial: 2 });
const put = (text, at = 0) => new TextEncoder().encodeInto(text, new Uint8Array(memory.buffer, at)).written;
const ints = (at, n) => Array.from(new Int32Array(memory.buffer, at, n));
const BITS = 1024, OUT = 256;
const open = (t, faces, size64, weight = 400, italic = 0) => t.functions.font_open(0, put(faces), size64, weight, italic);

test('the families of an app may have quotes, and the last resort is last', () => {
  assert.equal(cssFont(64 * 14, 400, "Inter, 'Open Sans', sans-serif,Roboto,-apple-system"), '400 14px "Inter","Open Sans","Roboto",-apple-system,sans-serif');
});

test('a font of the page as CSS has it', () => {
  assert.equal(cssFont(12.5 * 64, 700, 'Segoe UI, system-ui,', 1), 'italic 700 12.5px "Segoe UI",system-ui,sans-serif');
  assert.equal(cssFont(640, 400, 'monospace', 0), '400 10px monospace,sans-serif');
});

test('the same font has one number, until the fonts are forgotten', () => {
  const t = createText(() => memory), a = open(t, 'x', 640), b = open(t, 'x', 640, 700);
  assert.notEqual(a, b);
  assert.equal(open(t, 'x', 640), a);
  t.forget();
  const again = open(t, 'x', 640);
  assert.notEqual(again, a);
  // a font that was not opened again yet is still good
  t.functions.font_metrics(a, OUT);
  assert.deepEqual(ints(OUT, 4), [10, 3, 480, 33]);
});

test('letters on something dark are drawn light, as a font of their own', () => {
  const t = createText(() => memory), dark = open(t, 'x', 640), light = open(t, 'x,uui-light', 640);
  assert.notEqual(light, dark);
  assert.equal(cssFont(640, 400, 'x,uui-light'), '400 10px "x",sans-serif', 'it is the name of no font');
  for (const [font, ink] of [[light, '#fff'], [dark, '#000'], [light, '#fff']]) {
    t.functions.glyph(font, 0x41, BITS, 33 * 33, OUT);
    assert.equal(t.pen.fillStyle, ink);
  }
});

test('a letter is its coverage, from the base line', () => {
  const t = createText(() => memory), font = open(t, 'x', 640);
  t.functions.glyph(font, 0x41, BITS, 33 * 33, OUT);
  assert.deepEqual(ints(OUT, 5), [0, -3, 2, 3, 320]);
  assert.deepEqual(Array.from(new Uint8Array(memory.buffer, BITS, 7)), [200, 200, 200, 200, 200, 200, 0]);
  const len = put('e\u0301', 512);
  t.functions.cluster(font, 512, len, BITS, 33 * 33, OUT);
  assert.deepEqual(t.pen.log.map((l) => l[1]), ['A', 'e\u0301']);
});

test('an icon fills the square of its size, which is also the height of its capitals', () => {
  const t = createText(() => memory, (code) => (code === 0xe003 ? 'M0-960H960V0H0z' : undefined)), font = open(t, 'uui-app-icons', 20 * 64);
  t.functions.font_metrics(font, OUT);
  assert.deepEqual(ints(OUT, 4), [20, 0, 20 * 64, 24]);
  t.functions.glyph(font, 0xe003, BITS, 24 * 24, OUT);
  assert.deepEqual(ints(OUT, 5), [0, -20, 20, 20, 20 * 64]);
  assert.deepEqual(t.pen.log, [['M0-960H960V0H0z', [20 / 960, 0, 0, 20 / 960, 2, 22]]]);
  // letters are drawn after it without its scale
  assert.deepEqual(t.pen.transform, [1, 0, 0, 1, 0, 0]);
  // no icon has this number
  t.functions.glyph(font, 0xffff, BITS, 24 * 24, OUT);
  assert.deepEqual(ints(OUT, 5), [0, 0, 0, 0, 20 * 64]);
});
