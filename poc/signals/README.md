# POC: signals em hardware antigo

A pergunta: reatividade fina (signals, valores derivados, efeitos) cabe num computador dos anos 90?

`src/lib.rs` tem um runtime mínimo de signals em Rust, sem dependências (grafo de dependências descoberto em tempo
de execução, derivados preguiçosos, efeitos em lote), e uma carga do porte da tela pesada da POC web: 1.002 signals,
300 derivados e 2.040 bindings.

```
cargo run --release
cargo run --release --target i686-pc-windows-msvc     # ponteiros de 32 bits, como no 9x
bash vm-i586.sh                                       # na WSL: o Pentium emulado do ubox
bash win32/build.sh && wsl bash rust-dos.sh          # executável Win32 no Rust-DOS, com a velocidade fixada
```

## Resultados (2026-12-03, PC moderno)

| medida | 64 bits | 32 bits |
|---|---:|---:|
| memória do grafo inteiro da tela | 470 KB | **294 KB** |
| por nó do grafo | 144 bytes | 90 bytes |
| montar a tela | 0,36 ms | 0,29 ms |
| 1 signal → 1 binding (digitar num campo) | 13 ns | 14 ns |
| 1 signal → 1 derivado → 3 bindings | 60 ns | 87 ns |
| 1 signal → 40 bindings (selecionar tudo) | 0,7 µs | 0,7 µs |
| 1 signal → 100 bindings (trocar o tema) | 2,5 µs | 2,5 µs |
| 1.000 signals no mesmo frame (pior caso) | 34 µs | 43 µs |

Estimativa para um Pentium 100, supondo que ele seja de 300 a 500 vezes mais lento neste tipo de código (**fator
estimado, não medido**): digitar num campo, uns 5 µs; trocar o tema, 1 ms; o pior caso, de 13 a 21 ms; montar a
tela, de 90 a 150 ms.

- **A memória não é problema:** menos de 300 KB para uma tela de 700 componentes.
- **O tempo de atualização é desprezível** perto do layout e da pintura, mesmo com a estimativa pessimista.
- **O ponto de atenção é montar a tela**, que tem de ser somado ao custo de criar os nós do motor.
- **Não medido:** num Pentium real. A seção abaixo roda no Pentium emulado, que confirma a memória e que o código
  roda em i586, mas não dá o tempo de um Pentium de verdade.
- O runtime guarda `i64` e closures em `Box`; um runtime de verdade teria valores de tipos variados, limpeza de
  efeitos e escopos, o que aumenta o nó do grafo.

## No Pentium emulado (2026-12-03)

`bash vm-i586.sh` (na WSL) compila para `i586-unknown-linux-gnu` e roda na máquina de teste do ubox: Tiny Core no QEMU,
CPU emulada como Pentium MMX (sem KVM), 128 MB.

| medida | VM Pentium | PC, 32 bits |
|---|---:|---:|
| memória do grafo | 294 KB | 294 KB |
| pico de memória do processo inteiro (VmHWM) | 2,3 MB | — |
| montar a tela, a primeira vez | 50 ms | 0,29 ms |
| montar e desmontar, repetido | 5,4 ms | — |
| 1 signal → 1 binding | 0,28 µs | 0,014 µs |
| 1 signal → 1 derivado → 3 bindings | 1,2 µs | 0,087 µs |
| 1 signal → 40 bindings | 13 µs | 0,7 µs |
| 1 signal → 100 bindings | 27 µs | 2,5 µs |
| 1.000 signals no mesmo frame | 0,51 ms | 0,043 ms |

- **O binário roda num Pentium:** nenhuma instrução fora do i586 (a CPU emulada acusaria, como acusou a glibc
  estática do Ubuntu na primeira tentativa).
- **A memória se confirma:** 294 KB de grafo; o processo inteiro, com a glibc, fica em 2,3 MB.
- **O tempo não vale como Pentium:** a emulação saiu de 10 a 20 vezes mais lenta que o PC, bem menos que os 300 a
  500 de um Pentium 100 de verdade. A estimativa de cima continua sendo a referência, e continua sem medida real.

## Com a velocidade de um Pentium simulada (Rust-DOS, 2026-12-03)

O [Rust-DOS](https://rust-dos.com/) é um emulador de DOS com um Windows 95/98 embutido, que roda sem janela
(`rust-dos run --win32`) e fixa a velocidade da CPU em instruções por milissegundo (`--cycles`). É GPL-2.0: serve de
ferramenta de teste, e nenhum código dele entra aqui.

- `win32/` é a mesma medida como executável Win32 de console, sem `std` e sem CRT: 19 KB, importa só o `kernel32`,
  só instruções de Pentium. `bash win32/build.sh` (Git Bash, Rust nightly) compila.
- `bash rust-dos.sh [instruções por ms]` (na WSL) roda no Rust-DOS e converte.

| medida | instruções | Pentium 100 (25.000/ms) | Pentium 200 (50.000/ms) |
|---|---:|---:|---:|
| 1 signal → 1 binding (digitar num campo) | 351 | 14 µs | 7 µs |
| 1 signal → 1 derivado → 3 bindings | 1.831 | 73 µs | 37 µs |
| 1 signal → 40 bindings (selecionar tudo) | 21.505 | 0,9 ms | 0,4 ms |
| 1 signal → 100 bindings (trocar o tema) | 52.838 | 2,1 ms | 1,1 ms |
| 1.000 signals no mesmo frame (pior caso) | 838.710 | 34 ms | 17 ms |
| montar e desmontar a tela inteira | 1.400.000 | 56 ms | 28 ms |

- **Continua viável:** a interação comum custa microssegundos; trocar o tema, 2 ms.
- **É mais lento do que a estimativa de cima** (de 800 a 1.000 vezes o PC, e não de 300 a 500): o pior caso passa
  de um frame de 60 Hz num Pentium 100, e montar a tela leva uns 50 ms só de grafo reativo.
- **O que este número é:** o Rust-DOS conta toda instrução igual e não emula cache, e a regra dele para o Pentium
  (MHz / 4) é conservadora. É uma aproximação, não uma medida de hardware.
- **O que foi preciso contornar:** o alvo `i686-pc-windows-msvc` do Rust exige SSE2, então o executável usa uma
  especificação de alvo própria (`win32/i586-win9x.json`) com `build-std`. No Windows embutido do Rust-DOS 1.9.5, um
  programa de console que não chama a API para de andar no primeiro tique do timer (55 ms emulados); por isso cada
  medida roda numa execução à parte, curta, com a CPU emulada rápida, e o que se mede são instruções por operação.
  O heap desse Windows roda fora da CPU emulada, então o executável usa um alocador próprio, para alocar e liberar
  entrarem na conta.
- O executável não foi testado num Windows 9x de verdade.

## GC em Rust, para um TS compilado para nativo (pesquisa, 2026-12-03)

Não há um coletor "consolidado, estável e rápido" pronto para pegar. O que existe:

| crate | o que é | uso real | observação |
|---|---|---|---|
| `gc-arena` | mark-and-sweep incremental e exato, em arenas, no modelo do Lua | Ruffle (o emulador de Flash) e o `piccolo` (Lua) | `no_std`, mantido (0.6 em 2026); o ponteiro é do tamanho de um ponteiro e copiável. A API supõe código escrito à mão: a coleta só roda quando o programa sai da arena |
| `boa_gc` | o coletor do motor JS Boa | o Boa | o mais baixado; atrelado ao Boa |
| `gc` (rust-gc) | mark-and-sweep com contagem de raízes | pouco, quase parado | simples, mas com custo em cada escrita |
| `dumpster` | `Rc` que coleta ciclos | pouco | troca direta de `Rc` |
| MMTk | arcabouço de coletores de alto desempenho | OpenJDK, Ruby, Julia | grande e voltado a 64 bits e sistemas modernos; não serve ao 9x |

- O `gc-arena` é o mais próximo do pedido e a melhor referência de desenho.
- Os compiladores de TS/JS para nativo que existem trazem **coletor próprio** (AssemblyScript, Static Hermes); o
  QuickJS usa contagem de referência com coletor de ciclos. Um mark-and-sweep não-movente no modelo do Lua é
  pequeno e bem conhecido; para código gerado por compilador, escrever o nosso sobre esse desenho tende a ser mais
  simples do que encaixar a API do `gc-arena`.
- Alternativa a avaliar: contagem de referência com coletor de ciclos, que libera memória na hora e combina com
  pouca RAM.

Fontes: [gc-arena no lib.rs](https://lib.rs/crates/gc-arena), [repositório do gc-arena](https://github.com/kyren/gc-arena),
[técnicas de GC seguro em Rust (kyren)](https://kyju.org/blog/rust-safe-garbage-collection/),
[panorama de GCs em Rust (Manish Goregaokar, 2021)](https://manishearth.github.io/blog/2021/04/05/a-tour-of-safe-tracing-gc-designs-in-rust/),
[dumpster](https://docs.rs/dumpster).
