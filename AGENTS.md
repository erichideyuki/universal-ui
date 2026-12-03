# Universal UI

Motor leve, em Rust, para construir aplicações multiplataforma que rodam do Windows 9x em diante, inclusive em
hardware antigo e fraco, e na web. Primeiro consumidor: o configurador do UniversalBox
(`D:\Projects\universal-box-root\universal-box`, `docs\configurador\`). Meta de longo prazo: substituir o
`D:\Projects\universal-material` e o `D:\Projects\data-grid`.

Marcas usadas abaixo: **[D]** diretiva do Eric; **[P]** proposta ainda não aprovada.

## Regras de trabalho

- Documentação, specs e comentários em português do Brasil; identificadores e API pública em inglês.
- Commit só quando o Eric pedir.
- `CLAUDE.md` é um link simbólico para este arquivo. Edite sempre o `AGENTS.md`.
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

## Referências

| caminho | o que tem |
|---|---|
| `docsprendizados.md` (neste repositório) | o que as POCs mediram e o que ficou em aberto; ponto de partida da spec |
| `poc\material-desktop\` (neste repositório) | mockup em canvas do "Material para desktop" (Material 3 de referência, Lite e superdenso); a versão compilada é o `material.exe` de `poc\janela` |
| `poc\web-integracao\` (neste repositório) | POC do canvas com Vue, React, Angular, HTML do servidor e navegadores do piso; resultados no `README.md` de lá |
| `poc\signals\` (neste repositório) | POC de um runtime de signals em Rust: tempo e memória numa tela pesada, e a pesquisa de GCs em Rust |
| `poc\janela\` (neste repositório) | POC de uma janela nossa no desktop (Win32 com API de 95), com os visuais e a moldura portados do box; o `README.md` de lá diz o que veio de onde |
| `D:\Projects\poc-flutter-canvas` | POC do motor em canvas + Wasm contra HTML e Flutter; medidas no `CLAUDE.md` e em `docs\` |
| `D:\Projects\universal-box-root\universal-box\docs\configurador\README.md` | as telas do primeiro consumidor; §10 e Q-29 a Q-31 tratam do piso dos hosts e da tecnologia da tela |
| `...\universal-box\docs\projeto\08-hosts-antigos.md` | restrições do 9x, Rust no 9x, a máquina de teste Tiny Core i586 |
| `...\universal-box\docs\projeto\18-visual-dos-controles.md` | visuais por versão do Windows; moldura e controles como escolhas separadas |
| `D:\Projects\universal-material` | os componentes M3 atuais (Lit), tokens em `scss\`, pacotes Angular e React |
| `D:\Projects\data-grid` | o `<u-grid>` atual, `API.md` e `.specs\` |

Código do UniversalBox que já cobre parte do que este motor precisa (2026-12-02):

| caminho em `...\universal-box\src` | o que é |
|---|---|
| `ui\core` (`ubox-ui-core`) | a lógica do configurador, sem interface; é o consumidor deste motor |
| `personality\win16\src\user\visual.rs`, `frame.rs`, `menutrack.rs` | desenho dos visuais 3.11, 9x e 10/11, a moldura 3.11 e os menus |
| `host\windows\client`, `host\linux\client` | janela, entrada e superfície no Windows e no X11 (roda em i586) |
| `docs\configurador\prototipo-iced`, `tools\vm32\sonda-iced` | protótipo da tela em iced e a sonda de memória no Pentium emulado |

O `universal-box` tem regra de clean room própria (o `CLAUDE.md` de lá). Daqui, leia só a documentação e o código
do lado limpo.

## Decisões aprovadas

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

## Material para desktop [D] (2026-12-03)

- Os componentes do Material têm uma versão lite para hardware fraco: controles compactos, com cara de desktop, nas
  cores do Material (não na "cor de janela" do sistema).
- Os botões Material são componentes à parte dos botões nativos de cada tema: iguais em todos os temas de sistema,
  com as variantes do M3 (filled, tonal, outlined, text) e raio menor que o canto cheio.
- Efeitos caros (canto arredondado, por exemplo) têm um parâmetro de baixa resolução.
- Raios, medidas e o resto do desenho estão em `docsprendizados.md` §5 e no mockup.

## Em aberto

Nada mais de arquitetura está decidido além das diretivas e das decisões acima. As decisões pendentes (renderização na web, modelo de
API, texto, customização, licença, lista de temas e pisos por plataforma) estão em discussão com o Eric; registre
cada uma aqui quando ele aprovar.
