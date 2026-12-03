#!/bin/bash
# Compila a POC como executável Win32 para Pentium, sem a biblioteca padrão e sem a CRT (Git Bash no Windows, com o
# Rust nightly e o componente rust-src): o mesmo arquivo roda no Windows 11 e é feito para rodar no 9x. O alvo é o
# i686-pc-windows-msvc com a CPU trocada para Pentium e sem a ABI de SSE2 (i586-win9x.json); o ligador é o rust-lld,
# com a versão de subsistema 4.0, a do Windows 95.
cd "$(dirname "$0")"
CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/d/tmp/cargo-target/uui-janela} \
RUSTFLAGS="-C linker=rust-lld -C linker-flavor=lld-link -C link-arg=/ENTRY:entry -C link-arg=/SUBSYSTEM:WINDOWS,4.0 -C link-arg=/NODEFAULTLIB" \
  cargo +nightly build --release --target i586-win9x.json \
  -Zbuild-std=core,alloc,compiler_builtins -Zbuild-std-features=compiler-builtins-mem -Zjson-target-spec
