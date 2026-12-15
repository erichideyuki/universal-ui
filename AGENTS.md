# Universal UI

Motor leve, em Rust, para construir aplicações multiplataforma que rodam do Windows 9x em diante, inclusive em
hardware antigo e fraco, e na web. Primeiro consumidor: o configurador do UniversalBox
(`..\universal-box`, `docs\configurador\`). Meta de longo prazo: substituir o
`D:\Projects\universal-material` e o `D:\Projects\data-grid`.

Marcas usadas abaixo: **[D]** diretiva do Eric; **[P]** proposta ainda não aprovada.

## Regras de trabalho

- Código, identificadores, API pública, nomes de arquivo, pastas e specs em inglês (2026-12-05); o que está em
  português, inclusive este arquivo, migra aos poucos. A conversa com o Eric é em português do Brasil.
- Commit só quando o Eric pedir.
- O trabalho segue o workflow F de `docs\workflows.md` (planejar, céticos, implementar, céticos, testar em hosts).
- `CLAUDE.md` só importa este arquivo (uma linha, `@AGENTS.md`). Edite sempre o `AGENTS.md`.
- Nenhum bitmap, tema, ícone ou fonte de outro fornecedor entra no repositório. Os temas de sistema operacional
  são desenho nosso, do zero (mesma regra do UniversalBox, `docs\projeto\18-visual-dos-controles.md` §3). [P]

## Diretivas [D] (2026-12-02)

- **Alvos:** Windows 9x em diante, os demais desktops, mobile e web. Um único codebase em Rust, com pacotes para
  outras linguagens (Node, C#, Java...).
- **Leve:** poucos MB compilado e pouco consumo de memória. Há marcos de teste em SO antigo (frequentes, em
  hardware moderno) e em hardware antigo simulado (menos frequentes).
- **Temas:** o visual de cada sistema operacional é um tema, mais o Material Design 3. Qualquer tema roda em
  qualquer sistema.
- **Tema nativo:** opcionalmente, o tema lê o ambiente do host: cor da barra de título, alto contraste, claro ou
  escuro, animações ligadas ou não, preferência de movimento. Vale também na web.
- **Escala e fontes do host:** a escala de vídeo do sistema, o tamanho de fonte escolhido pelo usuário e ajustes
  parecidos são respeitados.
- **Compatibilidade de navegador:** na web, o piso é amplo, da ordem do de um Bootstrap (citado como exemplo, não
  como número exato). Um recurso da plataforma web de que a biblioteca precise pode subir o piso (caso do
  form-associated, abaixo). O que não pode é o piso ficar em "só navegador recente" por causa do Wasm ou da cadeia
  de compilação: o Wasm continua restrito ao WebAssembly 1.0. "Plataforma antiga" vale para o desktop, não para a
  web. O piso do Universal Office (só navegadores atuais, `D:\Projects\OfficeNext\README.md` §Browser support) não basta.
- **Moldura:** no desktop, a moldura da janela é desenhada por nós.
- **Layout:** a estrutura de layout do Material Design 3 é a base.
- **Tokens:** tokens de layout no modelo do Material 3; na web, são variáveis CSS.
- **Componentes:** todos os do universal-material e do data-grid serão implementados, com a API pensada do zero.

## Estrutura e fronteira com a personalidade [P] (2026-12-08)

- **Crates em `crates\`, prefixo `uui-`.** A fronteira com as personalidades do UniversalBox são três crates
  `no_std`, sem `unsafe`:
  - `uui-scene`: o `Target`, as primitivas do degrau 0;
  - `uui-theme`: o `Theme`, que pinta o cromo por parte e estado;
  - `uui-text`: o `TextEngine`.
- **Quem é dono de quê:** a personalidade é dona do que o programa observa; o universal-ui, dos pixels do cromo e
  da rasterização do texto.
- Contrato, estrutura de crates e o workflow F nessa fronteira: `docs\estrutura-e-fronteira.md`.
- A lista curta para os prompts dos implementadores do Win32: `docs\regras-para-a-personalidade.md`.
- Pipeline e renderers (software por faixa, GDI, GPU) e o plano de medição: `docs\tecnica-de-desenho.md`.
- **Tema do XP [D] (2026-12-08):**
  - o Luna não entra, porque nenhum recurso visual da Microsoft pode ser usado;
  - o padrão é um "XP-like moderno", desenho nosso, que cabe no i586 com 16 MB. Vale para tudo, da moldura aos
    controles, aos menus, à barra de tarefas e ao Iniciar, porque os controles também são protegidos. Nenhum bitmap,
    medida ou cor exata do Luna; ícones e papel de parede nossos. Especificação: `docs\tema-xp-like.md`;
  - um `.msstyles` fornecido pelo usuário é suportado como fonte de tema, lido em tempo de execução e nunca
    versionado, nem como teste. O formato vem só pela ponte (`..\universal-box\docs\plataformas\xp\`).

  Detalhes: `docs\estrutura-e-fronteira.md` §3.6 e `docs\tecnica-de-desenho.md` §3.7.
- **Temas de época validados em mockup [D] (2026-12-08):** `docs\mockups\xp-like.html` e `docs\mockups\7-like.html`,
  HTML autocontido.
  - **XP-like:** o mockup segue o `docs\tema-xp-like.md`. O último botão do título termina na linha da área cliente,
    sem invadir a borda.
  - **7-like moderno**, especificado em `docs\tema-7-like.md`, desenho nosso:
    - moldura de vidro claro azul-céu em quatro níveis (com desfoque na GPU, translúcido sem desfoque, opaco e sem
      efeito);
    - botões com brilho em dois tons;
    - botões do título em grupo solto, centrado no título e alinhado à área cliente (a faixa colada no topo foi
      descartada por ser o traço mais reconhecível do original);
    - check box e rádio marcados cheios de azul.
  - **O UniversalBox não tem área de trabalho, barra de tarefas nem Iniciar:** as janelas dos programas aparecem como
    janelas no host.
  - **Em aberto:** 7L6 a 7L10 do `tema-7-like.md`, entre elas o compositor do host para o vidro e a conferência pelo
    lado sujo.

## Referências

| caminho | o que tem |
|---|---|
| `docs\workflows.md` (neste repositório) | o workflow F, o fluxo próprio desta biblioteca: papéis e modelos, céticos, teste por artefato, matriz de hosts, trilha de desempenho e portão de commit |
| `docs\aprendizados.md` (neste repositório) | o que as POCs mediram e o que ficou em aberto; ponto de partida da spec |
| `docs\temas.md` (neste repositório) | host, tema dos controles e moldura como escolhas separadas; os componentes comuns; as convenções e o modo host de cada plataforma |
| `docs\scaffold.md` (neste repositório) | o modelo do scaffold: panes, `scaffold-spacing`, appbars em linhas e colunas, barra de título e toggle do rail; exemplos e perguntas em aberto |
| `docs\wrappers.md` (neste repositório) | a entrada nos ecossistemas existentes: wrappers finos, a API de embutir, o encaixe por anfitriã e o conteúdo da anfitriã dentro dos nossos componentes |
| `poc\scaffold\` (neste repositório) | o motor do scaffold (`scaffold.js`), a página com as situações no estilo da grade do M3 (`index.html`) e o Correio ao vivo, numa janela que se redimensiona (`live.html`) |
| `poc\temas-desktop\` (neste repositório) | mockup em canvas do mesmo app em cada tema de sistema, com moldura à parte e host simulado ou detectado; a tela é montada pelo motor do scaffold (página em `/temas-desktop/`, o servidor serve `poc`) |
| `poc\material-desktop\` (neste repositório) | mockup em canvas do "Material para desktop" (Material 3 de referência, Lite e superdenso); a versão compilada é o `material.exe` de `poc\janela` |
| `poc\web-integracao\` (neste repositório) | POC do canvas com Vue, React, Angular, HTML do servidor e navegadores do piso; resultados no `README.md` de lá |
| `poc\signals\` (neste repositório) | POC de um runtime de signals em Rust: tempo e memória numa tela pesada, e a pesquisa de GCs em Rust |
| `poc\janela\` (neste repositório) | POC de uma janela nossa no desktop (Win32 com API de 95), com os visuais e a moldura portados do box; o `material.exe` monta a tela com o motor do scaffold em Rust (`src\layout.rs`) e, no Windows 11, pode pedir os controles comuns ao WinUI 3 (`src\winui.rs`); o `README.md` de lá diz o que veio de onde |
| `D:\Projects\poc-flutter-canvas` | POC do motor em canvas + Wasm contra HTML e Flutter; medidas no `CLAUDE.md` e em `docs\` |
| `..\universal-box\docs\configurador\README.md` | as telas do primeiro consumidor; §10 e Q-29 a Q-31 tratam do piso dos hosts e da tecnologia da tela |
| `...\universal-box\docs\projeto\08-hosts-antigos.md` | restrições do 9x, Rust no 9x, a máquina de teste Tiny Core i586 |
| `...\universal-box\docs\projeto\18-visual-dos-controles.md` | visuais por versão do Windows; moldura e controles como escolhas separadas |
| `D:\Projects\universal-material` | os componentes M3 atuais (Lit), tokens em `scss\`, pacotes Angular e React |
| `D:\Projects\data-grid` | o `<u-grid>` atual, `API.md` e `.specs\` |

Código do UniversalBox que já cobre parte do que este motor precisa (2026-12-02):

| caminho em `...\universal-box` | o que é |
|---|---|
| `ui\core` (`ubox-ui-core`) | a lógica do configurador, sem interface; é o consumidor deste motor |
| `personality\win16\src\user\visual.rs`, `frame.rs`, `menutrack.rs` | desenho dos visuais 3.11, 9x e 10/11, a moldura 3.11 e os menus |
| `drivers\host\windows\client`, `drivers\host\linux\client` | janela, entrada e superfície no Windows e no X11 (roda em i586) |
| `docs\configurador\prototipo-iced`, `tools\vm32\sonda-iced` | protótipo da tela em iced e a sonda de memória no Pentium emulado |

O `universal-box` tem regra de clean room própria (o `CLAUDE.md` de lá). Daqui, leia só a documentação e o código
do lado limpo.

## Decisões aprovadas

- **Licença (2026-12-05):** MPL-2.0, a mesma do UniversalBox (`..\universal-box\docs\projeto\11-licencas-e-clean-room.md`),
  sem a marca "Incompatible With Secondary Licenses". O texto oficial está em `LICENSE`, e os manifestos
  (`Cargo.toml`, `package.json`) declaram `MPL-2.0`. Motivo, o mesmo do UniversalBox: não impedir ninguém de
  publicar um app que use a biblioteca.
  - **Código de terceiros (2026-12-08):** de outra biblioteca de UI ou de qualquer outro projeto, entra copiado ou
    portado só com licença compatível com a MPL-2.0 (MIT, Apache-2.0, BSD, MPL; o WinUI 3 é MIT, o GPUI é Apache-2.0),
    com o aviso e a atribuição preservados no arquivo e no ORIGEM.
  - **Licença incompatível ou sem licença clara:** não entra (o Slint é GPL-3.0/Royalty-free/comercial: só estudo do
    desenho, sem copiar).
  - **Dependência nova:** só com licença compatível.

  Os céticos do workflow F revisam isso (`docs\workflows.md`).
- **Formulários na web (2026-12-02):** os controles são form-associated custom elements (`ElementInternals`), sem
  input nativo escondido. Isso sobe o piso da web para Chrome 77, Firefox 98 e Safari 16.4 (onde `ElementInternals`
  existe), o que é aceito.
- **Campo de texto na web (2026-12-03):** é a exceção à regra acima: mantém um elemento editável real por dentro
  (`<input>` ou contenteditable), e nós pintamos o entorno. Sem ele, o NVDA anuncia o campo mas não acompanha
  cursor nem seleção (medido em `poc\web-integracao\README.md`), e não há teclado virtual, IME nem
  autopreenchimento. Checkbox, radio, switch, slider e select ficam só form-associated.
- **Tudo é desenhado por nós (2026-12-02):** inclusive o que abre por cima da tela, como a lista do select. O
  `u-select` do universal-material é a referência, também no mobile; no pior caso, replicam-se comportamentos do
  select nativo do mobile.
- **Tema nativo: o sistema empresta a aparência, nunca o comportamento (2026-12-03):** no modo host, um tema
  pode pedir ao toolkit do desktop em uso o desenho de primitivas ou de componentes inteiros. O componente
  nativo é criado fora da tela, nós ditamos o estado dele e copiamos a imagem. Foco, teclado, acessibilidade,
  medidas e alinhamento continuam nossos, iguais em todas as plataformas. Widget nativo vivo na janela, com
  comportamento do sistema, está descartado: obrigaria a testar a navegação por teclado em cada plataforma.
  No Windows 11, o pintor é o WinUI 3 quando houver um runtime instalado; senão, as primitivas Win32 do
  `uxtheme`. Detalhes e cobertura por host em `docs\temas.md` §6.1.

## Material para desktop [D] (2026-12-03)

- Os componentes do Material têm uma versão lite para hardware fraco: controles compactos, com cara de desktop.
- No tema Material, os botões têm as variantes do M3 (filled, tonal, outlined, text) e raio menor que o canto cheio.
- Efeitos caros (canto arredondado, por exemplo) têm um parâmetro de baixa resolução.
- Raios, medidas e o resto do desenho estão em `docs\aprendizados.md` §5 e no mockup.

## Temas de plataforma [D] (2026-12-03)

- O Material se adapta ao tema da plataforma: os componentes do Material são escritos sobre componentes comuns de
  desktop, e cada tema os desenha (no 9x o filled é o botão padrão em relevo, no macOS o botão azul). Isso
  substitui o "iguais em todos os temas" e o "nas cores do Material" de antes; o Material 3 é um tema entre os
  outros.
- **O arranjo da tela é o que o dev definiu (2026-12-03, substitui o "layout do host tem de funcionar" da
  manhã):** não existe layout de plataforma; o motor não troca o arranjo da tela nem o componente por plataforma.
  Decidir o que um cartão vira no Windows não cabe à biblioteca. Quando um requisito pedir arranjo diferente por
  plataforma, entra um mecanismo de substituição de recursos por destino (target), em que o dev decide o que vira
  o quê e em qual situação. Os layouts de plataforma que o mockup chegou a ter saíram.
- **Convenções do host que não são arranjo seguem o host (2026-12-03), a menos que o dev sobrescreva:** onde
  ficam os menus (barra global no macOS, menu principal no GNOME, barra na janela no resto), a forma do diálogo e
  a ordem dos botões, ⌘ ou Ctrl no texto dos atalhos, onde ficam as preferências. Se o dev puser os menus na
  janela no macOS, a barra global fica só com o menu do app, meio inútil, como acontece no Wine.
- O conteúdo (lista, detalhe) sempre se destaca do fundo da janela, com cartão ou não; o rail fica na cor do
  fundo, não na cor de "vista". Exceção: o tema que tem barra lateral própria, como o macOS, desenha o rail
  dentro dela (`docs\temas.md` §3.3).
- O tema macOS é o do macOS 27 (Golden Gate), não o do 26 (Tahoe): barra lateral até a borda da janela, sem o
  painel flutuante com sombra (`docs\temas.md` §3.2).
- O estilo da moldura é configurável à parte do estilo dos controles, e os botões da janela (desenho e lado) são
  da moldura: a moldura macOS mantém o semáforo à esquerda também num host Windows (`docs\temas.md` §2.1). A
  cor de fundo vir do tema dos controles, inclusive na borda grossa da moldura 9x, é proposta [P], com a
  inclinação do Eric.
- **Barra de título unificada (2026-12-03):** os painéis vão até o topo da janela e o título da janela some; o
  botão da barra lateral segue o scaffold (`docs\scaffold.md` R1 e R2). Pode valer em qualquer moldura; por padrão, só na do macOS
  (como no 27). Com os menus na janela, a moldura não muda em nada (faixa, fundo, botões da janela, nenhuma
  divisória): a faixa leva a barra de menus, as appbars descem para a linha seguinte, e o rail e a barra lateral
  começam abaixo da barra de menus. A barra
  separada do macOS tem o título centrado, sem ícone e sem linha embaixo (`docs\temas.md` §2.1).
- A arquitetura proposta [P], ainda não aprovada: host, tema dos controles e moldura como escolhas separadas;
  camadas app → moldura → componentes comuns → tema → host. Detalhes em `docs\temas.md`.

## Scaffold [D] (2026-12-03)

- Os panes têm `background`, transparente por padrão (token, hex, cor semântica ou `card`).
- **Espaço (2026-12-04):** uma medida só, o `scaffold-spacing` (S), no lugar do gutter e da margin.
  - Todo pane tem um corpo com padding de S nos lados e embaixo, e também em cima quando passa appbar de fora do
    card pela coluna dele. Entre os panes não há gap.
  - O primeiro pane sem card com a mesma cor do rail recua S por baixo dele.
  - Onde há card, o gap é S. Dois panes vizinhos sem card e com o mesmo fundo: o segundo recua S, para não ficarem
    2 S entre os conteúdos.
  - O corpo do card tem padding de S em todos os lados.
  - Em telas médias para cima, o card fica a S de baixo e da borda da janela ao lado dele; do lado do rail, encosta
    nele.
- O card envolve o pane e as appbars dele (o `colspan` não o atravessa) e some em tela pequena. Para o card não ficar
  atrás dos botões da janela, a barra de título tem o modo reservado.
- As appbars fora de card moram na área dos panes, um grid: linhas em cima, colunas alinhadas aos panes (`colspan`,
  `colskip`, `rowskip`); por padrão, cada uma ocupa só a sua coluna. Toda appbar tem padding de S nos lados. São
  transparentes e têm `start`, `center` (flex) e `end`. A appbar fora de card com cor pinta a linha inteira, até as
  bordas da janela, por baixo dos botões da janela; dentro do card, a cor ocupa o card inteiro.
- A linha iguala a altura das appbars e dos botões da janela. Na barra unificada, a primeira linha (ou a faixa dos
  menus, se estiverem na janela) tem no mínimo 56, e os botões da janela, no máximo 48 de altura (2026-12-04). Numa
  linha mais alta que eles, ficam no topo no Windows 10/11 e no Linux (com a margem da moldura) e centrados no macOS.
- O toggle do rail só sai dele com o rail fechado, para o começo da primeira appbar. No macOS, com a barra lateral
  aberta, ele fica no fim da faixa dela, na linha das appbars.
- Regras, exemplos e as perguntas ainda sem resposta estão em `docs\scaffold.md`.

## Repositório e pacotes [D] (2026-12-09)

- **Um repositório (monorepo), em pacotes por camada:** fundação, motor, temas, componentes, documentos e a fachada
  `universal-ui`. Na raiz ficam um workspace cargo (fecha a FR7 de `docs\estrutura-e-fronteira.md`) e um workspace
  npm, para os bindings.
- **Componentes agrupados por área:** `uui-controls`, `uui-inputs`, `uui-pickers`, `uui-lists`, `uui-navigation`,
  `uui-overlays`, `uui-surfaces`, `uui-grid` e `uui-grid-export`. A fachada liga uma feature por área.
- **O Material é tema, não um conjunto de componentes.**
- **A grade fica no monorepo,** em pacotes próprios.
- **Os geradores de XLSX e PDF** vêm do `D:\Projects\data-grid` como crates sem dependência de UI, que a exportação
  da grade usa.
- **Bindings gerados de um manifesto dos componentes** continuam como proposta [P].
- Árvore, mapa de cada componente, comparação com o mercado e pendências PK1–PK4: `docs\packages.md`.

## Ecossistemas [D] (2026-12-04)

- **Sem ecossistema novo:** a biblioteca entra nos ecossistemas que já existem como uma peça.
  - Na web, entra como custom element, o que já cobre o Electron.
  - Em outras linguagens e toolkits, entra por wrappers finos. Os candidatos citados são WinForms (.NET), Flutter,
    React Native e Qt.
- **Conteúdo da anfitriã:** a anfitriã pode desenhar dentro dos nossos componentes (os widgets dela em slots
  nossos).
- O encaixe por anfitriã, a API de embutir e as pendências dos slots são proposta [P], em `docs\wrappers.md`.

## Em aberto

Nada mais de arquitetura está decidido além das diretivas e das decisões acima. As decisões pendentes (renderização na web, modelo de
API, texto, customização, lista de temas e pisos por plataforma) estão em discussão com o Eric; registre
cada uma aqui quando ele aprovar.
