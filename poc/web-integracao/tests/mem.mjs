// Medição de memória: a mesma tela (N linhas com checkbox e botão) em canvas (uui), em DOM puro e no
// universal-material atual. Cada medida usa um Chrome novo, para os processos começarem limpos.
//
//   node mem.mjs                 (servidor: node ../serve.mjs 8300)
//   VARIANTS=uui,dom N=0,1000 RUNS=3 HEADED=1 node mem.mjs
//
// O que é medido, depois de a página assentar e de um GC forçado:
//   - memória privada dos processos de renderização, de GPU e do navegador inteiro (Windows, Get-Process);
//   - heap do JavaScript e número de nós do DOM (CDP Performance.getMetrics);
//   - memória linear do Wasm (só no uui).
import { execFileSync } from 'node:child_process';
import { writeFileSync } from 'node:fs';
import { chromium } from '@playwright/test';

const BASE = process.env.BASE ?? 'http://localhost:8300';
const VARIANTS = (process.env.VARIANTS ?? 'uui,dom,um').split(',');
const SIZES = (process.env.N ?? '0,100,1000,5000').split(',').map(Number);
const RUNS = Number(process.env.RUNS ?? 3);
const HEADED = !!process.env.HEADED;
const [VW, VH] = (process.env.VIEW ?? '1024x768').split('x').map(Number);
const VIEW = { width: VW, height: VH };
const MB = 1024 * 1024;

function privateBytes(pids) {
  const out = execFileSync('powershell', ['-NoProfile', '-Command',
    `Get-Process -Id ${pids.join(',')} -ErrorAction SilentlyContinue | ForEach-Object { "$($_.Id) $($_.PrivateMemorySize64)" }; exit 0`,
  ], { encoding: 'utf8' });
  const map = new Map();
  for (const line of out.trim().split(/\r?\n/)) {
    const [pid, bytes] = line.trim().split(' ');
    if (pid) map.set(Number(pid), Number(bytes));
  }
  return map;
}

async function measure(url, softwareCanvas) {
  const browser = await chromium.launch({ channel: 'chrome', headless: !HEADED });
  try {
    const context = await browser.newContext({ viewport: VIEW });
    const page = await context.newPage();
    // Guarda a memória do Wasm, que a biblioteca não expõe.
    await page.addInitScript(() => {
      const original = WebAssembly.instantiate;
      WebAssembly.instantiate = function (...args) {
        return original.apply(this, args).then((result) => {
          const instance = result.instance ?? result;
          if (instance.exports && instance.exports.memory) window.__wasmMemory = instance.exports.memory;
          return result;
        });
      };
    });
    // uui-sw: o mesmo app com o canvas rasterizado na CPU (sem contexto de GPU para o Canvas2D).
    if (softwareCanvas) {
      await page.addInitScript(() => {
        const original = HTMLCanvasElement.prototype.getContext;
        HTMLCanvasElement.prototype.getContext = function (type, options) {
          return original.call(this, type, type === '2d' ? { ...options, willReadFrequently: true } : options);
        };
      });
    }
    // NOPAINT=1: as chamadas de desenho viram no-op, para separar o custo da pintura do custo do motor.
    if (process.env.NOPAINT) {
      await page.addInitScript(() => {
        for (const name of ['fill', 'stroke', 'fillText', 'fillRect', 'clip']) CanvasRenderingContext2D.prototype[name] = function () {};
      });
    }
    await page.goto(url, { timeout: 300000 });
    await page.waitForFunction(() => window.__ready === true, null, { timeout: 300000 });
    await page.waitForTimeout(2000);
    const cdp = await context.newCDPSession(page);
    await cdp.send('HeapProfiler.enable');
    await cdp.send('HeapProfiler.collectGarbage');
    await cdp.send('HeapProfiler.collectGarbage');
    await page.waitForTimeout(1000);
    await cdp.send('Performance.enable');
    const { metrics } = await cdp.send('Performance.getMetrics');
    const metric = (name) => metrics.find((m) => m.name === name)?.value ?? 0;
    const wasm = await page.evaluate(() => (window.__wasmMemory ? window.__wasmMemory.buffer.byteLength : 0));
    const elements = await page.evaluate(() => document.querySelectorAll('*').length);

    const browserCdp = await browser.newBrowserCDPSession();
    const { processInfo } = await browserCdp.send('SystemInfo.getProcessInfo');
    const bytes = privateBytes(processInfo.map((p) => p.id));
    const sum = (type) => processInfo.filter((p) => !type || p.type === type).reduce((t, p) => t + (bytes.get(p.id) ?? 0), 0);
    return {
      renderer: sum('renderer') / MB,
      gpu: sum('GPU') / MB,
      total: sum() / MB,
      jsHeap: metric('JSHeapUsedSize') / MB,
      nodes: metric('Nodes'),
      elements,
      wasm: wasm / MB,
    };
  } finally {
    await browser.close();
  }
}

// app-uui e app-wc são a tela pesada (n = blocos, ?k=); as demais variantes são a lista (n = linhas, ?n=).
function pageUrl(variant, n) {
  if (variant.startsWith('app-')) return `${BASE}/mem/${variant}.html?k=${n}`;
  const page = variant.replace(/-vars$/, '').replace(/-(sw|overlay|shadow)$/, '');
  return `${BASE}/mem/${page}.html?n=${n}${variant.includes('-overlay') ? '&overlay=1' : ''}${variant.includes('-shadow') ? '&shadow=1' : ''}${variant.endsWith('-vars') ? '&vars=1' : ''}`;
}

const median = (values) => [...values].sort((a, b) => a - b)[Math.floor(values.length / 2)];

async function measureMedian(url, softwareCanvas) {
  const runs = [];
  for (let i = 0; i < RUNS; i++) runs.push(await measure(url, softwareCanvas));
  const result = {};
  for (const key of Object.keys(runs[0])) result[key] = median(runs.map((r) => r[key]));
  return result;
}

const fmt = (v) => v.toFixed(1).padStart(8);
const results = { date: new Date().toISOString(), headed: HEADED, runs: RUNS, blank: null, rows: [] };

results.blank = await measureMedian(`${BASE}/mem/blank.html`);
console.log(`página vazia: renderização ${fmt(results.blank.renderer)} MB, GPU ${fmt(results.blank.gpu)} MB, total ${fmt(results.blank.total)} MB`);
console.log('\nMB acima da página vazia (mediana de ' + RUNS + ')');
console.log('variante      n   render      GPU    total   heapJS     wasm  elementos');
for (const n of SIZES) {
  for (const variant of VARIANTS) {
    const r = await measureMedian(pageUrl(variant, n), variant.includes('-sw'));
    const row = {
      variant, n,
      renderer: r.renderer - results.blank.renderer,
      gpu: r.gpu - results.blank.gpu,
      total: r.total - results.blank.total,
      jsHeap: r.jsHeap - results.blank.jsHeap,
      wasm: r.wasm,
      elements: r.elements,
      nodes: r.nodes,
    };
    results.rows.push(row);
    console.log(`${variant.padEnd(15)}${String(n).padStart(6)} ${fmt(row.renderer)} ${fmt(row.gpu)} ${fmt(row.total)} ${fmt(row.jsHeap)} ${fmt(row.wasm)} ${String(row.elements).padStart(10)}`);
  }
}
writeFileSync(new URL(`./mem-results${HEADED ? '-headed' : ''}${process.env.TAG ? '-' + process.env.TAG : ''}.json`, import.meta.url), JSON.stringify(results, null, 2));
