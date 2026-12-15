# Lote 03 — reescrita da quarentena 10/11 de `visual.rs`

## Lote

3. Reescrita dos ramos `Painter::W10` das seis famílias de controle de
`src/visual.rs`, com a forma plana declarada, os testes `choice_*` e as imagens
10/11 de volta. Correção da compilação central: o teste de "só cores da paleta"
comparava com a paleta errada e um literal hexadecimal tinha grupos desiguais.

## Arquivos mexidos

- `src/visual.rs`: ramos `Painter::W10` de `push`, `checkbox`, `radio` (interior,
  anel e ponto), `group`, `field_frame` e `drop_button`; documentação de `push`.
- `tests/reescrita_w10.rs`: testes novos; na correção, `flat_theme()` monta o
  pintor 10/11 por `EraVisual::Native` (o único que deixa a paleta do host
  entrar), o literal virou `0x0101` e o teste de paleta usa `theme.colors()`.
- `tests/reference_images.rs`: `references_are_complete` sem o `#[ignore]` da
  quarentena.
- `tests/reference/push-w10.ppm`, `checkbox-w10.ppm`, `radio-w10.ppm`,
  `group-w10.ppm`, `field-w10.ppm`, `drop-w10.ppm`: imagens 10/11 geradas de novo.
- `ORIGEM.md`: linha das imagens de referência e notas da quarentena.
- `ORIGEM-reescrita.md`: fontes, regras e escolhas.
- `../docs/era-visuals.md`: §7 (fim da quarentena 10/11) e §8 (ponteiro para o
  `ORIGEM-reescrita.md`).
- `LOTE.md`: este arquivo.

Nenhum `Cargo.toml`, `Cargo.lock`, `blocks.rs`, `versions/` ou arquivo de outro
bloco foi tocado. Nenhuma dependência nova. Sem commit.

## Funções feitas

- `Theme::push` (W10): face `ButtonFace`, borda de um pixel `ButtonShadow` ou
  `Highlight` com foco/padrão, interior `ButtonShadow` apertado, retorno 0.
- `Theme::checkbox` (W10): caixa de um pixel `ButtonShadow`, poço `Window` (ou
  `ButtonFace` apertado/indeterminado), visto `WindowText`, traço `GrayText`.
- `Theme::radio` (W10): anel `ButtonShadow`/`Highlight` conforme marcado, poço
  `Window`/`ButtonFace`, ponto `Highlight`.
- `Theme::group` (W10): uma linha `ButtonShadow`.
- `Theme::field_frame` (W10): uma linha `ButtonShadow`, `Highlight` com foco.
- `Theme::drop_button` (W10): face `ButtonFace`/`ButtonShadow` apertado, borda
  `ButtonShadow`, seta `ButtonText`.

## Testes

Não compilados e não rodados nesta sessão, conforme a esteira; a compilação
central anterior acusou `choice_w10_paints_only_palette_colours` e um aviso de
clippy, ambos corrigidos. Em `tests/reescrita_w10.rs`: seis `choice_*` de forma,
um `choice_*` de "só cores da paleta" e `w10_reference_images_match_the_drawing`.
Nenhuma linha `[H]` da ponte foi adotada, então não há `hyp_`.

A cor `#0078D7` que a central viu não é constante do ramo: é
`Palette::W10[Highlight]` (`D77800h` em COLORREF) convertida pelo canvas. O ramo
não tem nenhum literal de cor; o defeito estava no teste, que comparava o
desenho feito com `Palette::W10` contra a paleta distinta. Com `Native`, o mesmo
pintor 10/11 recebe a paleta distinta e o teste volta a valer.

## Compilação central

`rw-visual-1.txt` a `rw-visual-16.txt` procuram um `Cargo.toml` em
`personality/win32/dlls/rw-visual`, caminho que não existe no `universal-box`
(nem em lugar nenhum do `clean`): `rw-visual` é o nome da sessão, não um bloco
de dll. Este bloco é `universal-ui/crates/ubox-ui-era`, com `Cargo.toml` próprio;
a fila central deve compilar esse crate. Nada foi criado naquele caminho nem em
outro bloco, porque as regras proíbem escrever fora do meu bloco. A última
compilação real deste crate (`rw-visual-0.txt`) acusou só o teste de paleta e o
agrupamento do literal hexadecimal, já corrigidos.

## Próximo lote

Nada pendente no código. A compilação central anterior já confirmou que as seis
imagens 10/11 batem com o código Rust
(`w10_reference_images_match_the_drawing` passou); a correção deste lote foi só
no teste de paleta e no literal hexadecimal.

## Dúvidas

- A forma 10/11 é escolha nossa, declarada em `ORIGEM-reescrita.md`, não uma
  medida do original; se o Eric quiser outra gramática (por exemplo, derivar tons
  intermediários), é uma rodada nova de desenho.

ESTADO: CONCLUIDO
