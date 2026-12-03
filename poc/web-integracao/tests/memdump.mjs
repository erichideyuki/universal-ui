// Detalha a memória do processo de renderização por alocador do Chrome (memory-infra), para achar de onde vem a
// diferença entre duas páginas.
//
//   node memdump.mjs "/mem/uui.html?n=5000" "/mem/uui.html?n=5000&overlay=1"
import { chromium } from '@playwright/test';

const BASE = process.env.BASE ?? 'http://localhost:8300';
const DEPTH = Number(process.env.DEPTH ?? 2);
const MB = 1024 * 1024;

async function dump(path) {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    const context = await browser.newContext({ viewport: { width: 1024, height: 768 } });
    const page = await context.newPage();
    await page.goto(BASE + path, { timeout: 300000 });
    await page.waitForFunction(() => window.__ready === true, null, { timeout: 300000 });
    await page.waitForTimeout(2000);
    const cdp = await context.newCDPSession(page);
    await cdp.send('HeapProfiler.enable');
    await cdp.send('HeapProfiler.collectGarbage');
    await cdp.send('HeapProfiler.collectGarbage');
    await page.waitForTimeout(1000);
    const marker = await page.evaluate(() => { document.title = 'ALVO-' + Math.random(); return location.href; });

    const b = await browser.newBrowserCDPSession();
    await b.send('Tracing.start', {
      transferMode: 'ReturnAsStream',
      traceConfig: { includedCategories: ['disabled-by-default-memory-infra'], memoryDumpConfig: { triggers: [] } },
    });
    await b.send('Tracing.requestMemoryDump', { levelOfDetail: 'detailed' });
    const done = new Promise((resolve) => b.once('Tracing.tracingComplete', resolve));
    await b.send('Tracing.end');
    const { stream } = await done;
    let text = '';
    for (;;) {
      const chunk = await b.send('IO.read', { handle: stream });
      text += chunk.data;
      if (chunk.eof) break;
    }
    const events = JSON.parse(text).traceEvents ?? JSON.parse(text);
    // O processo de renderização da página é o que tem um dump com a URL dela (blink_gc/v8 por isolate não trazem
    // URL; usa-se o maior processo com alocador "blink_gc").
    const byPid = new Map();
    for (const e of events) {
      if (e.ph !== 'v' || !e.args?.dumps?.allocators) continue;
      const allocators = byPid.get(e.pid) ?? {};
      for (const [name, value] of Object.entries(e.args.dumps.allocators)) {
        const size = value.attrs?.size ? parseInt(value.attrs.size.value, 16) : 0;
        if (size) allocators[name] = size;
      }
      byPid.set(e.pid, allocators);
    }
    let best = null;
    for (const allocators of byPid.values()) {
      if (!('blink_gc' in allocators)) continue;
      const size = ['blink_gc', 'malloc', 'partition_alloc', 'v8'].reduce((t, k) => t + (allocators[k] ?? 0), 0);
      if ((!best || size > best.size)) best = { allocators, size };
    }
    void marker;
    return best ? best.allocators : {};
  } finally {
    await browser.close();
  }
}

function rollup(allocators) {
  const out = {};
  for (let [name, size] of Object.entries(allocators)) {
    name = name.replace(/ (0x[0-9a-f]+)$/, ''); const parts = name.split('/');
    if (parts.length !== Math.min(DEPTH, parts.length) && parts.length < DEPTH) continue;
    if (parts.length === DEPTH || (parts.length < DEPTH && !Object.keys(allocators).some((k) => k.startsWith(name + '/')))) {
      out[name] = size;
    }
  }
  return out;
}

const [a, b] = process.argv.slice(2);
const A = rollup(await dump(a));
const B = b ? rollup(await dump(b)) : {};
const names = [...new Set([...Object.keys(A), ...Object.keys(B)])];
const rows = names.map((n) => [n, (A[n] ?? 0) / MB, (B[n] ?? 0) / MB]).filter((r) => Math.abs(r[1] - r[2]) >= 0.5 || r[1] >= 2);
rows.sort((x, y) => Math.abs(y[1] - y[2]) - Math.abs(x[1] - x[2]));
console.log('alocador'.padEnd(52) + 'A (MB)'.padStart(9) + 'B (MB)'.padStart(9) + 'A-B'.padStart(9));
for (const [n, x, y] of rows) console.log(n.padEnd(52) + x.toFixed(1).padStart(9) + y.toFixed(1).padStart(9) + (x - y).toFixed(1).padStart(9));
