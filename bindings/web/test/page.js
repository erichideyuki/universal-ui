// SPDX-License-Identifier: MPL-2.0
// The page of test.mjs: an editor in a shadow root, with a ribbon that has one of each kind of thing. What the ribbon says goes to
// `log`, and the tests use what is in `window`.
import { load } from '/dist/index.js';

const icons = {
  paste: 'M200-120v-680h160v-80h240v80h160v680H200Zm80-80h400v-520h-80v80H360v-80h-80v520Z',
  copy: 'M320-240v-640h480v640H320Zm80-80h320v-480H400v480ZM160-80v-640h80v560h400v80H160Z',
  cut: 'M200-120l240-360-240-360h100l180 270 180-270h100L520-480l240 360H660L480-390 300-120H200Z',
  bold: 'M280-160v-640h240q90 0 145 50t55 125q0 50-25 85t-60 50q45 15 75 55t30 100q0 80-60 128t-150 47H280Zm110-375h120q45 0 70-22t25-58q0-38-25-60t-70-22H390v162Zm0 275h135q50 0 78-26t28-66q0-42-28-67t-78-25H390v184Z',
  italic: 'M200-160v-100h160l120-440H320v-100h420v100H585L465-260h155v100H200Z',
  color: 'M320-320 440-800h80l120 480h-90l-27-110h-86l-27 110h-90Zm137-190h46l-23-100-23 100ZM160-200h640v80H160v-80Z',
  lines: 'M160-720v-80h640v80H160Zm0 200v-80h400v80H160Zm0 200v-80h640v80H160Zm0 200v-80h400v80H160Z',
  borders: 'M160-160v-640h640v640H160Zm80-80h200v-200H240v200Zm280 0h200v-200H520v200ZM240-520h200v-200H240v200Zm280 0h200v-200H520v200Z',
  find: 'M400-240q-117 0-198-81t-82-199q0-117 82-198t198-82q117 0 199 82t81 198q0 45-14 86t-38 76l212 212-68 68-212-212q-34 24-75 37t-85 13Zm0-90q79 0 134-55t56-135q0-79-56-134t-134-56q-80 0-135 56t-55 134q0 80 55 135t135 55Z',
  shape: 'M120-120v-560h560v560H120Zm80-80h400v-400H200v400Zm520-120v-80h80v-400H400v80h-80v-160h560v560H720Z',
  ...window.ICONS,
};

/** Numbers of the places, which the tests use too. */
const PLACE = 0x10000000, ENTRY = 0x40000000;
const FILE = PLACE, COLORS = PLACE + 1, BORDERS = PLACE + 2, SPACING = PLACE + 3, FONT = PLACE + 4, STYLES = PLACE + 5, LAYOUT = PLACE + 6;
Object.assign(window, { PLACE, ENTRY, FILE, COLORS, BORDERS, SPACING, FONT, STYLES, LAYOUT });

const tool = (n, label, icon, more = {}) => ({ n, kind: 'button', size: 0, icon, label, ...more });
const description = () => ({
  name: 'Ribbon', form: 0, locked: false, tab: 'home', places: '', firstPlaces: 'top=home%2Fclipboard,home%2Ftext,home%2Fstyles,home%2Fedit/view%2Fshow', docks: ['top'], loose: true,
  tabs: [
    { id: 'file', label: 'File', menu: FILE },
    { id: 'home', label: 'Home', groups: [
      { id: 'home/clipboard', label: 'Clipboard', icon: 'paste', launcher: 90, cells: [
        { large: tool(1, 'Paste', 'paste', { size: 2, shortcut: 'Ctrl+V' }) },
        { rows: [[tool(2, 'Cut', 'cut', { size: 1, enabled: false })], [tool(3, 'Copy', 'copy', { size: 1 })]] },
      ] },
      { id: 'home/text', label: 'Text', icon: 'bold', cells: [{ rows: [
        [{ place: FONT, label: 'Font', tall: false, base: 150, step: 0, least: 0, most: 0, small: 110 }, tool(9, 'Italic', 'italic', { kind: 'toggle' })],
        [tool(4, 'Bold', 'bold', { kind: 'toggle', on: true }), tool(5, 'Color', 'color', { kind: 'split', menu: COLORS, swatch: '#d03030' }), 'separator',
          tool(6, 'Borders', 'borders', { kind: 'split', menu: BORDERS }), tool(SPACING, 'Spacing', 'lines', { kind: 'drop', menu: SPACING })],
      ] }] },
      { id: 'home/styles', label: 'Styles', icon: 'lines', cells: [{ large: { place: STYLES, label: 'Styles', tall: true, base: 30, step: 72, least: 2, most: 5, small: 120 } }] },
      { id: 'home/edit', label: 'Editing', icon: 'find', cells: [{ rows: [[tool(7, 'Find', 'find', { size: 1 })], [tool(8, 'Select', 'shape', { size: 1 })]] }] },
    ] },
    { id: 'view', label: 'View', groups: [{ id: 'view/show', label: 'Show', icon: 'lines', cells: [{ rows: [[tool(10, 'Ruler', 'lines', { kind: 'check', size: 1, on: true })], [tool(11, 'Grid lines', 'borders', { kind: 'check', size: 1 })]] }] }] },
    { id: 'shape', label: 'Shape', hidden: true, groups: [{ id: 'shape/arrange', label: 'Arrange', icon: 'shape', cells: [{ large: tool(LAYOUT, 'Layout', 'shape', { kind: 'drop', size: 2, menu: LAYOUT }) }] }] },
  ],
});

const entry = (i, label, more = {}) => ({ n: ENTRY + i, label, enabled: true, ...more });
/** What each menu has; `null` is a menu of the app. */
const menus = window.menus = {
  [FILE]: [entry(1, 'New', { shortcut: 'Ctrl+N', icon: 'copy' }), entry(2, 'Open recent', { submenu: [entry(21, 'Report'), entry(22, 'More', { submenu: [entry(23, 'Letter'), entry(24, 'Budget')] })] }), { sep: true }, entry(3, 'Print', { enabled: false })],
  [COLORS]: null,
  [BORDERS]: [entry(4, 'All borders', { icon: 'borders', checked: true }), entry(5, 'No borders', { checked: false }), entry(6, 'Red', { swatch: '#d03030' })],
  [SPACING]: [entry(7, 'Single'), entry(8, 'Double')],
  [LAYOUT]: [entry(9, 'Front'), entry(10, 'Back')],
};

const root = document.getElementById('host').attachShadow({ mode: 'open' });
root.innerHTML = `<style>
  :host { display: grid; grid-template-rows: auto 1fr; }
  #view { overflow: auto; }
  #doc { min-height: 1500px; margin: 20px 40px; outline: none; font: 15px serif; }
  [data-slot] { box-sizing: border-box; min-width: 0; font: 12px sans-serif; }
  input[data-slot] { border: 1px solid #888; padding: 0 6px; }
  div[data-slot] { display: flex; overflow: hidden; border: 1px solid #888; background: #fff; }
  div[data-slot] button { flex: 1; border: 0; background: none; font: 12px serif; }
</style><div id="bar"></div><div id="view"><div id="doc" contenteditable="true" role="textbox" aria-label="Document">Text of the document.</div></div><div id="layer"></div>`;
const get = (id) => root.getElementById(id);

const log = window.log = [], views = window.views = [];
const slots = {
  [FONT]() {
    const el = document.createElement('input');
    el.value = 'Georgia';
    return el;
  },
  [STYLES]() {
    const el = document.createElement('div');
    for (const name of ['Normal', 'Title', 'Heading', 'Quote', 'Code']) el.appendChild(document.createElement('button')).textContent = name;
    return el;
  },
};

/** Makes a ribbon. `change` gets its description before it goes. */
window.make = ({ look = {}, change, container = get('bar'), ...options } = {}) => {
  const what = description();
  if (change) change(what);
  const view = engine.createRibbon({
    container, layer: get('layer'), area: () => document.getElementById('host').getBoundingClientRect(),
    look: { theme: 'material', dark: false, ...look }, lang: 'en', words: {}, description: what,
    iconPath: (name) => icons[name] || null,
    ask: (place) => { log.push(['ask', place - PLACE]); return menus[place] || null; },
    slot: (place) => { const el = slots[place](); el.dataset.slot = place - PLACE; el.setAttribute('aria-label', place === FONT ? 'Font name' : 'Styles'); return el; },
    slotShown: (place, how) => log.push(['slot', place - PLACE, how]),
    onRun: (n) => log.push(['run', n]), onPick: (n) => log.push(['pick', n - ENTRY]),
    onOpen: (place, anchor, keyboard) => log.push(['open', place - PLACE, anchor.getBoundingClientRect().toJSON(), keyboard]),
    onTab: (id) => log.push(['tab', id]), onForm: (form) => log.push(['form', form]), onLock: (on) => log.push(['lock', on]),
    onPlaces: (text) => log.push(['places', text]), onHeight: (height, tabs) => log.push(['height', height, tabs]),
    ...options,
  });
  views.push(view);
  return view;
};
Object.assign(window, { root, load, get });

if (!new URLSearchParams(location.search).has('wait')) {
  window.engine = await load();
  engine.onDead((why) => log.push(['dead', String(why)]));
}
window.ready = true;
