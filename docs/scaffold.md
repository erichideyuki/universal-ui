# Scaffold: panes, appbars, barra de título e rail

O modelo de arranjo da tela que o Eric definiu em 2026-12-03 [D], com as respostas dele às primeiras perguntas
(mesmo dia), o `background: card` e a simplificação do espaço em `scaffold-spacing` (2026-12-04). O motor de layout
está em `poc\scaffold\scaffold.js`. Duas páginas o usam (servidor `scaffold` do `.claude\launch.json`):
`poc\scaffold\index.html` desenha as situações, uma a uma, e `poc\scaffold\live.html` mostra o Correio numa janela que
se redimensiona, com o painel para trocar moldura, barra de título, menus, rail, fundos, appbars e o spacing. Onde a
regra não decide, o motor segue um palpite e o marca com a pergunta. No `live.html`, abaixo de 600 de largura só um pane
aparece, o rail vira modal e as appbars do pane escondido somem; isso é palpite (Q13, Q20). O mockup de temas
(`poc\temas-desktop\`) também monta a tela com este motor, nos nove temas (§6). O mesmo motor em Rust,
`poc\janela\src\layout.rs`, monta a tela do `material.exe` (§6), só com a moldura do Windows.

O modelo foi pensado como HTML: a área dos panes é um grid, com as linhas de appbar em cima e o corpo dos panes
embaixo, e cada pane é uma coluna.

## 1. Panes [D]

- **P1.** Cada pane do scaffold tem o atributo `background`; o padrão é transparente. Ele aceita token de layout,
  hex, cor semântica (`surface`, `surface-variant` etc.) ou `card` (§1.1).
- **P2.** O scaffold tem uma medida de espaço só, o **`scaffold-spacing`** (aqui, S). Ele substitui o gutter e a margin
  de antes (2026-12-04). Na web, é uma variável CSS.
- **P3.** Todo pane tem um corpo (`pane-body`) com padding de 1× S nos lados e embaixo, também o pane transparente.
  O corpo começa abaixo da última linha de appbar. Em cima, ganha 1× S de padding quando alguma appbar de fora do card
  passa pela coluna do pane; sem appbar na coluna, o corpo encosta na linha. Entre os panes não há gap; entre o rail e o
  primeiro pane também não.
- **P4.** O primeiro pane existe sempre, mesmo sem ser declarado: é por ele que o conteúdo entra no scaffold.
- **P5.** A cor do pane sobe até o topo da primeira linha de appbar, mesmo que o pane não tenha appbar nessa linha.
  (A frase do Eric continuava com "Dito isso,", cortada; Q1.)
- **P6.** Dois panes vizinhos sem card e com o mesmo fundo: o segundo ganha margem de −1× S, para não ficarem 2× S
  entre os conteúdos. Com fundos diferentes, eles só encostam: entre os conteúdos ficam 2× S, com a borda da cor no
  meio.
- **P7.** O rail tem cor própria: por padrão, no Windows, a do fundo da janela (a mesma do pane transparente) e, no
  macOS, a da barra lateral. Quando o primeiro pane, sem card, tem a mesma cor do rail, ele ganha
  `margin-inline-start` de −1× S: o corpo dele avança por baixo do rail, e o conteúdo começa onde o rail termina. É o
  caso padrão no Windows, com o pane 1 transparente.

- **P7 e a barra lateral do tema [P].** O recuo vale quando o rail e o pane são uma superfície só: os dois na cor da
  janela, ou os dois na cor que o dev deu ao rail. A barra lateral que o tema desenha com cor própria é outra superfície, e
  pode ter uma linha na borda (o 7-like): o pane ao lado não entra por baixo dela, mesmo que tenha a mesma cor, e o conteúdo
  fica a S.

As regras P8 a P11 são proposta [P], à espera do Eric; vieram do arranjo do Notas, do Mail e do Finder,
visto em capturas que o Eric enviou. Todas são
opção do dev: sem elas, valem P1 a P7. Já estão em `uui-navigation`; as POCs não as têm.

- **P8 [P], `flush`.** O corpo do pane não tem padding nenhum, nem em cima: o conteúdo vai de borda a borda e começa na
  linha das appbars. Dentro do card, ele encosta nas appbars e nos lados do card, e embaixo fica o S. As appbars mantêm o
  padding de S (A11). O recuo de −1× S (P6 e P7) só vale entre corpos com padding: quem encosta num `flush` não recua.
- **P9 [P], `divider`.** Uma linha na borda inicial do pane, com a espessura de uma linha do tema, do topo da área dos
  panes até embaixo, passando pela linha das appbars. Entre os dois panes fica só a espessura dela, e a P6 não vale: a linha
  separa os conteúdos, e os dois mantêm o padding. Ao lado de um card, é ignorada (C2). No primeiro pane, fica na borda
  do rail, e a P7 não vale. Desligada por padrão.
- **P10 [P], larguras.** Um pane tem largura em `fr` ou em px, com mínimo e máximo:
  1. os panes em px ficam com a largura deles, dentro dos limites;
  2. os em `fr` dividem o resto; quem sai do limite para nele, e o resto é dividido de novo;
  3. se não couber, os em px encolhem até o mínimo, do último para o primeiro;
  4. se ainda não couber, todos encolhem na mesma proporção.

  O último pane fica com o que sobrar, mesmo acima do máximo dele, para não haver vão na janela.
- **P11 [P], pane escondido.** O dev esconde e mostra um pane, e as appbars dele vão junto; uma com `colspan` perde essa
  coluna. A posição das appbars continua a das colunas declaradas: nenhuma muda de pane. A linha que fica sem appbar some.
  Com todos escondidos, o primeiro aparece (P4).
- **P12 [D] (2026-12-30), pane redimensionável.** Com `Scaffold::set_resizable`, o usuário muda a largura de um pane
  arrastando a borda dele: a que encosta no pane seguinte ou, no último, a que encosta no anterior. Valem os limites da P10,
  e o vão entre os panes continua o das outras regras. É o mesmo código do `SplitView`, que divide uma área qualquer em dois
  lados: um deles tem tamanho fixo e o outro fica com o resto, ou os dois dividem em proporção, com o vão que o app quiser
  (`Between`: nada, espaço, linha, borda, pegador). Desligado por padrão, nos dois.
- O `background` aceita também uma cor do tema pelo papel dela (`view`, o branco do conteúdo no macOS), como a P1 já dizia
  com `surface`. P6 e P7 comparam a cor que resulta.

### 1.1 `background: card` [D] (2026-12-04)

- **C1.** O card envolve o pane e as appbars dele: elas ficam dentro do card, no topo.
- **C2.** Entre um card e o pane vizinho, com card ou sem, o gap é de 1× S.
- **C3.** Em telas médias e grandes, o card tem margem de 1× S embaixo e do lado que encosta numa borda da janela (a
  direita, e também a esquerda quando o rail está fechado ou não existe). Do lado do rail, o card encosta nele. Em
  cima, o motor também põe 1× S (palpite, Q24).
- **C4.** O `colspan` não atravessa uma coluna de card: a appbar fica só na coluna dela.
- **C5.** Em telas pequenas, onde só se vê um pane por vez, o card deixa de aparecer e perde as margens. O corpo
  continua com o padding de 1× S em todos os lados, para o conteúdo não encostar nas bordas da janela.
- **C6.** Só as appbars de dentro do card descem; as dos outros panes e o toggle do rail aberto ficam no topo, e a
  linha de appbar fica desalinhada entre as colunas. O scaffold não corrige isso: se achar necessário, o dev alinha ou
  muda o arranjo.
- **C7.** O corpo do card tem padding de 1× S em todos os lados, também em cima, abaixo das appbars do card.
- **C8 [D] (2026-12-22, troca a anterior).** Os botões da janela nunca ficam meio por cima de um card, em nenhum tema. É isso
  que decide se a barra de título mescla (T3).
- **C9 [D] (2026-12-22).** Fechar a barra lateral no macOS não tira a mescla nem desce os cards: o semáforo passa para dentro
  da appbar do primeiro card, inteiro, e o conteúdo dela recua. Para ele caber, um card com S maior que a margem do semáforo
  fica mais perto da borda da janela [P]. Os cards só descem (½ S abaixo dos botões) quando o dev pede a barra unificada numa
  moldura de botões à direita, ou quando a appbar do primeiro card não existe ou é baixa demais para o semáforo [P].
- **C11 [D] (2026-12-22), appbar acima do card.** A appbar declarada com `above` fica fora do card do pane dela, sobre o fundo
  da janela, e os cards começam abaixo dela. Ela pode atravessar vários cards com `colspan`. Com ela na linha dos botões da
  janela, a barra mescla em qualquer moldura que mescle. O espaço entre ela e os cards é ½ S [P].
- **C12 [D] (2026-12-22), a cara do card.** O tema escolhe como o card de um pane se destaca, e o dev pode trocar com
  `card_kind`. No Material, ele não tem contorno: é uma superfície clara sobre um fundo mais escuro. Uma janela com cards usa a
  cor `backdrop` no fundo, que nos outros temas é a mesma da janela.

A C10 é proposta [P], à espera do Eric.

- **C10 [P], voltar.** Na tela pequena, o dev troca o pane ativo e pode pôr um botão de voltar: quando o pane na tela não é o
  primeiro, ele aparece no lugar do toggle do rail. Os itens da appbar são sempre os do pane que está na tela: a grade
  (A1 a A3, C4) é a mesma em qualquer largura.
- **Corpo `flush` no card [P].** O corpo encosta na borda do card sem cobri-la, e segue os cantos dele: uma linha selecionada,
  um foco ou uma barra de rolagem não passam da curva.

## 2. Barra de título [D]

- **T3 (2026-12-22).** A barra de título mescla com o app sempre que nenhum card fica embaixo dos botões da janela; senão, a
  moldura põe uma barra própria. Vale para qualquer sistema: o macOS mescla mais só porque os botões dele ficam do outro
  lado. Quem decide é o que foi declarado, e não a largura nem o que está escondido, para a janela não trocar de barra
  enquanto é usada. Um conteúdo que não seja um scaffold também ganha a barra própria.
- **T4 (2026-12-22).** As molduras do Windows 7 para baixo (7, XP, 9x e 3.11) nunca mesclam, nem quando o dev pede.
- Numa barra que mescla, a linha dos botões da janela existe mesmo sem appbar na tela (T2): o corpo dos panes começa abaixo
  dela. Um scaffold dentro da moldura segue o que a moldura fez, mesmo que peça outra barra.
- **T1.** Os controles da barra de título (os botões da janela) se alinham na vertical sozinhos, pela altura da
  linha em que estão. Quando a linha é mais alta que eles, o alinhamento é o da moldura (2026-12-04): no Windows
  10/11, encostam no topo; no macOS, o semáforo se centra na linha; no Linux, ficam no topo, com a margem que a
  moldura tiver.
- **T2.** Na barra unificada, a primeira linha, a dos botões da janela, tem no mínimo 56 (2026-12-04). Uma appbar
  mais baixa (48 no Windows, 52 no macOS) cresce até 56. Se a linha 1 não tiver appbar (`rowskip` em tudo), ela
  também fica com 56. Com os menus na janela, a faixa dos menus tem 56, porque a moldura não muda com eles. Os botões
  do Windows param em 48 de altura e encostam no topo da faixa (A9, T1). No macOS, o semáforo se centra na faixa de
  56, e não na de 52 do 27. Nas barras separada e reservada, a faixa de cima continua com 32.

## 3. Appbar [D]

"Toolbar", nas falas do Eric, é a appbar.

- **A1.** As appbars são declaradas no scaffold, não no pane. As que ficam fora de card moram na área dos panes, que
  é um grid: elas ocupam as linhas de cima, alinhadas às colunas dos panes. A appbar entra na primeira linha
  disponível, que é a segunda quando há barra de menus na janela ou barra de título separada. **Por padrão, ela ocupa
  só a coluna em que foi declarada**; quem quer a largura inteira declara o `colspan`.
- **A2.** A appbar aceita `colspan`, `colskip` e `rowskip`. O `rowspan` saiu: para duas linhas numa coluna, o dev
  declara duas appbars.
- **A3.** Uma appbar sem posição entra na próxima posição livre, como no auto-flow do grid: a segunda vai para o
  segundo pane, na mesma linha. O `colskip 1` alinha a appbar com o segundo pane. O `rowskip 1` faz a appbar pular
  a primeira linha. Pular a primeira linha provavelmente é engano do dev, mas o scaffold não bloqueia.
- **A4.** O início horizontal da appbar pode não coincidir com o do pane dela. Por exemplo, o primeiro pane encosta
  no rail, mas a appbar só começa depois do semáforo do macOS. Da mesma forma, uma appbar no fim da primeira linha
  termina antes do fim do pane, por causa dos botões da janela dos outros sistemas (ou do macOS, se o dev os forçar
  à direita).
- **A5.** Uma appbar cheia demais pode passar do fim do pane dela. Evitar isso é responsabilidade do dev: esconder
  os itens menos importantes nas larguras menores, ou usar o menu que se recolhe sozinho.
- **A6.** A appbar tem três partes: `start`, `center` e `end`. Cada parte só existe se tiver conteúdo.
- **A7.** O título de appbar com `text-align: center` fica no centro da appbar, e não no do pane. Quando a appbar
  começa depois do semáforo, os dois centros são diferentes.
- **A8.** O `center` é flex: ocupa a largura que sobra entre o `start` e o `end`. A busca é um componente à parte,
  vai no `center` e preenche o espaço que tiver.
- **A9.** A appbar mais alta de uma linha dá a altura de todas as appbars dessa linha, como faria um
  `display: flex` ou `grid`.
  - Na primeira linha, isso vale também para os botões da janela, que se alinham pela altura dela (T1).
  - No tema do Windows 10/11, os botões da janela ocupam a altura inteira da linha, até 48 (2026-12-04; antes não
    havia teto). A largura segue só a escala da tela, nunca a altura da linha (2026-12-22; antes ela escalava junto, até
    69). Numa linha mais alta, como a de 56 da barra unificada (T2), eles ficam com 48 e encostam no topo (T1).
- **A10.** A appbar é transparente por padrão. A appbar fora de card pode ter cor de fundo, mas a cor vale para a
  linha inteira, até as bordas da janela, e passa por baixo dos botões da janela no desktop (2026-12-04). Se passa
  também por cima do rail é Q25. Dentro do card, a cor ocupa a largura do card inteira, também atrás dos botões da
  janela e do semáforo; só o conteúdo da appbar recua (A4).
- **A11.** Toda appbar do scaffold tem padding de 1× S nos lados, igual ao do corpo dos panes, e por isso o conteúdo
  dela alinha com o do pane. Quando ela não começa no pane (porque o semáforo a empurra), usa o padding próprio.
- **A12 [P].** Dentro do card, a appbar com altura própria fica com ela, também na primeira linha: os 56 da T2 e a altura
  comum da A9 são da linha dos botões da janela, e o card já está fora dela (C6). Na barra unificada, a primeira linha tem
  no mínimo essa altura mais 2× S, e assim a appbar, os botões da janela e o toggle têm o mesmo centro: com S = 8, uma
  appbar de 40 dá a linha de 56, e uma de 48 dá uma de 64 (a moldura precisa saber dela: `WindowFrame::row`). Cada card tem
  as próprias alturas de linha; sem altura própria, nada muda.
- **A13 [P].** O conteúdo de uma appbar dentro de card fica a ½ S, em cima e embaixo, da altura dela: nada encosta na borda
  do card nem na primeira linha do corpo, em nenhum tema. Um item mais alto que isso encolhe.
- **Linha embaixo da appbar [P].** A appbar pode ter uma linha embaixo, da largura das colunas dela. Desligada por padrão.
- **Grupos na appbar [P].** Uma barra de ferramentas pode vir sem faixa: cada trecho entre separadores vira um grupo do
  tema (a cápsula do macOS). No tema que não tem grupos, ficam os separadores.

## 4. Rail [D]

- **R1.** O toggle do rail só sai do rail quando o rail está fechado: no modo modal, e no macOS também quando a
  barra lateral está recolhida. Nesse caso, ele é o primeiro item do `start` da primeira appbar (no macOS, logo
  depois do semáforo).
  - Se nenhuma appbar ocupar o primeiro slot do primeiro pane, o scaffold cria uma só para o toggle. Ela tem uma
    coluna, fica na primeira linha de appbar e tem a altura da linha.
- **R2.** No tema macOS, o rail nunca fica no modo normal: fica expandido, recolhido (fora da tela) ou modal. Com a
  barra lateral aberta, ela conta como um pane para a appbar: o toggle fica no fim da faixa dela, na primeira linha
  de appbar, e o semáforo fica no começo dessa faixa. É onde o macOS 27 põe o toggle.
- **R3.** O rail e a barra lateral começam na primeira linha de appbar, como a cor dos panes: abaixo da barra de
  menus e da barra de título separada. Na barra unificada sem menus, essa linha é o topo da janela.

As regras R4 a R6 são proposta [P], à espera do Eric.

- **R4 [P], faixa do rail.** Com o rail expandido, o dev pode pôr itens na faixa dele, na primeira linha de appbar: ela
  vai dos botões da janela (ou de S) até o toggle, e os itens se alinham ao fim. Vale em qualquer tema. No rail normal,
  estreito, não há espaço, e a faixa não aparece.
- **R5 [P].** Com o rail fechado, a faixa e o rodapé somem com ele; só o toggle muda de lugar (R1). O que estiver neles
  precisa estar também num menu; isso é do dev.
- **R6 [P], rodapé do rail.** Um conteúdo preso embaixo do rail expandido, com a altura que ele pedir, S nos lados e o
  espaço entre controles do tema em cima e embaixo. A lista acima dele rola. Uma linha entre os dois é do dev.
- **Opções do rail [P].** O dev pode dar a largura do rail aberto, o fundo dele (transparente: a cor da janela, e a P7 vale)
  e o S deste scaffold. Na barra lateral própria do tema (R2), pode pôr o toggle no começo da faixa, depois dos botões
  da janela, em vez do fim. O ícone do toggle é o de barra lateral nos temas que têm barra lateral própria, e o de menu
  nos outros.

## 5. Situações

A página tem 30 situações. As que mais mostram as regras:

| situação | o que mostra |
|---|---|
| 1 | o pane implícito, com o padding do corpo também no pane transparente (P3, P4) |
| 2 | o pane 1 na cor do rail recua por baixo dele; só o pane com appbar ganha S em cima (P3, P7) |
| 2 e 3 | a appbar sozinha fica no primeiro pane; a linha inteira só com `colspan 2` (A1) |
| 3 e 6 | a linha 1 na barra unificada: a appbar de 48 cresce para 56, e a linha vazia também fica com 56 (T2) |
| 4 | duas appbars sem posição, uma em cada pane; a busca preenche o `center`; o padding de S alinha o título com o conteúdo (A3, A8, A11) |
| 9 | o pane com cor sem appbar na primeira linha: a cor sobe mesmo assim (P5) |
| 10 | a linha de 64 com os botões do Windows no teto de 48, no topo (A9, T1) |
| 11 | o título no centro da appbar, e não no do pane, com o semáforo empurrando o início (A7) |
| 12 | a appbar com cor: a faixa vai de borda a borda da janela, por baixo dos botões (A10) |
| 14 e 18 | a appbar criada só para o toggle, no Windows e no macOS (R1) |
| 15, 16 e 17 | o toggle do macOS com a barra lateral aberta, recolhida e com os menus na janela (R1, R2, R3) |
| 20 | duas appbars na mesma coluna, no lugar do `rowspan` (A2) |
| 21 e 22 | rail e panes com o mesmo fundo (cada um recua S) e fundos diferentes (encostados) (P6, P7) |
| 23 e 24 | o card no pane 2, com a barra unificada e com a reservada (C1 a C3, C6 a C8) |
| 25 a 27 | dois cards com o rail fechado, o card no macOS e o card encostado no rail aberto (C2, C3) |
| 28 | o `colspan` que não atravessa o card (C4) |
| 29 | a appbar com cor dentro do card: a cor ocupa o card inteiro, atrás dos botões da janela (A10) |
| 30 | a tela pequena: o card some, e o corpo fica com o padding de S (C5) |

## 6. O que estas regras mudaram

- **Espaço (2026-12-04):** o gutter e a margin viraram uma medida só, o `scaffold-spacing`. O pane transparente
  ganhou o padding do corpo nos lados e embaixo (antes não tinha), e o corpo dos panes sem card não tem mais padding
  em cima. A appbar com cor deixou de pintar só a coluna dela: pinta a linha inteira. Saíram as perguntas Q14 (a
  appbar com cor pinta o gutter?), Q18 (de onde conta o padding de cima?) e Q19 (a margin vale nas bordas para o pane
  sem card?), respondidas por P3, P6, C7 e A10. Depois vieram o recuo do pane na cor do rail (P7) e o padding de cima
  onde passa appbar (P3), e a cor da appbar dentro do card passou a ocupar o card inteiro (A10; era a Q26).
- **Barra de título unificada (temas.md §2.1):** o botão da barra lateral não sobe mais sempre para a faixa de cima.
  Ele segue a R1 e a R2. Com os menus na janela, a barra lateral começa abaixo da barra de menus (R3), e o toggle
  fica no fim da faixa dela, na linha das appbars.
- **O mockup de temas** (`poc\temas-desktop\tela.js`, 2026-12-04) declara a tela como scaffold e desenha o que o
  `scaffold.js` devolve:
  - O correio tem a lista (transparente) e o detalhe (transparente ou card, no seletor "Detalhe"). A appbar da lista
    tem a busca no `center`; a do detalhe tem o assunto no `start` e as ações no `end`. A tela de controles tem um
    pane e uma appbar com o título.
  - As medidas vêm do tema: a appbar tem a altura da barra de ferramentas dele, a barra de título e a de menus são as
    da moldura, e o rail tem 76 e 216. O que os botões da janela ocupam é medido no tema da moldura. O motor ganhou
    esses parâmetros (`barHeight`, `titleHeight`, `menuHeight`, `railWidths`, `sidebar`, `caption`).
  - A barra lateral própria do tema do macOS segue a R2. Recolhida, ela sai da tela, e o toggle vai para a appbar,
    depois do semáforo.
  - Na tela pequena aparece um pane por vez. O rail vira a gaveta, e o detalhe ganha o voltar.
  - A barra de título ganhou o modo reservado.
  - Os botões da janela do Windows 10/11 e do Material escalavam a largura com a altura (a A9 de então). Os outros ficam no topo,
    na altura da barra de título da moldura (T1).
  - O servidor `temas-desktop` passou a servir a pasta `poc`; a página fica em `/temas-desktop/`.
- **O `material.exe`** (`poc\janela`, 2026-12-04) monta a tela com o motor portado para Rust (`src/layout.rs`), as
  mesmas regras em aritmética inteira. A tela é a do mockup de temas: lista e detalhe (em card ou não), a tela de
  controles e a de ajustes com um pane e a appbar do título, e as barras separada, unificada e reservada, com ou sem
  menus, escolhidas em Ajustes. O S é a margem do estilo do Material (24, 16 ou 12). A tela pequena começa em 620,
  e não em 600, para manter o corte que o executável já tinha. O que ficou de fora: a moldura do macOS e a barra
  lateral (R2). Detalhes e capturas no `README.md` de lá.
- **Correção no motor:** quando uma linha da grade enchia, a appbar seguinte sem posição entrava numa coluna que
  não existe, em vez de começar a linha de baixo (A3). Corrigido no `scaffold.js` ao portar.

## 7. Em aberto

- **Q1.** A frase de P5 termina em "Dito isso,". O que vinha depois?
- **Q2.** O canto do pane com cor e o do card: tem raio? Se tiver, o do Material ou o do tema?
- **Q10.** No macOS, o rail que o dev declara normal vira o quê? A página o abre como barra lateral expandida.
- **Q13.** Largura compacta: quando os panes se juntam num só, o que acontece com uma appbar com `colskip 1`? Ela some,
  vai para o pane que sobrou ou entra na navegação para o detalhe?
- **Q16.** Sem appbar com título, o título da janela some da barra unificada (fica só na barra de tarefas e no Alt+Tab).
  É isso?
- **Q20.** O que separa "tela pequena" de "média": só se ver um pane (o critério de C5) ou a classe de largura do M3
  (compacta abaixo de 600)? E o `scaffold-spacing` muda por classe, como no M3 (16 na compacta, 24 nas outras)? As
  páginas usam 16.
- **Q21.** Respondida em 2026-12-22 para o Material (C12): sem contorno, destacado pela cor. Nos outros temas, o desenho atual
  segue [P].
- **Q23.** A barra de título reservada tem a altura da barra de título da moldura e não mostra o título (situação
  24)? E a barra de menus na janela, quando existe, já faz esse papel?
- **Q24.** Em cima, o card fica a 1× S do topo da área dos panes? Na barra unificada, essa área começa na borda da
  janela, e a C3 já daria o S; abaixo da barra de menus, da separada ou da reservada, ela não é borda da janela. O
  motor põe 1× S nos dois casos.
- **Q25.** A faixa da appbar com cor passa também por cima do rail, até a borda esquerda da janela, ou começa no fim
  dele? O motor a passa por cima, e o toggle fica sobre ela.
- **Q27.** P8 a P11, C10, A12, A13, R4 a R6 e o recuo da P7 só na mesma superfície ficam? Elas abrem exceções a P3 (o padding em todo pane), a P6 e "não há gap entre
  panes" (a linha) e a T2/A9 (a altura comum da linha), sempre por opção do dev.
