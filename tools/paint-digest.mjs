// SPDX-License-Identifier: MPL-2.0

// The pixels of uui-paint in WebAssembly are those of the native tests (crates/uui-paint/tests/digest.rs):
//   cargo build -p uui-paint --example digest --target wasm32-unknown-unknown --config profile.dev.opt-level=2
//   node tools/paint-digest.mjs [FILE]

import { readFileSync } from 'node:fs';

const file = process.argv[2] ?? new URL('../target/wasm32-unknown-unknown/debug/examples/digest.wasm', import.meta.url);
const { instance } = await WebAssembly.instantiate(readFileSync(file), {});
const hex = (v) => '0x' + BigInt.asUintN(64, v).toString(16).toUpperCase().padStart(16, '0');
const [got, want] = [hex(instance.exports.digest()), hex(instance.exports.expected())];
const time = (cached) => {
  const times = Array.from({ length: 30 }, () => {
    const start = performance.now();
    instance.exports.page(cached);
    return performance.now() - start;
  });
  return times.sort((a, b) => a - b)[15].toFixed(2);
};
console.log(`a page of 3,000 letters: ${time(0)} ms with an empty cache, ${time(1)} ms with the masks`);
console.log(`wasm32: ${got}, expected ${want}`);
process.exitCode = got === want ? 0 : 1;
