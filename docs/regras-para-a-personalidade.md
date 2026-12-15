# Desenho na personalidade: o que segue o universal-ui (contrato: `universal-ui/docs/estrutura-e-fronteira.md`)

1. A personalidade é dona de tudo que o programa observa: mensagens e a ordem delas, notificações, `WM_CTLCOLOR*`, foco, teclado, `GetSystemMetrics`, `GetSysColor`, `WM_NCHITTEST`, `AdjustWindowRect`, retornos e retângulos ajustados. Os valores vêm do bridge da versão.
2. Nenhum pixel de cromo é pintado pela personalidade: botão, caixa, rádio, grupo, borda de campo, botão do combo, barra de rolagem, moldura, título, menus, foco, `DrawEdge`, `DrawFrameControl`. Chame `theme.draw(target, Part::…, rect, state, colors)` de `uui_theme`.
3. `colors` é sempre a tabela atual do `GetSysColor` da personalidade (`&[COLORREF]`). Os valores iniciais dela vêm de `theme.default_colors()`.
4. Geometria e métricas são da personalidade, pelo bridge. `theme.metric(…)` só onde o bridge não fixa nada, e o uso fica marcado como escolha (`choice_`).
5. O cromo é pintado no momento e na superfície em que o original o pintaria: no tratamento padrão de `WM_PAINT`, `WM_NCPAINT` e `WM_ERASEBKGND`, antes do que o programa desenhar por cima.
6. Clip: para cada retângulo da região de atualização, chame `target.set_clip(r)` e repita o `draw`.
7. Rótulo: a posição vem de `theme.content(…)`, a cor e o relevo de `theme.label(…)`. O texto é medido e desenhado pelo mesmo `uui_text::TextEngine`. As regras do `DrawText` são da personalidade: quebra, `&`, reticências, tabulação.
8. Se `draw` devolver `Drawn::NotDrawn`, pinte só o neutro: fill de `COLOR_BTNFACE` e contorno de 1 px em `COLOR_WINDOWFRAME`. Anote a parte em "Para a integração". Nunca imite a época por conta própria.
9. Faltou uma `Part`, um estado, uma métrica ou uma operação de `Target`? Não edite o `universal-ui`: anote em "Para a integração" no `ORIGEM.md`.
10. Nenhum tipo do convidado (HWND, mensagem, endereço, handle do GDI) entra numa chamada ao `universal-ui`. Converta antes.
11. As chamadas ao tema ficam num módulo só do bloco; uma mudança na fronteira toca só esse módulo.
12. Dependências: `uui-scene`, `uui-theme` e `uui-text`, por caminho. Do `core/` de um bloco: `../../../../../../universal-ui/crates/<crate>`. São `no_std`, sem `unsafe` e sem ponto flutuante.
13. O GDI32 do convidado (DCs, ROPs, DIBs, `GetPixel`) continua todo na personalidade (`gdipaint`). O universal-ui não o rasteriza.
