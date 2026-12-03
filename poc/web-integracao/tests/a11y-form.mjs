// Validação: o que o Chrome expõe na árvore de acessibilidade e no formulário para controles form-associated sem
// <input> (apps/a11y-form). Não substitui um teste com leitor de tela de verdade.
//
//   node a11y-form.mjs          (servidor: node ../serve.mjs 8300)
import { chromium } from '@playwright/test';

const browser = await chromium.launch({ channel: 'chrome' });
const page = await browser.newPage();
await page.goto((process.env.BASE ?? 'http://localhost:8300') + '/a11y-form/');
const cdp = await page.context().newCDPSession(page);
await cdp.send('Accessibility.enable');

async function ax(selector) {
  const { result } = await cdp.send('Runtime.evaluate', { expression: `document.querySelector(${JSON.stringify(selector)})` });
  const { nodes } = await cdp.send('Accessibility.getPartialAXTree', { objectId: result.objectId, fetchRelatives: false });
  const n = nodes[0];
  const props = {};
  for (const p of n.properties ?? []) {
    if (['focusable', 'editable', 'settable', 'checked', 'expanded', 'required', 'invalid', 'valuemin', 'valuemax', 'multiline', 'hasPopup'].includes(p.name)) {
      props[p.name] = p.value.value;
    }
  }
  return { papel: n.role?.value, nome: n.name?.value, valor: n.value?.value, ...props };
}

const show = async (title, selector) => console.log(title.padEnd(26), JSON.stringify(await ax(selector)));

console.log('--- árvore de acessibilidade');
await show('checkbox', '#agree');
await show('slider', '#volume');
await show('select (fechado)', '#city');
await show('texto sem input', '#name-custom');
await show('texto <input>', '#name-native');
await show('texto contenteditable', '#name-ce');

console.log('--- teclado e rótulo');
await page.click('label[for=agree]');
await show('checkbox após clicar label', '#agree');
await page.focus('#volume');
await page.keyboard.press('ArrowRight');
await show('slider após seta', '#volume');
await page.focus('#city');
await page.keyboard.press('ArrowDown');
await show('select aberto', '#city');
const active = await page.getAttribute('#city', 'aria-activedescendant');
await show('  opção ativa', '#' + active);
await page.keyboard.press('Escape');
await page.focus('#name-custom');
await page.keyboard.type('na');
await show('texto sem input, digitado', '#name-custom');

console.log('--- seleção e cursor de texto (o que o leitor de tela usa para ler ao navegar)');
for (const id of ['name-custom', 'name-native', 'name-ce']) {
  await page.focus('#' + id);
  await page.keyboard.press('Home');
  await page.keyboard.press('Shift+ArrowRight');
  await page.keyboard.press('Shift+ArrowRight');
  const info = await page.evaluate((elementId) => {
    const el = document.getElementById(elementId);
    const sel = getSelection();
    return {
      selecaoDoInput: 'selectionStart' in el ? [el.selectionStart, el.selectionEnd] : null,
      selecaoDoDocumento: sel.rangeCount && el.contains(sel.anchorNode) ? sel.toString() : null,
      editavel: el.isContentEditable || 'selectionStart' in el,
    };
  }, id);
  console.log(id.padEnd(26), JSON.stringify(info));
}

console.log('--- formulário');
console.log('válido antes de desmarcar:', await page.evaluate(() => document.getElementById('form').checkValidity()));
await page.click('#agree');
console.log('válido com obrigatório vazio:', await page.evaluate(() => document.getElementById('form').checkValidity()),
  '| :invalid casa:', await page.evaluate(() => document.getElementById('agree').matches(':invalid')));
await page.click('#agree');
await page.click('button[type=submit]');
console.log('FormData:', JSON.stringify(await page.evaluate(() => window.__submitted)));
await page.click('button[type=reset]');
console.log('após reset:', JSON.stringify(await page.evaluate(() => Array.from(new FormData(document.getElementById('form')).entries()))));
await browser.close();
