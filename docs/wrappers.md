# Wrappers e o alcance dos devs

A decisão do Eric (2026-12-04, na conversa lateral) e o que ainda é proposta. A parte [D] também está no
`AGENTS.md`. A seção 2 é levantamento de dados; o resto é [P], para discutir.

Nas palavras do Eric:

> "Deus me livre inventar um ecossistema novo. Mas tem algumas coisas que devem ser relativamente fáceis de fazer,
> wrappers para winforms com .NET, ou até para o flutter e o react native e o Qt. Electron nem entra na conta pq é
> outro assunto pq dar suporte a wasm = chegar no Electron."
>
> "Precisamos deixar desenharem dentro dos nossos componentes."

## 1. Diretivas [D]

- **Sem ecossistema novo:** a biblioteca entra nos ecossistemas que já existem como uma peça.
  - Na web, entra como custom element, o que já cobre o Electron.
  - Em outras linguagens e toolkits, entra por wrappers finos. Os candidatos citados são WinForms (.NET), Flutter,
    React Native e Qt.
- **Conteúdo da anfitriã dentro dos nossos componentes:** a aplicação que nos hospeda pode pôr widgets dela dentro
  dos nossos componentes (seção 4). É o problema inverso de nos embutir, no estilo do airspace do WPF.

## 2. Contexto: o tamanho de cada ecossistema

Levantamento de 2026-12-04, conferido nas fontes listadas no fim da seção.

Não existe hoje uma fonte que meça todos os frameworks lado a lado:

- O Stack Overflow tirou a pergunta "Other frameworks and libraries" das pesquisas de 2025 e 2026. A de 2024 é a
  última que compara Flutter, React Native, Qt e Electron.
- A JetBrains não separa os frameworks de interface nos relatórios públicos de 2024 e 2025. Mas os dados brutos de
  2025 têm as perguntas, e nós fizemos a conta (seção 2.2). O relatório de 2026 saiu em 10/11/2026 e não deu para
  abrir o detalhe.

Por isso cada tabela abaixo mede uma coisa diferente. Compare dentro da mesma tabela, não entre tabelas.

### 2.1 Desenvolvedores, pergunta geral (Stack Overflow 2024)

Parcela de quem respondeu à pergunta (45.841 pessoas) que fez trabalho extenso com o framework no último ano.

| framework | todos | profissionais |
|---|---|---|
| .NET | 25,2% | 27,1% |
| .NET Framework | 16,4% | 18,1% |
| Flutter | 9,4% | 9,4% |
| React Native | 8,4% | 9,0% |
| Qt | 7,3% | 6,5% |
| Electron | 6,5% | 6,3% |
| SwiftUI | 4,3% | 4,3% |
| .NET MAUI | 3,1% | 3,4% |
| Xamarin | 2,9% | 3,2% |
| Ionic | 2,5% | 2,8% |
| Tauri | 2,4% | 2,1% |
| Capacitor | 1,8% | 2,0% |

WinForms, WPF, Avalonia e Kotlin Multiplatform não eram opções da pergunta.

### 2.2 Desenvolvedores, por área (dados brutos da JetBrains 2025)

**De onde vêm os números:**

- **Fonte:** a conta é nossa, sobre os dados brutos da Developer Ecosystem Survey 2025: 24.534 pessoas, licença
  CC BY 4.0.
- **Método:**
  - Cada resposta leva o peso da coluna `weight`, como pede o README dos dados. O peso corrige país, linguagem e
    relação com a JetBrains.
  - A base de cada pergunta é quem respondeu a ela.
- **Conferência:** a conta reproduz os números que a JetBrains publicou: WinForms 23,0%, WPF 18,0%, ASP.NET Core
  61,8%, Qt 27,8% e KMP 18,5%.

**Onde o código roda.** Das 24.534 pessoas:

| plataforma | parcela |
|---|---|
| navegador | 58,9% |
| servidor | 56,4% |
| desktop | 52,6% |
| mobile | 31,5% |
| WebAssembly | 4,7% |

Entre as 12.212 pessoas que fazem desktop, os alvos são Windows (84,4%), Linux (49,4%) e macOS (42,7%).

**Frameworks de interface.** Uma linha por pergunta; o "n" é quem respondeu a ela.

| pergunta | n | frameworks |
|---|---|---|
| multiplataforma mobile; vai a metade dos devs mobile, por sorteio | 4.048 | Flutter 37,2%, React Native 37,1%, Kotlin Multiplatform 18,5%, Unity 9,3%, .NET MAUI 6,8%, Ionic 6,2%, Xamarin 3,4% |
| tecnologias do C# | 3.590 | WinForms 23,0% (16,6% no .NET Core, 13,2% no clássico), WPF 18,0%, .NET MAUI 10,1%, Avalonia 6,5%, Flutter 5,6%, UWP 2,4%, Uno 1,0% |
| suítes de componentes de terceiros; vai a quem marcou WinForms, WPF, Avalonia ou UWP | 1.227 | nenhuma 66,1%, DevExpress 15,9%, Telerik 8,8%, Syncfusion 5,9%, Infragistics 2,7%, ComponentOne 2,1% |
| bibliotecas do C++ | 1.823 | Boost 32,3%, Qt 27,8%, OpenCV 24,2%, webview 4,5% |
| frameworks desktop do JS/TS; vai a metade dos devs JS, por sorteio | 2.553 | nenhum 64,3%, Electron 24,6%, Tauri 6,8%, uni-app 6,1%, NW.js 2,6%, Quasar 1,7% |
| alvos do Compose Multiplatform, entre quem o usa | 385 | Android 93,6%, iOS 70,5%, desktop 48,2%, web com Wasm 17,7% |

Mais detalhes:

- **Mobile:** 67,3% dos devs mobile usam algo multiplataforma e 52,3% usam ferramentas nativas. Entre os que
  marcaram multiplataforma, dá React Native 44,8% e Flutter 44,5%.
- **C#:** 40,2% dos devs C# usam ao menos um destes: WinForms, WPF, Avalonia, MAUI, UWP ou Uno.
- **C++:** o Qt é a única biblioteca de interface entre as opções da pergunta, então não há comparação com outras.

**Outras fontes de 2025, para comparar:**

- No State of JavaScript 2025, 9.605 pessoas responderam à pergunta de mobile e desktop. Deram React Native 2.212
  (cerca de 23%), Electron 1.746 (18%), Expo 1.513 (16%), Tauri 978 (10%), Ionic 706 e Capacitor 700.
- No relatório da JetBrains, o Qt tinha 24% no C++ em 2024, e o KMP, 7%.

### 2.3 Números dos fornecedores

| ecossistema | número | fonte |
|---|---|---|
| Flutter | 1,5 milhão de devs ativos por mês, em maio de 2026 | Google I/O 2026, em relatos da sessão (fonte secundária) |
| Flutter | 1 milhão, em dezembro de 2024 | Google Developers Blog |
| Qt | mais de 1,5 milhão de devs e mais de 3.500 clientes comerciais | Qt Group, relatório anual 2025 e página institucional |

O número do Qt é o mesmo desde pelo menos 2024. A receita do Qt Group em 2025 foi de 216,3 milhões de euros.

### 2.4 Apps nas lojas

| loja e recorte | Flutter | React Native | outros | fonte |
|---|---|---|---|---|
| Google Play, parcela dos apps | 10,86% | 8,96% | Cordova 5,48%, Ionic 2,41%, Capacitor 2,03%, Xamarin 1,54% | AppBrain, 04/12/2026 |
| Google Play, parcela das instalações | 4,20% | 5,11% | Cordova 0,78%, Capacitor 0,25%, Ionic 0,21%, Xamarin 0,10% | AppBrain, 04/12/2026 |
| App Store, top 10.000 apps (sem jogos) | 1.184 apps | 1.350 apps | KMP 218 | Appfigures, dez. 2025 |
| App Store, top 10.000, downloads entre os três | 38% | 47% | KMP 14% | Appfigures, dez. 2025 |
| apps novos nas duas lojas, jan. a out. de 2024 | 11,07% | 6,75% | | Appfigures, em fonte secundária (não conferido) |

Na Appfigures, um app "usa" o framework quando o framework está no pacote, mesmo que o app não seja todo feito
com ele.

### 2.5 Linguagens (Stack Overflow 2026)

Parcela de quem respondeu à pergunta (14.099 pessoas):

| linguagem | uso | anfitriã ligada a ela |
|---|---|---|
| JavaScript | 62,0% | web, Electron, React Native |
| TypeScript | 43,8% | web, Electron, React Native |
| C# | 27,1% | WinForms, WPF, MAUI, Avalonia |
| C++ | 24,3% | Qt |
| Kotlin | 10,8% | Android, KMP |
| Swift | 5,9% | iOS, macOS |
| Dart | 4,9% | Flutter |

### 2.6 O que os números dizem [P]

- **Mercado pulverizado:** nenhum framework de UI multiplataforma passa de 10% dos devs em geral.
- **Desktop é metade do trabalho:** 52,6% dos devs têm código rodando no desktop, e 84,4% desses miram o Windows.
- **Mobile:** Flutter e React Native estão empatados também em 2025, com 37% cada entre os devs mobile.
  - Nas lojas, o Flutter tem mais apps; o React Native está nos apps maiores (top 10.000, downloads, instalações).
  - O KMP cresce rápido a partir de uma base pequena.
- **.NET:**
  - Não é só backend: 40% dos devs C# usam um framework de desktop.
  - A ordem é WinForms (23%), WPF (18%), MAUI (10%), Avalonia (6,5%). Isso reforça o WinForms como primeiro
    wrapper do .NET.
- **Cunha (seção 3) [P]:** um terço dos devs de desktop .NET usa suíte paga de componentes (DevExpress, Telerik,
  Syncfusion). O carro-chefe dessas suítes é justamente o grid, então quem paga por grid já existe. É o público do
  data grid como cunha.
- **Qt:** está firme no C++ (28%, era 24%).
- **JS:** o Electron domina o desktop (25%), e o Tauri vem em seguida (7%).
- **Candidatos:** os quatro citados pelo Eric (WinForms, Flutter, React Native e Qt) lideram a linguagem deles onde
  há dado:
  - o WinForms supera o WPF no .NET;
  - Flutter e React Native empatam no mobile;
  - o React Native lidera no JS;
  - o Flutter é o único do Dart.

  Para o Qt contra outras bibliotecas de interface em C++, não há número: o Qt era a única opção de interface na
  pergunta.

Fontes, consultadas em 2026-12-04:

- [Stack Overflow 2024, Technology](https://survey.stackoverflow.co/2024/technology)
- [Stack Overflow 2025, Technology](https://survey.stackoverflow.co/2025/technology)
- [Stack Overflow 2026, Technology data](https://survey.stackoverflow.co/2026/technology/data)
- [JetBrains, State of .NET 2025](https://lp.jetbrains.com/the-state-of-dotnet-2025/)
- [JetBrains, State of C++ 2025](https://lp.jetbrains.com/the-state-of-cpp-2025/)
- [JetBrains, State of Kotlin 2026](https://kotlinlang.org/state-of-kotlin-2026/)
- [JetBrains, Developer Ecosystem 2025](https://devecosystem-2025.jetbrains.com/)
- [JetBrains, Developer Ecosystem 2025, dados brutos](https://resources.jetbrains.com/storage/products/research/DevEco2025/RawData.zip)
  (JetBrains s.r.o., licença CC BY 4.0; a seção 2.2 é conta nossa sobre esses dados)
- [State of JavaScript 2025, Other Tools](https://2025.stateofjs.com/en-US/other-tools/)
- [AppBrain, app frameworks](https://www.appbrain.com/stats/libraries/tag/app-framework/app-frameworks)
- [Appfigures, This Week in Apps, 19/12/2025](https://appfigures.com/resources/this-week-in-apps/20251219)
- [Google Developers Blog, dez. 2024](https://developers.googleblog.com/en/celebrating-flutters-production-era/)
- [Qt Group, relatório anual 2025](https://www.qt.io/hubfs/_website/QtV2/QtV2%20Investors/2025/Qt_AnnualReport_2025-EN.pdf)
- [Qt Group, página institucional](https://www.qt.io/group)

## 3. Encaixe estimado por anfitriã [P]

| anfitriã | como entra | custo estimado |
|---|---|---|
| WinForms | subclasse de `Control` com o HWND | baixo |
| WPF | `D3DImage` ou `WriteableBitmap`, e não `HwndHost`, que tem o problema de airspace | médio |
| Qt | `QWidget` com `QImage`, ou `QQuickItem` | médio |
| Flutter | `Texture`, com `dart:ffi` | médio |
| React Native | uma view nativa por plataforma, com JSI | o mais alto |

- **API de embutir:** os wrappers pedem cedo uma API em C ABI no núcleo, com cinco partes:
  - a superfície (um buffer ou um handle nativo);
  - a entrada;
  - o ambiente (escala, tema, fonte);
  - a árvore de acessibilidade num formato neutro;
  - o IME.

  A acessibilidade e o IME são o custo real de cada wrapper.
- **Componente-cunha:** dentro de um app Flutter ou Qt, ninguém troca a tela inteira. O que vende o wrapper é o
  data grid.

## 4. Conteúdo da anfitriã nos nossos componentes [P]

O problema aparece em quase toda plataforma.

- **Superfície:** o nosso componente é um bitmap dentro da árvore da anfitriã, e não uma janela filha.
- **Retângulos reservados:** o layout reserva retângulos (posição, tamanho e recorte) e a anfitriã põe os widgets
  dela ali.
- **O que falta resolver:**
  - mais de uma superfície por componente, com uma camada de cima para popup e menu;
  - a medida nos dois sentidos;
  - o foco e o Tab atravessando a fronteira;
  - a acessibilidade aninhada;
  - a virtualização na rolagem.
- **Web:** `<slot>`, top layer, foco e acessibilidade saem quase de graça.
- **Escalonamento:** o primeiro wrapper pode sair sem slots, só com células nossas. O que vale agora é o núcleo não
  fechar a porta: mais de uma superfície e retângulos reservados.

## 5. What exists (2026-12-23) [P]

The first wrapper is WinForms, in `bindings/winforms`, over a C interface meant for the ones to come. The interface is still to be
reviewed by Eric.

**Embedding interface** (`crates/uui-capi/include/uui.h`), against the five parts of section 3:

| part | state |
|---|---|
| surface | a window of the host (HWND) that gives us its messages. A buffer, for WPF, Qt or Flutter, does not exist yet |
| input | comes with the messages; calls of its own only for Tab |
| environment | theme, dark, accent, tokens, scale, background, margin, active window, direction (`UUI_SURFACE_DIRECTION`, since version 1.1: left to right, right to left, or as the window says with `WS_EX_LAYOUTRTL`, the default; WinForms has no property for it yet) |
| accessibility | UI Automation and MSAA, by the messages of the window. A neutral tree for other systems does not exist yet |
| IME | the composition window goes to the caret; the text being composed is not drawn in the field |

- A component is a kind plus properties, each one a text or a whole number, and lists are texts with two separators. A new
  component is one block in `src/kinds.rs`, a number in the header and a class in each wrapper.
- Events wait to be asked for, or go to one callback. WinForms asks, so a handler may throw or close the form.

**WinForms:** 36 controls, with the names and events of WinForms, focus and Tab of the form, mnemonics, `AcceptButton`, scale of each
monitor and one theme for a form, the program or a control. A click brings the focus and fields are validated as with
the native controls; the origin of each choice is in `bindings/winforms/ORIGEM.md`.

**Host content (section 4):** the card, the group box, the expander and the tabs take ordinary controls in `DisplayRectangle`. It
is the reserved rectangle of section 4, as the kind `SLOT`; the content is over the component and takes its colours. A list or a
table still has only cells of ours.

**What a small window needed:** lists, menus, calendars and tooltips open in windows of their own, which never take the keyboard,
inside the work area of the monitor.

## 6. The web (2026-12-29) [P]

The ribbon is the first component that goes into the page of somebody else: `bindings/web`, over the module of `crates/uui-web`. It does not use the C interface of section 5, because a page has no window handle to give. Against
the five parts of section 3:

| part | state |
|---|---|
| surface | canvases that the script makes and moves: one for the strip, and one for each menu, panel, tip and loose toolbar. The engine has one window as large as the editor, and only what it paints gets a canvas |
| input | the pointer by its place; the keys from the element with the focus, or from the page while something is open |
| environment | theme, dark, accent, tokens, scale, fonts of the page, less motion |
| accessibility | the tree as JSON, which the script makes into elements over the drawing |
| IME | none is needed: the ribbon has no field of its own, and those of the app are elements of the page |

**Host content (section 4):** a slot is a reserved rectangle, and the script puts the element of the app in it, wherever the slot goes: the ribbon, the panel of a group, a toolbar in its row or over the document. The element is always the same one,
so what was typed stays. It covers what is painted below it, and what opens is over it, in a canvas of its own. Tab goes through it in its turn, and to a screen reader it is inside the line of the slot. The width goes one way only:
the app gives the measures of a slot, and is told the one it got.
