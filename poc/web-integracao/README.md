# POC: canvas com frameworks SPA, SSR e navegadores do piso

A pergunta: dá para renderizar em canvas e ainda integrar com Angular, Vue, React e HTML puro, com HTML vindo do
servidor e acessibilidade, **sem adaptador por framework**?

A abordagem testada: **os custom elements são a árvore; o canvas é só a tinta.**

- Os `<uui-*>` ficam no light DOM, sem shadow DOM (só a raiz `<uui-app>` tem um, para guardar o canvas).
- Cada elemento vira um nó de um motor em Rust/Wasm, que faz o layout e a pintura.
- O motor devolve a geometria, e cada elemento é posicionado, transparente, por cima do canvas. É o elemento que
  recebe clique, foco e leitor de tela.
- O campo de texto é um `<input>` real dentro de `<uui-text-field>`; o motor pinta só a borda e o rótulo.

## Como rodar

```
node build.mjs                      # motor -> core/dist (precisa do Rust nightly com rust-src)
node serve.mjs 8300                 # http://localhost:8300/
cd tests && npx playwright test     # APPS=vanilla,vue,... escolhe os apps
```

Cada app de `apps/` tem o seu `npm install` e o seu build (`npm run build`; no Angular, `npx ng build`).
Discos cheios: defina `CARGO_TARGET_DIR`, `npm_config_cache`, `TEMP` e `TMP` em `D:\tmp`.

## Resultados (2026-12-02)

O mesmo roteiro (`tests/demo.spec.mjs`) roda em todos os apps, no Chrome instalado: papéis de acessibilidade, pintura
no canvas, campo de texto, clique, checkbox, reordenar, renderização condicional, slots, teclado, lista virtual de
10.000 linhas, tema por variável CSS; nos apps com HTML do servidor, também o HTML inicial e a página sem JavaScript.
Qualquer erro ou aviso no console reprova o teste, inclusive aviso de hidratação.

| app | testes | o que o framework precisou |
|---|---|---|
| vanilla | 11 de 11 | nada |
| Vue 3.5 | 9 de 9 | `isCustomElement` no compilador |
| Vue 3.5, HTML pré-renderizado + hidratação | 11 de 11 | o mesmo |
| React 19 | 9 de 9 | tipos JSX das tags (32 linhas); evento próprio por `ref` + `addEventListener` |
| React 19, HTML pré-renderizado + hidratação | 11 de 11 | o mesmo, e chamar `start()` só depois da hidratação |
| Angular 22 (zoneless) | 9 de 9 | `CUSTOM_ELEMENTS_SCHEMA` |
| Angular 22, pré-renderizado + hidratação | 11 de 11 | o mesmo, e `[attr.checked]` para o estado sair no HTML |

Total: 71 de 71. Os apps de Vue e Angular passaram sem mudança na biblioteca; o de React expôs dois defeitos nela
(abaixo), já corrigidos.

### O que ficou demonstrado

- **Sem adaptador:** eventos nativos (`click`, `change`) e o evento próprio (`uui-range`) funcionam com a sintaxe de
  cada framework, porque o alvo é o elemento real.
- **Formulários:** `v-model`, `ngModel` e input controlado agem direto no `<input>` real.
- **HTML do servidor:** o SSR de cada framework emite as tags como texto comum, sem declarative shadow DOM. No Vue e
  no Angular a hidratação não acusa divergência, nem com o motor começando antes do framework, nem depois (testado
  nos dois sentidos). No React a ordem importa (abaixo).
- **Reordenação:** o framework move os elementos e o layout acompanha, com o estado junto.
- **Elementos de terceiros no meio da árvore:** o host de um componente Angular entre dois `<uui-*>` não atrapalha.
- **Slots:** a posição vem do atributo `slot`, não da ordem no DOM.
- **Lista virtual:** o elemento avisa a faixa visível e o framework renderiza só essas linhas (menos de 40 elementos
  para 10.000 registros), com `aria-posinset` e `aria-setsize`.
- **Sem JavaScript:** a página continua legível com um CSS de reserva (`core/src/uui.css`).

### Navegadores do piso (BrowserStack, app vanilla)

| navegador | resultado |
|---|---|
| Chrome 60 (Windows 10) | roda: Wasm carrega, canvas pinta, clique e reordenação funcionam |
| Safari 12.1 (macOS Mojave) | roda, igual |
| Firefox 60 (Windows 10) | **não tem custom elements** (chegaram no 63): sem polyfill fica no visual de reserva; com o polyfill `@webcomponents/custom-elements` (19 KB) roda, inclusive digitar e adicionar |

Verificado por captura de tela e pelo DOM (o MCP do BrowserStack não executa JavaScript na página). Não rodaram no
piso: o roteiro completo do Playwright, os apps de framework, e nenhum navegador em Linux (o BrowserStack não tem).

### Controles de formulário sem `<input>` (2026-12-02)

`apps/a11y-form` tem checkbox, slider, select e campo de texto feitos só com custom element form-associated
(`ElementInternals`) e ARIA, sem input por dentro. `node tests/a11y-form.mjs` lê o que o Chrome expõe na árvore
de acessibilidade e no formulário. Não é teste com leitor de tela de verdade.

| controle | árvore de acessibilidade | formulário |
|---|---|---|
| checkbox | papel, nome vindo do `<label for>`, marcado, inválido; clicar no rótulo marca | valor, `required`, `:invalid`, reset |
| slider | papel, nome, valor, mínimo e máximo; setas mudam o valor | valor, reset |
| select | combobox com `expanded`, listbox, opção ativa por `aria-activedescendant` | valor, reset |
| campo de texto | papel, nome e valor, **mas não é editável** para o navegador: sem cursor e sem seleção | valor, reset |

- **Checkbox, slider e select funcionam sem input.** O navegador expõe tudo o que um leitor de tela precisa.
- **Campo de texto não.** Sem `<input>` nem `contenteditable`, o Chrome o expõe como texto com papel de caixa de
  texto, sem a marca de editável e sem cursor ou seleção (o `<input>` expõe `editable: plaintext` e a seleção
  0–2; o contenteditable, `richtext` e a seleção no documento). O ARIA não tem como informar posição de cursor.
  Além do leitor de tela, sem elemento editável não há teclado virtual no celular, IME, ditado, autopreenchimento
  nem o menu de colar do sistema.
- **Navegadores do piso (BrowserStack):** a página traz um autoteste do formulário (valor no `FormData`,
  `form.elements`, `required` e `:invalid`, `<label for>`, `fieldset` desabilitado, reset). Firefox 98
  (Windows 10) e Safari 16.5 (macOS Ventura): 11 de 11. No Safari 16.5, `setFormValue(null)` **não apaga** o valor
  anterior (o checkbox desmarcado continuava indo no envio); o contorno é `setFormValue(new FormData())`. O
  BrowserStack não dá a árvore de acessibilidade nem leitor de tela: lá só foi conferido o formulário.
- **NVDA (`node tests/nvda.mjs`, 2026-12-03):** NVDA portátil sem voz (a fala é lida do log), Chrome visível e
  teclas mandadas pelo sistema. Precisa da janela em primeiro plano e da máquina livre.

  | controle | o que o NVDA anunciou |
  |---|---|
  | checkbox | "Aceito os termos, caixa de seleção, não marcado, exigido, entrada inválida"; Espaço: "marcado" |
  | slider | "Volume, deslizante, 30"; seta: "31" |
  | select | "Cidade, caixa de combinação, Recife, recolhido, abre lista"; seta: "expandido, lista, Curitiba 3 de 3" |
  | texto sem input | "Nome (sem input), edição, Maria"; digitar ecoa "a", "b"; **Home, seta, seta: "M", "M", "M"**; seleção: nada |
  | texto `<input>` | "edição, selecionado, Maria"; Home, seta, seta: "a", "b", "em branco" |
  | texto contenteditable | "edição multilinha, Maria"; Home, seta, seta: "a", "b", "M"; Shift+seta: "M selecionado" |

  Checkbox, slider e select sem input ficam corretos no NVDA. O campo de texto sem input é anunciado e aceita
  digitação, mas o NVDA não acompanha o cursor (repete o primeiro caractere) nem a seleção. O campo da POC não
  implementa cursor próprio; mesmo implementando, o ARIA não tem como informá-lo ao leitor.
- Conclusão: o campo de texto precisa de um elemento editável real (o `<input>`, como a POC já faz, ou um
  contenteditable); os demais controles podem ser só form-associated.

### Memória (2026-12-02)

A mesma tela (N linhas com um checkbox e um botão) em cinco versões:

- **canvas** (`apps/mem/uui.html`): esta abordagem;
- **componentes em DOM** (`wc.html`): os mesmos componentes, com os mesmos recursos (variantes, camada de estado
  animada, anel de foco, desabilitado, teclado, ARIA), como custom elements estilizados por CSS global;
- **componentes em DOM com shadow DOM** (`wc.html?shadow=1`): o mesmo, com um shadow root por componente e folha
  de estilo compartilhada;
- **DOM puro** (`dom.html`): `<button>` e `<input type=checkbox>` nativos com CSS, sem componente nenhum;
- **universal-material** (`um.html`): a biblioteca atual, que faz mais que os outros (ripple, ícones, elevação).

`node tests/mem.mjs` abre um Chrome novo (headless, 1024×768) por medida e lê a memória privada de todos os
processos depois de um GC. Valores em MB **acima de uma página vazia**, mediana de 3.

| linhas | canvas | componentes DOM | idem, shadow DOM | DOM puro | universal-material | canvas ÷ componentes DOM |
|---:|---:|---:|---:|---:|---:|---:|
| 0 | 15 | 3 | 3 | 0 | 7 | — |
| 100 | 52 | 9 | 10 | 8 | 25 | 5,8 |
| 1.000 | 72 | 27 | 32 | 16 | 103 | 2,6 |
| 5.000 | 154 | 95 | 125 | 43 | 403 | 1,6 |

Custo por linha a mais (entre 1.000 e 5.000): canvas 20 KB, componentes em DOM 17 KB, com shadow DOM 23 KB, DOM
puro 7 KB. Ou seja: **por widget, o canvas custa o mesmo que componentes equivalentes em DOM; a diferença é o custo
fixo de uns 40 MB de GPU**, que pesa justamente nas telas de tamanho comum.

De onde vem, com 5.000 linhas (`node tests/memdump.mjs <página A> <página B>` compara por alocador do Chrome):

- **Custo fixo de GPU, uns 35 a 40 MB**, que aparece assim que o canvas pinta texto (com 0 linhas são 7 MB) e não
  depende de quanto se pinta. Com o canvas rasterizado na CPU (`uui-sw`) cai para uns 20 MB.
- **A árvore de elementos sozinha** (`uui-overlay`: os mesmos `<uui-*>` posicionados, sem motor e sem canvas):
  50 MB, o mesmo patamar do DOM puro (46 MB). Como a abordagem mantém um elemento por widget, ela nunca fica
  abaixo do DOM puro.
- **O que a biblioteca soma por cima, uns 55 MB no processo de renderização:**
  - uns 30 MB são heap do Blink reservado e livre (medido: 85 MB reservados para 54 MB em uso). A causa provável,
    **não confirmada**, são as gerações de estilo e layout descartadas na subida (o visual de reserva, depois
    `ready`, depois a geometria). É memória reaproveitável, mas conta como privada;
  - 6 MB de cache de texto do canvas (`PlainTextNode`), um por texto medido com `measureText`. Some quando o motor
    medir texto por conta própria;
  - 6,6 MB de memória do Wasm e 3 MB de heap do JavaScript (2 KB por linha, somados);
  - 6 MB do buffer do canvas, e o resto em estilos menos compartilhados.
- **Corrigido durante a medida:** o motor pintava as linhas de fora da janela, e o Chrome guardava um
  `PlainTextNode` por texto pintado (12 MB com 5.000 linhas). O motor agora corta o que não está visível; a tabela
  já é a de depois.
- O universal-material custa uns 80 KB por linha; não é comparação justa, porque os componentes dele fazem mais.

Limites da medida: Chrome headless num só computador; memória privada inclui o que o alocador reteve de picos; não
foi medido em Firefox nem em Safari; a tela de 5.000 linhas sem lista virtual é um caso de estresse, não um uso real.

#### Com variáveis CSS por componente (2026-12-02)

A comparação que vale é com **componentes em shadow DOM**. As duas versões passaram a aceitar `--uui-bg` e
`--uui-radius` em botão, cartão e checkbox. No shadow DOM é `var()` na folha do componente. No canvas, a
biblioteca lê as duas variáveis com `getComputedStyle` em cada elemento (na conexão, na troca de claro/escuro e no
`refreshTokens()`) e as repassa ao motor; a cascata é a do navegador, então regra por tipo, por classe ou herdada
funciona igual. "Com variáveis" = a página define as duas por tipo e de novo nas linhas pares (`?vars=1`).

| linhas | canvas | canvas, com variáveis | shadow DOM | shadow DOM, com variáveis | canvas ÷ shadow DOM (com variáveis) |
|---:|---:|---:|---:|---:|---:|
| 100 | 54 | 53 | 12 | 8 | 7,0 |
| 1.000 | 71 | 74 | 31 | 33 | 2,3 |
| 5.000 | 150 | 152 | 123 | 125 | 1,2 |

- **As variáveis não custam memória mensurável em nenhuma das duas** (diferenças de 1 a 3 MB, dentro do ruído
  entre execuções).
- O quadro não muda: por componente o canvas custa um pouco menos (20 contra 23 KB por linha), e o custo fixo de
  uns 40 MB de GPU decide as telas de tamanho comum.
- Limite do canvas: o navegador não avisa quando uma variável muda. Trocar uma classe num ancestral não repinta
  sozinho; é preciso chamar `refreshTokens()`. No shadow DOM isso é automático. O tempo da leitura por elemento
  não foi medido.

#### Tela pesada de aplicação, sem o custo fixo (2026-12-02)

`apps/mem/screen.js` gera a mesma tela para as duas bibliotecas: cabeçalho com ações e, por bloco, um formulário
(16 campos, 8 opções), uma tabela de 40 linhas, 24 cartões e duas listas virtuais de 10.000 registros: 703
componentes por bloco. `app-uui.html` é o canvas; `app-wc.html` usa os componentes em shadow DOM de `dcomp.js`.
Janela de 1920×1080. O custo fixo é a mesma página só com o cabeçalho (`?k=0`).

| | canvas | shadow DOM |
|---|---:|---:|
| **custo fixo** (só o cabeçalho) | 124 MB | 4 MB |

MB **acima do custo fixo**:

| blocos | componentes | canvas | shadow DOM | canvas ÷ shadow DOM |
|---:|---:|---:|---:|---:|
| 1 | 703 | 31 | 18 | 1,7 |
| 3 | 2.109 | 45 | 34 | 1,3 |
| 10 | 7.030 | 86 | 77 | 1,1 |

A lista de antes (linha = checkbox + botão), janela de 1024×768, custo fixo de 43 MB no canvas e nenhum mensurável
no shadow DOM:

| linhas | canvas | shadow DOM |
|---:|---:|---:|
| 100 | 6 | 7 |
| 1.000 | 29 | 32 |
| 5.000 | 105 | 127 |

- **Sem o custo fixo, as duas empatam por componente** (uns 9 KB por componente a mais na tela pesada, nas duas).
  Na tela pesada o canvas ainda fica 13 MB acima com um bloco: pintar a tela cheia soma uns 20 MB de GPU ao custo
  fixo, contra 12 MB do shadow DOM.
- **O custo fixo do canvas cresce com a área da janela:** 43 MB em 1024×768 e 124 MB em 1920×1080, uns 50 MB por
  megapixel, quase tudo no processo de GPU. Num Chrome com janela visível (uma execução só) ficou na mesma ordem:
  88 MB em 1920×1080. Em tela de alta densidade (escala 200%) a área em pixels quadruplica; não foi medido.
- Diferenças de até 3 MB entre execuções são ruído.

### Tamanho

- Wasm do motor: 32 KB, só com instruções do WebAssembly 1.0 (conferido por `engine/check-mvp.mjs`).
- `uui.js` com o Wasm embutido em base64: 69 KB.
- A `std` pronta do Rust para `wasm32-unknown-unknown` usa bulk memory, sign-ext e conversões saturantes, que só
  existem em navegador de 2019–2021 em diante. Por isso o build recompila a `std` (`-Zbuild-std`, nightly) com
  `-C target-cpu=mvp`. O `wasm-opt --mvp-features` não detecta isso; o `check-mvp.mjs` sim.

## Problemas e limites encontrados

- **Atributo ou propriedade, conforme o momento.** Antes de o elemento subir de classe, o Vue grava `checked="false"`
  como atributo; depois usa a propriedade. A biblioteca trata `"false"` como falso, mas um CSS do usuário com
  `uui-checkbox[checked]` casaria errado.
- **Angular não põe propriedade de custom element no HTML do servidor.** Estado que precisa aparecer no HTML tem de
  ir por `[attr.x]`.
- **O framework do app dita o piso.** O Angular 22 declara Chrome 119, Firefox 119 e Safari 17; a biblioteca vai bem
  abaixo disso.
- **Estilo inline.** A geometria é gravada em `style.left/top/width/height` de cada elemento; um `:style` do
  framework no mesmo elemento brigaria com isso. Não foi testado.
- **Variáveis CSS do tema** são lidas só na raiz e relidas a pedido (`refreshTokens()`) ou na troca de claro/escuro;
  o navegador não avisa quando uma variável muda.
- **React confere os atributos na hidratação.** Se o motor sobe antes do `hydrateRoot`, o build de desenvolvimento
  do React acusa os atributos que a biblioteca pôs (`ready`, `role`, `tabindex`, `style`). Em produção não confere e
  tudo funciona. O app chama `start()` num `useEffect`, depois da hidratação; com `Suspense` e hidratação parcial
  isso não basta, e a saída robusta é um pacote React fino, como o universal-material já tem.
- **React não liga evento próprio em custom element hidratado.** A prop `onuui-range` funciona sem SSR e não funciona
  depois da hidratação. O app usa `ref` + `addEventListener`. Os eventos nativos (`onClick`, `onChange`) funcionam
  direto.
- **Evento antes do ouvinte (corrigido).** Numa página hidratada depois do primeiro frame, o `uui-range` inicial se
  perde. A biblioteca o reemite por timer enquanto os itens não cobrem a faixa; a primeira versão reemitia só dentro
  de um frame, e com o motor ocioso a lista ficava vazia para sempre.
- **Evento de dentro do `connectedCallback` (corrigido).** O primeiro `uui-range` saía durante o commit do
  framework, e o React de desenvolvimento reclamava de atualização de estado em componente não montado. Agora sai no
  frame seguinte.
- **Avisos que só o build de desenvolvimento mostra.** O roteiro roda contra builds de produção; os dois achados do
  React acima vieram de builds de desenvolvimento, fora da suíte.
- **Fora do escopo desta POC:** desempenho de quadro (medido na `poc-flutter-canvas`), leitor de tela de verdade (NVDA),
  rolagem por toque, seleção de texto e busca na página, IME, HTML arbitrário dentro de um componente, e o custo de
  ter um elemento por widget em telas grandes.

## Estrutura

```
engine/        o motor mínimo em Rust (árvore retida, layout, display list), sem dependências
  check-mvp.mjs  acusa instruções de fora do WebAssembly 1.0
core/src/      uui.js (custom elements + pintura no Canvas2D, ES2017), uui.css (visual de reserva)
apps/          vanilla, vue, vue-ssr, react, react-ssr, angular, angular-ssr (o mesmo app em todos); mem (medição), a11y-form
tests/         o roteiro do Playwright, os medidores de memória (mem.mjs, memdump.mjs), a11y-form.mjs e nvda.mjs
build.mjs      compila o motor e gera core/dist
serve.mjs      servidor estático de todos os apps
```
