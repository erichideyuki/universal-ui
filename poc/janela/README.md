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

| aqui | de onde (em `universal-box`) | o que mudou |
|---|---|---|
| `src/visual.rs` | `personality/win16/src/user/visual.rs` | os visuais 3.11, 9x e 10/11 de botão, caixa de seleção, botão de opção, grupo, campo e seta da caixa de combinação. Porte direto: o desenho vai para o `Canvas`, e as cores do sistema ficam num `Theme` em vez de no estado do Windows convidado. Entrou o estado "mouse em cima" no botão do 10/11 |
| `src/frame.rs`, moldura do 3.11 | `personality/win16/src/user/frame.rs` | porte da borda, do título, da caixa do menu de sistema e dos botões de minimizar e maximizar. A barra de menus e o menu de sistema (`menutrack.rs`) não vieram ainda |
| `src/frame.rs`, onde o mouse está | `hit_test` de `drivers/host/windows/client/src/main.rs` | bordas e cantos de redimensionar, título, botões |
| `src/win32.rs`, fontes | `font_data` de `drivers/host/windows/client/src/main.rs` | o GDI desenha cada caractere num bitmap em memória e fica a cobertura de cada pixel; quem desenha o texto depois é o `Canvas`. Só a cobertura em tons de cinza (lá há também a de subpixel) |

Novo aqui: as molduras do 9x e do 10/11 (no box quem as desenha é o host), o `Canvas`, o contrato `App`/`Host`
(`src/app.rs`), o host do Windows com API de 95 (`src/win32.rs`) e a tela de exemplo (`src/demo.rs`).

O código do box é MPL-2.0, como o do Universal UI (2026-12-05), e o do cliente do Linux (X11, `drivers/host/linux/client`)
não veio ainda.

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
- O mockup nativo (`comparacao\vcl\EmailVcl.dpr`, compilado por `compilar.sh` com o dcc32 do Delphi 7, sem instalar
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

## Configurador do UniversalBox (2026-12-09)

`configurator.exe` (`src/configurator.rs`, `src/configurator_main.rs` e `src/os_icon.rs`, uns 150 KB de fonte) é o
primeiro consumidor do universal-ui (`AGENTS.md`) feito neste motor. É a versão desktop do protótipo HTML atual do
`universal-box` (`docs\configurador\prototipo\index.html`: host "Windows 11", estilo "Nativo do host" mapeado para o
estilo Lite, claro e escuro) e da spec `docs\configurador\README.md` (§3 a §6, as decisões marcadas [D] de
2026-12-09). Mesmo alvo dos outros executáveis daqui: Win32 com API de 95, i586, sem `std`.

```
bash build.sh
configurator.exe [m3|lite|denso] [escuro] [unificada] [nativo[:classico]] [/drag]   # abre a janela
configurator.exe /shot                                          # sem janela: CFG-<n>.BMP e CFG.TXT (tempos)
configurator.exe /shot N                                        # só a tela N, sem os tempos (para o 9x do Rust-DOS)
configurator.exe /test [nativo[:classico]]                      # laço de mensagens fora da tela: CFG-T.TXT e CFG-T<n>.BMP
configurator.exe /probe                                         # sem janela: o que o WinUI pinta para o menu (CFG-P.TXT)
```

`nativo` troca só o desenho da lista suspensa e dos menus pelo do host (seção "Componentes: lista suspensa e menu"
abaixo); o resto do configurador segue com o desenho do Lite. `nativo:classico` força o visual clássico.

![Boxes, todas as pastas de trabalho, claro](docs/configurador-boxes.png)
![Boxes, escuro](docs/configurador-boxes-escuro.png)
![Boxes, a pasta "Boxes do projeto": a barra com "Demais boxes"](docs/configurador-boxes-pasta.png)
![O menu "···" da barra de uso](docs/configurador-menu-barra.png)
![O menu "···" de uma linha](docs/configurador-menu-linha.png)
![A página da box office-97](docs/configurador-box.png)
![O menu "···" do título da box](docs/configurador-box-menu.png)
![Apps mapeados](docs/configurador-apps.png)
![Apps mapeados, sem nenhum](docs/configurador-apps-vazio.png)
![Permissões](docs/configurador-permissoes.png)
![Espaço da w311](docs/configurador-espaco.png)
![Layers da w311 (pasta adotada)](docs/configurador-layers.png)
![Avançado: o Boxfile](docs/configurador-avancado.png)
![Aparência da box w311: o expansor "Molduras e controles" aberto e uma lista aberta](docs/configurador-aparencia-box.png)
![Aparência de todas as boxes](docs/configurador-aparencia-geral.png)
![Aparência de uma box macOS: "Não se aplica"](docs/configurador-aparencia-mac.png)
![Aparência da jogos-98, que tem 256 cores nos dados](docs/configurador-aparencia-256.png)
![Aparência da office-97 em 16 cores: a pré-visualização reduzida à paleta de 16 cores](docs/configurador-aparencia-16-cores.png)
![Configurações](docs/configurador-configuracoes.png)
![Pastas de trabalho](docs/configurador-pastas.png)
![Material 3 de referência](docs/configurador-m3.png)
![Lite superdenso](docs/configurador-denso.png)
![Janela estreita: o rail como modal](docs/configurador-estreita.png)
![Barra de título unificada, escuro](docs/configurador-escuro-unificada.png)

As telas:

- **Boxes** (modelo de armazenamento):
  - a barra da pasta de trabalho (ícone, lista suspensa com "Todas as pastas de trabalho" e uma entrada por pasta,
    e à direita "X de Y livres" ou "N boxes");
  - o uso do disco: o caminho (ou "3 pastas de trabalho em 2 unidades"), a barra segmentada com a legenda e o menu
    "···". Numa pasta: Boxes, Layers (só no armazém), "Demais boxes", Outros arquivos e Livre; em "Todas": Boxes e
    Layers, a linha "Livre: ..." e os três números (Total no disco, Economia do compartilhamento, Recuperável);
  - o cabeçalho "Itens N" com a ordem (Espaço em disco, Nome, Último uso) e uma linha por box: avatar, nome,
    detalhes com ícones (plataforma, layers compartilhados, último uso, a pasta só em "Todas"), o tamanho exclusivo
    com "+X compart." embaixo e o menu "···". Clicar na linha abre a box;
  - sem lixeira, sem caches do agente, sem selo na linha, sem seleção em lote.
- **Box:** o cabeçalho (avatar de 60 px, plataforma e estado, pasta e unidade, tamanhos) e um cartão agrupado com as
  seis seções (Apps mapeados, Permissões, Espaço, Layers, Aparência, Avançado), cada uma com ícone, subtítulo, valor
  curto e seta. O título é o caminho "Boxes › box" (a seta é desenhada) com o "···" no fim da linha. Cada seção abre
  uma página com o caminho "box › seção": a lista de apps (e "Adicionar" no fim do título), as permissões só de
  leitura, o espaço (três números e o que a box gravou, por pasta), os layers, o Boxfile com os três botões, e a
  aparência.
- **Aparência** (de uma box, de uma plataforma ou de todas as boxes): a cascata Geral → plataforma → box. No alto, um
  painel de 220 px com a janela de exemplo no meio, desenhada pelas molduras e pelos botões de época da POC
  (`frame.rs`, `visual.rs`); a quantidade de cores é aplicada de verdade aos pixels dela (as 16 cores padrão do Windows,
  ou o cubo de 6 níveis por canal no lugar das 256). Embaixo dela, o texto do nível e o "Herdar tudo". Depois, o
  cartão com Tema, Escala e o expansor "Molduras e controles", o grupo "Texto e cores" e o grupo "Configurações
  relacionadas" com o expansor "Onde fica gravado" (o TOML do nível). Cada item tem "Herdar (valor efetivo)" como
  primeira opção, a origem do valor ("Herdado de ..." ou "Mudado nesta box · Voltar a herdar"), a marca na margem
  quando o valor é daqui e "Não se aplica" nas plataformas Linux e macOS. Cada mudança vale na hora: não há rascunho,
  contagem de mudanças nem Descartar e Aplicar.
- **Configurações:** um cartão com Aparência (todas as boxes) e Pastas de trabalho, e o grupo "Plataformas"
  (Windows 3.11, Windows 98, macOS, Linux) com o resumo de cada uma. A página das pastas lista cada uma com caminho,
  quantidade de boxes e tamanho, "padrão" no armazém, "Remover" desativado nas outras e "Acrescentar uma pasta de
  trabalho..." desativado.

Nada é gravado. Os botões que o protótipo mostra esmaecidos (Criar box, Adicionar, Remover, Exportar, Duplicar, Mover
para, Limpar o que a box gravou, Tornar próprio, Acrescentar uma pasta) são desenhados esmaecidos e não fazem nada;
"Mostrar no Explorer", "Mostrar a pasta no Explorer" e "Recolher layers sem uso" só fecham o menu, e "Abrir no
editor", "Mostrar o log" e "Mostrar no Explorer" (Avançado) não fazem nada. O nome do gerenciador de arquivos vem de
uma constante só (`FILE_MANAGER`).

### O que veio de onde

- **Telas, textos, dados e números:** o protótipo HTML (as tabelas `VOLUMES`, `PASTAS`, `ARMAZEM`, `BOXES`, `PLATS`,
  `CONF`, `AJUSTES` e as funções `barraDeUso`, `itemBox`, `menuDaBox`, `telaBox`, `paginaDaBox`, `paginaAparencia` e
  `telaConfig`) e a spec do configurador. Os cartões preenchidos usam o texto a 5 % sobre a página, 9 % no hover e
  11 % na divisória recuada (`--cartao`, `--cartao-hover`, `--divisor`, `.wlista`), o painel de 220 px (`.palco-prev`)
  e o avatar de 60 px (`.cabbox`); a altura mínima da linha é `k.btn + 2 * k.pad + 2` (66 no Lite, o `min-height`
  do protótipo) e a divisória começa em `k.pad + k.icon + k.gap` (52 no protótipo, 48 no Lite). Onde o protótipo não
  tem número, foi usado o token do Lite (os raios, as alturas, as fontes).
- **`os_icon.rs` (o avatar):** as tabelas `SO` e a função `avatar` do protótipo, com as coordenadas e as cores
  copiadas como estão (`win`, `linux`, `mac`, `outro`; a `winJanela`, de molho no protótipo, não foi portada). O
  desenho é nosso, pela decisão [D] de 2026-12-09 (spec do configurador, §4; pesquisa em
  `universal-box\docs\projeto\fontes-publicas.md`): lembra o sistema sem ser o logotipo de ninguém. Sem bitmap, ícone
  ou fonte de outro fabricante. Só pinta no `Canvas` (elipses do pinguim por `Canvas::shape`, as placas por
  `polygon16`, o X por `line16`, as etiquetas por `round`), sem estado e sem dados da aplicação; só `draw` é público.
  Os selos de bits e de versão só aparecem fora do tamanho pequeno, e cada um só quando o valor existe.
- **Os ícones pequenos** (pasta, disco, relógio, janela, app, escudo, pincel, código, tema, escala, botão, fonte,
  cores, arquivo, "todas", seta para a direita e para cima, diagnóstico): a tabela `ICO` do protótipo, em
  `lite_icons.rs` no mesmo formato dos outros. A grade de 20 passou para a caixa de 18 por (v - 10) × 1,8, arredondado
  (a precisão é de meia unidade); curvas e arcos viraram segmentos curtos e o meio disco do tema é hachurado. Os que
  já existiam (grade, espaço, layers, engrenagem, seta para baixo) foram reaproveitados. Nenhum glifo de fonte de
  ícones do host nem de conjunto de terceiros. O "···" é o texto de três pontos médios (U+00B7), como no protótipo.
- **As cores das barras e das etiquetas** (`--compartilhado`, `--vizinhas`, `--outros`, as etiquetas `sis` e `nosso`,
  os selos de estado) são as do protótipo, claras e escuras; o segmento "Boxes" usa o destaque do esquema (no
  protótipo, `--exclusivo` é o `--acento`). Os textos em caixa alta do protótipo (`text-transform: uppercase`) são
  convertidos ao desenhar.
- **A janela de exemplo da pré-visualização** é o código da rodada anterior (`frame.rs`, `visual.rs`), sem número
  novo de época.

### O que mudou nos arquivos compartilhados

- `lite_icons.rs`: 18 ícones novos no fim (os quatro da rodada anterior, espaço, layers, em execução e avisos,
  continuam).
- `lib.rs`: o registro do módulo `os_icon`.
- `app.rs` e `win32.rs`: saíram `Key::Back`, `Key::Char`, o `WM_CHAR` e o `type_text` do roteiro, que a busca usava
  e ficaram sem consumidor (decisão do Eric, 2026-12-09). Ficam `Enter` e `Escape`, que os menus usam. Nada mudou em
  `lite.rs` nem `frame.rs` nesta rodada (seguem os tokens `pub(crate)` e o tamanho da moldura vindo do layout, da
  rodada anterior).
- (2026-12-10) `lite.rs`: saíram os tokens (`tokens.rs`), as funções geométricas (`paint.rs`) e o `Skin` com o
  `build_skin` (`theme_host.rs`); ele os importa de volta, sem mudar comportamento (o `material.exe` e o `email.exe`
  saem idênticos). `canvas.rs`: `image9`. `lib.rs`: os módulos novos. `app.rs`, `win32.rs`, `winui.rs` e `visual.rs`
  não mudaram.
- `configurator_main.rs`: `/shot N` grava só a tela N e pula a medição de tempo, para caber no 9x do Rust-DOS (abaixo).
  No Git Bash, rodar com `MSYS_NO_PATHCONV=1`, senão o `/shot` vira um caminho e o número se perde.

### Dívidas e escolhas

- **Os componentes ainda vivem dentro do `configurator.rs`**, num bloco marcado ("components: to be moved"), cada um
  com o pacote de `docs\packages.md` §3 para onde iria: cartão agrupado, divisória, linha e cabeçalho do expansor →
  `uui-surfaces`; trilha de navegação → `uui-navigation`; botões → `uui-actions`; a barra de uso segmentada com a
  legenda → `uui-controls`, um componente novo que a tabela daquela seção não tem. (A lista suspensa e o menu já saíram
  dele em 2026-12-10: `components/`, seção abaixo.) O bloco não lê o estado da tela, os dados de uma box nem as tabelas (conferido
  por busca): recebe retângulo, `St` (agora com `disabled`), rótulo e tokens. As telas (boxes, box, subpáginas,
  configurações) são código da aplicação. Os crates do motor (`uui-core` e os outros) ainda não existem, então nada
  foi movido.
- **O menu do `configurator.rs`** tem separador, item desativado, legenda sem clique e texto secundário; as setas e o
  Enter pulam o que não se escolhe (uma implementação só, `Menu::step`, em `components/menu.rs`). O `lite.rs` continua
  com o `Popup` e o `Item` dele: as duas cópias divergem, e juntá-las é dívida.
- **Os ajudantes de pintura copiados do `lite.rs`** (`clip_begin` e `clip_end`, `caption`, `part`, `mouse`, `area_of`)
  também vivem em duplicata no `configurator.rs`, com adaptações; `fill`, `rr4`, `rr`, `rrs`, `shade` e `shadow` agora
  chamam `paint.rs`. Vão para o motor junto com os componentes.
- **O estado aberto ou fechado dos expansores** fica no `State` (um por id); o desenho só recebe o resultado.
- **Os números do cartão** (5 %, 9 %, 11 %, o recuo e o raio `Radii.card`) valem nos três estilos (M3, Lite e
  superdenso) e nos dois esquemas, por decisão desta rodada. O `Card` é calculado **uma vez por pintura**, e não uma vez
  só no `Extra` como o plano §9.2 dizia, porque depende do esquema (claro ou escuro). Os números das linhas (espaços,
  alturas, largura da lista, marca, avatar, ícones) são campos do `Card` derivados dos tokens; onde o protótipo tem
  número (`.wcard`, `.sel`, `.ibox`, `.aqui::before`) ele é o que o Lite dá, e o resto está marcado como escolha desta
  rodada.
- **Latin-1, escolha conservadora:** as fontes da POC são Latin-1 e o texto passa pelo `TextOutA` na página de
  código ANSI do host. Por isso o "›" do caminho é uma seta desenhada, e o "…" está escrito "...". Não foi medido que
  o host não os desenha. O "·" (U+00B7) é Latin-1 e fica.
- **A barra de título** (o caminho, "Criar box", "Adicionar", "···") é a appbar do pane declarada no scaffold, então
  com a barra unificada ela se afasta dos botões da janela. Não há segunda linha de appbar nem barra de estado (o
  protótipo não tem).
- **Origens sem fonte própria:** as 16 cores padrão do Windows (`VGA16`, usada por `quantize`) são **conhecimento prévio** (sem afirmação sobre hardware de vídeo).
  O cubo de 6 níveis por canal é algoritmo comum. As cores do sistema da janela de exemplo escura (`dark_colors`)
  saem do esquema escuro do Lite; a escolha de qual papel vai em qual índice é nossa desta rodada, assim como o
  tamanho dos textos e botões da janela de exemplo e a borda de 5 px de redimensionar. O vermelho do botão fechar é **conhecimento
  prévio** (o do Windows 11), copiado do `lite.rs`; os 38 % e 12 % do estado desativado e os 14, 10, 30 e 18 da
  lista suspensa também vêm do `lite.rs`.
- **Dívida dos componentes ao mudar para os `uui-*`:** os do bloco leem o hover e o apertado pelo pintor (`self.hit`) em
  vez de receber o `St` pronto. (O `Item` do menu já não carrega o `Act`: leva um `u32` opaco.)
- **Acoplamento:** a linha do cartão agrupado (`list_row`) conhece `Lead::Os`, então depende do `os_icon`; um lead
  desenhado por quem chama tiraria isso.
- **Aritmética:** os tamanhos são em kB, `u32`. O runtime da POC não tem divisão de 64 bits (`_aulldiv` para o
  programa), então `fmt` e a barra de uso só usam 32 bits.

O que o teste achou: a primeira versão do roteiro de `/test` clicava na entrada "Pastas de trabalho" e caía no destino
"Boxes" do rail, porque as duas regiões tinham o mesmo id. Os ids agora são faixas separadas.

### Conferido sem abrir janela

- `/shot` gravava 25 telas (hoje são 37: as 12 novas estão na seção "Componentes: lista suspensa e menu"), todas olhadas: boxes em "Todas" (claro e escuro); a pasta "Boxes do projeto" (com "Demais
  boxes"); o menu da barra de uso; o menu de uma linha; a página da office-97; o menu do título da box; apps
  mapeados da office-97 e da linux-test (vazio); permissões; espaço e layers da w311 (a mensagem de pasta adotada);
  avançado da office-97; aparência da w311 (expansor aberto, lista aberta), de todas as boxes, da utilitarios-mac
  ("Não se aplica"), da jogos-98 (256 cores, dos dados) e da office-97 em 16 cores; configurações; pastas de
  trabalho; Material 3; superdenso; janela estreita (e com o rail modal); barra unificada escura.
- `/test` roda 79 passos no laço de mensagens com a janela fora da tela (antes, ensaiados numa cópia da aplicação;
  cada passo diz onde clicar por um `Spot`, não por coordenadas): escolher a pasta "Boxes do projeto" na lista; abrir
  e fechar o menu da barra de uso e o de uma linha (com as setas); rolar a lista; abrir uma box pela linha; abrir e
  fechar o menu do título; abrir a Aparência; recolher e expandir "Molduras e controles"; mudar o Tema para Escuro
  ("Mudado nesta box"); "Herdar tudo" (volta "Herdado de ..."); voltar pelo caminho; Configurações → Pastas de
  trabalho; passa o mouse por cada um dos três botões do Avançado. O `CFG-T.TXT` diz, para cada texto esperado, se a
  pintura o mostra ou não (23 conferências, todas ok), e em 18 pontos as repinturas parciais deram 0 pixel diferente da janela pintada inteira e a janela deu 0 pixel
  diferente da cópia ensaiada.
- Pintar a janela inteira (1180 × 760) leva de 0,4 a 0,8 ms no PC.
- Depois de tirar as teclas da busca do host: as 25 telas do `/shot` saíram idênticas, byte a byte, às de antes, e o
  `/test` deu os mesmos 0 pixel e 23 conferências ok.
- **No Windows 98 SE embutido do Rust-DOS 1.9.5** (escondido, 2 milhões de instruções por ms, como as rodadas
  anteriores): `configurator.exe /shot 1` carrega e grava a tela de boxes certa, com as fontes de lá (mais pesadas que
  as do Windows 11). Nessa fonte o "···" sai como três traços. As outras telas e o `/test` não terminam lá: o Windows
  embutido derruba o programa que passa de uns 110 milhões de instruções sem voltar ao laço de mensagens, e para
  chegar à tela 6 ou à 12 o `/shot` refaz os passos das anteriores, e o `/test` manda os 79 passos de uma vez.

Não verificado:

- a janela na tela com mouse e teclado de verdade;
- no 9x, as telas além da primeira, o `/test` e o tempo num Pentium simulado;
- DPI acima de 100%.

Fica de fora em relação ao protótipo:

- a dica (`title=`) dos botões e itens desativados e dos segmentos da barra, e o texto longo de "Demais boxes";
- o espaçamento entre letras (`letter-spacing`) dos textos em caixa alta;
- o teclado além das setas, Enter e Esc nas listas, e da rolagem;
- o desenho do XP e do 7 (aparece o do 10/11) e o aviso que a rodada anterior dava sobre isso;
- a escala na pré-visualização e o zoom de 1,15 da janela de exemplo (ela fica em 300 × 124);
- o leiaute de telefone (Android) e os outros hosts (GNOME, macOS) do protótipo;
- as telas de layers, em execução, avisos e diagnóstico (os destinos do rail estão desativados);
- a acessibilidade.

## Componentes: lista suspensa e menu (2026-12-10)

A lista suspensa (`select`) e o menu (popup, menu "···") deixaram de ser desenho do configurador: são **componentes do
universal-ui**, e quem os desenha é o **tema**. O comportamento, a geometria e o texto ficam uma vez só nos componentes;
a aparência (superfície, item, separador, marca, moldura do campo, seta) é de um `PartPainter`, e o aplicativo só diz
qual tema usa. Como o motor (`docs\packages.md`) ainda não existe, tudo mora na POC, nos arquivos abaixo, já com o pacote
de destino:

| arquivo | o que é | vai para |
|---|---|---|
| `components/menu.rs` (~10 KB) | itens (rótulo, texto secundário, valor `u32` opaco, desativado, separador, legenda), a marca do teclado, a opção atual, teclado (setas pulam separador, legenda e desativado; Enter escolhe; Esc fecha), posição na janela, largura, ordem de desenho. Devolve os retângulos; quem chama os anota como regiões | `uui-overlays` |
| `components/select.rs` (~4 KB) | o campo fechado (moldura, valor cortado, seta), a variante sem borda (só a faixa e a seta) e o menu que ele abre com a opção atual marcada | `uui-inputs` |
| `theme.rs` (~6 KB) | a fronteira: `PartPainter` (`draw`, `label`, `text_color`, `metric`), `Part`, `State`, `Drawn`, `Label`, `Metric` | `uui-theme` |
| `theme_material.rs` (~7 KB) | o desenho Material, a partir dos tokens do estilo | `uui-theme-material` |
| `theme_host.rs` (~18 KB) | o tema do host: WinUI 3 pintado fora da tela. Também guarda `Skin` e `build_skin` (saíram do `lite.rs`, que os importa) | `uui-theme-host` |
| `theme_classic.rs` (~6 KB) | o visual clássico (9x) a partir das cores do sistema do host | `uui-theme-era` |
| `theme_choice.rs` (~2,5 KB) | `resolve(escolha, host, medidas)`: Material, ou host (WinUI e, se o host não pinta, o clássico). O único lugar com um "if" de tema | fachada / camada do aplicativo |
| `paint.rs` (~5,5 KB), `tokens.rs` (~3,5 KB) | os ajudantes de pintura (`rr`, `rrs`, `shadow`, ícone, texto) e os tokens (`Tokens`, `Radii`, `STYLES`, `mix`), movidos sem mudar valor | `uui-scene` / `uui-theme-material` |

Os componentes e os temas nunca importam o `configurator.rs` nem o `lite.rs`; as fontes e a posição do mouse vêm como
parâmetro. `Canvas::image9` (canvas.rs) é a imagem em nove fatias (o `image3` só estica na horizontal).

### Os três desenhos

- **Material** (`configurator.exe`, o padrão). Lite e superdenso reproduzem exatamente o popup que o configurador já tinha
  (as 25 telas antigas saem idênticas, byte a byte). O **M3 de referência** passa a usar os números do `u-menu` e do
  `u-select` de `D:\Projects\universal-material` (BSD-3-Clause, Google LLC; só números, nenhum código portado):
  `src/menu/menu.styles.scss` (superfície `surface-container`, canto extra-pequeno, padding vertical 8, largura de 112 a
  280, elevação 2), `src/menu/menu-item.styles.scss` (item de 40 na densidade compacta, padding horizontal 12, ícone de
  1,5 rem, espaço de 12) e `src/select/option.styles.scss` (opção escolhida: primário a 12 % e texto primário). O campo
  fechado é o que o configurador já tinha (contornado, do estilo em uso).
- **Host, WinUI 3** (`nativo`): a superfície e os itens são imagens que o WinUI 3 pinta fora da tela pelo mesmo caminho
  do `ComboBox` do correio (`Host::native`), cortadas em nove fatias; o texto é nosso. O campo fechado é o `ComboBox`.
  Uma chamada pede tudo de uma vez (as partes do menu entram no mesmo lote das do `Skin`).
- **Host, clássico** (`nativo`, quando o host não pinta o WinUI; `nativo:classico` força): as cores do sistema por índice
  (`Host::system_colors`), o relevo 9x do `visual.rs` (`bevel9x`, `field_frame`, `drop_button`), o destaque na cor de
  seleção. É o que o Windows 9x recebe. Altura do item, margens, a marca e o separador gravado são "escolha desta
  rodada". Os ramos do 10/11 do `visual.rs` não são chamados.

O `uxtheme` (XP, 7 e 10 de verdade) **não entrou nesta rodada**: fica de dívida para a rodada que tiver essas linhas na
matriz (`docs\temas.md` §6.1). Sem o runtime do WinUI, um Windows 11 cai no clássico: desvio temporário da decisão de
2026-12-03.

### A sonda do WinUI (`configurator.exe /probe`)

Sem janela: pede ao pintor do host cada elemento candidato e grava `CFG-P<n>.BMP` e `CFG-P.TXT`. Resultado no Windows 11
desta máquina (runtime Windows App 1.8): o `MenuFlyoutPresenter` sozinho sai **todo transparente** (o fundo dele é a brush
acrílica), então a superfície é um `Border` com a brush de borda e o raio do estilo do presenter
(`SurfaceStrokeColorFlyoutBrush`, `OverlayCornerRadius`) e fundo opaco `SolidBackgroundFillColorQuarternaryBrush` (o fundo
opaco é escolha nossa). O `MenuFlyoutItem` pinta nos estados `Normal` (transparente), `PointerOver` e `Pressed`
(véus de 3,5 % e 2,4 %); `Disabled` não muda a imagem (só o texto). O `ToggleMenuFlyoutItem` com `IsChecked` traz o
tique; o `MenuFlyoutSeparator` sai com 1 px; o `ComboBox` tem o estado desativado (`-`). O `GoToState` não recusou nenhum
estado. Os nomes de elemento, de estado e de brush e as medidas do item (margem 4,2,4,2; padding 11,8,11,9; coluna da
marca 28; presenter com padding 0,2,0,2 e borda 1) vêm dos arquivos públicos do repositório `microsoft-ui-xaml` (MIT),
registrados nas linhas de 2026-12-10 de `universal-box\docs\projeto\fontes-publicas.md` (as páginas do Learn do `MenuFlyoutPresenter` e do `MenuFlyoutItem` e os arquivos do `microsoft-ui-xaml`); as alturas e larguras das imagens são as que o host devolveu. Se a
sonda falhar, `HostTheme::try_new` devolve `None` e `resolve` monta o clássico.

### O que difere do `uui-theme` (para propor lá)

- `draw` recebe também `under` (a cor atrás da parte: a faixa da lista sem borda fica na página, não na superfície do
  popup), e as cores vêm com o tema (por construção), não numa tabela passada a `draw`.
- `metric(m, extent)` leva a altura da parte (o recuo do texto do campo depende dela). Variantes novas de `Metric`:
  `MenuItemHeight`, `MenuItemInset`, `MenuTextInset`, `MenuPadding`, `MenuSeparatorHeight`, `MenuCaptionHeight`,
  `MenuCheckColumn`, `MenuSecondaryGap`, `MenuMinWidth`, `MenuMaxWidth`, `PopupOverhang`, `FieldTextInset`, `FieldTrail`,
  `FieldArrowWidth`, `FieldArrowInset`.
- `label` devolve cor e relevo, sem peso; `text_color(papel, estado)` dá o texto secundário, a legenda e a cor da
  superfície (o `uui-theme` não tem a palavra). `content` e `preferred` não foram espelhados.
- `FieldFrame` pinta moldura **e miolo** aqui (no `uui-theme` só a borda). A faixa da lista sem borda é o `MenuItem` em
  `HOT`. `State::BORDERLESS` é um bit só da POC. Estados: a marca do teclado é `SELECTED` (mais `HOT` com o mouse em
  cima), a opção atual é `CHECKED` (desenha `MenuCheck`), `PUSHED` apertado, `FOCUSED` é o campo com o menu aberto.
- Largura do menu: a natural, no mínimo a do dono e a mínima que o aplicativo pediu; o `MenuMaxWidth` do tema limita a
  natural mas não corta abaixo da mínima do aplicativo (o menu "···" mantém os 300).

### Origens e escolhas

- Números do Material: os arquivos SCSS citados acima. Lite e superdenso: os tokens que já eram usados.
- O relevo 9x (claro em cima e à esquerda, escuro embaixo e à direita, a linha preta de fora) é o `bevel9x` do
  `visual.rs`: **conhecimento prévio**, já declarado. Os índices de cor (`GetSysColor`: COLOR_MENU 4, COLOR_MENUTEXT 7,
  COLOR_WINDOW 5, COLOR_WINDOWTEXT 8, COLOR_HIGHLIGHT 13, COLOR_HIGHLIGHTTEXT 14, COLOR_BTNFACE 15, COLOR_BTNSHADOW 16,
  COLOR_GRAYTEXT 17, COLOR_BTNTEXT 18, COLOR_BTNHIGHLIGHT 20) vêm da página pública "GetSysColor function" da Microsoft
  Learn (linha de 2026-12-10 do `fontes-publicas.md`). **Conhecimento prévio** no clássico, como o `bevel9x`: o separador
  gravado (linha de sombra sobre linha de luz), o desenho da marca e os números de `metric` (altura do item, margens,
  colunas, larguras); nada disso vem de contrato nem de teste. No `theme_host.rs`, os cortes das nove fatias (6 e 12), o
  espaço do texto secundário (12) e o `FieldTrail` (40) são escolha desta rodada, marcados no código.
- Nada de bitmap, ícone, fonte ou arquivo de tema de outro fabricante entra no repositório: o WinUI pinta na hora e nada
  é gravado. As imagens `docs/componentes-winui-*.png` são saída do nosso programa nesta máquina (como as
  `material-winui-*.png`); as `componentes-classico-*.png` são o nosso desenho com as cores do host. **O Eric pode pedir
  para tirar essas imagens.**

### Dívidas

- Com `nativo`, o texto do menu usa as fontes do Lite (a fonte pertence ao tema: `docs\temas.md` §3).
- O correio (`lite.rs`) mantém o `Popup` e o `Item` dele: a troca não era mecânica. Só o `Skin` e o `build_skin` foram
  para `theme_host.rs`; o `build_skin` não lê mais `STYLES` (recebe as medidas) e `lite.rs` passa `SkinMeasures`.
- `theme_material.rs` ainda depende de `Tokens` e `STYLES`, que seguem sendo os do Lite.
- O host WinUI não tem a sombra do flyout nem o acrílico.
- **Problema conhecido:** no tema clássico, a lista sem borda (a das pastas e a da ordem) mostra o botão da seta em relevo,
  o que destoa; falta decidir o desenho dela nessa época.
- O `uxtheme` (visuais reais do XP, 7 e 10) e o teclado além de setas, Enter e Esc.

### Conferido sem abrir janela (Windows 11 desta máquina)

- `/shot` grava 37 telas; as **25 antigas saem idênticas, byte a byte** (inclusive a 21, M3: ela não tem lista aberta). As
  12 novas são autocontidas, então `/shot N` roda só a tela N (e pula as 25 antigas): 26 e 27 Material claro (lista das
  pastas e menu de uma linha), 28 e 29 Material escuro, 30 M3 de referência (lista das pastas), 31 e 32 host WinUI
  (lista e menu), 33 e 34 host clássico, 35 e 36 o campo fechado da aparência no WinUI e no clássico (mouse em cima), 37
  WinUI escuro (lista). O `material.exe /shot` e o `email.exe /shot` também saem idênticos.
- `/test` roda os 79 passos de antes mais os do teclado nos menus (Down pula o separador e o item desativado, Enter
  escolhe, Esc fecha; na lista, Enter escolhe a opção seguinte), em `/test` (Material), `/test nativo` (WinUI) e
  `/test nativo:classico`: em cada um, 0 pixel de diferença nas repinturas parciais em todos os pontos e entre a janela e
  a cópia ensaiada, e todas as conferências de texto ok.
- Não verificado: o Windows 98 embutido do Rust-DOS (o planejador roda: o clássico é o que o 9x recebe), o XP, o 7 e o 10
  de verdade, a janela visível com o mouse.

![Material claro: a lista das pastas](docs/componentes-material-lista.png)
![Material claro: o menu de uma linha](docs/componentes-material-menu.png)
![Material escuro: o menu de uma linha](docs/componentes-material-escuro-menu.png)
![M3 de referência: a lista das pastas (números do u-menu)](docs/componentes-m3-lista.png)
![Host, WinUI 3: a lista das pastas](docs/componentes-winui-lista.png)
![Host, WinUI 3: o menu de uma linha](docs/componentes-winui-menu.png)
![Host, WinUI 3, escuro: a lista das pastas](docs/componentes-winui-escuro-lista.png)
![Host, WinUI 3: o campo fechado](docs/componentes-winui-campo.png)
![Host, clássico: a lista das pastas](docs/componentes-classico-lista.png)
![Host, clássico: o menu de uma linha](docs/componentes-classico-menu.png)
![Host, clássico: o campo fechado](docs/componentes-classico-campo.png)

