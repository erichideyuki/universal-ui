#!/bin/bash
# Compila a POC para i586 e roda na máquina de teste do ubox: Tiny Core no QEMU com a CPU emulada como Pentium
# (tools/vm32/tinycore.py). A ligação é dinâmica, com a glibc do Tiny Core: a glibc estática do Ubuntu usa instruções
# de i686 e morre com "Illegal instruction". Roda no Linux/WSL, com rustup (alvo i586-unknown-linux-gnu), gcc-multilib
# e qemu-system-i386. Com 64 MB o initrd do Tiny Core não cabe; com 128 sobe.
#
#   bash vm-i586.sh [MB de RAM] [modelo de CPU]
set -e
MEM=${1:-128}
CPU=${2:-pentium}
HERE=$(cd "$(dirname "$0")" && pwd)
UBOX=${UBOX:-/mnt/d/Projects/universal-box-root/universal-box}
WORK=${WORK:-$HOME/uui-tc}
TARGET=$HOME/uui-target/signals

cd "$HERE"
CARGO_TARGET_DIR=$TARGET CARGO_TARGET_I586_UNKNOWN_LINUX_GNU_LINKER=gcc \
  RUSTFLAGS="-C link-arg=-m32" \
  cargo build --release --target i586-unknown-linux-gnu

rm -rf "$WORK/extra"
mkdir -p "$WORK/extra"
# Aproveita o kernel e o initrd que o ubox já baixou, se houver.
[ -d "$WORK/dist" ] || { [ -d "$HOME/ubox-tc/dist" ] && cp -r "$HOME/ubox-tc/dist" "$WORK/"; } || true
cp "$TARGET/i586-unknown-linux-gnu/release/uui-poc-signals" "$WORK/extra/"
printf '#!/bin/sh\n/mnt/ubox/ubox/uui-poc-signals\n' > "$WORK/teste.sh"

cd "$UBOX"
python3 -I tools/vm32/tinycore.py --mem "$MEM" --cpu "$CPU" --extra "$WORK/extra" --script "$WORK/teste.sh" \
  --work "$WORK" --timeout 1500 || true
sed -n '/UBOX-TESTE ===/,/=== FIM/p' "$WORK/out/serial-$MEM-$CPU.txt"
