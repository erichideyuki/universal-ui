// Compila o motor para Wasm só com o conjunto de 2017 (MVP), confere, e gera os arquivos de core/dist com o Wasm
// embutido em base64 (assim nenhum app precisa configurar o empacotador para servir o .wasm).
//
//   node build.mjs
//
// Precisa do Rust nightly com rust-src: a std pronta do wasm32-unknown-unknown usa bulk memory e sign-ext, então
// ela é recompilada aqui (-Zbuild-std) com -C target-cpu=mvp.
import { execFileSync } from 'node:child_process';
import { mkdirSync, readFileSync, writeFileSync, copyFileSync } from 'node:fs';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('.', import.meta.url));
const targetDir = process.env.CARGO_TARGET_DIR ?? join(root, 'engine', 'target');
const wasm = join(targetDir, 'wasm32-unknown-unknown', 'release', 'uui_poc_engine.wasm');

execFileSync(
  'cargo',
  ['+nightly', 'build', '--release', '--target', 'wasm32-unknown-unknown', '-Zbuild-std=std,panic_abort'],
  { cwd: join(root, 'engine'), stdio: 'inherit', env: { ...process.env, RUSTFLAGS: '-C target-cpu=mvp' } },
);
execFileSync('node', [join(root, 'engine', 'check-mvp.mjs'), wasm], { stdio: 'inherit' });

const dist = join(root, 'core', 'dist');
mkdirSync(dist, { recursive: true });
const bytes = readFileSync(wasm);
const source = readFileSync(join(root, 'core', 'src', 'uui.js'), 'utf8').replace('__WASM_B64__', bytes.toString('base64'));
writeFileSync(join(dist, 'uui.js'), source);
// Versão sem módulos, para navegador sem <script type="module"> (Chrome 60): tudo em window.uui.
const iife = '(function(){\n' + source.replace(/^export /gm, '') + '\nwindow.uui={start:start,css:css};\n})();\n';
writeFileSync(join(dist, 'uui.iife.js'), iife);
copyFileSync(join(root, 'core', 'src', 'uui.css'), join(dist, 'uui.css'));
copyFileSync(join(root, 'core', 'src', 'uui.d.ts'), join(dist, 'uui.d.ts'));
copyFileSync(join(root, 'core', 'src', 'demo.css'), join(dist, 'demo.css'));

const kb = (n) => (n / 1024).toFixed(1) + ' KB';
console.log(`wasm: ${kb(bytes.length)} · uui.js (com o Wasm embutido): ${kb(Buffer.byteLength(source))}`);
