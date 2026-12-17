#!/bin/sh
# Run after changes to the shared crew, rig, or geometry. Vercel serves the built module.
set -eu
cd "$(dirname "$0")/../web-guide"
cargo build --locked --release --target wasm32-unknown-unknown --target-dir target
out=${HP_GUIDE_OUT:-../website/orbit/guide.wasm}
cp target/wasm32-unknown-unknown/release/hall_pass_guide.wasm "$out"
chmod 644 "$out"
