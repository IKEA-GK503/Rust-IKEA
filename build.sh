#!/usr/bin/env bash
set -euo pipefail
cargo build --release --no-default-features

RUSTFLAGS='--cfg getrandom_backend="wasm_js"' \
  cargo build --profile wasm-release --no-default-features --target wasm32-unknown-unknown

mkdir -p ./web
wasm-bindgen --no-typescript --target web \
  --out-dir ./web \
  --out-name rust_ikea \
  ./target/wasm32-unknown-unknown/wasm-release/Rust-IKEA.wasm

if [ -d "./assets" ]; then
  rm -rf ./web/assets
  cp -r ./assets ./web/assets
fi
