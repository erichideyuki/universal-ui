// Pré-renderização: roda depois dos dois builds do Vite, põe o HTML do app dentro do dist/index.html e apaga o
// pacote do servidor. O resultado são só arquivos estáticos; não há servidor Node em produção.
import { readFileSync, rmSync, writeFileSync } from 'node:fs';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = (path) => fileURLToPath(new URL(path, import.meta.url));
const { render } = await import(pathToFileURL(here('./dist-server/entry-server.js')).href);

const marker = '<!--app-html-->';
const file = here('./dist/index.html');
const template = readFileSync(file, 'utf8');
if (!template.includes(marker)) throw new Error('marcador ' + marker + ' não encontrado em dist/index.html');
const html = await render();
writeFileSync(file, template.replace(marker, () => html));
rmSync(here('./dist-server'), { recursive: true, force: true });
console.log('pré-renderizado: ' + html.length + ' caracteres');
