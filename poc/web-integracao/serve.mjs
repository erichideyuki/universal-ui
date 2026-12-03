// Servidor estático da POC: /core/ é core/dist, e cada app fica em /<nome>/ (a pasta dist do app, se existir).
//
//   node serve.mjs [porta]      (padrão 8300)
import { createServer } from 'node:http';
import { existsSync, readFileSync, statSync } from 'node:fs';
import { extname, join, normalize } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('.', import.meta.url));
const port = Number(process.argv[2] ?? 8300);
const TYPES = {
  '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8', '.json': 'application/json', '.wasm': 'application/wasm', '.svg': 'image/svg+xml',
  '.ico': 'image/x-icon', '.png': 'image/png', '.map': 'application/json',
};

function appDir(name) {
  if (name === 'core') return join(root, 'core', 'dist');
  // /um/: o build do universal-material atual, para a medição de memória (apps/mem/um.html).
  if (name === 'um') return normalize(process.env.UM_DIST ?? 'D:/Projects/universal-material/dist');
  const base = join(root, 'apps', name);
  for (const sub of ['dist/browser', 'dist']) {
    if (existsSync(join(base, sub, 'index.html'))) return join(base, sub);
  }
  return base;
}

createServer((req, res) => {
  const path = decodeURIComponent(new URL(req.url, 'http://x').pathname);
  const parts = path.split('/').filter(Boolean);
  if (path.endsWith('/favicon.ico')) { res.writeHead(204).end(); return; }
  // /boot/<app>.js?o=<origem>: o index.html do app embrulhado num document.write, com <base> apontando para a origem
  // dada. Serve para abrir o app a partir de uma página data: (um túnel que intercepta navegações HTML, como o
  // devtunnel, deixa passar scripts): data:text/html,<script src="https://tunel/boot/vanilla.js?o=https://tunel"></script>
  if (parts[0] === 'boot' && parts[1]) {
    const app = parts[1].replace(/\.js$/, '');
    const index = join(appDir(app), 'index.html');
    const origin = new URL(req.url, 'http://x').searchParams.get('o') ?? '';
    if (!/^[a-z0-9-]+$/.test(app) || !existsSync(index) || !/^https?:\/\/[a-z0-9.:-]+$/.test(origin)) {
      res.writeHead(404).end();
      return;
    }
    const html = readFileSync(index, 'utf8').replace('<head>', `<head><base href="${origin}/${app}/">`);
    res.writeHead(200, { 'content-type': TYPES['.js'], 'cache-control': 'no-store' });
    res.end('document.write(' + JSON.stringify(html).replace(/<\/script/g, '<\\/script') + ');');
    return;
  }
  // Polyfill de custom elements, para navegador sem eles (Firefox 60 a 62).
  if (path === '/polyfill/custom-elements.js') {
    const file = join(root, 'tests', 'node_modules', '@webcomponents', 'custom-elements', 'custom-elements.min.js');
    if (!existsSync(file)) { res.writeHead(404).end(); return; }
    res.writeHead(200, { 'content-type': TYPES['.js'] });
    res.end(readFileSync(file));
    return;
  }
  if (parts.length === 0) {
    res.writeHead(200, { 'content-type': TYPES['.html'] });
    res.end('<ul>' + ['vanilla', 'vue', 'vue-ssr', 'react', 'react-ssr', 'angular', 'angular-ssr']
      .map((a) => `<li><a href="/${a}/">${a}</a></li>`).join('') + '</ul>');
    return;
  }
  const dir = appDir(parts[0]);
  let file = normalize(join(dir, ...parts.slice(1)));
  if (!file.startsWith(dir)) { res.writeHead(403).end(); return; }
  if (existsSync(file) && statSync(file).isDirectory()) file = join(file, 'index.html');
  if (!existsSync(file)) { res.writeHead(404).end('não encontrado: ' + path); return; }
  res.writeHead(200, { 'content-type': TYPES[extname(file)] ?? 'application/octet-stream', 'cache-control': 'no-store' });
  res.end(readFileSync(file));
}).listen(port, () => console.log(`http://localhost:${port}/`));
