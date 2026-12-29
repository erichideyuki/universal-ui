// SPDX-License-Identifier: MPL-2.0
// Tests of a built package in Chrome, without a window: the ribbon in a shadow root, beside a document that may be written in.
//
//   node bindings/web/build.mjs --out bindings/web/dist
//   node bindings/web/test.mjs [folder of the build]
//   UUI_ONLY=menu node bindings/web/test.mjs   the tests with this in their names
//   UUI_SHOTS=<folder> node bindings/web/test.mjs   pictures of the ribbon in three themes too, for somebody to look at
//
// Needs Playwright, found from here or by NODE_PATH.
import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { mkdirSync, readFileSync, readdirSync } from 'node:fs';
import { createServer } from 'node:http';
import { createRequire } from 'node:module';
import { extname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const here = fileURLToPath(new URL('.', import.meta.url)), dist = resolve(process.argv[2] ?? join(here, 'dist'));
const { chromium } = createRequire(import.meta.url)('@playwright/test');

const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
// What a test asks of the server: `down` answers 404 for the module, `plain` and `letters` give it another type, and `policy` goes with the page.
const serve = { down: false, plain: false, letters: false, policy: null };
const server = createServer((request, answer) => {
  const { pathname } = new URL(request.url, 'http://x'), built = pathname.startsWith('/dist/'), type = extname(pathname);
  try {
    if (type === '.wasm' && serve.down) throw new Error('down');
    const body = readFileSync(built ? join(dist, pathname.slice(6)) : join(here, 'test', pathname));
    const head = { 'content-type': type === '.wasm' && serve.plain ? 'application/octet-stream' : (TYPES[type] ?? 'text/plain') + (serve.letters ? '; charset=utf-8' : '') };
    if (serve.policy && type === '.html') head['content-security-policy'] = serve.policy;
    answer.writeHead(200, head).end(body);
  } catch {
    answer.writeHead(404).end();
  }
});
await new Promise((ready) => server.listen(0, '127.0.0.1', ready));
const address = 'http://127.0.0.1:' + server.address().port + '/page.html';

const PLACE = 0x10000000, ENTRY = 0x40000000;
const FILE = PLACE, COLORS = PLACE + 1, BORDERS = PLACE + 2, SPACING = PLACE + 3, FONT = PLACE + 4, STYLES = PLACE + 5;
const NEW = ENTRY + 1, RECENT = ENTRY + 2, REPORT = ENTRY + 21, MORE = ENTRY + 22, LETTER = ENTRY + 23;
const FILE_TAB = 'file';
const PASTE = 1, COPY = 3, BOLD = 4, ITALIC = 9;
const THEMES = ['material', 'winui', 'macos', 'w9x', 'w311'];

// The canvas of the processor gives back the pixels it got; that of the graphics card may be off by one where they are seen through.
const EXACT = '--disable-accelerated-2d-canvas';
const browsers = new Map();
/** A Chrome whose display has a scale, as Windows gives it: that of Playwright is a drawing made larger afterwards. */
async function chrome(dpr) {
  if (!browsers.has(dpr)) browsers.set(dpr, await chromium.launch({ channel: 'chrome', headless: true, args: [EXACT, '--force-device-scale-factor=' + dpr, '--window-size=1000,700', '--hide-scrollbars'] }));
  return browsers.get(dpr);
}

const contexts = [];
/** Opens the page and gives the tools to use it. `make` are the options of the ribbon, as page.js has them. */
async function open({ dpr = 1, ribbon = true, moves = false, wait = false, box, look, form } = {}) {
  const context = await (await chrome(dpr)).newContext({ viewport: null, reducedMotion: moves ? 'no-preference' : 'reduce' });
  contexts.push(context);
  const page = await context.newPage(), errors = [];
  page.on('pageerror', (e) => errors.push(String(e.stack || e)));
  await page.goto(address + (wait ? '?wait' : ''));
  await page.waitForFunction(() => window.ready);
  assert.equal(await page.evaluate(() => devicePixelRatio), dpr);
  if (box) await page.addStyleTag({ content: `#host { left: ${box[0]}px; top: ${box[1]}px; width: ${box[2]}px; height: ${box[3]}px; }` });
  if (ribbon) await page.evaluate(({ look, form }) => { make({ look, change: (what) => { if (form) what.form = 1; } }); }, { look, form });
  /** Waits until nothing is to be painted and the elements are those of the drawing. */
  const frame = () => page.evaluate(async () => {
    for (let i = 0; i < 3 || engine.beating || views.some((v) => v.telling); i++) await new Promise(requestAnimationFrame);
  });
  /** Where a tool, an entry or (by its id) a tab is, in the viewport. */
  const at = (what) => page.evaluate((what) => {
    const el = Array.from(root.querySelectorAll(typeof what === 'string' ? `[data-tab="${what}"]:not([role=tabpanel])` : `[data-n="${what}"]`)).pop();
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return { x: r.x + r.width / 2, y: r.y + r.height / 2, left: r.left, top: r.top, right: r.right, bottom: r.bottom };
  }, what);
  const there = async (what) => {
    const r = await at(what);
    assert.ok(r, what + ' is not to be seen');
    return r;
  };
  return {
    page, errors, frame, at, there,
    async click(what) { const r = await there(what); await page.mouse.click(r.x, r.y); await frame(); },
    async hover(what) { const r = await there(what); await page.mouse.move(r.x, r.y); await frame(); },
    async press(...keys) { for (const key of keys) await page.keyboard.press(key); await frame(); },
    log: () => page.evaluate(() => log.splice(0)),
    layers: () => page.evaluate(() => { const { menu, panel } = views[0].layers(); return (menu ? 'menu ' : '') + (panel ? 'panel' : ''); }),
    update: async (...ops) => { await page.evaluate((ops) => views[0].update(ops), ops); await frame(); },
    /** What has the focus: the id of an element of the page, or the command, the tab or the slot in the ribbon. */
    focused: () => page.evaluate(() => {
      let el = document.activeElement;
      if (el && el.shadowRoot) el = el.shadowRoot.activeElement;
      const item = el && el.getAttribute('aria-activedescendant'), { dataset } = (el = (item && root.getElementById(item)) || el);
      return el.id && !el.uuiLine ? el.id : Number(dataset.n) || dataset.tab || (dataset.slot && 'slot ' + dataset.slot) || el.getAttribute('role') || el.tagName;
    }),
    toDocument: () => page.evaluate(() => { get('doc').focus(); getSelection().collapse(get('doc').firstChild, 4); }),
    written: () => page.evaluate(() => get('doc').textContent),
    surfaces: () => page.evaluate(() => Array.from(views[0].surfaces.all.values(), ({ key, kind, el, rect, told }) => {
      const { left, top, right, bottom } = el.getBoundingClientRect();
      return { key, kind, rect, solid: told.solid, left, top, right, bottom };
    })),
  };
}

/** Compares what is on each canvas with a new painting of all of it. Tells the surfaces that are not the same. */
const same = (t, when) => t.page.evaluate(() => {
  const wrong = [], view = views[0];
  // in one go: nothing changes meanwhile
  for (const [i, { key, canvas }] of Array.from(view.surfaces.all.values()).entries()) {
    const pen = canvas.getContext('2d'), read = () => pen.getImageData(0, 0, canvas.width, canvas.height).data;
    const was = read();
    pen.clearRect(0, 0, canvas.width, canvas.height);
    engine.paint(canvas, view.id, i, true);
    const now = read(), at = was.findIndex((v, n) => v !== now[n]);
    if (at >= 0) wrong.push(`${key}: ${was.filter((v, n) => v !== now[n]).length} values, the first in ${(at >> 2) % canvas.width}, ${Math.floor((at >> 2) / canvas.width)}`);
  }
  return wrong;
}).then((wrong) => assert.deepEqual(wrong, [], when));

/**
 * Compares the screen with the canvases of some surfaces, from the lowest to the highest, over what is there without them. Tells how
 * many pixels of each one are seen through or are not there, and its corners.
 */
async function shown(t, keys, when) {
  const shot = async () => (await t.page.screenshot()).toString('base64');
  const hide = (on) => t.page.evaluate(({ keys, on }) => { for (const key of keys) views[0].surfaces.get(key).canvas.style.visibility = on ? 'hidden' : ''; }, { keys, on });
  const above = await shot();
  await hide(true);
  const below = await shot();
  await hide(false);
  const { wrong, first, told } = await t.page.evaluate(async ({ keys, above, below }) => {
    const pixels = async (png) => {
      const image = await createImageBitmap(await (await fetch('data:image/png;base64,' + png)).blob());
      const pen = Object.assign(document.createElement('canvas'), { width: image.width, height: image.height }).getContext('2d', { willReadFrequently: true });
      pen.drawImage(image, 0, 0);
      return pen.getImageData(0, 0, image.width, image.height);
    };
    const view = views[0], [x, y] = view.surfaces.origin, seen = await pixels(above), { data, width, height } = await pixels(below);
    const ours = new Uint8Array(width * height), told = {};
    for (const key of keys) {
      const { canvas, rect } = view.surfaces.get(key), own = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data;
      const about = told[key] = { through: 0, clear: 0, corners: [] };
      for (let j = 0; j < canvas.height; j++) for (let i = 0; i < canvas.width; i++) {
        const px = x + rect[0] + i, py = y + rect[1] + j, n = (j * canvas.width + i) * 4, a = own[n + 3];
        if (a === 0) about.clear++;
        else if (a < 255) about.through++;
        if ((i === 0 || i === canvas.width - 1) && (j === 0 || j === canvas.height - 1)) about.corners.push(a);
        if (px < 0 || py < 0 || px >= width || py >= height) continue;
        const m = py * width + px;
        ours[m] = 1;
        for (let c = 0; c < 3; c++) data[m * 4 + c] = Math.round((own[n + c] * a + data[m * 4 + c] * (255 - a)) / 255);
      }
      // what the app has there is over the canvas
      for (const slot of view.slots) if (slot.surface === key) {
        for (let py = y + slot.rect[1]; py < y + slot.rect[3]; py++) ours.fill(0, py * width + x + slot.rect[0], py * width + x + slot.rect[2]);
      }
    }
    let wrong = 0, first = null;
    ours.forEach((on, m) => {
      if (!on || [0, 1, 2].every((c) => Math.abs(seen.data[m * 4 + c] - data[m * 4 + c]) <= 2)) return;
      wrong++;
      first ??= [m % width, Math.floor(m / width)];
    });
    return { wrong, first, told };
  }, { keys, above, below });
  assert.equal(wrong, 0, `${when}: pixels that are not those of the canvases, the first at ${first}`);
  return Object.entries(told);
}

const surfacesOf = async (t, kind) => (await t.surfaces()).filter((s) => s.kind === kind);

const tests = {
  async 'the build is what vendor.json says'() {
    const vendor = JSON.parse(readFileSync(join(dist, 'vendor.json'), 'utf8'));
    assert.deepEqual(readdirSync(dist).sort(), [...Object.keys(vendor.files), 'vendor.json'].sort());
    for (const [name, sum] of Object.entries(vendor.files)) assert.equal(createHash('sha256').update(readFileSync(join(dist, name))).digest('hex'), sum, name);
    assert.match(vendor.repository, /^https:\/\/[^@]+$/);
    assert.match(vendor.commit, /^[0-9a-f]{40,64}$/);
    assert.equal(typeof vendor.dirty, 'boolean');
    assert.equal(vendor.abi, 1);
    for (const name of ['uui-web.wasm', 'index.js', 'index.d.ts', 'LICENSE', 'licences.txt']) assert.ok(vendor.files[name], name);
    const licences = readFileSync(join(dist, 'licences.txt'), 'utf8');
    for (const holder of ['Microsoft', 'Flutter', 'Google', 'Unicode', 'Rust', 'Crichton']) assert.ok(licences.includes(holder), 'the notice of ' + holder);
  },

  async 'the module loads from beside the script, whatever its type, and may be asked for again'() {
    serve.down = serve.plain = true;
    try {
      const t = await open({ wait: true, ribbon: false });
      assert.match(await t.page.evaluate(() => load().then(() => 'loaded', (why) => String(why))), /404/);
      serve.down = false;
      assert.deepEqual(await t.page.evaluate(async () => {
        const engine = await load();
        return [engine.dead, engine.themes.some((theme) => theme.id === 'material' && theme.dark), (await load()) === engine];
      }), [false, true, true]);
      const other = await open({ wait: true, ribbon: false });
      assert.equal(await other.page.evaluate(async () => (await load(await (await fetch('/dist/uui-web.wasm')).arrayBuffer())).themes.length > 10), true, 'from bytes');
      // some servers say the letters of everything
      serve.plain = false;
      serve.letters = true;
      const letters = await open({ wait: true, ribbon: false });
      assert.equal(await letters.page.evaluate(async () => (await load()).themes.length > 10), true, 'with a set of characters');
    } finally {
      serve.down = serve.plain = serve.letters = false;
    }
  },

  async 'a page that does not allow WebAssembly gets an error, and not a ribbon'() {
    serve.policy = "default-src 'self'; style-src 'unsafe-inline'; script-src 'self'";
    try {
      const t = await open({ wait: true, ribbon: false });
      assert.match(await t.page.evaluate(() => load().then(() => 'loaded', (why) => why.name)), /CompileError/);
      serve.policy += " 'wasm-unsafe-eval'";
      const allowed = await open({ look: { theme: 'winui' } });
      assert.equal((await allowed.surfaces()).length, 1, 'and with only that allowed it works: no style and no script is put in the page');
    } finally {
      serve.policy = null;
    }
  },

  async 'the strip is painted and measured when it is made'() {
    for (const theme of THEMES) for (const dpr of [1, 1.25, 2]) {
      const t = await open({ dpr, ribbon: false });
      const [log, height, whole, painted] = await t.page.evaluate((theme) => {
        const view = make({ look: { theme } }), { canvas } = view.surfaces.get('strip'), r = canvas.getBoundingClientRect();
        const data = canvas.getContext('2d').getImageData(0, 0, canvas.width, canvas.height).data;
        const near = (v) => Math.abs(v - Math.round(v)) < 0.02;
        return [log.splice(0), get('bar').getBoundingClientRect().height, [near(r.left * devicePixelRatio), near(r.top * devicePixelRatio), near(r.width * devicePixelRatio - canvas.width), near(r.height * devicePixelRatio - canvas.height)], data.every((v, i) => i % 4 < 3 || v === 255)];
      }, theme);
      assert.equal(log[0][0], 'height');
      assert.ok(Math.abs(log[0][1] - height) < 0.01, `${theme}: the bar takes ${height}, and says ${log[0][1]}`);
      assert.deepEqual(whole, [true, true, true, true], theme + ' at ' + dpr + ': the canvas is in whole pixels of the display');
      assert.ok(painted, theme + ': the strip is painted, and nothing shows through it');
      await t.frame();
      await shown(t, ['strip'], theme + ' at ' + dpr);
    }
  },

  async 'a menu goes beyond every side of the strip, and works there'() {
    // the ribbon is small and in the middle; or in a corner, where what opens has to go the other way
    const cases = [
      ['right and bottom', [300, 150, 300, 300], (menu, strip) => menu.right > strip.right + 50, (menu, strip) => menu.bottom > strip.bottom],
      ['left', [780, 100, 216, 300], (menu, strip) => menu.left < strip.left - 50],
      ['top', [300, 515, 400, 180], (menu, strip) => menu.top < strip.top - 50],
    ];
    for (const theme of ['material', 'w9x']) for (const [side, box, ...beyond] of cases) {
      const t = await open({ box, look: { theme } });
      await t.page.evaluate((entry) => { for (let i = 0; i < 9; i++) menus[FILE].push({ n: entry + 40 + i, label: 'Line ' + i, enabled: true }); }, ENTRY);
      await t.click('file');
      await t.click(RECENT);
      await t.click(MORE);
      const all = await t.surfaces(), [strip] = all, menus = all.filter((s) => s.kind === 'menu');
      assert.equal(menus.length, 3, `${theme}, ${side}: three menus`);
      const room = await t.page.evaluate(() => [innerWidth, innerHeight]);
      for (const m of menus) {
        // the shadow may go out of the page, and what is painted of the menu may not
        const solid = await t.page.evaluate((key) => { const r = views[0].surfaces.get(key).el.querySelector('[role=menu]').getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom]; }, m.key);
        assert.ok(solid[0] >= 0 && solid[1] >= 0 && solid[2] <= room[0] && solid[3] <= room[1], `${theme}, ${side}: in the page, at ${solid}`);
      }
      for (const [i, f] of beyond.entries()) assert.ok(menus.some((m) => f(m, strip)), `${theme}: beyond the ${side} (${i})`);
      await shown(t, menus.map((m) => m.key), `${theme}, ${side}`);
      // what the pointer finds there is the menu, and it answers
      await t.log();
      await t.click(LETTER);
      assert.deepEqual(await t.log(), [['pick', LETTER - ENTRY]], `${theme}, ${side}`);
      assert.equal(await t.layers(), '');
      assert.equal((await t.surfaces()).length, 1, 'and nothing of them stays');
    }
  },

  async 'corners and shadows let the page be seen, pixel by pixel'() {
    for (const dpr of [1, 1.25]) for (const [theme, round] of [['material', true], ['winui', true], ['macos', true], ['w9x', false]]) for (const color of ['#ffffff', '#205090']) {
      const t = await open({ dpr, look: { theme }, form: 1 });
      await t.page.evaluate((color) => { document.body.style.background = `repeating-linear-gradient(45deg, ${color} 0 7px, #888 7px 14px)`; }, color);
      await carry(t, 'Text', 200, 260);
      await t.click('file');
      const keys = (await t.surfaces()).filter((s) => s.kind === 'menu' || s.kind === 'bar').map((s) => s.key);
      assert.equal(keys.length, 2, theme + ': a menu and a loose toolbar');
      for (const [key, { corners, through, clear }] of await shown(t, keys, `${theme} at ${dpr} over ${color}`)) {
        const what = `${theme} at ${dpr}: ${key}`;
        if (round) {
          assert.ok(corners.every((a) => a < 40), `${what} has its corners open: ${corners}`);
          assert.ok(through > 200 && clear > 0, `${what} has a soft edge: ${through} pixels are seen through, and ${clear} are not there`);
        } else assert.equal(through, 0, what + ' has hard edges');
      }
    }
  },

  async 'a press outside, Escape, a scroll and another size close what is open'() {
    const t = await open();
    const openMenus = async () => {
      await t.toDocument();
      await t.click('file');
      await t.hover(RECENT);
      await t.page.waitForFunction(() => views[0].surfaces.all.size === 3 && !engine.beating, null, { timeout: 5000 });
    };
    const closed = async (how) => {
      await t.frame();
      assert.equal(await t.layers(), '', how);
      assert.equal((await t.surfaces()).length, 1, how);
    };
    await openMenus();
    await t.page.mouse.click(500, 600);
    await closed('a press on the document');
    assert.equal(await t.focused(), 'doc');

    await openMenus();
    await t.press('Escape');
    assert.equal((await surfacesOf(t, 'menu')).length, 1, 'Escape closes one menu');
    await t.press('Escape');
    await closed('the second Escape');
    assert.equal(await t.focused(), 'doc');

    await openMenus();
    await t.page.keyboard.type('zq');
    assert.equal(await t.written(), 'Text of the document.', 'no key goes to the document while a menu is open');
    await t.page.evaluate(() => { get('view').scrollTop = 80; });
    await closed('a scroll in the shadow root');

    await openMenus();
    await t.page.addStyleTag({ content: '#host { width: 90%; }' });
    await closed('another width');

    await openMenus();
    await t.page.evaluate(() => views[0].dismiss('all'));
    await closed('the app');
    assert.deepEqual(t.errors, []);
  },

  async 'a press leaves the focus and the selection in the document'() {
    for (const form of [0, 1]) {
      const t = await open({ form });
      await t.toDocument();
      await t.log();
      await t.click(BOLD);
      assert.equal(await t.focused(), 'doc');
      await t.click('file');
      assert.equal(await t.focused(), 'doc', 'with a menu open');
      await t.click(NEW);
      await t.click(BORDERS);
      await t.press('ArrowDown', 'Enter');
      assert.equal(await t.focused(), 'doc');
      const said = (await t.log()).filter(([what]) => what === 'run' || what === 'pick');
      assert.deepEqual(said, [['run', BOLD], ['pick', NEW - ENTRY], ['pick', 4]]);
      await t.page.keyboard.type('!');
      assert.equal(await t.written(), 'Text! of the document.', 'what is typed goes where it was');
    }
  },

  async 'the keyboard goes through the ribbon and comes back'() {
    const t = await open();
    await t.page.focus('#before');
    await t.press('Tab');
    assert.equal(await t.focused(), 'home', 'Tab comes to the chosen tab');
    await t.press('ArrowRight');
    assert.equal(await t.focused(), 'view');
    await t.press('Home');
    assert.equal(await t.focused(), 'file');
    await t.log();
    await t.press('Enter');
    assert.equal(await t.layers(), 'menu ');
    await t.page.waitForTimeout(80); // the focus goes to a new menu a little later, for Firefox
    if (await t.focused() !== NEW) await t.press('ArrowDown');
    assert.equal(await t.focused(), NEW);
    await t.press('ArrowDown', 'ArrowRight');
    await t.page.waitForTimeout(80);
    assert.equal(await t.focused(), REPORT, 'the arrow opens the menu in the menu');
    await t.press('ArrowLeft', 'Escape');
    assert.equal(await t.layers(), '');
    assert.ok(['file', 'view'].includes(await t.focused()), 'and the focus is back in the tabs');
    await t.press('Home', 'Enter');
    await t.page.waitForTimeout(80);
    await t.press('Home', 'Enter');
    assert.deepEqual((await t.log()).filter(([what]) => what === 'pick'), [['pick', NEW - ENTRY]]);
    await t.click('home');
    // Tab after Tab: the tools, the slots with what is in them, and out to the document
    await t.page.focus('#before');
    const path = [];
    for (let i = 0; i < 14 && path.at(-1) !== 'doc'; i++) {
      await t.press('Tab');
      path.push(await t.focused());
    }
    assert.equal(path.at(-1), 'doc', path.join(', '));
    for (const stop of ['slot 4', PASTE]) assert.ok(path.includes(stop), `${stop} is in ${path.join(', ')}`);
    await t.press('Shift+Tab');
    assert.notEqual(await t.focused(), 'doc');
    // a tool by the keyboard, and the lines say it
    await t.page.evaluate((n) => root.querySelector(`[data-n="${n}"]`).focus(), ITALIC);
    await t.log();
    await t.press(' ');
    assert.deepEqual(await t.log(), [['run', ITALIC]]);
    assert.equal(await t.page.evaluate((n) => root.querySelector(`[data-n="${n}"]`).getAttribute('aria-pressed'), ITALIC), 'true');
    assert.deepEqual(t.errors, []);
  },

  async 'Chrome gives the ribbon to a screen reader'() {
    const t = await open();
    await t.click('file');
    const cdp = await t.page.context().newCDPSession(t.page), { nodes } = await cdp.send('Accessibility.getFullAXTree');
    const said = nodes.filter((n) => !n.ignored).map((n) => `${n.role.value} ${n.name?.value ?? ''}`);
    for (const line of ['tablist Ribbon', 'tab Home', 'tabpanel Home', 'group Clipboard', 'button Paste', 'textbox Font name', 'menu File', 'menuitem Open recent']) assert.ok(said.includes(line), line + ' is in\n' + said.join('\n'));
    const off = nodes.find((n) => n.name?.value === 'Cut' && n.role.value === 'button');
    assert.equal(off.properties.find((p) => p.name === 'disabled')?.value.value, true);
  },

  async 'a toolbar goes from its row to the page and back in one drag'() {
    for (const theme of ['material', 'w9x']) for (const dpr of [1, 1.25]) {
      const t = await open({ dpr, form: 1, look: { theme } });
      await t.toDocument();
      const [strip] = await t.surfaces(), from = await handle(t, 'Text');
      await t.log();
      await t.page.mouse.move(from.x, from.y);
      await t.page.mouse.down();
      await slide(t, from, { x: 300, y: 400 });
      const [bar] = await surfacesOf(t, 'bar');
      assert.ok(bar, 'it is loose');
      assert.ok(bar.top > strip.bottom && bar.left < 300 && bar.right > 300 && bar.top <= 400 && bar.bottom > 400, 'under the pointer');
      await same(t, theme + ': carried');
      await shown(t, [bar.key], theme + ': carried');
      await slide(t, { x: 300, y: 400 }, { x: from.x + 30, y: from.y + 2 });
      await same(t, theme + ': over its row');
      await slide(t, { x: from.x + 30, y: from.y + 2 }, { x: 500, y: 450 });
      await slide(t, { x: 500, y: 450 }, { x: from.x + 30, y: from.y + 2 });
      await t.page.mouse.up();
      await t.frame();
      assert.equal((await t.surfaces()).length, 1, 'it is in its row, and its own canvas is gone');
      await same(t, theme + ': back');
      assert.equal(await t.focused(), 'doc');

      // and Escape in the middle of one leaves it where it was
      await t.log();
      await t.page.mouse.down();
      await slide(t, { x: from.x + 30, y: from.y + 2 }, { x: 420, y: 420 });
      await t.press('Escape');
      await t.page.mouse.up();
      await t.frame();
      assert.equal((await t.surfaces()).length, 1, 'Escape takes it back');

      await carry(t, 'Text', 320, 380);
      const places = (await t.log()).filter(([what]) => what === 'places').at(-1);
      assert.match(places[1], /home%2Ftext/);
      assert.equal((await surfacesOf(t, 'bar')).length, 1);
      // what it has works where it is, and its places make another ribbon the same
      await t.click(BOLD);
      assert.deepEqual((await t.log()).filter(([what]) => what === 'run'), [['run', BOLD]]);
      const [loose] = await surfacesOf(t, 'bar');
      await t.page.evaluate(({ places, theme }) => { views[0].destroy(); views.length = 0; make({ change: (what) => { what.form = 1; what.places = places; }, look: { theme } }); }, { places: places[1], theme });
      const [again] = await surfacesOf(t, 'bar');
      assert.deepEqual(again.rect, loose.rect);
      assert.deepEqual(t.errors, []);
    }
  },

  async 'what is painted in parts is what is painted whole'() {
    for (const dpr of [1, 1.25, 2]) for (const theme of THEMES) {
      const t = await open({ dpr, look: { theme } }), check = (what) => same(t, `${theme} at ${dpr}: ${what}`);
      await check('new');
      for (const n of [PASTE, COPY, BOLD, BORDERS]) await t.hover(n);
      await check('the pointer over tools');
      await t.click(BOLD);
      await t.update({ op: 'on', n: BOLD, v: false }, { op: 'enabled', n: COPY, v: false }, { op: 'swatch', n: 5, v: '#2060d0' });
      await check('states');
      await t.click('file');
      await t.click(RECENT);
      await t.hover(MORE);
      await check('menus');
      await t.press('Escape', 'Escape');
      await t.update({ op: 'tabShown', id: 'shape', v: true }, { op: 'tab', id: 'shape' });
      await check('another tab');
      await t.update({ op: 'tab', id: 'home' }, { op: 'tabShown', id: 'shape', v: false }, { op: 'form', v: 1 });
      await check('toolbars');
      await carry(t, 'Editing', 200, 420);
      await carry(t, 'Text', 260, 380);
      await t.hover(ITALIC);
      await check('loose toolbars');
      await t.click(BORDERS);
      await check('a menu of one');
      await t.press('Escape');
      await t.update({ op: 'label', n: PASTE, label: 'Paste it' }, { op: 'toolShown', n: COPY, v: false }, { op: 'lock', v: true });
      await check('locked');
      assert.deepEqual(t.errors, []);
      await t.page.context().close();
    }
  },

  async 'and what moved is right where it ends'() {
    for (const theme of ['material', 'winui', 'macos']) {
      const t = await open({ moves: true, look: { theme } });
      const rest = () => t.page.waitForFunction(() => !engine.beating && !views[0].telling, null, { timeout: 5000 });
      await t.toDocument();
      // each one begins before the one before it ended
      for (const n of ['view', 'home', 'file', RECENT, MORE]) {
        const r = await t.there(n);
        await t.page.mouse.click(r.x, r.y);
        await t.page.waitForTimeout(40);
      }
      await rest();
      assert.equal((await surfacesOf(t, 'menu')).length, 3, theme);
      await same(t, theme + ': three menus');
      await t.page.mouse.click(500, 650);
      await t.page.waitForFunction(() => views[0].surfaces.all.size === 1, null, { timeout: 5000 });
      await rest();
      await same(t, theme + ': closed');
      assert.deepEqual(t.errors, []);
    }
  },

  async 'a font of the page that comes late is measured and drawn'() {
    const t = await open();
    const name = await t.page.evaluate(() => {
      // the first family that the theme asks for
      const css = [];
      const pen = engine.text.pen, { set } = Object.getOwnPropertyDescriptor(CanvasRenderingContext2D.prototype, 'font');
      Object.defineProperty(pen, 'font', { configurable: true, get: () => '', set(v) { css.push(v); set.call(this, v); } });
      engine.fontsChanged();
      delete pen.font;
      return /"([^"]+)"/.exec(css.find((v) => v.includes('"')))[1];
    });
    const width = async () => { const r = await t.there(COPY); return r.right - r.left; }, before = await width();
    await t.page.evaluate(async (name) => {
      document.fonts.add(await new FontFace(name, 'local("Courier New"), local("Liberation Mono"), local("DejaVu Sans Mono"), local("Menlo")', { weight: '100 900' }).load());
      engine.fontsChanged();
    }, name);
    await t.frame();
    const after = await width();
    assert.ok(Math.abs(after - before) > 1, `${name}: the tab was ${before} wide, and is ${after}`);
    await same(t, 'with the new font');
    await shown(t, ['strip'], 'with the new font');
  },

  async 'a trap is told once, and nothing is called after it'() {
    const t = await open({ form: 1 });
    await t.page.evaluate(() => {
      const second = document.createElement('div');
      root.insertBefore(second, get('view'));
      make({ container: second });
    });
    await carry(t, 'Text', 300, 480);
    await t.click('file');
    await t.log();
    const said = await t.page.evaluate(() => {
      const calls = [], { ex } = engine;
      // more memory than there is: the module stops in the middle of a call of its own
      engine.call('uui_input', -1);
      engine.ex = new Proxy({}, { get: (_, name) => { calls.push(name); return ex[name]; } });
      const [view] = views;
      view.update([{ op: 'on', n: 4, v: false }]);
      view.setLook({ theme: 'winui', dark: true });
      view.relayout();
      view.dismiss('all');
      view.hostClosed();
      engine.fontsChanged();
      let refused = '';
      try { make(); } catch (why) { refused = String(why); }
      return { dead: engine.dead, calls, refused, layers: view.layers(), over: get('layer').childElementCount };
    });
    assert.deepEqual(said, { dead: true, calls: [], refused: 'Error: uui: the module stopped', layers: { menu: false, panel: false }, over: 0 });
    await t.page.mouse.click(60, 20);
    await t.press('Escape');
    await t.page.evaluate(() => { views.length = 0; });
    const log = await t.log();
    assert.equal(log.length, 1);
    assert.match(log[0].join(' '), /^dead .*(unreachable|RuntimeError)/);
    assert.deepEqual(t.errors, []);
  },

  async 'an error of the app stops nothing'() {
    const t = await open();
    const said = await t.page.evaluate(() => {
      views[0].destroy();
      views.length = 0;
      const view = make({ ask: () => { throw new Error('ask'); }, onRun: () => { throw new Error('run'); } });
      let refused = '';
      try { view.update([{ op: 'places', v: 'nonsense' }, { op: 'swatch', n: 0, v: null }]); } catch (why) { refused = String(why); }
      return refused;
    });
    assert.match(said, /^Error: uui: /, 'a tape that is not good is refused');
    await t.click(BOLD);
    await t.click('file');
    assert.deepEqual(t.errors.map((e) => /^Error: \w+/.exec(e)?.[0]), ['Error: run', 'Error: ask']);
    assert.equal((await t.log()).filter(([what]) => what === 'open').length, 1, 'the app opens its own menu instead');
    assert.equal(await t.page.evaluate(() => engine.dead), false);
  },

  async 'what is below the ribbon is of the page'() {
    for (const form of [0, 1]) for (const dpr of [1, 1.25]) {
      const t = await open({ form, dpr });
      const [strip] = await t.surfaces();
      const under = await t.page.evaluate((y) => [30, 300, 600].flatMap((x) => [y + 1, y + 200].map((y) => root.elementFromPoint(x, y).id)), strip.top + strip.solid[3] / dpr + 8);
      assert.ok(under.every((id) => id === 'doc' || id === 'view'), `form ${form} at ${dpr}: ${under}`);
      // and no element of the strip is out of it
      const out = await t.page.evaluate(() => { const s = views[0].surfaces.get('strip').el, { bottom } = s.getBoundingClientRect(); return Array.from(s.querySelectorAll('*')).filter((e) => e.getBoundingClientRect().bottom > bottom + 1).length; });
      assert.equal(out, 0);
      await t.toDocument();
      await t.page.mouse.click(300, strip.bottom + 60);
      assert.equal(await t.focused(), 'doc');
    }
  },

  async 'a menu of the page closes with a press on the ribbon, and the ribbon has no fake event'() {
    for (const touch of [false, true]) {
      const t = await open();
      await t.page.evaluate(() => {
        window.presses = [];
        window.menuOpen = true;
        document.addEventListener('mousedown', (e) => { presses.push(log.filter(([what]) => what === 'open' || what === 'run').length); menuOpen = false; views[0].hostClosed(); }, true);
      });
      await t.log();
      const press = async (what) => {
        if (!touch) return t.click(what);
        const r = await t.there(what), page = await t.page.context().newCDPSession(t.page);
        await page.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [{ x: r.x, y: r.y }] });
        await page.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
        await t.frame();
      };
      const opened = async () => (await t.log()).filter(([what]) => what === 'open').length;
      await press(COLORS);
      assert.deepEqual(await t.page.evaluate(() => [presses.splice(0), menuOpen]), [[0], false], 'once, before the tool did anything');
      assert.equal(await opened(), 1);
      // the page closes that menu by the press, and its own tool does not open it again
      await press(COLORS);
      assert.deepEqual([await opened(), await t.page.evaluate(() => presses.splice(0).length)], [0, 1]);
      await press(COLORS);
      assert.equal(await opened(), 1);
      // another tool does what it does at once
      await press(BOLD);
      assert.deepEqual((await t.log()).filter(([what]) => what === 'run'), [['run', BOLD]]);
      await same(t, 'after the presses');
    }
  },

  async 'a menu that is clicked in a menu has the keyboard, and one Escape closes one'() {
    const t = await open();
    await t.toDocument();
    await t.click('file');
    await t.click(RECENT);
    assert.equal((await surfacesOf(t, 'menu')).length, 2);
    await t.press('Escape');
    assert.equal((await surfacesOf(t, 'menu')).length, 1);
    await t.press('Escape');
    assert.equal((await surfacesOf(t, 'menu')).length, 0);
    assert.equal(await t.focused(), 'doc');
  },

  async 'the font of the app is that of the labels in Material, and is told'() {
    const t = await open(), font = () => t.page.evaluate(() => views[0].font());
    const width = async () => { const r = await t.there(COPY); return r.right - r.left; };
    const [before, narrow] = [await font(), await width()];
    assert.match(before.family, /^"Roboto",.*sans-serif$/);
    await t.page.evaluate(() => views[0].setLook({ theme: 'material', dark: false, family: '"Courier New"' }));
    await t.frame();
    assert.ok(await width() > narrow, 'it is written with it');
    assert.equal((await font()).faces[0], 'Courier New');
    await t.page.evaluate(() => views[0].setLook({ theme: 'winui', dark: false, family: '"Courier New"' }));
    assert.match((await font()).faces[0], /^Segoe UI/);
    const tokens = await t.page.evaluate(() => views[0].tokens());
    assert.match(tokens['uui.color.text'], /^#[0-9a-f]{6}$/i);
    assert.ok(Object.keys(tokens).length > 100);
  },

  async 'a menu of the app opens at its tool'() {
    const t = await open();
    await t.toDocument();
    await t.log();
    const tool = await t.there(COLORS);
    await t.click(COLORS);
    const [, told] = await t.log();
    assert.deepEqual([told[0], told[1], told[3]], ['open', COLORS - PLACE, false]);
    assert.ok(Math.abs(told[2].left - tool.left) < 2 && Math.abs(told[2].bottom - tool.bottom) < 2, 'the anchor is where the tool is');
    assert.equal(await t.focused(), 'doc');
    await t.page.keyboard.type('+');
    assert.equal(await t.written(), 'Text+ of the document.', 'its keys are not taken: they are of the app');
    await t.page.evaluate(() => views[0].hostClosed());
    await t.frame();
    await same(t, 'closed again');
  },

  async 'what the app has opens beside an entry, as the pointer comes, and the menu stays'() {
    const t = await open({ ribbon: false });
    // a menu of the page: a button that closes it, and Escape
    await t.page.evaluate(() => {
      menus[SPACING] = [{ n: ENTRY + 7, label: 'Single', enabled: true }, { n: ENTRY + 8, label: 'Colours', enabled: true, beside: true }];
      window.shut = () => { const el = get('own'); if (el) { el.remove(); views[0].hostClosed(); } };
      make({
        onOpen(place, anchor, keyboard, beside) {
          log.push(['open', place - ENTRY, beside, keyboard, anchor.getBoundingClientRect().toJSON()]);
          const el = get('layer').appendChild(document.createElement('button'));
          Object.assign(el, { id: 'own', className: 'uo-menu', textContent: 'Red' });
          const r = anchor.getBoundingClientRect();
          el.style.cssText = `position:fixed;z-index:1000;left:${r.right}px;top:${r.top}px;width:80px;height:60px;`;
          el.onkeydown = (e) => { if (e.key === 'Escape') shut(); };
          if (keyboard) el.focus();
        },
        onShut(place) { log.push(['shut', place - ENTRY]); shut(); },
      });
    });
    await t.toDocument();
    await t.click(SPACING);
    await t.log();
    const entry = await t.there(ENTRY + 8);
    await t.hover(ENTRY + 8);
    let [[what, n, beside, keyboard, at]] = await t.log();
    assert.deepEqual([what, n, beside, keyboard], ['open', 8, true, false]);
    assert.ok(at.left < entry.left && at.right > entry.right - 2 && at.top <= entry.top && at.bottom >= entry.bottom - 1, JSON.stringify([at, entry]));
    await t.page.mouse.click(entry.x, entry.y);
    await t.page.mouse.move(at.right + 20, at.top + 20, { steps: 4 });
    await t.frame();
    assert.deepEqual([await t.log(), await t.layers(), await t.focused()], [[], 'menu ', 'doc'], 'a press on the entry, and the way to what is beside it, change nothing');
    await t.hover(ENTRY + 7);
    assert.deepEqual([await t.log(), await t.page.evaluate(() => get('own'))], [[['shut', 8]], null]);
    await t.press('Escape');
    // the keyboard goes there, and one Escape comes back to the entry
    await t.page.evaluate(() => root.querySelector(`[data-n="${SPACING}"]`).focus());
    await t.press('Enter', 'ArrowDown', 'ArrowRight');
    assert.equal(await t.focused(), 'own');
    await t.press('Escape');
    assert.deepEqual([await t.focused(), await t.layers()], [ENTRY + 8, 'menu ']);
    await t.press('Escape');
    assert.deepEqual([await t.focused(), await t.layers()], [SPACING, '']);
    // a press outside closes both
    await t.click(SPACING);
    await t.hover(ENTRY + 8);
    await t.log();
    await t.page.mouse.click(700, 500);
    await t.frame();
    assert.deepEqual([await t.log(), await t.layers()], [[['shut', 8]], '']);
    assert.deepEqual(t.errors, []);
    await same(t, 'after it');
  },

  async 'the pointer crosses other entries on its way to a submenu, and a font that arrives leaves it open'() {
    const t = await open();
    await t.click(FILE_TAB);
    const entry = await t.there(RECENT);
    await t.page.mouse.move(entry.right - 30, entry.y);
    await t.frame();
    const last = await t.there(MORE);
    // over the entries below, and slowly
    for (let i = 1; i <= 12; i++) {
      await t.page.mouse.move(entry.right - 30 + (last.x - entry.right + 30) * i / 12, entry.y + (last.bottom - 3 - entry.y) * i / 12);
      await t.page.waitForTimeout(25);
    }
    await t.frame();
    assert.ok(await t.at(REPORT), 'it is still open');
    await t.page.evaluate(() => engine.fontsChanged());
    await t.frame();
    assert.ok(await t.at(REPORT) && await t.at(NEW), 'and with another font');
    await same(t, 'after it');
    // where the pointer rests is where it goes
    await t.page.mouse.move(entry.right - 30, entry.y);
    await t.page.mouse.move(entry.right - 26, entry.bottom + 30, { steps: 3 }); // past the line below it
    await t.page.waitForTimeout(600);
    await t.frame();
    assert.equal(await t.at(REPORT), null);
    assert.deepEqual(t.errors, []);
  },

  async 'a page from right to left has the ribbon turned over'() {
    for (const theme of ['material', 'w9x']) {
      const t = await open({ look: { theme } }), places = async () => Promise.all([PASTE, BOLD, 'view'].map(t.there));
      const before = await places(), width = await t.page.evaluate(() => document.getElementById('host').getBoundingClientRect()).then((r) => r.left + r.right);
      await t.page.evaluate((theme) => { document.documentElement.dir = 'rtl'; views[0].setLook({ theme, dark: false, rtl: true }); }, theme);
      await t.frame();
      for (const [i, r] of (await places()).entries()) assert.ok(Math.abs(r.left - (width - before[i].right)) < 1.5 && Math.abs(r.top - before[i].top) < 1.5, JSON.stringify([r, before[i]]));
      await shown(t, ['strip'], theme);
      await t.click(FILE_TAB);
      await t.hover(RECENT);
      assert.ok((await t.there(REPORT)).right < (await t.there(RECENT)).left + 12, 'a submenu opens to the left');
      await same(t, theme);
      await t.click(REPORT);
      assert.deepEqual((await t.log()).filter(([what]) => what === 'pick'), [['pick', 21]]);
      assert.deepEqual(t.errors, []);
    }
  },

  async 'the letters drawn on something dark are as heavy as those of the page beside them'() {
    const t = await open({ look: { theme: 'winui', dark: true } });
    const weight = await t.page.evaluate(() => {
      const pen = Object.assign(document.createElement('canvas'), { width: 300, height: 60 }).getContext('2d', { willReadFrequently: true });
      const sum = (data) => data.reduce((all, v, i) => all + (i % 4 === 3 ? v : 0), 0);
      const { family, size } = views[0].font(), { functions } = engine.text, memory = engine.ex.memory, at = engine.call('uui_input', 60000);
      const told = new TextEncoder().encode(family + ',uui-light'), out = {};
      for (const [name, faces, ink] of [['light', told, '#fff'], ['dark', told.slice(0, -10), '#000']]) {
        new Uint8Array(memory.buffer, at, faces.length).set(faces);
        const font = functions.font_open(at, faces.length, size * 64, 400, 0);
        let ours = 0, page = 0;
        for (const c of 'Table') {
          functions.glyph(font, c.codePointAt(0), at + 1024, 50000, at);
          const [, , w, h] = new Int32Array(memory.buffer, at, 5);
          ours += new Uint8Array(memory.buffer, at + 1024, w * h).reduce((a, b) => a + b, 0);
          pen.clearRect(0, 0, 300, 60);
          [pen.font, pen.fillStyle] = [`400 ${size}px ${family}`, ink];
          pen.fillText(c, 20, 40);
          page += sum(pen.getImageData(0, 0, 300, 60).data);
        }
        out[name] = [ours, page];
      }
      return out;
    });
    for (const [name, [ours, page]] of Object.entries(weight)) assert.ok(ours > 0 && Math.abs(ours - page) < page * 0.02, `${name}: ${ours} and ${page}`);
  },

  async 'a slot keeps what is in it, wherever it goes'() {
    // the group of the font is a button with a panel here
    const t = await open({ box: [0, 0, 330, 690] });
    assert.deepEqual((await t.log()).filter(([what]) => what === 'slot'), [], 'it is out of sight');
    const group = await t.page.evaluate(() => { const r = root.querySelector('[role=button][data-g="home/text"], [data-g="home/text"] [role=button]').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; });
    await t.page.mouse.click(...group);
    await t.frame();
    assert.equal(await t.layers(), 'panel');
    const field = await t.there(FONT);
    await t.page.mouse.click(field.x, field.y);
    assert.equal(await t.focused(), 'slot 4', 'a press on it is its own');
    await t.press('Control+a');
    await t.page.keyboard.type('Verdana');
    await t.update({ op: 'on', n: BOLD, v: false });
    assert.equal(await t.focused(), 'slot 4', 'a change of the ribbon leaves the focus in it');
    assert.equal(await t.layers(), 'panel');
    await t.click(BORDERS);
    assert.equal(await t.layers(), 'menu panel', 'a menu of the panel');
    await t.page.mouse.click(field.x - 20, field.y);
    await t.frame();
    assert.equal(await t.layers(), 'panel', 'a press on the slot closes the menu that is over its panel');
    await t.press('Escape');
    assert.equal(await t.layers(), '', 'and Escape in it the panel');
    // wide again, and as toolbars
    await t.page.addStyleTag({ content: '#host { width: 980px !important; }' });
    await t.frame();
    const value = () => t.page.evaluate(() => { const el = root.querySelector('input[data-slot]'); return [el.value, el.isConnected, Math.round(el.getBoundingClientRect().width)]; });
    assert.deepEqual(await value(), ['Verdana', true, 150]);
    await t.update({ op: 'form', v: 1 });
    assert.deepEqual(await value(), ['Verdana', true, 110]);
    const styles = (await t.log()).filter(([what, n]) => what === 'slot' && n === STYLES - PLACE).map(([, , how]) => how);
    assert.ok(styles.some((how) => how && !how.small && how.count >= 2) && styles.at(-1).small, JSON.stringify(styles));
    assert.deepEqual(t.errors, []);
  },

  async 'a chord does not edit the document behind a menu, nor is one of the browser'() {
    const t = await open();
    await t.toDocument();
    await t.click('file');
    await t.page.evaluate(() => { window.left = []; addEventListener('keydown', (e) => setTimeout(() => left.push([e.key, e.defaultPrevented])), true); });
    // AltGr, as Windows gives it
    const cdp = await t.page.context().newCDPSession(t.page);
    await cdp.send('Input.dispatchKeyEvent', { type: 'keyDown', modifiers: 3, key: '@', text: '@', code: 'KeyQ', windowsVirtualKeyCode: 81 });
    await t.press('Control+Backspace', 'Control+Delete', 'Control+b', 'Control+z', 'Control+s', 'Control+a', 'Control+x');
    assert.equal(await t.page.evaluate(() => get('doc').innerHTML), 'Text of the document.');
    assert.equal(await t.layers(), 'menu ');
    const left = (await t.page.evaluate(() => left)).filter(([key]) => key !== 'Control');
    assert.equal(left.length, 8);
    assert.deepEqual(left.filter(([, prevented]) => !prevented), []);
    await t.press('Escape', 'Control+b');
    assert.deepEqual(t.errors, []);
  },

  async 'the focus that leaves a panel by one of its slots closes it'() {
    const t = await open({ box: [0, 0, 330, 690] });
    const field = () => t.page.evaluate(() => root.querySelector('input[data-slot]').focus());
    const panel = async () => {
      await t.toDocument();
      await t.page.mouse.click(...await groupButton(t));
      await t.frame();
      await field();
      assert.deepEqual([await t.layers(), await t.focused()], ['panel', 'slot 4']);
    };
    // as a font box does with Enter
    await panel();
    await t.toDocument();
    await t.frame();
    assert.equal(await t.layers(), '');
    await t.page.keyboard.type('xyz');
    assert.equal(await t.written(), 'Textxyz of the document.');
    // with the keyboard, back from the first thing of the panel
    await panel();
    await t.press('Shift+Tab');
    assert.equal(await t.layers(), '');
    assert.notEqual(await t.focused(), 'BODY');
    // a menu of the app that opens from the slot is a part of it
    await panel();
    await t.page.evaluate(() => { const el = root.appendChild(document.createElement('div')); el.className = 'uo-menu'; el.style.position = 'fixed'; el.appendChild(document.createElement('button')).id = 'of-the-app'; el.firstChild.focus({ preventScroll: true }); });
    await t.frame();
    assert.deepEqual([await t.layers(), await t.focused()], ['panel', 'of-the-app']);
    assert.deepEqual(t.errors, []);
  },

  async 'Escape in a slot gives the focus back to where it came from'() {
    for (const moves of [false, true]) {
      const t = await open({ box: [0, 0, 330, 690], moves });
      const rest = async () => { await t.page.waitForFunction(() => !engine.beating && !views[0].telling, null, { timeout: 5000 }); await t.page.waitForTimeout(60); };
      const group = () => t.page.evaluate(() => { const el = root.activeElement; return el && [el.getAttribute('role'), el.dataset.g].join(' '); });
      // the ribbon had it
      await t.page.evaluate(() => { document.activeElement?.blur(); root.querySelector('[role=button][data-g="home/text"], [data-g="home/text"] [role=button]').focus(); });
      const from = await group();
      await t.press('Enter');
      await rest();
      await t.press('Shift+Tab');
      assert.equal(await t.focused(), 'slot 4');
      await t.press('Escape');
      await rest();
      assert.deepEqual([await t.layers(), await group()], ['', from], 'the button of the panel');
      // and here the document
      await t.toDocument();
      await t.page.mouse.click(...await groupButton(t));
      await rest();
      const field = await t.there(FONT);
      await t.page.mouse.click(field.x, field.y);
      assert.equal(await t.focused(), 'slot 4');
      await t.press('Escape');
      await rest();
      assert.deepEqual([await t.layers(), await t.focused()], ['', 'doc']);
      assert.deepEqual(t.errors, []);
    }
  },

  async 'a press on a loose toolbar leaves the focus in the field of another'() {
    const t = await open({ form: 1 });
    await carry(t, 'Text', 200, 300);
    await carry(t, 'Editing', 200, 450);
    const press = async (name) => { const r = await handle(t, name); await t.page.mouse.click(r.x, r.y); await t.frame(); return (await surfacesOf(t, 'bar')).map((s) => s.key).join(); };
    assert.equal(await press('Text'), 'bar:home/edit,bar:home/text');
    await t.page.evaluate(() => root.querySelector('input[data-slot]').focus());
    assert.equal(await press('Editing'), 'bar:home/text,bar:home/edit', 'the other goes in front');
    assert.equal(await t.focused(), 'slot 4');
    const order = await t.page.evaluate(() => Array.from(views[0].surfaces.all.values()).filter((s) => s.kind === 'bar').map((s) => Array.from(get('layer').children).indexOf(s.el)));
    assert.ok(order[0] < order[1], 'and is painted there');
  },

  async 'Tab stops at a slot that is the first thing of its toolbar or panel'() {
    const walk = async (t, keys, until) => {
      const path = [];
      for (let i = 0; i < 16 && path.at(-1) !== until; i++) {
        await t.press(keys);
        path.push(await t.focused());
      }
      return path;
    };
    const bars = await open({ form: 1 });
    await bars.page.focus('#before');
    const there = await walk(bars, 'Tab', 'doc'), at = there.indexOf('slot 4');
    assert.ok(at > 0 && there[at + 1] === ITALIC, there.join(', '));
    // and back, past what the slots of a toolbar have after its tool
    const back = await walk(bars, 'Shift+Tab', 'before');
    assert.deepEqual([back.at(-1), back.indexOf('slot 4') - back.indexOf(ITALIC)], ['before', 1], back.join(', '));

    const t = await open({ box: [0, 0, 330, 690] });
    await t.page.evaluate(() => root.querySelector('[role=button][data-g="home/text"], [data-g="home/text"] [role=button]').focus());
    await t.press('Enter');
    await t.page.waitForTimeout(80);
    assert.deepEqual([await t.layers(), await t.focused()], ['panel', ITALIC]);
    const round = await walk(t, 'Tab', 'slot 4');
    assert.deepEqual(round, ['slot 4']);
    await t.press('Tab');
    assert.deepEqual([await t.layers(), await t.focused()], ['panel', ITALIC], 'it goes round in the panel');
    assert.deepEqual([...bars.errors, ...t.errors], []);
  },

  async 'a press that ended where nobody saw it is over'() {
    const t = await open({ form: 1 });
    // the message of the browser takes the button that goes up
    t.page.on('dialog', async (dialog) => { await t.page.mouse.up(); await dialog.accept(); });
    const from = await handle(t, 'Text');
    await t.page.mouse.move(from.x, from.y);
    await t.page.mouse.down();
    await slide(t, from, { x: 400, y: 400 });
    await t.page.evaluate(() => { setTimeout(() => alert('Now'), 0); });
    await t.page.waitForTimeout(100);
    await t.page.mouse.move(420, 420);
    await t.frame();
    const place = async () => { const [bar] = await surfacesOf(t, 'bar'); return bar ? [bar.left, bar.top] : null; }, first = await place();
    await slide(t, { x: 420, y: 420 }, { x: 600, y: 500 });
    assert.deepEqual([await place(), await t.page.evaluate(() => views[0].input.pressed)], [first, false], 'it does not go along with the pointer');
    await t.click(BOLD);
    assert.ok((await t.log()).some(([what, n]) => what === 'run' && n === BOLD), 'and the ribbon goes on');
    assert.deepEqual(t.errors, []);
  },

  async 'a menu of the app that fails to open does not leave the ribbon waiting'() {
    const t = await open({ ribbon: false });
    await t.page.evaluate(() => { make({ onOpen: () => { throw new Error('open'); } }); });
    await t.toDocument();
    await t.click(COLORS);
    assert.match(t.errors.splice(0).join(), /^Error: open/);
    await t.click('file');
    await t.page.keyboard.type('abc');
    assert.deepEqual([await t.layers(), await t.written()], ['menu ', 'Text of the document.']);
  },

  async 'a second finger is nothing to the first'() {
    const t = await open({ form: 1 });
    const cdp = await t.page.context().newCDPSession(t.page);
    await cdp.send('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 });
    const touch = async (type, ...points) => { await cdp.send('Input.dispatchTouchEvent', { type, touchPoints: points.map(([id, x, y]) => ({ id, x, y })) }); await t.frame(); };
    const bold = await t.there(BOLD), italic = await t.there(ITALIC), file = await t.there('file');
    await t.log();
    await touch('touchStart', [1, bold.x, bold.y]);
    await touch('touchStart', [1, bold.x, bold.y], [2, italic.x, italic.y]);
    await touch('touchEnd', [1, bold.x, bold.y]);
    await touch('touchEnd');
    assert.deepEqual((await t.log()).filter(([what]) => what === 'run'), [['run', BOLD]]);
    const from = await handle(t, 'Text');
    await touch('touchStart', [1, from.x, from.y]);
    for (let i = 1; i <= 4; i++) await touch('touchMove', [1, from.x + 50 * i, from.y + 80 * i]);
    await touch('touchStart', [1, from.x + 200, from.y + 320], [2, file.x, file.y]);
    assert.equal((await surfacesOf(t, 'bar')).length, 1, 'it is still carried');
    await touch('touchEnd', [1, from.x + 200, from.y + 320]);
    await touch('touchMove', [1, from.x + 220, from.y + 330]);
    await touch('touchEnd');
    assert.equal((await surfacesOf(t, 'bar')).length, 1);
    assert.deepEqual((await t.log()).filter(([what]) => what === 'ask' || what === 'places').map(([what]) => what), ['places']);
    assert.deepEqual(t.errors, []);
  },

  async 'Escape takes a tip away with the pointer over its tool'() {
    const t = await open();
    await t.toDocument();
    await t.hover(BOLD);
    await t.page.waitForFunction(() => views[0].surfaces.all.has('tip'), null, { timeout: 5000 });
    await t.press('Escape');
    assert.equal((await t.surfaces()).length, 1);
    assert.equal(await t.focused(), 'doc');
    await t.page.waitForTimeout(1500);
    assert.equal((await t.surfaces()).length, 1, 'and it does not come back by itself');
  },

  async 'a press in a frame of the page closes what is open'() {
    const t = await open();
    await t.page.evaluate(() => new Promise((ready) => {
      const el = document.createElement('iframe');
      el.style.cssText = 'position:absolute;left:0;top:300px;width:300px;height:200px;';
      el.srcdoc = '<p>Another document';
      el.onload = ready;
      get('view').appendChild(el);
    }));
    await t.toDocument();
    await t.click('file');
    await t.page.mouse.click(250, 450);
    await t.frame();
    assert.deepEqual([await t.layers(), (await t.surfaces()).length], ['', 1]);
    assert.deepEqual(t.errors, []);
  },

  async 'what is in a slot beside the menu of a tab takes the pointer and the keyboard'() {
    const t = await open({ form: 1 });
    await t.toDocument();
    await t.click('home');
    const line = async (name) => {
      const r = await t.page.evaluate((name) => { const r = Array.from(root.querySelectorAll('[role=menuitem]')).filter((el) => el.getAttribute('aria-label') === name || el.textContent === name).pop().getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; }, name);
      await t.page.mouse.click(...r);
      await t.frame();
    };
    await line('Text');
    await line('Font');
    const kinds = async () => (await t.surfaces()).map((s) => s.kind).join();
    assert.equal(await kinds(), 'strip,menu,menu,panel');
    const field = await t.there(FONT);
    await t.page.mouse.click(field.x, field.y);
    await t.frame();
    assert.deepEqual([await kinds(), await t.focused()], ['strip,menu,menu,panel', 'slot 4']);
    await t.press('Control+a');
    await t.page.keyboard.type('Verdana');
    assert.deepEqual([await t.page.evaluate(() => root.querySelector('input[data-slot]').value), await kinds()], ['Verdana', 'strip,menu,menu,panel']);
    // a press on the document is still outside
    await t.page.mouse.click(500, 650);
    await t.frame();
    assert.equal(await kinds(), 'strip');
    assert.deepEqual(t.errors, []);
  },

  async 'a long menu goes round with the wheel'() {
    const t = await open();
    await t.page.evaluate((entry) => { menus[SPACING] = Array.from({ length: 80 }, (_, i) => ({ n: entry + 100 + i, label: 'Line ' + i, enabled: true })); }, ENTRY);
    await t.click(SPACING);
    const first = await t.there(ENTRY + 100);
    await t.page.mouse.move(first.x, first.y + 60);
    await t.page.mouse.wheel(0, 300);
    await t.page.waitForTimeout(60);
    await t.frame();
    const now = await t.at(ENTRY + 100);
    assert.ok(!now || now.top < first.top - 100, 'it went up');
    assert.equal(await t.layers(), 'menu ');
    assert.equal(await t.page.evaluate(() => get('view').scrollTop), 0, 'and the page did not');
    await same(t, 'after the wheel');
  },

  async 'a canvas that lost its image is painted again'() {
    const t = await open();
    await t.click('file');
    const empty = await t.page.evaluate(async () => {
      const all = Array.from(views[0].surfaces.all.values(), (s) => s.canvas), blank = (c) => !c.getContext('2d').getImageData(0, 0, c.width, c.height).data.some(Boolean);
      for (const c of all) c.getContext('2d').clearRect(0, 0, c.width, c.height);
      const before = all.map(blank);
      all[0].dispatchEvent(new Event('contextrestored'));
      await new Promise(requestAnimationFrame);
      await new Promise(requestAnimationFrame);
      return [before, all.map(blank)];
    });
    assert.deepEqual(empty, [[true, true], [false, false]]);
    await same(t, 'painted again');
  },

  async 'the display may change its scale while it runs'() {
    const t = await open({ look: { theme: 'winui' } });
    const cdp = await t.page.context().newCDPSession(t.page);
    const { width, height } = await t.page.evaluate(() => ({ width: innerWidth, height: innerHeight }));
    // as the zoom of the browser does: a window of the same size has less room
    for (const dpr of [1.5, 1]) {
      await cdp.send('Emulation.setDeviceMetricsOverride', { width: Math.round(width / dpr), height: Math.round(height / dpr), deviceScaleFactor: dpr, mobile: false });
      // The emulation may give the size first and then the scale, without telling of it as a display does.
      await t.page.waitForFunction((dpr) => devicePixelRatio === dpr, dpr, { timeout: 5000 });
      await t.page.evaluate(() => { dispatchEvent(new Event('resize')); });
      await t.page.waitForFunction((dpr) => { const c = views[0].surfaces.get('strip').canvas; return devicePixelRatio === dpr && c.width === Math.round(c.getBoundingClientRect().width * dpr) && !engine.beating; }, dpr, { timeout: 5000 });
      await same(t, 'at ' + dpr);
      await t.click('file');
      assert.equal((await surfacesOf(t, 'menu')).length, 1);
      await same(t, 'a menu at ' + dpr);
      await t.press('Escape');
    }
    assert.deepEqual(t.errors, []);
  },

  async 'the look may change, with the colours of the app'() {
    const t = await open(), pixel = () => t.page.evaluate(() => Array.from(views[0].surfaces.get('strip').canvas.getContext('2d').getImageData(2, 2, 1, 1).data).slice(0, 3));
    const look = async (look) => { await t.page.evaluate((look) => views[0].setLook(look), look); await t.frame(); await same(t, JSON.stringify(look)); return pixel(); };
    const light = await pixel(), dark = await look({ theme: 'material', dark: true });
    assert.ok(light[0] > 200 && dark[0] < 60, `${light} and ${dark}`);
    assert.deepEqual(await look({ theme: 'material', dark: false, tokens: { 'uui.color.window': '#123456' } }), [0x12, 0x34, 0x56]);
    assert.deepEqual(await look({ theme: 'material', dark: false }), light, 'a token that is not given again is that of the theme');
    for (const { id } of await t.page.evaluate(() => engine.themes)) await look({ theme: id, dark: false });
    assert.match(await t.page.evaluate(() => { try { views[0].setLook({ theme: 'none', dark: false }); return ''; } catch (why) { return String(why); } }), /RangeError/);
  },

  async 'two ribbons, and one that goes leaves nothing'() {
    const t = await open({ form: 1 });
    await t.page.evaluate(() => {
      const second = root.insertBefore(document.createElement('div'), get('view'));
      second.id = 'second';
      make({ container: second, look: { theme: 'w9x' } });
    });
    await carry(t, 'Text', 300, 480);
    await t.click('file'); // of the second one: the last in the page
    const left = await t.page.evaluate(() => {
      const said = [views.map((v) => v.layers().menu)];
      views[1].destroy();
      said.push([get('second').childNodes.length, get('layer').childElementCount]);
      views[0].destroy();
      views[0].destroy();
      said.push([get('bar').childNodes.length, get('layer').childElementCount, engine.views.size, engine.dead]);
      return said;
    });
    assert.deepEqual(left, [[false, true], [0, 1], [0, 0, 0, false]]);
    await t.page.mouse.click(300, 480);
    await t.press('Escape', 'a');
    // and a hundred of them do not make the memory grow
    const grown = await t.page.evaluate(() => {
      const size = () => engine.ex.memory.buffer.byteLength, round = () => { for (let i = 0; i < 25; i++) { const view = make({ look: { theme: engine.themes[i % engine.themes.length].id } }); view.update([{ op: 'form', v: 1 }]); view.destroy(); } views.length = 0; };
      round();
      const before = size();
      round(); round(); round();
      return size() - before;
    });
    assert.equal(grown, 0);
    assert.deepEqual(t.errors, []);
  },

  async 'the memory of five popups'() {
    for (const dpr of [1, 2]) for (const theme of ['material', 'winui', 'w9x']) {
      const t = await open({ dpr, box: [0, 0, 330, 690 / dpr], look: { theme } });
      const cdp = await t.page.context().newCDPSession(t.page);
      await cdp.send('Performance.enable');
      const measure = async () => {
        await cdp.send('HeapProfiler.collectGarbage');
        const { metrics } = await cdp.send('Performance.getMetrics');
        const [module, canvases] = await t.page.evaluate(() => [engine.ex.memory.buffer.byteLength, Array.from(views[0].surfaces.all.values()).reduce((sum, { canvas }) => sum + canvas.width * canvas.height * 4, 0)]);
        return [module, canvases, metrics.find((m) => m.name === 'JSHeapUsedSize').value];
      };
      const before = await measure();
      await t.page.evaluate((entry) => {
        const deep = (i) => [{ n: entry + 200 + i, label: 'Level ' + i, enabled: true, submenu: i < 3 ? deep(i + 1) : undefined }, { n: entry + 300 + i, label: 'Another line of ' + i, enabled: true }];
        menus[BORDERS] = deep(0);
      }, ENTRY);
      await t.page.evaluate(() => { const el = root.querySelector('[role=button][data-g="home/text"], [data-g="home/text"] [role=button]'); el.click(); });
      await t.frame();
      await t.click(BORDERS);
      for (let i = 0; i < 3; i++) await t.click(ENTRY + 200 + i);
      const popups = (await t.surfaces()).length - 1, after = await measure(), kb = (n) => Math.round(n / 1024);
      assert.equal(popups, 5, `${theme} at ${dpr}`);
      console.log(`     ${theme} at ${dpr}: module ${kb(before[0])} KB, with five popups ${kb(after[0])} KB; canvases ${kb(before[1])} and ${kb(after[1])} KB; heap of the script ${kb(before[2])} and ${kb(after[2])} KB`);
      assert.ok(after[0] < 8 << 20, 'the module takes less than 8 MB');
      await same(t, `${theme} at ${dpr}, five popups`);
    }
  },
};

/** The middle of the button that the group Text is where there is little room. */
const groupButton = (t) => t.page.evaluate(() => { const r = root.querySelector('[role=button][data-g="home/text"], [data-g="home/text"] [role=button]').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; });

/** The handle that a toolbar is carried by, by the name of its group. */
const handle = (t, name) => t.page.evaluate((name) => {
  const r = root.querySelector(`[aria-label="Move ${name}"]`).getBoundingClientRect();
  return { x: r.x + r.width / 2, y: r.y + r.height / 2 };
}, name);

async function slide(t, from, to) {
  for (let i = 1; i <= 8; i++) await t.page.mouse.move(from.x + ((to.x - from.x) * i) / 8, from.y + ((to.y - from.y) * i) / 8);
  await t.frame();
}

async function carry(t, name, x, y) {
  const from = await handle(t, name);
  await t.page.mouse.move(from.x, from.y);
  await t.page.mouse.down();
  await slide(t, from, { x, y });
  await t.page.mouse.up();
  await t.frame();
}

async function pictures(folder) {
  mkdirSync(folder, { recursive: true });
  for (const theme of ['material', 'winui', 'w9x']) for (const dpr of [1, 1.25]) {
    const t = await open({ dpr, look: { theme } }), shot = (what) => t.page.screenshot({ path: join(folder, `${theme}-${dpr}-${what}.png`) });
    await shot('ribbon');
    await t.click('file');
    await t.click(RECENT);
    await shot('menus');
    await t.press('Escape', 'Escape');
    await t.update({ op: 'form', v: 1 });
    await carry(t, 'Text', 260, 380);
    await t.click(BORDERS);
    await shot('toolbars');
  }
}

const only = process.env.UUI_ONLY ?? '';
let failed = 0, ran = 0;
for (const [name, test] of Object.entries(tests)) {
  if (!name.includes(only)) continue;
  ran++;
  const from = performance.now();
  try {
    await test();
    console.log(`ok   ${name} (${((performance.now() - from) / 1000).toFixed(1)} s)`);
  } catch (error) {
    failed++;
    console.log(`FAIL ${name}\n${error.stack}`);
  }
  for (const context of contexts.splice(0)) await context.close().catch(() => {});
}
if (process.env.UUI_SHOTS) await pictures(resolve(process.env.UUI_SHOTS));
for (const browser of browsers.values()) await browser.close();
server.close();
console.log(failed ? `${failed} of ${ran} tests failed` : `${ran} tests passed`);
process.exitCode = failed || !ran ? 1 : 0;
