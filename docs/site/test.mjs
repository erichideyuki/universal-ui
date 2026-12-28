// SPDX-License-Identifier: MPL-2.0
// Tests of the page in Chrome: what only a real browser shows (focus, typing, accessibility tree).
//
//   node docs/site/test.mjs [module.wasm]
//   UUI_SHARD=2/4 node docs/site/test.mjs   one part in four, to run the parts at the same time
//   UUI_ONLY=caret node docs/site/test.mjs   the tests with this in their names
//   UUI_CLIPBOARD=0 node docs/site/test.mjs   without those that write in the clipboard, which is that of the machine
//
// Uses the module next to the page unless another one is given, and Playwright (npm ci in this folder).
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { extname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const site = fileURLToPath(new URL('.', import.meta.url));
const { chromium } = createRequire(import.meta.url)('@playwright/test');
// The elements that have a role without an attribute for it.
const NATIVE = { textbox: ['input[type=text]:not([role])', 'input[type=password]', 'textarea'], slider: 'input[type=range]' };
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
  // what they look at is where it ends; the tests of movement ask for it
  const reducedMotion = look.moves ? 'no-preference' : 'reduce';
  const context = await chrome.newContext(viewport ? { viewport, deviceScaleFactor, reducedMotion } : { viewport, reducedMotion });
  // only when there is none, so that a reload finds what the page saved
  await context.addInitScript((look) => localStorage.getItem('uui-look') || localStorage.setItem('uui-look', look), JSON.stringify(look));
  const page = await context.newPage();
  page.on('pageerror', (e) => { throw e; });
  await page.goto('http://127.0.0.1:' + server.address().port + '/#' + area);
  const stage = page.locator('#' + id + ' .stage').first();
  await stage.scrollIntoViewIfNeeded();
  // what a component says may have its value after its name
  const line = (role, name) => stage.locator([].concat(NATIVE[role] || '[role=' + role + ']').flatMap((el) => ['="' + name + '"', '^="' + name + ', "'].map((says) => '.mirror ' + el + '[aria-label' + says + ']')).join(', ')).first();
  await stage.locator('.mirror :is([role], input, textarea)').first().waitFor({ state: 'attached' });
  // enough of them for a change of the page that waits for a frame to reach the engine, and then the mirror
  const frame = () => page.evaluate(async () => { for (let i = 0; i < 4 || open.some((s) => s.telling || (s.seen && !s.lines)); i++) await new Promise(requestAnimationFrame); });
  const click = async (role, name, options) => {
    const r = await line(role, name).boundingBox();
    await page.mouse.click(r.x + r.width / 2, r.y + r.height / 2, options);
    await frame();
  };
  const press = async (...keys) => {
    for (const key of keys) await page.keyboard.press(key);
    await frame();
  };
  // the name of what has the focus, '' when it is the example as a whole, null when it is out of it
  const focused = () => stage.evaluate((el) => {
    const at = document.activeElement;
    if (!el.contains(at)) return null;
    const item = document.getElementById(at.getAttribute('aria-activedescendant'));
    return at === el ? '' : (item || at).getAttribute('aria-label') || (item || at).textContent;
  });
  const cdp = await context.newCDPSession(page);
  return { page, stage, line, frame, click, press, focused, cdp };
}

/** Height of the OK button of an example. Only what is near the screen is painted. */
async function button(t) {
  await t.stage.locator('canvas').scrollIntoViewIfNeeded();
  await t.frame();
  return Math.round((await t.line('button', 'OK').boundingBox()).height);
}

/** The examples above one are made meanwhile, and push it down: a drag has to wait until it stays where it is. */
async function steady(t) {
  await t.stage.evaluate(async (el) => {
    for (let still = 0, top; still < 20; await new Promise(requestAnimationFrame)) {
      el.scrollIntoView({ block: 'center' });
      const now = el.getBoundingClientRect().top;
      still = now === top ? still + 1 : 0;
      top = now;
    }
  });
  await t.frame();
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
  async 'a page tells that tokens were changed, and takes them back'() {
    const t = await example('tokens', 'settings', undefined, { theme: 'macos' });
    const told = () => t.page.locator('#changed').textContent(), back = t.page.locator('#changed-reset');
    const before = await button(t);
    assert.deepEqual([await told(), await back.isVisible()], ['', false]);
    await t.page.fill('#token-filter', 'size button');
    await t.page.getByRole('spinbutton', { name: 'uui.size.button', exact: true }).fill('50');
    await t.frame();
    assert.equal(await button(t), 50);
    assert.equal(await told(), '1 token of this theme changed by you');
    // on the other pages too, and only for that theme
    await t.page.evaluate(() => { location.hash = 'buttons'; });
    await t.frame();
    assert.ok(await back.isVisible());
    await t.page.selectOption('#theme', 'w9x');
    assert.deepEqual([await told(), await back.isVisible()], ['', false]);
    await t.page.selectOption('#theme', 'macos');
    await back.click();
    assert.deepEqual([await told(), await back.isVisible()], ['', false]);
    await t.page.evaluate(() => { location.hash = 'tokens'; });
    await t.frame();
    assert.equal(await button(t), before);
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
      const now = Array.from(el.querySelectorAll('.mirror *')), before = el.before;
      el.before = now;
      return [now.length === before?.length && now.every((e, i) => e === before[i]), el.querySelector('.mirror [aria-label="Name"]').value === text];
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
      const shown = Array.from(el.querySelectorAll('.mirror *')).filter((e) => e.line).map((e) => e.line.n);
      return told.length === shown.length && told.every((n, i) => n.node === shown[i].node && n.item === shown[i].item && n.name === shown[i].name);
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
    assert.equal(await t.line('textbox', 'Name').inputValue(), 'Ana Lima a é b');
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
    await t.line('textbox', 'E-mail').evaluate((el) => ['focusout', 'focusin'].forEach((name) => el.dispatchEvent(new FocusEvent(name, { bubbles: true }))));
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
    // its own buttons are on the way
    const names = [];
    for (let i = 0; i < buttons + 2 && names.at(-1) !== null; i++) {
      await t.press('Tab');
      names.push(await t.focused());
    }
    assert.ok(names.includes('Undo') && names.at(-1) === null, names.join());
    assert.equal(await t.stage.locator('.mirror [role=status], .mirror [role=alert]').count(), 1);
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
  'what scrolls is moved in the canvas as it would be painted': () => scrolled(0, ['--enable-gpu', '--ignore-gpu-blocklist']),
  'what scrolls is moved the same with the canvas in memory, at 125 %': () => scrolled(1, ['--disable-gpu', '--force-device-scale-factor=1.25']),
  'what scrolls is moved the same on a display that is not sRGB, at 150 %': () => scrolled(2, ['--enable-gpu', '--ignore-gpu-blocklist', '--force-color-profile=display-p3-d65', '--force-device-scale-factor=1.5']),
  async 'a canvas that lost its image is painted again'() {
    const chrome = await chromium.launch({ channel: 'chrome', args: ['--enable-gpu', '--ignore-gpu-blocklist'] });
    const t = await example('lists', 'lists', undefined, {}, 1, chrome);
    const image = () => t.stage.evaluate((el) => {
      const canvas = el.querySelector('canvas'), pen = new OffscreenCanvas(canvas.width, canvas.height).getContext('2d');
      pen.drawImage(canvas, 0, 0);
      return pen.getImageData(0, 0, canvas.width, canvas.height).data.join();
    });
    const before = await image();
    await t.stage.locator('canvas').evaluate((c) => { window.back = 0; c.addEventListener('contextrestored', () => { window.back++; }); });
    // it has no answer
    (await chrome.newBrowserCDPSession()).send('Browser.crashGpuProcess').catch(() => {});
    await t.page.waitForFunction(() => window.back > 0);
    await t.frame();
    assert.ok((await image()) === before);
    await chrome.close();
  },
  async 'a ripple grows from its press, however long the example was still'() {
    const t = await example('buttons', 'buttons', undefined, { theme: 'material', moves: true });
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
      el.addEventListener('pointerdown', () => requestAnimationFrame(look), { once: true });
    });
    await t.page.mouse.down();
    await t.page.waitForFunction(() => window.covered.length >= 60);
    await t.page.mouse.up();
    const covered = await t.page.evaluate(() => window.covered);
    const steps = covered.filter((v, i) => i > 0 && v > covered[i - 1]).length;
    assert.ok(covered[59] > 0.6, 'covers ' + covered[59]);
    assert.ok(covered[0] < covered[59] / 2 && steps >= 3, 'grew in ' + steps + ' steps from ' + covered[0]);
  },
  async 'the system and the picker say whether anything moves'() {
    const t = await example('status', 'progress', undefined, { theme: 'material', moves: true });
    // how many of the next pictures are not the one before
    const moves = async () => {
      await t.page.waitForTimeout(400); // what is busy never stops telling, so there is no frame to wait for
      return t.stage.evaluate(async (el) => {
        const canvas = el.querySelector('canvas'), pen = canvas.getContext('2d', { willReadFrequently: true });
        const read = () => pen.getImageData(0, 0, canvas.width, canvas.height).data.join();
        let before = read(), changed = 0;
        for (let i = 0; i < 12; i++) {
          await new Promise(requestAnimationFrame);
          const now = read();
          changed += now !== before;
          before = now;
        }
        return changed;
      });
    };
    assert.ok(await moves() > 2, 'it moves');
    // while the page is open
    await t.page.emulateMedia({ reducedMotion: 'reduce' });
    assert.equal(await moves(), 0, 'the system says no');
    await t.page.selectOption('#motion-of-all', 'on');
    assert.ok(await moves() > 2, 'the picker wins');
    await t.page.selectOption('#motion-of-all', 'off');
    await t.page.emulateMedia({ reducedMotion: 'no-preference' });
    assert.equal(await moves(), 0, 'also when it says no');
    // it holds in every theme, and the next time
    await t.page.selectOption('#theme', 'winui');
    assert.equal(await moves(), 0);
    await t.page.reload();
    await t.page.waitForFunction(() => open.length > 0 && open[0].id >= 0);
    assert.equal(await t.page.inputValue('#motion-of-all'), 'off');
    assert.equal(await moves(), 0);
    await t.page.selectOption('#motion-of-all', '');
    assert.ok(await moves() > 2, 'as the system again');
  },
  async 'every id of the page is of one element'() {
    const t = await example('motion', 'motion');
    const twice = await t.page.evaluate(() => [...document.querySelectorAll('[id]')].map((e) => e.id).filter((id, i, all) => all.indexOf(id) !== i));
    assert.deepEqual(twice, []);
  },
  async 'each sort of movement has its switch in the list of tokens'() {
    const t = await example('tokens', 'settings', undefined, { theme: 'material' });
    const row = (name) => t.page.getByRole('combobox', { name, exact: true });
    const sorts = await t.page.locator('.tokens select').evaluateAll((all) => all.map((e) => e.getAttribute('aria-label')));
    assert.equal(sorts.length, 12, sorts.join());
    await row('uui.motion.ripple').selectOption('off');
    await row('uui.motion').selectOption('on');
    await t.frame();
    assert.equal(await t.page.inputValue('#motion-of-all'), 'on', 'the picker is the same setting');
    const told = () => t.page.evaluate(() => tokensOf(open[0]).filter(([name, value]) => MOVES.test(name) && value !== 'auto').join(' '));
    assert.equal(await told(), 'uui.motion,on uui.motion.ripple,off');
    await t.page.selectOption('#theme', 'ios');
    await t.frame();
    assert.equal(await told(), 'uui.motion,on uui.motion.ripple,off', 'they are not of the theme');
    assert.equal(await row('uui.motion.ripple').inputValue(), 'off');
    await t.page.getByRole('button', { name: 'Reset uui.motion.ripple', exact: true }).click();
    await t.page.click('#token-reset');
    await t.frame();
    assert.deepEqual([await told(), await t.page.inputValue('#motion-of-all')], ['', '']);
  },
  async 'what closes is gone for a screen reader before it is for the eyes'() {
    const t = await example('overlays', 'dialogs', undefined, { theme: 'material', moves: true });
    const first = t.stage.locator('.mirror [role=button]').first();
    await first.focus();
    await t.press('Enter');
    await t.stage.locator('.mirror [role=dialog], .mirror [role=alertdialog]').first().waitFor({ state: 'attached' });
    await t.page.waitForTimeout(800);
    // in one go, so that no time passes between the key and the look
    const seen = await t.stage.evaluate(async (el) => {
      const stage = open.find((s) => s.el === el), canvas = el.querySelector('canvas'), pen = canvas.getContext('2d', { willReadFrequently: true });
      const read = () => pen.getImageData(0, 0, canvas.width, canvas.height).data.join();
      document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }));
      const told = el.querySelectorAll('.mirror [role=dialog], .mirror [role=alertdialog]').length;
      await new Promise(requestAnimationFrame);
      const going = read();
      await new Promise((done) => setTimeout(done, 1000));
      stage.describe();
      return { told, goes: read() !== going };
    });
    assert.deepEqual(seen, { told: 0, goes: true });
    assert.notEqual(await t.focused(), null, 'the focus is back in the example');
  },
  async 'the inspector button is not pressed in a narrow window'() {
    const t = await example('windows', 'window_editor', { width: 480, height: 800 });
    assert.notEqual(await t.line('button', 'Inspector').getAttribute('aria-pressed'), 'true');
    assert.equal(await t.line('textbox', 'Author').count(), 0);
    await t.click('button', 'Inspector');
    assert.equal(await t.line('textbox', 'Author').count(), 1);
  },
  async 'a menu is told before the focus goes into it'() {
    const t = await example('navigation', 'bars');
    await t.line('menuitem', 'File').focus();
    // all in one turn of the page, faster than any hand
    const at = await t.stage.evaluate((stage) => {
      const now = () => document.activeElement.getAttribute('aria-label') || document.activeElement.textContent;
      const press = (key) => { document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key, bubbles: true, cancelable: true })); return now(); };
      return [press('ArrowDown'), press('ArrowRight'), stage.contains(document.activeElement)];
    });
    assert.deepEqual(at, ['File', 'File', true]);
    await t.page.waitForFunction(() => document.activeElement.closest('[role=menu]'));
    await t.press('Escape');
    assert.equal(await t.focused(), 'Edit');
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
    assert.match(await said('md.sys.color.error-container'), /^No component draws it/);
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
    for (const area of ['windows', 'overview', 'navigation', 'classic', 'tokens', 'macos', 'data-grid']) {
      const t = await example(area, 'main', { width: 390, height: 800 });
      assert.ok((await t.page.evaluate(() => document.documentElement.scrollWidth)) <= 390, area);
    }
  },
  async 'a grid sorts and filters'() {
    const t = await example('data-grid', 'grid_sorting');
    await steady(t);
    const r = await t.stage.locator('.mirror [role=columnheader]', { hasText: 'Hours' }).boundingBox();
    await t.page.mouse.click(r.x + r.width / 2, r.y + r.height / 2);
    await t.frame();
    assert.deepEqual(await t.stage.locator('.mirror [aria-sort]').evaluateAll((all) => all.map((e) => e.textContent + ' ' + e.getAttribute('aria-sort'))), ['Hours ascending']);
    assert.equal(await t.stage.locator('.mirror [role=gridcell]').first().textContent(), 'Task 2');
    const f = await example('data-grid', 'grid_filter');
    await f.click('textbox', 'Filter Customer');
    await f.page.keyboard.type('joao');
    await f.page.waitForFunction(() => open.find((o) => o.example.id === 'grid_filter').last.textContent.startsWith('Value('));
    assert.equal(await f.page.evaluate(() => open.find((o) => o.example.id === 'grid_filter').last.textContent), 'Value(166663)');
  },
  async 'rows and cells of a grid are chosen'() {
    const t = await example('data-grid', 'grid_choosing');
    await steady(t);
    await t.frame();
    const rows = t.stage.locator('.mirror [role=grid]').first(), cells = t.stage.locator('.mirror [role=grid]').nth(1);
    assert.equal(await rows.getAttribute('aria-multiselectable'), 'true');
    const at = async (of) => { const r = await of.boundingBox(); return [r.x + r.width / 2, r.y + r.height / 2]; };
    await t.page.keyboard.down('Control');
    for (const n of [1, 11]) await t.page.mouse.click(...(await at(rows.locator('[role=gridcell]').nth(n))));
    await t.page.keyboard.up('Control');
    await t.frame();
    assert.equal(await rows.locator('[role=row][aria-selected=true]').count(), 2);
    const [from, to] = [await at(cells.locator('[role=gridcell]').nth(1)), await at(cells.locator('[role=gridcell]').nth(12))];
    await t.page.mouse.move(...from);
    await t.page.mouse.down();
    await t.page.mouse.move(...to, { steps: 4 });
    await t.page.mouse.up();
    await t.frame();
    assert.equal(await cells.locator('[role=gridcell][aria-selected=true]').count(), 6);
  },
  async 'a header is dragged to another place'() {
    const t = await example('data-grid', 'grid_columns');
    await steady(t);
    const names = () => t.stage.locator('.mirror [role=columnheader]').evaluateAll((all) => all.map((e) => e.textContent));
    const box = (name) => t.stage.locator('.mirror [role=columnheader]', { hasText: name }).boundingBox();
    assert.deepEqual(await names(), ['Product', 'Notes', 'Weight', 'Size']);
    const [from, to] = [await box('Weight'), await box('Product')];
    await t.page.mouse.move(from.x + 40, from.y + from.height / 2);
    await t.page.mouse.down();
    await t.page.mouse.move(to.x + 20, to.y + to.height / 2, { steps: 4 });
    await t.page.mouse.up();
    await t.frame();
    assert.deepEqual(await names(), ['Weight', 'Product', 'Notes', 'Size']);
    // and back with the keyboard, which is on it
    await t.press('Alt+Shift+ArrowRight');
    assert.deepEqual(await names(), ['Product', 'Weight', 'Notes', 'Size']);
  },
  async 'values of a column are chosen from its header'() {
    const t = await example('data-grid', 'grid_filter');
    await steady(t);
    const city = t.line('button', 'Values of City');
    assert.equal(await city.getAttribute('aria-haspopup'), 'dialog');
    await t.click('button', 'Values of City');
    await t.stage.locator('.mirror [role=option]', { hasText: '' }).nth(5).waitFor({ state: 'attached' });
    const options = () => t.stage.locator('.mirror [role=option]').evaluateAll((all) => all.map((e) => e.getAttribute('aria-label').replace(/, .*/, '') + ' ' + e.getAttribute('aria-checked')));
    assert.deepEqual(await options(), ['(Select all) true', 'Kyoto true', 'Lisbon true', 'Oslo true', 'Recife true', 'São Paulo true']);
    assert.equal(await city.getAttribute('aria-expanded'), 'true');
    // the field has the keyboard
    await t.page.keyboard.type('sao');
    await t.frame();
    assert.deepEqual(await options(), ['(Select all) true', 'São Paulo true']);
    await t.press('Enter');
    await t.page.waitForFunction(() => /^Value\(200,?\d+\)|^Value\(199,?\d+\)/.test(open.find((o) => o.example.id === 'grid_filter').last.textContent));
    assert.equal(await t.stage.locator('.mirror [role=dialog]').count(), 0);
  },
  async 'a header is dragged to group the rows of a grid'() {
    const t = await example('data-grid', 'grid_groups');
    await steady(t);
    const told = (text) => t.page.waitForFunction((text) => open.find((o) => o.example.id === 'grid_groups').mirror.textContent.includes(text), text);
    const rows = () => t.stage.locator('.mirror [role=treegrid] [role=row][aria-expanded]').evaluateAll((all) => all.map((e) => e.getAttribute('aria-level') + ' ' + e.getAttribute('aria-label')));
    await t.stage.locator('.mirror [role=treegrid]').waitFor({ state: 'attached' });
    assert.match((await rows())[0], /^1 City: Kyoto \([12]\d\d,\d{3}\), Total Sum: [\d,]+\.\d\d$/);
    const middle = async (of) => { const r = await of.boundingBox(); return [r.x + r.width / 2, r.y + r.height / 2]; };
    const from = await middle(t.stage.locator('.mirror [role=columnheader]', { hasText: 'Customer' })), strip = await middle(t.stage.locator('.mirror [role=toolbar]'));
    await t.page.mouse.move(...from);
    await t.page.mouse.down();
    await t.page.mouse.move(...strip, { steps: 5 });
    await t.page.mouse.up();
    await told('By City, Customer');
    // the first press of the keyboard on the strip gives it the focus of the page
    await t.line('button', 'City').evaluate((el) => el.focus());
    await t.frame();
    assert.equal(await t.page.evaluate(() => document.activeElement.getAttribute('aria-label')), 'City, ascending');
    await t.press('Delete');
    await told('By Customer');
    assert.match((await rows())[0], /^1 Customer: Ana Lima \(1\d\d,\d{3}\), Total Sum: /);
  },
  async 'every example is described by the rules of ARIA'() {
    const wrong = new Set();
    let seen = 0;
    const { page, cdp } = await example('overview', 'window');
    for (const area of await page.evaluate(() => Array.from(new Set(catalogue.examples.map((e) => slug(e.area)))))) {
      await page.evaluate((area) => { location.hash = area; }, area);
      await page.waitForFunction((area) => document.querySelector('nav [aria-current]')?.hash === '#' + area, area);
      for (let i = 0; i < (await page.evaluate(() => open.length)); i++) {
        const audit = async (when) => {
          // a busy progress never stops telling
          await page.evaluate(async () => { for (let i = 0; i < 4 || (i < 20 && open.some((s) => s.telling)); i++) await new Promise(requestAnimationFrame); });
          const where = await page.evaluate((i) => open[i].example.id, i) + when + ': ';
          for (const problem of await page.evaluate(audited, i)) wrong.add(where + problem);
          for (const n of (await cdp.send('Accessibility.getFullAXTree')).nodes) {
            const has = (name) => n.properties?.find((p) => p.name === name)?.value.value;
            if (!n.ignored && has('focusable') && n.role?.value !== 'RootWebArea' && !n.name?.value?.trim()) wrong.add(where + 'the browser finds no name in a ' + n.role?.value);
            if (!n.ignored && /unknown|^none$/i.test(n.role?.value ?? 'unknown')) wrong.add(where + 'the browser finds no role in ' + n.name?.value);
          }
          seen++;
        };
        await page.evaluate((i) => { open[i].el.scrollIntoView({ block: 'center' }); }, i);
        await page.waitForFunction((i) => open[i].nodes.size > 0, i);
        await audit('');
        // with something typed in every field, which may open a list or bring a button
        const fields = await page.evaluate((i) => Array.from(open[i].mirror.querySelectorAll('input:not([type=range]), textarea')).filter((e) => !e.disabled && !e.readOnly).map((e) => e.id), i);
        for (const id of fields) {
          await page.evaluate((id) => document.getElementById(id).focus(), id);
          await page.keyboard.type('a1');
          await audit(', typed in ' + (await page.evaluate((id) => document.getElementById(id)?.getAttribute('aria-label'), id)));
        }
        if (fields.length) {
          await page.evaluate(() => document.activeElement.blur());
          await audit(', after typing');
        }
        // and with everything that opens from it
        const doors = await page.evaluate((i) => Array.from(open[i].mirror.querySelectorAll('[aria-haspopup]:not(input)')).map((e) => e.id || (e.id = e.field.el.id + '-arrow')).concat(open[i].example.id === 'dialogs' || open[i].example.id === 'snackbars' ? [open[i].mirror.querySelector('[role=button]').id] : []), i);
        for (const id of doors) {
          const [name, opened] = await page.evaluate((id) => {
            const el = document.getElementById(id);
            if (!el) return [];
            el.click();
            return [el.getAttribute('aria-label'), !el.hasAttribute('aria-expanded') || el.ariaDisabled === 'true' || el.ariaExpanded === 'true'];
          }, id);
          if (name === undefined) continue;
          if (!opened) wrong.add(area + ': ' + name + ' does not open');
          await audit(', ' + name + ' open');
          await page.keyboard.press('Escape');
        }
      }
    }
    assert.ok(seen > 45, 'looked at ' + seen);
    assert.deepEqual(Array.from(wrong), []);
  },
  async 'the elements are over what is drawn, and are found there'() {
    for (const [area, id, zoom, direction] of [
      ['text-and-selection', 'text_fields', 0], ['windows', 'window_files', 0], ['windows', 'settings', 1.5],
      ['windows', 'window_files', 0, 'rtl'], ['windows', 'settings', 1.5, 'rtl'], ['right-to-left', 'hebrew', 1.25, ''],
    ]) {
      const t = await example(area, id, undefined, { theme: 'material', zoom, direction }, zoom ? 1.25 : 1);
      await t.stage.evaluate((el) => el.scrollIntoView());
      await t.frame();
      const off = await t.stage.evaluate((el) => {
        const stage = open.find((s) => s.el === el), at = stage.canvas.getBoundingClientRect(), off = [];
        for (const { n, el } of stage.nodes.values()) {
          const r = el.getBoundingClientRect(), wanted = n.rect.map((v, i) => v / devicePixelRatio + (i % 2 ? at.y : at.x));
          if ([r.left, r.top, r.right, r.bottom].some((v, i) => Math.abs(v - wanted[i]) > 0.6)) off.push(n.name + ' ' + [r.left, r.top, r.right, r.bottom] + ' for ' + wanted);
          const [x, y] = [(r.left + r.right) / 2, (r.top + r.bottom) / 2];
          if (y < 80 || y > innerHeight || !['button', 'textbox', 'checkbox', 'tab'].includes(n.role)) continue;
          const found = document.elementFromPoint(x, y);
          if (found !== el && !el.contains(found) && found.line?.n.role) off.push('at ' + n.name + ' is ' + found.outerHTML.slice(0, 80));
        }
        return off;
      });
      assert.deepEqual(off, [], id);
    }
  },
  async 'the direction of the examples is that of the page, or the chosen one'() {
    const t = await example('windows', 'window');
    const image = async () => { await t.frame(); return t.stage.locator('canvas').evaluate((c) => c.toDataURL()); };
    const ltr = await image();
    await t.page.selectOption('#direction', 'rtl');
    const rtl = await image();
    assert.notEqual(rtl, ltr);
    assert.equal(await t.stage.locator('.mirror').getAttribute('dir'), 'rtl');
    await t.page.selectOption('#direction', 'ltr');
    await t.page.evaluate(() => { document.documentElement.dir = 'rtl'; });
    assert.equal(await image(), ltr, 'what is chosen wins, and the letters are the same');
    assert.equal(await t.stage.locator('.mirror').getAttribute('dir'), null);
    await t.page.selectOption('#direction', '');
    assert.equal(await image(), rtl, 'as the page');
    assert.ok(await t.page.evaluate(() => document.documentElement.scrollWidth <= document.documentElement.clientWidth), 'nothing far away to scroll to');
    // and it is followed, with nothing else done
    for (const [dir, expected] of [['ltr', ltr], ['rtl', rtl]]) {
      await t.page.evaluate((dir) => { document.documentElement.dir = dir; }, dir);
      assert.equal(await image(), expected, 'the page went ' + dir);
      await t.page.evaluate((dir) => { document.documentElement.removeAttribute('dir'); document.body.dir = dir; }, dir);
      assert.equal(await image(), expected, 'its body went ' + dir);
      await t.page.evaluate(() => { document.body.removeAttribute('dir'); });
    }
    // the examples in Hebrew and Arabic have it by themselves, and their language
    const h = await example('right-to-left', 'hebrew');
    assert.deepEqual(await h.stage.locator('.mirror').evaluate((e) => [e.dir, e.lang]), ['rtl', 'he']);
  },
  async 'a reader hears the same from right to left'() {
    const all = [];
    for (const direction of ['ltr', 'rtl']) {
      const t = await example('windows', 'window_notes', undefined, { theme: 'w10', direction });
      const nodes = new Map((await t.cdp.send('Accessibility.getFullAXTree')).nodes.map((n) => [n.nodeId, n]));
      const said = (n) => (n.ignored || n.role.value === 'InlineTextBox' ? [] : [n.role.value + ' ' + n.name?.value + ' ' + n.value?.value]).concat(n.childIds.flatMap((id) => said(nodes.get(id))));
      all.push(said(Array.from(nodes.values()).find((n) => n.name?.value === 'Notes example')));
      assert.ok(all[0].length > 30, String(all[0].length));
    }
    assert.deepEqual(all[1], all[0]);
  },
  async 'the text of a field is under the drawn one in both directions'() {
    const long = { he: 'טקסט ארוך בעברית שלא נכנס כולו בשדה אחד, ויש בו עוד כמה מילים', en: 'A long text in English that does not fit in one field, with some more words' };
    for (const direction of ['ltr', 'rtl']) {
      const t = await example('text-and-selection', 'text_fields', undefined, { theme: 'material', direction });
      const field = t.line('textbox', 'Name');
      for (const value of ['שלום עולם', 'Hello world', '+972 3 555', long.he, long.en]) {
        await t.click('textbox', 'Name');
        await t.press('Control+a');
        await t.page.keyboard.insertText(value);
        await t.frame();
        const what = direction + ', ' + value;
        const wants = value === long.he || value === 'שלום עולם' ? 'rtl' : 'ltr';
        assert.equal(await field.evaluate((e) => getComputedStyle(e).direction), wants, what);
        for (const key of ['', 'Home', 'blur']) {
          if (key === 'blur') await field.evaluate((e) => e.blur());
          else if (key) await t.press(key);
          await t.frame();
          const shift = await shiftOf(t, field);
          assert.ok(Math.abs(shift) <= 3, what + ', ' + (key || 'typed') + ': ' + shift + ' pixels away');
        }
      }
    }
  },
  async 'the arrows go by the direction of the text'() {
    const t = await example('right-to-left', 'hebrew');
    await t.click('textbox', 'שם');
    const at = async (keys) => { await t.press(...keys); const { element, engine } = await caretOf(t); assert.deepEqual(element, engine); return engine; };
    assert.deepEqual(await at(['Home']), [0, 0]);
    assert.deepEqual(await at(['ArrowLeft', 'ArrowLeft']), [2, 2]);
    assert.deepEqual(await at(['Shift+ArrowLeft']), [2, 3]);
    assert.deepEqual(await at(['ArrowRight', 'ArrowRight']), [1, 1]);
    // a path in the same window goes from left to right
    await t.click('textbox', 'תיקייה');
    assert.deepEqual(await at(['Home', 'ArrowRight']), [1, 1]);
    await t.press('End');
    await t.page.keyboard.type('א');
    await t.frame();
    const { told, value } = await caretOf(t);
    assert.deepEqual([told, value], ['C:\\Users\\Noaא', 'C:\\Users\\Noaא']);
    const area = t.line('textbox', 'הערות');
    assert.deepEqual(await area.evaluate((e) => [e.dir, getComputedStyle(e).textAlign]), ['auto', 'right']);
  },
  async 'the arrow of a field is at its end from right to left too'() {
    const t = await example('text-and-selection', 'selects', undefined, { direction: 'rtl' });
    const [field, arrow] = [await t.stage.locator('.mirror input[role=combobox]').first().boundingBox(), await t.stage.locator('.mirror input[role=combobox] + [role=button], .mirror [role=button][aria-haspopup=listbox]').first().boundingBox()];
    assert.ok(Math.abs(arrow.x - field.x) < 1 && arrow.width < field.width / 2, JSON.stringify([field, arrow]));
    await t.page.mouse.click(arrow.x + arrow.width / 2, arrow.y + arrow.height / 2);
    await t.frame();
    assert.equal(await t.stage.locator('.mirror [role=listbox]').count(), 1);
  },
  async 'the caret and the selection of the element are those of the engine'() {
    const t = await example('text-and-selection', 'text_fields');
    await t.click('textbox', 'Name');
    const both = () => caretOf(t);
    for (const [key, wanted] of [
      ['Home', [0, 0]], ['ArrowRight', [1, 1]], ['ArrowRight', [2, 2]], ['Shift+ArrowRight', [2, 3]], ['Shift+ArrowRight', [2, 4]], ['ArrowLeft', [2, 2]],
      ['Control+ArrowRight', [4, 4]], ['Shift+End', [4, 8]], ['End', [8, 8]], ['Shift+Home', [8, 0]], ['ArrowRight', [8, 8]], ['Control+Shift+ArrowLeft', [8, 4]], ['ArrowUp', [8, 4]], ['Control+a', [0, 8]], ['End', [8, 8]],
    ]) {
      await t.page.keyboard.press(key);
      // with no frame between: a screen reader looks as soon as the key is up
      const { element, engine, value } = await both();
      assert.deepEqual([element, engine, value], [wanted, wanted, 'Ana Lima'], key);
    }
    await t.page.keyboard.type(' é😀!');
    await t.press('ArrowLeft', 'ArrowLeft');
    assert.deepEqual(await both(), { element: [10, 10], engine: [10, 10], value: 'Ana Lima é😀!', told: 'Ana Lima é😀!' });
    await t.press('Shift+ArrowRight', 'Backspace');
    assert.deepEqual(await both(), { element: [10, 10], engine: [10, 10], value: 'Ana Lima é!', told: 'Ana Lima é!' });
    // the pointer: a drag over the drawing
    const r = await t.line('textbox', 'Name').boundingBox();
    await t.page.mouse.move(r.x + r.width / 2, r.y + r.height * 0.7);
    await t.page.mouse.down();
    await t.page.mouse.move(r.x + 1, r.y + r.height * 0.7);
    await t.page.mouse.up();
    await t.frame();
    const drag = await both();
    assert.deepEqual(drag.element, drag.engine);
    assert.ok(drag.engine[0] > 3 && drag.engine[1] === 0, String(drag.engine));
  },
  async 'a selection made in the element goes to the engine'() {
    const t = await example('text-and-selection', 'text_fields');
    await t.line('textbox', 'Name').evaluate((el) => { el.focus(); el.setSelectionRange(1, 3, 'backward'); });
    await t.frame();
    assert.deepEqual((await caretOf(t)).engine, [3, 1]);
    await t.page.keyboard.type('X');
    assert.equal((await caretOf(t)).told, 'AX Lima');
  },
  async 'lines of a text area break where they are drawn'() {
    for (const [look, dpr] of [[{ theme: 'xp-like' }, 1], [{ theme: 'material', zoom: 1.25 }, 1.5], [{ theme: 'w9x' }, 1]]) {
      const t = await example('text-and-selection', 'text_areas', undefined, look, dpr);
      await t.click('textbox', 'Notes');
      await t.press('Control+Home');
      await t.press('Control+Home', 'ArrowDown');
      const all = await caretOf(t);
      assert.deepEqual(all.element, all.engine);
      for (const key of ['ArrowDown', 'End', 'Shift+ArrowUp', 'ArrowUp', 'Enter']) {
        await t.page.keyboard.press(key);
        const now = await caretOf(t);
        assert.deepEqual([now.element, now.value], [now.engine, now.told], key);
      }
      await t.page.keyboard.type('several words that have to go on to the next line of the field, and then some more of them until it has broken more than once, wherever it is that the theme breaks it');
      await t.frame();
      // the lines of the browser, from its accessibility tree, and those of the engine
      const shown = await linesOf(t);
      assert.ok(shown.engine.length >= 4, String(shown.engine));
      assert.deepEqual(shown.element, shown.engine, look.theme);
      await t.page.context().close();
    }
  },
  async 'an input method writes in the field'() {
    const t = await example('text-and-selection', 'text_fields');
    await t.click('textbox', 'Name');
    await t.press('End');
    const compose = (text) => t.cdp.send('Input.imeSetComposition', { text, selectionStart: text.length, selectionEnd: text.length });
    for (const text of ['に', 'にほ', 'にほん', '日本']) {
      await compose(text);
      assert.equal((await caretOf(t)).told, 'Ana Lima' + text);
    }
    await t.cdp.send('Input.insertText', { text: '日本' });
    await t.frame();
    assert.deepEqual(await caretOf(t), { element: [10, 10], engine: [10, 10], value: 'Ana Lima日本', told: 'Ana Lima日本' });
    // given up
    await compose('x');
    await compose('');
    await t.frame();
    assert.equal((await caretOf(t)).told, 'Ana Lima日本');
  },
  async 'paste, correction and undo'() {
    const t = await example('text-and-selection', 'text_fields');
    await t.page.context().grantPermissions(['clipboard-read', 'clipboard-write']);
    await t.click('textbox', 'Name');
    await t.press('Home', 'Control+Shift+ArrowRight', 'Control+c', 'End', 'Control+v');
    const text = async () => { const now = await caretOf(t); assert.equal(now.value, now.told); assert.deepEqual(now.element, now.engine); return now.told; };
    assert.equal(await text(), 'Ana LimaAna ');
    await t.press('Backspace', 'Backspace');
    assert.equal(await text(), 'Ana LimaAn');
    // the browser undoes what the engine did too
    for (let i = 0; i < 6 && (await text()) !== 'Ana Lima'; i++) await t.press('Control+z');
    assert.equal(await text(), 'Ana Lima');
    await t.press('Control+y');
    assert.notEqual(await text(), 'Ana Lima');
    for (let i = 0; i < 6 && (await text()) !== 'Ana Lima'; i++) await t.press('Control+z');
    // a spell checker, dictation or a screen reader changes the middle
    await t.line('textbox', 'Name').evaluate((el) => { el.setRangeText('Maria', 0, 3, 'end'); el.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'insertReplacementText' })); });
    await t.frame();
    assert.equal(await text(), 'Maria Lima');
    assert.deepEqual((await caretOf(t)).engine, [5, 5]);
  },
  async 'a number is deleted and undone by the browser'() {
    const t = await example('windows', 'settings');
    const copies = t.stage.locator('.mirror [role=spinbutton][aria-label="Copies"]');
    await copies.evaluate((el) => { el.focus(); el.setSelectionRange(9, 9); });
    await t.frame();
    const before = await copies.inputValue();
    await t.page.keyboard.type('5');
    assert.equal(await copies.inputValue(), before + '5');
    for (let i = 0; i < 3 && (await copies.inputValue()) !== before; i++) await t.press('Control+z');
    assert.deepEqual([(await caretOf(t)).value, (await caretOf(t)).told], [before, before]);
    // Backspace of a keyboard on the screen: there is only the input event
    await copies.evaluate((el) => { el.setRangeText('', el.value.length - 1, el.value.length, 'end'); el.dispatchEvent(new InputEvent('input', { bubbles: true, inputType: 'deleteContentBackward' })); });
    await t.frame();
    assert.deepEqual([(await caretOf(t)).value, (await caretOf(t)).told ?? ''], [before.slice(0, -1), before.slice(0, -1)]);
  },
  async 'the arrow of a field opens and closes it'() {
    for (const theme of ['xp-like', 'material', 'macos']) {
      for (const [area, id, name, inside] of [['text-and-selection', 'dates', 'Due date', 'grid'], ['text-and-selection', 'selects', 'City, with typing', 'listbox']]) {
        const t = await example(area, id, undefined, { theme });
        const input = t.stage.locator('.mirror input[aria-label="' + name + '"]'), arrow = t.stage.locator('.mirror [role=button][aria-haspopup][aria-label="' + name + '"]');
        const state = async () => { await t.frame(); return [await input.getAttribute('aria-expanded'), await arrow.getAttribute('aria-expanded')]; };
        assert.equal(await arrow.getAttribute('tabindex'), '-1');
        // pressing the field is to write in it
        await input.evaluate((el) => el.click());
        assert.deepEqual(await state(), ['false', 'false'], name);
        assert.ok(await input.evaluate((el) => el === document.activeElement));
        // a screen reader may give it the focus before it activates it
        for (const wanted of ['true', 'false', 'true']) {
          await arrow.evaluate((el) => { el.focus(); el.click(); });
          assert.deepEqual(await state(), [wanted, wanted], theme + ' ' + name);
        }
        const opened = await input.evaluate((el) => { const popup = document.getElementById(el.getAttribute('aria-controls')); return [popup.getAttribute('role'), popup.matches('[role=grid], [role=listbox]') || Boolean(popup.querySelector('[role=grid]'))]; });
        assert.deepEqual(opened, [await input.getAttribute('aria-haspopup'), true]);
        assert.equal(await t.page.evaluate(() => document.activeElement.getAttribute('role')), inside === 'grid' ? 'grid' : 'combobox');
        await t.press('Escape');
        assert.deepEqual(await state(), ['false', 'false']);
        assert.ok(await input.evaluate((el) => el === document.activeElement));
        // it is where it is drawn: a tap at its middle does the same
        const r = await arrow.boundingBox();
        await t.page.mouse.click(r.x + r.width / 2, r.y + r.height / 2);
        assert.deepEqual(await state(), ['true', 'true'], theme + ' ' + name + ' by the pointer');
        await t.page.context().close();
      }
    }
  },
  async 'the calendar of a date field is in a dialog'() {
    const t = await example('text-and-selection', 'dates');
    await t.line('combobox', 'Due date').focus();
    await t.press('Alt+ArrowDown');
    const dialog = t.stage.locator('.mirror [role=dialog]');
    assert.ok(await dialog.getAttribute('aria-label'));
    assert.deepEqual([await dialog.locator('[role=grid]').count(), await dialog.locator('[role=button]').count()], [1, 2]);
    assert.ok(await dialog.evaluate((el) => el.contains(document.activeElement)));
    // the same place in another month is another element, or a screen reader is not told of the change
    const first = () => dialog.locator('[role=grid]').getAttribute('aria-activedescendant').then((id) => t.page.locator('#' + id).elementHandle());
    const before = await first();
    await t.press('PageDown');
    const now = await first();
    assert.ok(await before.evaluate((a, b) => a !== b && !a.isConnected, now));
    await t.press('PageUp');
    await t.press('ArrowRight', 'Enter');
    assert.equal(await dialog.count(), 0);
    assert.equal(await t.focused(), 'Due date');
    assert.match(await t.line('combobox', 'Due date').inputValue(), /25/);
  },
  async 'the button of a search field is not in a list'() {
    const t = await example('text-and-selection', 'text_fields');
    const search = t.stage.locator('.mirror [role=searchbox]').first();
    await search.focus();
    await t.page.keyboard.type('a');
    await t.frame();
    const box = search.locator('xpath=following-sibling::*[1]');
    assert.deepEqual([await box.getAttribute('role'), await box.locator('[role=button]').count(), await search.getAttribute('aria-controls')], [null, 1, null]);
    await box.locator('[role=button]').evaluate((el) => el.click());
    await t.frame();
    assert.equal(await search.inputValue(), '');
  },
  async 'a password stays secret'() {
    const t = await example('text-and-selection', 'text_fields');
    await t.click('textbox', 'Password');
    await t.press('End');
    await t.page.keyboard.type('Z1');
    await t.press('ArrowLeft', 'Backspace');
    const now = await caretOf(t);
    assert.deepEqual([now.value, now.element, now.engine], ['•'.repeat(7), [6, 6], [6, 6]]);
    assert.ok(!(await t.stage.innerHTML()).includes('secret'));
    const node = (await t.cdp.send('Accessibility.getFullAXTree')).nodes.find((n) => n.name?.value === 'Password' && n.role.value === 'textbox');
    assert.match(node.value.value, /^•+$/);
  },
  async 'a combo box says what is chosen in its list'() {
    const t = await example('text-and-selection', 'selects');
    await t.click('combobox', 'City, with typing');
    await t.page.keyboard.type('sa');
    await t.press('ArrowDown');
    const input = t.stage.locator('.mirror input[role=combobox]');
    const said = () => input.evaluate((el) => {
      const list = document.getElementById(el.getAttribute('aria-controls')), option = document.getElementById(el.getAttribute('aria-activedescendant'));
      return [el === document.activeElement, el.getAttribute('aria-expanded'), list?.getAttribute('role'), option?.getAttribute('aria-label'), list?.contains(option)];
    });
    assert.deepEqual(await said(), [true, 'true', 'listbox', 'Salvador', true]);
    await t.press('Enter');
    assert.equal(await input.inputValue(), 'Salvador');
    assert.deepEqual(await said(), [true, 'false', undefined, undefined, undefined]);
    // the one without typing: the focus stays on it too
    await t.click('combobox', 'City');
    await t.press('ArrowDown');
    assert.equal(await t.page.evaluate(() => document.activeElement.getAttribute('role')), 'combobox');
    assert.equal(await t.focused(), 'Fortaleza');
  },
  async 'a table has rows, cells and an order'() {
    const t = await example('lists', 'tables');
    const tree = async () => {
      const nodes = (await t.cdp.send('Accessibility.getFullAXTree')).nodes, by = new Map(nodes.map((n) => [n.nodeId, n]));
      const under = (n, role) => n.childIds.map((id) => by.get(id)).flatMap((c) => (c.role?.value === role ? [c] : under(c, role)));
      const grid = nodes.find((n) => n.role?.value === 'grid' && n.name.value === 'Files');
      return under(grid, 'row').map((r) => under(r, 'columnheader').concat(under(r, 'gridcell')).map((c) => c.name.value));
    };
    const before = await tree();
    assert.deepEqual([before.length, before[0], before[1]], [6, ['Name', 'Type', 'Size'], ['Budget', 'Spreadsheet', '48 KB']]);
    const header = t.stage.locator('.mirror [role=columnheader]', { hasText: 'Name' });
    for (const [order, first] of [['ascending', 'Budget'], ['descending', 'Report']]) {
      await header.evaluate((el) => el.click());
      await t.frame();
      assert.equal(await header.getAttribute('aria-sort'), order);
      assert.equal((await tree())[1][0], first);
    }
    await t.click('row', 'Notes');
    await t.press('ArrowDown');
    assert.match(await t.focused(), /^Holiday/);
    assert.equal(await t.page.evaluate(() => document.activeElement.getAttribute('role')), 'grid');
  },
  async 'a dialog keeps the rest away and gives the focus back'() {
    const t = await example('overlays', 'dialogs');
    await t.line('button', 'KDE').focus();
    await t.press('Enter');
    const dialog = t.stage.locator('.mirror [role=dialog]');
    // the page around the example stays in use
    assert.equal(await dialog.getAttribute('aria-modal'), null);
    assert.equal(await dialog.evaluate((el) => document.getElementById(el.getAttribute('aria-describedby')).textContent), 'The document was changed since it was last saved.');
    assert.ok(await dialog.evaluate((el) => el.contains(document.activeElement)));
    assert.equal(await t.stage.locator('.mirror > :not([role=dialog]):not([aria-hidden=true])').count(), 0);
    await t.press('Escape');
    assert.equal(await t.focused(), 'KDE');
    assert.equal(await t.stage.locator('.mirror [aria-hidden]').count(), 0);
  },
  async 'what is next to a field is hidden with it behind a dialog'() {
    const t = await example('text-and-selection', 'text_fields');
    // no example has a dialog over such fields: one is told here as the engine tells it
    const seen = (lines) => t.stage.evaluate((el, lines) => {
      const stage = open.find((s) => s.el === el);
      stage.mirrorLines(lines.concat(JSON.parse(stage.lines)).concat(lines.length ? [{ node: 9999, depth: 0, rect: [0, 0, 9, 9], role: 'dialog', name: 'Sure?', modal: true }] : []));
      stage.cover();
      const all = Array.from(stage.mirror.children);
      return [all.filter((e) => e.localName === 'span').length, all.filter((e) => /-items$/.test(e.id)).length, all.filter((e) => e.field).length, all.filter((e) => !e.ariaHidden).length, all.length];
    }, lines);
    const [r, field] = [[0, 0, 90, 20], { depth: 0, rect: [0, 0, 90, 20], text: [2, 2, 14] }];
    const more = [
      { ...field, node: 9001, role: 'textbox', name: 'Tags', value: '' }, { node: 9001, item: 0, depth: 1, rect: r, role: 'option', name: 'One' },
      { ...field, node: 9002, role: 'combobox', name: 'Day', value: '', expanded: false, popup: 'dialog' },
    ];
    const [notes, boxes, arrows, shown] = await seen(more);
    assert.ok(notes > 0 && boxes === 1 && arrows === 1, [notes, boxes, arrows].join());
    assert.equal(shown, 1);
    const [, , , left, all] = await seen([]);
    assert.equal(left, all);
  },
  async 'Tab enters an open dialog at its ends'() {
    const t = await example('overlays', 'dialogs');
    await t.line('button', 'KDE').focus();
    await t.press('Enter');
    const stops = await t.stage.evaluate((el) => open.find((s) => s.el === el).stops.filter((n) => !n.behind).map((n) => n.n.name));
    assert.ok(stops.length > 1);
    await t.page.evaluate(() => document.activeElement.blur());
    const before = t.stage.locator('xpath=ancestor::section');
    await before.evaluate((el) => { el.tabIndex = -1; el.focus(); });
    await t.press('Tab');
    assert.equal(await t.focused(), stops[0]);
    await t.stage.locator('xpath=following-sibling::details/summary').focus();
    await t.press('Shift+Tab');
    assert.equal(await t.focused(), stops.at(-1));
  },
  async 'the page of a tab is of its tab'() {
    const t = await example('navigation', 'tabs');
    const panels = await t.stage.locator('.mirror [role=tabpanel]').evaluateAll((all) => all.map((e) => {
      const tab = document.getElementById(e.getAttribute('aria-labelledby'));
      return [tab?.getAttribute('role'), tab?.ariaSelected, tab?.getAttribute('aria-controls') === e.id];
    }));
    assert.ok(panels.length > 0);
    for (const panel of panels) assert.deepEqual(panel, ['tab', 'true', true]);
  },
  async 'examples away from the screen are described too'() {
    const t = await example('overview', 'window');
    await t.page.waitForFunction(() => open.every((s) => s.nodes.size > 0 && !s.old));
    assert.ok(await t.page.evaluate(() => open.some((s) => !s.seen)));
    // and take a new look
    const last = () => t.page.evaluate(() => { const s = open.at(-1); return [s.seen, JSON.parse(s.lines).find((n) => n.role === 'button').rect[2]]; });
    const [, before] = await last();
    await t.page.selectOption('#zoom', '1.5');
    await t.page.waitForFunction(() => open.every((s) => !s.old));
    const [seen, now] = await last();
    assert.ok(!seen && now > before * 1.3, before + ' to ' + now);
  },
  async 'a message is told once'() {
    const t = await example('overlays', 'snackbars');
    await t.page.evaluate(() => {
      window.told = [];
      const watch = (el) => new MutationObserver((all) => all.forEach((m) => m.addedNodes.forEach((n) => window.told.push(n.textContent)))).observe(el, { childList: true });
      ['polite', 'assertive'].forEach((id) => watch(document.getElementById(id)));
    });
    assert.deepEqual(await t.page.evaluate(() => window.told), []);
    await t.click('button', 'Delete message');
    await t.press('Tab');
    const told = await t.page.evaluate(() => window.told), alerts = await t.stage.locator('.mirror [role=alert]').count();
    assert.equal(told.length + alerts, 1, String(told));
  },
  async 'a screen reader changes a slider'() {
    const t = await example('choices', 'sliders');
    const slider = t.line('slider', 'Volume');
    await slider.evaluate((el) => { el.value = 55; el.dispatchEvent(new Event('input', { bubbles: true })); });
    await t.frame();
    assert.equal(await t.stage.evaluate((el) => JSON.parse(open.find((s) => s.el === el).lines).find((n) => n.role === 'slider').range[0]), 55);
    await slider.focus();
    await t.press('ArrowRight');
    assert.equal(await slider.inputValue(), '56');
  },
  async 'one step of the element moves a slider with a larger step'() {
    const t = await example('choices', 'sliders');
    const slider = t.line('slider', 'Volume');
    // no example has one: the engine takes only the tens here, and its own step goes on being one
    await t.page.evaluate(() => { const real = ex; ex = { ...real, uui_do: (id, line, action, value) => real.uui_do(id, line, action, action === 4 ? Math.round(value / 10) * 10 : value) }; });
    for (const [by, wanted] of [[1, '41'], [-1, '40'], [20, '60'], [-1, '59']]) {
      await slider.evaluate((el, by) => { el.value = Number(el.value) + by; el.dispatchEvent(new Event('input', { bubbles: true })); }, by);
      await t.frame();
      assert.equal(await slider.inputValue(), wanted);
    }
  },
  async 'Tab goes in and out at both ends'() {
    const t = await example('choices', 'check_boxes');
    const boxes = await t.stage.locator('.mirror [role=checkbox]').count();
    await t.stage.locator('xpath=following-sibling::details/summary').focus();
    for (let i = boxes; i > 0; i--) {
      await t.press('Shift+Tab');
      assert.equal(await t.focused(), await t.stage.locator('.mirror [role=checkbox]').nth(i - 1).getAttribute('aria-label'));
    }
    await t.press('Shift+Tab');
    assert.equal(await t.focused(), null);
    await t.press('Tab');
    assert.equal(await t.focused(), 'All folders');
    for (let i = 0; i < boxes; i++) await t.press('Tab');
    assert.equal(await t.focused(), null);
    assert.equal(await t.page.evaluate(() => document.activeElement.tagName), 'SUMMARY');
  },
  async 'a screen reader puts the focus where it reads'() {
    const t = await example('navigation', 'bars');
    await t.line('button', 'Save').focus();
    await t.frame();
    assert.equal(await t.focused(), 'Save');
    await t.press('ArrowRight');
    assert.equal(await t.focused(), 'Undo');
    await t.line('menuitem', 'Edit').evaluate((el) => el.click());
    await t.frame();
    assert.equal(await t.line('menuitem', 'Edit').getAttribute('aria-expanded'), 'true');
    assert.ok(await t.page.evaluate(() => document.activeElement.closest('[role=menu]')));
  },
  async 'a finger in a field leaves the keyboard to the browser'() {
    const context = await browser.newContext({ viewport: { width: 390, height: 800 }, hasTouch: true, isMobile: true, deviceScaleFactor: 2 });
    const page = await context.newPage();
    await page.goto('http://127.0.0.1:' + server.address().port + '/#text-and-selection');
    const input = page.locator('.mirror input[aria-label="E-mail"]').first();
    await input.waitFor({ state: 'attached' });
    await input.scrollIntoViewIfNeeded();
    const r = await input.boundingBox();
    await page.touchscreen.tap(r.x + r.width / 2, r.y + r.height / 2);
    await page.keyboard.type('a@b');
    assert.equal(await input.inputValue(), 'a@b');
    assert.ok(await input.evaluate((el) => document.activeElement === el && el.line.n.focused));
    const box = page.locator('.mirror input[aria-label="Name"]').first();
    await box.focus();
    assert.ok(await box.evaluate((el) => el.line.n.focused));
    await context.close();
  },
};

/** Scrolls, one third of the themes in each example, and compares the canvas with a fresh paint. */
async function scrolled(part, args) {
  const chrome = await chromium.launch({ channel: 'chrome', args: ['--window-size=1100,800', ...args] });
  for (const [i, [area, id, name]] of [['lists', 'lists', 'Long list'], ['windows', 'window_notes', 'Notes'], ['windows', 'window_files']].entries()) {
    const t = await example(area, id, null, { moves: true }, 1, chrome);
    let moves = 0;
    for (const theme of (await t.page.evaluate(() => catalogue.themes.map((t) => t.id))).filter((_, n) => n % 3 === (part + i) % 3)) {
      await t.page.selectOption('#theme', theme);
      await t.frame();
      const [moved, wrong] = await t.stage.evaluate(async (el, name) => {
        const canvas = el.querySelector('canvas'), stage = open.find((s) => s.el === el), frame = () => new Promise(requestAnimationFrame);
        // a window with less room than its content
        if (stage.example.desktop) { const [w] = stage.size(); stage.size = () => [w, Math.round(300 * stage.scale)]; stage.fit(); }
        stage.canvas.scrollIntoView({ block: 'center' });
        while (!stage.lines) await frame();
        const put = CanvasRenderingContext2D.prototype.drawImage;
        let moved = 0;
        CanvasRenderingContext2D.prototype.drawImage = function (...a) { moved += this.canvas === canvas; return put.apply(this, a); };
        const line = JSON.parse(stage.lines).find((n) => n.name === name), r = line ? line.rect : [0, 0, canvas.width, canvas.height];
        // read through another canvas: one that is read is taken out of the card
        const pen = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
        const read = () => { pen.canvas.width = canvas.width; pen.canvas.height = canvas.height; put.call(pen, canvas, 0, 0); return pen.getImageData(0, 0, canvas.width, canvas.height).data; };
        let seed = 7, wrong = 0;
        const below = (n) => { seed = (Math.imul(seed, 1103515245) + 12345) >>> 0; return (seed >>> 8) % n; };
        for (let round = 0; round < 2; round++) {
          for (let i = 0; i < 12; i++) {
            const x = r[0] + Math.round((r[2] - r[0]) * (30 + below(40)) / 100), y = r[1] + Math.round((r[3] - r[1]) * (40 + below(40)) / 100);
            send(stage, 'uui_wheel', x, y, below(4) ? below(90) - 20 : -below(60));
            if (below(3) === 0) send(stage, 'uui_pointer', 0, x, y, 1, 0);
            stage.wake();
            if (below(4)) await frame();
            // out of the screen for a while: it is painted when it comes back
            if (round === 1 && i === 5) { stage.seen = false; stage.wake(); }
            if (round === 1 && i === 9) { stage.seen = true; stage.wake(); }
          }
          // another size clears the canvas, with a move still to be painted
          if (round === 1) { const size = stage.size(); stage.size = () => [size[0] - 40, size[1]]; stage.fit(); }
          // until nothing moves
          for (let i = 0; i < 90 && (beating || i < 3); i++) await frame();
          const now = read();
          ex.uui_repaint(stage.id);
          stage.draw();
          const whole = read();
          wrong += now.filter((v, i) => v !== whole[i]).length;
        }
        CanvasRenderingContext2D.prototype.drawImage = put;
        return [moved, wrong];
      }, name);
      assert.equal(wrong, 0, theme + ' ' + id);
      moves += moved;
    }
    assert.ok(moves > 5, id + ' moved ' + moves + ' times');
    await t.page.context().close();
  }
  await chrome.close();
}

/** The caret of the field with the focus: [anchor, caret] in the element and in the engine, and the text in both. */
const caretOf = (t) => t.stage.evaluate((el) => {
  const stage = open.find((s) => s.el === el), at = document.activeElement, back = at.selectionDirection === 'backward';
  const told = JSON.parse(out(ex.uui_access(stage.id)));
  const line = told.findIndex((n) => n.focused);
  const caret = ex.uui_caret(stage.id, line); // before the buffer: the memory may grow
  return {
    element: back ? [at.selectionEnd, at.selectionStart] : [at.selectionStart, at.selectionEnd],
    engine: Array.from(new Int32Array(ex.memory.buffer, caret, 2)),
    value: at.value,
    told: told[line].value,
  };
});

/** The lines of the text area: those of the browser, by the place of each letter in a copy of it, and those of the engine, by the End key. */
async function linesOf(t) {
  const element = await t.stage.locator('textarea').evaluate((el) => {
    const copy = document.createElement('div'), style = getComputedStyle(el);
    for (const p of ['font', 'letterSpacing', 'lineHeight', 'whiteSpace', 'overflowWrap', 'boxSizing', 'width', 'padding']) copy.style[p] = style[p];
    copy.textContent = el.value;
    el.parentNode.appendChild(copy);
    const lines = [], range = document.createRange();
    let top = null;
    for (let i = 0; i < el.value.length; i++) {
      range.setStart(copy.firstChild, i);
      range.setEnd(copy.firstChild, i + 1);
      const r = range.getClientRects()[0];
      if (el.value[i] === '\n' || el.value[i] === ' ' || !r) continue;
      if (top === null || Math.abs(r.top - top) > 2) lines.push(i);
      top = r.top;
    }
    copy.remove();
    return lines;
  });
  const engine = [];
  await t.press('Control+a', 'ArrowLeft', 'Home');
  for (let i = 0; i < 40; i++) {
    const { engine: [, at], told } = await caretOf(t);
    if (engine.at(-1) === at) break;
    if (at < told.length && told[at] !== '\n') engine.push(at);
    const before = at;
    await t.page.keyboard.press('ArrowDown');
    await t.page.keyboard.press('Home');
    if ((await caretOf(t)).engine[1] === before) break;
  }
  return { element, engine };
}

/** How many pixels the text of a field is to the right of the one drawn: where the columns of both look the most alike. */
async function shiftOf(t, field) {
  const r = await field.boundingBox();
  const clip = { x: Math.round(r.x) + 4, y: Math.round(r.y) + 14, width: Math.round(r.width) - 8, height: Math.round(r.height) - 22 };
  const columns = async (css) => {
    const style = await t.page.addStyleTag({ content: css + '.mirror input { caret-color: transparent !important; } .mirror ::selection { background: none !important; }' });
    const shot = (await t.page.screenshot({ clip })).toString('base64');
    await style.evaluate((e) => e.remove());
    return t.page.evaluate(async (shot) => {
      const image = await createImageBitmap(await (await fetch('data:image/png;base64,' + shot)).blob());
      const pen = new OffscreenCanvas(image.width, image.height).getContext('2d');
      pen.drawImage(image, 0, 0);
      const { data } = pen.getImageData(0, 0, image.width, image.height);
      return Array.from({ length: image.width }, (_, x) => Array.from({ length: image.height }, (_, y) => 255 - data[(y * image.width + x) * 4 + 1]).reduce((a, b) => a + b));
    }, shot);
  };
  const drawn = await columns(''), own = await columns('.stage canvas { visibility: hidden; } .mirror { opacity: 1 !important; color: #000; background: #fff; } .mirror :not(input) { visibility: hidden; }');
  const off = (by) => drawn.reduce((sum, v, x) => sum + Math.abs(v - (own[x + by] ?? 0)), 0);
  let best = 0;
  for (let by = -60; by <= 60; by++) if (off(by) < off(best)) best = by;
  return best;
}

/** What is against WAI-ARIA 1.2 in the elements of an example. Runs in the page; the tables are from the specification. */
function audited(index) {
  const GLOBAL = 'atomic busy controls current describedby details disabled dropeffect flowto grabbed hidden keyshortcuts label labelledby live owns relevant roledescription'.split(' ');
  const field = 'activedescendant autocomplete errormessage haspopup invalid placeholder readonly required';
  const of = (text) => text.split(' ').filter(Boolean);
  const ROLES = {
    alert: '', button: 'expanded haspopup pressed', cell: 'colindex colspan rowindex rowspan', checkbox: 'checked errormessage expanded invalid readonly required',
    columnheader: 'colindex colspan errormessage expanded haspopup invalid readonly required rowindex rowspan selected sort',
    combobox: 'activedescendant autocomplete errormessage expanded haspopup invalid placeholder readonly required', dialog: 'modal',
    grid: 'activedescendant colcount multiselectable readonly rowcount', gridcell: 'colindex colspan errormessage expanded haspopup invalid readonly required rowindex rowspan selected',
    group: 'activedescendant', heading: 'level', img: '', link: 'expanded haspopup', list: '', listbox: 'activedescendant errormessage expanded invalid multiselectable orientation readonly required',
    listitem: 'level posinset setsize', menu: 'activedescendant orientation', menubar: 'activedescendant orientation', menuitem: 'expanded haspopup posinset setsize',
    menuitemcheckbox: 'checked expanded haspopup posinset setsize', navigation: '', option: 'checked posinset selected setsize', progressbar: 'valuemax valuemin valuenow valuetext',
    radio: 'checked posinset setsize', radiogroup: 'activedescendant errormessage invalid orientation readonly required', row: 'activedescendant colindex expanded level posinset rowindex selected setsize',
    searchbox: field + ' multiline', separator: 'orientation valuemax valuemin valuenow valuetext', slider: 'errormessage haspopup invalid orientation readonly valuemax valuemin valuenow valuetext',
    spinbutton: 'activedescendant errormessage invalid readonly required valuemax valuemin valuenow valuetext', status: '', switch: 'checked errormessage expanded invalid readonly required',
    tab: 'expanded haspopup posinset selected setsize', table: 'colcount rowcount', tablist: 'activedescendant multiselectable orientation', tabpanel: '', textbox: field + ' multiline',
    treegrid: 'activedescendant colcount multiselectable readonly rowcount', toolbar: 'activedescendant orientation', tooltip: '', tree: 'activedescendant errormessage invalid multiselectable orientation required', treeitem: 'checked expanded haspopup level posinset selected setsize',
  };
  const NEEDS = { checkbox: 'checked', combobox: 'expanded', heading: 'level', menuitemcheckbox: 'checked', option: '', radio: 'checked', switch: 'checked' };
  const INSIDE = {
    option: 'listbox', listitem: 'list', treeitem: 'tree', tab: 'tablist', row: 'grid treegrid table', gridcell: 'row', cell: 'row', columnheader: 'row', menuitem: 'menu menubar', menuitemcheckbox: 'menu menubar',
  };
  const OWNED = { listbox: 'option', list: 'listitem', tree: 'treeitem', tablist: 'tab', grid: 'row', treegrid: 'row', table: 'row', row: 'gridcell cell columnheader', menu: 'menuitem menuitemcheckbox', menubar: 'menuitem menuitemcheckbox' };
  const SINGLE = 'button checkbox img menuitemcheckbox option progressbar radio separator slider switch tab'.split(' ');
  const NATIVE = { INPUT: (e) => (e.type === 'range' ? 'slider' : 'textbox'), TEXTAREA: () => 'textbox' };
  const roleOf = (e) => e.getAttribute('role') || (NATIVE[e.tagName] ? NATIVE[e.tagName](e) : '');
  const out = [], stage = open[index].el, ids = new Set();
  for (const e of stage.querySelectorAll('*')) {
    if (e.id && ids.size === ids.add(e.id).size) out.push('the id ' + e.id + ' twice');
  }
  for (const e of [stage].concat(Array.from(open[index].mirror.querySelectorAll('*')))) {
    const role = roleOf(e), name = e.getAttribute('aria-label') || e.textContent, what = role + ' "' + name + '" ';
    if (role && !(role in ROLES)) { out.push(what + 'has an unknown role'); continue; }
    for (const a of e.getAttributeNames()) {
      if (a.slice(0, 5) !== 'aria-') continue;
      const key = a.slice(5), value = e.getAttribute(a);
      if (role ? !GLOBAL.includes(key) && !of(ROLES[role]).includes(key) : !['hidden', 'describedby'].includes(key)) out.push(what + 'cannot have ' + a);
      if (!value.trim() || value === 'undefined' || value === 'null') out.push(what + 'has an empty ' + a);
      if (['describedby', 'controls', 'activedescendant', 'labelledby'].includes(key)) for (const id of of(value)) if (!document.getElementById(id)) out.push(what + a + ' to nothing');
    }
    for (const key of of(NEEDS[role] || '')) if (!e.hasAttribute('aria-' + key)) out.push(what + 'needs aria-' + key);
    const inside = e.parentElement.closest('[role]');
    if (INSIDE[role] && !of(INSIDE[role]).includes(inside && inside.getAttribute('role'))) out.push(what + 'is in a ' + (inside && inside.getAttribute('role')));
    if (OWNED[role]) for (const c of e.children) if (!of(OWNED[role]).includes(roleOf(c))) out.push(what + 'has inside a ' + roleOf(c));
    if (SINGLE.includes(role) && e.querySelector('[role], [tabindex], input, textarea')) out.push(what + 'has other components inside');
    if (e.hasAttribute('tabindex') && (!role || !name.trim())) out.push(what + 'takes the focus without a role or a name');
    const active = document.getElementById(e.getAttribute('aria-activedescendant'));
    const list = document.getElementById(e.getAttribute('aria-controls'));
    // WAI-ARIA 1.2, combobox: what it says it opens is what it opened
    if (role === 'combobox' && list && e.getAttribute('aria-haspopup') !== roleOf(list)) out.push(what + 'opened a ' + roleOf(list) + ' and says ' + e.getAttribute('aria-haspopup'));
    if (active && !e.contains(active) && !(list && list.contains(active))) out.push(what + 'points at what is not its own');
  }
  return out;
}

let failed = 0;
const only = process.env.UUI_ONLY; // a part of the names of the tests to run
const [shard, shards] = (process.env.UUI_SHARD ?? '1/1').split('/').map(Number);
assert.ok(shard >= 1 && shard <= shards, 'UUI_SHARD is part/parts');
// The clipboard is one for the whole machine: its tests stay in the first part, one after the other.
const part = (run, i) => (run.toString().includes('clipboard') ? 0 : i % shards);
for (const [name, run] of Object.entries(tests).filter(([name, run], i) => part(run, i) === shard - 1 && (!only || name.includes(only)) && (process.env.UUI_CLIPBOARD !== '0' || !run.toString().includes('clipboard')))) {
  try {
    await run();
    console.log('ok   ' + name);
  } catch (e) {
    failed++;
    console.log('FAIL ' + name + '\n     ' + String(e.message).split('\n').slice(0, 60).join('\n     '));
  }
}
await browser.close();
server.close();
// not `exitCode`: a test that failed may have left a browser of its own, which would hold the process
process.exit(failed ? 1 : 0);
