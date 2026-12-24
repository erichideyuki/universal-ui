#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# Builds w95.exe for a Pentium and Windows 95: no standard library, no C
# runtime, subsystem 4.0 (Git Bash on Windows, Rust nightly with rust-src).
cd "$(dirname "$0")" || exit 1
CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-/d/tmp/cargo-target/uui-w95} \
RUSTFLAGS="-C linker=rust-lld -C linker-flavor=lld-link -C link-arg=/ENTRY:entry -C link-arg=/SUBSYSTEM:WINDOWS,4.0 -C link-arg=/NODEFAULTLIB ${W95_FLAGS:-}" \
  cargo +nightly build -j 4 --release --target "${TARGET_FILE:-../janela/i586-win9x.json}" \
  -Zbuild-std=core,alloc,compiler_builtins -Zbuild-std-features=compiler-builtins-mem -Zjson-target-spec "$@"
