# Temas, moldura e o modo host

Spec da arquitetura que desenha o mesmo app no visual de cada plataforma. O arranjo da tela é o que o dev definiu
e não muda com a plataforma. Mockup em `poc\temas-desktop\` (canvas 2D; o servidor da configuração
`temas-desktop` do `.claude\launch.json` serve a pasta `poc`, e a página fica em `/temas-desktop/`).

Marcas: **[D]** diretiva do Eric; **[P]** proposta ainda não aprovada; **[mockup]** existe e foi visto no
mockup; **[de memória]** convenção de plataforma lembrada, não conferida em documentação.

## 1. A mudança de direção [D] (2026-12-03)

- O Material **não** fica mais com cara de Material em qualquer tema. Os componentes do Material se adaptam ao
  tema da plataforma: num tema de sistema, o botão "filled" é desenhado como o botão padrão daquele sistema, o
  chip como o botão de alternar, e assim por diante. Isso substitui o item "os botões Material são componentes à
  parte, iguais em todos os temas de sistema" e o "nas cores do Material, não na cor de janela do sistema".
- O Material 3 continua existindo como **um dos temas** (em dois níveis, Material e Material denso; o Lite saiu em 2026-12-22); nele, os componentes saem
  como Material.
- Os componentes do Material são escritos **sobre componentes comuns de desktop** (§3). É a camada comum que
  cada tema pinta.

### 1.1 O arranjo da tela é o que o dev definiu [D] (2026-12-03)

- O motor **não** troca o arranjo da tela por plataforma: não existe "layout de plataforma". O que se adapta à
  plataforma é o desenho (tema dos controles e moldura) e as convenções do host (§4), não onde as coisas ficam
  nem que componente aparece.
- Decidir o que um cartão vira no Windows não cabe à biblioteca. Quando um requisito pedir arranjo diferente por
  plataforma, entra um **mecanismo de substituição de recursos por destino** (target): o dev decide o que vira o
  quê e em qual situação. Ainda não desenhado.
- Por consequência, o app não tem comportamento diferente entre plataformas a menos que o dev queira.
- Histórico: na manhã de 2026-12-03 entrou "o layout do host tem de funcionar" (no Linux, o app se arrumaria como
  o desktop em uso; no macOS, com o layout do Mac), e o mockup chegou a ter seis layouts de plataforma. Depois de
  ver o resultado, o Eric descartou a ideia no mesmo dia, e os layouts saíram do mockup.

## 2. As escolhas [P]

| escolha | o que decide | valores |
|---|---|---|
| **host** | onde o app roda: o ambiente (claro ou escuro, destaque, contraste, movimento, escala, fonte) e as convenções que são do sistema (§4) | o sistema real; no mockup, simulado |
| **tema** (dos controles) | **como** os componentes comuns são desenhados: cores, formas, medidas, fontes, e a cor de fundo da janela | Material 3 (e denso), Windows 3.11, 9x, XP, 7, 10/11, macOS, GNOME (Adwaita), KDE (Breeze); ou "o do host" |
| **moldura** [D] | borda, barra de título e botões da janela (desenho **e** lado) | os mesmos temas; ou "a dos controles" (padrão), ou "a do host" |

- "Modo host" é o tema dos controles e a moldura vindos do host.
- Esquema (claro, escuro) e cor de destaque vêm do host por padrão e podem ser fixados pelo app. Os temas antigos
  do Windows não têm escuro; o caminho para eles é o alto contraste do host (não está no mockup).
- É a mesma separação que o UniversalBox fez entre moldura e controles (`18-visual-dos-controles.md` §1).

### 2.1 A moldura [D] (2026-12-03)

- **O estilo da moldura é configurável à parte do estilo dos controles** [D]. Por padrão segue o tema dos
  controles.
- **Os botões da janela são da moldura, não da tela do app nem do host** [D]: a moldura macOS põe o semáforo à
  esquerda também num host Windows. A moldura GNOME tem só o fechar; a do 3.11, o menu de controle à esquerda e
  minimizar e maximizar à direita; as outras, minimizar, maximizar e fechar à direita. A moldura Material tem a barra
  na cor do tema (`secondary-container`), cantos de 12 e três botões redondos à direita (2026-12-22, a partir de um print
  do Eric; as medidas são nossas).
- **A cor de fundo vem do tema dos controles** [P; é para onde o Eric se inclina]. O que na moldura é cor de fundo
  passa a ser o fundo dos controles: a borda grossa e os botões da moldura 9x (com o relevo recalculado a partir do
  fundo, como o Windows derivava as cores 3D da face), a barra de título do 11 e do GNOME. O que é cor própria da
  moldura fica: a barra azul do 9x, o degradê do XP, o vidro do 7, a barra do KDE. A moldura fica clara ou escura
  conforme esse fundo, para o título continuar legível.
- **Barra de título unificada** [D] (2026-12-03): os painéis do app vão até o topo da janela; a faixa de cima junta
  os botões da janela e as appbars de cada painel (a busca da lista, o assunto e os botões do detalhe), e o título
  da janela some; o botão da barra lateral segue o scaffold (`docs\scaffold.md` R1 e R2), como no macOS 27, onde ela quase nunca aparece. Desde
  2026-12-22, mescla em qualquer moldura do 10/11 para cima (e macOS, iOS, WinUI e Material), menos quando os botões da janela
  cairiam sobre um card; do 7 para baixo, nunca (`docs\scaffold.md` T3 e T4) [mockup: seletor "Barra de título"; `titleBand()` e
  `titleUnified()` em `app.js`].
- **Com os menus na janela, a moldura não muda em nada** [D] (2026-12-03): mesma faixa, mesma altura, mesmo fundo,
  os botões da janela no mesmo lugar e do mesmo tamanho, nenhuma divisória. A faixa passa a levar a barra de
  menus, depois dos botões da janela, e as appbars dos painéis (a busca, o assunto e os botões do detalhe) descem
  para a linha seguinte. O rail e a barra lateral começam abaixo da barra de menus, e o botão da barra lateral fica
  no fim da faixa dela, na linha das appbars (`docs\scaffold.md` R2 e R3; mudou em 2026-12-03, depois do modelo do
  scaffold: antes, a barra lateral subia até o topo e o botão ficava na faixa, antes dos menus). Antes, nesse caso, a faixa virava a barra de
  título separada, com outra altura, outro fundo, o semáforo menor e linhas embaixo; o Eric recusou.
- Na faixa unificada, a moldura só põe os botões, no lado dela, por cima; a tela abre espaço para eles: o semáforo
  fica centrado na faixa e empurra o que vem à esquerda (o botão da barra lateral, com o rail recolhido, passa para
  depois dele, e a busca depois do botão); os botões à direita (Windows, KDE, 9x) ficam no alto, na altura da barra
  de título da moldura, e o cabeçalho do detalhe recua para não ficar embaixo deles. A faixa tem a altura da barra
  de ferramentas do tema dos controles.
- **A barra de título separada do macOS** (quando o dev a escolhe) é a do sistema: no fundo da janela, sem linha
  embaixo, título centrado na janela, sem o ícone do app (o macOS só põe ícone de documento). A barra de menus que
  vier embaixo dela também não tem divisória nem fundo próprio.

## 3. Camadas [P]

```
app          o arranjo da tela (definido pelo dev), os dados, os comandos; usa os componentes do Material
             (API do Material: filled, tonal, outlined, text, chip, rail...)
   │
moldura      borda, barra de título, botões da janela (tema próprio; o fundo vem dos controles)
   │
comuns       os componentes de desktop, com comportamento, estado, teclado e acessibilidade (uma implementação)
   │
tema         pinta os componentes comuns: cores, formas, medidas, fontes, ícones da barra
   │
host         superfície, entrada, ambiente, convenções (§4) e as peças nativas do modo host (§6)
```

- **O app não sabe em que tema está.** No mockup, `app.js` não tem nenhum `if` de tema, e a tela (`tela.js`) não
  pinta nada sozinha, só chama o tema (`temas.js`).
- **Comportamento é um só.** Teclado, foco, acessibilidade e estado ficam nos componentes comuns; o tema não muda
  o que o componente faz, só o desenho (mesma regra do box, `18` §1).
- **Responsividade é do app:** a classe de largura do Material (compacta, média, expandida, grande) escolhe a
  forma (`aprendizados.md` §2).

### 3.1 Componentes comuns [P]

Moldura e barra de título, botões da janela, barra de menus, menu, barra de ferramentas e botão de barra,
botão (normal, padrão, sem borda), caixa de seleção, opção, interruptor, campo de texto e de busca, lista
suspensa, abas, controle segmentado, deslizante, progresso, linha de lista e cartão, cabeçalho de colunas, item
de barra lateral (em lista ou em rail), painel ou caixa de grupo, separador, barra de status, diálogo.

Cada tema implementa todos [mockup: `FLAT`, `CLASSIC` e os nove temas em `temas.js`]. Um tema que não tem o
desenho de um componente o desenha com o equivalente visual mais próximo, sem mudar o comportamento: o Windows
antigo não tem controle segmentado (botões de alternar juntos). O switch é um componente à parte da caixa de
seleção em todo tema [D] (2026-12-28). O visual decidido em conjunto para os botões, o switch, a navegação, os
chips, os cartões e o grid está em `docs\looks.md`, que vale no lugar das linhas abaixo onde diferirem.

### 3.2 Como cada tema desenha os componentes do Material [P, mockup]

O componente é sempre o mesmo, no mesmo lugar; muda só o desenho.

| Material | componente comum | Material | Windows antigo | Windows 10/11 | macOS | GNOME | KDE |
|---|---|---|---|---|---|---|---|
| botão filled | botão padrão | primária cheia | relevo com borda preta | botão padrão, com borda na cor de destaque | azul de destaque | "suggested", destaque | borda e fundo de destaque |
| tonal, outlined | botão | tonal, contornado | relevo | claro com borda | cinza chapado, sem sombra nem borda | cinza sem borda | claro com borda |
| text | botão sem borda | texto na primária | botão de barra | "sutil" | link | chapado | chapado |
| botão de ícone | botão de barra | ícone, fundo no hover | relevo fino no hover | fundo no hover | fundo no hover | chapado | borda de destaque no hover |
| FAB | botão padrão | FAB | botão padrão em relevo | botão de destaque | cápsula azul | botão "suggested" | botão de destaque |
| ações do diálogo | ação de diálogo | botões de texto (todas, inclusive a principal) | botão padrão e botão comum | botão de destaque e comum | cápsulas grandes: azul e cinza | "suggested" ou "destructive" e comum | botão de destaque e comum |
| rail | item vertical de barra lateral | bloco pintado no escolhido | escolhido em azul-marinho | o rail da Loja (§3.3) | fundo cinza no escolhido | fundo no escolhido | escolhido na cor de destaque |
| barra de busca | campo de busca | barra preenchida | campo afundado | campo com linha embaixo | pílula cinza | campo cinza | campo com borda |
| cartão | cartão | superfície | branco com relevo fino | caixa branca com borda fina | vista com borda fina, raio 12 | cartão do Adwaita | vista do Breeze |
| chip de filtro | botão de alternar | chip | botão afundado | alternar na cor de destaque | botão embutido | pílula | alternar |
| botão segmentado | segmentado | segmentado | botões juntos | segmentado | segmentado | botões ligados | botões juntos |
| switch | interruptor | switch | interruptor de cantos retos | interruptor | interruptor | interruptor | interruptor |
| abas | abas | abas com indicador | abas em relevo | abas com pílula | segmentado | alternador de vistas | abas |
| campo de texto | campo | rótulo dentro | rótulo acima | rótulo acima | rótulo acima | rótulo acima | rótulo acima |

Os dois-pontos depois do rótulo do campo são convenção do host (§4), não do tema. Nas ações do diálogo, a forma
e a ordem também são do host; o tema só diz como cada ação é desenhada. No Material, as ações saem como botões de
texto em qualquer forma de diálogo [mockup].

O tema macOS é o do macOS 27 (Golden Gate) [D] (2026-12-03). O Golden Gate mantém o Liquid Glass do 26 (Tahoe)
e desfaz parte dele [pesquisado em 2026-12-03: 9to5Mac e o blog do Michael Tsai, 2026-06-09; MacRumors; gamery.app]:

- a barra lateral vai até a borda da janela, sem o recuo e a sombra do painel flutuante do Tahoe e sem divisória;
  fica um pouco mais escura na janela ativa; os ícones dela voltam a ter cor (§3.3) [mockup]. (O mockup chegou a ter
  uma divisória: veio de um comentário sobre a barra de ferramentas, não de algo visto na barra lateral, e saiu.)
- o raio do canto é o mesmo em todas as janelas (no Tahoe mudava com a altura da barra de ferramentas);
- a barra de ferramentas é unificada com a barra de título, com os botões em grupos de vidro e um fundo
  semitransparente atrás deles (no motor, a barra unificada é escolha da moldura, §2.1);
- a transparência do vidro é ajustável pelo usuário, de "ultraclara" a "toda tingida", e o padrão é menos
  transparente que no Tahoe; as sombras dos botões de vidro ficaram bem mais leves.

**Medidas do tema macOS** [2026-12-03; em pontos]. A Apple não publica as alturas dos controles; as medidas abaixo
vêm de capturas do 26 e do 27 enviadas pelo Eric, medidas em pixels com o semáforo como régua, e de medições
publicadas por desenvolvedores (pull requests do Tauri e de apps em Electron, o bug 1992898 do Firefox, o fórum do
PureBasic). Onde as fontes discordam, vale a captura.

| peça | medida | de onde |
|---|---|---|
| semáforo | discos de 14, passo de 23 (eram 12 e 20 até o 15); cores medidas: vermelho #ff5a5f, amarelo #fcc800, verde #33c95a, com aro mais escuro | captura do 27 e medições do 26 |
| semáforo na faixa unificada | centrado a 26 da borda de cima e da esquerda, numa faixa de 52 | captura do 27 e medições do 26 |
| barra de título separada | 32 de altura; semáforo com margem igual em cima e à esquerda (9); título de 13 em semibold, centrado, sem ícone | medições do 26 |
| canto da janela | 16 (um blog diz 20 no 27; a captura dá 16) | captura do 27 |
| contorno da janela | linha de 1 escura (~20% de preto no claro); no escuro, mais um filete claro por dentro; sombra larga e macia | captura do 27 |
| botão de barra de ferramentas | vidro: círculo de 36 (ou cápsula, num grupo), quase branco, contorno fino, sombra bem leve | captura do 27 |
| botão comum ("regular") | 24 de altura, canto de 6, cinza chapado, texto de 13; o padrão na cor de destaque | captura do 26 |
| botão "small", "large" e "extra large" | 20 (escolha nossa), 28 e 36, estes dois em cápsula e com o mesmo texto de 13 (o engenheiro da Apple, no fórum de desenvolvedores, confirma a cápsula) | medições e fórum da Apple |
| campo de busca | cápsula de 28, fundo ~9% mais escuro que o de baixo; na faixa unificada, de vidro, com a altura dos botões (36) | captura do 26 |
| campo de texto | 24, canto de 6, branco com borda fina; anel de foco de 3,5 na cor de destaque a 50% | de memória [a conferir] |
| lista suspensa | o botão cinza com as setas duplas; o quadrado azul das versões anteriores saiu | de memória [a conferir] |
| barra lateral | itens de 32 com ícones de 18 a 20 em cor; seleção cinza bem sutil (~4% mais escura), canto de 8, recuada ~10 das bordas; rótulo do item escolhido em semibold | captura do 27; o tema usa itens de 28 e recuo de 8, escolha nossa |

O que o mockup ainda não tem: a translucidez e o tom do papel de parede no vidro (o vidro é cor opaca), a janela
inativa (semáforo cinza, barra lateral mais clara, ícones sem cor), e o fundo semitransparente atrás dos grupos da
faixa unificada. A leitura da escolha de transparência entra no modo host (§5), a conferir.

### 3.3 Fundo, navegação e conteúdo [D] (2026-12-03)

- **O conteúdo se destaca do fundo em todo tema.** Não precisa ser cartão em todo lugar, mas a lista e o
  detalhe não podem ficar na mesma cor e sem divisão do fundo da janela (era o caso do XP, 3.11, KDE e 11 antes
  da correção).
- **O rail fica na cor do fundo da janela**, não na cor de "vista" (branca em vários temas). Quem se destaca é o
  conteúdo, não a navegação.
- **Exceção: o tema com barra lateral própria** [D] (2026-12-03). O macOS desenha a barra lateral com cor própria,
  um pouco mais escura que o fundo, sem divisória. O rail é o mesmo componente, no mesmo lugar, desenhado dentro dela;
  a barra é desenho do tema (o gancho `sidePanel` no mockup), não arranjo. Histórico: no mesmo dia, o mockup teve o
  painel flutuante do Tahoe (recuado, com sombra); o Eric pediu o Golden Gate, que tirou o recuo e a sombra.

**10/11 é Win32 [D] (2026-12-22):** um tema só para o 10 e o 11, com a cara dos controles comuns do Win32. O WinUI 3 é um tema
à parte (`uui-theme-winui`), portado do repositório do fabricante (MIT), e o iOS também (`uui-theme-ios`), portado do
Cupertino do Flutter (BSD-3).

Como cada tema resolve [P, mockup]:

| tema | fundo e rail | conteúdo |
|---|---|---|
| Material | superfície de contêiner | cartões na superfície |
| 9x | cinza da janela | cartões brancos com relevo fino |
| 3.11 | branco (o fundo do 3.11 já é branco) | cartões brancos com **borda preta de 1 px**, como as caixas de lista da época; a seleção é o cartão em azul-marinho |
| XP | bege | cartões brancos com a borda azulada das caixas de lista |
| 7 | cinza claro | cartões brancos com borda fina |
| 10/11 | cinza da janela | caixas brancas com borda fina, como as listas do Win32 |
| WinUI | Mica (cinza claro ou escuro) | o "card" do WinUI: camada mais clara, borda fina, raio 8; a seleção leva a marca de destaque à esquerda |
| macOS | cinza da janela; o rail na barra lateral, um pouco mais escura, até a borda, sem divisória | a vista (branca ou quase preta) com borda fina, raio 12 |
| GNOME | o fundo da janela | os cartões do Adwaita (lista em caixa) |
| KDE | o fundo da janela | a vista do Breeze (branca ou quase preta) com moldura; seleção na cor de destaque |

Em aberto no 3.11: a outra saída seria um fundo cinza (a "área de trabalho do aplicativo" da época), mas isso
inventa uma cor que o tema não tem; a borda preta usa só o que o 3.11 já desenha.

O rail do 10/11 segue o da Loja e do Media Player: ícone centrado, rótulo pequeno embaixo, o escolhido com fundo
sutil, a marca de destaque à esquerda e o ícone na cor de destaque. O FAB, com o rail recolhido, é o botão padrão
só com o ícone.

## 4. Convenções do host [D] (2026-12-03) [mockup; convenções de memória]

O que não é arranjo da tela e é do sistema segue o host, **a menos que o dev sobrescreva**. O tema só desenha: o
tema macOS num host Windows 11 mostra o diálogo do 11, com os botões no desenho do Mac.

| | Windows clássico (3.11 a 7) | Windows 10/11 | macOS | GNOME | KDE |
|---|---|---|---|---|---|
| menus | barra na janela | barra na janela | barra global do sistema | botão de menu principal | barra na janela (com o menu Configurações) |
| diálogo | caixa de mensagem com moldura, botões centrados: Excluir, Cancelar | faixa embaixo, botões de mesma largura: Excluir, Cancelar | alerta com ícone do app e texto à esquerda, botões dividindo a largura: Cancelar, Excluir (padrão à direita) [de memória do Tahoe; não conferido no Golden Gate] | alerta centrado: Cancelar, Excluir em vermelho | caixa com moldura: Excluir, Cancelar à direita |
| atalhos | Ctrl+, Alt+F4 para sair | idem | ⌘, ⇧, ⌥; ⌘Q no menu do app | Ctrl+, Ctrl+Q | Ctrl+, Ctrl+Q |
| preferências | Ferramentas > Opções… | Ferramentas > Opções | Correio > Ajustes… (⌘,) | Preferências no menu principal | Configurações > Configurar o Correio… |
| rótulo do campo | com ":" | com ":" | com ":" | sem ":" | com ":" |

Os botões da janela não estão aqui: são da moldura (§2.1).

- **Os menus são dados, não desenho.** O app declara uma lista só de comandos (rótulo, ícone, atalho abstrato
  `Mod+N`, marcado, desativado); a convenção do host distribui. No Mac, Sobre, Ajustes e Encerrar sobem para o
  menu do app e aparece o menu Janela; no GNOME, o menu principal fica com o que é do app [mockup: `cmds()`,
  `menusFor()`, `primaryMenu()` em `app.js`].
- **Sobrescrita do dev:** se o dev puser os menus na janela no macOS, a barra global continua lá (é do sistema)
  só com o menu do app, meio inútil, como acontece no Wine [mockup: seletor "Menus"; `menuPlace()` e `ENV.conv`
  em `app.js`].

## 5. O modo host: o que ler de cada sistema [P; APIs de memória, a conferir]

| | Windows | macOS | Linux | web |
|---|---|---|---|---|
| qual tema | versão (`RtlGetVersion`): 3.x, 9x, XP com estilos visuais (`IsThemeActive`), 7, 8 em diante | macOS | `XDG_CURRENT_DESKTOP`: GNOME, KDE, e o resto cai no mais parecido | plataforma do navegador; **o ambiente do Linux não chega ao navegador** (o mockup supõe GNOME) |
| claro ou escuro | `AppsUseLightTheme` no registro (10 em diante) | `effectiveAppearance` | portal `org.freedesktop.appearance color-scheme`; no KDE, `kdeglobals` | `prefers-color-scheme` |
| destaque | `DwmGetColorizationColor` ou registro | `controlAccentColor` | portal `accent-color`; KDE `AccentColor` | CSS `AccentColor`: **no Chrome devolve sempre `#0075ff`** [medido], então não serve |
| alto contraste | `SPI_GETHIGHCONTRAST` e `GetSysColor` | `accessibilityDisplayShouldIncreaseContrast` | portal `contrast` | `prefers-contrast`, `forced-colors` |
| movimento | `SPI_GETCLIENTAREAANIMATION` | `accessibilityDisplayShouldReduceMotion` | `enable-animations` (GNOME), `AnimationDurationFactor` (KDE) | `prefers-reduced-motion` |
| escala e fonte | DPI por janela, fator de texto, `SPI_GETNONCLIENTMETRICS` | `backingScaleFactor`, fonte do sistema | `text-scaling-factor`, `font-name`; KDE `[General] font` | `devicePixelRatio`, tamanho de fonte do navegador |
| lado dos botões da janela | direita | esquerda | GNOME `button-layout` / `gtk-decoration-layout` (há distribuições com os botões à esquerda); KDE, a decoração do KWin | o do sistema detectado |

- No Linux, o tema é **inferido** a partir do desktop em uso; o resto (esquema, destaque, contraste, lado dos
  botões, fonte, escala) é configuração lida, não palpite. Sem desktop (só um gerenciador de janelas, como o Tiny
  Core i586 do box), cai num padrão nosso.
- O host avisa quando algo muda (mensagem de configuração no Windows, notificação no Mac, sinal do portal no
  Linux, `matchMedia` na web) e o motor reaplica sem reiniciar o app.
- No 9x, o tema do host é a paleta de `GetSysColor`: é o que o "nativo" da `poc\janela` já faz.

## 6. Peças nativas no modo host [P]

A diretiva é desenhar tudo, inclusive a moldura. Três lugares onde o modo host deveria usar a peça do sistema,
porque o desenho nosso perde função:

- **macOS, barra de menus global:** é do sistema, fora da janela; o modo host monta um `NSMenu` a partir dos
  mesmos comandos. Sem isso não há menu nenhum, e os atalhos ⌘ ficam sem lugar.
- **macOS, semáforo:** com a barra de título transparente e o conteúdo por baixo dela, o sistema desenha o
  semáforo e o app desenha o resto. O semáforo nativo traz o menu de tela cheia e lado a lado ao passar o mouse.
- **Windows 11, botão de maximizar:** o menu de layouts de encaixe aparece quando o `WM_NCHITTEST` responde
  `HTMAXBUTTON` sobre o nosso botão, sem desenho do sistema. É o mesmo caminho da moldura própria da
  `poc\janela`.

No tema macOS fora do Mac e nos outros temas, tudo continua desenhado por nós.

### 6.1 Tema nativo: o sistema empresta a aparência [D] (2026-12-03)

No modo host, um tema pode pedir ao toolkit do desktop **em uso** o desenho, em vez de pintar ele mesmo. É mais
uma implementação da interface de tema: o rail, o chip, o cartão e o FAB continuam montados por nós, com
primitivas ou componentes desenhados pelo sistema, nas medidas e no alinhamento que escolhermos.

- **O componente nativo é um pintor** [D]. Criado fora da tela, com o estado ditado por nós (passar o mouse,
  pressionado, foco, desativado, ligado). Ele se desenha com o tema em uso e copiamos a imagem, guardada por estado
  e tamanho. Foco, teclado, acessibilidade, medidas e alinhamento continuam nossos.
- **Widget nativo vivo na janela, com comportamento do sistema, está descartado** [D]. O comportamento tem de ser
  um só em todas as plataformas; se o sistema decidir foco e teclado, quem usa a biblioteca precisa testar a
  navegação em cada uma.
- Algumas medidas vêm do host para o resultado parecer nativo: altura mínima e espaçamento do botão, fonte.
- Vale o toolkit que o desktop já usa; não se carrega toolkit que ninguém está usando.

Cobertura provável [P; APIs de memória, nada medido]:

| host | como |
|---|---|
| Windows 9x | primitivas: `DrawFrameControl`, `DrawEdge`, `GetSysColor` (quase o tema clássico atual) |
| Windows XP a 10 | primitivas do `uxtheme` (`DrawThemeBackground`), já carregado em todo processo com janela |
| Windows 11 | **[D]: WinUI 3 se houver um runtime disponível; senão, as primitivas Win32 do `uxtheme`, também no modo do tema do host.** O `uxtheme` dá o visual dos apps Win32 clássicos no 11, perto do 10, não o Fluent do WinUI. Detalhes abaixo |
| KDE | `QStyle` (Breeze), o estilo que o Plasma já usa |
| XFCE, MATE, Cinnamon | GTK3 (`gtk_render_*`), com o tema GTK escolhido pelo usuário |
| GNOME | componente GTK4 como pintor; **a testar** se o GTK4 aplica o CSS e desenha um widget fora de janela visível (talvez peça uma janela escondida como raiz). Sem isso, o nosso tema GNOME com as leituras do portal |
| macOS | `NSView` fora da tela desenhando num bitmap (o AppKit suporta) |
| web | o nosso desenho |

**Windows 11 e o WinUI 3** [conferido neste Windows 11 em 2026-12-03]: o Bloco de Notas novo depende do
Windows App Runtime 2 (WinUI 3, com `Microsoft.UI.Xaml.dll`); o pacote do runtime tem ~108 MB em disco,
compartilhado entre os apps que o usam. O Bloco de Notas vem com o Windows, mas como pacote atualizado pela Loja,
e o runtime é um pacote à parte: nesta máquina há 22 versões lado a lado (1.2 a 2.7), cada app preso à sua. Há
também duas cópias assinadas como do sistema (`WindowsAppRuntime.CBS.1.6` e `.CBS.2`), atualizadas pelo Windows
Update, provavelmente para os componentes do próprio Windows; não conferi se um app de terceiro pode usá-las.
Então quase todo Windows 11 com a Loja tem algum WinUI 3, mas nenhuma versão é garantida, e imagens sem Loja
(LTSC, servidor) podem não ter: o pintor XAML é oportunista. Os controles XAML se desenham num bitmap
(`RenderTargetBitmap`), e carregar o XAML num processo nosso custa uns 80 MB (abaixo).

**O pintor do WinUI 3 na `poc\janela`** [medido neste Windows 11 em 2026-12-04; detalhes no `README.md` de lá]:

- **Sem bootstrapper:** o `material.exe` (i586, sem `std`) usa o pintor sem o bootstrapper do Windows App SDK e
  sem arquivo nenhum ao lado. A dependência dinâmica do próprio Windows 11 põe o runtime x86 no processo, e as
  classes do WinUI se ativam a partir daí.
- **A `Application`:** tem de responder `IXamlMetadataProvider` com o provedor dos controles; sem isso, os estilos
  Fluent não carregam.
- **Os controles:** uma XAML island fora da tela, numa thread própria, desenha 53 controles em 610 a 780 ms. Desse
  tempo, 550 ms são esperas pelas animações do Fluent.
- **Os estados:** o `GoToState` precisa vir depois que as animações de entrada acabam; antes, ele não pega.
- **Custo:**
  - subir o XAML leva uns 60 ms;
  - a memória do processo vai de 10 MB para 91 MB de conjunto de trabalho (de 4 para 82 MB de privada) e fica;
  - o executável cresce 36 KB.

Custo que fica: o processo paga a inicialização própria do toolkit (estado e cache por processo), mesmo com o
código da biblioteca compartilhado. Precisa ser medido em cada host.

## 7. Fontes [P]

Nenhuma fonte entra no repositório (`AGENTS.md`). Cada tema tem uma lista de reserva, e o que falta cai na sem
serifa do host: macOS `-apple-system`, depois Helvetica Neue, depois Segoe UI; GNOME Adwaita Sans, Cantarell,
Inter; KDE Noto Sans; XP Tahoma, com Trebuchet MS no título; 9x MS Sans Serif, Microsoft Sans Serif; 3.11 Microsoft Sans Serif; 7 Segoe UI; Material Roboto,
depois Segoe UI. Fora do Mac, o tema macOS sai com a fonte do host, e isso é aceito.

## 8. Trade dress [P]

Os temas de sistema são evocações desenhadas do zero (`18-visual-dos-controles.md` §3): desenho nosso, com
as dimensões do sistema de origem quando há fonte permitida (Eric, 2026-12-22) e marcadas como nossas quando não há,
sem bitmap, ícone ou fonte do fornecedor. O semáforo são três discos de cor; a barra global usa o
ícone do app no canto, **nunca** o logotipo do sistema. O tema "o do host" é o padrão também por isso.

## 9. O mockup (`poc\temas-desktop`)

| arquivo | o que tem |
|---|---|
| `base.js` | estado, canvas, cor, texto, ícones e entrada (regiões de clique por camada) |
| `temas.js` | `FLAT` (base dos temas planos), `CLASSIC` (relevo), e os temas: Material, 10/11, macOS, GNOME, KDE, 9x, 3.11, XP, 7 |
| `app.js` | os dados, os hosts simulados e as convenções de cada um, a detecção do navegador, a resolução do tema e da moldura, os comandos, os componentes do Material sobre os comuns, a tela de controles e o menu aberto |
| `tela.js` | a moldura e os botões da janela, a barra global do Mac, a tela do app declarada como scaffold (panes e appbars, postos por `poc\scaffold\scaffold.js`; `docs\scaffold.md` §6), o diálogo na convenção do host e o laço de desenho |

Escolhas na barra de cima: host (este computador ou simulado), controles (o tema), moldura, barra de título (a da
moldura, unificada, separada ou reservada), fundo do pane do detalhe (transparente ou card), menus (o host ou a
sobrescrita do dev), esquema e destaque. A linha de baixo diz o
que foi resolvido. Estado pela URL, para capturas:
`#host=mac&theme=host&frame=theme&titlebar=frame&menus=host&scheme=dark&view=comp&dialog=1` (também `rail=1` abre o
rail).

**Visto no navegador (2026-12-03, Chrome):** a tela do app nos nove temas, nos dois esquemas, com o conteúdo se
destacando do fundo e o rail na cor do fundo; a tela de controles no Material, macOS, 9x e GNOME; a moldura à
parte (9x em controles 11 claro e escuro, macOS em controles 9x e KDE, 9x no Material num host macOS), com o
semáforo à esquerda num host Windows; os diálogos na convenção do macOS, 98, GNOME e KDE, inclusive com o tema de
outro sistema; a sobrescrita dos menus na janela num host macOS; o tema macOS no desenho do Golden Gate, claro e
escuro, com a barra lateral de borda a borda (rail aberto e recolhido); a barra de título unificada no macOS
(correio e controles), no 11 e no 9x, e desligada sozinha com os menus na janela (dev no macOS, moldura macOS num
host Windows), com a barra separada do macOS centrada;
as ações do diálogo como botões de texto no Material, nos hosts macOS, Windows 11 e 98. Sem erro no console.

**Não visto:** a janela estreita; teclado nos menus; alto contraste; o tema "o do host" num Mac e num Linux de
verdade.

**Simplificações:** o vidro do 7 e a translucidez do Mac são degradês ou cores opacas; sem animação; os ícones são os
traços nossos em todos os temas (nos antigos, coloridos); a moldura Material pega o semáforo do macOS e o fechar
redondo do GNOME para seguir o host, escolha do mockup.

## 10. Em aberto

- Aprovar as escolhas e as camadas (§2, §3) e a lista de componentes comuns (§3.1).
- O mecanismo de substituição de recursos por destino (§1.1): quando e como.
- A lista de temas: XP e 7 entram? E outros desktops do Linux (XFCE, Cinnamon, elementary) como tema próprio ou
  como "o mais parecido"?
- As peças nativas do §6 contra a diretiva de moldura desenhada por nós.
- Alto contraste nos temas antigos (o host dá a paleta) e nos modernos.
- Portar para o motor em Rust (`poc\janela`): o `kit.rs` já tem o par "desenho do Material, desenho do sistema"
  por componente; falta trocar o par por um tema por componente comum e separar a moldura.
