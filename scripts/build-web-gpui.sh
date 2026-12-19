#!/bin/sh
# Keep Cargo's actual dependency list with the generated files. A change in
# a desktop-only file must not require a new dashboard bundle.
set -eu
cd "$(dirname "$0")/.."
if [ "${1:-}" = --check ]; then
  exec python3 -B scripts/web-gpui-assets.py check
fi
bindgen=${WASM_BINDGEN:-wasm-bindgen}
if [ "$("$bindgen" --version)" != 'wasm-bindgen 0.2.130' ]; then
  echo "Install wasm-bindgen-cli 0.2.130 or set WASM_BINDGEN to its executable" >&2
  exit 1
fi
if [ "${HP_RELEASE_WASM:-0}" = 1 ]; then
  # Keep machine-specific checkout and registry paths out of panic strings.
  # Encoded flags also work with spaces in the path to the workspace.
  CARGO_ENCODED_RUSTFLAGS=$(printf '%s\037%s' \
    "--remap-path-prefix=$PWD=/hall-pass" \
    "--remap-path-prefix=${CARGO_HOME:-$HOME/.cargo}=/cargo")
  export CARGO_ENCODED_RUSTFLAGS
fi

(
  cd web-gpui
  cargo build --locked --release --target wasm32-unknown-unknown --target-dir target
  "$bindgen" --target web --remove-name-section --remove-producers-section \
    --no-typescript --out-name hall --out-dir "${HP_GPUI_OUT:-../website/gpui}" \
    target/wasm32-unknown-unknown/release/hall_pass_web.wasm
)
if [ -z "${HP_GPUI_OUT:-}" ]; then
  # The actor runs on a dedicated worker. Ship its rig and voice renderer
  # alongside the UI that drives them, using the same source revision.
  HP_GUIDE_OUT= sh scripts/build-web-guide.sh
  python3 -B scripts/web-gpui-assets.py record
fi
