#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
cd web-gpui
cargo build --locked --release --target wasm32-unknown-unknown
"${WASM_BINDGEN:-wasm-bindgen}" --target web --remove-name-section --remove-producers-section \
  --no-typescript --out-name hall --out-dir "${HP_GPUI_OUT:-../website/gpui}" \
  target/wasm32-unknown-unknown/release/hall_pass_web.wasm
