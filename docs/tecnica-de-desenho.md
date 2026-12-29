# Técnica de desenho: decisão de arquitetura

Estado: recomendação **[P]** para o Eric, 2026-12-08. Nada foi medido nesta rodada (rodada sem compilação). Onde a
decisão depende de número, está o plano da medição (§6). A fronteira com a personalidade e os crates estão em
[`estrutura-e-fronteira.md`](estrutura-e-fronteira.md).

## 1. A decisão em resumo

1. **Pipeline em quatro passos:** árvore de elementos → layout Measure/Arrange → cena plana de primitivas →
   renderer. O tema escreve primitivas num `Target` (`uui-scene`) e não sabe qual renderer está por baixo.
2. **O renderer padrão é o de software, por faixas, sobre a região suja.** Ele fica sempre no binário. O buffer
   inteiro retido é uma opção para hosts com memória sobrando, não o padrão.
3. **Não há renderer GDI** (decisão do Eric de 2026-12-25; ver §3.2).
4. **GPU (D3D11, wgpu) em crates opcionais.** São os únicos que desenham os degraus 1 e 2 sem custo alto.
5. **Trocar de renderer com a janela aberta segue o caminho do dispositivo perdido:**
   - o renderer velho é descartado;
   - os caches são recriados sob demanda;
   - a janela inteira é invalidada e a cena é gravada de novo a partir da árvore.
6. **Muitos controles numa janela:** um elemento é uma struct numa arena, sem HWND e sem mensagem. Uma passada
   pela árvore grava a cena de todos os controles da região suja, e uma passada por faixa rasteriza. É aqui que dá
   para ficar mais rápido que o próprio Windows.
7. **Texto atrás do `TextEngine`** (`uui-text`), com quatro motores:
   - GDI e Uniscribe no 9x e no XP;
   - DirectWrite no 7 em diante;
   - cosmic-text nos outros hosts;
   - glifos pré-rasterizados para o mínimo da época.
8. **Inteiros e ponto fixo nos caminhos quentes.** O layout usa 1/64 de pixel em `i32`; a cena e a rasterização,
   pixels inteiros.
9. **Tema do XP (decisão do Eric, 2026-12-08), §3.7:**
   - o padrão é o "XP-like moderno", desenho nosso feito só com o degrau 0 e com máscaras de canto em cache, para
     caber no i586 com 16 MB;
   - um `.msstyles` do usuário é pintado por imagens rasterizadas no tamanho pedido e guardadas num cache com
     orçamento. O `Target` não ganha operação nova;
   - o Luna não entra.

## 2. Pipeline

```
árvore de elementos ──► layout ──► cena plana ──► renderer ──► apresentação
(uui-core)          (uui-layout)  (uui-scene)   (uui-render-*) (uui-platform-*)
  estado, sujo        Measure/       Vec<Prim>     faixa ou GPU,   blit da faixa,
  por eixo            Arrange        por quadro    GPU             SetDIBitsToDevice...
```

### 2.1 Árvore de elementos

- **Elemento:** uma struct numa arena, endereçada por índice e geração. Ele guarda o pai, o primeiro filho, o
  irmão, o tipo do componente, o estado, o resultado do layout e três marcas de sujo: measure, arrange e pintura.
- **Sem objeto por elemento, sem HWND, sem fila de mensagens.** Entrada, foco e teclado são chamadas de função na
  árvore.
- **Listas longas usam virtualização** (o Repeater): só os itens visíveis têm elemento.

### 2.2 Layout

- **Measure/Arrange no modelo do WinUI 3** (MIT, pode ser portado com aviso e atribuição):
  - marca de sujo por eixo;
  - measure pulado quando a restrição não mudou;
  - teto de iterações para layouts que se realimentam.
- **Portes:** Grid, StackPanel e Repeater. O scaffold (`docs/scaffold.md`) fica por cima deles.
- **Unidades (como foi implementado, 2026-12-22):** o layout corre em pixels inteiros da tela. O tema e o app falam em
  pixels lógicos, e cada medida é convertida uma única vez pela escala do host (`uui_scene::Scale`, ponto fixo 16.16).
  Somar medidas já convertidas evita que dois controles iguais saiam de tamanhos diferentes. Só o texto usa 1/64.

### 2.3 Cena plana

- **Forma:** uma `Vec<Prim>` por quadro, na ordem de pintura. A ideia é a `Scene` do GPUI (Apache-2.0), só a ideia;
  código portado entraria com atribuição.
- **`Prim`** é um enum pequeno, com alvo de 24 bytes ou menos. Ele carrega o retângulo e a cor, ou um índice para
  o que não cabe:
  - o padrão 8×8;
  - a máscara ou o glifo no cache do motor de texto;
  - a imagem.
- **Gravação:** o gravador implementa `Target`, então o mesmo código de tema serve à gravação e ao desenho
  imediato.
- **Só a região suja:** a cena tem só o que cruza a região suja. A árvore é percorrida com recorte pelos limites
  de cada elemento.
- **Memória:** a arena da cena é reaproveitada de um quadro para o outro; em regime, nada é alocado.
- **A cena não é retida entre quadros.** Retê-la custaria memória no perfil de 16 MB, e a árvore já é a fonte da
  verdade. Retê-la para o "replay" é uma opção a medir nos hosts com GPU (§3.6).

## 3. Renderers

### 3.1 Software (`uui-render-soft`, sempre no binário)

Três modos, com o mesmo rasterizador:

| modo | memória a 1024×768 | quando |
|---|---|---|
| **faixa sobre a região suja** (padrão) | uma faixa de W × h. Com h = 32: 128 KB em 32 bpp, 64 KB em 16 bpp, 32 KB em 8 bpp | perfil da época, e qualquer host por padrão |
| região suja sobre um buffer retido | a janela inteira: 3 MB em 32 bpp, 1,5 MB em 16, 768 KB em 8 | hosts com memória; quando a exposição de janela for frequente e o host não guardar o conteúdo |
| buffer inteiro, redesenhado todo | o mesmo do anterior | só como referência dos testes (a pintura inteira contra a parcial, zero pixel de diferença) |

**Como a faixa funciona:**
1. a região suja vira uma lista de retângulos;
2. cada retângulo é cortado em faixas horizontais de h linhas;
3. cada `Prim` é registrado nas faixas que cruza (índices por faixa);
4. para cada faixa: rasteriza na memória da faixa, na ordem, e copia a faixa para a tela.

**Por que a faixa é o padrão:**
- O excesso de pintura acontece dentro de uma memória pequena e quente: o fundo do diálogo e, por cima, as faces
  dos controles. Cada pixel vai uma vez para a RAM e uma vez para a placa.
- O buffer inteiro escreve tudo na RAM e lê tudo de novo na cópia.
- No Pentium, a banda de memória é o gargalo provável. A faixa deveria caber no cache L2 externo das placas da
  época.
- A altura da faixa é parâmetro e é medida (8, 16, 32 e 64 linhas, §6).

**Formatos:**
- O rasterizador escreve no formato da tela, para a cópia não converter: 32 bpp XRGB, 16 bpp (565 e 555) e 8 bpp
  com paleta.
- **Conversão:** a cor de uma primitiva é convertida para pixel uma vez por primitiva, nunca por pixel. `fill` vira
  um laço de escrita de 8, 16 ou 32 bits.
- **8 bpp:**
  - cor sólida: a entrada mais próxima da paleta;
  - gradiente e imagem: pontilhado ordenado (matriz de Bayer 4×4);
  - texto nunca é pontilhado;
  - o tema pode pedir o cinza pontilhado da época pelo `pattern`;
  - a paleta: as cores fixas do sistema mais um cubo quando o app é dono da paleta. A troca por paleta de
    identidade é medida no §6.
- **16 bpp:** o pontilhado só em gradiente e imagem.
- **4 bpp (VGA de 16 cores):** o primeiro passo é rasterizar em 8 bpp e deixar a cópia do host converter. Se a
  medição mostrar custo alto, entra um rasterizador de 4 bpp compactado.

**Cópia para a tela:**
- Win32: `SetDIBitsToDevice` da faixa. Medir também uma DIB section com `BitBlt`, e o DirectDraw onde houver.
- X11: `XPutImage` ou MIT-SHM.
- Web: a decisão de renderização na web está em aberto (`AGENTS.md`) e fica fora deste documento.

### 3.2 GDI (`uui-render-gdi`): dropped

**[D] (Eric, 2026-12-25): it is not built.** A difference from the native controls that nobody sees is better than complex adapters. The strips draw everything, on every system. What follows is the plan of before and what the trials measured,
so that nobody has to measure it again.

O GDI aproveita a aceleração 2D da placa da época e serve a qualquer tema que se exprima em primitivas do degrau 0,
não só ao tema do host. Os temas de época são quase só `fill`, `pattern` e máscaras pequenas.

| primitiva | no GDI | senão |
|---|---|---|
| `fill` | `PatBlt` com pincel sólido em cache | — |
| `pattern` | pincel de padrão de um bitmap 8×8 monocromático, com a origem pelo `SetBrushOrgEx` | — |
| `invert` | `PatBlt` com `DSTINVERT` | — |
| `mask` A1 de glifo | o motor `uui-text-gdi` desenha direto com `ExtTextOutW` (gancho entre o motor de texto e o renderer) | faixa em software |
| `mask` A1 que não é glifo, `mask` A8 | — | faixa em software |
| `image` opaca | `SetDIBitsToDevice` | — |
| `image` com alfa | `AlphaBlend`, onde existir (procurado em tempo de execução) | faixa em software |
| `gradient` | `GradientFill`, onde existir | tiras de `fill` |

**"Não fiz" por faixa:**
- Antes de desenhar uma faixa, o renderer confere se todas as primitivas dela têm tradução.
- Se têm, a faixa vai pelo GDI; se não, a faixa inteira vai pelo software e é copiada.
- Como a faixa é sempre de um dono só, a ordem das primitivas nunca se mistura entre os dois caminhos.

**Cintilação:** pintar direto na DC da janela mostra o fundo antes das faces. Dois modos a medir:
- direto na janela;
- numa DC de memória compatível (um DDB, que num driver acelerado pode ficar na memória da placa), com um `BitBlt`
  no fim.

**Trial of 2026-12-25, in a copy, thrown away.** Fills, patterns, runs of letters and small kept images straight to the window, in Windows 95 (emulator, w9x), against the native controls:

| scene | strips | GDI | | scene | strips | GDI |
|---|---|---|---|---|---|---|
| form, all | 2.6 | 0.9 | | button pressed | 3.0 | 2.4 |
| list, all / wheel | 23 / 8.2 | 3.0 / 4.0 | | check box | 3.6 | 3.2 |
| table, all / wheel | 6.2 / 1.9 | 1.2 / 0.9 | | a letter | 2.7 | 2.6 |
| tree, all | 19 | 2.4 | | menu opens and closes | 3.1 | 2.0 |

- The emulator counts nothing for the card, so the gain is smaller on a real machine: whole paints 0.8 to 1.0 by the processor alone (1.3 to 2.0 with the strips of that day), small inputs no gain (estimates).
- The ratios are of the rounds of the trial, before the cheaper walk; those of `native-comparison.md` differ from them by 0.1.
- It pays in w9x and w311 only. In themes with smooth text a menu opens 36 to 53 % slower, and on Windows 11 a form takes 7 times longer: there it stays off.
- What was left was mostly the walk of the engine (67 of the 93 us of a press), not the drawing. The walk was made cheaper after the trial, for every theme and host: that of a press takes 51 now, and the whole press 95 (by strips) (`native-comparison.md`).
- **It flickers:** 4 % of the pixels painted after an input change colour more than once, and 1.5 % in a whole paint. **Not accepted (Eric, 2026-12-25).** The second trial, below, drew in a bitmap and showed it with one copy.
- **The controls of Windows 95 show half a paint too.** In 120 pictures of the screen taken at any moment while a scene that does not change is painted without rest, the part of the window seen with more than one value was: form, native 13.8 % (once the
  window was empty), GDI by us 9.7 %; list, native 1.4 % (with `WS_CLIPCHILDREN`), GDI by us 1.5 %; strips 0 in both.
- **Second trial, off the screen (2026-12-25, stopped when GDI was dropped; not reviewed).** In Windows 95 every bitmap that is not the window is drawn by the processor, so the card helps nothing: all by GDI was slower than the strips in small things.
  The best was a DIB section of 128 KB where GDI writes letters and large fills and we do the rest: form 6,245 to 4,871 us, list 5,913 to 3,867, press 95 to 90, against 1,978, 639 and 75 straight to the window. On Windows 11 letters by GDI lose, and
  fills gain 5 to 14 %. What did pay there needs no GDI: larger strips.
- **Shape (Eric, 2026-12-25):** GDI only in host crates. One place, common to all hosts, decides what goes to the system from what the host says it can do; a host that offers nothing keeps the strips as they are. On paper it fits X11;
  Wayland and the web would offer nothing.
- Found by the review, for the next time: a kept pattern brush keeps its first origin in Windows 95; colours differ from ours in 16 bits; kept images and fonts need a number that is unique in the program.

### 3.3 GPU (`uui-render-d3d11`, `uui-render-wgpu`, opcionais)

- **Crates à parte:** um app que não os pede não os liga. O software continua no binário como reserva.
- **Primitivas:** desenham os degraus 0 a 2 (§3.4).
- **Texto:** os glifos vão para um atlas na placa, a partir do mesmo cache de máscaras do motor de texto.
- **Fora do piso:** o i586 e o 9x não os usam.

### 3.4 Primitivas em degraus

| degrau | primitivas | quem desenha |
|---|---|---|
| 0 | `fill`, `pattern`, `invert`, `mask` (A1, A8), `image`, `gradient` (o trait `Target` de hoje) | todos os renderers |
| 1 | retângulo arredondado com borda suave (por máscara de canto em cache, por raio) e imagem com alfa | software com custo (e com o parâmetro de baixa resolução dos cantos, `AGENTS.md`); GPU |
| 2 | SDF, sombra com desfoque, fundo com desfoque | só GPU |

- **Degradação:** o tema pergunta ao renderer o degrau disponível e cai no desenho do degrau de baixo. O Material
  fica nos degraus 0 e 1, e os tokens `uui.effect.shadow`, `ripple` e `smooth` desligam o que pesa; os temas de época
  ficam no 0.
- **Entrada no `Target`:** as operações dos degraus 1 e 2 entram em rodadas F próprias, quando um tema precisar.
- **Temas de arquivo:** um tema de arquivo (o `.msstyles`, §3.7) entra pelo mesmo `Target`: pinta com `image`. O
  custo dele é o da rasterização da parte no tamanho pedido, feita uma vez e guardada em cache, mais a cópia com
  alfa a cada pintura.

### 3.5 Inteiros e ponto fixo

- **Por quê:** o x87 no i586 é "unsound" para o Rust.
- **Caminhos quentes:** layout, cena, rasterização, pontilhado, gradiente e mistura de alfa usam só inteiros.
- **Alfa:** `(a·x + (255−a)·y + 127) / 255`, com a divisão trocada por multiplicação e deslocamento.
- **Gradiente:** DDA inteiro.
- **Unidades:** layout e cena em pixel inteiro da tela; texto em 1/64 de pixel (§2.2).
- **Motores de texto que devolvem frações** (DirectWrite, cosmic-text): convertem na borda do motor.
- **Ponto flutuante:** só fora do piso, em código que roda em host com SSE2 (o renderer de GPU, por exemplo).

### 3.6 Troca de renderer com a janela aberta

```rust
// esboço; entra em uui-scene com o primeiro renderer
trait Renderer {
    fn tier(&self) -> u8;
    fn render(&mut self, scene: &Scene, dirty: &[Rect]) -> Result<(), Lost>;
    fn resize(&mut self, width: i32, height: i32) -> Result<(), Lost>;
}
```

- **Perda e troca pelo mesmo caminho:** perder o dispositivo e trocar de renderer são o mesmo evento.
  1. o renderer velho é descartado;
  2. o novo é criado;
  3. a janela inteira é invalidada;
  4. no quadro seguinte a cena é gravada de novo a partir da árvore.
- **Caches:** ficam do lado da CPU, por identificador estável: o glifo por (`FontId`, unidade, suavização) e a
  imagem por id. O renderer novo carrega de novo sob demanda.
- **Replay:** é a gravação de novo a partir da árvore, que custa uma passada pela árvore. Guardar a última cena
  economizaria essa passada, à custa de memória; fica como opção a medir nos hosts com GPU, desligada no perfil da
  época.
- **Testes:**
  - trocar software → GPU → software com a janela aberta dá a mesma imagem da pintura inicial (zero pixel de
    diferença nos temas de época);
  - um `Lost` simulado no meio do quadro não deixa resto na tela.

### 3.7 O tema do XP no hardware mínimo

Decisão do Eric (2026-12-08):
- o Luna não entra: nenhum recurso visual da Microsoft;
- o padrão é um "XP-like moderno", desenho original nosso, inspirado na época;
- um `.msstyles` fornecido pelo usuário é suportado como fonte de tema;
- o formato e o comportamento da API de temas chegam pela ponte (`../../universal-box/docs/plataformas/xp/`).

A fronteira dessas fontes está em `estrutura-e-fronteira.md` §3.6.

**XP-like moderno: regras de desenho para caber no i586 com 16 MB.**

O tema vale para tudo, dos controles à barra de tarefas e ao Iniciar (decisão do Eric, 2026-12-08: os controles do
XP também são protegidos). As medidas, a paleta e as regras de cada controle estão em
[`tema-xp-like.md`](tema-xp-like.md). Ele tem dois modos com a mesma geometria:
- **moderno:** cantos A8 com no máximo 2 px de borda suave; degradê de uma cor por linha;
- **época:** cantos A1 sem anti-aliasing; degradê em faixas de 4 px; em 8 bpp, cor sólida.

| recurso visual | como | custo |
|---|---|---|
| superfícies com volume (título, botões, abas) | `gradient` vertical, em DDA inteiro | uma escrita por pixel, como o `fill` |
| cantos arredondados | máscaras de canto A1 ou A8 por raio, de um conjunto pequeno de raios fixos, geradas uma vez | poucos KB no total; quatro `mask` por controle |
| bordas, foco, separadores | `fill` de 1 px e `pattern` | o mesmo do 9x |
| sombra, desfoque, transparência da janela | não usa | — |
| 16 bpp | gradiente com pontilhado ordenado | — |
| 8 bpp | o tema troca o gradiente por cor sólida da paleta, para ficar limpo e barato | — |

- **Moldura:** a janela de topo continua retangular. Os cantos de cima são pintados com máscara sobre a cor de fundo,
  sem mudar a forma da janela no host.
- **Desenho e origem:** o desenho é nosso e é uma evocação (`18-visual-dos-controles.md` §3). Nenhum número sai de
  captura do original. O que o `GetSysColor` devolve ao programa com este visual é a pergunta FR11 de `estrutura-e-fronteira.md`.
- **Meta de custo:** pintar um controle no XP-like custa até 1,5× o mesmo controle no 9x (H6, §6.5). A contagem
  de primitivas por parte está em `tema-xp-like.md` §6: um botão no modo época é 1 `gradient`, 4 `fill` e 4
  `mask`.
- **Ícones e papel de parede:** são nossos e ficam fora do caminho quente. Os glifos do tema são máscaras A1 de
  tabelas nossas.

**`.msstyles` do usuário: como pinta sem estourar o perfil.**
- **Leitura sob demanda:** o leitor só decodifica as partes que forem pedidas.
- **Cache de imagens:** cada (parte, estado, tamanho) é rasterizado uma vez numa imagem com alfa pré-multiplicado e
  guardado num cache com orçamento fixo **[P]**: 512 KB no perfil de 16 MB, descartando a menos usada.
- **Escala inteira:** a regra de escala das imagens do arquivo vem da especificação da ponte, sem ponto flutuante.
- **Pintura:**
  - `image` com `Premultiplied`, com mistura de alfa inteira no software;
- **Em 16 e 8 bpp:** a mistura acontece no formato da tela, e o custo por pixel é medido.
- **Partes que o arquivo não tem:** caem no XP-like, que fica por baixo como camada.
- **O que medir:** o tamanho do arquivo e a memória do leitor dependem do formato. Ficam para quando a ponte chegar.

## 4. Muitos controles numa janela

**No Windows nativo, cada controle é uma janela.** O que o contrato público já diz custar por controle:
- uma mensagem `WM_PAINT` própria, com `BeginPaint` e `EndPaint`, e uma DC;
- o recorte entre irmãos e filhos (`WS_CLIPSIBLINGS`, `WS_CLIPCHILDREN`);
- um `WM_CTLCOLOR*` ao pai a cada pintura;
- uma mensagem para ler ou mudar estado (`BM_GETCHECK`...);
- a seleção de objetos do GDI em cada DC.

Num diálogo de 200 controles, são 200 ciclos desses a cada pintura completa.

**No universal-ui:**
- **uma passada:** a árvore é percorrida uma vez, com recorte pela região suja, e grava de 3 a 6 primitivas por
  controle;
- **uma rasterização por faixa:** todos os controles da faixa saem juntos, e a cópia para a tela é uma por faixa,
  não uma por controle;
- **estado:** é campo da struct, e mudá-lo marca só o retângulo do controle;
- **entrada e foco:** o teste de acerto e o foco são da árvore, e o teclado é chamada de função;
- **acerto:** com muitos elementos, uma grade de baldes por janela. Medir antes de fazer.

**O que se perde sem um HWND por controle, e precisa de substituto:**
- **acessibilidade:** um provedor por elemento: fragmentos do UIA no 7 em diante e `IAccessible` com ids de filho
  no 9x e no XP. É um risco a medir com o NVDA no XP;
- **ferramentas que inspecionam por HWND:** não veem os controles. Aceito;
- **IME:** a posição da composição é por janela, e o campo de texto informa a posição do cursor.

**Na personalidade, os HWNDs ficam:** são observáveis (`GetDlgItem`, subclassificação, `WM_CTLCOLOR*`), e nenhuma
mensagem pode ser pulada. Os ganhos lá são outros:
- a mensagem é uma chamada de função no host;
- todos os filhos de uma janela de topo pintam na mesma `Surface` (o desenho de hoje);
- a apresentação é uma por janela de topo.

A passada única sem HWND é vantagem dos apps do universal-ui, a começar pelo configurador.

## 5. Texto

O trait é `uui_text::TextEngine`: abrir fonte, métricas, avanços, desenhar. Medir e desenhar passam pelo mesmo
motor.

| motor | host | como rasteriza | observação |
|---|---|---|---|
| `uui-text-gdi` | 9x, XP (e reserva em qualquer Windows) | **Feito (2026-12-23):** `TextOutW` numa DIB section de 32 bpp, um glifo por caractere, recortado em máscara A8 para o cache; sem escrita complexa e sem kerning. | Previsto: Uniscribe (`usp10`) para escrita complexa onde existir. Quais funções `W` de texto o 95 tem: teste na sessão, no host 95; a reserva é a versão `A` com a página de código do host |
| `uui-text-dwrite` | 7 em diante | análise da sequência de glifos em máscara A8 | sem subpixel: compomos sobre fundos quaisquer |
| `uui-text-cosmic` | Linux, macOS, outros | cosmic-text com as fontes do host | licença a conferir ao entrar (o projeto declara MIT/Apache-2.0) |
| `uui-text-bitmap` | o mínimo da época | máscaras A1 pré-rasterizadas | ver abaixo |

**`uui-text-bitmap`:**
- **De onde vêm as máscaras:** são geradas na primeira execução, ou na instalação, pelo motor do próprio host
  (`uui-text-gdi`), nos tamanhos que o tema usa, e gravadas num arquivo de cache fora do repositório. Nenhuma fonte
  entra no repositório (`AGENTS.md`).
- **Ganho:** a partida lê o cache em vez de rasterizar.
- **Limite:** uma unidade vira um glifo; não há escrita complexa.

**Cache de glifos:**
- chave: (`FontId`, unidade ou glifo, suavização);
- as máscaras ficam numa arena com orçamento fixo **[P]**: 128 KB no perfil de 16 MB, com descarte do menos usado.

**Personalidade:** nos testes sem janela, a fonte sintética do `ubox-win-draw` é embrulhada num `TextEngine`.

## 6. Plano de medição

> **Plano de antes de 2026-12-25.** O que nele fala do renderer GDI (modo B, H2, passo 5) não vale mais: ele não será construído (§3.2).

### 6.1 O programa

- **O que é:** `uui-bench-dialog`, um programa nosso, i586, compilado com o rust9x, com um diálogo de N controles.
- **Composição:** linhas de rótulo, campo, check box, rádio e botão, e uma caixa de grupo a cada dez linhas.
- **N:** 10, 50, 200 e 500.
- **Layout fixo:** os retângulos vêm de uma fórmula de grade, iguais em todos os modos. A medição não espera o
  `uui-layout`.

| modo | o que desenha |
|---|---|
| **A, nativo** | `CreateDialogIndirect` com o modelo montado na memória: controles reais do host, no visual do host |
| **B, GDI** | a cena com o tema 9x do `ubox-ui-era`, pelo `uui-render-gdi`; diretamente e por DC de memória |
| **C, faixa** | a mesma cena pelo `uui-render-soft` por faixas (h = 8, 16, 32 e 64) |
| **D, buffer** | a mesma cena pelo software com buffer retido |

B, C e D usam o mesmo texto (`uui-text-gdi`, com a fonte de GUI do host).

**Tema:** B, C e D rodam com três temas.
- 9x;
- XP-like, quando existir, nos dois modos (moderno e época);
- `.msstyles`, só na máquina de quem tiver o arquivo: o arquivo nunca vai para a VM versionada nem para o
  repositório.

### 6.2 Operações

| id | operação | repetições |
|---|---|---|
| O1 | criar e primeira pintura: do `CreateWindow` até a pintura acabar (`GdiFlush`) | 10 |
| O2 | repintura completa: invalidar tudo e `UpdateWindow` | 20 |
| O3 | um controle: alternar uma check box e repintar | 100 |
| O4 | percorrer o foco com Tab por todos os controles | 1 volta |
| O5 | exposição: tirar de cima uma janela que cobria metade do diálogo | 20 |
| M | memória do processo depois de O1, e o tamanho do executável | 1 |

A memória é a privada no NT e a diferença do `GlobalMemoryStatus` no 9x.

### 6.3 Onde roda

| onde | como | o que vale |
|---|---|---|
| QEMU `-cpu pentium -m 16`, Windows 95 local | `-icount shift=4` (relógio virtual por instrução, ~62 M instruções por segundo; a potência de 2 mais perto de um Pentium 75). Duas placas: `-vga std` e `-vga cirrus` | números repetíveis em instruções, não em ciclos. Cache e latência de memória não são imitados, então a vantagem da faixa aparece menor do que é |
| a mesma VM, placa `std` | o driver do 95 desenha em software dentro do convidado | limite de baixo do GDI: nenhuma aceleração |
| a mesma VM, placa `cirrus` | o QEMU imita o motor de blit da Cirrus, mas com `-icount` esse trabalho não custa instruções ao convidado | limite de cima do GDI: aceleração de graça. **Por isso o GDI no QEMU é só indicativo** |
| Windows 11 local | nativo | ordem de grandeza moderna; nenhuma regressão no host atual |
| Windows 9x embutido no Rust-DOS | o método `/time` de contar instruções (`workflows.md`, trilha de desempenho) | confirmação do QEMU com outro emulador |
| **[P]** 86Box, Pentium 75 com S3 Trio64 ou Cirrus | emula a época com tempos de placa. É ferramenta, não fonte | a única resposta séria para "GDI acelerado contra faixa". Fora da matriz hoje (`workflows.md` P8) |

### 6.4 Medida e artefatos

- **Relógio:** `QueryPerformanceCounter` onde existir; senão `GetTickCount` sobre muitas repetições. No QEMU com
  `-icount`, o RDTSC dá o mesmo relógio virtual.
- **Estatística:** uma rodada de aquecimento, depois dez; registra a mediana e o p90.
- **`BENCH.TXT`:** uma linha por `host modo N h operação mediana_us p90_us execuções`, com data, host e método
  (`workflows.md` P10).
- **`BENCH-<modo>-<N>.BMP`:** a janela copiada pelo próprio programa.
- **Paridade:** B, C e D têm de dar zero pixel de diferença entre si, com o texto mascarado se o caminho do texto
  diferir. Isso testa o renderer GDI. A nunca é comparado por pixel, só por tempo.

### 6.5 Hipóteses e o que cada resultado decide

| hipótese | se confirmar | se não |
|---|---|---|
| H1: C fica a até 1,25× de A com N = 10 e é mais rápido com N ≥ 50 | a faixa é o padrão no 9x | procurar o custo por primitiva antes de qualquer trabalho no GDI |
| H2: B ganha de C em preenchimentos grandes com aceleração e perde com muitas primitivas pequenas | GDI como opção, ou escolhido por faixa pela área média das primitivas | GDI fica fora do perfil padrão |
| H3: a faixa ótima está entre 16 e 32 linhas | fixar o padrão | o padrão vem da medida |
| H4: C acrescenta menos de 200 KB ao processo a 1024×768 | o perfil de 16 MB está de pé | rever o cache de glifos e a cena |
| H5: D ganha de C em O5 (exposição) | buffer retido opcional onde houver memória | a faixa basta |
| H6: o XP-like custa até 1,5× o 9x em O2, em 16 bpp | o XP-like fica como padrão do XP também no i586 | simplificar o desenho (menos gradiente, menos cantos) antes de mexer no renderer |
| H7: o `.msstyles` com o cache quente custa até 2× o XP-like em O2, e o cache cabe em 512 KB com N = 200 | suportado no perfil de 16 MB | no perfil de 16 MB, o `.msstyles` fica desligado por padrão ou com cache maior, por decisão do Eric |

## 7. O que fazer primeiro

> **Plano de antes de 2026-12-25.** O que nele fala do renderer GDI (modo B, H2, passo 5) não vale mais: ele não será construído (§3.2).

1. **Compilar os esqueletos** `uui-scene`, `uui-theme` e `uui-text`, no alvo da máquina e no i586 (orquestrador).
2. **O `ubox-ui-era` implementar `Target` e `Theme`** (`estrutura-e-fronteira.md` §6). Isso destrava a
   personalidade, que é o consumidor de agora.
3. **`uui-render-soft` mínimo:**
   - o `Canvas` imediato (o do era, movido);
   - o gravador da `Scene`;
   - o rasterizador por faixa em 32 bpp;
   - o teste: faixa contra imediato, zero pixel de diferença.
4. **O programa do §6 com os modos A, C e D**, no Windows 11 e no QEMU. Isso responde H1, H3, H4 e H5 sem
   construir o GDI.
5. **`uui-render-gdi` mínimo,** só se H1 deixar dúvida ou H2 parecer promissora: `fill`, `pattern`, `invert` e o
   gancho do `ExtTextOutW`. Depois, rodar o modo B.
6. **16 e 8 bpp**, com o pontilhado.
7. **`uui-layout`, depois `uui-core`,** a caminho do configurador.

Em paralelo, sem depender dos passos acima:
- **o XP-like moderno no `ubox-ui-era`,** depois do passo 2, medido com H6;
- **o `uui-theme-msstyles`,** quando a especificação da ponte chegar, medido com H7.
8. **GPU por último.**

**Por que nessa ordem:**
- a personalidade precisa do tema já;
- medir a faixa contra o nativo decide se vale construir o backend GDI;
- a medição não precisa de layout.

## 7.1 Built and measured: the software renderer (2026-12-23)

**What a host calls.** `uui_render_soft::Bands<P>`, one for the whole program:
`bands.paint(size, &ui.take_damage(), back, |t| ui.paint(t), |rect, pixels, stride| copy)`. Each dirty rectangle is painted
in a buffer of at most 64 KB and 1,024 rows (`Bands::with(rows, bytes)`; 256 KB in the windows of `uui-platform-win32`), and each strip goes to the host when it is ready. A
rectangle that fits in one strip is drawn straight in it. `P` is the format of the screen: `u32` (`0x00RRGGBB`), `Rgba`
(canvas) or `Rgb565` (gradients and images dithered). `Pixels<P>` is still there for a whole image.

**How.**
- A rectangle larger than a strip is drawn once in a flat list (`Scene`, 20 bytes for each thing drawn), and the list is
  painted for each strip. Going through the tree once for each strip was measured too and lost (table). It is also not what
  the tree expects: a ripple counts as finished only when all of it was painted in one call.
- The list keeps a rounded rectangle, a line or a shadow as one item (`Target::shape`), and a glyph seen before is not copied
  again. A fill of the whole rectangle throws away what is below it; in each strip, what is below the last fill of the
  whole strip is skipped. Other hidden parts are painted: the overdraw is about 1.1.
- Coverage of round shapes: where the border crosses each line of samples, not 16 tests for each pixel. This, and not
  the strips, is what made Material faster. A cache of corners was not needed.
- Mixing: two components in one multiplication, no division, the same rounding as before.

**Times.** Microseconds, the lowest median of 4 runs of `uui-bench time`, 800 × 600, on the development machine (20 threads), shared
with other work. "Before" is the old renderer and the old shapes with the same tree. `release` is the profile of the repository
(`opt-level = "s"`); `pentium` is a build for i586 without MMX or SSE, with its own std, on the same processor: it shows
the cost of the code, not of the memory of an old machine.

| build | operation | before | whole buffer | strips, tree again | **strips, list** | strips, 565 |
|---|---|---|---|---|---|---|
| x64, `opt-level = 2` | w9x, all | 166 | 165 | 159 | **138** | 106 |
| | Material, all | 546 | 255 | 276 | **225** | 188 |
| | Material, hover | 16.9 | 5.9 | 5.6 | **5.6** | 5.2 |
| | Material, scroll of 500 | 540 | 238 | 282 | **214** | 174 |
| x64, release | w9x, all | 210 | 207 | 214 | **198** | 173 |
| | Material, all | 791 | 314 | 366 | **302** | 271 |
| i686, `opt-level = 2` | w9x, all | 199 | 195 | 212 | **175** | 145 |
| | Material, all | 608 | 299 | 371 | **281** | 247 |
| pentium, release | w9x, all | 279 | 278 | 314 | **277** | 259 |
| | Material, all | 1176 | 499 | 594 | **500** | 470 |
| | Material, toggle | 39.7 | 15.3 | 15.1 | **15.2** | 14.8 |

**Memory**, without the tree: 1875 KB before, about 90 KB now (62 of the strip and the rest of the list and its indexes); a
whole 565 buffer would be 937 KB. Every pixel is still copied once to the screen (480,000 for a whole paint). Pixels
written: w9x 568,534 before and now; Material 550,554 before, 531,364 now.

**In the browser**, page Overview, 14 examples: 35.8 MB of engine memory before, 2.0 MB now, the same pixels in every canvas.
A paint takes about the same time (1.0 to 1.5 ms before, 1.2 to 1.5 ms now), although the desktop behind a window is drawn
again at each paint.

**The same pixels.** `uui-bench hash FILE [whole|bands|walk] [32|canvas|565]`: whole and strips are equal in 32 bits, canvas and 565,
in every example and theme, and equal to the old renderer over the same tree.

**Not done:** complex scripts and kerning in `uui-text-gdi` (§5), 8 bits with a palette, 555, a Pentium or a real card (a modern processor hides the cost of the memory, which
is what the strips are for), the rows of the squircle of the iOS theme, which still samples every pixel. `opt-level = 3`
only for `uui-render-soft` gave about 5 % for 5 KB on x64; the profile was left as it is.

**On a real Windows 95 (2026-12-23).** [`poc/w95`](windows-95.md) runs the final tree of the day in a real Windows 95, in an emulator at the speed of a 486, a P100, a P166 and a P233.
On a P100: what is small moves well (a bar 60 frames a second, a ring 30, a switch, a hover, a ripple); a menu, a dialog, an expander, a side bar or a list that glides has two frames in
half a second, and is seen later than with movement off. The `Pacer` finds it out by itself when the program is in constant use, but did not with a menu now and then: one quick
frame made it forget the slow ones, and now it takes 30. The strip has to have the format of the screen (565 on 16 bits, or the copy costs 12 to 17 times more); `SetTimer` gives 18 frames a
second and `timeSetEvent` 60. From `opt-level` "s" to 3 there are 3 to 15 %; painting less is what counts: a parent that paints nothing was painted again with the whole window when a child
moved, and that was half of an expander. That and four other measured changes are in the engine now, after these numbers; the README has what each gives.

**What scrolls is moved (2026-12-24).** A host that can move pixels on the screen calls `Ui::take_slides` in place of `take_damage_in`: first it moves each `Slide` (an area, `dx`, `dy`), and then it paints
the damage. `take_damage` still answers all of the area. A component that scrolls its children (`Scroll`, and a box of `uui-view` with `overflow_y_scroll`) says so with `Widget::scrolls`, and
the layout does it when all of them went the same way; one that paints its own rows does it with `Paint::in_scroll`, `ScrollBar::glide_rows` and `ScrollBar::scrolled` (list, table, tree, side bar), or only with
`ScrollBar::jumped` when its rows do not glide (text area, task pane, menu and the lists that drop).
- **A table** moves its rows up and down and, from side to side, its headers with them. **A text area** moves its lines also when typing or choosing text scrolls it: only the lines that changed are painted. What is in the padding below the
  last line is painted at each step, since a line shows there only when it starts above it.
- **What moves is the old picture**, with all that is over and under it. So when an area moves, what is there is painted once more on a target without pixels (`still.rs`): one colour from side to
  side counts for nothing; anything else that stands still (header, corners, layer, shadow, tooltip, frame over the children) is damage where it is and where its picture goes.
- Damage that was waiting goes along. Steps of one frame add up. At most 4 areas; one inside another, a step larger than the area, a layer or an ancestor on its way, and three fourths or more to be painted are damage.
- **Gradients and images** are dithered by place in 16 bits, so with one in what moves only steps of whole blocks of 4 are moved; a pattern anchored at the window needs 8. In 32 bits any step is. A gradient, an image or a pattern *under* what moves is always painted.

- **On Windows** (`uui-platform-win32`) the pixels of the window are moved with `ScrollDC`, on the DC that is painted next. What is painted next (the row under the pointer, the thumb) is left out of the move, so that no pixel is seen with what was there before: one `BitBlt` with those places
  out of the clip, and only when all of the area shows; where a window is over a part of it, all of it is painted. In a move with nothing to leave out, as follows. What came from under another window, or was still to be asked for by the system, is
  painted; the whole area is, with child windows in it, a window over it (or over a panel it is in) that the system does not take out of its DC, or a mirrored window. `WM_PAINT` and `WM_PRINTCLIENT` never move anything. A popup moves its kept image:
  `Slide::root` says which surface. For 800 × 600 on Windows 11 the move takes 13 to 15 µs, the copy of the whole window 430 to 450 and that of a strip of 48 rows 42.

- **On Windows 95**, in the emulator at the speed of a P100, a step of a list went from 69 to **35 ms** in w9x, from 118 to **55** in Material and from 97 to **27** in WinUI 3 ([`poc/w95`](windows-95.md)).

A turn of the wheel of 48 pixels, 800 × 600, 500 rows, `opt-level = 2`, `uui-bench time` (`paints` is the host that cannot move). Microseconds are of a shared machine; the pixels are exact.

| | painted before | painted | moved in memory | time before | time |
|---|---|---|---|---|---|
| w9x, nodes in a `Scroll` | 480,000 | **50,913** | 432,768 | 335 | **124** |
| w9x, `List` | 479,264 | **85,617** | 427,440 | 415 | **160** |
| Material, nodes | 480,000 | **51,130** | 434,976 | 519 | **171** |
| Material, `List` | 476,864 | **47,240** | 429,632 | 356 | **159** |
| Material, a frame of a glide, nodes | 480,000 | **16,349** | 466,496 | 539 | **106** |
| Material, a frame of a glide, `List` | 474,416 | **13,432** | 460,992 | 335 | **127** |
| w9x, table of 4 columns | 465,596 | **81,671** | 414,180 | 742 | **171** |
| w9x, tree | 479,264 | **80,460** | 427,440 | 458 | **149** |
| w9x, side bar | 480,000 | **91,965** | 432,768 | 330 | **158** |
| w9x, text area | 466,236 | **58,623** | 406,232 | 1644 | **1211** |
| Material, table | 432,064 | **46,340** | 385,728 | 355 | **143** |
| Material, a frame of a glide, table | 429,840 | **12,756** | 417,088 | 342 | **120** |
| Material, tree | 476,864 | **47,240** | 429,632 | 343 | **157** |
| Material, side bar | 480,000 | **46,224** | 434,976 | 261 | **103** |
| Material, text area | 446,970 | **65,018** | 380,620 | 1213 | 1234 |

The time of the text area is not of the paint: it wraps its 500 lines again several times for each event. That was so before, and is still to be improved.

Of what is left, 37,632 are the rows that came in; the rest is the bar and the row under the pointer, where it was and where it is.

**The same on the page (2026-12-24).** `site.js` moves the pixels in the canvas with two `drawImage`, through a second canvas that is kept for a second. A canvas that draws itself needs one call, but with the canvas in
memory Chrome copies all of it first, and that took up to twice the time of painting. Milliseconds of a scroll step in the thread of the page, 200 to 300 steps, 1 or 2 runs, with headless Chrome 159 and Firefox on the
development machine, shared. "Card" and "memory" is where the canvas is (`--disable-gpu` in Chrome, `gfx.canvas.accelerated` in Firefox).

| canvas, a scroll step of 24 or 48 px | paint | draws itself | **through another** |
|---|---|---|---|
| Chrome, card, 720 × 172, a list in half of it | 0.47 | 0.42 | **0.45** |
| Chrome, card, 1000 × 300 | 0.94 | 0.62 | **0.65** |
| Chrome, card, 2000 × 600 (200 %) | 1.65 | 0.82 | **0.88** |
| Chrome, card, 3000 × 900 (300 %) | 2.54 | 0.90 | **0.93** |
| Chrome, memory, 720 × 172 | 0.46 | 0.52 | **0.51** |
| Chrome, memory, 2000 × 600 | 1.78 | 2.95 | **1.65** |
| Chrome, memory, 3000 × 900 | 2.54 | 5.18 | **2.64** |
| Firefox, 1000 × 300 | 1.15 to 1.39 | 0.85 to 0.95 | **0.99 to 1.09** |
| Firefox, 2000 × 600 | 2.24 to 3.67 | 2.33 to 2.37 | **2.59 to 5.77**, always more than painting |

- Nothing tells a page where its canvas is, so each example finds out: its first 48 scroll steps in a size move and paint in turns, and the way that wins more often stays. In the runs it kept the faster one where the difference was
  clear. The engine is told with the answer of `page.slide`: when it is false, all of the area is painted.
- The pixels are the same: they are opaque and go to whole places, with the smoothing off. `test.mjs` ("what scrolls is moved") compares the canvas with a whole paint in every theme, on the card and in memory, at 100, 125
  and 150 %, with a display that is not sRGB, out of the screen for a while and with another size. Reading them back (`getImageData`) would be no way: some browsers change what is read, for privacy. [prior knowledge]
- The desktop behind a window example is the root of its tree, so what scrolls over it is known not to be over one colour.
- When the card goes away, so does the image: at `contextrestored` everything is painted again.
- Not measured: Safari, a telephone, Chrome 77 and Firefox 98 themselves. All that is used (`drawImage` with a canvas, `copy`) is older than them; `contextrestored` is newer, and there nothing happens, as before.

## 7.2 Measured: the ribbon in the page of somebody else (2026-12-29)

`uui-web.wasm`, with the ribbon, its menus and all the themes, built by `bindings/web/build.mjs`:

| | raw | gzip | Brotli |
|---|---|---|---|
| the module (`opt-level = "s"`, as released) | 1,485,236 | 552,254 | 428,668 |
| the same with `opt-level = "z"`, a little earlier, not used: its speed was not measured | 1,323,750 | 495,767 | 386,560 |
| the script, all files together, not minified | 77,336 | 24,141 | 21,010 |

By the names of its functions, about a third of the code is of the themes (some 400 KB of 1,262, before compression), 197 KB of `uui-core` and 173 KB of `uui-ribbon`. A module with fewer themes was not built.

Memory with five popups open, one over the other (the panel of a group, and a menu with three more inside), in Chrome, a ribbon 330 CSS pixels wide. `bindings/web/test.mjs` prints it:

| theme, scale | module, one ribbon | with the popups | canvases, one ribbon | with the popups |
|---|---|---|---|---|
| Material, 1 | 1,600 KB | 1,984 KB | 233 KB | 876 KB |
| WinUI 3, 1 | 1,536 KB | 2,048 KB | 193 KB | 1,147 KB |
| 9x, 1 | 1,472 KB | 1,664 KB | 152 KB | 344 KB |
| Material, 2 | 1,600 KB | 3,328 KB | 933 KB | 3,502 KB |
| WinUI 3, 2 | 1,600 KB | 3,456 KB | 773 KB | 4,587 KB |
| 9x, 2 | 1,600 KB | 2,176 KB | 608 KB | 1,373 KB |

- The canvases are counted as four bytes for each pixel; what the browser keeps besides was not measured. The heap of the script was about 2 MB, 0.25 MB of it for the popups, and it has the test page too.
- The memory of a module never shrinks: what five popups took stays for the next ones.
- On the development machine, 1280 CSS pixels wide, Material: the first ribbon of a page is there in 70 to 80 ms, and a second one in 5 to 9 ms (one run at each of the scales 1 and 2). A picture after the change of one command takes 0.2 ms.
- Not measured: an old machine, another browser, the time to load from a network.

## 8. De onde vêm as ideias

| ideia | origem | como entra |
|---|---|---|
| cena plana de primitivas | `Scene` do GPUI (Apache-2.0) | ideia; código portado leva aviso e atribuição |
| Measure/Arrange, Grid, StackPanel, Repeater | WinUI 3 (MIT) | pode ser portado com aviso e atribuição no arquivo e no `ORIGEM.md` |
| Slint | GPL-3.0, royalty-free ou comercial | só estudo do desenho; nada copiado |
| faixas, retângulos sujos, pontilhado ordenado (Bayer), DDA inteiro, cache de glifos | algoritmos comuns | — |
| primitivas do GDI e do DirectWrite citadas | contrato público das funções | registrar em `../../universal-box/docs/projeto/fontes-publicas.md` quando o backend for escrito |
| rust9x | MIT/Apache-2.0 | cadeia de compilação |
| cosmic-text | declara MIT/Apache-2.0 | dependência; licença conferida ao entrar |
| XP-like moderno | desenho nosso, inspirado na época | nenhum recurso do Luna (decisão do Eric, 2026-12-08) |
| leitor do `.msstyles` | só a especificação da ponte | o uxtheme do Wine é LGPL e fica fora; outro leitor só com licença compatível com a MPL-2.0 |

## 9. Pendências para o Eric

| marca | decisão |
|---|---|
| TD1 | a faixa sobre a região suja como renderer padrão, e o buffer retido como opção |
| TD2 | respondida (Eric, 2026-12-25): sem backend GDI (§3.2) |
| TD3 | a cena não retida entre quadros (o replay é a gravação de novo a partir da árvore) |
| TD4 | respondida pela implementação (2026-12-22): layout em pixel inteiro da tela, escala 16.16 aplicada uma vez por medida |
| TD5 | o orçamento do cache de glifos no perfil de 16 MB |
| TD6 | o `uui-text-bitmap` gerado do host na primeira execução |
| TD7 | sem objeto desde que o GDI saiu (2026-12-25) |
| TD8 | a ordem do §7 |
| TD9 | as regras de desenho do XP-like (degrau 0, máscaras de canto, cor sólida em 8 bpp, janela retangular) |
| TD10 | o orçamento de 512 KB do cache de imagens do `.msstyles` no perfil de 16 MB |
