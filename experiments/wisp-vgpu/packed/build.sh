#!/bin/sh
# Keep the opt-in mesh format out of the release Wasm and the native build.
set -eu
cd "$(dirname "$0")/../../.."
exp=experiments/wisp-vgpu/packed
out=.build/wisp-vgpu
mkdir -p "$out"
work=$(mktemp -d "$out/packed-src.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/web-guide" "$work/src/ui/wisp/render"
cp web-guide/Cargo.toml web-guide/Cargo.lock "$work/web-guide"
cp -R web-guide/src "$work/web-guide/"
cp src/ui/wisp/crew.rs src/ui/wisp/rig.rs src/ui/wisp/render.rs "$work/src/ui/wisp/"
cp src/ui/wisp/render/models.rs "$work/src/ui/wisp/render/"
cp "$exp/packed.rs" "$work/web-guide/src/stage/"
git apply --directory="$work" "$exp/guide.patch"
cargo build --locked --release --target wasm32-unknown-unknown \
  --target-dir "$out/packed-target" --manifest-path "$work/web-guide/Cargo.toml"
cp "$out/packed-target/wasm32-unknown-unknown/release/hall_pass_guide.wasm" "$out/packed.wasm"
chmod 644 "$out/packed.wasm"
