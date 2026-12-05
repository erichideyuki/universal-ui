# POC: uma janela nossa no desktop

Uma janela do Windows desenhada inteira por nós, moldura e controles, a partir do código que o UniversalBox já tinha.
O executável é Win32 sem `std` e sem CRT, só com instruções de Pentium e funções que existem desde o Windows 95:
46 KB, o mesmo arquivo para o Windows 11 e para o 9x.

```
bash build.sh                 # Git Bash, Rust nightly com rust-src; sai em D:\tmp\cargo-target\uui-janela\i586-win9x\release
janela.exe [311|9x|10|nativo] # abre a janela (o botão "Trocar visual" passa pelos quatro)
janela.exe /shot [VEZES] [VISUAL]   # sem janela: JAN-*.BMP (a tela em cada visual) e JANELA.TXT (tempos)
janela.exe /test              # o laço de mensagens com a janela fora da tela e sem ativação: TESTE.TXT, TESTE.BMP
```

## O que veio do box

| aqui | de onde (em `universal-box\src`) | o que mudou |
|---|---|---|
| `src/visual.rs` | `personality/win16/src/user/visual.rs` | os visuais 3.11, 9x e 10/11 de botão, caixa de seleção, botão de opção, grupo, campo e seta da caixa de combinação. Porte direto: o desenho vai para o `Canvas`, e as cores do sistema ficam num `Theme` em vez de no estado do Windows convidado. Entrou o estado "mouse em cima" no botão do 10/11 |
| `src/frame.rs`, moldura do 3.11 | `personality/win16/src/user/frame.rs` | porte da borda, do título, da caixa do menu de sistema e dos botões de minimizar e maximizar. A barra de menus e o menu de sistema (`menutrack.rs`) não vieram ainda |
| `src/frame.rs`, onde o mouse está | `hit_test` de `host/windows/client/src/main.rs` | bordas e cantos de redimensionar, título, botões |
| `src/win32.rs`, fontes | `font_data` de `host/windows/client/src/main.rs` | o GDI desenha cada caractere num bitmap em memória e fica a cobertura de cada pixel; quem desenha o texto depois é o `Canvas`. Só a cobertura em tons de cinza (lá há também a de subpixel) |

Novo aqui: as molduras do 9x e do 10/11 (no box quem as desenha é o host), o `Canvas`, o contrato `App`/`Host`
(`src/app.rs`), o host do Windows com API de 95 (`src/win32.rs`) e a tela de exemplo (`src/demo.rs`).

O código do box é LGPL-3.0-or-later e o do cliente do Linux (X11, `host/linux/client`) não veio ainda. A licença
do Universal UI segue em aberto.

## Como funciona

- A janela é `WS_POPUP`: o sistema não desenha moldura. Tudo vai para um `Canvas` em memória (32 bits) e o host só
  copia os pixels (`SetDIBitsToDevice`).
- Mover e redimensionar continuam do sistema: no `WM_NCHITTEST` a aplicação diz em que parte da moldura dela o
  mouse está (título, borda, canto) e o Windows faz o arrasto. Os cliques nos botões da janela chegam à aplicação.
- As fontes são as do host, uma por visual (System no 3.11, MS Sans Serif no 9x, Segoe UI no 10/11): nenhuma fonte
  entra no repositório.
- O visual nativo é o desenho do 10/11 com as cores do sistema do host (`GetSysColor`).

## O que foi verificado (2026-12-03)

- **Desenho:** `/shot` gera as quatro telas; conferidas a olho (moldura, grupos, opções, caixas, campo, botões).
- **Laço de mensagens:** `/test` cria a janela de verdade (fora da tela, sem ativação) e manda mensagens: o
  título responde `HTCAPTION`, o canto `HTBOTTOMRIGHT`, a borda `HTLEFT`; um clique em "Trocar visual" troca o
  visual; um clique no botão de fechar encerra o laço.
- **Windows 9x embutido do Rust-DOS** (`rust-dos run --win32`): o mesmo `janela.exe` roda o `/shot` lá, com as
  fontes de lá, e as imagens saem certas.
- **Não verificado:** a janela aberta na tela com mouse de verdade (inclusive a cópia dos pixels para a tela), o
  arrasto e o redimensionamento, maximizar e minimizar, um Windows 9x de verdade. No Rust-DOS a janela não abre: no
  primeiro tique do timer o emulador sai do programa e fica preso (o mesmo que aconteceu na POC de signals).

## Custo (janela de 540×372, repintada inteira)

| medida | PC | instruções (Rust-DOS) | Pentium 100 | Pentium 200 |
|---|---:|---:|---:|---:|
| pintar a janela inteira | 62 µs | 1,3 a 1,45 milhão | 52 a 58 ms | 26 a 29 ms |
| montar as fontes de um visual | menos de 16 ms | 8 a 13 milhões | 0,3 a 0,5 s | 0,16 a 0,26 s |

Os tempos de Pentium são instruções divididas pela regra do Rust-DOS (25.000 e 50.000 instruções por ms): aproximação,
não medida de hardware (ver `poc\signals\README.md`). A cópia dos pixels para a tela não está na conta.

- **Repintar tudo a cada evento não serve num Pentium:** 18 quadros por segundo, e o mouse passando por cima de um
  botão já repinta. O motor precisa repintar só o que mudou (o retângulo do controle), o que aqui ainda não existe.
- **As fontes devem ser montadas por caractere, quando usado,** e não as 224 de uma vez na abertura.

## O que falta para "exemplos mais reais"

Teclado e foco, edição de texto, a lista da caixa de combinação, barra de menus e menus (`menutrack.rs` do box),
barras de rolagem, repintura parcial, escala do sistema (a janela ainda ignora o DPI e o Windows a estica), cursor
de redimensionar próprio, ícone e menu de sistema, e o host do X11.

## Cliente de email: o scaffold do Material 3 (2026-12-03)

`email.exe` (`src/mail.rs`, 83 KB) é o layout canônico de lista e detalhe do M3, no mesmo motor: mesma moldura, mesmo
canvas, mesmo host.

| largura do cliente | classe | navegação | corpo |
|---|---|---|---|
| menos de 600 | compacta | barra embaixo, botão de escrever flutuando | um pane: lista, ou detalhe com voltar |
| 600 a 839 | média | rail | um pane |
| 840 a 1199 | expandida | rail | lista e detalhe |
| 1200 ou mais | grande | rail expandido (ícone e rótulo na linha) | lista e detalhe |

A classe sai da largura da nossa janela, não da tela. O botão de menu troca o tema (Material, 3.11, 9x, 10/11,
nativo) com a janela aberta.

![Material, grande](docs/email-material-grande.png)
![9x, grande](docs/email-9x-grande.png)
![10/11, expandida](docs/email-10-expandida.png)
![Compacta: Material (lista e detalhe), 9x e 3.11](docs/email-compacta.png)
![Média: Material e 10/11](docs/email-media.png)

O que entrou no motor para isso:

- `scaffold.rs`: classes de tamanho e a divisão em navegação e panes; só medidas, não desenha.
- `kit.rs`: os componentes (item de navegação, FAB, botão de ícone, busca, cartão, botão, avatar, selo), cada um com
  dois desenhos: o do Material e o do visual do sistema. A tela (`mail.rs`) é descrita uma vez só.
- `m3.rs`: o esquema de cores do Material (claro, fixo) e as camadas de estado.
- `vector.rs`: formas com borda suavizada (cantos redondos, discos, traços, polígonos), em inteiros, 16 amostras por
  pixel. `icons.rs`: os ícones, desenhados por código numa grade de 24.
- Regiões de clique coletadas na pintura, e rolagem por pane com a roda do mouse.

Verificado: as 20 imagens de `/shot` (4 temas, 5 situações), conferidas a olho; `/test`, o laço de mensagens fora da
tela (clique num email, roda, troca de tema pelo menu, fechar). Não verificado: a janela na tela com mouse de verdade
e o redimensionar ao vivo.

Custo no PC, janela de 1040×720 repintada inteira: 0,78 ms no Material e 0,47 ms nos outros.

Custo num Pentium 100 simulado (Rust-DOS, `email.exe /time VISUAL L A`, instruções contadas a 1 ms por milhão e
convertidas a 25 mil por ms; a resolução é de 1 milhão de instruções, ou 40 ms):

| tema | montar as fontes | pintar 1040×720 | pintar 400×700 |
|---|---|---|---|
| Material | 56 M instruções, 2,2 s | 18 M, 0,7 s | 10 M, 0,4 s |
| 9x | 30 M, 1,2 s | 10 M, 0,4 s | 6 M, 0,24 s |
| 10/11 | 37 M, 1,5 s | 10 M, 0,4 s | 6 M, 0,24 s |
| 3.11 | 41 M, 1,6 s | 10 M, 0,4 s | não medido |

O Material passou do limite de 55 ms simulados do Rust-DOS e foi medido com `--cycles` acima de 2 milhões, que o
emulador trata como 2 milhões (9x deu o mesmo número de instruções das duas formas). Então, sem mudar nada, a tela
abre em 2 a 3 s e responde ao mouse com 2 quadros por segundo: repintura parcial e fontes montadas por caractere
deixam de ser otimização e viram requisito. (Nesta altura a janela parecia não rodar interativa no Rust-DOS; depois
da mudança abaixo ela roda, ver o fim da próxima seção.)

### Repintura parcial e fontes por caractere (2026-12-03)

Os números acima são de antes desta mudança. O que mudou no motor:

- **Buffer retido:** o host guarda a janela desenhada. Expor a janela é só cópia; uma mudança pequena redesenha só
  a sua área e copia só ela para a tela (`Reply::areas`, `Canvas::damaged`). A aplicação continua descrevendo a
  janela inteira, e o canvas descarta o que cai fora antes de tocar em pixel.
- **Quem diz o que mudou é a aplicação:** o item que perdeu e o que ganhou o mouse, o botão apertado, a faixa do
  título. Trocar de tema, de email ou de destino ainda redesenha tudo.
- **Rolagem por deslocamento:** o que já está desenhado anda (`Reply::scroll`) e só a faixa que apareceu é
  redesenhada. Com o botão de escrever flutuando sobre a lista (janela compacta), o pane é redesenhado inteiro.
- **Fontes por caractere:** cada caractere é montado na primeira vez em que é usado (`Font::glyph`).
- **Formas suavizadas:** só os pixels da borda são amostrados; o polígono é preenchido por linhas de varredura. Um
  ícone de estrela custava 700 mil instruções.

Pentium 100 simulado, depois (mesma medição; entre parênteses, antes):

| tema, janela | abrir e pintar a primeira vez | mouse de um email para outro | rolar a lista um passo |
|---|---|---|---|
| 9x, 1040×720 | 0,5 s (1,6 s) | 16 ms (0,4 s) | a lista cabe, não rola |
| 10/11, 1040×720 | 0,5 s (1,9 s) | 18 ms (0,4 s) | a lista cabe, não rola |
| 3.11, 1040×720 | 0,5 s (2,0 s) | 36 ms (0,4 s) | a lista cabe, não rola |
| Material, 1040×720 | 0,7 s (2,9 s) | 76 ms (0,7 s) | 80 ms (0,7 s) |
| Material, 400×700 | 0,3 s (2,6 s) | 76 ms (0,4 s) | 140 ms (0,4 s), pane inteiro |

Percorrer a tela sem desenhar nada custa menos de 2 ms: o custo que sobra é o de pintar os pixels da área (o
cartão do Material tem 55 mil pixels, com várias camadas). Ressalva: a medição conta instruções, e uma cópia de
memória em bloco conta quase nada; o tempo real da rolagem num Pentium é maior do que o da tabela.

Verificado: `/test` compara, pixel a pixel, o que o host guarda depois de uma sequência de repinturas parciais e
rolagens (Material e 3.11, janela de 1040×720) com a janela pintada inteira de novo, e dá zero diferenças. Não
verificado: o caminho da janela compacta (botão flutuante) nessa comparação, e a janela na tela.

**A janela roda no Rust-DOS a 25 mil ciclos (Pentium 100), com o laço de mensagens de verdade:** abre, mostra o
mouse sobre os itens e abre um email com um clique (comandado pelo servidor de depuração do emulador, sem tela). A
tela do emulador é de 640×480, então a janela cai na classe média, com um pane só.

![No Rust-DOS, Pentium 100: antes e depois de clicar num email](docs/email-rustdos-p100.png)

O Windows embutido do Rust-DOS não arrasta nem redimensiona a janela pela resposta do `WM_NCHITTEST` (medido: o
arrasto pelo título não moveu nada). Para ele existe `email.exe VISUAL /drag`, em que mover e redimensionar são
feitos pelo nosso host (`win32::own_drag`): verificado lá, movendo pelo título e encolhendo pela borda direita de
800 para 522 pixels, com a navegação passando do rail para a barra de baixo. No Windows de verdade o padrão continua
sendo o arrasto do sistema. A janela agora também é criada dentro da área de trabalho: numa tela de 640×480 ela
encolhe em vez de ficar com o título e as bordas fora de alcance.

![No Rust-DOS, 800×600: antes e depois de encolher pela borda direita](docs/email-rustdos-redimensionar.png)

Simplificações: fontes do host (Segoe UI no lugar da Roboto), só Latin-1, sem fotos (avatar é disco com iniciais),
só o esquema claro, sem animação, sem sombra, teclado só com as setas, e os outros destinos da navegação não têm tela.

### Comparação com o Outlook Express 4 no Windows 95 de verdade (2026-12-03)

O Rust-DOS também liga um Windows 95 real a partir de uma imagem de disco, com rede (NE2000). Nele rodaram o
Outlook Express 4 e o nosso `email.exe`, os dois com os mesmos 11 emails: o Outlook recebe de
`comparacao\pop3_falso.py` (POP3 falso na porta 1110), e o nosso entra por disquete (`comparacao\disquete.py`
monta a imagem FAT12; pasta e CD montados pelo emulador não aparecem para o Windows convidado).
`comparacao\medir.py` manda seta para cima ou para baixo e compara capturas da tela a cada 34 ms.

Trocar de email pelo teclado, a 25 mil ciclos (Pentium 100), tela de 1024×768, janelas maximizadas, mediana de 6:

| | primeira mudança na tela | pronto |
|---|---|---|
| Outlook Express 4 (lista + prévia) | 50 ms | 417 ms |
| nosso, tema 9x | 50 ms (era 183) | 183 ms |
| nosso, tema Material | 183 ms (era 417) | 450 ms |
| o mesmo mockup em VCL (Delphi 7, controles nativos) | 50 ms | 217 ms |

- O Outlook marca a linha escolhida logo e só depois carrega a prévia. Nós mostrávamos tudo junto; agora o host
  manda cada área para a tela assim que ela fica pronta, na ordem dada pela aplicação (item escolhido, item
  anterior, detalhe), e a primeira mudança caiu para 50 ms no 9x. No Material ela varia de 83 a 250 ms: o item é
  mais caro de pintar e, quando a lista rola para mostrá-lo, a lista inteira é redesenhada antes.
- No tema 9x terminamos em menos da metade do tempo; no Material, empatamos no fim e perdemos no começo.
- Layout: o Outlook usa linhas de 17 px (14 emails visíveis em 1/3 da altura), com árvore de pastas de 200 px e
  prévia embaixo; o nosso usa itens de três linhas (75 px no 9x, 8 conversas na altura toda) e o detalhe ao lado.
- No Windows 95 não há Segoe UI nem Roboto: o tema Material caiu numa fonte com serifa, e o negrito do tema 9x
  saiu com espaçamento largo. A escolha de fonte por tema precisa de uma lista de alternativas por sistema.
- O mockup nativo (`comparacaocl\EmailVcl.dpr`, compilado por `compilar.sh` com o dcc32 do Delphi 7, sem instalar
  o Delphi) usa botões, caixa de edição, caixa de lista desenhada pelo dono e painéis numa área de rolagem. A lista
  responde em 50 ms, como a do Outlook, porque o controle nativo pinta a seleção antes de o programa montar o
  detalhe; o detalhe leva 217 ms na mediana e de 317 a 417 ms na conversa de três mensagens. O nosso tema 9x leva
  183 ms para tudo. O executável da VCL tem 413 KB; o nosso, 99 KB.
- A seleção pelo teclado (setas) entrou nesta rodada: redesenha os dois itens e o pane do detalhe.

![Tema 9x no Windows 95 real](docs/email-w95-real-9x.png)
![Tema Material no Windows 95 real](docs/email-w95-real-material.png)

## Material para desktop compilado (2026-12-03)

`material.exe` é o mockup de `poc\material-desktop\index.html` portado para este motor: a mesma tela (moldura
nossa, barra de menu, rail, correio, mostruário de controles), desenhada no `Canvas` e compilada para o mesmo alvo
do `email.exe` (Win32 com API de 95, i586, sem `std`). O executável tem 160 KB: eram 111 KB antes do scaffold e
124 KB antes do pintor do WinUI 3 (os dois abaixo).

![Lite, correio](docs/material-lite-correio.png)
![Lite, ajustes](docs/material-lite-ajustes.png)
![Material 3 de referência, controles](docs/material-m3-controles.png)
![Lite superdenso, escuro, verde sem o cálculo de cor, barra unificada com menus e rail expandido (o fim do /test)](docs/material-denso-escuro.png)

- **Ajustes** (o item do rail que já existia, e Exibir > Ajustes): esquema claro ou escuro, estilo (Material 3 de
  referência, Lite, Lite superdenso), cor do tema entre seis cores de teste, cálculo de cor do Material ligado ou
  não, cantos suaves ou em baixa resolução, e a janela (barra de título, menus na janela e detalhe em card ou
  não, abaixo).
- **Cores:** o cálculo de cor (HCT) usa ponto flutuante e funções transcendentes, que o alvo não tem. Os esquemas
  das cores de teste são calculados pelo próprio código do mockup e gravados como constantes:
  `node poc/material-desktop/gerar-cores.mjs` gera `src/lite_colors.rs`. Uma cor livre no executável pede o
  cálculo em aritmética inteira, que não foi feito.
- **Arquivos:** `src/lite.rs` (estilos, componentes, telas e entrada), `src/layout.rs` (o motor do scaffold),
  `src/lite_icons.rs` (os 34 ícones do mockup como traços, anéis e pontos), `src/winui.rs` (o pintor do WinUI 3) e
  `src/material.rs` (o executável).
- **Entrada:** como no mockup, a pintura anota as regiões de clique. Passar o mouse repinta só a região que
  perdeu e a que ganhou o destaque; um clique repinta a janela, menos nos controles que só mudam a si mesmos. Por
  isso o host agora pinta na hora a resposta de janela inteira, em vez de esperar o `WM_PAINT`.
- **Fontes:** o host passou a pedir a família sem serifa quando a fonte não existe (no Windows 95 de verdade o
  texto saía com serifa).
- **O que o mockup tem e aqui não há:** digitar nos campos, o painel do canto ampliado e a sombra borrada (a do
  Material 3 de referência é aproximada por faixas escurecidas).

Conferido sem abrir janela: `material.exe /shot` grava as telas nos três estilos e nos modos do scaffold, e
`material.exe /test` roda o laço de mensagens com a janela fora da tela (mouse pelas telas, cliques, roda, menus,
ajustes e, no fim, a troca para a barra unificada pelo menu Exibir, com o mouse pela faixa e pelos botões da janela)
e compara o que as repinturas parciais deixaram com a janela pintada inteira: 0 pixels diferentes nos cinco pontos
conferidos, e numa sexta rodada com os controles do WinUI 3 (abaixo).

### Montada pelo scaffold (2026-12-04)

A tela do `material.exe` passou a sair do motor do scaffold de `docs\scaffold.md`, portado de
`poc\scaffold\scaffold.js` para `src/layout.rs`. O motor recebe os panes, as appbars, o rail e a barra de título e
devolve os retângulos; o `lite.rs` só declara a tela e desenha o que volta. O que mudou na tela:

- **Barra de título:** separada (o padrão no Windows), unificada ou reservada, e a barra de menus na janela ou não,
  em Ajustes > Janela (a unificada também em Exibir). A moldura não muda com os menus: mesmo fundo, nenhuma
  divisória. Os botões da janela têm a altura da primeira faixa até 48, encostados no topo, e a largura escala junto
  (46 × altura / 32). Na unificada, a parte vazia da primeira linha arrasta a janela.
- **Rail:** na cor do fundo da janela, começando na primeira linha de appbar (R3). O pane da lista, transparente,
  recua S por baixo dele (P7). Abaixo de 620 de largura, o rail vira modal e o toggle vai para o começo da primeira
  appbar (R1).
- **Correio:** a lista (transparente, com a busca na appbar) e o detalhe, em card (o padrão) ou sem. No card, as
  mensagens se separam por uma divisória; sem card, cada uma é um cartão, e o detalhe recua S por ser do mesmo
  fundo que a lista (P6). Na unificada, o card passa por trás dos botões da janela e a appbar dele recua (C8, A4).
  Em tela pequena aparece um pane por vez, e o detalhe ganha o botão de voltar.
- **Controles e ajustes:** um pane com a appbar do título; os painéis vão no corpo.
- **Medidas:** o S é a margem do estilo (24 no Material 3 de referência, 16 no Lite, 12 no superdenso). A appbar
  padrão tem a altura do botão mais 16, e a da busca, a altura da busca mais o padding do estilo; a linha fica com a
  mais alta (A9). A barra de título da moldura passou de 30 para 32.
- Só a moldura do Windows, que tem o alinhamento do Linux. A do macOS (semáforo centrado, barra lateral com o toggle
  na faixa dela) continua só no motor em JS.

![Barra unificada sem menus: o card passa por trás dos botões da janela](docs/material-unificada.png)
![Barra reservada, detalhe sem card](docs/material-reservada-sem-card.png)
![Tela pequena: a lista com o toggle na appbar, e o detalhe com o voltar](docs/material-pequena.png)

### Desenhados pelo Windows: o WinUI 3 (2026-12-04)

Em Ajustes > Estilo dos controles, "Desenhados pelo Windows (WinUI 3)" liga o modo host de `docs\temas.md` §6.1
no Windows 11. Os controles comuns são desenhados pelo WinUI 3 fora da tela, e nós copiamos a imagem. O layout, o
texto, o foco, a entrada e as regiões de clique continuam nossos. Sem o WinUI, a chave não liga e avisa.

- **Quem vira o quê:**

  | nosso | do WinUI |
  |---|---|
  | botão preenchido | botão de destaque (`AccentButtonStyle`) |
  | botão tonal ou contornado | botão padrão |
  | botão de texto | botão sem fundo (o do sistema aparece com o mouse em cima) |
  | checkbox, radio, switch, slider | os do Fluent |
  | campo | `TextBox` |
  | campo com lista | `ComboBox` |
  | chip | `ToggleButton` |

  Botões de ícone, segmentado, abas, lista e rail continuam desenhados por nós.
- **Medidas:**
  - Botões, campos e chips saem na nossa altura e são esticados pela coluna do meio.
  - Checkbox, radio, switch e slider saem na escala do nosso checkbox (o `RenderTargetBitmap` desenha os vetores no
    tamanho pedido) e são recortados ao que tem desenho.
- **Texto:** é nosso, nas cores de texto do tema do sistema, lidas do próprio WinUI (`TextFillColorPrimaryBrush`
  e as outras).
  - O rótulo do campo não tem lugar no `TextBox`. Vira o texto de exemplo quando o campo está vazio.
- **Cores:** a de destaque é a do sistema, e o claro ou escuro segue o nosso esquema. A cor do tema escolhida em
  Ajustes não chega ao WinUI.
- **Como funciona:** `src/winui.rs` faz tudo sem o bootstrapper do Windows App SDK e sem `std`. Carrega as funções
  em tempo de execução: as que o exe importa a mais (`LoadLibraryA`, `CreateThread`, `MsgWaitForMultipleObjects`...)
  existem desde o 95, mas não rodei no 9x desta vez.
  1. A dependência dinâmica do Windows 11 (`TryCreatePackageDependency` e `AddPackageDependency`, no `kernelbase`)
     põe o runtime 1.8 x86 no grafo de pacotes do processo. A partir daí, as classes do WinUI se ativam normalmente.
  2. Uma thread própria sobe a fila de despacho, uma `Application` nossa e uma XAML island (`DesktopWindowXamlSource`)
     numa janela fora da tela.
     - A `Application` agrega a do WinUI para responder `IXamlMetadataProvider` com o provedor dos controles, como
       faz a classe que o compilador de XAML gera. Sem isso, o `XamlControlsResources` (os estilos Fluent) falha.
  3. A cada pedido, a thread faz quatro coisas:
     - carrega o XAML dos 53 controles (`XamlReader.Load`);
     - espera 400 ms pelas animações de entrada (o tique, a alça do switch);
     - põe cada controle no estado pedido (`VisualStateManager.GoToState`) e espera 150 ms pelas transições de cor;
     - tira as imagens (`RenderTargetBitmap`), pedidas todas juntas.

  As interfaces são chamadas pela vtable. Os IIDs e a ordem dos métodos foram tirados dos `.winmd` do próprio
  pacote do runtime.
- **Quando:** a thread sobe no primeiro uso. As imagens são refeitas quando o estilo ou o esquema mudam e ficam
  guardadas.

Medido neste Windows 11 (`material.exe /native`, que grava `N-<n>.BMP` e `NATIVE.TXT`):

| | |
|---|---|
| subir o XAML (dependência, `Application`, island) | 47 a 62 ms |
| desenhar os 53 controles | 610 a 780 ms, dos quais 550 são as esperas pelas animações |
| memória do processo antes (conjunto de trabalho / privada) | 10 MB / 4 MB |
| depois do primeiro conjunto de imagens | 91 MB / 82 MB |
| depois de cinco conjuntos (estilos e esquemas) | 99 MB / 90 MB |
| executável | 124 KB → 160 KB |

- **Memória:** era o custo que `docs\temas.md` deixava em aberto. Carregar o WinUI no processo põe uns 80 MB, e
  eles ficam.
- **Teste:** o `/test` ganhou uma rodada com o modo ligado (mouse e cliques pela tela de controles, o slider
  arrastado), com 0 pixel diferente entre as repinturas parciais e a janela inteira. Com o modo desligado, a imagem
  do fim do teste continua igual à de antes.
- **Não conferido:** o Windows 10 e um Windows 11 sem o runtime (nesses, a chave não liga), DPI acima de 100%, alto
  contraste e o 9x com este executável.

![WinUI 3, claro](docs/material-winui-claro.png)
![WinUI 3, escuro](docs/material-winui-escuro.png)

### No Pentium 100 simulado (2026-12-03)

Medido antes do scaffold, com a tela antiga.

`material.exe /time ESTILO PARTE` no Windows embutido do Rust-DOS, janela de 1040×720, em milhões de instruções
(resolução de 1 milhão) e convertido a 25 milhões por segundo. São três partes porque o Rust-DOS derruba o
programa que passa de uns 55 milhões de instruções sem voltar ao laço de mensagens.

| | Material 3 | Lite | Lite superdenso |
|---|---|---|---|
| abrir e pintar o correio | 10 M, 400 ms | 9 M, 360 ms | 9 M, 360 ms |
| pintar o correio de novo (janela inteira) | 5 M, 200 ms | 5 M, 200 ms | 4 M, 160 ms |
| um passo do mouse entre dois emails (de 20) | 0,95 M, 38 ms | 0,85 M, 34 ms | 0,75 M, 30 ms |
| trocar de email pelo teclado (de 4) | 3 M, 120 ms | 2,75 M, 110 ms | 2,5 M, 100 ms |
| rolar o detalhe um dente (de 4) | 3,75 M, 150 ms | 4 M, 160 ms | não rola: cabe |
| controles pela primeira vez / de novo | 7 M / 6 M, 280 / 240 ms | 6 M / 6 M, 240 ms | 6 M / 5 M, 240 / 200 ms |
| ajustes pela primeira vez | 4 M, 160 ms | 5 M, 200 ms | 3 M, 120 ms |
| trocar o esquema em ajustes (de 2) | 4 M, 160 ms | 3,5 M, 140 ms | 3,5 M, 140 ms |
| um passo do mouse entre duas opções (de 20) | 0,05 M, 2 ms | 0,15 M, 6 ms | 0,05 M, 2 ms |

- Os três estilos custam quase o mesmo: o que pesa é texto e preenchimento, não o canto. A sombra do Material 3
  de referência e os cantos cheios somam uns 10%.
- A rolagem do detalhe redesenha a área de conteúdo inteira (o `email.exe` desloca o que já está desenhado e só
  pinta a faixa nova): é o item mais lento e o mais fácil de melhorar.
- Passar o mouse num cartão de email custa 34 ms e numa opção 6 ms: o cartão tem avatar, ícone e quatro linhas de
  texto. Todo passo percorre a tela inteira para achar o que cai na área repintada.

No Windows 95 de verdade (Rust-DOS, 25 mil ciclos, 1024×768), estilo Lite, trocar de email pelo teclado, medido
pela tela com `comparacao\medir.py` (mediana de 6): primeira mudança em 83 ms, pronto em 317 ms. Na mesma medida o
`email.exe` no tema Material deu 183 e 450 ms, o Outlook Express 4 deu 50 e 417 ms e o mockup em VCL 50 e 217 ms.
O texto saiu sem serifa (Arial), o que confirma a correção da fonte de reserva.

![Lite no Windows 95 de verdade](docs/material-w95-real-lite.png)

As ressalvas são as das medidas anteriores: o relógio é contado em instruções, as cópias em bloco são
subcontadas, e a resolução da medida pela tela é de 34 ms. Não medido: hardware real, e o Material 3 e o
superdenso no Windows 95 de verdade.

    material.exe [m3|lite|denso] [escuro] [/drag]
