# O que aprendemos nas POCs (sessão de 2026-12-02 e 03)

Registro do que foi medido, do que foi só raciocinado e do que ficou em aberto. As decisões aprovadas estão no
`AGENTS.md`; aqui fica o caminho até elas e o material para a spec. Os números completos estão no `README.md` de
cada POC; este arquivo guarda as conclusões e aponta para lá.

Marcas: **[medido]** saiu de uma execução; **[estimado]** é conta ou memória, sem medida; **[P]** proposta não
aprovada; **[D]** direção dada pelo Eric.

## 1. Web: canvas com o DOM como árvore

POC em `poc\web-integracao`. Os `<uui-*>` ficam no light DOM e são a árvore; um motor em Rust/Wasm faz o layout e
pinta num canvas único do tamanho do `<uui-app>`; cada elemento fica transparente por cima do desenho e é ele que
recebe clique, foco e leitor de tela.

- **Integração com frameworks [medido]:** 71 de 71 testes em vanilla, Vue 3.5, React 19 e Angular 22, com e sem
  HTML do servidor. Vue pede `isCustomElement`; Angular, `CUSTOM_ELEMENTS_SCHEMA` (e `[attr.checked]` para o
  estado sair no HTML do servidor); React é o caso com ressalvas (evento próprio só por `ref`, e o motor só pode
  subir depois da hidratação), o que um pacote React fino resolve.
- **O framework dita o piso:** o Angular 22 declara Chrome 119, Firefox 119 e Safari 17, bem acima do que a
  biblioteca alcança.
- **Wasm 1.0 [medido]:** o Rust recente liga recursos novos do Wasm por padrão; `wasm-opt --mvp-features` não
  detecta isso. O motor só cabe no WebAssembly 1.0 recompilando a biblioteca padrão (nightly, `build-std`), com um
  verificador próprio no build (`check-mvp.mjs`). O Wasm da POC tem 32 KB. Com isso o Wasm roda desde Chrome 57,
  Firefox 52 e Safari 11: quem dita o piso é o form-associated, não o Wasm.
- **Navegadores do piso [medido, BrowserStack, só o app vanilla]:** Chrome 60 e Safari 12.1 rodam. O Firefox 60
  não tem custom elements (chegaram no 63); com o piso em Firefox 98 o polyfill deixa de ser preciso. O
  BrowserStack não oferece Linux nem leitor de tela, e o MCP dele não executa JavaScript na página.
- **Onde o Wasm está desligado** (CSP sem `wasm-unsafe-eval`, Modo de Bloqueio do iOS) a biblioteca não roda.
  Tratado como aceitável, sem decisão formal.

### Memória [medido, Chrome headless, uma máquina]

A comparação que vale é contra os mesmos componentes feitos com shadow DOM (**[D]**: "o resto esquece").

- **Por componente, empata:** uns 9 KB por componente numa tela pesada de app, nas duas versões; 20 KB por linha
  (canvas) contra 23 KB (shadow DOM) na lista de checkbox e botão.
- **O canvas paga um custo fixo que cresce com a janela:** 43 MB em 1024×768 e 124 MB em 1920×1080, contra perto
  de zero do shadow DOM. Dá uns 50 MB por megapixel, quase tudo no processo de GPU. Uma execução com janela
  visível deu 88 MB em 1920×1080.
- **Não explicado:** um buffer de 1080p tem 8 MB; 124 MB é alto demais para ser só o canvas. Entra na spec como
  investigação (**[D]**: a investigação vai para a spec, não trava a POC).
- **Riscos que saem disso [estimado]:** celular (densidade 2 a 3 vezes maior, e o iOS tem teto de memória de
  canvas por página) e mais de uma raiz na página (cada `<uui-app>` paga o fixo de novo).
- **Variáveis CSS** para fundo e raio não mudam a memória. O canvas as lê com `getComputedStyle` por elemento, e a
  cascata é a do navegador; mas o navegador não avisa quando uma variável muda, então trocar uma classe num
  ancestral pede `refreshTokens()`.
- **Defeito achado e corrigido:** o motor pintava linhas fora da janela (12 MB de cache de texto do canvas).

### SSR

- **SEO:** o HTML do servidor já são as tags com o texto dentro. Viável sem truque.
- **Visual [medido]:** antes de o motor subir, a página é HTML mais um CSS de reserva; quando ele sobe, o texto
  das tags fica transparente e o canvas assume. Com o CSS de reserva da POC, 18 de 21 elementos pulam (até
  674 px). A tela pesada feita em canvas e em CSS ficou com 1 a 2 px de diferença, então um CSS fiel torna a
  troca quase invisível. Aceito pelo Eric como viável.
- **O custo:** cada tema precisa de um gêmeo em CSS (escrito ou gerado dos dados do tema), o layout do motor tem
  de bater com o do CSS, e o que só existe com JavaScript (lista virtual, rótulo flutuante) aparece depois.

### Formulários e leitor de tela

- **Form-associated sem input [medido]:** checkbox, slider e select só com `ElementInternals` e ARIA entram no
  `FormData`, respeitam `required`, `<label for>`, `fieldset` desabilitado e reset. Firefox 98 e Safari 16.5
  passam 11 de 11.
- **Safari 16.5:** `setFormValue(null)` não apaga o valor anterior; o contorno é passar um `FormData` vazio.
- **NVDA no Chrome [medido]:** papel, nome e estado de checkbox, slider e select são anunciados certo. O campo de
  texto sem elemento editável é anunciado como edição, mas o NVDA não acompanha cursor nem seleção (repete o
  primeiro caractere). Com `<input>` ou contenteditable ele lê letra por letra. Daí a decisão registrada no
  `AGENTS.md`.
- **Forçar a fala por ARIA não resolve [raciocínio, não testado]:** `aria-live` só fala, não vira cursor; braille
  e os comandos de revisão do leitor continuam sem posição. O que resolve sem `<input>` visível é o espelho
  editável escondido (Monaco, Flutter web), que obriga a fazer a edição de texto inteira por nossa conta. **[P]**
  `<input>` visível na web; o espelho fica como evolução.
- **Não testado:** Firefox com NVDA, VoiceOver, TalkBack, IME, teclado virtual, autopreenchimento.

## 2. Plataformas nativas, linguagem e modelo de API

Nada aqui está decidido; é o que a conversa estabeleceu.

- **Hospedagem [P]:** janela e controles nossos, numa superfície; o sistema só dá onde pintar, a entrada e o
  ambiente. Dois modos com o mesmo código: janela própria (o único caminho no 9x) e embutido numa janela-filha do
  hospedeiro (HWND, NSView, View...). Não virar controles do Windows Forms.
- **Responsividade [P]:** o app declara o que tem (destinos, ação principal, panes) e o scaffold escolhe a forma
  pela classe de largura do Material 3, medida no nosso espaço e não no aparelho. A POC de email fez isso:
  menos de 600 barra embaixo e um pane; 600 a 839 rail e um pane; 840 a 1199 rail e dois panes; 1200 ou mais rail
  expandido.
- **Linguagem que chega a todos os alvos:** só Rust (e C/C++) chega ao Windows 9x e à web leve com um toolchain.
  C#, Java, Dart e Go não chegam ao 9x e levam runtime de vários MB para a web. macOS e iOS pedem o SDK da Apple
  para ligar e assinar, em qualquer linguagem.
- **O que os devs preferem [estimado, de memória]:** Dart (Flutter), JS/TS, C#, Kotlin. Nenhuma chega ao 95.
- **Posições do Eric [D]:** pacotes para outras linguagens são wrappers, isso não é o difícil; o difícil é
  código único que chegue à web. Na web as pessoas vão usar o framework de preferência (daí os web components), e
  ainda assim é preciso uma opção de código único que chegue lá. Não reinventar a roda: partir de uma ferramenta
  consolidada, nem que só pela filosofia. Não fazer MVVM. O ideal é compilar para código nativo. O Eric tem um
  compilador de TS para .NET em andamento; TS para Rust é outra ideia. Não levar junto a complexidade interna de
  uma plataforma como o Angular (a detecção de mudança teria de ser enxugada).
- **Desenho proposto [P]:** na web há um hospedeiro só, os web components; o app de código único é mais um
  cliente dele (cria os `<uui-*>`), no lugar que seria do Vue ou do React. Não validado: um app em Wasm criando
  as tags, e SSR nesse modelo.
- **Filosofia mais fácil de compilar para nativo:** marcação com bindings (QML, Slint) e signals com template
  estático (Solid, Svelte 5, Angular com signals) são a mesma ideia: árvore fixa, valores reativos, atualização
  pontual. React, Flutter e Compose supõem GC e reexecução. O custo real está na linguagem do script, não na
  tela. O Slint é GPL ou comercial: serve de referência, não de código.

### Signals em hardware antigo (`poc\signals`)

- **Viável [medido]:** carga do porte da tela pesada (1.002 signals, 300 derivados, 2.040 bindings) ocupa 294 KB
  (90 bytes por nó). No Pentium 100 simulado: digitar num campo 14 µs, trocar o tema 2,1 ms, 1.000 signals no
  mesmo frame 34 ms, montar e desmontar a tela 56 ms.
- **A estimativa errou:** supus o Pentium 100 de 300 a 500 vezes mais lento que o PC; deu de 800 a 1.000.
- **Limite:** o runtime da POC só guarda `i64`; um de verdade terá nós maiores.
- **GC em Rust [pesquisa]:** não há um consolidado, estável e rápido. O `gc-arena` é o mais próximo, mas a API é
  para código escrito à mão. **[P]** coletor pequeno nosso, ou contagem de referência com coletor de ciclos.

## 3. Medir em hardware antigo

- **QEMU com `-cpu pentium` não simula clock:** só limita o conjunto de instruções. Serve para provar que o
  binário roda em i586 e para medir memória. A glibc estática do Ubuntu tem instrução fora do Pentium.
- **Rust-DOS** (GPL: ferramenta de teste, nada dele entra no repositório): `cycles` fixa instruções por
  milissegundo (Pentium: MHz ÷ 4 × 1000; P100 = 25000, P166 = 41500, P233 = 58000). Toda instrução custa igual, não
  há cache, e cópia de memória em bloco é subcontada. Roda sem janela, comandado por um servidor de depuração.
  - **Windows embutido:** rápido de automatizar, mas é reimplementado. Derruba o programa que passa de uns 55 ms
    emulados sem voltar ao laço de mensagens (contorno: medir em partes, com a CPU rápida, contando instruções).
    Não arrasta janela pela nossa moldura (por isso o modo `/drag`). Pasta e CD montados não aparecem para um
    Windows convidado.
  - **Windows 95 de verdade:** dá boot de uma imagem de disco, com rede NE2000. Programas entram por imagem de
    disquete (`comparacao\disquete.py`). A resposta é medida pela tela, com capturas a cada 34 ms
    (`comparacao\medir.py`).
- **Executável para o 9x sem rust9x [medido no Windows 95 real]:** o alvo i686 do Rust exige SSE2; uma
  especificação de alvo própria (`i586-win9x.json`) com `build-std`, sem `std` nem CRT, ligada com subsistema 4.0,
  gera um exe que roda do Windows 95 ao 11. O rust9x não foi avaliado.
- **Não feito:** 86Box ou PCem (tempo por ciclo e cache), hardware real, telas de 256 cores e 16 bits.

## 4. A janela nossa no desktop (`poc\janela`)

Moldura e controles desenhados por nós num canvas em memória, com o que veio do UniversalBox portado (não
copiado: lá o código é preso à sessão do box). O código do box e o daqui são MPL-2.0 (2026-12-05; até então o do
box era LGPL-3.0-or-later e a licença daqui estava em aberto).

- **Moldura própria com o sistema arrastando:** a janela precisa de `WS_THICKFRAME` para o Windows aceitar a
  borda que o `WM_NCHITTEST` informa, e o `WM_NCCALCSIZE` devolve o cliente inteiro para a borda do sistema não
  ocupar nada.
- **Repintar tudo não serve num Pentium [medido]:** a tela de email no Material custava 0,7 s por quadro e 2,9 s
  para abrir. Três mudanças viraram requisito, não otimização:
  1. **Buffer retido e repintura parcial:** a aplicação diz o que mudou; expor a janela é só cópia.
  2. **Fontes montadas por caractere, sob demanda:** montar as 224 letras de cada fonte de uma vez custava
     segundos.
  3. **Formas suavizadas amostrando só a borda:** um ícone de estrela custava 700 mil instruções.
  Depois disso: abrir em 0,5 a 0,7 s, mouse entre dois emails em 16 ms (9x) e 76 ms (Material).
- **Ordem das áreas:** mandar para a tela primeiro o item escolhido e depois o detalhe derrubou a primeira
  resposta de 183 para 50 ms no tema 9x, sem mudar o tempo total. É o que o Outlook e a VCL fazem.
- **Contra programas da época [medido, Windows 95 real, P100 simulado, trocar de email]:**

  | | primeira mudança | pronto | executável |
  |---|---|---|---|
  | Outlook Express 4 | 50 ms | 417 ms | |
  | mesmo mockup em VCL (Delphi 7) | 50 ms | 217 ms | 413 KB |
  | nosso, tema 9x | 50 ms | 183 ms | ~100 KB |
  | nosso, tema Material (`email.exe`) | 183 ms | 450 ms | ~100 KB |
  | nosso, Material lite (`material.exe`) | 83 ms | 317 ms | 102 KB |

- **Fontes no 95:** não há Segoe UI nem Roboto. Sem pedir a família, o sistema cai numa fonte com serifa; pedindo
  "sem serifa, largura variável" cai em Arial. Cada tema vai precisar de uma lista de alternativas por sistema.
- **Não medido:** Eudora, Pegasus e Netscape (dependem de download que o Eric precisa aprovar); memória nessa
  comparação.
- **O WinUI 3 como pintor [medido, Windows 11, 2026-12-04]:** o `material.exe` pede ao WinUI 3 os controles
  comuns e os desenha com o texto e o layout dele mesmo (`docs\temas.md` §6.1).
  - Funciona sem o bootstrapper do Windows App SDK e sem `std`.
  - Desenhar os 53 controles leva de 610 a 780 ms.
  - O custo é a memória: o processo vai de 10 para 91 MB e fica assim. O executável cresce 36 KB.

## 5. Material para desktop ("Material lite")

> **2026-12-22 [D]:** o lite e o superdenso saíram; ficaram Material e Material denso, pelos tokens publicados
> (`AGENTS.md`, `docs/tokens.md`). O texto abaixo é o registro do que foi medido e decidido antes.

Mockup em `poc\material-desktop\index.html` (canvas 2D) e o mesmo compilado em `poc\janela` (`material.exe`).

**Direção do Eric [D]:**

- Os componentes do Material têm uma versão lite para hardware fraco: um Material com cara de desktop, com
  controles compactos, perto do que eram as aplicações desktop.
- ~~Os botões Material são componentes diferentes dos "botões nativos": iguais em todos os temas de sistema~~
  (substituído em 2026-12-03, ver abaixo). No tema Material, têm as variantes do M3 (filled, tonal, outlined,
  text), com raio menor que o canto cheio.
- Efeitos caros como o canto arredondado têm um parâmetro de baixa resolução.
- ~~As cores são as do Material, não a "cor de janela" do sistema~~ (vale só no tema Material, desde 2026-12-03).
- No rail, o destino escolhido é o bloco inteiro pintado, com leve arredondado e sem borda sólida.
- O raio não é único. Lite: 12 px em cartão, botão, barra de busca e item do rail expandido; 8 px em menu, item
  de menu, item do rail recolhido, FAB, chip, avatar e botão de ícone; 4 px em campo de texto e no destaque da
  barra de menu. O botão segmentado só arredonda as pontas, e a seleção acompanha.
- O campo preenchido do lite arredonda também os cantos de baixo (parecido com os campos do Teams).
- A barra de busca é um componente próprio, não o campo contornado; na tela pequena leva o botão que abre o rail
  como modal. O rail expande no desktop.
- O nosso padrão (lite) equivale à densidade reduzida do Material; o superdenso escala dimensões e raios
  proporcionalmente (0,75) e lembra o tamanho dos controles dos Windows antigos.
- A cor do tema pode passar, opcionalmente, pelo cálculo de cor do Material.

**O que foi conferido:**

- **Tokens [conferido no material-web v0.192]:** botão 40 e canto cheio; campo 56 e canto 4; menu canto 4 e
  elevação 2; chip 32 e canto 8; FAB 56 e canto 16; rail 80 com indicador 56×32; checkbox 18 e canto 2; switch
  52×32. Não achei token de "condensed"; a escala de densidade (4 px por passo) é de memória. A barra de busca
  não existe no material-web.
- **Cor [medido]:** o HCT/CAM16 foi escrito do zero em JavaScript e confere com o Material (a cor #415F91 dá
  primária #415F91 e superfície #FDFBFF). Ele precisa de ponto flutuante e funções transcendentes, que o alvo
  do 9x não tem: no executável os esquemas são gerados antes e entram como constantes. Cor livre no nativo pede
  o cálculo em inteiros, ou uma tabela.
- **Os três estilos custam quase o mesmo [medido, P100 simulado]:** o Material 3 de referência sai uns 10% mais
  caro que o lite. O que pesa é texto e preenchimento, não o canto. O canto em baixa resolução, sozinho, não foi
  o ganho esperado.
- **Tempos do `material.exe` no P100 simulado:** abrir 360 ms, repintar a janela 200 ms, mouse entre dois emails
  34 ms, trocar de email 110 ms, rolar o detalhe 160 ms, trocar o esquema 140 ms.
- **Animação:** a POC não tem animação, sombra borrada nem ripple. A centenas de milissegundos por quadro, o
  Material num P100 tem de rodar sem movimento.

**Mudança de direção [D] (2026-12-03):** o Material deixa de ter cara de Material em qualquer tema. Os
componentes do Material passam a ser escritos sobre componentes comuns de desktop, e cada tema os desenha do seu
jeito (no 9x, o filled é o botão padrão em relevo; no macOS, o botão azul). O Material 3 vira um tema entre os
outros. A arquitetura proposta, a tabela de como cada tema desenha cada componente e o mockup estão em
`docs\temas.md` e `poc\temas-desktop\`.

**Revisão no mesmo dia [D]:** de manhã entrou "o layout do host tem de funcionar" (o app se arruma como o desktop
em uso). Depois de ver o mockup, o Eric descartou: o layout é o que o dev definiu, e o motor não troca o arranjo
por plataforma. Saber o que um cartão vira no Windows seria arrogância da biblioteca; quando vier o requisito,
entra substituição de recursos por destino, decidida pelo dev (`docs\temas.md` §1.1). Os layouts de plataforma
saíram do mockup.

O que o mockup mostrou:

- **O tema sozinho, sobre o arranjo do app, já dá cara de cada plataforma.** O mockup chegou a ter layouts de
  plataforma (onde ficam navegação, lista, barra de ferramentas); o tema 9x sobre o scaffold do Material saiu
  coerente, e foi isso que permitiu fixar o arranjo no do app e variar só o desenho.
- **Os menus precisam ser dados.** Uma lista só de comandos, distribuída pela convenção do host, dá a barra global
  do Mac (com o menu do app), a barra do Windows e o menu principal do GNOME sem nada no app.
- **O que é do sistema e não é arranjo segue o host:** a barra global no Mac, a forma do diálogo e a ordem dos
  botões, ⌘ ou Ctrl. Os botões da janela são da moldura, que tem tema próprio.
- **Na web, o host é pouco visível:** o navegador não diz qual é o ambiente do Linux, nem Windows 10 de 11 sem
  as dicas de alta entropia, e a cor `AccentColor` do CSS vem fixa (`#0075ff`) no Chrome [medido].
- Cada tema precisou de pouco código por cima de duas bases (`FLAT` para os planos, `CLASSIC` para os de
  relevo): o grosso da diferença está em medidas e cores, e em algumas peças (semáforo, abas segmentadas,
  alternador de vistas).

## 6. Margem de otimização (pergunta do Eric em 2026-12-03)

No uso real em Pentium simulado, os menus pareceram levar uns 500 ms para abrir, quando o Windows trocava de menu
e marcava um checkbox na hora. A causa é da POC, não do hardware:

- abrir, trocar e fechar um menu repintam a janela inteira (200 ms medidos) e mandam os 3 MB de pixels de novo
  para a tela, cópia que a medição subconta;
- cada letra nova é montada pelo GDI na primeira vez;
- o clique pinta no apertar e no soltar;
- toda repintura parcial percorre a tela inteira (mede textos, quebra linhas) para achar o que cai na área: é
  quase todo o custo dos 6 ms por passo do mouse numa opção e dos 34 ms num cartão.

O que dá para ganhar **[estimado, nada disto foi feito]:**

1. **Menu repinta só o próprio retângulo**, guardando os pixels de baixo e devolvendo ao fechar, como o Windows
   fazia. Estimativa: 10 a 30 ms no P100.
2. **Árvore retida** com os limites de cada controle e o layout de texto guardado, em vez de redesenho imediato.
   É decisão de arquitetura do motor, e é a de fundo.
3. **Ícones e cantos guardados como máscara**, como já se faz com as letras.
4. **Letras comuns montadas antes**, em tempo ocioso.
5. **Rolagem deslocando o que já está desenhado** (o `email.exe` faz; o `material.exe` não).

Onde o Windows continua na frente: ele desenhava com preenchimento sólido e fonte bitmap pelo driver de vídeo,
muitas vezes acelerado. Em área pequena a diferença some; na janela inteira com texto suavizado ela continua, e
por isso a repintura total tem de ser rara.

## 7. Em aberto

- De onde vêm os 50 MB por megapixel do canvas na web, e se dá para derrubar; celular e alta densidade.
- A linguagem de primeira classe para código único (Rust, marcação compilada, subconjunto de TS com runtime
  nosso, TS → .NET) e o coletor de lixo.
- `<input>` ou contenteditable no campo de texto da web.
- ~~Scaffold nos temas de sistema antigo: barra inferior e FAB, ou menu e barra de ferramentas?~~ Respondido:
  o scaffold é o do app em qualquer tema; cada tema só desenha (`docs\temas.md` §1.1).
- Temas: substituição por destino; XP e 7 na lista; outros desktops do Linux; peças nativas do macOS contra a
  moldura nossa; alto contraste (`docs\temas.md` §10).
- Texto no nativo: medição, shaping, edição e IME. Acessibilidade nativa (UIA/MSAA, AT-SPI...). i18n e RTL.
- Profundidade de cor no 9x (256 cores e 16 bits) e a memória do buffer retido (3 MB em 1040×720 a 32 bits).
- Lista de temas e pisos por plataforma. (A licença foi decidida em 2026-12-05: MPL-2.0, como a do box.)
- O pintor do WinUI 3 custa uns 80 MB que ficam no processo. As saídas possíveis: um processo auxiliar que
  desenha e sai, desmontar o XAML depois de desenhar ou aceitar o custo.
- O symlink `CLAUDE.md` → `AGENTS.md` não foi criado (o Windows negou por falta de privilégio).
