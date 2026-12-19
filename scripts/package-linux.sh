#!/usr/bin/env bash
# After marketplace setup and cargo build --release --locked --bin hall-pass.
set -euo pipefail
cd "$(dirname "$0")/.."
root=$PWD
if [[ $(uname -sm) != 'Linux x86_64' ]]; then
  echo 'Package on x86_64 Linux with the native desktop toolchain.' >&2
  exit 1
fi

bin=${CARGO_TARGET_DIR:-target}/release/hall-pass
if [[ ! -x "$bin" ]]; then
  echo "Missing $bin. Build the release desktop binary first." >&2
  exit 1
fi
LC_ALL=C readelf -h "$bin" | grep 'Machine:.*X86-64'
version=$(python3 -IB -c 'import tomllib; print(tomllib.load(open("Cargo.toml", "rb"))["package"]["version"])')
archive="Hall-Pass-$version-linux-x86_64.tar.gz"
mkdir -p .build dist
stage=$(mktemp -d "$root/.build/package-linux.XXXXXX")
trap 'rm -rf -- "$stage"' EXIT
app="$stage/Hall-Pass"
res="$app/Resources"
mkdir -p "$app/bin" "$res/Art" "$res/Vendor" "$res/marketplace/packages" "$res/templates"
install -m755 "$bin" "$app/bin/hall-pass"
install -m755 linux/hall-pass "$app/hall-pass"
install -m644 linux/{README.txt,org.hallpass.HallPass.desktop} "$app/"
desktop-file-validate "$app/org.hallpass.HallPass.desktop"
install -m644 LICENSE THIRD_PARTY.md "$res/"
install -m644 Art/{AppIcon.svg,AppIcon.png,Prompts.md} "$res/Art/"
cp -R Vendor/{TypeScript,MathJax,Geist,GeistMono,Alegreya} "$res/Vendor/"
cargo metadata --format-version 1 --locked --filter-platform x86_64-unknown-linux-gnu \
  | python3 -IB scripts/notices.py > "$res/Cargo-notices.txt"
test -s "$res/Cargo-notices.txt"

# Only the locked catalog is available for optional imports. The launcher
# leaves registry selection and the learner's installed library untouched.
install -m644 templates/starter.json "$res/templates/"
install -m644 marketplace/{catalog.json,LICENSE} "$res/marketplace/"
python3 -IB - "$res/marketplace/packages" <<'PYTHON'
from pathlib import Path
import shutil
import sys

sys.path.insert(0, "scripts")
import marketplace

for module in marketplace.packages():
    name = module["id"] + ".json"
    shutil.copyfile(Path("marketplace/packages") / name, Path(sys.argv[1]) / name)
PYTHON
python3 -B scripts/install-desktop-python.py --target linux-x64 --dest "$res/python"
test -x "$res/python/wasmtime"
test -s "$res/python/python.wasm"

# Verify the delivered tree from an unrelated directory with a clean profile.
tar --owner=0 --group=0 --numeric-owner -C "$stage" -czf "$stage/$archive" Hall-Pass
mkdir "$stage/unpacked" "$stage/empty"
tar -xzf "$stage/$archive" -C "$stage/unpacked"
(
  cd "$stage/empty"
  export HALL_PASS_HOME="$stage/profile" HALL_PASS_OFFLINE=1
  unset HALL_PASS_MARKETPLACE_DIR
  launcher="$stage/unpacked/Hall-Pass/hall-pass"
  "$launcher" list > "$stage/installed"
  test ! -s "$stage/installed"
  resources="$stage/unpacked/Hall-Pass/Resources"
  "$launcher" validate "$resources/templates/starter.json"
  "$launcher" check-registry "$resources/marketplace/catalog.json"
  "$launcher" audit "$resources/marketplace/packages"
  "$resources/python/wasmtime" --version
)
(
  cd "$stage"
  sha256sum "$archive" > "$archive.sha256"
  sha256sum --check "$archive.sha256"
)
mv "$stage/$archive" "$stage/$archive.sha256" dist/
echo "Built dist/$archive"
