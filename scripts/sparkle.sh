#!/bin/bash
# Fetch the official distribution, including its matching signing tools.
set -euo pipefail
cd "$(dirname "$0")/.."
version=2.11.0
sdk="$PWD/.build/sparkle-$version"
mkdir -p "$sdk"
cd "$sdk"
if [ ! -f Sparkle.tar.xz ]; then
  curl -fsSL --retry 3 -o Sparkle.download "https://github.com/sparkle-project/Sparkle/releases/download/$version/Sparkle-$version.tar.xz"
  mv Sparkle.download Sparkle.tar.xz
fi
echo '34940e60a4f8a0b1c3bcbb8a6ecc15a0708b55d0b667e9a3bfc732df354bb89e  Sparkle.tar.xz' | shasum -a 256 -c - >&2
tar xf Sparkle.tar.xz
printf '%s\n' "$sdk"
