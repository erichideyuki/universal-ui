#!/bin/bash
# Roda o executável Win32 da POC (win32/, compilado no Windows: ver o README) no emulador Rust-DOS, sem janela, e
# converte o resultado para a velocidade de um PC antigo. Roda no Linux/WSL.
#
#   bash rust-dos.sh [instruções por ms do PC simulado] [EXE]     25000 = Pentium 100 na regra do Rust-DOS (MHz / 4)
#
# O Rust-DOS conta o tempo por instrução executada (`--cycles`, instruções por milissegundo emulado): toda instrução
# custa o mesmo e não há cache. É uma aproximação da velocidade, não uma medida de hardware.
#
# No Windows embutido do Rust-DOS 1.9.5, um programa de console que não chama a API para de andar no primeiro tique
# do timer (55 ms emulados). Por isso cada medida roda numa execução à parte, limitada a 20 ms, com a CPU emulada
# bem rápida (1.000.000 de instruções por ms): o que se mede é o número de instruções por operação, que depois é
# dividido pela velocidade do PC simulado.
set -e
SPEED=${1:-25000}
EXE=${2:-/mnt/d/tmp/cargo-target/uui-signals-win32/i586-win9x/release/uui-poc-signals-win32.exe}
RD=${RUST_DOS:-$HOME/uui-rustdos/app/rust-dos/rust-dos}
WORK=${WORK:-$HOME/uui-rustdos/c}
CYCLES=1000000
mkdir -p "$WORK"
cp "$EXE" "$WORK/SIGNALS.EXE"
echo "PC simulado: $SPEED instruções por ms"
for n in 1 2 3 4 5 6 7; do
  timeout 60 "$RD" run --win32 --cycles $CYCLES --mem 32 -d "$WORK" "SIGNALS.EXE $n 20" 2>&1 | tr -d '\r' |
    awk -v c=$CYCLES -v s=$SPEED -F': ' '/ vezes em / {
      split($2, p, " "); instr = p[4] * c / p[1]; us = instr / s * 1000
      printf "%-45s %10.0f instruções  %10.1f µs\n", $1, instr, us }'
done
