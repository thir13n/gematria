#!/usr/bin/env bash
# Builds the game into dist/, ready to serve as static files.
# Needs: rustup target add wasm32-unknown-unknown, wasm-bindgen-cli 0.2.130, and (optionally) wasm-opt.
set -euo pipefail
cd "$(dirname "$0")"
T=wasm32-unknown-unknown
if [ -d "$(rustc --print sysroot)/lib/rustlib/$T" ]; then
  cargo build --release --lib --target $T
else
  # no prebuilt target: compile the standard library from the rust-src component instead
  RUSTC_BOOTSTRAP=1 cargo build --release --lib --target $T -Zbuild-std=std,panic_abort
fi
rm -rf dist
cp -r static dist
wasm-bindgen --target web --no-typescript --remove-name-section --remove-producers-section --out-dir dist --out-name gematria target/$T/release/gematria.wasm
if command -v wasm-opt >/dev/null; then
  wasm-opt -O3 --enable-bulk-memory --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue dist/gematria_bg.wasm -o dist/gematria_bg.wasm
fi
ls -la dist/*.wasm dist/*.js
