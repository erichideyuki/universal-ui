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
import { copyFileSync, readFileSync, readdirSync, statSync, writeFileSync } from 'node:fs';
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
execFileSync('node', [join(root, 'docs', 'site', 'check-mvp.mjs'), wasm], { stdio: 'inherit' });
const module = readFileSync(wasm, 'latin1');
const leaked = [homedir(), homedir().replaceAll('\\', '/'), root].find((path) => module.includes(path));
if (leaked) throw new Error('the module has a path of this machine: ' + leaked);
copyFileSync(wasm, page);

// The notices are kept in the ORIGEM.md of each crate, each in a block of its own.
const PORTED = [
  ['uui-theme-winui', 'WinUI 3, https://github.com/microsoft/microsoft-ui-xaml: colours, measures, states, geometry and movement of the theme WinUI 3.'],
  ['uui-theme-ios', 'Cupertino, of Flutter, https://github.com/flutter/flutter: colours, measures, opacities, shadows and movement of the theme iOS-like.'],
  ['uui-theme-material', 'androidx (Compose Material 3 and graphics-shapes), https://github.com/androidx/androidx, Material Web, https://github.com/material-components/material-web, and Material Components for Android, https://github.com/material-components/material-components-android: movement, shadows, loading indicator and waves of the theme Material. Changed: written again in integers; the outlines of the loading indicator are tables made by a port of graphics-shapes. The second licence is of universal-material, after which the ripple was written.'],
  ['uui-theme', 'Material library of Flutter, https://github.com/flutter/flutter: times and curves of the busy progress. Changed: written again in integers.'],
  ['uui-view', 'GPUI, https://github.com/zed-industries/zed: names, scales and model of the boxes styled in the code. Changed: written again for this engine.'],
  ['uui-bidi', 'Unicode Character Database, https://www.unicode.org/ucd/: classes, mirrored characters and forms of the characters, for text written from right to left. Changed: put in tables.'],
];
// a file that has something of another project says so in its first line
for (const crate of readdirSync(join(root, 'crates'))) {
  const src = join(root, 'crates', crate, 'src');
  const ported = readdirSync(src, { recursive: true }).some((file) => file.endsWith('.rs') && /SPDX-License-Identifier:.*(Apache|BSD|MIT|Unicode)/.test(readFileSync(join(src, file), 'utf8').split('\n', 1)[0]));
  if (ported && !PORTED.some(([name]) => name === crate)) throw new Error('the licences of the page do not have ' + crate);
}
const notices = PORTED.map(([crate, about]) => {
  const text = readFileSync(join(root, 'crates', crate, 'ORIGEM.md'), 'utf8').replaceAll('\r', '');
  const blocks = [...text.matchAll(/^```(?:text)?\n([^]*?)\n```$/gm)].map((m) => m[1]).filter((block) => block.includes('Copyright'));
  if (blocks.length === 0) throw new Error('no licence in the ORIGEM.md of ' + crate);
  return about + '\n\n' + blocks.join('\n\n') + '\n';
});
writeFileSync(join(root, 'docs', 'site', 'licences.txt'), [
  'Universal UI: Mozilla Public License 2.0, https://www.mozilla.org/MPL/2.0/.\nThis page also has parts ported from the projects below, under their licences.\n', ...notices,
].join('\n' + '-'.repeat(78) + '\n\n'));
console.log(`docs/site/uui_docs.wasm: ${(statSync(page).size / 1024).toFixed(0)} KB`);
