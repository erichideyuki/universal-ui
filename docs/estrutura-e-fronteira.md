# Estrutura de crates e a fronteira com a personalidade

Estado: proposta **[P]** para o Eric, 2026-12-08. Nada aqui foi compilado (rodada sem compilação; o orquestrador
compila). A técnica de desenho por trás das escolhas está em [`tecnica-de-desenho.md`](tecnica-de-desenho.md). A
lista curta para os prompts dos implementadores do Win32 está em
[`regras-para-a-personalidade.md`](regras-para-a-personalidade.md).

## 1. Resumo

- **A personalidade é dona de tudo que o programa observa.** Mensagens, notificações, métricas, cores do sistema,
  teste de acerto, semântica do GDI32, regras do `DrawText`.
- **O universal-ui é dono do desenho do cromo e do texto.** O cromo é o que o sistema desenha por conta própria:
  controles, moldura, menus, barras de rolagem e foco. Do texto, ele cuida da rasterização dos glifos.
- **A fronteira são três crates pequenos, `no_std` e sem `unsafe`:**
  - `uui-scene`: o alvo de desenho, o trait `Target`;
  - `uui-theme`: o trait `Theme`, com `Part`, `State`, `Edge` e `Metric`;
  - `uui-text`: o trait `TextEngine`.
- **A personalidade não usa a metade de cima da biblioteca.** Layout, árvore de elementos, componentes comuns,
  renderers e plataforma ficam fora: a árvore do Win32 é a do programa, e a apresentação é a da sessão do host
  (`../../universal-box/docs/projeto/15-servidor-de-sessao.md`).
- **Um tema que não sabe desenhar uma parte responde `NotDrawn`.** A personalidade pinta um neutro mínimo e anota a
  falta. Assim os blocos andam sem esperar o tema.
- **Tema do XP (decisão do Eric, 2026-12-08), §3.6:**
  - o Luna não entra;
  - o tema padrão é um "XP-like moderno", desenho nosso, que cabe no i586 com 16 MB. Vale para tudo: moldura,
    controles, menus, barra de tarefas e Iniciar. Ícones e papel de parede também são nossos. A especificação está
    em [`tema-xp-like.md`](tema-xp-like.md);
  - um `.msstyles` fornecido pelo usuário é uma segunda fonte de tema, lida em tempo de execução e nunca versionada.
    O formato chega pela ponte; por enquanto só o lugar está previsto.

## 2. Dono de cada coisa

Regra geral: tudo o que o programa convidado consegue observar pela API é da personalidade, e vem do bridge da
versão convidada (`../../universal-box/docs/projeto/18-visual-dos-controles.md` §1). O desenho do que o sistema
pinta sozinho é do tema, que é uma evocação nossa e não faz parte do contrato.

| o quê | dono | observação |
|---|---|---|
| handles, árvore de janelas, estilos, classes, fila e ordem das mensagens | personalidade | — |
| notificações (`BN_CLICKED`...), `WM_CTLCOLOR*`, `WM_DRAWITEM`, subclassificação | personalidade | — |
| foco, teclado, `IsDialogMessage`, captura do mouse, rastreio de menus | personalidade | é comportamento, e o tema não muda comportamento (`temas.md` §3) |
| `GetSystemMetrics`, `AdjustWindowRect`, `WM_NCCALCSIZE`, `WM_NCHITTEST`, onde fica cada botão da barra de título, onde fica a caixa do check box (`BS_LEFTTEXT`) | personalidade | valores do bridge. `Theme::metric` dá um padrão só onde o bridge não fixa nada, e a personalidade marca o uso como escolha |
| `GetSysColor`, `SetSysColors`, `GetSysColorBrush` | personalidade | a tabela é dela. Os valores iniciais vêm do visual escolhido (`Theme::default_colors`, 18 §1). Os índices que o tema não tem vêm do bridge |
| GDI32: DCs, objetos, regiões, ROPs, DIBs, `GetPixel`, `BitBlt` | personalidade (`dlls/gdipaint`) | os pixels de uma operação do GDI são observáveis e seguem o bridge. O universal-ui não rasteriza o GDI do convidado |
| APIs que pintam cromo a pedido do programa (`DrawEdge`, `DrawFrameControl`, `DrawFocusRect`, `DrawCaption`...) | as duas | a personalidade valida os parâmetros, decide o retorno e o retângulo ajustado (`BF_ADJUST`); o tema pinta |
| pixels do cromo: botão, caixa, rádio, grupo, borda de campo, botão do combo, barra de rolagem, moldura, título, menus, foco | universal-ui (tema) | desenhados num `Target` |
| `GetTextMetrics`, `GetTextExtentPoint32`, `DrawText` com `DT_CALCRECT` | personalidade, medindo pelo `TextEngine` | medir e desenhar pelo mesmo motor; quebra, `&`, reticências e tabulação são regras do `DrawText`, da personalidade |
| `LOGFONT` → descrição da fonte, troca de face, fontes de estoque | personalidade | converte para `uui_text::FontSpec` |
| rasterização dos glifos, face substituta, cache de glifos | universal-ui (`uui-text-*`) | — |
| superfície da janela e apresentação ao host | personalidade + sessão do host | hoje a `Surface` de `core/user32.rs`. A conversão de profundidade (18 §2c) poderá usar o `uui-render-soft` depois; fora desta fronteira |
| escolha do visual e da moldura (por box, por janela) | personalidade / configurador | o tipo `EraVisual` é do tema (`ubox-ui-era`) |
| a API de temas que o programa chama (`OpenThemeData`, `DrawThemeBackground`, `GetThemeColor`, `IsThemeActive`...): handles, retornos, erros e os valores que ela devolve | personalidade | comportamento do bridge (`../../universal-box/docs/plataformas/xp/`, quando chegar). Os valores são pedidos à fonte de tema (§3.6) |
| ler um `.msstyles` do usuário e desenhar a partir dele | universal-ui (`uui-theme-msstyles`) | só pela especificação da ponte. O arquivo e nada derivado dele entram no repositório |
| escolher o arquivo `.msstyles` (caminho, por box) | personalidade / configurador | — |
| moldura do host (padrão, 18 §2a) | cliente do host do universal-box | fora do universal-ui por enquanto |

O que o universal-ui **nunca** vê: HWND, mensagem, endereço ou memória do convidado, handle do GDI, versão do
convidado. Os nomes públicos `COLOR_*` e `SM_*` aparecem só como índices e nomes de métrica, porque são a
interface implementada.

## 3. A fronteira

O código está em `crates/uui-scene`, `crates/uui-theme` e `crates/uui-text` (esqueleto: tipos e traits, nenhuma
implementação). Os três são `#![no_std]` e `#![forbid(unsafe_code)]`, sem dependências externas. Isso cabe na
regra do `core/` de um bloco (`../../universal-box/docs/workflows.md`, "Parallel blocks").

### 3.1 `uui-scene`: o alvo

| item | responsabilidade |
|---|---|
| `Rect` | `[esquerda, topo, direita, baixo]`, com a direita e o baixo excluídos: o mesmo formato do `ubox-win-draw` e do `ubox-ui-era`, sem conversão |
| `Rgb` | `0x00RRGGBB`; a conversão de `COLORREF` é feita por quem chama (`uui_theme::rgb`) |
| `Target` | as operações do degrau 0 (`tecnica-de-desenho.md` §3.4): `fill`, `pattern` (padrão 8×8 de 1 bit), `invert`, `mask` (cobertura de 1 ou 8 bits), `image` (pixels de 32 bits) e `gradient` |

Quem implementa `Target`:
- **hoje:** o `Canvas` do `ubox-ui-era`, sobre `&mut [u32]`; é o mesmo formato da `Surface` da personalidade;
- **depois:** o gravador da cena e os renderers (`tecnica-de-desenho.md`).

Nenhuma operação usa ponto flutuante.

### 3.2 `uui-theme`: o cromo

```rust
pub trait Theme {
    fn draw(&self, t: &mut dyn Target, part: Part, r: Rect, s: State, colors: &[ColorRef]) -> Drawn;
    fn content(&self, part: Part, r: Rect, s: State) -> Rect;   // onde vai o rótulo
    fn label(&self, part: Part, s: State, colors: &[ColorRef]) -> Label; // cor e relevo do rótulo
    fn preferred(&self, part: Part) -> Option<(i32, i32)>;       // tamanho natural (a caixa do check box), em pixels lógicos
    fn metric(&self, m: Metric) -> Option<i32>;                  // padrão da época, quando o bridge não fixa
    fn default_colors(&self) -> &[ColorRef];                     // a tabela inicial do GetSysColor
}
```

- **`Part`** (`#[non_exhaustive]`): fundo do diálogo, botão, caixa, rádio, grupo, borda de campo, botão do combo,
  partes da barra de rolagem, alça de tamanho, retângulo de foco, `Edge` (o bisel genérico de `DrawEdge`), borda
  da janela, título, botões do título, barra de menus, item, menu suspenso, separador, marca e seta de menu. Uma
  parte nova é uma variante a mais.
- **`State`** são bits: apertado, marcado, misto, foco, padrão, desativado, sob o mouse, janela ativa, selecionado.
- **`colors`** é sempre a tabela atual da personalidade, nunca a paleta interna do tema. Assim `SetSysColors` muda
  o desenho. Um índice fora da tabela cai no padrão do tema.
- **Geometria entra pronta.** A personalidade passa o retângulo de cada parte, calculado com as métricas do bridge.
  O tema pinta dentro dele e não decide posição. Por isso uma moldura 3.11 num convidado XP desenha também o botão
  de fechar: com o equivalente visual mais próximo (`temas.md` §3.1), no lugar que a geometria do XP manda.
- **`Drawn::NotDrawn`** é a resposta de um tema que ainda não tem a parte. Não é erro.

### 3.3 `uui-text`: o texto

```rust
pub trait TextEngine {
    fn open(&mut self, spec: &FontSpec) -> FontId;
    fn close(&mut self, font: FontId);
    fn metrics(&self, font: FontId) -> FontMetrics;
    fn advances(&mut self, font: FontId, text: Text, out: &mut [i32]); // um avanço por unidade de código, em 1/64 de pixel
    fn draw(&mut self, t: &mut dyn Target, font: FontId, x: i32, baseline: i32, text: Text,
            dx: Option<&[i32]>, color: Rgb);
}
```

- **`Text`** aceita UTF-8 (apps nossos) ou UTF-16 (a personalidade, que é Unicode por dentro): não há conversão no
  caminho quente, e um texto UTF-16 malformado do convidado passa sem perda.
- **`dx`** são as posições explícitas que o programa pode dar (`ExtTextOut`).
- **Unidades:** tamanho da fonte e avanços em 1/64 de pixel, para o texto acompanhar escalas como 125 %; as posições e
  as outras medidas em pixels inteiros da tela.
- **Implementações previstas:** `uui-text-gdi`, `uui-text-dwrite`, `uui-text-cosmic` e `uui-text-bitmap`
  (`tecnica-de-desenho.md` §5). Nos testes sem janela, a personalidade embrulha a fonte sintética do
  `ubox-win-draw` num `TextEngine`.

### 3.4 Como a personalidade chama

```rust
// no tratamento padrão do WM_PAINT de um BUTTON, depois do WM_CTLCOLORBTN ao pai
for clip in update_region.rects() {
    target.set_clip(clip);
    if theme.draw(target, Part::PushButton, r, state, sys_colors) == Drawn::NotDrawn {
        neutral(target, r, sys_colors); // fill COLOR_BTNFACE + contorno de 1 px; anota a falta
    }
    let at = theme.content(Part::PushButton, r, state);
    let look = theme.label(Part::PushButton, state, sys_colors);
    draw_text_rules(text_engine, target, font, at, label, look); // regras do DrawText: personalidade
}
```

Três regras de uso:
- **Momento:** o cromo é desenhado no mesmo momento e na mesma superfície em que o original o desenharia: no
  tratamento padrão de `WM_PAINT`, `WM_NCPAINT` e `WM_ERASEBKGND`. Um controle subclassificado que desenha depois
  do `CallWindowProc` fica por cima.
- **Clip:** o `Target` tem um retângulo de clip, não uma região. A personalidade percorre os retângulos da região de
  atualização. Se medir que isso pesa, a região entra no `Target` numa rodada F.
- **Ponto de troca:** cada bloco concentra as chamadas ao tema num módulo só. Uma mudança na fronteira toca só esse
  módulo.

### 3.5 Dependência

- **De um bloco** (`personality/win32/dlls/<bloco>/core/Cargo.toml`):
  `uui-theme = { path = "../../../../../../universal-ui/crates/uui-theme" }`, e o mesmo para os outros dois.
- **Na ligação**, o `Cargo.toml` da raiz do universal-box passa a declarar os três. **[P]** Pode ser em
  `[workspace.dependencies]`, com caminho `../universal-ui/crates/...`.

O `ubox-ui-era` ainda não implementa `Theme` (§6).

### 3.6 Fontes de tema e o `.msstyles` (decisão do Eric, 2026-12-08)

**O que foi decidido:**
- **O Luna não entra:** nenhum recurso visual da Microsoft é usado.
- **O tema padrão do XP é o "XP-like moderno":** desenho original nosso, inspirado na época, não uma cópia do Luna.
  É uma evocação, como os outros temas de época (`18-visual-dos-controles.md` §3), e tem de caber no hardware
  mínimo (i586, 16 MB; `tecnica-de-desenho.md` §3.7). Ele substitui o "XP resolve para o pintor do 9x" de hoje
  no `ubox-ui-era`.
- **Vale para tudo, não só para a moldura (Eric, 2026-12-08):** os controles do XP também são protegidos. O
  XP-like cobre moldura, título, botões, check box, rádio, campos, combo, barra de progresso, grupos, menus, painel
  lateral, barra de tarefas e Iniciar.
  - Nenhum bitmap, forma ou cor exata do Luna. As dimensões são as do sistema de origem (Eric, 2026-12-22), cada uma
    com fonte permitida ou marcada como nossa.
  - Ícones e papel de parede são nossos: nada do "Bliss" nem dos ícones do XP, e nenhum logotipo do Windows.
  - Medidas, paleta e regras de cada controle: [`tema-xp-like.md`](tema-xp-like.md).
- **Partes novas para o `Part`:** o XP-like pede partes que o esqueleto não tem: barra de progresso, painel lateral
  e seus grupos, barra de tarefas, Iniciar, botão da barra de tarefas e área de notificação (`tema-xp-like.md`
  §5.3). Entram numa rodada F, quando o primeiro consumidor precisar; até lá respondem `NotDrawn`.
- **Um `.msstyles` fornecido pelo usuário é suportado:** é uma fonte de tema a mais, lida em tempo de execução.

**Fonte de tema** é de onde vem um valor que implementa `Theme`. Há dois tipos:

| fonte | como pinta | onde |
|---|---|---|
| desenhada | primitivas do `Target`, em código nosso | `ubox-ui-era` (3.11, 9x, XP-like, 7, 10/11), `uui-theme-material` |
| de arquivo | lê um arquivo do usuário e pinta a partir dele | `uui-theme-msstyles` (o lugar está previsto; o formato não está implementado) |

As duas chegam à personalidade do mesmo jeito, como `&dyn Theme`. A fronteira do §3.2 não muda. O que a fonte de
arquivo acrescenta:

- **Leitura:** o crate expõe um construtor a partir dos bytes do arquivo, que devolve o tema ou um erro de leitura.
  Quem abre o arquivo é o consumidor; o crate não toca o sistema de arquivos.
- **Camadas:** a fonte de arquivo fica por cima do XP-like. Uma parte que o arquivo não tem, ou que o leitor ainda
  não sabe desenhar, responde `NotDrawn`, e a camada de baixo pinta. Métricas e cores fazem o mesmo: o `None` de
  cima cai na de baixo. A combinação de dois temas em camadas entra no `uui-theme` quando o leitor existir.
- **Consulta de propriedades (a definir):** a API de temas do XP devolve ao programa valores do tema ativo (cores,
  medidas, fontes, margens). Então a fonte de arquivo vai precisar responder consultas por parte, estado e
  propriedade, além de pintar. A forma dessa consulta sai da especificação da ponte. Não está no esqueleto.
- **Pintura:** o leitor rasteriza cada parte, no tamanho pedido, numa imagem em cache e a entrega pelo
  `Target::image` (`tecnica-de-desenho.md` §3.7). O `Target` não ganha operação nova por causa do arquivo.

**Regras do clean room para o leitor:**
- O formato e o comportamento vêm só da ponte, em `../../universal-box/docs/plataformas/xp/`. O lado sujo ainda
  vai estudá-los; até lá, nenhuma linha do leitor é escrita.
- Nenhum `.msstyles` real entra no repositório, nem como teste, nem em pedaços, nem convertido. Os testes usam
  arquivos sintéticos que nós geramos a partir da especificação, com imagens nossas.
- O teste com um arquivo real do usuário é local, como a imagem do Windows 95 (`workflows.md`, matriz de hosts):
  o arquivo fica na máquina, e só o resultado em texto é registrado.
- Código de outro leitor só entra com licença compatível com a MPL-2.0, com aviso e atribuição. O uxtheme do Wine é
  LGPL e fica fora.

**Pergunta em aberto (FR10):** com o XP-like ativo e sem arquivo, o que a API de temas responde ao programa? Há dois
caminhos:
- responder como o tema clássico, sem dados de tema;
- sintetizar propriedades a partir do XP-like.

O segundo mostra ao programa valores que não vêm do original. Depende do que a ponte disser sobre o comportamento
com e sem tema ativo.

## 4. Estrutura de crates

A proposta do estudo (`ui-core`, `ui-layout`, `ui-scene`, `ui-text`, `render-*`, `platform-*`, `themes/`) fica,
com quatro ajustes:

1. **Prefixo `uui-`.** `ui-*` é genérico demais e colide de leitura com o `ubox-ui-core` do universal-box (a lógica
   do configurador).
2. **`uui-theme` separado de `uui-core`.** O trait `Theme` e as partes formam a peça que a personalidade usa. Os
   componentes comuns (comportamento) são de `uui-core`, que a personalidade não usa.
3. **Pasta plana `crates/`.** O nome já diz o grupo, e os caminhos de dependência ficam curtos.
4. **Três crates novos na lista:**
   - `uui-text-bitmap`: glifos pré-rasterizados, para o mínimo da época;
   - `uui-theme-host`: os pintores do sistema no modo host (`temas.md` §6.1);
   - `uui-theme-msstyles`: a fonte de tema de arquivo (§3.6).

| crate | o que é | quem usa | estado |
|---|---|---|---|
| `uui-scene` | `Rect`, `Rgb`, `Target`; depois a `Scene` plana (gravar, cortar por faixa) | todos | **esqueleto agora** |
| `uui-theme` | `Theme`, `Part`, `State`, `Edge`, `Metric`, `Label` | temas, personalidade, `uui-core` | **esqueleto agora** |
| `uui-text` | `TextEngine`, `FontSpec`, `FontMetrics`, `Text` | motores de texto, personalidade, `uui-core` | **esqueleto agora** |
| `ubox-ui-era` → **[P]** `uui-theme-era` | temas de época 3.11, 9x, XP-like, 7 e 10/11, paletas, moldura 3.11 | personalidade, apps | existe; o XP ainda resolve para o 9x e passa a ser o XP-like; renomear depois da quarentena do `visual.rs` |
| `uui-theme-msstyles` | lê um `.msstyles` do usuário e pinta a partir dele, por cima do XP-like (§3.6) | personalidade, apps | lugar previsto; espera a especificação da ponte |
| `uui-theme-material` | Material 3 e Material denso, pelos tokens publicados | apps | existe |
| `uui-theme-host` | pintor do host: `DrawFrameControl`, `uxtheme`, WinUI 3, GTK, `QStyle`, AppKit | apps; personalidade no visual nativo | depois |
| `uui-layout` | Measure/Arrange, Grid, StackPanel, Repeater | `uui-core` | depois |
| `uui-core` | árvore de elementos, estado, foco, entrada, acessibilidade, componentes comuns | apps | existe, com o layout dentro dele |
| `uui-render-soft` | software por faixa, região ou buffer inteiro; 8, 16 e 32 bpp; sempre no binário | apps | existe (16 e 32 bpp) |
| `uui-render-gdi` | primitivas do GDI, com "não fiz" por faixa | apps no Windows | depois, depois da medição |
| `uui-render-d3d11`, `uui-render-wgpu` | GPU opcional | apps | depois |
| `uui-text-gdi` | motor de texto pelo GDI, um glifo por caractere | apps no Windows | existe |
| `uui-text-dwrite`, `uui-text-cosmic`, `uui-text-bitmap` | motores de texto | apps, personalidade | depois |
| `uui-platform-win32` | uma árvore numa janela que o host cria: entrada, pintura, popups, escala, acessibilidade | `uui-capi` (`uui.dll`), `poc/leitor` | existe |
| `uui-platform-x11`, `-wayland`, `-web` | janela, entrada, ambiente, apresentação | apps | depois; na web, a página de `uui-docs` faz esse papel |

Dependências entre eles, de baixo para cima:
- `uui-scene` não depende de ninguém;
- `uui-theme` e `uui-text` dependem só de `uui-scene`;
- `uui-layout` não depende de nenhum dos outros;
- `uui-core` depende de `uui-layout`, `uui-theme` e `uui-text`;
- renderers e plataformas dependem de `uui-scene`.

A personalidade fica na metade de baixo, em `uui-scene`, `uui-theme`, `uui-text` e os temas.

Cada crate é, por enquanto, um workspace próprio (como o `ubox-ui-era`). **[P]** Um workspace na raiz do
universal-ui quando houver o segundo crate com código.

A divisão do repositório e dos pacotes de componentes acima desta fronteira (monorepo, workspace na raiz, pacotes
por área, fachada `universal-ui`) foi aprovada em 2026-12-09 e está em [`packages.md`](packages.md).

## 5. O workflow F nesta fronteira

Dois fluxos se encontram aqui:
- os blocos da personalidade seguem o fluxo de blocos paralelos do universal-box;
- os crates `uui-*` seguem o F (`workflows.md`).

O ponto de contato é um só, a lista "Para a integração" do `ORIGEM.md` de cada bloco.

1. **Um bloco nunca edita o universal-ui.** Se faltar uma `Part`, um estado, uma métrica ou uma operação do
   `Target`, o bloco anota em "Para a integração" e pinta o neutro (§3.4). O orquestrador junta essas anotações e
   abre uma rodada F.
2. **Planejador da rodada F:**
   - a régua de modularização é a tabela do §2 (comportamento e geometria observáveis do lado da personalidade;
     pixels do lado do tema);
   - de onde vem o esperado: os números de um tema de época vêm do bridge ou da documentação pública, com a origem
     marcada, como no `ubox-ui-era`.
3. **Céticos do plano e do diff:** as três lentes, mais licença e memória de treino. Pontos específicos desta
   fronteira:
   - **limpeza:** nenhum tipo ou conceito do convidado atravessa (HWND, mensagem, handle, versão);
   - **excesso:** a parte nova não cabe numa que já existe (um bisel cabe em `Edge`) e a operação nova não é
     composição de outras do `Target`;
   - **modularização:** o tema não decide geometria observável, e a personalidade não pinta cromo;
   - **limpeza, tema do XP:** nenhum recurso do Luna, nenhum `.msstyles` real e nada derivado de um no repositório;
     o desenho do XP-like é nosso, uma evocação, sem números tirados de captura do original;
     o leitor do `.msstyles` cita só a ponte.
4. **Testes por artefato:**
   - **imagem:** uma imagem de referência por tema, parte e estado. É trava de regressão do nosso desenho, como as
     25 do `ubox-ui-era`;
   - **texto:** as respostas de `content`, `preferred`, `metric` e `default_colors`;
   - **contrato do `Target`:** a mesma pintura feita inteira e feita por retângulos de clip dá zero pixel diferente
     (a linha "partial repaint" da tabela do F);
   - **comportamento:** os testes da personalidade continuam os do universal-box (B e E), contra o bridge, e não
     comparam pixel de cromo;
   - **`.msstyles`:** arquivos sintéticos gerados por nós a partir da especificação da ponte, com imagens nossas. O
     teste com o arquivo real do usuário é local e manual, e só o texto do resultado é registrado.
5. **Hosts:**
   - `uui-scene` e `uui-theme` não tocam o host: Windows 11, mais a prova de que o binário i586 do rust9x compila;
   - os `uui-text-*` tocam o host e rodam na matriz inteira.
6. **Desempenho:** a trilha separada do F, com a caixa de diálogo de N controles (`tecnica-de-desenho.md` §6).
7. **Portão:** o mesmo do F. Nesta rodada, sem compilação: os céticos podem rodar sobre os documentos e o esqueleto,
   e a compilação é do orquestrador.

## 6. O que vem depois desta rodada

| # | o quê | onde | depende de |
|---|---|---|---|
| 1 | compilar os três esqueletos (alvo da máquina e i586) | orquestrador | — |
| 2 | `ubox-ui-era` implementa `Target` no `Canvas` e `Theme` sobre os pintores: partes existentes, cores recebidas (hoje fixas por versão para não-nativo), `NotDrawn` no resto | rodada F | 1; a reescrita do `visual.rs` sair da quarentena |
| 3 | a paleta da época com os 25 índices do Win32 (o bridge w95 49 dá a faixa 0..24; os padrões de 21..24 são a Q-4 do plano do era) | rodada F + bridge | 2 |
| 4 | a ligação: `Process` guarda `Box<dyn Theme>` e `Box<dyn TextEngine>`; a `Surface` vira `Target` pelo `Canvas` | ligação, universal-box | 1, 2 |
| 5 | renomear `ubox-ui-era` → `uui-theme-era` **[P]** | rodada F | 2 |
| 6 | o Win16 passar a usar o mesmo tema (`18` §5) | universal-box | 4 |
| 7 | o XP-like moderno no `ubox-ui-era`: plano com o desenho (nosso) e a medida no i586 (`tecnica-de-desenho.md` §3.7) | rodada F | 2 |
| 8 | a combinação em camadas de dois temas no `uui-theme` | rodada F | 2; entra junto com o 9 |
| 9 | `uui-theme-msstyles`: leitor e consulta de propriedades | rodada F | a especificação da ponte em `../../universal-box/docs/plataformas/xp/` |

## 7. Pendências para o Eric

| marca | decisão |
|---|---|
| FR1 | o prefixo `uui-` e a pasta plana `crates/` |
| FR2 | `uui-theme` como crate à parte (o trait e as partes), em vez de dentro de `uui-core` ou do tema |
| FR3 | `Theme::draw` por parte e estado, com `NotDrawn`, como forma da fronteira, em vez de um método por controle (forma atual do `ubox-ui-era`) |
| FR4 | o neutro mínimo na personalidade quando o tema responde `NotDrawn` |
| FR5 | `DrawEdge`, `DrawFrameControl` e afins passarem pelo tema (seguem o visual escolhido) |
| FR6 | renomear `ubox-ui-era` |
| FR7 | o workspace na raiz do universal-ui e as dependências do universal-box em `[workspace.dependencies]` |
| FR8 | estes documentos em português, como o pedido desta rodada; o `AGENTS.md` pede specs em inglês |
| FR9 | a fonte de arquivo como um `Theme` comum, em camadas sobre o XP-like (`NotDrawn` e `None` caem na de baixo), com a consulta de propriedades definida quando a ponte chegar |
| FR10 | o que a API de temas responde ao programa com o XP-like ativo e sem arquivo: tema clássico ou propriedades sintetizadas (§3.6) |
| FR11 | com o visual XP-like, o que o `GetSysColor` devolve ao programa. As cores do sistema andam com o visual (`18` §1), mas os valores do XP original seriam cores do Luna. Proposta: os valores da paleta nossa (`tema-xp-like.md` §3), para a face e as cores que o programa usa no fundo dele baterem com o desenho do tema |
