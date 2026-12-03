// Confere se um .wasm usa só o WebAssembly 1.0 (MVP, 2017): percorre a seção de código instrução por instrução e
// acusa qualquer opcode de fora do MVP (sign-ext, bulk memory, conversões saturantes, reference types, multivalue).
// O `wasm-opt --mvp-features` não serve para isso: ele aceitou o Wasm da poc-flutter-canvas, que usa bulk memory.
//
//   node check-mvp.mjs arquivo.wasm      (sai com 1 se achar algo de fora do MVP)
import { readFileSync } from 'node:fs';

const bytes = readFileSync(process.argv[2]);
let p = 8;
const leb = () => {
  let r = 0, s = 0, b;
  do { b = bytes[p++]; r += (b & 0x7f) * 2 ** s; s += 7; } while (b & 0x80);
  return r;
};
const skipLeb = () => { while (bytes[p++] & 0x80); };

const found = new Map();
const note = (what) => found.set(what, (found.get(what) ?? 0) + 1);
const BLOCK_TYPES = new Set([0x40, 0x7f, 0x7e, 0x7d, 0x7c]);

function scanBody(end) {
  for (let n = leb(); n > 0; n--) { skipLeb(); p++; }
  while (p < end) {
    const op = bytes[p++];
    if (op === 0x02 || op === 0x03 || op === 0x04) {
      if (!BLOCK_TYPES.has(bytes[p])) { note('multivalue (bloco com índice de tipo)'); skipLeb(); } else p++;
    } else if (op === 0x0c || op === 0x0d || op === 0x10 || (op >= 0x20 && op <= 0x24)) skipLeb();
    else if (op === 0x0e) { for (let n = leb() + 1; n > 0; n--) skipLeb(); }
    else if (op === 0x11) { skipLeb(); if (bytes[p] !== 0) note('reference types (call_indirect com tabela)'); skipLeb(); }
    else if (op >= 0x28 && op <= 0x3e) { skipLeb(); skipLeb(); }
    else if (op === 0x3f || op === 0x40) p++;
    else if (op === 0x41 || op === 0x42) skipLeb();
    else if (op === 0x43) p += 4;
    else if (op === 0x44) p += 8;
    else if (op >= 0xc0 && op <= 0xc4) note('sign-ext (0x' + op.toString(16) + ')');
    else if (op === 0xfc) {
      const sub = leb();
      if (sub <= 7) note('conversão saturante (0xfc ' + sub + ')');
      else {
        note('bulk memory (0xfc ' + sub + ')');
        if (sub === 8 || sub === 10 || sub === 12 || sub === 14) { skipLeb(); skipLeb(); } else skipLeb();
      }
    } else if (op === 0x1c) { note('reference types (select tipado)'); for (let n = leb(); n > 0; n--) p++; }
    else if (op === 0x25 || op === 0x26 || op === 0xd0 || op === 0xd1 || op === 0xd2) {
      note('reference types (0x' + op.toString(16) + ')');
      if (op === 0xd0) p++; else if (op !== 0xd1) skipLeb();
    } else if (op > 0xbf || op === 0x06 || op === 0x07 || op === 0x08 || op === 0x09 || op === 0x12 || op === 0x13) {
      note('opcode desconhecido 0x' + op.toString(16));
      return; // sem saber os imediatos, não dá para seguir nesta função
    }
  }
}

while (p < bytes.length) {
  const id = bytes[p++];
  const size = leb();
  const end = p + size;
  if (id === 10) {
    for (let n = leb(); n > 0; n--) { const len = leb(); const bodyEnd = p + len; scanBody(bodyEnd); p = bodyEnd; }
  } else if (id === 12) note('bulk memory (seção DataCount)');
  p = end;
}

if (found.size === 0) {
  console.log(`${process.argv[2]}: só MVP (${bytes.length} bytes)`);
} else {
  console.log(`${process.argv[2]}: FORA do MVP`);
  for (const [what, n] of found) console.log(`  ${n}× ${what}`);
  process.exit(1);
}
