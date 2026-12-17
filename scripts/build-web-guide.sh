#!/bin/sh
# Run after changes to the shared crew, rig, or geometry. Vercel serves the built module.
set -eu
cd "$(dirname "$0")/../web-guide"
cargo build --locked --release --target wasm32-unknown-unknown --target-dir target
cp target/wasm32-unknown-unknown/release/hall_pass_guide.wasm ../website/orbit/guide.wasm
chmod 644 ../website/orbit/guide.wasm
