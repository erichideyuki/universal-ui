'use strict';
// O app: dados, comandos e os componentes do Material escritos sobre os componentes comuns. O app não sabe em que
// tema está; o arranjo da tela (tela.js) é o que o dev definiu e não muda com o tema nem com o host.

const AVATAR = ['#8E4585', '#3D7A5C', '#A65A2A', '#3A6EA5', '#7A6A1F', '#6750A4'];
const MAILS = [
  { from: 'Dona Marta', ini: 'DM', time: '10:31', ago: 'há 10 min', unread: true, subject: 'Feijoada de sábado', to: 'Para mim, Zeca e Lia', msgs: [
    ['Dona Marta', 'DM', 'há 10 min', 'Tudo bem por aí? Ontem passei naquele restaurante de que você gosta e pedi a feijoada completa. Comendo, lembrei de você. Sábado eu faço uma aqui em casa: traga a farinha e a fome.']] },
  { from: 'Sofia Duarte', ini: 'SD', time: '10:21', ago: 'há 20 min', unread: true, subject: 'Clube do jantar', to: 'Para mim, Zeca e Lia', msgs: [
    ['Sofia Duarte', 'SD', 'há 20 min', 'Acho que chegou a hora de a gente experimentar aquela casa de massas nova do centro, a que não tem cardápio. Alguém tem outra sugestão para o clube do jantar desta semana? Estou muito curiosa com a ideia de um restaurante em que ninguém escolhe o próprio prato: pode ser divertido, pode ser um desastre, pode ser os dois :)\n\nSofia'],
    ['Eu', 'EK', 'há 4 min', 'Boa! Eu tinha esquecido desse lugar. Topo arriscar nesta semana e deixar o controle na mão da cozinha. Se der errado, a sobremesa é por minha conta.\n\nAlguém consegue reservar para as oito? Somos cinco, seis se o Zeca levar a irmã.'],
    ['Lia Macedo', 'LM', 'há 2 min', 'Reservo eu. Mesa para seis, às oito, em nome do clube.']] },
  { from: 'Lia Macedo', ini: 'LM', time: '08:40', ago: 'há 2 horas', unread: true, subject: 'Este programa de culinária é a sua cara', to: 'Para mim', msgs: [
    ['Lia Macedo', 'LM', 'há 2 horas', 'Você ia adorar o programa de culinária que comecei a ver. Quem produz é um baterista que largou a banda para cozinhar, e cada episódio é numa cozinha de rua diferente. O terceiro é todo sobre caldos, e eu pensei em você do começo ao fim.']] },
  { from: 'Oficina do Raul', ini: 'OR', time: '07:55', ago: 'há 3 horas', unread: true, subject: 'Orçamento do conserto', to: 'Para mim', msgs: [
    ['Oficina do Raul', 'OR', 'há 3 horas', 'Bom dia. Segue o orçamento do conserto: troca das pastilhas, alinhamento e uma lâmpada da lanterna traseira. Fica pronto na quinta, até o meio-dia. Se quiser que eu veja também o barulho na porta, me avise até amanhã.']] },
  { from: 'Bia Nogueira', ini: 'BN', time: 'ontem', ago: 'ontem', subject: 'Fotos da trilha', to: 'Para mim, Bia e Tom', msgs: [
    ['Bia Nogueira', 'BN', 'ontem', 'Subi as fotos da trilha para a pasta de sempre. As do mirante ficaram ótimas, apesar da neblina. A do Tom escorregando na lama é a melhor de todas, e ele já pediu para ninguém publicar, então é claro que vai para o grupo.'],
    ['Tom Reis', 'TR', 'ontem', 'Eu vi essa ameaça. Lembrem que eu também tenho fotos de vocês na subida.']] },
  { from: 'Síndico', ini: 'SI', time: 'ontem', ago: 'ontem', subject: 'Reunião de condomínio', to: 'Para os moradores', msgs: [
    ['Síndico', 'SI', 'ontem', 'Prezados, a reunião de condomínio fica para a terça que vem, às 19h30, no salão. Na pauta: a pintura da fachada, o portão da garagem e o horário da obra do 302. Quem não puder ir pode mandar o voto por escrito.']] },
];
/** Os destinos do app (no Material: o rail; nos sistemas: a barra lateral, a árvore de pastas). */
const DESTS = [
  { id: 'mail', label: 'Entrada', icon: 'inbox', badge: 4 }, { id: 'comp', label: 'Controles', icon: 'grid' },
  { id: 'chat', label: 'Conversas', icon: 'chat' }, { id: 'video', label: 'Vídeo', icon: 'video' },
];

// ---------- hosts simulados: o que o modo host leria do sistema ----------
// menu: onde ficam os menus do app (barra na janela, barra global do sistema, menu principal num botão).
// caps: os botões da janela (min/max/fechar à direita, semáforo à esquerda, só fechar, os do 3.11).
// conv: as convenções do host que não são arranjo da tela e seguem o host [D]: onde ficam os menus, a ordem dos
// botões do diálogo, ⌘ ou Ctrl nos atalhos, onde ficam as preferências, dois-pontos no rótulo do campo.
const HOSTS = {
  win11: { label: 'Windows 11', theme: 'w11', menu: 'bar', caps: 'win', conv: 'win-modern', desk: ['#0b2f66', '#2f6fd0', '#79b2f2'] },
  win7: { label: 'Windows 7', theme: 'w7', menu: 'bar', caps: 'win', conv: 'win-classic', desk: ['#0f4d8a', '#2f86c9', '#8ec5ea'] },
  winxp: { label: 'Windows XP', theme: 'xp', menu: 'bar', caps: 'win', conv: 'win-classic', desk: ['#3e7fd9', '#8ab8ec', '#5f9a3c'] },
  win98: { label: 'Windows 98', theme: 'w9x', menu: 'bar', caps: 'win', conv: 'win-classic', desk: ['#008080'] },
  win311: { label: 'Windows 3.11', theme: 'w311', menu: 'bar', caps: 'w311', conv: 'win-classic', desk: ['#a8a8a8'] },
  mac: { label: 'macOS', theme: 'mac', menu: 'global', caps: 'traffic', conv: 'mac', desk: ['#3b2a78', '#8a4f9e', '#e0897a'] },
  gnome: { label: 'Linux com GNOME', theme: 'gnome', menu: 'primary', caps: 'close', conv: 'gnome', desk: ['#18233a', '#2d4a7a', '#4a6fa8'] },
  kde: { label: 'Linux com KDE Plasma', theme: 'kde', menu: 'bar', caps: 'win', conv: 'kde', desk: ['#0b3a5c', '#1d6fb0', '#62b4ef'] },
};
/** O que o navegador conta do ambiente (o que o modo host leria do sistema, na web). */
const DETECTED = (() => {
  const ua = navigator.userAgent, p = (navigator.userAgentData && navigator.userAgentData.platform) || navigator.platform || '';
  let host = 'win11', note = '';
  if (/mac/i.test(p) || /Mac OS X/.test(ua)) host = 'mac';
  else if (/win/i.test(p)) { host = 'win11'; note = 'a versão do Windows não chega ao navegador sem pedir as dicas de alta entropia'; }
  else if (/linux|x11|cros/i.test(p + ua)) { host = 'gnome'; note = 'o navegador não diz qual é o ambiente de desktop: supõe GNOME'; }
  const mq = (q) => window.matchMedia && matchMedia(q).matches;
  let accent = '';
  if (window.CSS && CSS.supports('color', 'AccentColor')) { // cor de destaque do sistema
    const d = document.createElement('div'); d.style.color = 'AccentColor'; document.body.appendChild(d);
    const m = getComputedStyle(d).color.match(/\d+/g); d.remove();
    if (m) accent = rgbHex(m.slice(0, 3).map(Number));
    if (accent === '#0075ff') accent = ''; // o Chrome aceita a palavra, mas devolve sempre o azul dele (medido aqui)
  }
  return { host, note, dark: mq('(prefers-color-scheme: dark)'), contrast: mq('(prefers-contrast: more)') || mq('(forced-colors: active)'), reduce: mq('(prefers-reduced-motion: reduce)'), accent };
})();

function resolve() {
  const hostId = S.host === 'detect' ? DETECTED.host : S.host, hd = HOSTS[hostId];
  const themeId = S.theme === 'host' ? hd.theme : S.theme;
  TH = THEMES[themeId];
  const dark = !TH.noDark && (S.scheme === 'host' ? DETECTED.dark : S.scheme === 'dark');
  const fromHost = (sel) => sel === 'host' && S.host === 'detect' && DETECTED.accent;
  const accent = S.accent || fromHost(S.theme) || TH.accent0?.[dark ? 1 : 0] || '#000080';
  C = TH.pal(dark, accent); F = TH.font; M = TH.m;
  // a moldura: por padrão a dos controles; ou a do host; ou outra qualquer
  const frameId = S.frame === 'theme' ? themeId : S.frame === 'host' ? hd.theme : S.frame;
  FR = THEMES[frameId];
  if (FR === TH) CF = C;
  else {
    // o fundo vem dos controles: a moldura fica clara ou escura conforme esse fundo, e tudo o que nela era a cor de
    // fundo (a borda grossa e os botões do 9x, a barra de título do 11) passa a ser o fundo dos controles
    const fdark = !FR.noDark && lum(C.win) < 0.3;
    const facc = S.accent || fromHost(S.frame === 'theme' ? S.theme : S.frame) || FR.accent0?.[fdark ? 1 : 0] || '#000080';
    CF = FR.pal(fdark, facc);
    const own = [CF.win, CF.face].filter(Boolean), bg = C.win;
    for (const k in CF) if (typeof CF[k] === 'string' && own.includes(CF[k])) CF[k] = bg;
    if (FR.classicCaps && !own.includes(bg)) { // o relevo sai do fundo novo, como o Windows derivava as cores 3D da face
      Object.assign(CF, { hi: mix(bg, '#ffffff', 0.75), lt: mix(bg, '#ffffff', 0.35), sh: mix(bg, '#000000', 0.33), dk: mix(bg, '#000000', 0.66) });
    }
    CF.capInk = onColor(bg);
  }
  ENV = { host: hostId, hd, conv: hd.conv, themeId, frameId, dark, accent };
}
/** Desenha com o tema da moldura (borda, barra de título, botões da janela). */
function inFrame(fn) {
  if (TH === FR && C === CF) return fn();
  const keep = [TH, C, F, M];
  TH = FR; C = CF; F = FR.font; M = FR.m;
  try { return fn(); } finally { [TH, C, F, M] = keep; }
}
/** Desenha com outro tema por um momento (a barra global do macOS é do host, não do tema escolhido). */
function withTheme(id, fn) {
  const keep = [TH, C, F, M];
  TH = THEMES[id]; C = TH.pal(ENV.dark && !TH.noDark, TH.accent0[ENV.dark ? 1 : 0]); F = TH.font; M = TH.m;
  try { fn(); } finally { [TH, C, F, M] = keep; }
}
/** Onde os menus ficam segue o host: 'global' (a barra do sistema, no macOS), 'primary' (um botão de menu
 *  principal, no GNOME) ou 'bar' (na janela), a menos que o dev sobrescreva (S.menus). A barra global só existe no
 *  macOS. */
function menuPlace() {
  const p = S.menus === 'host' ? ENV.hd.menu : S.menus;
  return p === 'global' && ENV.host !== 'mac' ? 'bar' : p;
}
/** A barra de título unificada: os painéis vão até o topo da janela; a faixa de cima junta os botões da janela, o
 *  botão da barra lateral e a barra de ferramentas de cada painel, e o título da janela some (o de cada painel faz
 *  as vezes dele). Vale para qualquer moldura; por padrão, só na do macOS, como no 27 (Golden Gate). Com os menus
 *  na janela, a barra de título volta a ser separada, com a barra de menus embaixo dela. */
function titleBand() { return S.titlebar === 'frame' ? ENV.frameId === 'mac' : S.titlebar === 'unified'; }
/** Com os menus na janela, a faixa continua (a moldura não muda em nada: altura, fundo, botões da janela), mas leva
 *  a barra de menus no lugar das barras de ferramentas dos painéis, que voltam para dentro deles. */
function titleUnified() { return titleBand() && menuPlace() !== 'bar'; }
/** Os botões da janela são da moldura, não da tela do app: moldura macOS leva o semáforo à esquerda em qualquer host;
 *  a do GNOME, só o fechar; a do 3.11, o menu de controle. A moldura Material não tem convenção própria e segue
 *  a do host. */
function capSet() {
  const f = ENV.frameId;
  if (f === 'mac') return 'traffic';
  if (f === 'gnome') return 'close';
  if (f === 'w311') return 'w311';
  if (f === 'material') return ENV.hd.caps === 'w311' ? 'win' : ENV.hd.caps;
  return 'win';
}

// ---------- comandos: uma lista só; a convenção do host distribui entre barra de menus, barra global e menu principal ----------
const keyStyle = () => (ENV.conv === 'mac' ? 'mac' : 'pc');
function keyText(k) {
  if (!k) return '';
  if (keyStyle() !== 'mac') return k.replace('Mod+', 'Ctrl+');
  const parts = k.split('+'), key = parts.pop(), mods = { Ctrl: '⌃', Alt: '⌥', Shift: '⇧', Mod: '⌘' };
  return ['Ctrl', 'Alt', 'Shift', 'Mod'].filter((m) => parts.includes(m)).map((m) => mods[m]).join('') + ({ Del: '⌫' }[key] || key);
}
function cmds() {
  const L = ENV.conv, mac = L === 'mac', pref = { 'win-classic': ['Opções…', null], 'win-modern': ['Opções', null], mac: ['Ajustes…', 'Mod+,'], gnome: ['Preferências', 'Mod+,'], kde: ['Configurar o Correio…', 'Mod+Shift+,'] }[L];
  const view = (v) => () => { S.view = v; S.scroll = S.scroll2 = 0; };
  return {
    compose: { label: 'Nova mensagem', key: 'Mod+N', icon: 'edit' }, open: { label: 'Abrir…', key: 'Mod+O', icon: 'open' },
    save: { label: 'Salvar como…', key: 'Mod+Shift+S', icon: 'save' }, print: { label: 'Imprimir…', key: 'Mod+P', icon: 'print' },
    quit: mac ? { label: 'Encerrar o Correio', key: 'Mod+Q' } : { label: 'Sair', key: L === 'gnome' || L === 'kde' ? 'Mod+Q' : 'Alt+F4', icon: 'exit' },
    undo: { label: 'Desfazer', key: 'Mod+Z', icon: 'undo' }, redo: { label: 'Refazer', key: mac ? 'Mod+Shift+Z' : 'Mod+Y', icon: 'redo', disabled: true },
    cut: { label: 'Recortar', key: 'Mod+X', icon: 'cut' }, copy: { label: 'Copiar', key: 'Mod+C', icon: 'copy' }, paste: { label: 'Colar', key: 'Mod+V', icon: 'paste' },
    side: { label: mac ? 'Mostrar a barra lateral' : 'Painel de navegação', check: S.side !== false, key: mac ? 'Ctrl+Mod+S' : null, fn: () => { S.side = S.side === false; } },
    dark: { label: 'Esquema escuro', check: ENV.dark, disabled: !!TH.noDark, fn: () => { S.scheme = ENV.dark ? 'light' : 'dark'; setUi('scheme', S.scheme); } },
    vMail: { label: 'Correio', check: S.view === 'mail', fn: view('mail') }, vComp: { label: 'Controles', check: S.view === 'comp', fn: view('comp') },
    reply: { label: 'Responder', key: 'Mod+R', icon: 'reply' }, replyAll: { label: 'Responder a todos', key: 'Mod+Shift+R', icon: 'replyAll' },
    forward: { label: 'Encaminhar', key: mac ? 'Mod+Shift+F' : 'Mod+F', icon: 'forward' },
    star: { label: 'Marcar com estrela', icon: 'star', fn: () => { S.stars[S.sel] = !S.stars[S.sel]; } }, move: { label: 'Mover para…', icon: 'folder' },
    mute: { label: 'Silenciar a conversa', icon: 'mute', disabled: true },
    del: { label: 'Excluir…', key: 'Del', icon: 'trash', fn: () => { S.dialog = true; } },
    prefs: { label: pref[0], key: pref[1], icon: 'gear' }, keys: { label: 'Atalhos do teclado', key: L === 'gnome' ? 'Mod+?' : null, icon: 'keyboard' },
    help: { label: 'Ajuda do Correio', key: mac ? null : 'F1', icon: 'question' }, about: { label: 'Sobre o Correio', icon: 'info' },
  };
}
const SEP = { sep: 1 };
function menusFor() {
  const c = cmds(), L = ENV.conv;
  const msg = [c.reply, c.replyAll, c.forward, SEP, c.star, c.move, c.mute, SEP, c.del];
  const viewM = [c.side, c.dark, SEP, c.vMail, c.vComp];
  if (L === 'mac' && menuPlace() === 'global') // macOS: menu do app primeiro; Ajustes, Sobre e Encerrar moram nele
    return [['Correio', [c.about, SEP, c.prefs, SEP, { label: 'Ocultar o Correio', key: 'Mod+H' }, SEP, c.quit]], ['Arquivo', [c.compose, c.open, SEP, c.save, c.print]],
      ['Editar', [c.undo, c.redo, SEP, c.cut, c.copy, c.paste]], ['Visualizar', viewM], ['Mensagem', msg],
      ['Janela', [{ label: 'Minimizar', key: 'Mod+M' }, { label: 'Zoom' }]], ['Ajuda', [c.help]]];
  const file = ['Arquivo', [c.compose, c.open, SEP, c.save, c.print, SEP, c.quit]], edit = ['Editar', [c.undo, c.redo, SEP, c.cut, c.copy, c.paste]];
  if (L === 'kde') // KDE: o menu Configurações
    return [file, edit, ['Exibir', viewM], ['Mensagem', msg], ['Configurações', [{ label: 'Mostrar a barra de menus', check: true, key: 'Mod+M' }, { label: 'Configurar atalhos…', icon: 'keyboard' }, c.prefs]],
      ['Ajuda', [c.help, SEP, c.about, { label: 'Sobre o KDE' }]]];
  return [file, edit, ['Exibir', viewM], ['Mensagem', msg], ['Ferramentas', [c.prefs]], ['Ajuda', [c.help, SEP, c.about]]];
}
/** O menu principal (GNOME, e o Material num host GNOME): só o que é do app; o resto vira botão no header bar. */
/** O que sobra na barra global do macOS quando o dev pôs os menus na janela: só o menu do app (como no Wine). */
function appMenuOnly() { const c = cmds(); return [['Correio', [c.about, SEP, { label: 'Ocultar o Correio', key: 'Mod+H' }, SEP, c.quit]]]; }
function primaryMenu() { const c = cmds(); return [c.side, c.dark, SEP, c.vMail, c.vComp, SEP, c.prefs, c.keys, c.help, c.about]; }
function messageMenu() { const c = cmds(); return [c.reply, c.replyAll, c.forward, SEP, c.star, c.move, c.mute, SEP, c.del]; }
function openMenu(x, y, items, o = {}) { S.popup = Object.assign({ x, y, items }, o); }

// ---------- componentes do Material, escritos sobre os componentes comuns ----------
// O nome e a variante são os do Material; quem decide o desenho é o tema. No tema Material eles saem como Material;
// num tema de sistema, filled vira o botão padrão, tonal e outlined viram o botão comum, text vira o botão sem borda,
// o chip vira botão de alternar, o switch vira caixa de seleção onde o sistema não tem interruptor, e assim por diante.
const MC = {
  button(id, x, y, label, variant, o = {}) {
    const w = TH.btnW(label, o), h = M.btn, st = o.disabled ? {} : hit(id, x, y, w, h, o.onClick);
    TH.button(x, y, w, h, label, variant, st, o);
    return w;
  },
  iconButton(id, x, y, name, variant, o = {}) {
    const s = o.size || M.ib, st = hit(id, x, y, s, s, o.onClick);
    if (variant === 'standard') TH.toolBtn(x, y, s, s, { icon: name, fill: o.fill, on: o.active, under: o.under, bar: o.bar }, st);
    else TH.button(x, y, s, s, '', variant, st, { icon: name, fill: o.fill, under: o.under });
    return s;
  },
  check(id, x, cy, label, on, fn, dis) {
    const s = M.cb, y = Math.round(cy - s / 2), st = dis ? {} : hit(id, x - 4, y - 4, s + 14 + TW(label), s + 8, fn);
    TH.checkbox(x, y, on, st, dis); T(label, x + s + 8, cy, dis ? C.dis : C.text);
  },
  radio(id, x, cy, label, on, fn) {
    const s = M.cb, y = Math.round(cy - s / 2), st = hit(id, x - 4, y - 4, s + 14 + TW(label), s + 8, fn);
    const w = TH.radio(x, y, on, st); T(label, x + w + 8, cy, C.text);
  },
  switch(id, x, cy, label, on, fn) {
    if (!TH.hasSwitch) return this.check(id, x, cy, label, on, fn);
    const [w, h] = TH.switchSize(), y = Math.round(cy - h / 2), st = hit(id, x, y - 4, w + 12 + TW(label), h + 8, fn);
    TH.switch(x, y, on, st); T(label, x + w + 10, cy, C.text);
  },
  /** Campo de texto; devolve a altura usada. No Material o rótulo fica no campo; nos sistemas, acima dele. */
  field(id, x, y, w, label, value, o = {}) {
    const h = M.field;
    if (TH.labelPos === 'inside') {
      const st = hit(id, x, y, w, h, null, { focus: id });
      TH.field(x, y, w, h, value, { label, filled: o.filled, focus: S.focus === id, caret: true, under: o.under }, st);
      return h;
    }
    T(label + (ENV.conv === 'gnome' ? '' : ':'), x, y + 7, C.text);
    const st = hit(id, x, y + 18, w, h, null, { focus: id });
    TH.field(x, y + 18, w, h, value, { focus: S.focus === id, caret: true }, st);
    return h + 18;
  },
  select(id, x, y, w, label, items, sel, pick, o = {}) {
    const h = M.field, inside = TH.labelPos === 'inside', fy = inside ? y : y + 18, open = S.popup && S.popup.id === id;
    const st = hit(id, x, fy, w, h, () => openMenu(x, fy + h + 2, items.map((l) => ({ label: l })), { id, w, selected: sel, pick }));
    if (!inside) T(label + (ENV.conv === 'gnome' ? '' : ':'), x, y + 7, C.text);
    TH.select(x, fy, w, inside ? h : Math.min(h, M.btn + 2), items[sel], st, open, { label, filled: o.filled });
    return inside ? h : h + 18;
  },
  chip(id, x, y, label, on, fn) {
    const w = TH.chipW(label, on), h = M.chip || M.btn, st = hit(id, x, y, w, h, fn);
    TH.chip(x, y, w, h, label, on, st);
    return w;
  },
  segmented(id, x, y, labels, sel, fn) {
    const sw = Math.round(Math.max(...labels.map((l) => TW(l, F.ui, 600))) + (TH === THEMES.material ? 44 : 28)), h = M.btn;
    TH.segTrack(x, y, sw * labels.length, h); S._segPrevOn = false;
    labels.forEach((l, i) => { const st = hit(id + i, x + i * sw, y, sw, h, () => fn(i)); TH.seg(x + i * sw, y, sw, h, l, sel === i, st, i, labels.length); });
    return sw * labels.length;
  },
  /** Abas. No macOS viram o controle segmentado centrado; no GNOME, o alternador de vistas. Devolve a altura. */
  tabs(id, x, y, w, labels, sel, fn) {
    if (TH.tabsStyle !== 'tabs') {
      const sw = Math.round(Math.max(...labels.map((l) => TW(l, F.ui, 600))) + 28) * labels.length;
      this.segmented(id, TH.tabsStyle === 'segmented' ? x + Math.round((w - sw) / 2) : x, y, labels, sel, fn);
      return M.btn + 8;
    }
    const th = M.btn + 8, classic = !!TH.classicCaps;
    TH.tabBase(x, y, w, th);
    let bx = x + (classic ? 2 : 0);
    labels.forEach((l, i) => {
      const tw = Math.round(TW(l, F.ui, 600) + (classic ? 16 : 28)), st = hit(id + i, bx, y, tw, th, () => fn(i));
      TH.tab(bx, y, tw, th, l, sel === i, st); bx += tw;
    });
    return th;
  },
  slider(id, x, cy, w, v, fn) {
    const st = hit(id, x - 8, cy - 12, w + 16, 24, null, { drag: (mx) => fn(Math.max(0, Math.min(1, (mx - x) / w))) });
    TH.slider(x, cy, w, v, st);
  },
};
function avatarDisc(x, y, size, ini, n) {
  if (TH === THEMES.material) rr(x, y, size, size, 8, AVATAR[n % AVATAR.length]); else disc(x + size / 2, y + size / 2, size, AVATAR[n % AVATAR.length]);
  T(ini, x + size / 2, y + size / 2, '#FFFFFF', Math.round(size / 2.8), 600, 'center');
}
const setUi = (id, v) => { const el = document.getElementById(id); if (el) { if (el.type === 'checkbox') el.checked = v; else el.value = v; } };

// ---------- a tela de controles: os componentes do Material, desenhados pelo tema escolhido ----------
function controlsView(x, y, w, h, m0) {
  const m = m0 ?? (TH === THEMES.material ? 16 : 12), gap = TH === THEMES.material ? 12 : 10;
  clipBegin(x, y, w, h);
  const cols = w >= 820 ? 2 : 1, cw = Math.floor((w - 2 * m - gap * (cols - 1)) / cols), ys = new Array(cols).fill(y + m - S.scroll2);
  const panel = (title, hh, fn) => {
    let c = 0;
    for (let i = 1; i < cols; i++) if (ys[i] < ys[c]) c = i;
    const px = x + m + c * (cw + gap), py = ys[c], pad = TH.classicCaps ? 10 : 14, total = TH.panelHead + hh + pad;
    const head = TH.panel(px, py, cw, total, title);
    fn(px + pad, py + head, cw - 2 * pad);
    ys[c] += total + gap;
  };
  const row = Math.max(M.btn, M.ib) + 10, wide = cw >= 480, c = cmds();
  panel('Botões: filled, tonal, outlined e text', row * (wide ? 3 : 4) + M.btn, (px, py) => {
    let bx = px;
    for (const v of [['Preenchido', 'filled'], ['Tonal', 'tonal'], ['Contornado', 'outlined'], ['Texto', 'text']]) bx += MC.button('b' + v[1], bx, py, v[0], v[1]) + 8;
    bx = px;
    bx += MC.button('bi1', bx, py + row, 'Escrever', 'filled', { icon: 'edit' }) + 8;
    bx += MC.button('bi2', bx, py + row, 'Responder', 'tonal', { icon: 'reply' }) + 8;
    MC.button('bi3', bx, py + row, 'Imprimir', 'outlined', { icon: 'print' });
    bx = px;
    bx += MC.button('bd1', bx, py + row * 2, 'Desativado', 'filled', { disabled: true }) + 8;
    bx += MC.button('bd2', bx, py + row * 2, 'Desativado', 'outlined', { disabled: true }) + 8;
    MC.button('bd3', bx, py + row * 2, 'Desativado', 'text', { disabled: true });
    bx = px;
    for (const v of [['star', 'standard'], ['edit', 'filled'], ['trash', 'tonal'], ['more', 'outlined']]) bx += MC.iconButton('ib' + v[1], bx, py + row * 3, v[0], v[1], { under: C.card }) + 8;
    MC.segmented('seg', wide ? bx + 12 : px, py + row * (wide ? 3 : 4), ['Dia', 'Semana', 'Mês'], S.seg, (i) => { S.seg = i; });
  });
  const rh = Math.max(M.cb, 22) + 10;
  panel('Seleção: checkbox, radio e switch', (wide ? rh * 3 : rh * 8) - 8, (px, py, pw) => {
    const c2 = wide ? px + Math.floor(pw / 3) : px, c3 = wide ? px + Math.floor(pw * 2 / 3) : px, y0 = py + rh / 2 - 5, y2 = wide ? y0 : y0 + rh * 3, y3 = wide ? y0 : y0 + rh * 6;
    MC.check('c0', px, y0, 'Pedir confirmação', S.check[0], () => { S.check[0] = !S.check[0]; });
    MC.check('c1', px, y0 + rh, 'Baixar imagens', S.check[1], () => { S.check[1] = !S.check[1]; });
    MC.check('c2', px, y0 + rh * 2, 'Desativado', true, null, true);
    ['Sempre', 'Só no Wi-Fi', 'Nunca'].forEach((l, i) => MC.radio('r' + i, c2, y2 + rh * i, l, S.radio === i, () => { S.radio = i; }));
    MC.switch('s0', c3, y3, 'Notificações', S.sw[0], () => { S.sw[0] = !S.sw[0]; });
    MC.switch('s1', c3, y3 + rh, 'Som', S.sw[1], () => { S.sw[1] = !S.sw[1]; });
  });
  const inside = TH.labelPos === 'inside', fh = M.field + (inside ? 0 : 18), fgp = inside ? 26 : 12;
  panel('Campos de texto e lista suspensa', fh * 2 + fgp + (inside ? 6 : 0), (px, py, pw) => {
    const fw = Math.floor((pw - 12) / 2), folders = ['Entrada', 'Clube do jantar', 'Família', 'Contas'], x2 = px + fw + 12;
    const y0 = py + (inside ? 6 : 0);
    MC.field('name', px, y0, fw, 'Nome', S.name);
    MC.select('folder', x2, y0, fw, 'Pasta', folders, S.folder, (i) => { S.folder = i; });
    MC.field('subj', px, y0 + fh + fgp, fw, 'Assunto', S.subj, { filled: true });
    MC.select('folder2', x2, y0 + fh + fgp, fw, 'Pasta', folders, S.folder, (i) => { S.folder = i; }, { filled: true });
  });
  const chipH = M.chip || M.btn;
  panel('Deslizante, progresso e chips de filtro', 54 + (wide ? chipH : chipH * 2 + 8), (px, py, pw) => {
    MC.slider('slider', px, py + 12, pw - 60, S.slider, (v) => { S.slider = v; });
    T(Math.round(S.slider * 100) + '%', px + pw, py + 12, C.text, F.ui, 400, 'right');
    TH.progress(px, py + 38, pw, S.slider);
    let bx = px, by = py + 54;
    ['Não lidos', 'Com anexo', 'Com estrela'].forEach((l, i) => {
      if (!wide && i === 2) { bx = px; by += chipH + 8; }
      bx += MC.chip('chip' + i, bx, by, l, S.chips[i], () => { S.chips[i] = !S.chips[i]; }) + 8;
    });
  });
  const ih = M.row + 6;
  panel('Abas e lista', M.btn + 14 + ih * 3 + (TH.tabsStyle === 'tabs' ? 0 : 0), (px, py, pw) => {
    const th = MC.tabs('tab', px, py, pw, ['Todos', 'Não lidos', 'Com estrela'], S.tab, (i) => { S.tab = i; });
    MAILS.slice(S.tab, S.tab + 3).forEach((mail, i) => {
      const iy = py + th + 6 + i * ih, st = hit('li' + i, px, iy, pw, ih, () => { S.listSel = i; });
      const [fg, dim] = TH.row(px, iy, pw, ih, { sel: S.listSel === i }, st);
      icon('article', px + 12 + 8, iy + ih / 2, dim, 16);
      T(fit(mail.subject, pw - 120), px + 36, iy + ih / 2, fg);
      T(mail.ago, px + pw - 10, iy + ih / 2, dim, F.small, 400, 'right');
    });
  });
  panel('Diálogo e menu (ordem dos botões e atalhos do host)', M.btn, (px, py) => {
    let bx = px;
    bx += MC.button('dlg', bx, py, 'Excluir a conversa…', 'outlined', { icon: 'trash', onClick: () => { S.dialog = true; } }) + 8;
    const mx = bx;
    MC.button('menubtn', bx, py, 'Abrir menu', 'outlined', { onClick: () => openMenu(mx, py + M.btn + 2, messageMenu(), { id: 'menubtn' }) });
  });
  S.scroll2Max = Math.max(0, Math.max(...ys) + S.scroll2 - gap + m - (y + h));
  clipEnd();
}

// ---------- o menu aberto (desenhado pelo tema; o da barra global do Mac, pelo host) ----------
function drawPopup() {
  const p = S.popup;
  if (!p) return;
  const run = () => {
    layer = 2;
    const ih = M.ih, vp = M.menuV, inset = M.menuInset, lead = M.menuLead, sepH = M.sep;
    const gut = p.selected != null || p.items.some((it) => it.check != null) || (TH.menuIcons && p.items.some((it) => it.icon));
    const gw = gut ? (TH.menuIcons ? 26 : 18) : 0;
    let w = p.w || 0;
    if (!p.w) { for (const it of p.items) if (!it.sep) w = Math.max(w, TW(it.label) + (it.key ? TW(keyText(it.key), F.ui) + 36 : 0)); w = Math.round(w + inset * 2 + lead * 2 + gw); }
    w = Math.max(w, 120);
    const h = p.items.reduce((a, it) => a + (it.sep ? sepH : ih), 0) + vp * 2;
    const x = Math.max(4, Math.min(W - w - 4, p.right != null ? p.right - w : p.x)), y = Math.max(4, Math.min(H - h - 4, p.y));
    hit('popup', x, y, w, h, null);
    TH.menuBox(x, y, w, h);
    let iy = y + vp;
    p.items.forEach((it, i) => {
      if (it.sep) { TH.menuSep(x + inset, iy + Math.floor(sepH / 2), w - inset * 2); iy += sepH; return; }
      const st = it.disabled ? {} : hit('popup' + i, x + inset, iy, w - inset * 2, ih, () => { S.popup = null; if (it.fn) it.fn(); else if (p.pick) p.pick(i); });
      let fg = it.disabled ? C.dis : C.text;
      if (st.hover) fg = TH.menuHi(x + inset, iy, w - inset * 2, ih);
      let tx = x + inset + lead;
      if (gut) {
        if (it.check || p.selected === i) icon('check', tx + gw / 2 - 4, iy + ih / 2, fg, 14, false, 1.8);
        else if (TH.menuIcons && it.icon) icon(it.icon, tx + gw / 2 - 4, iy + ih / 2, st.hover ? fg : tint(it.icon, it.disabled ? C.dis : C.dim), 15);
        tx += gw;
      }
      T(it.label, tx, iy + ih / 2, fg);
      if (it.key) T(keyText(it.key), x + w - inset - lead, iy + ih / 2, st.hover ? fg : it.disabled ? C.dis : C.dim, F.ui, 400, 'right');
      iy += ih;
    });
  };
  if (p.native) withTheme('mac', run); else run();
}
