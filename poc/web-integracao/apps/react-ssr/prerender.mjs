// Gera o HTML estático: roda o renderToString (bundle de servidor em dist-server) e coloca o resultado dentro do
// <div id="root"> do dist/index.html. Depois disso não há Node em produção, só arquivos.
import { readFileSync, writeFileSync, rmSync } from 'node:fs';
import { pathToFileURL, fileURLToPath } from 'node:url';
import { join } from 'node:path';

const root = fileURLToPath(new URL('.', import.meta.url));
const { render } = await import(pathToFileURL(join(root, 'dist-server', 'entry-server.js')).href);

const file = join(root, 'dist', 'index.html');
const template = readFileSync(file, 'utf8');
const marker = '<!--app-html-->';
if (!template.includes(marker)) throw new Error('marcador ' + marker + ' não encontrado em dist/index.html');
const html = render();
// Função no replace para que um `$` no HTML não seja lido como padrão de substituição.
writeFileSync(file, template.replace(marker, () => html));
rmSync(join(root, 'dist-server'), { recursive: true, force: true });
console.log(`prerender: ${html.length} caracteres de HTML em dist/index.html`);
