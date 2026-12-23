// SPDX-License-Identifier: MPL-2.0
// Compiles the examples to WebAssembly 1.0 and puts the module next to the page.
//
//   node docs/site/build.mjs [--names]
//
// --names keeps the names of the functions, for a profiler.
//
// Needs the nightly Rust with rust-src: the ready-made std of wasm32-unknown-unknown uses features newer than
// WebAssembly 1.0, so it is compiled here with -C target-cpu=mvp.
import { execFileSync } from 'node:child_process';
import { copyFileSync, statSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const target = process.env.CARGO_TARGET_DIR ?? join(root, 'target');
const wasm = join(target, 'wasm32-unknown-unknown', 'release', 'uui_docs.wasm');
const page = join(root, 'docs', 'site', 'uui_docs.wasm');

execFileSync('cargo', ['+nightly', 'build', '--release', '-p', 'uui-docs', '--target', 'wasm32-unknown-unknown', '-Zbuild-std=std,panic_abort'], {
  // the names of the functions are a third of the file, and the page does not use them
  cwd: root, stdio: 'inherit', env: { ...process.env, RUSTFLAGS: '-C target-cpu=mvp', CARGO_PROFILE_RELEASE_STRIP: process.argv.includes('--names') ? 'none' : 'symbols' },
});
execFileSync('node', [join(root, 'poc', 'web-integracao', 'engine', 'check-mvp.mjs'), wasm], { stdio: 'inherit' });
copyFileSync(wasm, page);
console.log(`docs/site/uui_docs.wasm: ${(statSync(page).size / 1024).toFixed(0)} KB`);
