// SPDX-License-Identifier: MPL-2.0
// Compiles the ribbon for web pages to WebAssembly 1.0 and puts in one folder all that a page needs of it, ready to be copied:
// the module, the files of src/, the licences, and vendor.json, which says where it came from and the sum of each file.
//
//   node bindings/web/build.mjs --out <folder> [--names]
//
// The folder is made, or is one that this made before; another one with something in it is refused.
// --names keeps the names of the functions, for a profiler.
//
// Needs the nightly Rust with rust-src: the ready-made std of wasm32-unknown-unknown uses features newer than
// WebAssembly 1.0, so it is compiled here with -C target-cpu=mvp.
import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { brotliCompressSync, gzipSync } from 'node:zlib';
import { ABI } from './src/tape.js';

const args = process.argv.slice(2), names = args.includes('--names'), at = args.indexOf('--out');
if (at < 0 || !args[at + 1] || args[at + 1].startsWith('--')) throw new Error('node bindings/web/build.mjs --out <folder> [--names]');
const out = resolve(args[at + 1]);

const root = fileURLToPath(new URL('../../', import.meta.url)), src = fileURLToPath(new URL('src/', import.meta.url));
const read = (command, ...values) => execFileSync(command, values, { cwd: root, encoding: 'utf8' }).trim();

// Before the build: another folder is found out at once, and not after a minute.
const old = join(out, 'vendor.json');
if (existsSync(out) && readdirSync(out).length && !existsSync(old)) throw new Error(out + ' has files that are not of a build');

// ----- the module -----

// The messages of a panic have the paths of the sources: without the folders of who builds it.
const sysroot = read('rustc', '+nightly', '--print', 'sysroot'), cargo = process.env.CARGO_HOME ?? join(homedir(), '.cargo');
const flags = ['-C', 'target-cpu=mvp', ...[[root.replace(/[\\/]$/, ''), 'universal-ui'], [cargo, 'cargo'], [sysroot, 'rust']].map(([from, to]) => `--remap-path-prefix=${from}=${to}`)];
execFileSync('cargo', ['+nightly', 'build', '--release', '-p', 'uui-web', '--target', 'wasm32-unknown-unknown', '-Zbuild-std=std,panic_abort'], {
  cwd: root, stdio: 'inherit', env: { ...process.env, CARGO_ENCODED_RUSTFLAGS: flags.join('\x1f'), CARGO_PROFILE_RELEASE_STRIP: names ? 'none' : 'symbols' },
});
const wasm = join(process.env.CARGO_TARGET_DIR ?? join(root, 'target'), 'wasm32-unknown-unknown', 'release', 'uui_web.wasm');
execFileSync('node', [join(root, 'docs', 'site', 'check-mvp.mjs'), wasm], { stdio: 'inherit' });

const module = readFileSync(wasm), text = module.toString('latin1');
const leaked = [homedir(), homedir().replaceAll('\\', '/'), root, root.replaceAll('\\', '/')].find((path) => text.includes(path));
if (leaked) throw new Error('the module has a path of this machine: ' + leaked);

// It asks the page for functions only, from the three modules of the contract, and is of the version of the files beside it.
const compiled = new WebAssembly.Module(module), imports = {};
for (const { module: from, name, kind } of WebAssembly.Module.imports(compiled)) {
  if (kind !== 'function' || !['text', 'page', 'app'].includes(from)) throw new Error(`the module asks for the ${kind} ${from}.${name}`);
  (imports[from] ??= {})[name] = () => 0;
}
const abi = new WebAssembly.Instance(compiled, imports).exports.uui_abi();
if (abi !== ABI) throw new Error(`the module has version ${abi} of the contract, and src/tape.js version ${ABI}`);

// ----- the licences -----

// The notices are kept in the ORIGEM.md of each crate, each in a block of its own.
const PORTED = {
  'uui-theme-winui': 'WinUI 3, https://github.com/microsoft/microsoft-ui-xaml: colours, measures, states, geometry and movement of the theme WinUI 3.',
  'uui-theme-ios': 'Cupertino, of Flutter, https://github.com/flutter/flutter: colours, measures, opacities, shadows and movement of the theme iOS-like.',
  'uui-theme-material': 'androidx (Compose Material 3 and graphics-shapes), https://github.com/androidx/androidx, Material Web, https://github.com/material-components/material-web, and Material Components for Android, https://github.com/material-components/material-components-android: movement, shadows, loading indicator and waves of the theme Material. Changed: written again in integers; the outlines of the loading indicator are tables made by a port of graphics-shapes. The second licence is of universal-material, after which the ripple was written.',
  'uui-theme': 'Material library of Flutter, https://github.com/flutter/flutter: times and curves of the busy progress. Changed: written again in integers.',
  'uui-bidi': 'Unicode Character Database, https://www.unicode.org/ucd/: classes, mirrored characters and forms of the characters, for text written from right to left. Changed: put in tables.',
};
// The crates that are in the module; none of them is of another project.
const crates = [...new Set(read('cargo', 'tree', '--offline', '-p', 'uui-web', '-e', 'normal', '--target', 'wasm32-unknown-unknown', '--prefix', 'none', '--format', '{p}').split('\n').map((line) => line.split(' ')[0]).filter(Boolean))];
for (const crate of crates) {
  const folder = join(root, 'crates', crate, 'src');
  if (!existsSync(folder)) throw new Error('the licences do not have the dependency ' + crate);
  // a file that has something of another project says so in its first line
  const ported = readdirSync(folder, { recursive: true }).some((file) => file.endsWith('.rs') && /SPDX-License-Identifier:.*(Apache|BSD|MIT|Unicode)/.test(readFileSync(join(folder, file), 'utf8').split('\n', 1)[0]));
  if (ported && !PORTED[crate]) throw new Error('the licences do not have ' + crate);
}
const notices = Object.entries(PORTED).filter(([crate]) => crates.includes(crate)).map(([crate, about]) => {
  const origin = readFileSync(join(root, 'crates', crate, 'ORIGEM.md'), 'utf8').replaceAll('\r', '');
  const blocks = [...origin.matchAll(/^```(?:text)?\n([^]*?)\n```$/gm)].map((m) => m[1]).filter((block) => block.includes('Copyright'));
  if (blocks.length === 0) throw new Error('no licence in the ORIGEM.md of ' + crate);
  return [about, ...blocks].join('\n\n');
});

// The standard library of Rust is in the module too, with the crates that it is made of on this target.
const library = join(sysroot, 'lib', 'rustlib', 'src', 'rust', 'library'), vendored = readdirSync(join(library, 'vendor'));
const licence = (...path) => readFileSync(join(...path), 'utf8').replaceAll('\r', '').trim();
notices.push('Standard library of Rust, https://github.com/rust-lang/rust, used under the MIT licence.\n\n'
  + licence(sysroot, 'share', 'doc', 'rust', 'licenses', 'MIT.txt').replace('<year> <copyright holders>', 'The Rust Project Contributors'));
for (const crate of ['dlmalloc', 'hashbrown']) {
  const folder = vendored.find((name) => name.startsWith(crate + '-'));
  if (!folder) throw new Error('the standard library has no ' + crate);
  notices.push(`${crate}, https://crates.io/crates/${crate}, a part of the standard library of Rust, used under the MIT licence.\n\n` + licence(library, 'vendor', folder, 'LICENSE-MIT'));
}
notices.push('compiler-builtins, https://github.com/rust-lang/compiler-builtins, a part of the standard library of Rust.\n\n' + licence(library, 'compiler-builtins', 'LICENSE.txt'));

// ----- the folder -----

// Of the public repository, without a name or a password that the address may have.
const repository = read('git', 'remote', 'get-url', 'origin').replace(/^git@([^:]+):/, 'https://$1/').replace(/^(https?:\/\/)[^@/]*@/, '$1').replace(/\.git$/, '');
const commit = read('git', 'rev-parse', 'HEAD'), dirty = read('git', 'status', '--porcelain') !== '';

const files = new Map([['uui-web.wasm', module]]);
for (const file of readdirSync(src).sort()) if (/\.(js|d\.ts)$/.test(file)) files.set(file, readFileSync(join(src, file)));
files.set('LICENSE', readFileSync(join(root, 'LICENSE')));
const head = `Universal UI: Mozilla Public License 2.0, in the file LICENSE. The source of this build is in ${repository}, commit ${commit}${dirty ? ' with changes' : ''}.\nThe module also has parts of the projects below, under their licences.`;
files.set('licences.txt', Buffer.from([head, ...notices].join('\n\n' + '-'.repeat(78) + '\n\n') + '\n'));

if (existsSync(old)) for (const name of [...Object.keys(JSON.parse(readFileSync(old, 'utf8')).files), 'vendor.json']) if (!/[\\/]/.test(name)) rmSync(join(out, name), { force: true });
mkdirSync(out, { recursive: true });
const sums = {};
for (const [name, bytes] of files) {
  writeFileSync(join(out, name), bytes);
  sums[name] = createHash('sha256').update(bytes).digest('hex');
}
writeFileSync(old, JSON.stringify({ repository, commit, dirty, abi, files: sums }, null, 2) + '\n');

const size = (what, bytes) => console.log(`${what}: ${bytes.length} bytes, ${gzipSync(bytes, { level: 9 }).length} with gzip, ${brotliCompressSync(bytes).length} with Brotli`);
size('uui-web.wasm', module);
size('the files of src', Buffer.concat([...files].filter(([name]) => name.endsWith('.js')).map(([, bytes]) => bytes)));
console.log(`${out}: ${files.size + 1} files, commit ${commit.slice(0, 12)}${dirty ? ', with changes that are not in it' : ''}`);
