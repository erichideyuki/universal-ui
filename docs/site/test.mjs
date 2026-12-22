// SPDX-License-Identifier: MPL-2.0
// Tests of the page in Chrome: what only a real browser shows (focus, typing, accessibility tree).
//
//   node docs/site/test.mjs [module.wasm]
//
// Uses the module next to the page unless another one is given, and Playwright from poc/web-integracao/tests.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { extname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const site = fileURLToPath(new URL('.', import.meta.url));
const { chromium } = createRequire(join(site, '../../poc/web-integracao/tests/package.json'))('@playwright/test');
const wasm = process.argv[2] ?? join(site, 'uui_docs.wasm');
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm' };
const server = createServer(async (request, answer) => {
  const name = new URL(request.url, 'http://x').pathname.slice(1) || 'index.html';
  try {
    const body = await readFile(name.endsWith('.wasm') ? wasm : join(site, name));
    answer.writeHead(200, { 'content-type': TYPES[extname(name)] ?? 'application/octet-stream' }).end(body);
  } catch {
    answer.writeHead(404).end();
  }
});
await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
const browser = await chromium.launch({ channel: 'chrome' });

/** Opens a page of the documentation and gives the tools to use one example of it. */
async function example(area, id, viewport = { width: 1280, height: 900 }) {
  const context = await browser.newContext({ viewport });
  const page = await context.newPage();
  page.on('pageerror', (e) => { throw e; });
  await page.goto('http://127.0.0.1:' + server.address().port + '/#' + area);
  const stage = page.locator('#' + id + ' .stage').first();
  await stage.scrollIntoViewIfNeeded();
  const line = (role, name) => stage.locator('.mirror [role=' + role + '][aria-label="' + name + '"]').first();
  await stage.locator('.mirror [role]').first().waitFor({ state: 'attached' });
  const frame = () => page.evaluate(() => new Promise((done) => requestAnimationFrame(() => requestAnimationFrame(done))));
  const click = async (role, name, options) => {
    const r = await line(role, name).boundingBox();
    await page.mouse.click(r.x + r.width / 2, r.y + r.height / 2, options);
    await frame();
  };
  const press = async (...keys) => {
    for (const key of keys) await page.keyboard.press(key);
    await frame();
  };
  const focused = () => stage.evaluate((el) => {
    const input = el.querySelector('textarea');
    const active = document.getElementById(input.getAttribute('aria-activedescendant'));
    return document.activeElement === input ? (active ? active.getAttribute('aria-label') : '') : null;
  });
  return { page, stage, line, frame, click, press, focused };
}

const tests = {
  async 'a space is typed once'() {
    const t = await example('text-and-selection', 'text_fields');
    await t.click('textbox', 'Name');
    await t.press('End', 'Space');
    await t.page.keyboard.type('a é b');
    await t.frame();
    assert.equal(await t.line('textbox', 'Name').textContent(), 'Ana Lima a é b');
  },
  async 'a space that opens a dialog does not go on to it'() {
    const t = await example('overlays', 'dialogs');
    await t.click('button', 'GNOME');
    await t.press('Escape', 'Space');
    assert.equal(await t.stage.locator('.mirror [role=dialog]').count(), 1);
  },
  async 'back from another window the focus is where it was'() {
    const t = await example('text-and-selection', 'text_fields');
    await t.click('textbox', 'E-mail');
    // what the browser sends when the window changes: the element stays the active one
    await t.stage.locator('textarea').evaluate((el) => ['blur', 'focus'].forEach((name) => el.dispatchEvent(new FocusEvent(name))));
    await t.frame();
    assert.equal(await t.focused(), 'E-mail');
  },
  async 'Tab in an open list stays in the example'() {
    const t = await example('text-and-selection', 'selects');
    await t.click('combobox', 'City');
    await t.press('Tab');
    assert.equal(await t.focused(), 'City');
    await t.press('Tab');
    assert.ok(await t.focused());
  },
  async 'Tab leaves the example with a message open'() {
    const t = await example('overlays', 'snackbars');
    const buttons = await t.stage.locator('.mirror [role=button]').count();
    await t.click('button', 'Delete message');
    for (let i = 0; i < buttons && (await t.focused()) !== null; i++) await t.press('Tab');
    assert.equal(await t.focused(), null);
    assert.equal(await t.stage.locator('.mirror [role=status]').count(), 1);
  },
  async 'a menu closes when the focus leaves the example'() {
    const t = await example('navigation', 'bars');
    await t.click('menuitem', 'File');
    assert.equal(await t.stage.locator('.mirror [role=menu]').count(), 1);
    await t.page.locator('main h1').first().click();
    await t.frame();
    assert.equal(await t.stage.locator('.mirror [role=menu]').count(), 0);
  },
  async 'the secondary button does not hold the scroll bar'() {
    const t = await example('lists', 'lists');
    const rows = () => t.line('listbox', 'Long list').locator('[role=option]').first().getAttribute('aria-label');
    const r = await t.line('listbox', 'Long list').boundingBox();
    const before = await rows();
    await t.page.mouse.click(r.x + r.width - 8, r.y + 24, { button: 'right' });
    await t.page.mouse.move(r.x + r.width - 8, r.y + 90);
    await t.frame();
    assert.equal(await rows(), before);
    await t.page.mouse.move(r.x + r.width - 8, r.y + 24);
    await t.page.mouse.down();
    await t.page.mouse.move(r.x + r.width - 8, r.y + 90);
    await t.frame();
    assert.notEqual(await rows(), before);
  },
  async 'values reach the accessibility tree'() {
    const t = await example('text-and-selection', 'selects');
    const nodes = async (p) => {
      const cdp = await p.context().newCDPSession(p);
      return (await cdp.send('Accessibility.getFullAXTree')).nodes;
    };
    const value = (list, role, name) => list.find((n) => n.role?.value === role && n.name?.value === name)?.value?.value;
    const chosen = await t.line('combobox', 'City').textContent();
    assert.ok(chosen);
    assert.equal(value(await nodes(t.page), 'combobox', 'City'), chosen);
    const s = await example('choices', 'sliders');
    assert.equal(value(await nodes(s.page), 'slider', 'Volume'), 40);
    const f = await example('text-and-selection', 'text_fields');
    assert.equal(value(await nodes(f.page), 'textbox', 'Name'), 'Ana Lima');
  },
  async 'activating a line of the mirror gives the keyboard'() {
    const t = await example('overlays', 'dialogs');
    await t.line('button', 'GNOME').evaluate((el) => el.click());
    await t.frame();
    assert.ok(await t.focused());
    await t.press('Escape');
    assert.equal(await t.stage.locator('.mirror [role=dialog]').count(), 0);
  },
  async 'an open expander closes from the mirror'() {
    const t = await example('surfaces', 'expanders');
    const general = t.line('button', 'General');
    assert.equal(await general.getAttribute('aria-expanded'), 'true');
    await general.evaluate((el) => el.click());
    await t.frame();
    assert.equal(await general.getAttribute('aria-expanded'), 'false');
  },
  async 'Tab enters an example that was not made yet'() {
    const t = await example('navigation', 'side_bars');
    // as if the example had not come near the screen
    await t.page.evaluate(() => { const s = open.find((s) => s.example.id === 'side_bars'); s.close(); });
    await t.page.locator('#bars summary').focus();
    await t.press('Tab');
    assert.ok(await t.focused());
  },
  async 'no page is wider than a narrow screen'() {
    for (const area of ['windows', 'overview', 'navigation', 'classic']) {
      const t = await example(area, 'main', { width: 390, height: 800 });
      assert.ok((await t.page.evaluate(() => document.documentElement.scrollWidth)) <= 390, area);
    }
  },
};

let failed = 0;
for (const [name, run] of Object.entries(tests)) {
  try {
    await run();
    console.log('ok   ' + name);
  } catch (e) {
    failed++;
    console.log('FAIL ' + name + '\n     ' + String(e.message).split('\n').slice(0, 8).join('\n     '));
  }
}
await browser.close();
server.close();
process.exitCode = failed ? 1 : 0;
