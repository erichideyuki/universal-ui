// Gera poc/janela/src/lite_colors.rs: os esquemas de cor das cores de teste, calculados pelo mesmo código do
// mockup (index.html), para o executável não precisar de ponto flutuante nem de funções transcendentes.
//   node poc/material-desktop/gerar-cores.mjs
import fs from 'fs';
import path from 'path';
import { fileURLToPath } from 'url';

const here = path.dirname(fileURLToPath(import.meta.url));
const html = fs.readFileSync(path.join(here, 'index.html'), 'utf8');
const from = html.indexOf('// ---------- cor:'), to = html.indexOf('// ---------- desenho');
const makeScheme = new Function(html.slice(from, to) + '\nreturn makeScheme;')();

const SEEDS = [['Azul', '#415f91'], ['Verde', '#2e7d32'], ['Vermelho', '#b3261e'], ['Roxo', '#6750a4'], ['Laranja', '#c75b12'], ['Petróleo', '#00696d']];
const FIELDS = ['primary', 'onPrimary', 'primaryContainer', 'onPrimaryContainer', 'secondaryContainer', 'onSecondaryContainer', 'surface', 'surfaceLow',
  'surfaceContainer', 'surfaceHigh', 'surfaceHighest', 'onSurface', 'onSurfaceVariant', 'outline', 'outlineVariant', 'error', 'onError'];
const snake = (s) => s.replace(/[A-Z]/g, (c) => '_' + c.toLowerCase());
// COLORREF: 0x00BBGGRR
const ref = (hex) => '0x' + (hex.slice(5, 7) + hex.slice(3, 5) + hex.slice(1, 3)).toUpperCase();

let out = `//! Gerado por poc/material-desktop/gerar-cores.mjs a partir do cálculo de cor do mockup: não edite à mão.
//! Os esquemas de cor das cores de teste, em COLORREF (0x00BBGGRR): \`SCHEMES[cor][cálculo do Material][escuro]\`.

#[derive(Clone, Copy, Debug)]
pub struct Scheme {
${FIELDS.map((f) => `    pub ${snake(f)}: u32,`).join('\n')}
}

/// As cores de teste: nome e a cor escolhida.
pub const SEEDS: [(&str, u32); ${SEEDS.length}] = [${SEEDS.map(([n, h]) => `("${n}", ${ref(h)})`).join(', ')}];

pub static SCHEMES: [[[Scheme; 2]; 2]; ${SEEDS.length}] = [
`;
for (const [name, seed] of SEEDS) {
  out += `    // ${name}\n    [\n`;
  for (const hct of [false, true]) {
    out += '        [\n';
    for (const dark of [false, true]) {
      const c = makeScheme(seed, dark, hct);
      out += `            Scheme { ${FIELDS.map((f) => `${snake(f)}: ${ref(c[f])}`).join(', ')} },\n`;
    }
    out += '        ],\n';
  }
  out += '    ],\n';
}
out += '];\n';
fs.writeFileSync(path.join(here, '..', 'janela', 'src', 'lite_colors.rs'), out);
console.log('ok', SEEDS.length, 'cores');
