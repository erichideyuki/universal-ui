# Tema "7-like moderno"

Estado: **aprovado pelo Eric em 2026-12-08** (desenho e mockup; as pendências 7L6 a 7L10 continuam abertas, §8).
Nada foi implementado nem medido. O mockup é
[`mockups/7-like.html`](mockups/7-like.html) (autocontido; abre direto no navegador).

O que este documento propõe: as medidas, a paleta e as regras de desenho de cada controle do tema padrão do 7. É o
irmão do [`tema-xp-like.md`](tema-xp-like.md) e segue a mesma forma. O lugar dele na arquitetura é o mesmo do XP-like
(`estrutura-e-fronteira.md` §3.6): uma fonte de tema desenhada no `ubox-ui-era`, que hoje resolve o 7 para o pintor
do 10/11.

## 1. Decisões que valem aqui (Eric, 2026-12-08)

- **O Aero não entra, em nada.** Moldura, vidro e controles são desenho nosso.
- **Sem área de trabalho, barra de tarefas e Iniciar.** O UniversalBox não os tem: ele roda os programas, e as
  janelas deles aparecem como janelas no host. O tema cobre só o que fica dentro dessas janelas e a moldura delas.
- **Evocação da época, não cópia.** A primeira versão (moldura azul-noite, tirada da imagem de inspiração) ficou
  longe demais da época, e a borda escura demais (Eric, 2026-12-08). Esta versão usa o que caracteriza a época:
  moldura clara de "vidro" azul-céu e botões com brilho em dois tons. É uma evocação, como o XP-like.
- **Nenhum bitmap, medida ou cor exata do original.**
  - Cada número deste documento é escolha nossa, tirado de uma escala nossa (§3).
  - Onde o resultado lembra a época (vidro claro com brilho, botões em dois tons, fechar vermelho agrupado com os
    outros botões, trilha de endereço, painel de navegação), é escolha nossa, e está dito assim.
  - Nenhum número foi tirado de captura do original, nem medido em pixels da imagem de referência.
  - Quanto mais perto da época, mais pesa a conferência de coincidências pelo lado sujo (7L9).
- **Ícones são nossos.**
  - Nada que lembre os ícones do 7.
  - Nenhum logotipo do Windows.
  - Os glifos do tema (setas, marca, X, minimizar, maximizar, lupa, voltar, avançar) são tabelas de pixels nossas.
- **A moldura é vidro (Eric, 2026-12-08).** Ela deixa ver o que está atrás da janela, desfocado onde houver GPU.
  O vidro desce de nível conforme o que o renderer e o host oferecem (§2): com desfoque (degrau 2), translúcido sem
  desfoque (degrau 1, alfa) e opaco (degrau 0), até a variante sem efeito do hardware mínimo. O título não tem halo.
- **O desenho de base cabe no degrau 0 do `Target`:** `fill`, `gradient` em faixas, máscaras de canto e `pattern`.
  A translucidez e o desfoque são camadas a mais, nos degraus 1 e 2 (`tecnica-de-desenho.md` §3.4).

**Referência visual:** uma imagem de inspiração gerada, enviada pelo Eric em 2026-12-08. Não é um tema do original e
não entra no repositório. Dela vêm só ideias gerais:
- título à esquerda;
- fechar vermelho, agrupado com minimizar e maximizar no canto;
- barra de endereço em trilha, com voltar e avançar redondos e caixa de busca;
- barra de comandos clara;
- painel de navegação à esquerda com grupos recolhíveis;
- conteúdo branco com seções de cabeçalho e linha fina;
- campos claros de canto levemente arredondado, o com foco de borda azul;
- check box azul preenchida;
- barra de progresso verde.

A imagem tinha a moldura e os botões do título escuros; aqui ficaram claros (acima). Também tinha barra de tarefas e
área de trabalho, que ficam de fora.

## 2. Níveis do vidro e modos de desenho

**Níveis do vidro** (só a moldura; o resto da janela é igual em todos):

| nível | degrau | moldura | quando |
|---|---|---|---|
| **vidro com desfoque** | 2 | o degradê da moldura com alfa por pixel, sobre o que está atrás desfocado (raio 7) e um pouco mais saturado | renderer de GPU e host com compositor |
| **vidro sem desfoque** | 1 | o mesmo degradê, com alfa por pixel mais alto (o título continua legível sem o desfoque) | alfa no software ou no GDI; host com compositor |
| **opaco** | 0 | o degradê em dois segmentos, sem alfa | sem compositor no host, ou por escolha |
| **sem efeito** | 0 | cor lisa | i586, 8 bpp, ou por escolha |

- **Alfa da moldura** (escolha nossa, a medir): com desfoque, 0,50 no brilho e 0,40 no corpo; sem desfoque, 0,66 e
  0,58; janela inativa, 0,70 e 0,80. As cores são as do degradê opaco (§5.1).
- **Fica opaco em todos os níveis:** botões do título, trilha, busca, voltar e avançar, e a área cliente.
- **Quem escolhe:** o consumidor, pelo degrau que o renderer oferece e pelo que o host permite. Mostrar o que está
  atrás de uma janela de topo depende do compositor do host, e não do tema (7L10).

**Modos de desenho do resto** (os mesmos do XP-like):

| | **com efeito** (padrão em 32 e 16 bpp) | **sem efeito** (i586, 8 bpp, ou por escolha) |
|---|---|---|
| moldura | um dos três primeiros níveis acima; no opaco, degradê vertical em dois segmentos (§5.1) e linha de luz de 1 px | cor lisa, sem linha de luz |
| botões com brilho (botão, botões do título, voltar e avançar, parte cheia do progresso) | dois degradês, um em cada metade da altura | um degradê de uma cor por linha, da cor de cima da metade de cima à de baixo da de baixo; botões do título e redondos lisos |
| outros controles (check box, abas, rolagem...) | degradê de uma cor por linha | degradê em faixas de 4 px; em 8 bpp, a cor do meio, sólida |
| cantos | máscara A8 com no máximo 2 px de borda suave | máscara A1 |
| sombra, desfoque, transparência | não usa | não usa |

- **Mesma geometria:** todos os níveis e modos têm as mesmas medidas.
- **Quem escolhe:** o consumidor. Por padrão, segue a profundidade da tela, como no XP-like.
- **No mockup:** os quatro botões de modo mostram os quatro níveis do vidro; o "sem efeito" deixa também os botões
  do título e os redondos lisos. A janela do visualizador, atrás, tem uma imagem nossa colorida só para o vidro
  aparecer.
  As faixas de 4 px e o 8 bpp dos controles são os mesmos do XP-like e estão demonstrados no `xp-like.html`.

## 3. Paleta

Escala nossa, construída para este tema: um azul "vidro" claro para a moldura, um "fosco" cinza-azulado para a
moldura inativa, um azul "céu" de acento, um cinza "névoa" claro, e acentos verde e vermelho. Os valores estão em
`0x00RRGGBB` (`Rgb`).

| nome | valor | uso |
|---|---|---|
| `vidro-borda` | `#6A88AC` | borda externa da moldura, borda e divisórias da faixa dos botões do título, borda dos campos da barra de navegação |
| `vidro-linha` | `#8BA6C6` | linha entre a moldura e a área cliente |
| `vidro-luz` | `#E6F0FA` | linha de luz da moldura |
| `vidro-100` | `#D2E3F5` | começo do brilho da moldura |
| `vidro-200` | `#BDD4EE` | fim do brilho da moldura |
| `vidro-300` | `#A8C5E7` | moldura (meio), moldura lisa |
| `vidro-400` | `#95B6DE` | moldura (baixo) |
| `fosco-alto` | `#E6EBF1` | moldura inativa (cima) |
| `fosco-meio` | `#DAE1E9` | moldura inativa (meio), moldura inativa lisa |
| `fosco-baixo` | `#CFD7E1` | moldura inativa (baixo) |
| `fosco-borda` | `#A2AFBF` | borda da moldura inativa, da faixa dos botões inativos e da área cliente inativa |
| `titulo-inativo` | `#6E7A8A` | título da janela inativa |
| `ceu-800` | `#174A8A` | texto do cabeçalho de seção, borda da check box marcada, borda do voltar, borda do ícone de informação |
| `ceu-700` | `#1F5FAF` | cabeçalho de grupo do painel, legenda da caixa de grupo, marca (baixo), voltar (baixo) |
| `ceu-600` | `#2A74CC` | marca (cima), borda do botão padrão, borda do campo com foco, seleção de lista, voltar (meio, embaixo) |
| `ceu-500` | `#4A90DE` | contorno de foco, borda da check box sob o mouse, botões do título apertados (baixo) |
| `ceu-400` | `#74ABE8` | borda sob o mouse, voltar (meio, em cima), botões do título sob o mouse (baixo) |
| `ceu-300` | `#9CC4EF` | borda do item selecionado, botões do título (baixo), voltar (cima), botão apertado (baixo) |
| `ceu-200` | `#C6DDF7` | botões do título (meio, embaixo), botão sob o mouse (baixo), linha interna do campo com foco, linhas da barra de comandos |
| `ceu-100` | `#DFECFB` | item selecionado (fundo), barra de comandos (baixo), botão sob o mouse (meio, embaixo) |
| `ceu-50` | `#F0F6FD` | item sob o mouse (fundo), barra de comandos (cima), botões do título (meio, em cima) |
| `nevoa-900` | `#1A2330` | texto, título ativo, glifos dos botões do título |
| `nevoa-700` | `#4A5667` | glifos (setas, lupa, divisas da trilha) |
| `nevoa-500` | `#8692A3` | borda do botão, da check box, do rádio e do menu suspenso; glifos dos botões do título inativos |
| `nevoa-400` | `#A8B3C1` | borda do campo, da lista, do polegar, das abas e do trilho do progresso; glifo do avançar desativado |
| `nevoa-300` | `#C5CED9` | borda desativada, borda da caixa de grupo |
| `nevoa-200` | `#DCE2E9` | separadores, linha de seção, botão (baixo), botões do título inativos (baixo) |
| `nevoa-100` | `#EBEFF4` | trilho da rolagem e do progresso, botão (meio, embaixo) |
| `nevoa-50` | `#F6F8FA` | face do diálogo, coluna de ícones do menu, botão (meio, em cima) |
| `branco` | `#FFFFFF` | área cliente, painel de navegação, campo, menu suspenso, começo do brilho dos botões |
| `cinza-texto` | `#9AA3AF` | texto desativado |
| `verde-brilho` | `#97DE9C` | barra de progresso (cima) |
| `verde-alto` | `#6CCB74` | barra de progresso (meio, em cima) |
| `verde-medio` | `#44AD4F` | barra de progresso (meio, embaixo) |
| `verde-baixo` | `#33943E` | barra de progresso (baixo) |
| `vermelho-brilho` | `#F0A39A` | fechar (cima) |
| `vermelho-claro` | `#E66F66` | fechar (meio, em cima) |
| `vermelho-alto` | `#D4483F` | fechar (meio, embaixo) |
| `vermelho-baixo` | `#B0322B` | fechar (baixo) |
| `vermelho-borda` | `#7E221D` | fechar apertado (baixo) |

**Cores do sistema contra cores do desenho:** a mesma regra do XP-like (`tema-xp-like.md` §3).

| parte | índice da tabela | padrão |
|---|---|---|
| face do diálogo | `COLOR_3DFACE` | `nevoa-50` |
| área cliente | `COLOR_WINDOW` | `branco` |
| texto | `COLOR_WINDOWTEXT`, `COLOR_BTNTEXT` | `nevoa-900` |
| seleção | `COLOR_HIGHLIGHT`, `COLOR_HIGHLIGHTTEXT` | `ceu-600`, `branco` |
| texto desativado | `COLOR_GRAYTEXT` | `cinza-texto` |
| título ativo | `COLOR_ACTIVECAPTION`, `COLOR_GRADIENTACTIVECAPTION`, `COLOR_CAPTIONTEXT` | `vidro-200`, `vidro-400`, `nevoa-900` |
| título inativo | `COLOR_INACTIVECAPTION`, `COLOR_GRADIENTINACTIVECAPTION`, `COLOR_INACTIVECAPTIONTEXT` | `fosco-alto`, `fosco-baixo`, `titulo-inativo` |

- O resto (bordas, degradês, acentos, o brilho da moldura e dos botões) é cor própria do desenho e não muda com
  `SetSysColors`.
- **Na box,** o que o programa vê no `GetSysColor` com este visual é a mesma pergunta FR11 de
  `estrutura-e-fronteira.md`, agora para o 7 (§8, 7L8).

## 4. Medidas

Como no XP-like: na box, as medidas que o programa observa vêm do bridge pela personalidade, e o tema desenha no
retângulo que recebe. Os números abaixo são os padrões do tema (`Theme::metric`, `Theme::preferred`) para os apps do
universal-ui e dizem como o desenho se distribui dentro de um retângulo de qualquer tamanho.

| medida | valor | observação |
|---|---|---|
| altura do título | 30 | o título fica à esquerda, depois do ícone, sem negrito |
| botões do título | **aprovado:** grupo solto, centrado na altura do título (4 px acima e abaixo); altura 20; minimizar e maximizar 28 de largura, fechar 40; raio 4 nos quatro cantos do grupo. **Descartada:** a faixa colada no topo (altura 21, fechar 46, raio 4 só embaixo), que fica no mockup só para comparação | divisórias de 1 px entre eles. Nos dois desenhos, o último botão termina na linha da área cliente, sem invadir a borda: a 5 px da borda de fora na janela redimensionável e a 3 px na fixa (regra do Eric, 2026-12-08, a mesma do XP-like) |
| borda redimensionável | 6 | 1 px `vidro-borda` por fora + 4 de moldura + 1 px `vidro-linha` em volta da área cliente |
| borda fixa e de diálogo | 4 | 1 + 2 + 1 |
| raio dos cantos da janela | 6, nos quatro cantos | |
| barra de navegação (dentro da moldura) | 36 | botões redondos de 26 de diâmetro; campo da trilha e busca com 24 de altura; busca com 220 de largura; 6 px entre as peças |
| barra de comandos | 32 | botões de texto com 24 de altura, raio 3 |
| painel de navegação | 200 de largura | cabeçalho de grupo 24; item 22, recuado 22 |
| cabeçalho de seção do conteúdo | 24 | linha de 1 px centrada na altura, do fim do texto até a borda, a 8 px do texto |
| altura da barra de menus | 22 | |
| item do menu suspenso | 24 | coluna de ícones de 30 + 1 px de linha |
| barra de rolagem | 16 | 1 px de linha do lado de dentro + 15 de botões e polegar |
| altura mínima do botão | 24 | raio 3; o brilho divide a altura ao meio |
| caixa da check box | 14 × 14, raio 2 | |
| rádio | 14 de diâmetro | |
| campo | altura 23; raio 3; 1 px de borda | `FieldInset` = 2 (borda + 1 px de folga) |
| item de lista | 20 | |
| barra de progresso | altura 16; raio 3 por fora, 2 na parte cheia | |
| caixa de grupo | raio 4 | |
| abas | altura 22, a selecionada 25; raio 3 só em cima | |
| contorno de foco | 2 px, a 1 px por dentro da borda, raio 2 | |

**Fontes:** as mesmas do XP-like (Segoe UI, depois Tahoma, depois a sem serifa do host). Título em peso normal,
13 px; texto dos controles 12 px; cabeçalho de seção 13 px.

## 5. Regras de desenho por controle

Convenções: as do `tema-xp-like.md` §5 (degradê vertical de cima para baixo; borda arredondada = 4 `fill` + 4 máscaras;
"sob o mouse" = `State::HOT`). **Brilho** `A→B | C→D` quer dizer: na metade de cima, degradê de A para B; na de baixo,
de C para D.

| parte | normal | sob o mouse | apertado | foco | desativado |
|---|---|---|---|---|---|
| **botão** (`PushButton`) | brilho `branco`→`nevoa-50` \| `nevoa-100`→`nevoa-200`; borda `nevoa-500`, raio 3 | brilho `branco`→`ceu-50` \| `ceu-100`→`ceu-200`; borda `ceu-400` | brilho `ceu-100`→`ceu-200` \| `ceu-200`→`ceu-300`; borda `ceu-600`; rótulo desce 1 px | contorno `ceu-500` | face `nevoa-50` lisa; borda `nevoa-300`; texto `cinza-texto` |
| **botão padrão** (`State::DEFAULT`) | o normal, com a borda em `ceu-600` | — | — | — | — |
| **check box** | caixa: degradê `branco`→`nevoa-50`; borda `nevoa-500`, raio 2 | degradê `ceu-50`→`ceu-100`; borda `ceu-500` | degradê `ceu-200`→`ceu-100`; borda `ceu-600` | contorno de foco em volta do rótulo | borda `nevoa-300`, face `nevoa-50` |
| marcada | caixa cheia: degradê `ceu-600`→`ceu-700`, borda `ceu-800`; marca nossa de 2 px em `branco` | degradê `ceu-500`→`ceu-600`, borda `ceu-700` | | | caixa cheia `nevoa-300`, marca `branco` |
| mista | a caixa cheia da marcada, com uma barra `branco` de 8 × 2 centrada | | | | |
| **rádio** | círculo com os degradês da check box; borda `nevoa-500` | como a check box | como a check box | como a check box | borda `nevoa-300` |
| marcado | círculo cheio como a check box marcada; ponto `branco` de 6 px | | | | círculo `nevoa-300`, ponto `branco` |
| **caixa de grupo** | borda 1 px `nevoa-300`, raio 4; legenda em `ceu-700` interrompe a linha | — | — | — | legenda `cinza-texto` |
| **campo** (`FieldFrame`) | interior `COLOR_WINDOW`; borda `nevoa-400`, raio 3 | borda `ceu-400` | — | borda `ceu-600` e uma segunda linha de 1 px `ceu-200` por dentro | borda `nevoa-300`, interior `nevoa-50` |
| **combo** (`DropButton`) | segmento à direita, dentro do campo, largura 16; liso, sem degradê; linha de 1 px `nevoa-200` à esquerda; seta `nevoa-700` | fundo `ceu-50`; linha `ceu-300` | fundo `ceu-100`; linha `ceu-300` | — | seta `cinza-texto` |
| **lista do combo** | fundo `branco`, borda `nevoa-500`, cantos retos; item selecionado `COLOR_HIGHLIGHT` | — | — | — | — |
| **caixa de lista** | interior `COLOR_WINDOW`; borda `nevoa-400`, raio 3; seleção `COLOR_HIGHLIGHT` | — | — | — | — |
| **barra de rolagem** | trilho `nevoa-100` com 1 px `nevoa-200` do lado de dentro; setas sem caixa, glifo `nevoa-700`; polegar: degradê `nevoa-50`→`nevoa-200`, borda `nevoa-400`, raio 3, 3 traços de 1 px `nevoa-400` no centro | seta ou polegar: degradê `ceu-50`→`ceu-200`, borda `ceu-400`, glifo `ceu-700` | degradê `ceu-200`→`ceu-100`, borda `ceu-600` | — | trilho só, setas `nevoa-300` |
| **barra de progresso** | trilho `nevoa-100` com borda `nevoa-400`, raio 3; parte cheia contínua, brilho `verde-brilho`→`verde-alto` \| `verde-medio`→`verde-baixo`, raio 2, a 1 px da borda | — | — | — | — |
| **abas** | degradê `nevoa-50`→`nevoa-100`; borda `nevoa-400`, raio 3 em cima; a selecionada é `branco`, 3 px mais alta e sem linha embaixo, emendada no painel | degradê `ceu-50`→`ceu-100`; borda `ceu-400` | — | contorno de foco em volta do rótulo | texto `cinza-texto` |
| **painel das abas** | `branco`, borda `nevoa-400` | — | — | — | — |
| **alça de tamanho** | a do XP-like, em `nevoa-500` | — | — | — | — |
| **retângulo de foco** (`FocusRect`) | contorno de 2 px `ceu-500`, raio 2 (sólido, não pontilhado) | — | — | — | — |

### 5.1 Moldura e título

| parte | ativa | inativa |
|---|---|---|
| **borda** (`WindowBorder`) | 1 px `vidro-borda` por fora; o resto da espessura no degradê da moldura; 1 px `vidro-linha` em volta da área cliente; cantos com raio 6 | 1 px `fosco-borda`; resto no degradê inativo; linha do cliente `fosco-borda` |
| **degradê da moldura** (opaco; nos níveis de vidro, as mesmas cores com o alfa do §2) | um só degradê vertical para a janela toda, em dois segmentos: de 0 a 15 px, `vidro-100`→`vidro-200` (o "brilho"); de 15 px até embaixo, `vidro-300`→`vidro-400`. Mais 1 px `vidro-luz` na primeira linha, como luz | de 0 a 15 px `fosco-alto`; de 15 px até embaixo, `fosco-meio`→`fosco-baixo`; 1 px `branco` na primeira linha |
| **moldura** (sem efeito) | `vidro-300` liso | `fosco-meio` liso |
| **título** (`Caption`) | sem caixa própria: o texto fica sobre a moldura; `nevoa-900`, peso normal, à esquerda; sem halo | `titulo-inativo` |
| **minimizar, maximizar, restaurar** | brilho `branco`→`ceu-50` \| `ceu-200`→`ceu-300`; glifo `nevoa-900` | brilho `branco`→`nevoa-50` \| `nevoa-100`→`nevoa-200`; glifo `nevoa-500` |
| **fechar** | brilho `vermelho-brilho`→`vermelho-claro` \| `vermelho-alto`→`vermelho-baixo`; X `branco` de 2 px | o mesmo dos outros botões inativos (perde o vermelho) |
| **grupo dos botões** | borda 1 px `vidro-borda` em volta (na versão anterior, só nos lados e embaixo); divisórias de 1 px `vidro-borda`; raio 4 nos quatro cantos (na anterior, só nos de baixo) | borda e divisórias `fosco-borda` |
| sob o mouse | brilho `branco`→`ceu-50` \| `ceu-300`→`ceu-400`; fechar: `vermelho-brilho`→`vermelho-brilho` \| `vermelho-claro`→`vermelho-alto` | — |
| apertado | brilho `ceu-200`→`ceu-300` \| `ceu-400`→`ceu-500`; fechar: `vermelho-alto`→`vermelho-baixo` \| `vermelho-baixo`→`vermelho-borda` | — |
| sem efeito | lisos: `ceu-200`, sob o mouse `ceu-300`, apertado `ceu-400`; fechar `vermelho-alto`, `vermelho-claro`, `vermelho-baixo` | `nevoa-100` |
| **menu de sistema** | o ícone da janela, do consumidor; sem caixa | — |

Glifos (tabelas nossas, centradas):
- **minimizar:** barra de 9 × 2 em baixo de uma caixa de 9 × 9;
- **maximizar:** quadrado de 9 × 9 com 2 px em cima;
- **restaurar:** o do XP-like;
- **fechar:** X de 9 × 9, 2 a 3 px de traço.

### 5.2 Menus

| parte | desenho |
|---|---|
| **barra de menus** | fundo `nevoa-50`; 1 px `nevoa-200` embaixo |
| **item da barra, selecionado** | `ceu-100` com borda `ceu-300`, raio 3 |
| **menu suspenso** | fundo `branco`; coluna de ícones de 30 px em `nevoa-50`, com 1 px `nevoa-200` à direita; borda 1 px `nevoa-500`; cantos retos (como no XP-like, para abrir rápido) |
| **item do suspenso, selecionado** | degradê `ceu-50`→`ceu-100`, borda `ceu-300`, raio 3, a 2 px das bordas do menu |
| **item padrão** | rótulo em seminegrito |
| **separador** | 1 px `nevoa-200`, começando 4 px depois da coluna de ícones e a 2 px da borda direita |
| **marca e seta** | glifos nossos em `nevoa-900`, ou `cinza-texto` se o item estiver desativado; a marca fica centrada na coluna de ícones |

### 5.3 Navegação e conteúdo

Como as do XP-like §5.3, são partes que o `uui_theme::Part` ainda não tem. Entram numa rodada F, com os nomes
propostos: `NavButton` (redondo), `Breadcrumb`, `BreadcrumbSegment`, `SearchField`, `CommandBar`, `CommandButton`,
`NavPane`, `NavGroupHeader`, `NavItem`, `SectionHeader`, `ViewItem`, `DetailsBar`, `TabItem`, `TabPanel`,
`ProgressTrack` e `ProgressFill`. O progresso se repete no XP-like, e as abas faltam nos dois.

| parte | desenho |
|---|---|
| **barra de navegação** | sem fundo próprio: é a moldura, abaixo do título |
| **voltar** | círculo de 26, brilho `ceu-300`→`ceu-400` \| `ceu-600`→`ceu-700`, borda `ceu-800`; seta nossa `branco` |
| **avançar desativado** | brilho `branco`→`nevoa-50` \| `nevoa-100`→`nevoa-200`, borda `vidro-borda`; seta `nevoa-400` |
| **trilha** | campo `branco`, borda `vidro-borda`, raio 3; segmentos com 20 de altura, separados por divisas nossas `nevoa-700`; segmento sob o mouse: `ceu-100` com borda `ceu-300`, raio 2; seta de histórico à direita |
| **busca** | campo `branco`, borda `vidro-borda`, raio 3; texto de dica `cinza-texto`; lupa nossa `nevoa-700` à direita |
| **barra de comandos** | degradê `ceu-50`→`ceu-100`; 1 px `ceu-200` embaixo; botões sem caixa; sob o mouse: degradê `branco`→`ceu-200`, borda `ceu-300`, raio 3 |
| **painel de navegação** | fundo `branco`, 1 px `nevoa-200` à direita; cabeçalho de grupo em `ceu-700`, seminegrito, com divisa `nevoa-700` (para baixo aberto, para a direita fechado); item selecionado `ceu-100` com borda `ceu-300`, raio 3; sob o mouse `ceu-50` com borda `ceu-200` |
| **cabeçalho de seção** | texto `ceu-800`, 13 px; linha de 1 px `nevoa-200` até a borda |
| **item da vista** | como o item do painel (selecionado e sob o mouse), raio 3 |
| **barra de detalhes** | degradê `ceu-50`→`ceu-100`; 1 px `ceu-200` em cima; texto secundário `nevoa-700` |
| **caixa de mensagem** | parte de cima `COLOR_WINDOW` com o ícone e o texto (a instrução principal em `ceu-800`, 14 px); faixa de baixo `nevoa-50` com 1 px `nevoa-200` em cima e os botões à direita |

**Fundo do mockup:** uma cor neutra de página. Não há área de trabalho (§1).

## 6. Custo no hardware mínimo

| parte | primitivas por pintura (sem efeito) | com efeito, a mais |
|---|---|---|
| botão | 1 `gradient` + 4 `fill` + 4 `mask`, e mais 4 + 4 com foco | 1 `gradient` (a segunda metade do brilho) |
| check box, rádio | 1 `gradient` + 4 `fill` + 4 `mask` + 1 `mask` da marca | — |
| campo com foco | 2 × (4 `fill` + 4 `mask`) + 1 `fill` | — |
| moldura e título | uns 12 `fill` e `mask` + 3 botões de 1 `fill` + 1 `mask` de glifo | opaco: 2 `gradient` na moldura, 1 `fill` da luz, 2 `gradient` por botão. Vidro sem desfoque: a moldura vira uma mistura de alfa por pixel sobre o que está atrás (a faixa da moldura, não a janela inteira). Com desfoque: mais o desfoque dessa faixa, só na GPU |
| barra de progresso | 1 `fill` + 4 `fill` + 4 `mask` + 1 `gradient` | 1 `gradient` |

- **Máscaras de canto:** raios 2, 3, 4 e 6, e os círculos de 6, 14 e 26. A maior, a quarta parte de um círculo
  de raio 13 em A8, tem 169 bytes; o conjunto fica abaixo de 2 KB, como no XP-like.
- **Meta:** a mesma do XP-like, até 1,5× o custo do tema 9x (H6 da `tecnica-de-desenho.md` §6.5), medida no modo
  sem efeito. O brilho dobra os `gradient` dos botões no modo com efeito; isso entra na medida do H6 com efeito.

## 7. Testes

Os mesmos do `tema-xp-like.md` §7: imagem de referência por parte, estado e modo; um teste de contrato por cor e
por medida deste documento. A conferência de coincidências com o original é um pedido ao lado sujo, como a XL7
(aqui, 7L9).

## 8. Pendências

| marca | decisão |
|---|---|
| 7L1 | **aprovada (Eric, 2026-12-08):** a paleta da §3 e as medidas da §4 |
| 7L2 | **aprovada (Eric, 2026-12-08):** os modos com efeito e sem efeito, e a escolha pela profundidade da tela |
| 7L3 | **aprovada (Eric, 2026-12-08):** a moldura de vidro em quatro níveis (com desfoque, sem desfoque, opaco, sem efeito) e o título escuro sem halo. Os alfas da §2 continuam escolha a medir |
| 7L4 | **aprovada (Eric, 2026-12-08):** os botões do título em grupo solto, centrado no título, com o fechar só um pouco mais largo. A faixa colada no topo, o traço mais reconhecível da época, foi descartada. A conferência da 7L9 continua valendo |
| 7L5 | **aprovada (Eric, 2026-12-08):** check box e rádio marcados como caixa cheia azul com marca branca; foco como contorno azul sólido |
| 7L6 | o `tema-xp-like.md` ainda descreve barra de tarefas, Iniciar e área de notificação (§4, §5.3, XL6): saem de lá também? |
| 7L7 | as partes novas da §5.3 no `uui_theme::Part`, e se a barra de navegação, a barra de comandos e o painel de navegação são partes do tema ou componentes comuns (`uui-core`) que usam partes do tema |
| 7L8 | o que o `GetSysColor` devolve ao programa com este visual (a FR11, para o 7) |
| 7L9 | o pedido ao lado sujo para conferir coincidências com o original (como a XL7); pesa mais agora que o desenho está mais perto da época |
| 7L10 | o vidro numa janela de topo precisa do compositor do host (a janela do programa aparece como janela do host). Como o cliente do host pede isso em cada plataforma, e o que fazer onde não houver, é decisão do universal-box; o tema só recebe o nível permitido |
