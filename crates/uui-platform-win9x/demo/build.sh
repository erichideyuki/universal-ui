#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# Builds mail.exe for a Pentium and Windows 95: no standard library, no C
# runtime, subsystem 4.0 (Git Bash on Windows, Rust nightly with rust-src).
cd "$(dirname "$0")" || exit 1
RUSTFLAGS="-C linker=rust-lld -C linker-flavor=lld-link -C link-arg=/ENTRY:entry -C link-arg=/SUBSYSTEM:WINDOWS,4.0 -C link-arg=/NODEFAULTLIB" \
  cargo +nightly build -j 4 --release --target i586-win9x.json \
  -Zbuild-std=core,alloc,compiler_builtins -Zbuild-std-features=compiler-builtins-mem -Zjson-target-spec "$@"
