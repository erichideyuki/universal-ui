// SPDX-License-Identifier: MPL-2.0
// Tests of the page in Chrome: what only a real browser shows (focus, typing, accessibility tree).
//
//   node docs/site/test.mjs [module.wasm]
//   UUI_SHARD=2/4 node docs/site/test.mjs   one part in four, to run the parts at the same time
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
async function example(area, id, viewport = { width: 1280, height: 900 }, look = {}, deviceScaleFactor = 1, chrome = browser) {
  const context = await chrome.newContext(viewport ? { viewport, deviceScaleFactor } : { viewport });
  // only when there is none, so that a reload finds what the page saved
  await context.addInitScript((look) => localStorage.getItem('uui-look') || localStorage.setItem('uui-look', look), JSON.stringify(look));
  const page = await context.newPage();
  page.on('pageerror', (e) => { throw e; });
  await page.goto('http://127.0.0.1:' + server.address().port + '/#' + area);
  const stage = page.locator('#' + id + ' .stage').first();
  await stage.scrollIntoViewIfNeeded();
  const line = (role, name) => stage.locator('.mirror [role=' + role + '][aria-label="' + name + '"]').first();
  await stage.locator('.mirror [role]').first().waitFor({ state: 'attached' });
  // enough of them for a change of the page that waits for a frame to reach the engine, and then the mirror
  const frame = () => page.evaluate(async () => { for (let i = 0; i < 4 || open.some((s) => s.telling); i++) await new Promise(requestAnimationFrame); });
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

/** Height of the OK button of an example. Only what is near the screen is painted. */
async function button(t) {
  await t.stage.locator('canvas').scrollIntoViewIfNeeded();
  await t.frame();
  return Math.round((await t.line('button', 'OK').boundingBox()).height);
}

const tests = {
  async 'the canvas has the pixels of the display'() {
    for (const dpr of [1, 1.25, 1.5, 1.75, 2]) {
      // a scale of the whole browser, as the display gives it: Playwright's own is a drawing made larger afterwards
      const chrome = await chromium.launch({ channel: 'chrome', args: ['--window-size=1100,800', '--force-device-scale-factor=' + dpr] });
      const t = await example('windows', 'settings', null, { theme: 'xp-like' }, 1, chrome);
      assert.equal(await t.page.evaluate(() => devicePixelRatio), dpr);
      const canvas = t.stage.locator('canvas');
      const [width, height, css] = await canvas.evaluate((c) => [c.width, c.height, [c.getBoundingClientRect().width, c.getBoundingClientRect().height]]);
      assert.deepEqual([width, height], css.map((v) => Math.round(v * dpr)), 'at ' + dpr);
      // and the browser shows them as they are; what is above may still have been growing
      await canvas.evaluate((c) => c.scrollIntoView({ block: 'center' }));
      await t.frame();
      const shot = (await t.page.screenshot()).toString('base64');
      const wrong = await canvas.evaluate(async (c, shot) => {
        const image = await createImageBitmap(await (await fetch('data:image/png;base64,' + shot)).blob());
        const pen = new OffscreenCanvas(image.width, image.height).getContext('2d');
        pen.drawImage(image, 0, 0);
        const r = c.getBoundingClientRect();
        const [x, y] = [r.left, r.top].map((v) => Math.round(v * devicePixelRatio));
        // the last rows may be below the window
        const h = Math.min(c.height, image.height - y);
        const seen = pen.getImageData(x, y, c.width, h).data, own = c.getContext('2d').getImageData(0, 0, c.width, h).data;
        return own.filter((v, i) => Math.abs(v - seen[i]) > 2).length;
      }, shot);
      assert.equal(wrong, 0, 'at ' + dpr);
      await chrome.close();
    }
  },
  async 'a label is in the middle of its button in every theme and scale'() {
    const off = [];
    for (const dpr of [1, 1.25, 1.5, 1.75, 2]) {
      const t = await example('windows', 'settings', undefined, {}, dpr);
      for (const theme of await t.page.evaluate(() => catalogue.themes.map((t) => t.id))) {
        await t.page.selectOption('#theme', theme);
        await t.frame();
        const found = await t.stage.evaluate((el) => {
          const canvas = el.querySelector('canvas'), stage = open.find((s) => s.el === el);
          const node = JSON.parse(stage.lines).find((n) => n.name === 'OK');
          const [l, top, r, b] = node.rect, w = r - l, h = b - top, cut = Math.round(5 * stage.scale);
          const data = canvas.getContext('2d').getImageData(l, top, w, h).data;
          const light = (x, y) => { const i = (y * w + x) * 4; return data[i] * 0.3 + data[i + 1] * 0.6 + data[i + 2] * 0.1; };
          // the letters are what differs from the start of their row, which is only button
          const box = [w, h, 0, 0], from = Math.round(w / 5);
          for (let y = cut; y < h - cut; y++) for (let x = from; x < w - from; x++) if (Math.abs(light(x, y) - light(from, y)) > 70) {
            box[0] = Math.min(box[0], x); box[1] = Math.min(box[1], y); box[2] = Math.max(box[2], x + 1); box[3] = Math.max(box[3], y + 1);
          }
          return box[2] > box[0] && [(box[0] + box[2] - w) / 2, (box[1] + box[3] - h) / 2];
        });
        // The side bearings of the letters are not equal, so the width has more room.
        if (!(found && Math.abs(found[0]) <= 1.5 * dpr && Math.abs(found[1]) <= 1)) off.push(theme + ' at ' + dpr + ': ' + found);
      }
      await t.page.context().close();
    }
    assert.deepEqual(off, []);
  },
  async 'a token changes the examples, stays and goes back'() {
    const t = await example('tokens', 'settings', undefined, { theme: 'xp-like' });
    const row = (name) => t.page.getByRole('spinbutton', { name, exact: true });
    const ok = () => button(t);
    const before = await ok();
    await t.page.fill('#token-filter', 'size button');
    assert.ok(await row('uui.size.button').isVisible());
    assert.ok(!(await row('uui.size.row').isVisible()));
    await row('uui.size.button').fill('41');
    await t.frame();
    assert.equal(await ok(), 41);
    // another theme has its own values, and this one keeps the change
    await t.page.selectOption('#theme', 'w9x');
    await t.frame();
    assert.equal(await ok(), before);
    await t.page.selectOption('#theme', 'xp-like');
    await t.page.reload();
    await t.page.waitForFunction(() => open.length > 0);
    assert.equal(await ok(), 41);
    await t.page.check('#token-changed');
    await t.page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    await t.page.click('#token-copy');
    await t.page.getByText('Copied 1').waitFor();
    assert.equal((await t.page.evaluate(() => navigator.clipboard.readText())).replace(/\r/g, ''), '.stage {\n  --uui-size-button: 41px;\n}\n');
    await t.page.getByRole('button', { name: 'Reset uui.size.button', exact: true }).click();
    await t.frame();
    assert.equal(await ok(), before);
  },
  async 'a token of Material reaches the ones that point to it'() {
    const t = await example('tokens', 'settings', undefined, { theme: 'material' });
    const value = (name) => t.page.locator('.tokens input[aria-label="' + name + '"]').inputValue();
    await t.page.fill('#token-filter', 'md.sys.color.primary');
    await t.page.locator('.tokens input[aria-label="md.sys.color.primary"]').fill('#aa3300');
    await t.frame();
    assert.equal(await value('uui.color.accent'), '#aa3300');
    await t.page.click('#token-reset');
    await t.frame();
    assert.notEqual(await value('uui.color.accent'), '#aa3300');
  },
  async 'CSS variables customise the engine'() {
    const t = await example('tokens', 'settings', undefined, { theme: 'material' });
    const ok = () => button(t);
    const before = await ok();
    await t.page.fill('#sheet', ':root { --md-comp-button-small-container-height: 52px; } .stage { --uui-color-accent: rgb(200, 0, 0); --uui-size-button-pad: junk; }');
    assert.equal(await ok(), before);
    await t.page.check('#sheet-on');
    await t.frame();
    assert.equal(await ok(), 52);
    assert.equal(await t.page.locator('.tokens input[aria-label="uui.color.accent"]').inputValue(), '#c80000');
    // the panel wins over the style sheet
    await t.page.fill('#token-filter', 'md.comp.button.small.container.height');
    await t.page.getByRole('spinbutton', { name: 'md.comp.button.small.container.height', exact: true }).fill('45');
    await t.frame();
    assert.equal(await ok(), 45);
    await t.page.click('#token-reset');
    await t.page.uncheck('#sheet-on');
    await t.frame();
    assert.equal(await ok(), before);
  },
  async 'what is not a colour leaves the value of the theme'() {
    const t = await example('tokens', 'settings', undefined, { theme: 'material' });
    const accent = () => t.page.locator('.tokens input[aria-label="uui.color.accent"]').inputValue();
    const before = await accent();
    await t.page.check('#sheet-on');
    for (const [value, wanted] of [['blurple', before], ['#12345', before], ['var(--none)', before], ['black', '#000000'], ['white', '#ffffff'], ['rebeccapurple', '#663399']]) {
      await t.page.fill('#sheet', '.stage { --uui-color-accent: ' + value + '; }');
      await t.frame();
      assert.equal(await accent(), wanted, value);
    }
  },
  async 'the mirror keeps its elements while values change'() {
    const t = await example('text-and-selection', 'text_fields');
    await t.click('textbox', 'Name');
    const same = (text) => t.stage.evaluate((el, text) => {
      const now = Array.from(el.querySelectorAll('.mirror div')), before = el.before;
      el.before = now;
      return [now.length === before?.length && now.every((e, i) => e === before[i]), el.querySelector('.mirror [aria-label="Name"]').textContent === text];
    }, text);
    await same('');
    await t.press('End');
    await t.page.keyboard.type('xy');
    await t.frame();
    assert.deepEqual(await same('Ana Limaxy'), [true, true]);
    // a list that opens and closes leaves the lines the engine tells, in their order
    const s = await example('text-and-selection', 'selects');
    const lines = () => s.stage.evaluate((el) => {
      const told = JSON.parse(open.find((s) => s.el === el).lines);
      const shown = Array.from(el.querySelectorAll('.mirror div'));
      return told.length === shown.length && told.every((n, i) => (n.role || null) === shown[i].getAttribute('role') && (!n.role || n.role === 'heading' || n.name === shown[i].getAttribute('aria-label')));
    });
    for (const key of ['', 'Escape']) {
      if (key) await s.press(key);
      else await s.click('combobox', 'City');
      assert.ok(await lines(), key);
    }
  },
  async 'a narrow window goes from the list to the note and back'() {
    const t = await example('windows', 'window_notes', { width: 480, height: 800 });
    await t.click('button', 'Back');
    assert.equal(await t.line('listbox', 'Notes').count(), 1);
    await t.click('option', 'Budget');
    assert.equal(await t.line('listbox', 'Notes').count(), 0);
    assert.equal(await t.stage.locator('.mirror [role=heading]', { hasText: 'Budget' }).count(), 1);
  },
  async 'a theme that does not exist any more falls back'() {
    const t = await example('windows', 'settings', undefined, { theme: 'material-lite', frame: 'gone' });
    assert.deepEqual(await t.page.evaluate(() => [look.theme, look.frame]), ['material', '']);
  },
  async 'the inspector goes away and comes back'() {
    const t = await example('windows', 'window_editor');
    await t.click('button', 'Inspector');
    assert.equal(await t.line('textbox', 'Author').count(), 0);
    await t.click('button', 'Inspector');
    assert.equal(await t.line('textbox', 'Author').count(), 1);
  },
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
  async 'a ripple grows from its press, however long the example was still'() {
    const t = await example('buttons', 'buttons', undefined, { theme: 'material' });
    const r = await t.line('button', 'Outlined').boundingBox();
    await t.page.mouse.move(r.x + r.width / 2, r.y + r.height / 2);
    await t.page.waitForTimeout(1000);
    // the pixels of the button that are not as before the press, at each frame
    await t.stage.evaluate((el) => {
      const canvas = el.querySelector('canvas'), pen = canvas.getContext('2d', { willReadFrequently: true });
      const line = el.querySelector('.mirror [aria-label="Outlined"]').getBoundingClientRect(), at = canvas.getBoundingClientRect();
      const read = () => pen.getImageData(line.x - at.x, line.y - at.y, line.width, line.height).data;
      const before = read();
      window.covered = [];
      const look = () => {
        const now = read();
        let n = 0;
        for (let i = 0; i < now.length; i += 4) n += now[i] !== before[i] || now[i + 1] !== before[i + 1] || now[i + 2] !== before[i + 2];
        window.covered.push(n / (now.length / 4));
        if (window.covered.length < 60) requestAnimationFrame(look);
      };
      canvas.addEventListener('pointerdown', () => requestAnimationFrame(look), { once: true });
    });
    await t.page.mouse.down();
    await t.page.waitForFunction(() => window.covered.length >= 60);
    await t.page.mouse.up();
    const covered = await t.page.evaluate(() => window.covered);
    const steps = covered.filter((v, i) => i > 0 && v > covered[i - 1]).length;
    assert.ok(covered[59] > 0.6, 'covers ' + covered[59]);
    assert.ok(covered[0] < covered[59] / 2 && steps >= 3, 'grew in ' + steps + ' steps from ' + covered[0]);
  },
  async 'the inspector button is not pressed in a narrow window'() {
    const t = await example('windows', 'window_editor', { width: 480, height: 800 });
    assert.notEqual(await t.line('button', 'Inspector').getAttribute('aria-checked'), 'true');
    assert.equal(await t.line('textbox', 'Author').count(), 0);
    await t.click('button', 'Inspector');
    assert.equal(await t.line('textbox', 'Author').count(), 1);
  },
  async 'the menu of the example fits in it'() {
    for (const theme of ['material', 'w9x']) {
      const t = await example('overlays', 'menus', undefined, { theme });
      await t.click('button', 'File');
      const [menu, button] = [await t.stage.locator('.mirror [role=menu]').boundingBox(), await t.line('button', 'File').boundingBox()];
      const rows = await t.stage.locator('.mirror [role=menuitem]').evaluateAll((all) => all.reduce((h, e) => h + e.offsetHeight, 0));
      assert.ok(menu.y >= button.y + button.height - 1 && menu.height >= rows, theme);
    }
  },
  async 'every token says what it is for'() {
    const t = await example('tokens', 'settings', undefined, { theme: 'material' });
    const said = (name) => t.page.locator('.tokens .list div', { has: t.page.locator('code[title="' + name + '"]') }).locator('small').textContent();
    assert.equal(await said('uui.size.button'), 'Height of a button');
    assert.match(await said('md.sys.color.tertiary'), /^No component draws it/);
    assert.equal(await said('md.sys.color.primary'), '');
    const silent = await t.page.locator('.tokens .list div').evaluateAll((all) => all.map((e) => [e.querySelector('code').title, e.querySelector('small').textContent]).filter(([name, text]) => name.startsWith('uui.') && !text));
    assert.deepEqual(silent, []);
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
    for (const area of ['windows', 'overview', 'navigation', 'classic', 'tokens', 'macos']) {
      const t = await example(area, 'main', { width: 390, height: 800 });
      assert.ok((await t.page.evaluate(() => document.documentElement.scrollWidth)) <= 390, area);
    }
  },
};

let failed = 0;
const [shard, shards] = (process.env.UUI_SHARD ?? '1/1').split('/').map(Number);
assert.ok(shard >= 1 && shard <= shards, 'UUI_SHARD is part/parts');
for (const [name, run] of Object.entries(tests).filter((_, i) => i % shards === shard - 1)) {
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
