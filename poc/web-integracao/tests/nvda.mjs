// Teste com leitor de tela de verdade: sobe o NVDA portátil com uma configuração própria e sem voz (o que ele
// falaria vai para o log), abre a página num navegador visível, manda teclas pelo sistema (o NVDA só enxerga
// teclas de verdade, não as do CDP) e imprime, passo a passo, o que o NVDA anunciou.
//
//   node nvda.mjs                 (servidor: node ../serve.mjs 8300; Windows; rouba o foco do teclado enquanto roda)
//   NVDA_DIR=D:\NVDA BROWSER=chrome|firefox PAGE=/a11y-form/ node nvda.mjs
import { execFileSync, spawn } from 'node:child_process';
import { existsSync, mkdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { chromium, firefox } from '@playwright/test';

const NVDA = (process.env.NVDA_DIR ?? 'D:\\NVDA') + '\\nvda.exe';
const WORK = process.env.NVDA_WORK ?? 'D:\\tmp\\nvda-poc';
const LOG = WORK + '\\nvda.log';
const BASE = process.env.BASE ?? 'http://localhost:8300';
const PAGE = process.env.PAGE ?? '/a11y-form/';
const BROWSER = process.env.BROWSER ?? 'chrome';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

rmSync(WORK, { recursive: true, force: true });
mkdirSync(WORK + '\\cfg', { recursive: true });
writeFileSync(WORK + '\\cfg\\nvda.ini', [
  '[general]', 'showWelcomeDialogAtStartup = False', 'askToExit = False', 'playStartAndExitSounds = False',
  '[update]', 'autoCheck = False', 'askedAllowUsageStats = True', 'allowUsageStats = False',
  '[speech]', 'synth = silence', '',
].join('\n'));

const nvda = spawn(NVDA, ['-c', WORK + '\\cfg', '-f', LOG, '-l', '12', '--minimal'], { detached: true, stdio: 'ignore' });
nvda.unref();
for (let i = 0; i < 40 && !(existsSync(LOG) && /NVDA initialized/.test(readFileSync(LOG, 'utf8'))); i++) await sleep(500);

let browser;
try {
  browser = BROWSER === 'firefox'
    ? await firefox.launch({ headless: false })
    : await chromium.launch({ channel: 'chrome', headless: false, args: ['--force-renderer-accessibility'] });
  const page = await browser.newPage({ viewport: { width: 900, height: 600 } });
  await page.goto(BASE + PAGE);
  const title = await page.title();
  await page.bringToFront();
  // Põe o foco dentro do conteúdo (e não na barra de endereço) e dá tempo de o NVDA carregar o documento.
  await page.mouse.click(600, 560);
  await sleep(8000);

  let offset = readFileSync(LOG, 'utf8').length;
  function spoken() {
    const text = readFileSync(LOG, 'utf8');
    const fresh = text.slice(offset);
    offset = text.length;
    const out = [];
    for (const m of fresh.matchAll(/^Speaking (\[.*)$/gm)) {
      const parts = [...m[1].matchAll(/'((?:[^'\\]|\\.)*)'|"((?:[^"\\]|\\.)*)"/g)].map((x) => x[1] ?? x[2])
        .filter((s) => !/^[a-z]{2}(_[A-Z]{2})?$/.test(s));
      if (parts.length) out.push(parts.join(' '));
    }
    return out;
  }

  // Só manda a tecla se a janela do navegador estiver mesmo em primeiro plano.
  function keys(sequence) {
    const script = `Add-Type -AssemblyName System.Windows.Forms; $w = New-Object -ComObject WScript.Shell; ` +
      `if (-not $w.AppActivate(${JSON.stringify(title.slice(0, 20))})) { exit 3 }; Start-Sleep -Milliseconds 250; ` +
      `[System.Windows.Forms.SendKeys]::SendWait(${JSON.stringify(sequence)})`;
    execFileSync('powershell', ['-NoProfile', '-Command', script]);
  }

  async function step(label, sequence, probe) {
    keys(sequence);
    await sleep(1800);
    const said = spoken();
    const state = probe ? await page.evaluate(probe) : undefined;
    console.log(`${label.padEnd(34)} NVDA: ${said.length ? said.join(' | ') : '(nada)'}${state !== undefined ? '   [página: ' + JSON.stringify(state) + ']' : ''}`);
  }

  console.log('ao carregar'.padEnd(34), 'NVDA:', spoken().join(' | ') || '(nada)');
  const value = (id) => `(() => { const e = document.getElementById('${id}'); return e.value ?? e.textContent; })()`;
  await step('Tab -> checkbox', '{TAB}');
  await step('  Espaço', ' ', `document.getElementById('agree').checked`);
  await step('Tab -> slider', '{TAB}');
  await step('  Seta direita', '{RIGHT}', value('volume'));
  await step('Tab -> select', '{TAB}');
  await step('  Seta abaixo', '{DOWN}', value('city'));
  await step('  Esc', '{ESC}');
  for (const [name, id] of [['texto sem input', 'name-custom'], ['texto <input>', 'name-native'], ['texto contenteditable', 'name-ce']]) {
    await step(`Tab -> ${name}`, '{TAB}');
    await step('  digitar "ab"', 'ab', value(id));
    await step('  Home', '{HOME}');
    await step('  Seta direita', '{RIGHT}');
    await step('  Seta direita', '{RIGHT}');
    await step('  Shift+Seta direita', '+{RIGHT}');
  }
} finally {
  if (browser) await browser.close();
  try { execFileSync(NVDA, ['-q'], { timeout: 15000 }); } catch { /* já saiu */ }
}
