// SPDX-License-Identifier: MPL-2.0
// The host over a module that is not compiled: what it is told, in which order, and what the page has after it.
import assert from 'node:assert/strict';
import { afterEach, test } from 'node:test';
import { Node, document, errors, fire, picture, window } from './page.mjs';
import { Module, surface } from './module.mjs';
import { start } from '../src/engine.js';

const views = [];
afterEach(() => {
  views.splice(0).forEach((v) => v.destroy());
  while (document.childNodes.length) document.childNodes[0].remove();
  picture();
  window.devicePixelRatio = 1;
  assert.deepEqual(errors.splice(0), []);
  assert.equal(document.listeners + window.listeners, 0, 'a listener stayed in the page');
});

const description = { name: 'R', form: 0, locked: false, tab: '', places: '', firstPlaces: '', docks: ['top'], loose: true, tabs: [{ id: 'h', label: 'H', groups: [] }] };

async function ribbon(set = () => {}, more = {}) {
  const module = new Module(), log = [], slots = new Map();
  set(module);
  const engine = await start('', module.make);
  const container = document.appendChild(new Node('div')), layer = document.appendChild(new Node('div')), doc = document.appendChild(new Node('div'));
  const say = (name) => (...values) => { assert.equal(engine.busy, false, name + ' ran inside a call'); log.push([name, ...values]); };
  const options = {
    container, layer, area: () => ({ left: 0, width: 800, bottom: 600 }), look: { theme: 'material', dark: false, accent: '#0000ff' }, lang: 'en', words: {}, description,
    iconPath: (name) => (name === 'none' ? null : 'M' + name), ask: () => null,
    slot: (n) => { const el = new Node('input'); el.stops = true; slots.set(n, el); return el; },
    ...Object.fromEntries(['slotShown', 'onRun', 'onPick', 'onOpen', 'onShut', 'onTab', 'onForm', 'onLock', 'onPlaces', 'onHeight'].map((name) => [name, say(name)])),
    ...more,
  };
  const make = () => { const v = engine.createRibbon(options); views.push(v); return v; };
  return { module, engine, log, container, layer, doc, slots, options, view: make(), make };
}

const line = (node, role, rect, more = {}) => ({ node, depth: 0, rect, role, surface: 'strip', ...more });
// the element of a line, by its node and item
const el = (view, key) => Array.from(document.all()).find((e) => e.id === view.mirror.uid + key);
const attrs = (e) => Object.fromEntries(Array.from(e.attributes).filter(([name]) => name.startsWith('aria-') || name === 'role'));
const place = (e) => [e.style.left, e.style.top, e.style.width, e.style.height].map(parseFloat);
const again = (module) => { module.due = true; };

test('it is painted and measured when it is made', async () => {
  window.devicePixelRatio = 1.25;
  const { module, view, log, container } = await ribbon((m) => { m.frame.surfaces[0].rect = [0, 0, 1000, 100]; });
  const made = module.calls.find((c) => c[0] === 'uui_new');
  assert.deepEqual(made.slice(1), [1000, 750, 81920, 0, 0, 0x0000ff]);
  assert.deepEqual(log, [['onHeight', 80, 24, 120]]);
  assert.equal(view.el.parentNode, container);
  assert.equal(view.el.style.height, '80px');
  const { canvas } = view.surfaces.get('strip');
  assert.deepEqual([canvas.width, canvas.height, canvas.pen.put], [1000, 100, [[0, 0, 2, 1, [0, 0, 0, 0]]]]);
  assert.deepEqual(module.took('uui_paint'), [['uui_paint', 0, 1]]);
});

test('what is refused is told, and leaves nothing behind', async () => {
  const make = (set, more) => ribbon(set, more).then(() => assert.fail('it was made'), (why) => why.message);
  assert.match(await make((m) => { m.error = 'no such op'; m.on.uui_new = () => -1; }), /no such op/);
  assert.match(await make((m) => { m.on.uui_new = () => { throw new Error('unreachable'); }; }), /stopped/);
  assert.match(await make(undefined, { look: { theme: 'nothing', dark: false } }), /no theme nothing/);
  await assert.rejects(start('', async () => ({ ...new Module().ex, uui_abi: () => 2 })), /version 2/);
  assert.equal(Array.from(document.all()).filter((e) => e.tag === 'canvas').length, 0);
});

test('a change is one call, and is painted in the next picture', async () => {
  const { module, view } = await ribbon();
  module.took();
  view.update([]);
  assert.equal(module.calls.length, 0);
  module.on.uui_state = () => { again(module); return 0; };
  view.update([{ op: 'on', n: 5, v: true }, { op: 'enabled', n: 6, v: false }]);
  assert.deepEqual(module.took('uui_tick', 'uui_state', 'uui_paint').map((c) => c[0]), ['uui_tick', 'uui_state']);
  assert.equal(module.given.at(-1)[1].length, 3 + 6 + 6);
  assert.equal(picture(), 1);
  assert.deepEqual(module.took('uui_paint', 'uui_end').map((c) => c[0]), ['uui_paint', 'uui_end']);
  assert.equal(picture(), 0, 'nothing moves any more');
  module.on.uui_state = () => { module.error = 'there is no 9'; return -1; };
  assert.throws(() => view.update([{ op: 'on', n: 9, v: true }]), /there is no 9/);
});

test('a surface is on whole pixels of the display, and goes when the module lets it go', async () => {
  window.devicePixelRatio = 1.25;
  const { module, view, layer } = await ribbon();
  view.el.rect = { left: 10.3, top: 5, width: 800, height: 80 };
  module.frame.surfaces = [
    surface('strip', 'strip', [0, 0, 1000, 100], { dirty: false }),
    surface('bar:h/g', 'bar', [100, 200, 200, 230], { opacity: 51, offset: [5, 0] }),
    surface('line', 'line', [0, 100, 1000, 102]), surface('layer:1', 'menu', [-20, 30, 80, 130], { light: true }), surface('tip', 'tip', [0, 0, 10, 10], { leaving: true }),
  ];
  again(module);
  view.relayout();
  // 10.3 and 5 are 12.875 and 6.25 pixels: the corner is at 13 and 6
  assert.deepEqual(place(view.surfaces.get('strip').el).slice(0, 2).map((v) => Math.round(v * 1e6) / 1e6), [0.1, -0.2]);
  const [bar, drop, menu, tip] = ['bar:h/g', 'line', 'layer:1', 'tip'].map((key) => view.surfaces.get(key).el);
  assert.deepEqual(layer.childNodes, [bar, drop, menu, tip]);
  assert.deepEqual(place(bar), [(13 + 100) / 1.25, (6 + 200) / 1.25, 80, 24]);
  assert.deepEqual(place(menu), [(13 - 20) / 1.25, 36 / 1.25, 80, 80]);
  assert.deepEqual([bar, drop, menu, tip].map((e) => e.style.zIndex), ['970', '975', '980', '981']);
  assert.deepEqual([bar, drop, menu, tip].map((e) => e.style.pointerEvents), ['auto', 'none', 'auto', 'none']);
  assert.deepEqual([bar.style.opacity, bar.style.transform], ['0.2', 'translate(4px,0px)']);

  module.took();
  module.frame.surfaces.splice(3, 2);
  module.frame.surfaces[1].dirty = false;
  module.frame.surfaces[2].rect = [0, 100, 1000, 103];
  again(module);
  view.setLook({ theme: 'w9x', dark: false });
  assert.deepEqual(layer.childNodes, [bar, drop]);
  assert.deepEqual(module.took('uui_look', 'uui_paint'), [['uui_look', 81920, 1, 0, -1], ['uui_paint', 2, 1]], 'only the one that changed its size');
});

test('the bar that is raised is not the element that moves', async () => {
  const bar = (key) => surface(key, 'bar', [0, 0, 10, 10]);
  const { module, view, layer } = await ribbon((m) => m.frame.surfaces.push(bar('bar:a'), bar('bar:b'), bar('bar:c')));
  const [a, b, c] = ['bar:a', 'bar:b', 'bar:c'].map((key) => view.surfaces.get(key).el), other = layer.insertBefore(new Node('div'), b), moved = [];
  const insert = layer.insertBefore;
  layer.insertBefore = (e, at) => { moved.push(e); return insert.call(layer, e, at); };
  module.frame.surfaces = [module.frame.surfaces[0], bar('bar:b'), bar('bar:c'), bar('bar:a')];
  again(module);
  view.setLook(view.options.look);
  assert.deepEqual(layer.childNodes.filter((e) => e !== other), [b, c, a]);
  assert.deepEqual(moved, [b, c]);
});

test('a press tells the module and leaves the focus where it is', async () => {
  const { module, view, doc, log, layer } = await ribbon((m) => m.frame.surfaces.push(surface('layer:1', 'menu', [0, 100, 50, 200])));
  doc.focus();
  module.took();
  module.on.uui_cursor = () => 7;
  module.on.uui_pointer = (_, kind) => { if (kind === 1) module.events.push({ e: 'run', n: 5 }, { e: 'pick', n: 0x40000000 }); };
  const { canvas } = view.surfaces.get('layer:1'), at = { clientX: 12.6, clientY: 120, ctrlKey: true };
  assert.equal(fire(canvas, 'pointerdown', at).defaultPrevented, true);
  assert.equal(fire(canvas, 'mousedown', at).defaultPrevented, true);
  assert.equal(document.activeElement, doc);
  assert.equal(view.el.captured, 1, 'the strip has the pointer, which stays when the surface goes');
  assert.deepEqual(module.took('uui_pointer'), [['uui_pointer', 0, 12, 120, 0, 2], ['uui_pointer', 1, 12, 120, 1, 2]]);
  assert.deepEqual(log.slice(1), [['onRun', 5], ['onPick', 0x40000000]]);
  assert.equal(layer.childNodes[0].style.cursor, 'move');
  fire(canvas, 'pointerleave', { relatedTarget: doc });
  assert.deepEqual(module.took('uui_pointer'), [], 'while it is held it does not leave');
  fire(view.el, 'pointerup', at);
  fire(view.el, 'pointerdown', { ...at, timeStamp: 100, button: 2 });
  fire(view.el, 'pointercancel', at);
  assert.deepEqual(module.took('uui_pointer').map((c) => [c[1], c[4]]), [[2, 0], [0, 0], [4, 2], [3, 0], [2, 0]]);
  // each input is after its room and the clock
  fire(view.el, 'wheel', { deltaY: 3, deltaMode: 1 });
  const names = module.calls.map((c) => c[0]);
  assert.deepEqual(names.slice(names.indexOf('uui_room'), names.indexOf('uui_wheel') + 1), ['uui_room', 'uui_tick', 'uui_wheel']);
  assert.deepEqual(module.took('uui_wheel')[0], ['uui_wheel', 0, 0, 60]);
});

test('the page hears the mousedown of a press before the module has the press', async () => {
  const { module, view } = await ribbon((m) => m.frame.surfaces.push(surface('layer:1', 'menu', [0, 100, 50, 200])));
  const { canvas } = view.surfaces.get('layer:1'), told = [];
  const hear = (e) => told.push(['mousedown', e.button, module.took('uui_pointer').length]);
  document.addEventListener('mousedown', hear, true);
  const down = () => module.took('uui_pointer').map((c) => c[1]);
  module.took();
  // that of a mouse comes by itself
  const e = fire(canvas, 'pointerdown', { pointerType: 'mouse' });
  assert.deepEqual([e.defaultPrevented, told, down()], [false, [], []]);
  assert.equal(fire(canvas, 'mousedown').defaultPrevented, true);
  assert.deepEqual([told.splice(0), down()], [[['mousedown', 0, 0]], [0, 1]]);
  fire(view.el, 'pointerup', { pointerType: 'mouse' });
  assert.deepEqual(down(), [2]);
  // that of a finger would come when it is up
  assert.equal(fire(canvas, 'pointerdown', { pointerType: 'touch', button: 0 }).defaultPrevented, true);
  assert.deepEqual([told.splice(0), down()], [[['mousedown', 0, 0]], [0, 1]]);
  fire(view.el, 'pointerup', { pointerType: 'touch' });
  // a page that keeps it to itself does not take the press away
  module.took();
  fire(canvas, 'pointerdown', { pointerType: 'mouse' });
  fire(view.el, 'pointermove', { pointerType: 'mouse', buttons: 1 });
  assert.deepEqual(down(), [0, 1, 0]);
  fire(view.el, 'pointerup', { pointerType: 'mouse' });
  document.removeEventListener('mousedown', hear);
});

test('a menu of the app that closes by a press on its own tool is not opened again by it', async () => {
  const { module, view, log } = await ribbon();
  const { canvas } = view.surfaces.get('strip');
  let open = false;
  const opened = () => { module.events.push({ e: 'open', place: 0x10000001, rect: [0, 0, 9, 9], surface: 'strip', keyboard: false }); open = true; };
  // as the ribbon does: a press on the tool whose menu is open only closes its look
  module.on.uui_pointer = (_, kind) => { if (kind === 1) { if (open) open = false; else opened(); } };
  module.on.uui_host_closed = () => { open = false; };
  const close = () => view.hostClosed(); // the menu of the page
  document.addEventListener('mousedown', close, true);
  const press = () => { log.length = 0; fire(canvas, 'pointerdown', { pointerType: 'mouse' }); fire(canvas, 'mousedown'); fire(view.el, 'pointerup', { pointerType: 'mouse' }); return log.filter(([what]) => what === 'onOpen').length; };
  assert.deepEqual([press(), view.hostOpen], [1, true]);
  assert.deepEqual([press(), view.hostOpen, open], [0, false, false]);
  // on another tool, that one opens and stays
  assert.equal(press(), 1);
  module.on.uui_pointer = (_, kind) => { if (kind === 1) opened(); };
  assert.deepEqual([press(), view.hostOpen, open], [1, true, true]);
  document.removeEventListener('mousedown', close);
});

test('the colours and the font of the look are told, and the app gives its family', async () => {
  const { module, view } = await ribbon();
  assert.deepEqual(view.tokens(), { 'uui.color.text': '#101010', 'uui.size.tool': '30' });
  assert.deepEqual(view.font(), { family: '"My Sans",system-ui,"Roboto",sans-serif', faces: ['My Sans', 'system-ui', 'Roboto'], size: 14, line: 20, weight: 400 });
  const given = () => module.given.splice(0).filter(([name]) => name === 'uui_family').map(([, bytes]) => new TextDecoder().decode(bytes));
  assert.deepEqual(given(), []);
  const look = { theme: 'material', dark: false };
  view.setLook({ ...look, family: 'Inter, "Open Sans"' });
  view.setLook({ ...look, dark: true, family: 'Inter, "Open Sans"' });
  view.setLook(look);
  assert.deepEqual(given(), ['Inter, "Open Sans"', '']);
});

test('what is larger than its surface is cut to it', async () => {
  const { view } = await ribbon((m) => { m.access = [line(1, 'group', [0, 0, 800, 600], { name: 'Ribbon' }), line(2, 'tablist', [0, 0, 800, 30], { depth: 1, name: 'Tabs' })]; });
  const [all, tabs] = Array.from(view.mirror.nodes.values(), ({ el }) => [el.style.left, el.style.top, el.style.width, el.style.height]);
  assert.deepEqual([all, tabs], [['0px', '0px', '800px', '100px'], ['0px', '0px', '800px', '30px']]);
});

test('while something is open its keys do not reach the document', async () => {
  const { module, view, doc } = await ribbon();
  const heard = [];
  doc.addEventListener('keydown', (e) => heard.push(e.key));
  module.took();
  fire(doc, 'keydown', { key: 'a' });
  assert.deepEqual([heard.splice(0), module.calls.length], [['a'], 0]);
  module.bits = 1;
  view.relayout(); // no news: the layers are asked after an input
  view.wake();
  view.settle(false);
  assert.deepEqual(view.layers(), { menu: true, panel: false });
  module.took();
  const down = (key, more) => fire(doc, 'keydown', { key, ...more }).defaultPrevented;
  module.on.uui_key = (_, code) => (code === 1 ? 2 : code === 5 ? 1 : 0);
  assert.deepEqual([down('ArrowRight'), down('a'), down(' '), down('F5'), down('r', { ctrlKey: true }), down('@', { ctrlKey: true, altKey: true }), down('Shift')], [true, true, true, false, true, true, false], 'a chord would edit it too');
  assert.deepEqual(heard.splice(0), ['Shift']);
  assert.deepEqual(module.took('uui_key', 'uui_char').map((c) => c.slice(0, 3)), [['uui_key', 5, 0], ['uui_char', 97], ['uui_key', 1, 0], ['uui_char', 32], ['uui_key', 105, 0], ['uui_key', 1114, 2]]);
  // a menu of the app over it has the keys
  const menu = document.appendChild(new Node('div'));
  menu.className = 'uo-menu';
  down('Escape');
  assert.deepEqual([heard.splice(0), module.took('uui_key')], [['Escape'], []]);
});

test('what closes leaves the focus on no tool, when the page never gave it to one', async () => {
  const { module, view } = await ribbon();
  const { el } = view.surfaces.get('strip');
  const settle = () => { picture(); return module.took('uui_blur').length; };
  module.on.uui_pointer = (_, kind) => { if (kind === 1) module.bits = 1; };
  fire(el, 'pointerdown', { button: 0, pointerId: 1, clientX: 5, clientY: 5 });
  fire(view.el, 'pointerup', { button: 0, pointerId: 1, clientX: 5, clientY: 5 });
  assert.equal(settle(), 0, 'it is open');
  module.on.uui_key = () => { module.bits = 0; return 1; };
  fire(document, 'keydown', { key: 'Escape' });
  assert.equal(settle(), 1);
  fire(document, 'keydown', { key: 'a' });
  assert.equal(settle(), 0, 'once');
  // the focus of the page is in the ribbon: it stays
  module.bits = 1;
  view.update([{ op: 'on', n: 1, v: true }]);
  view.mirror.inside = true;
  module.bits = 0;
  view.update([{ op: 'on', n: 1, v: false }]);
  assert.equal(settle(), 0);
});

test('a drag goes back with Escape', async () => {
  const { module, view, doc } = await ribbon();
  fire(view.el, 'pointerdown');
  module.took();
  fire(doc, 'keydown', { key: 'Escape' });
  assert.deepEqual(module.took('uui_key'), [['uui_key', 2, 0]]);
});

test('a press or a scroll outside closes what is open', async () => {
  const { module, view, doc } = await ribbon((m) => { m.bits = 3; m.frame.surfaces.push(surface('layer:1', 'panel', [0, 100, 50, 200], { light: true })); m.frame.slots.push({ n: 20, surface: 'layer:1', rect: [0, 100, 20, 120], small: false, count: 0 }, { n: 21, surface: 'strip', rect: [0, 0, 20, 20], small: false, count: 0 }); });
  view.settle(true);
  const closed = (target, type = 'pointerdown') => { module.took(); fire(target, type); return module.took('uui_dismiss').map((c) => c.slice(1)); };
  const dialog = document.appendChild(new Node('div'));
  dialog.className = 'x uo-dialog';
  assert.deepEqual(closed(doc), [[3, 0]]);
  assert.deepEqual(closed(view.surfaces.get('layer:1').canvas), []);
  assert.deepEqual(closed(dialog), []);
  assert.deepEqual(closed(view.live.get(20)), [[3, 1]], 'a slot in the panel closes only what is over it');
  assert.deepEqual(closed(view.live.get(21)), [[3, 0]], 'and one in the strip all');
  assert.deepEqual(closed(doc, 'scroll'), [[3, 0]]);
  assert.deepEqual(closed(view.live.get(20), 'scroll'), []);
  view.el.rect = { left: 0, top: -40, width: 800, height: 100 };
  fire(doc, 'scroll');
  assert.equal(view.surfaces.get('layer:1').el.style.top, '60px', 'it went along with the strip');
  module.bits = 0;
  view.dismiss('panels');
  assert.deepEqual(closed(doc), []);
  assert.deepEqual(view.layers(), { menu: false, panel: false });
});

test('a slot is inside the element of its line, and the app is told of it', async () => {
  const { module, view, log, slots } = await ribbon((m) => {
    m.frame.surfaces.push(surface('bar:h/g', 'bar', [300, 300, 400, 330]));
    m.frame.slots = [{ n: 20, surface: 'strip', rect: [110, 40, 170, 60], small: false, count: 3 }];
    m.access = [line(1, 'tabpanel', [0, 30, 800, 100], { name: 'H' }), line(1, 'group', [100, 30, 200, 100], { item: 9, depth: 1, name: 'G', group: 'h/g' }), line(1, 'group', [110, 40, 170, 60], { item: 1, depth: 2, name: 'Size', n: 20 })];
  });
  const slot = slots.get(20), box = slot.parentNode;
  assert.equal(box, el(view, '1-1'));
  assert.equal(box.parentNode, el(view, '1-9'));
  assert.deepEqual(place(box), [10, 10, 60, 20]);
  assert.deepEqual(log.slice(1), [['slotShown', 20, { small: false, count: 3 }]]);

  // nothing of it is for the module
  fire(slot, 'pointermove');
  assert.deepEqual([fire(slot, 'pointerdown').defaultPrevented, fire(slot, 'mousedown').defaultPrevented, fire(slot, 'keydown', { key: 'Enter' }).defaultPrevented], [false, false, false]);
  module.took();
  fire(view.el, 'pointermove');
  fire(slot, 'pointermove');
  fire(slot, 'pointermove');
  assert.deepEqual(module.took('uui_pointer').map((c) => c[1]), [0, 3], 'the pointer left, once');
  module.bits = 2;
  view.settle(false);
  module.took();
  fire(slot, 'keydown', { key: 'a' });
  fire(slot, 'keydown', { key: 'Escape' });
  assert.deepEqual(module.took('uui_key', 'uui_char'), [['uui_key', 2, 0]]);

  // a frame moves it before the lines are asked for again
  log.length = 0;
  module.frame.slots[0].rect = [120, 40, 160, 60];
  module.frame.slots[0].count = 2;
  view.told = performance.now();
  again(module);
  view.draw(false);
  assert.deepEqual([slot.parentNode === box, place(box), log], [true, [20, 10, 40, 20], [['slotShown', 20, { small: false, count: 2 }]]]);

  // to a toolbar, where there is no line for it, and away
  module.frame.slots[0] = { n: 20, surface: 'bar:h/g', rect: [310, 305, 350, 325], small: true, count: 0 };
  module.access.pop();
  again(module);
  view.draw(false);
  assert.equal(view.surfaces.of(slot).key, 'bar:h/g');
  assert.deepEqual(place(slot.parentNode), [10, 5, 40, 20]);
  module.frame.slots = [];
  again(module);
  view.draw(false);
  assert.deepEqual([slot.parentNode, log.slice(1), view.spares.size], [null, [['slotShown', 20, { small: true, count: 0 }], ['slotShown', 20, null]], 0]);
});

test('each role has what ARIA lets it have', async () => {
  const at = [0, 0, 10, 10];
  const { view, module } = await ribbon((m) => {
    m.access = [
      line(1, 'tablist', [0, 0, 800, 30], { stop: true, active: 1, vertical: false }),
      line(1, 'tab', [0, 0, 60, 30], { item: 0, depth: 1, name: 'File', selected: false, popup: 'menu', expanded: false, position: [1, 2], tab: 'f' }),
      line(1, 'tab', [60, 0, 120, 30], { item: 1, depth: 1, name: 'Home', selected: true, position: [2, 2], tab: 'h' }),
      line(1, 'button', [120, 0, 140, 30], { item: 2, depth: 1, name: 'More tabs' }),
      line(2, 'toolbar', [800, 0, 850, 30], { name: 'R', checked: 'true', stop: true }),
      line(2, 'button', at, { item: 0, depth: 1, name: 'Bold', checked: 'mixed', shortcut: 'Ctrl+B', n: 5, disabled: true, description: 'Makes it bold' }),
      line(2, 'checkbox', at, { item: 1, depth: 1, name: 'Ruler', checked: 'false', expanded: true }),
      line(2, 'group', at, { item: 2, depth: 1, name: 'Align', group: 'h/a' }), line(2, 'radio', at, { item: 3, depth: 2, name: 'Left', checked: 'true' }),
      line(3, 'menu', at, { name: 'M', stop: true, active: 0 }), line(3, 'menuitem', at, { item: 0, depth: 1, name: 'A', checked: 'true' }), line(3, 'separator', at, { item: 1, depth: 1, vertical: false }),
      line(4, 'listbox', at, { name: 'L', stop: true, active: 0, multiselect: true }), line(4, 'option', at, { item: 0, depth: 1, name: 'One', selected: true }),
      line(5, 'tooltip', at, { name: 'Bold (Ctrl+B)' }), line(6, 'status', at, { item: 0, live: 'polite' }), line(7, 'img', at), line(8, 'dialog', at, { name: 'D', value: 'v' }),
      line(9, 'button', at, { surface: 'layer:9', name: 'not seen' }),
    ];
  });
  const is = (key, want, text = '') => { const e = el(view, key); assert.deepEqual([attrs(e), e.textContent], [want, text], key); };
  is('1', { role: 'tablist', 'aria-orientation': 'horizontal' });
  is('1-0', { role: 'tab', 'aria-label': 'File', 'aria-selected': 'false', 'aria-haspopup': 'menu', 'aria-expanded': 'false', 'aria-posinset': '1', 'aria-setsize': '2' });
  is('1-1', { role: 'tab', 'aria-label': 'Home', 'aria-selected': 'true', 'aria-posinset': '2', 'aria-setsize': '2' });
  is('1-2', { role: 'button', 'aria-label': 'More tabs' });
  is('2', { role: 'toolbar', 'aria-label': 'R' });
  is('2-0', { role: 'button', 'aria-label': 'Bold', 'aria-pressed': 'mixed', 'aria-keyshortcuts': 'Control+B', 'aria-disabled': 'true', 'aria-description': 'Makes it bold' });
  is('2-1', { role: 'checkbox', 'aria-label': 'Ruler', 'aria-checked': 'false', 'aria-expanded': 'true' });
  is('2-2', { role: 'radiogroup', 'aria-label': 'Align' });
  is('2-3', { role: 'radio', 'aria-label': 'Left', 'aria-checked': 'true' });
  is('3-0', { role: 'menuitemcheckbox', 'aria-label': 'A', 'aria-checked': 'true' });
  is('3-1', { role: 'separator', 'aria-orientation': 'horizontal' });
  is('4-0', { role: 'option', 'aria-label': 'One', 'aria-selected': 'true' });
  is('5', { role: 'tooltip' }, 'Bold (Ctrl+B)');
  is('6-0', { role: 'status', 'aria-live': 'off' });
  is('7', {});
  is('8', { role: 'dialog', 'aria-label': 'D, v' });
  assert.equal(el(view, '9'), undefined);
  // a list of tabs has only tabs inside: what else it has goes next to it, before what comes after
  const strip = view.surfaces.get('strip');
  assert.equal(el(view, '1-2').parentNode, strip.el);
  assert.deepEqual(strip.el.childNodes.slice(0, 4), [strip.canvas, el(view, '1-2'), el(view, '1'), el(view, '2')]);
  assert.deepEqual(['data-tab', 'data-g', 'data-n'].map((name, i) => el(view, ['1-1', '2-2', '2-0'][i]).getAttribute(name)), ['h', 'h/a', '5']);
  assert.deepEqual(place(el(view, '2')), [750, 0, 50, 30], 'what is out of the surface does not make the page wider');
  // Tab comes to the current item where the items have the focus
  assert.deepEqual(['1', '1-0', '1-1', '2', '3', '3-0', '4', '4-0'].map((k) => el(view, k).getAttribute('tabindex')), [null, '-1', '0', '0', null, '0', '0', null]);

  // only a message that is new is told
  const said = () => view.mirror.regions.polite.textContent;
  assert.equal(said(), '');
  const same = el(view, '2-0');
  Object.assign(module.access[15], { name: 'At the top' });
  Object.assign(module.access[5], { n: 6, name: 'Italic' });
  view.describe();
  assert.equal(said(), 'At the top');
  assert.notEqual(el(view, '2-0'), same, 'another command is another element');
});

test('the keyboard goes through the mirror', async () => {
  const at = [0, 0, 10, 10];
  const bar = (focused) => [line(2, 'toolbar', at, { stop: true, active: 1, focused }), line(2, 'button', at, { item: 0, depth: 1, name: 'A' }), line(2, 'button', at, { item: 1, depth: 1, name: 'B', popup: 'menu' })];
  const { module, view, doc, slots } = await ribbon((m) => {
    m.access = [...bar(), line(2, 'group', at, { item: 2, depth: 1, n: 20 })];
    m.frame.slots = [{ n: 20, surface: 'strip', rect: at, small: false, count: 0 }];
  });
  doc.focus();
  module.took();
  module.on.uui_do = () => { module.access = [...bar(true), module.access[3]]; };
  el(view, '2-1').focus();
  assert.deepEqual(module.took('uui_do'), [['uui_do', 2, 0, 0]]);
  assert.deepEqual([view.mirror.inside, document.activeElement], [true, el(view, '2-1')]);

  // the module moves the focus, and the page follows
  module.on.uui_key = () => { module.access[0].active = 0; return 1; };
  assert.equal(fire(document.activeElement, 'keydown', { key: 'ArrowLeft' }).defaultPrevented, true);
  assert.equal(document.activeElement, el(view, '2-0'));
  assert.deepEqual([el(view, '2-0'), el(view, '2-1')].map((e) => e.getAttribute('tabindex')), ['0', '-1']);

  // the next stop of Tab is what is in a slot after it
  module.on.uui_key = undefined;
  module.took();
  fire(document.activeElement, 'keydown', { key: 'Tab' });
  assert.equal(document.activeElement, slots.get(20));
  assert.deepEqual(module.took('uui_key', 'uui_blur'), [['uui_blur']]);

  // a menu opened with the keyboard: its line has the focus, and when it goes the tool has it back
  el(view, '2-1').focus();
  module.access[0].active = 1;
  module.bits = 1;
  module.frame.surfaces.push(surface('layer:1', 'list', at));
  module.access[0].focused = undefined;
  module.access.push(line(3, 'listbox', at, { surface: 'layer:1', stop: true, focused: true, active: 0 }), line(3, 'option', at, { surface: 'layer:1', item: 0, depth: 1, name: 'x' }));
  again(module);
  view.settle(true);
  assert.equal(document.activeElement, el(view, '3'));
  assert.equal(el(view, '3').getAttribute('aria-activedescendant'), el(view, '3-0').id);
  module.took();
  module.bits = 0;
  module.frame.surfaces.pop();
  module.access.splice(4);
  module.access[0].focused = true;
  again(module);
  view.settle(true);
  assert.equal(document.activeElement, el(view, '2-1'));
  assert.deepEqual(module.took('uui_blur'), []);

  // a screen reader presses without a pointer
  fire(el(view, '2-0'), 'click');
  assert.deepEqual(module.took('uui_do'), [['uui_do', 1, 1, 0]]);
  doc.focus();
  assert.deepEqual(module.took('uui_blur'), [['uui_blur']]);
  assert.equal(document.activeElement, doc);
});

test('a menu is asked for inside the call, and what cannot be is for the app', async () => {
  const lines = [{ n: 0x40000000, label: 'A', enabled: true, icon: 'bold' }];
  let answer = () => lines;
  const { module, engine, view, log } = await ribbon(undefined, { ask: (place) => answer(place) });
  const { app } = module.imports;
  assert.equal(app.ask(8, 1), -1, 'no ribbon has this number');
  const len = app.ask(7, 0x10000001);
  app.take(0);
  const tape = new Uint8Array(module.memory.buffer.slice(0, len));
  assert.deepEqual([tape.length, tape[2], tape[3], tape[9], tape[10]], [len, 3, 64, 0x00, 0xe0]);
  assert.equal(engine.iconOf('Mbold'), 0xe000, 'a path has one number');
  assert.equal(engine.iconOf('Mother'), 0xe001);
  answer = () => null;
  assert.equal(app.ask(7, 1), -1);

  // one that calls back is refused, and the module goes on
  answer = () => { view.update([{ op: 'on', n: 1, v: true }]); return lines; };
  module.on.uui_key = () => { module.events.push({ e: 'open', place: 0x10000001, rect: [10, 20, 40, 50], surface: 'strip', keyboard: true }); return app.ask(7, 0x10000001) < 0 ? 1 : 0; };
  log.length = 0;
  const e = fire(view.el, 'keydown', { key: 'Enter' });
  assert.equal(e.defaultPrevented, true);
  assert.match(errors.splice(0)[0].message, /was called from inside a call/);
  assert.equal(engine.dead, false);
  assert.deepEqual([log[0][0], log[0][1], log[0][3], place(log[0][2])], ['onOpen', 0x10000001, true, [10, 20, 30, 30]]);
  answer = () => null;
  fire(view.el, 'keydown', { key: 'Enter' });
  assert.equal(log[1][2], log[0][2], 'the same element for each place');
});

test('the menu of the app that takes the place of another does not close', async () => {
  const { module, view } = await ribbon(undefined, { onOpen: () => { if (view.wasOpen) view.hostClosed(); view.wasOpen = true; } });
  const open = () => { module.events.push({ e: 'open', place: 1, rect: [0, 0, 1, 1], surface: 'strip', keyboard: false }); view.settle(false); };
  open();
  open();
  assert.deepEqual([view.hostOpen, module.took('uui_host_closed')], [true, []]);
  view.hostClosed();
  view.hostClosed();
  assert.deepEqual([view.hostOpen, module.took('uui_host_closed')], [false, [['uui_host_closed']]]);
});

test('what opened beside an entry of a menu is not closed by a press on the ribbon, and closes when the module says so', async () => {
  const { module, view, log } = await ribbon();
  const { canvas } = view.surfaces.get('strip');
  const open = (place) => { module.events.push({ e: 'open', place, rect: [0, 0, 9, 9], surface: 'layer:1', keyboard: false, beside: true }); view.settle(false); };
  log.length = 0;
  open(0x40000005);
  const [what, place, anchor, keyboard, beside] = log[0];
  assert.deepEqual([what, place, keyboard, beside], ['onOpen', 0x40000005, false, true]);
  module.took();
  fire(canvas, 'pointerdown', { pointerType: 'mouse' });
  view.hostClosed(); // the page closed it by the mousedown all the same: the module hears it at once
  assert.equal(module.took('uui_host_closed').length, 1);
  fire(canvas, 'mousedown');
  fire(view.el, 'pointerup', { pointerType: 'mouse' });
  log.length = 0;
  open(0x40000009);
  assert.equal(log[0][2], anchor, 'the entries have other numbers each time, and one anchor for all');
  module.events.push({ e: 'shut', place: 0x40000009 });
  view.settle(false);
  assert.deepEqual([log[1], view.hostOpen], [['onShut', 0x40000009], false]);
  module.took();
  view.hostClosed();
  assert.deepEqual(module.took('uui_host_closed'), [], 'it knows already');
});

test('an error of the app stops nothing, and it may end the ribbon while it answers', async () => {
  const { module, view, log, options } = await ribbon();
  log.length = 0;
  options.onRun = () => { throw new Error('of the app'); };
  options.onForm = () => view.destroy();
  module.events = [{ e: 'run', n: 1 }, { e: 'tab', id: 'h' }, { e: 'lock', v: 1 }, { e: 'places', v: 'p' }, { e: 'form', v: 1 }, { e: 'run', n: 2 }];
  view.settle(true);
  assert.deepEqual(log, [['onTab', 'h'], ['onLock', true], ['onPlaces', 'p']]);
  assert.equal(errors.splice(0)[0].message, 'of the app');
  assert.equal(view.el.parentNode, null);
  assert.equal(module.calls.at(-1)[0], 'uui_free');
});

test('after an error of the module nothing is called again', async () => {
  const { module, engine, view, log, layer, make } = await ribbon((m) => m.frame.surfaces.push(surface('layer:1', 'menu', [0, 0, 5, 5])));
  const told = [], quiet = engine.onDead(() => told.push('taken away'));
  engine.onDead(() => { throw new Error('of who listens'); });
  engine.onDead((why) => { told.push(why.message); view.update([{ op: 'form', v: 1 }]); });
  quiet();
  assert.deepEqual([engine.dead, layer.childNodes.length], [false, 1]);
  module.on.uui_pointer = () => { throw new WebAssembly.RuntimeError('unreachable'); };
  module.took();
  fire(view.el, 'pointermove');
  assert.deepEqual([engine.dead, told, layer.childNodes.length], [true, ['unreachable'], 0]);
  assert.equal(errors.splice(0)[0].message, 'of who listens');
  assert.equal(module.calls.at(-1)[0], 'uui_pointer');
  const n = module.calls.length, before = log.length;
  fire(view.el, 'pointerdown');
  fire(view.el, 'keydown', { key: 'Enter' });
  view.update([{ op: 'form', v: 1 }]);
  view.setLook({ theme: 'w9x', dark: false });
  view.relayout();
  view.dismiss('all');
  view.hostClosed();
  engine.fontsChanged();
  picture();
  assert.equal(view.key({ key: 'F1', ctrlKey: true }), false);
  assert.deepEqual(view.layers(), { menu: false, panel: false });
  assert.throws(make, /stopped/);
  view.destroy();
  assert.deepEqual([module.calls.length, log.length], [n, before]);
});

test('a call from inside a call is refused, whoever makes it', async () => {
  const { module, engine } = await ribbon();
  let why = null;
  module.on.uui_layers = () => { try { engine.call('uui_layers', 7); } catch (e) { why = e; } };
  engine.call('uui_layers', 7);
  assert.match(why.message, /inside a call/);
  assert.equal(engine.dead, false);
});

test('Ctrl+F1 heard elsewhere, and no other key', async () => {
  const { module, view } = await ribbon();
  module.took();
  module.on.uui_key = () => 1;
  const key = (key, more) => { let prevented = false; return [view.key({ key, ...more, preventDefault() { prevented = true; } }), prevented]; };
  assert.deepEqual(key('Enter'), [false, false]);
  assert.deepEqual(key('F1'), [false, false]);
  assert.deepEqual(key('F1', { ctrlKey: true }), [true, true]);
  assert.deepEqual(module.took('uui_key'), [['uui_key', 101, 2]]);
});

test('the tokens of a look take the place of those before', async () => {
  const { module, view } = await ribbon(undefined, { look: { theme: 'material', dark: true, tokens: { 'md.a': '#ffffff', 'md.b': '4' } } });
  const given = () => module.given.splice(0).filter(([name]) => name === 'uui_token').map(([, bytes]) => new TextDecoder().decode(bytes));
  assert.deepEqual(given(), ['md.a: #ffffff', 'md.b: 4']);
  view.setLook({ theme: 'material', dark: false, tokens: { 'md.b': '5' } });
  assert.deepEqual(given(), ['md.a: ', 'md.b: 5']);
});

test('the size, the scale and a page that is not seen', async () => {
  let width = 800;
  const { module, view, options } = await ribbon(undefined, { area: () => ({ left: 0, width, bottom: 600 }) });
  const calls = () => module.took('uui_size', 'uui_look', 'uui_room');
  calls();
  view.relayout();
  assert.deepEqual(calls(), [], 'nothing changed');
  width = 500;
  fire(window, 'resize');
  assert.deepEqual(calls().slice(0, 2), [['uui_size', 500, 600], ['uui_room', 0, 0, 800, 600]]);
  window.devicePixelRatio = 2;
  view.relayout();
  assert.deepEqual(calls().slice(0, 2), [['uui_look', 131072, 0, 0, 255], ['uui_size', 1000, 1200]]);
  assert.equal(options.look.theme, 'material');
  width = 0;
  view.relayout();
  assert.deepEqual(calls().map((c) => c[0]), ['uui_room'], 'the last size stays');
  assert.equal(module.calls.length, 0);
});

test('how the look is told: dark, and from right to left', async () => {
  const { module, view } = await ribbon();
  module.took();
  for (const [look, how] of [[{ dark: true }, 1], [{ rtl: true }, 2], [{ dark: true, rtl: true }, 3], [{}, 0]]) {
    view.setLook({ theme: 'material', dark: false, ...look });
    assert.equal(module.took('uui_look').pop()[4 - 1], how);
  }
});

test('a font that arrives late opens every font again', async () => {
  const { module, engine } = await ribbon();
  module.took();
  engine.fontsChanged();
  assert.equal(module.took('uui_fonts').length, 1);
});

test('the surface with the focus never moves: the others go around it', async () => {
  const keys = ['a', 'b', 'c', 'd'], bar = (key) => surface('bar:' + key, 'bar', [0, 0, 10, 10]);
  const { module, view, layer } = await ribbon((m) => m.frame.surfaces.push(...keys.map(bar)));
  const of = (key) => view.surfaces.get('bar:' + key).el, field = of('b').appendChild(new Node('input'));
  let moved = [];
  const insert = layer.insertBefore;
  layer.insertBefore = (e, at) => { moved.push(e); return insert.call(layer, e, at); };
  field.focus();
  for (const order of ['bcda', 'cdab', 'dbca', 'abcd', 'badc', 'dcba']) {
    module.frame.surfaces = [module.frame.surfaces[0], ...order.split('').map(bar)];
    again(module);
    moved = [];
    view.setLook(view.options.look);
    assert.deepEqual(layer.childNodes, order.split('').map(of), order);
    assert.ok(!moved.includes(of('b')), order);
    assert.equal(document.activeElement, field, order);
  }
});

test('a press is of one pointer, and ends when it is seen that it is over', async () => {
  const { module, view } = await ribbon(), { canvas } = view.surfaces.get('strip');
  const took = () => module.took('uui_pointer').map((c) => c[1]);
  module.took();
  fire(canvas, 'pointerdown', { pointerId: 1 });
  assert.deepEqual(took(), [0, 1]);
  const second = fire(canvas, 'pointerdown', { pointerId: 2 });
  fire(canvas, 'pointermove', { pointerId: 2, buttons: 1 });
  fire(view.el, 'pointerup', { pointerId: 2 });
  fire(view.el, 'lostpointercapture', { pointerId: 2 });
  assert.deepEqual([took(), second.defaultPrevented, view.input.pressed], [[], true, true], 'another finger is nothing to it');
  fire(canvas, 'pointermove', { pointerId: 1, buttons: 1 });
  fire(view.el, 'pointerup', { pointerId: 1 });
  fire(view.el, 'lostpointercapture', { pointerId: 1 });
  assert.deepEqual(took(), [0, 2]);
  // nobody told that the button went up
  fire(canvas, 'pointerdown');
  fire(canvas, 'pointermove', { buttons: 0 });
  assert.deepEqual([took(), view.input.pressed], [[0, 1, 3, 2, 0], false]);
  fire(canvas, 'pointerdown');
  fire(view.el, 'lostpointercapture');
  assert.deepEqual([took(), view.input.pressed], [[0, 1, 3, 2], false]);
  fire(canvas, 'pointerdown');
  fire(canvas, 'pointerdown');
  assert.deepEqual([took(), view.input.pressed], [[0, 1, 3, 2, 0, 1], true]);
  fire(view.el, 'pointerup');
});

test('a menu of the app that failed to open is not waited for', async () => {
  const { module, view } = await ribbon(undefined, { onOpen: () => { throw new Error('open'); } });
  module.took();
  module.events.push({ e: 'open', place: 0x10000001, rect: [0, 0, 5, 5], surface: 'strip', keyboard: false });
  view.settle(true);
  assert.equal(errors.splice(0)[0].message, 'open');
  assert.deepEqual([view.hostOpen, module.took('uui_host_closed').length], [false, 1]);
});

test('from inside a call the ribbon is not changed by half', async () => {
  let answer = () => null;
  const { module, engine, view, container } = await ribbon(undefined, { ask: () => answer() });
  view.hostOpen = true;
  const { look } = view.options;
  module.on.uui_key = () => module.imports.app.ask(7, 1);
  for (const f of [() => view.destroy(), () => view.hostClosed(), () => view.setLook({ theme: 'w9x', dark: false }), () => view.relayout()]) {
    answer = f;
    fire(view.el, 'keydown', { key: 'Enter' });
    assert.match(errors.splice(0)[0].message, /inside a call/);
    assert.deepEqual([view.gone, view.hostOpen, view.options.look, engine.views.size], [false, true, look, 1]);
  }
  view.destroy();
  assert.deepEqual([container.childNodes.length, engine.views.size, module.took('uui_free').length], [0, 0, 1]);
});

test('a module that stops while it paints is told once, and the call ends well', async () => {
  const { module, engine, view } = await ribbon((m) => m.frame.surfaces.push(surface('layer:1', 'menu', [0, 0, 5, 5]), surface('layer:2', 'menu', [0, 0, 5, 5])));
  again(module);
  module.on.uui_paint = () => { throw new Error('unreachable'); };
  view.setLook(view.options.look);
  assert.deepEqual([engine.dead, Array.from(view.surfaces.all.keys())], [true, ['strip']]);
});

test('a look that there is not is refused, and the last one stays', async () => {
  const { module, view } = await ribbon(), { look } = view.options;
  assert.throws(() => view.setLook({ theme: 'none', dark: true }), RangeError);
  assert.equal(view.options.look, look);
  window.devicePixelRatio = 1.5;
  view.relayout();
  assert.deepEqual(module.took('uui_look'), [['uui_look', 98304, 0, 0, 255]]);
});

test('a slot that the app fails to give stays empty, and is asked for once', async () => {
  let asked = 0;
  const { module, view } = await ribbon((m) => { m.frame.slots = [{ n: 20, surface: 'strip', rect: [0, 0, 9, 9], small: false, count: 0 }]; }, { slot: () => { asked++; throw new Error('slot'); } });
  assert.deepEqual(errors.splice(0).map((why) => why.message), ['slot']);
  module.access = [line(1, 'button', [0, 0, 9, 9], { name: 'A', stop: true })];
  again(module);
  view.setLook(view.options.look);
  assert.equal(el(view, '1').getAttribute('tabindex'), '0', 'what comes after it is done');
  assert.equal(asked, 1);
});

test('Escape takes a tip away, and goes on', async () => {
  const { module, view, doc } = await ribbon((m) => m.frame.surfaces.push(surface('tip', 'tip', [0, 100, 50, 120])));
  module.took();
  module.on.uui_pointer = () => { module.frame.surfaces.pop(); again(module); };
  const e = fire(doc, 'keydown', { key: 'Escape' });
  assert.deepEqual([e.defaultPrevented, e.stopped, module.took('uui_pointer')], [false, false, [['uui_pointer', 3, -1, -1, 0, 0]]]);
  assert.equal(view.surfaces.has('tip'), false);
  fire(doc, 'keydown', { key: 'Escape' });
  assert.deepEqual(module.took('uui_pointer'), []);
});

test('a panel that has only a slot has its number, and is not its place', async () => {
  const { view, slots } = await ribbon((m) => {
    m.frame.surfaces.push(surface('layer:1', 'panel', [300, 100, 400, 140], { light: true }));
    m.frame.slots = [{ n: 20, surface: 'layer:1', rect: [305, 105, 395, 135], small: false, count: 0 }];
    m.access = [line(3, 'dialog', [300, 100, 400, 140], { surface: 'layer:1', n: 20 }), line(3, 'group', [305, 105, 395, 135], { surface: 'layer:1', item: 0, depth: 1, n: 20 })];
  });
  assert.equal(slots.get(20).parentNode, el(view, '3-0'));
  assert.deepEqual([place(el(view, '3')), place(el(view, '3-0'))], [[0, 0, 100, 40], [5, 5, 90, 30]]);
});
