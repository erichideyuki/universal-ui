// SPDX-License-Identifier: MPL-2.0
// A module that is not compiled: it has the functions of the contract, remembers each call, and answers what a test tells it to.

const NAMES = `uui_abi uui_input uui_out uui_error uui_themes uui_new uui_free uui_state uui_look uui_token uui_tokens uui_family uui_font uui_size uui_room uui_fonts uui_tick uui_wake uui_moves
uui_request uui_picture uui_next uui_end uui_frame uui_paint uui_repaint uui_pointer uui_wheel uui_key uui_char uui_blur uui_active uui_cursor uui_do uui_layers uui_dismiss
uui_host_closed uui_events uui_access`.split(/\s+/);

const OUT = 4096, IN = 65536;

export class Module {
  constructor() {
    this.memory = new WebAssembly.Memory({ initial: 4 });
    this.calls = [];
    this.themes = [{ id: 'material', name: 'Material', dark: true }, { id: 'w9x', name: 'Windows 9x', dark: false }];
    this.frame = { top: 100, tabs: 30, most: 150, surfaces: [surface('strip', 'strip', [0, 0, 800, 100])], slots: [] };
    this.access = [];
    this.events = [];
    this.error = '';
    this.bits = 0;
    this.due = true;
    this.asked = false;
    this.moving = 0;
    this.given = []; // what came through uui_input, by the name of the function that used it
    /** What a function does besides: a test puts it here, and what it answers is the answer. */
    this.on = {};
    const own = {
      uui_abi: () => 1,
      uui_input: (len) => { this.len = len; return IN; },
      uui_out: () => OUT,
      uui_error: () => this.say(this.error),
      uui_themes: () => this.say(JSON.stringify(this.themes)),
      uui_new: () => 7,
      uui_token: () => 1,
      uui_tokens: () => this.say('uui.color.text: #101010\nuui.size.tool: 30\n'),
      uui_font: () => this.say('{"faces":["My Sans","system-ui","Roboto"],"size":14,"line":20,"weight":400}'),
      uui_tick: () => (this.due ? 1 : 0),
      uui_wake: () => -1,
      uui_moves: (_, on) => { this.moving = on; },
      uui_request: () => { const r = this.moving && !this.asked; this.asked = this.asked || Boolean(r); return r ? 1 : 0; },
      uui_picture: () => { this.asked = false; this.round = this.moving ? 1 : 0; return this.round; },
      uui_next: () => (this.round-- > 0 ? 7 : -1),
      uui_frame: () => { this.due = false; return this.say(JSON.stringify(this.frame)); },
      uui_paint: () => this.imports.page.put(0, 0, 0, 2, 1),
      uui_layers: () => this.bits,
      uui_events: () => this.say(JSON.stringify(this.events.splice(0))),
      uui_access: () => this.say(JSON.stringify(this.access)),
    };
    this.ex = { memory: this.memory };
    for (const name of NAMES) this.ex[name] = (...values) => {
      this.calls.push([name, ...values]);
      if (/^uui_(new|state|token|family)$/.test(name)) this.given.push([name, new Uint8Array(this.memory.buffer).slice(IN, IN + this.len)]);
      const more = this.on[name] && this.on[name](...values);
      return more !== undefined ? more : own[name] ? own[name](...values) : 0;
    };
    this.make = async (_, imports) => { this.imports = imports; return this.ex; };
  }

  say(text) {
    const bytes = new TextEncoder().encode(text);
    new Uint8Array(this.memory.buffer).set(bytes, OUT);
    return bytes.length;
  }

  /** The calls of some functions since the last time, without the number of the ribbon. */
  took(...names) {
    const all = this.calls.splice(0).filter(([name]) => names.includes(name)).map(([name, , ...values]) => [name, ...values]);
    return all;
  }
}

export const surface = (key, kind, rect, more = {}) => ({ key, kind, rect, solid: rect, light: false, leaving: false, opacity: 255, offset: [0, 0], dirty: true, ...more });
