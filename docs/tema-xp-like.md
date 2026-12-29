# Tema "XP-like moderno"

Estado: **aprovado pelo Eric** (protótipo aprovado, registrado em 2026-12-09). Implemented in `crates/uui-theme-era`
(`src/xp_like.rs`, `src/xp_like/`); the source of every value is in its `ORIGEM-xp-like.md`.

O que este documento propõe: as medidas, a paleta e as regras de desenho de cada controle do tema padrão do XP.
O lugar dele na arquitetura está em [`estrutura-e-fronteira.md`](estrutura-e-fronteira.md) §3.6, e o custo no
hardware mínimo em [`tecnica-de-desenho.md`](tecnica-de-desenho.md) §3.7.

## 1. Decisões que valem aqui (Eric, 2026-12-08)

- **Dimensions follow the original (Eric, 2026-12-22).** This replaces the part of the rules below that forbade every
  measure of the original:
  - the controls and the frame have the **dimensions** of the original system (height, width, padding, font, border);
  - the **drawing, the colours and the shapes stay ours**: palette (§3), gradients, radii, marks, glyphs, caption buttons;
  - a dimension enters only with an allowed source (the bridge, what the vendor published, the public interface of
    the host). What has none stays our own choice and is marked so (§4). Values that come from the Luna look itself,
    or from prior knowledge, are not used as facts.
- **O Luna não entra, em nada.** Os controles também são protegidos, não só a moldura. O tema é desenho original
  nosso em tudo: moldura, barra de título, botões, check box, rádio, campos, combo, barra de progresso, grupos,
  menus, barra de tarefas e botão Iniciar.
- **No bitmap, shape or exact colour of Luna** (dimensions: see the item above).
  - Every colour of this document is our choice, from a scale of ours (§3).
  - Onde o resultado lembra a época (título azul em degradê, Iniciar verde, cantos arredondados, foco laranja), é
    escolha nossa inspirada na referência abaixo, e está dito assim.
  - No number was taken from a screenshot of the original, nor measured on the reference image.
- **Ícones e papel de parede são nossos.**
  - Nada que lembre o "Bliss" nem os ícones do XP.
  - Nenhum logotipo do Windows, nem no botão Iniciar.
  - Os glifos do tema (setas, marca, X de fechar, minimizar, maximizar, restaurar) são nossos, gerados de poucos parâmetros.
- **Tem de caber no i586 com 16 MB.** Tudo é desenhável pelas primitivas do degrau 0 do `Target`: `fill`,
  `gradient` em faixas, máscaras de canto com pouco ou nenhum anti-aliasing, e `pattern`.

**Referência visual:** uma imagem de inspiração gerada, enviada pelo Eric em 2026-12-08. Não é um tema do original e
não entra no repositório. Dela vêm só ideias gerais:
- moldura com cantos arredondados em cima e título branco sobre degradê azul suave;
- minimizar e maximizar em azul claro, e fechar em vermelho, todos arredondados;
- área cliente quase branca;
- botões com degradê branco-cinza leve e foco como contorno laranja arredondado;
- marca azul na check box e no rádio;
- barra de progresso verde;
- painel lateral com grupos de cabeçalho arredondado e seta de recolher;
- barra de tarefas azul com botão Iniciar verde arredondado;
- tipografia sem serifa limpa.

## 2. Dois modos de desenho

| | **moderno** (padrão em 32 e 16 bpp) | **época** (i586, 8 bpp, ou por escolha) |
|---|---|---|
| cantos | máscara A8 com no máximo 2 px de borda suave | máscara A1, sem anti-aliasing |
| degradê | uma cor por linha (DDA inteiro); em 16 bpp, com pontilhado ordenado | em faixas de 4 px, sem pontilhado; em 8 bpp, a cor do meio, sólida |
| contorno de foco | 2 px, canto A8 | 2 px, canto A1 |
| sombra, desfoque, transparência | não usa | não usa |

- **Mesma geometria:** os dois modos têm as mesmas medidas; só muda a suavidade.
- **Quem escolhe:** o modo é escolha do consumidor. Por padrão, segue a profundidade da tela.

## 3. Paleta

Escala nossa, construída para este tema: um azul, um cinza frio, e um acento de cada cor (verde, vermelho, laranja).
Os valores estão em `0x00RRGGBB` (`Rgb`).

| nome | valor | uso |
|---|---|---|
| `azul-900` | `#1B3A73` | texto de cabeçalho do painel lateral |
| `azul-700` | `#2655AE` | fim do degradê do título ativo, barra de tarefas (baixo), borda da moldura ativa |
| `azul-600` | `#3166C4` | marca da check box e do rádio, seleção, barra de tarefas (cima) |
| `azul-500` | `#4A7FD4` | começo do degradê do título ativo, borda do campo com foco, segunda borda do botão padrão |
| `azul-400` | `#729DDF` | borda sob o mouse, linha de luz da barra de tarefas |
| `azul-300` | `#A3C0EC` | botões de minimizar e maximizar (baixo), barra de rolagem (baixo) |
| `azul-200` | `#C4D6F3` | botões de minimizar e maximizar (cima), fundo do painel lateral (cima) |
| `azul-100` | `#DEE8F9` | item de menu selecionado, cabeçalho do grupo do painel (baixo) |
| `azul-50` | `#F0F5FD` | corpo do grupo do painel |
| `frio-900` | `#1E2633` | texto |
| `frio-600` | `#5E6A7D` | glifos (setas), borda da check box e do rádio |
| `frio-500` | `#8A95A6` | borda do botão e do campo |
| `frio-400` | `#A9B2C0` | borda do menu suspenso, trilho da barra de progresso |
| `frio-300` | `#C7CED9` | borda desativada, borda da caixa de grupo |
| `frio-200` | `#DCE1E8` | separadores, botão apertado (cima) |
| `frio-100` | `#ECEFF3` | trilho da barra de rolagem, fim do degradê do botão |
| `frio-50` | `#F5F7FA` | face do diálogo |
| `branco` | `#FFFFFF` | área cliente, campo, menu suspenso, começo do degradê do botão |
| `cinza-texto` | `#99A2AF` | texto desativado |
| `inativo-alto` | `#9AB0D6` | começo do degradê do título inativo |
| `inativo-baixo` | `#8199C4` | fim do degradê do título inativo |
| `verde-alto` | `#66C25A` | barra de progresso e Iniciar (cima) |
| `verde-baixo` | `#3E9A47` | barra de progresso e Iniciar (baixo) |
| `verde-borda` | `#2F7A37` | borda do Iniciar |
| `vermelho-alto` | `#DA5A4F` | fechar (cima) |
| `vermelho-baixo` | `#B93D33` | fechar (baixo) |
| `vermelho-borda` | `#93302A` | borda do fechar |
| `laranja-foco` | `#EF8F2C` | contorno de foco |

**Cores do sistema contra cores do desenho:**
- O que corresponde a uma cor do sistema vem da tabela que o consumidor passa (`colors` de `Theme::draw`), e o
  padrão dela (`default_colors`) é tirado desta paleta:

  | parte | índice da tabela |
  |---|---|
  | face do diálogo | `COLOR_3DFACE` |
  | área cliente | `COLOR_WINDOW` |
  | texto | `COLOR_WINDOWTEXT`, `COLOR_BTNTEXT` |
  | seleção | `COLOR_HIGHLIGHT`, `COLOR_HIGHLIGHTTEXT` |
  | texto desativado | `COLOR_GRAYTEXT` |
  | título | `COLOR_ACTIVECAPTION`, `COLOR_GRADIENTACTIVECAPTION`, e os inativos |

- O resto (bordas, degradês de botão, acentos) é cor própria do desenho e não muda com `SetSysColors`.
- **Na box,** o que o programa vê no `GetSysColor` com este visual é a pergunta FR11 de `estrutura-e-fronteira.md`.

## 4. Dimensions

In the box, what the program observes (caption height, border, scroll bar, menu) comes from the bridge through the
personality, and the theme draws in the rectangle it receives. The numbers below are the answers of the theme
(`Theme::metric`, `Theme::preferred`, `Style::size`) for the apps of universal-ui, in logical pixels. Each one is a
token (`uui.size.*`, `uui.corner.*`, `uui.text.*`), so an app can change it.

Sources, in short (the full list is in `ORIGEM-xp-like.md`): **bridge** = measured on XP by the bridge; **vendor** =
published by the vendor; **host** = the classic controls (version 5) of the host, whose layout agrees with the one
measured on XP; **ours** = no allowed source, our choice.

| measure | value | source |
|---|---|---|
| caption height | 26 | bridge |
| sizing border | 4: 1 dark outside, the rest in the title colour | bridge |
| fixed and dialog border | 3 | bridge |
| caption button | 22 x 20, 2 apart; the last one ends on the client line (Eric's rule, 2026-12-08); centred in the caption | ours |
| radius of the top corners of the window | 6; the bottom ones are square | ours |
| menu bar | 20 | bridge |
| scroll bar | 17 | bridge |
| button | 23 high, at least 75 wide, 10 on each side of the label | bridge, vendor; the padding is ours |
| tool-bar button | 23 x 22 | bridge |
| check box, radio | 13; the radio has the size of the box, so that both have one centre | host; the radio is ours (12 there, half a pixel off its cell) |
| row of a check box | 16; 5 from the box to the label | vendor |
| field | 23 high, 3 from the edge to the text | vendor, bridge |
| drop-down list | 21 high; drop button 17 wide | bridge |
| slider | thumb 11 x 22 in an area of 24, groove of 4 | bridge |
| tab | 20 for the current one, 2 less for the others; 6 on each side of the label | bridge |
| list row, column header | 17 | host |
| tree row | 16, 19 per level | bridge |
| tool bar | 23 | vendor |
| status bar | 23 | bridge |
| calendar day | 23 x 15 | bridge |
| between related controls; dialog margin | 6; 11 | vendor |
| side of a group box | 14 | vendor |
| progress bar | 16 | ours (the program chooses it) |
| menu item, separator, margin, column of marks | 22, 7, 3, 24 | ours |
| segment, side-bar item; chip | 23; 21 | ours, from the button and the drop-down list |
| radius: button and most controls; check box, field, tooltip; group box | 3; 2; 4 | ours |
| progress bar radius | 3 outside, 2 in the filled part | ours |
| task pane header | radius 5, on top only | ours |
| focus outline | 2 thick, 1 inside the border, radius of the control less 1; around a button and 1 away from it (`looks.md`) | ours |

**Fonts** (`temas.md` §7), measured by the bridge: controls in Tahoma 11, regular, line 13; window caption in Trebuchet
MS 13 bold, line 18. Segoe UI, then the sans serif of the host, are our fallbacks. No font enters the repository.

**Scale and marks.** Every measure is converted once with `Tuning::scale`. A mark made of whole pixels takes the parity
of its box, so it leaves the same space on both sides at any scale; the dot of the radio is drawn around the exact centre
of its ring. At 100 % a mark may thus be one pixel larger or smaller than its nominal size.

**Tokens.** `uui.color.accent` recolours all the blues of §3, in the same steps; the other colours, the corners and the
`smooth` effect change what their names say. Only the elevated card has a shadow of its own, soft, 2 down and 6 around;
`uui.effect.shadow` gives one to menus, dialogs and tooltips, or takes away that of the card.

## 5. Regras de desenho por controle

Convenções da tabela:
- **degradê:** sempre vertical, de cima para baixo;
- **borda arredondada:** 4 `fill` retos mais 4 máscaras de canto do raio dado;
- **"sob o mouse":** o bit `State::HOT`.

| parte | normal | sob o mouse | apertado | foco | desativado |
|---|---|---|---|---|---|
| **botão** (`PushButton`) | degradê `branco`→`frio-100`; borda `frio-500`, raio 3 | borda `azul-400` | degradê `frio-200`→`frio-50`; rótulo desce 1 px | contorno `laranja-foco` | face `frio-50` lisa; borda `frio-300`; texto `cinza-texto` |
| **botão padrão** (`State::DEFAULT`) | o normal, mais uma segunda borda de 1 px `azul-500` por dentro | — | — | — | — |
| **check box** | caixa: degradê `branco`→`frio-100`; borda `frio-600`, raio 2 | borda `azul-400` | degradê invertido | contorno de foco em volta do rótulo (a personalidade dá o retângulo) | borda `frio-300`, marca `cinza-texto` |
| marcada / mista | marca nossa de 2 px em `azul-600`; misto: quadrado `azul-600` de cerca de 6 × 6 centrado | | | | |
| **rádio** | círculo com o mesmo degradê; borda `frio-600` | borda `azul-400` | degradê invertido | como a check box | borda `frio-300` |
| marcado | ponto `azul-600` de 5 px de diâmetro | | | | |
| **caixa de grupo** | borda 1 px `frio-300`, raio 4; a legenda interrompe a linha de cima, em `azul-700` | — | — | — | legenda `cinza-texto` |
| **campo** (`FieldFrame`) | interior `COLOR_WINDOW`; borda `frio-500`, raio 2 | borda `azul-400` | — | borda `azul-500` | borda `frio-300`, interior `frio-50` |
| **combo** (`DropButton`) | segmento à direita, dentro do campo, largura = barra de rolagem; degradê de botão, sem borda própria, linha de 1 px `frio-200` à esquerda; seta `frio-600` | degradê `azul-50`→`azul-200` | degradê invertido | — | seta `cinza-texto` |
| **buttons of a number field** | two, one above the other, each with the face, the line on the left and the arrow of the combo button; one more line of 1 px `frio-200` between them | as the combo button | as the combo button | — | as the combo button |
| **list of the combo** | the option the pointer or the keyboard is on is solid `COLOR_HIGHLIGHT` with `COLOR_HIGHLIGHTTEXT`, as the selected row of a list, and not as a menu item | — | — | — | — |
| **barra de rolagem** | trilho `frio-100`. Polegar e setas: degradê `azul-200`→`azul-300`, borda `azul-400`, raio 3; no polegar, 3 traços de 1 px `azul-50` no centro | degradê mais claro um passo | degradê invertido | — | trilho só, sem polegar |
| **barra de progresso** | trilho `branco` com borda `frio-400`, raio 3; parte cheia contínua (sem blocos, escolha nossa), degradê `verde-alto`→`verde-baixo`, raio 2, a 1 px da borda | — | — | — | — |
| **alça de tamanho** | 6 pontos de 2 × 2 `frio-500` em diagonal | — | — | — | — |
| **retângulo de foco** (`FocusRect`) | contorno de 2 px `laranja-foco`, raio do controle menos 1 (não pontilhado, escolha nossa) | — | — | — | — |

### 5.1 Moldura e título

| parte | ativa | inativa |
|---|---|---|
| **borda** (`WindowBorder`) | 1 px `azul-700` por fora; o resto da espessura em `azul-600`; cantos de cima com raio 6 sobre o fundo de trás (máscara) | 1 px `inativo-baixo`; resto `inativo-alto` |
| **título** (`Caption`) | degradê `azul-500`→`azul-700`; 1 px `azul-400` na primeira linha, como luz; título `branco`, negrito, sem sombra | degradê `inativo-alto`→`inativo-baixo`; título `azul-50` |
| **minimizar, maximizar, restaurar, ajuda** | degradê `azul-200`→`azul-300`; borda 1 px `azul-700`, raio 4; glifo `azul-900` | o mesmo, com o glifo `azul-700` |
| **fechar** | degradê `vermelho-alto`→`vermelho-baixo`; borda `vermelho-borda`, raio 4; X `branco` de 2 px | degradê dessaturado, `inativo-alto`→`inativo-baixo`; X `azul-50` |
| botões apertados | degradê invertido | — |
| botões sob o mouse | um passo mais claro | — |
| **menu de sistema** (`CaptionButton::SystemMenu`) | o ícone da janela, que é do consumidor; sem caixa | — |

Os glifos são nossos, centrados, gerados de parâmetros (`src/pixel.rs`); os tamanhos nominais são:
- **minimizar:** uma barra de 8 × 2 em baixo;
- **maximizar:** um quadrado de 9 × 8 com 2 px em cima;
- **restaurar:** dois quadrados de 7 × 6 deslocados;
- **fechar:** um X de 8 × 8.

### 5.2 Menus

| parte | desenho |
|---|---|
| **barra de menus** | fundo `COLOR_3DFACE`; sem linha embaixo |
| **item da barra, selecionado** | `azul-100` com borda `azul-400`, raio 3; texto `frio-900` |
| **menu suspenso** | fundo `branco`; borda 1 px `frio-400`; cantos retos (menus têm de abrir rápido; escolha nossa) |
| **item do suspenso, selecionado** | `azul-100` com borda `azul-400`, raio 3, a 2 px das bordas do menu |
| **separador** | 1 px `frio-200`, com 4 px de margem dos lados |
| **marca e seta** | glifos nossos em `frio-900`, ou `cinza-texto` se o item estiver desativado |

### 5.3 Painel lateral, barra de tarefas e Iniciar

> **2026-12-28 [D]:** the rail and the side bar (`Common::SideBar`) are no longer blue: they are the neutral grey `#F3F3F3`, with a
> line at the end, and the chosen item is `azul-200` with its icon in `azul-600`. The panel of tasks (`Common::TaskPane`) stays as below.
> See `looks.md`, also for the kinds of button and the switch.

São partes que o `uui_theme::Part` ainda não tem. Entram numa rodada F, com os nomes:
`TaskPane`, `TaskPaneHeader`, `TaskPaneBody`, `Taskbar`, `StartButton`, `TaskButton`, `TrayArea`, `ProgressTrack` e
`ProgressFill`. A barra de progresso também falta hoje.

| parte | desenho |
|---|---|
| **fundo do painel lateral** | degradê `azul-200`→`azul-300` |
| **cabeçalho do grupo** | degradê `branco`→`azul-100`, raio 5 só em cima; título `azul-900` negrito; à direita, um círculo de 16 com borda `azul-400` e a seta (para cima ou para baixo), que é o ícone do componente |
| **corpo do grupo** | `azul-50`, borda 1 px `branco`, cantos de baixo retos |
| **barra de tarefas** | degradê `azul-600`→`azul-700`; 1 px `azul-400` na primeira linha |
| **Iniciar** | pílula, degradê `verde-alto`→`verde-baixo`, borda `verde-borda`; rótulo "Iniciar" `branco` negrito; à esquerda, uma marca nossa (um círculo de 12 px `branco` com um ponto `verde-baixo`), nunca o logotipo do Windows |
| **botão da barra de tarefas** | normal: `azul-500`, borda `azul-400`, raio 3, texto `branco`; janela ativa: `azul-700`, borda `azul-600` (afundado); sob o mouse: um passo mais claro |
| **área de notificação** | faixa `azul-500` com 1 px `azul-400` à esquerda |

**Fundo da área de trabalho:** não faz parte do tema. O padrão do consumidor é uma cor lisa ou um degradê nosso,
sem imagem.

## 6. Custo no hardware mínimo

| parte | primitivas por pintura (modo época) |
|---|---|
| botão | 1 `gradient` + 4 `fill` + 4 `mask`, e mais 4 + 4 com foco |
| check box, rádio | 1 `gradient` + 4 `fill` + 4 `mask` + 1 `mask` da marca |
| campo | 1 `fill` + 4 `fill` + 4 `mask` |
| título e moldura | 1 `gradient` + uns 12 `fill` e `mask` + 3 botões de 1 `gradient` + 8 |

- **Máscaras de canto:** uma por raio (2, 3, 4, 5, 6 e 8), em A1 e A8. A quarta parte de um círculo de raio 8 em A8
  tem 64 bytes, então o conjunto todo fica abaixo de 2 KB.
- **Meta:** o H6 da `tecnica-de-desenho.md` §6.5, até 1,5× o custo do tema 9x.

## 7. Testes

- **Imagens de referência:** uma por parte, estado e modo (moderno e época), em `tests/reference/` do crate do
  tema. São trava de regressão do nosso desenho.
- **Marks:** at 100 to 300 %, every mark is in the exact middle of its box (`tests/scaled.rs`).
- **Contrato:** um teste por cor e por medida deste documento, with the source of each dimension. A mudança passa pelo documento e pelo teste juntos.
- **Coincidência com o Luna:** este lado não conhece os valores do Luna e não deve conhecer. A conferência é um
  pedido em `../../pedidos/`: o lado sujo compara a lista da §3 com o original e devolve só os nomes que
  coincidem, sem o valor do original. Cada nome devolvido muda de valor aqui. The dimensions of §4 are out of it: since
  2026-12-22 they follow the original on purpose. **[P]** (XL7)

## 8. Pendências

| marca | decisão |
|---|---|
| XL1 | a paleta da §3; the dimensions of §4 were settled on 2026-12-22 (§1), and those marked ours change if the bridge answers them (caption buttons, popup menu, themed column header) |
| XL2 | os dois modos (moderno e época) e a escolha pela profundidade da tela |
| XL3 | foco como contorno laranja sólido (não pontilhado) em todos os controles |
| XL4 | barra de progresso contínua e menu suspenso de cantos retos |
| XL5 | as partes novas da §5.3 no `uui_theme::Part` |
| XL6 | a marca nossa no botão Iniciar |
| XL7 | o pedido ao lado sujo para conferir coincidências com o Luna (§7) |
