#!/usr/bin/env bash
set -euo pipefail

cargo build -p search-wasm --target wasm32-unknown-unknown --release
wasm-bindgen \
  --target web \
  --no-typescript \
  --out-dir assets/wasm \
  target/wasm32-unknown-unknown/release/search_wasm.wasm

echo "WASM search engine built -> assets/wasm/"
