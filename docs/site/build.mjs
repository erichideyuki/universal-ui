// SPDX-License-Identifier: MPL-2.0
// Compiles the examples to WebAssembly 1.0 and puts the module next to the page, with the licences of what is in it.
//
//   node docs/site/build.mjs [--names]
//
// --names keeps the names of the functions, for a profiler.
//
// Needs the nightly Rust with rust-src: the ready-made std of wasm32-unknown-unknown uses features newer than
// WebAssembly 1.0, so it is compiled here with -C target-cpu=mvp.
import { execFileSync } from 'node:child_process';
import { copyFileSync, readFileSync, statSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../../', import.meta.url));
const target = process.env.CARGO_TARGET_DIR ?? join(root, 'target');
const wasm = join(target, 'wasm32-unknown-unknown', 'release', 'uui_docs.wasm');
const page = join(root, 'docs', 'site', 'uui_docs.wasm');

// The messages of a panic have the paths of the sources: without the folders of who builds it.
const sysroot = execFileSync('rustc', ['+nightly', '--print', 'sysroot'], { encoding: 'utf8' }).trim();
const cargo = process.env.CARGO_HOME ?? join(homedir(), '.cargo');
const flags = ['-C', 'target-cpu=mvp', ...[[root.replace(/[\\/]$/, ''), 'universal-ui'], [cargo, 'cargo'], [sysroot, 'rust']].map(([from, to]) => `--remap-path-prefix=${from}=${to}`)];

execFileSync('cargo', ['+nightly', 'build', '--release', '-p', 'uui-docs', '--target', 'wasm32-unknown-unknown', '-Zbuild-std=std,panic_abort'], {
  // the names of the functions are a third of the file, and the page does not use them
  cwd: root, stdio: 'inherit', env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f'), CARGO_PROFILE_RELEASE_STRIP: process.argv.includes('--names') ? 'none' : 'symbols' },
});
execFileSync('node', [join(root, 'poc', 'web-integracao', 'engine', 'check-mvp.mjs'), wasm], { stdio: 'inherit' });
const module = readFileSync(wasm, 'latin1');
const leaked = [homedir(), homedir().replaceAll('\\', '/'), root].find((path) => module.includes(path));
if (leaked) throw new Error('the module has a path of this machine: ' + leaked);
copyFileSync(wasm, page);

// The notices are kept in the ORIGEM.md of each crate, in its last block.
const PORTED = [
  ['uui-theme-winui', 'WinUI 3, https://github.com/microsoft/microsoft-ui-xaml: colours, measures, states and geometry of the theme WinUI 3.'],
  ['uui-theme-ios', 'Cupertino, of Flutter, https://github.com/flutter/flutter: colours, measures, opacities and shadows of the theme iOS-like.'],
  ['uui-view', 'GPUI, https://github.com/zed-industries/zed: names, scales and model of the boxes styled in the code. Changed: written again for this engine.'],
];
const notices = PORTED.map(([crate, about]) => {
  const text = readFileSync(join(root, 'crates', crate, 'ORIGEM.md'), 'utf8').replaceAll('\r', '').match(/```(?:text)?\n((?:(?!```)[^])*)\n```\s*$/)?.[1];
  if (!text?.includes('Copyright')) throw new Error('no licence at the end of the ORIGEM.md of ' + crate);
  return about + '\n\n' + text + '\n';
});
writeFileSync(join(root, 'docs', 'site', 'licences.txt'), [
  'Universal UI: Mozilla Public License 2.0, https://www.mozilla.org/MPL/2.0/.\nThis page also has parts ported from the projects below, under their licences.\n', ...notices,
].join('\n' + '-'.repeat(78) + '\n\n'));
console.log(`docs/site/uui_docs.wasm: ${(statSync(page).size / 1024).toFixed(0)} KB`);
