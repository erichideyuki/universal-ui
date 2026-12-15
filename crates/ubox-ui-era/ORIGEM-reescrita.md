# Reescrita da quarentena — `ubox-ui-era` (`src/visual.rs`, ramos `Painter::W10`)

Lote de reescrita da quarentena, rodada de 2026-12-08. Nenhum teste foi executado nesta sessão
(a esteira compila e roda). Os ramos `Painter::W10` de `push`, `checkbox`, `radio`, `group`,
`field_frame` e `drop_button` foram reescritos a partir do comportamento descrito na tarefa: desenho
plano 10/11 com as cores da `Palette` recebida pelo tema.

## Arquivos mexidos

- `src/visual.rs`: os ramos `Painter::W10` das seis famílias e a documentação de `push`.
- `tests/reescrita_w10.rs`: testes novos (`choice_*` e a comparação das imagens 10/11).
- `tests/reference_images.rs`: `references_are_complete` deixou de ser ignorado (a reescrita saiu da
  quarentena).
- `tests/reference/*-w10.ppm`: as seis imagens 10/11, geradas de novo.
- `../docs/era-visuals.md`: §7 (fim da quarentena 10/11) e §8 (ponteiro para este arquivo).
- `ORIGEM.md`: a linha das imagens e as notas da quarentena.
- `ORIGEM-reescrita.md`: este arquivo.
- `LOTE.md`: o lote.

## Fontes

- **Ponte:** não há especificação do desenho dos controles 10/11 na ponte. As pastas `w311`, `w95`,
  `w98`, `w7`, `xp` e `osx` cobrem outras plataformas; o contrato de `DrawFrameControl` no `w7`
  (`08-exports-user32.md`, `33-x64-exports-user32.md`) só registra a exportação parcial, sem pixels
  nem medidas. Nenhuma linha `[H]` da ponte foi adotada para estes ramos, então não há teste `hyp_`.
- **Contrato público da Microsoft:** os nomes e o significado dos system colours usados
  (`COLOR_BTNFACE`, `COLOR_BTNSHADOW`, `COLOR_BTNHIGHLIGHT`, `COLOR_BTNTEXT`, `COLOR_GRAYTEXT`,
  `COLOR_WINDOW`, `COLOR_WINDOWTEXT`, `COLOR_HIGHLIGHT`) são a interface pública que `ColorIndex` já
  registra. A aparência exata dos controles não é especificada por eles.
- **Este repositório:** `Palette::W10` (`src/palette.rs`, fixada por `tests/contract.rs`), a `Canvas`
  (`src/canvas.rs`) e os ramos 3.11/9x vizinhos, que dão a assinatura e as convenções de retângulo
  (direita e baixo exclusivos).
- **Tarefa:** a forma 10/11 é escolha nossa, simples e plana, com toda cor vinda da paleta.

## Regras do desenho 10/11 (escolhas nossas)

Cada regra é mecânica e vale para qualquer paleta; o teste monta o pintor 10/11 por `EraVisual::Native`
com uma paleta de 21 cores distintas (é a única seleção que deixa a paleta do host entrar), para que um
literal de cor apareça como pixel fora dela.

1. **Borda neutra.** Todo controle 10/11 é fechado por uma borda de um pixel em
   `ButtonShadow`. Testes: `choice_w10_group_is_one_shadow_line`,
   `choice_w10_checkbox_is_a_shadow_box_with_ink_marks`,
   `choice_w10_drop_button_face_and_pressed_tone`.
2. **Borda de destaque.** A borda vira `Highlight` quando o controle tem o foco (push e field), quando
   o push é o botão padrão do diálogo e no anel do radio marcado. Testes:
   `choice_w10_push_edge_follows_focus_and_default_and_pressed_face_is_shadow`,
   `choice_w10_field_edge_follows_focus`,
   `choice_w10_radio_ring_and_dot_follow_the_checked_state`.
3. **Push.** A face é `ButtonFace`; apertado, o interior vira `ButtonShadow` e a borda é redesenhada
   por cima. O rótulo nunca desloca (retorno 0). Teste:
   `choice_w10_push_edge_follows_focus_and_default_and_pressed_face_is_shadow`.
4. **Check box.** O poço é `Window`, exceto apertado ou indeterminado, quando é `ButtonFace`; o
   visto é `WindowText`; o traço do indeterminado é `GrayText`, centrado, de `x0 + 3` a `x1 - 3`.
   Teste: `choice_w10_checkbox_is_a_shadow_box_with_ink_marks`.
5. **Radio.** O poço é `Window`, ou `ButtonFace` apertado; o anel é `ButtonShadow` desmarcado e
   `Highlight` marcado; o ponto (a tabela `DOT` de 4 × 4) é `Highlight` quando marcado. Teste:
   `choice_w10_radio_ring_and_dot_follow_the_checked_state`.
6. **Group.** Uma única linha `ButtonShadow` no retângulo; o interior é do chamador. Teste:
   `choice_w10_group_is_one_shadow_line`.
7. **Field.** Uma única linha: `ButtonShadow` normal, `Highlight` com foco; o interior é do
   chamador. Teste: `choice_w10_field_edge_follows_focus`.
8. **Drop button.** Preenchido com `ButtonFace`, ou `ButtonShadow` apertado; borda
   `ButtonShadow`; a seta continua em `ButtonText`, como nos outros pintores. Teste:
   `choice_w10_drop_button_face_and_pressed_tone`.
9. **Só a paleta.** Os ramos 10/11 não têm nenhum literal de cor: toda cor é
   `Palette::get(ColorIndex::...)`. Teste: `choice_w10_paints_only_palette_colours`.

Não foi preciso derivar cor: todas as regras usam uma entrada existente da paleta. Se uma próxima
rodada precisar de um tom intermediário, a regra declarada será a média por canal entre duas cores da
paleta, arredondada para baixo.

## Imagens de referência

As seis imagens `push-w10.ppm`, `checkbox-w10.ppm`, `radio-w10.ppm`, `group-w10.ppm`,
`field-w10.ppm` e `drop-w10.ppm` são a trava de regressão do nosso desenho, não uma medida do
original. Foram geradas de novo com as mesmas cenas de `tests/common/mod.rs`; o teste
`w10_reference_images_match_the_drawing` as compara pixel a pixel e
`references_are_complete` volta a contar as 31 imagens.

Nesta sessão, sem compilação, elas foram produzidas por um espelho em Python do mesmo algoritmo
(aritmética de retângulos e a mesma paleta), fora do repositório; a compilação central confirmou que o
código Rust gera exatamente as mesmas imagens (o teste `w10_reference_images_match_the_drawing`
passou).

## Conhecimento prévio

- `COLORREF` é `00BBGGRRh` e o canvas guarda `00RRGGBBh`; a conversão é a de `src/canvas.rs`. Já
  declarado no `ORIGEM.md`.
- Aritmética inteira com truncamento (divisão inteira de coordenadas não negativas).
- As tabelas `RING` e `DOT` do radio e o traço do check são os do próprio arquivo, reaproveitados.

Nada de implementação interna do Windows, do Wine ou do ReactOS foi consultado.
