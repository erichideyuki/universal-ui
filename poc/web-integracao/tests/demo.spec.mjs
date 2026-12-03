// O mesmo roteiro para todos os apps (vanilla, Vue, React, Angular, com e sem HTML do servidor). Escolha os apps com
// APPS=vanilla,vue,... (padrão: todos). O servidor é o serve.mjs na porta 8300.
import { test, expect } from '@playwright/test';

const ALL = ['vanilla', 'vue', 'vue-ssr', 'react', 'react-ssr', 'angular', 'angular-ssr'];
const apps = (process.env.APPS ?? ALL.join(',')).split(',').filter(Boolean);
// Apps cujo HTML inicial já traz o conteúdo (o vanilla é HTML estático com as tarefas escritas).
const SERVER_HTML = new Set(['vanilla', 'vue-ssr', 'react-ssr', 'angular-ssr']);

/** Espera o motor assumir e a lista virtual receber as primeiras linhas. */
async function ready(page) {
  await page.waitForFunction(() => {
    const app = document.querySelector('uui-app');
    return app && app.hasAttribute('ready') && app.frames > 0 && document.querySelector('uui-list-item');
  });
}

/** Quantos pixels do canvas, dentro do retângulo do elemento, diferem da cor de fundo da raiz. */
async function inkInside(page, locator) {
  const box = await locator.boundingBox();
  return page.evaluate((b) => {
    const app = document.querySelector('uui-app');
    const canvas = app.shadowRoot.querySelector('canvas');
    const r = app.getBoundingClientRect();
    const dpr = canvas.width / r.width;
    const ctx = canvas.getContext('2d');
    const bg = ctx.getImageData(2, 2, 1, 1).data;
    const img = ctx.getImageData(
      Math.round((b.x - r.left) * dpr), Math.round((b.y - r.top) * dpr),
      Math.max(1, Math.round(b.width * dpr)), Math.max(1, Math.round(b.height * dpr)),
    ).data;
    let ink = 0;
    for (let i = 0; i < img.length; i += 4) {
      if (Math.abs(img[i] - bg[0]) + Math.abs(img[i + 1] - bg[1]) + Math.abs(img[i + 2] - bg[2]) > 40) ink++;
    }
    return ink;
  }, box);
}

const todoLabels = (page) => page.getByTestId('todo').getByRole('checkbox').allTextContents()
  .then((list) => list.map((s) => s.trim()));

for (const app of apps) {
  test.describe(app, () => {
    let errors;
    test.beforeEach(async ({ page }) => {
      errors = [];
      page.on('pageerror', (e) => errors.push(String(e)));
      page.on('console', (m) => {
        // O aviso de getImageData vem das leituras que este teste faz no canvas, não do app.
        if ((m.type() === 'error' || m.type() === 'warning') && !m.text().includes('willReadFrequently')) errors.push(m.text());
      });
      await page.goto(`/${app}/`);
      await ready(page);
    });
    test.afterEach(() => {
      expect(errors, 'erros e avisos no console').toEqual([]);
    });

    test('papéis de acessibilidade e pintura no canvas', async ({ page }) => {
      await expect(page.getByRole('heading', { name: 'Tarefas (3)' })).toBeVisible();
      await expect(page.getByRole('textbox', { name: 'Nova tarefa' })).toBeVisible();
      const add = page.getByRole('button', { name: 'Adicionar' });
      await expect(add).toBeVisible();
      await expect(page.getByRole('checkbox', { name: 'Comprar pão' })).toHaveAttribute('aria-checked', 'true');
      await expect(page.getByRole('checkbox', { name: 'Ligar para o cliente' })).toHaveAttribute('aria-checked', 'false');
      await expect(page.getByRole('list', { name: 'Registros' }).getByRole('listitem').first())
        .toHaveAttribute('aria-setsize', '10000');
      // O texto do elemento é transparente; o que se vê tem de estar no canvas, no mesmo lugar.
      expect(await add.evaluate((el) => getComputedStyle(el).color)).toBe('rgba(0, 0, 0, 0)');
      expect(await inkInside(page, add)).toBeGreaterThan(200);
      expect(await inkInside(page, page.getByTestId('summary'))).toBeGreaterThan(20);
    });

    test('campo de texto real, clique e atualização de texto', async ({ page }) => {
      await page.getByRole('textbox', { name: 'Nova tarefa' }).fill('Testar a POC');
      await page.getByRole('button', { name: 'Adicionar' }).click();
      await expect(page.getByRole('checkbox', { name: 'Testar a POC' })).toBeVisible();
      await expect(page.getByTestId('title')).toHaveText('Tarefas (4)');
      await expect(page.getByTestId('summary')).toHaveText('1 de 4 concluídas');
      await expect(page.getByRole('textbox', { name: 'Nova tarefa' })).toHaveValue('');
      // A linha nova entrou no layout do motor: está abaixo da terceira e pintada.
      const rows = page.getByTestId('todo');
      const third = await rows.nth(2).boundingBox();
      const fourth = await rows.nth(3).boundingBox();
      expect(fourth.y).toBeGreaterThan(third.y);
      expect(await inkInside(page, rows.nth(3))).toBeGreaterThan(50);
    });

    test('checkbox: propriedade, evento change e estado do framework', async ({ page }) => {
      const box = page.getByRole('checkbox', { name: 'Ligar para o cliente' });
      await box.click();
      await expect(box).toHaveAttribute('aria-checked', 'true');
      await expect(page.getByTestId('summary')).toHaveText('2 de 3 concluídas');
      await expect(page.getByTestId('card-body')).toHaveText('Você tem 1 tarefas pendentes.');
      await box.click();
      await expect(page.getByTestId('summary')).toHaveText('1 de 3 concluídas');
    });

    test('reordenar: o framework move os elementos e o layout acompanha', async ({ page }) => {
      expect(await todoLabels(page)).toEqual(['Comprar pão', 'Ligar para o cliente', 'Revisar o relatório']);
      const before = await page.getByRole('checkbox', { name: 'Comprar pão' }).boundingBox();
      await page.getByRole('button', { name: 'Inverter' }).click();
      await expect.poll(() => todoLabels(page)).toEqual(['Revisar o relatório', 'Ligar para o cliente', 'Comprar pão']);
      await expect.poll(async () => (await page.getByRole('checkbox', { name: 'Comprar pão' }).boundingBox()).y)
        .toBeGreaterThan(before.y);
      // O estado marcado andou junto com a linha.
      await expect(page.getByRole('checkbox', { name: 'Comprar pão' })).toHaveAttribute('aria-checked', 'true');
      const ys = [];
      for (const row of await page.getByTestId('todo').all()) ys.push((await row.boundingBox()).y);
      expect(ys).toEqual([...ys].sort((a, b) => a - b));
    });

    test('remover tudo: renderização condicional', async ({ page }) => {
      for (let i = 0; i < 3; i++) await page.getByTestId('todo').first().getByRole('button', { name: 'Remover' }).click();
      await expect(page.getByTestId('empty')).toHaveText('Nenhuma tarefa');
      await expect(page.getByTestId('title')).toHaveText('Tarefas (0)');
      expect(await inkInside(page, page.getByTestId('empty'))).toBeGreaterThan(20);
    });

    test('slots do cartão: a posição vem do atributo slot, não da ordem no DOM', async ({ page }) => {
      const title = await page.getByRole('heading', { name: 'Resumo' }).boundingBox();
      const body = await page.getByTestId('card-body').boundingBox();
      const action = await page.getByTestId('card-action').boundingBox();
      expect(title.y).toBeLessThan(body.y);
      expect(body.y).toBeLessThan(action.y);
      await page.getByTestId('card-action').click();
      await expect(page.getByTestId('title')).toHaveText('Tarefas (2)');
    });

    test('teclado: Tab, Enter e espaço', async ({ page }) => {
      await page.getByRole('textbox', { name: 'Nova tarefa' }).fill('Pelo teclado');
      await page.keyboard.press('Tab');
      await expect(page.getByRole('button', { name: 'Adicionar' })).toBeFocused();
      await page.keyboard.press('Enter');
      await expect(page.getByRole('checkbox', { name: 'Pelo teclado' })).toBeVisible();
      await page.getByRole('checkbox', { name: 'Pelo teclado' }).focus();
      await page.keyboard.press('Space');
      await expect(page.getByRole('checkbox', { name: 'Pelo teclado' })).toHaveAttribute('aria-checked', 'true');
    });

    test('lista virtual: o framework renderiza só a faixa visível', async ({ page }) => {
      const list = page.getByRole('list', { name: 'Registros' });
      await expect(list.getByRole('listitem').first()).toHaveText('Registro 1');
      await list.hover();
      await page.mouse.wheel(0, 48 * 500);
      await expect(list.getByText('Registro 503', { exact: true })).toBeVisible();
      const count = await list.getByRole('listitem').count();
      expect(count).toBeLessThan(40);
      await expect(list.getByText('Registro 503', { exact: true }).locator('xpath=..')).toHaveAttribute('aria-posinset', '503');
      expect(await inkInside(page, list.getByText('Registro 503', { exact: true }))).toBeGreaterThan(20);
    });

    test('tema por variável CSS', async ({ page }) => {
      const add = page.getByRole('button', { name: 'Adicionar' });
      await page.evaluate(() => {
        const app = document.querySelector('uui-app');
        app.style.setProperty('--uui-primary', '#00ff00');
        app.refreshTokens();
      });
      await expect.poll(async () => {
        const box = await add.boundingBox();
        return page.evaluate((b) => {
          const app = document.querySelector('uui-app');
          const canvas = app.shadowRoot.querySelector('canvas');
          const dpr = canvas.width / app.getBoundingClientRect().width;
          const d = canvas.getContext('2d').getImageData(Math.round((b.x + 6) * dpr), Math.round((b.y + b.height / 2) * dpr), 1, 1).data;
          return [d[0], d[1], d[2]].join(',');
        }, box);
      }).toBe('0,255,0');
    });

    if (SERVER_HTML.has(app)) {
      test('o HTML do servidor já traz o conteúdo', async ({ request }) => {
        const html = await (await request.get(`/${app}/`)).text();
        for (const text of ['Tarefas (3)', 'Comprar pão', 'Adicionar', 'Resumo']) expect(html).toContain(text);
        expect(html).toContain('<uui-button');
        expect(html).not.toContain('shadowroot');
      });

      test('sem JavaScript, a página continua legível', async ({ browser }) => {
        const context = await browser.newContext({ javaScriptEnabled: false });
        const page = await context.newPage();
        await page.goto(`/${app}/`);
        await expect(page.getByText('Tarefas (3)')).toBeVisible();
        await expect(page.getByText('Comprar pão')).toBeVisible();
        const color = await page.getByText('Adicionar').evaluate((el) => getComputedStyle(el).color);
        expect(color).not.toBe('rgba(0, 0, 0, 0)');
        await context.close();
      });
    }
  });
}
