#!/bin/bash
# Build a self-contained Apple Silicon application. No downloads at launch.
set -euo pipefail
cd "$(dirname "$0")/.."
out=dist
if [ "$#" -gt 0 ]; then
  if [[ $# != 2 || $1 != --developer-id || ! ${2:-} =~ ^[A-Z0-9]{10}$ ]]; then
    echo "Usage: $0 [--developer-id TEAM_ID]" >&2
    exit 2
  fi
  out=dist/developer-id
  sdk=$(./scripts/sparkle.sh)
fi
if [ "$(uname -sm)" != "Darwin arm64" ]; then
  echo "The packaged Python runner targets Apple Silicon macOS. See README.md." >&2
  exit 1
fi
if ! command -v cargo >/dev/null; then source "$HOME/.cargo/env"; fi
mkdir -p .build "$out"
if [ ! -f .build/cpython.tgz ]; then
  curl --fail --location --retry 3 --output .build/cpython.download 'https://github.com/astral-sh/python-build-standalone/releases/download/20261211/cpython-3.15.3%2B20261211-aarch64-apple-darwin-install_only_stripped.tar.gz'
  mv .build/cpython.download .build/cpython.tgz
fi
echo 'de308fcaed7217c60ca3c0c4cf8afc1f77c07fc929432100beb77b28b33d0a1b  .build/cpython.tgz' | shasum -a 256 -c -
if [ ! -d .build/python ]; then tar xzf .build/cpython.tgz -C .build; fi
.build/python/bin/python3.15 -ISB scripts/assemble.py --check
cargo build --release --locked
bin=target/release/hall-pass
"$bin" audit
"$bin" check-registry registry/catalog.json
"$bin" validate templates/starter.json
stage=$(mktemp -d "$PWD/.build/package.XXXXXX")
app="$stage/Hall Pass.app"
res="$app/Contents/Resources"
mkdir -p "$app/Contents/MacOS" "$res/Courses" "$res/registry" "$res/Art"
cp "$bin" "$app/Contents/MacOS/Hall Pass"
# Keep the guides, example catalog and their relative links usable offline.
cp -R modules Vendor templates src "$res/"
cp -R Art/{AppIcon.png,AppIcon.svg,Brand,Prompts.md,items.png} "$res/Art/"
mkdir -p "$res/music-auth"
cp -R music-auth/{.gitignore,index.html,return.js,style.css,spotify,vercel.json} "$res/music-auth/"
cp -R registry/{.github,.gitattributes,.gitignore,packages,schemas,templates} "$res/registry/"
cp registry/{catalog.json,catalog.py,test_catalog.py,LICENSE,README.md,CONTRIBUTING.md} "$res/registry/"
cp Courses/*-sources.md "$res/Courses/"
cp LICENSE THIRD_PARTY.md README.md build.rs Cargo.lock Cargo.toml "$res/"
mkdir -p "$res/.agents/skills"
cp -R .agents/skills/hall-pass-companion "$res/.agents/skills/"
cargo metadata --format-version 1 --locked --offline --filter-platform aarch64-apple-darwin \
  | .build/python/bin/python3.15 -ISB scripts/notices.py > "$res/Cargo-notices.txt"
# Exclude Finder metadata from screenshots and other bundled documentation.
cp -RX docs curriculum scripts tests "$res/"
tar xzf .build/cpython.tgz -C "$res"
cat > "$app/Contents/Info.plist" <<'PLIST'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleExecutable</key><string>Hall Pass</string>
<key>CFBundleName</key><string>Hall Pass</string>
<key>CFBundleDisplayName</key><string>Hall Pass</string>
<key>CFBundleIdentifier</key><string>org.hallpass.desktop</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>CFBundleShortVersionString</key><string>0.1.23</string>
<key>CFBundleVersion</key><string>26</string>
<key>NSAppleEventsUsageDescription</key><string>Show the current song, cover and playlist, and control playback in the music app you choose.</string>
<key>LSApplicationCategoryType</key><string>public.app-category.education</string>
<key>NSHighResolutionCapable</key><true/>
</dict></plist>
PLIST
if xcrun --find ictool >/dev/null 2>&1; then
  # Compile the editable Icon Composer document and its legacy ICNS rendition.
  xcrun actool Art/Brand/HallPass.icon --platform macosx --target-device mac \
    --minimum-deployment-target 11.0 --app-icon HallPass --compile "$res" \
    --output-partial-info-plist "$stage/icon.plist" --output-format human-readable-text
  /usr/libexec/PlistBuddy -c "Merge '$stage/icon.plist'" "$app/Contents/Info.plist"
  test -s "$res/Assets.car"
else
  # Keep packaging available on machines with only the command line tools.
  plutil -insert CFBundleIconFile -string HallPass "$app/Contents/Info.plist"
  mkdir "$stage/HallPass.iconset"
  for size in 16 32 128 256 512; do
    sips -z "$size" "$size" Art/AppIcon.png --out "$stage/HallPass.iconset/icon_${size}x${size}.png" >/dev/null
    n=$((size*2))
    sips -z "$n" "$n" Art/AppIcon.png --out "$stage/HallPass.iconset/icon_${size}x${size}@2x.png" >/dev/null
  done
  iconutil -c icns -o "$res/HallPass.icns" "$stage/HallPass.iconset"
fi
test -s "$res/HallPass.icns"
plist="$app/Contents/Info.plist"
if [ "$#" -eq 2 ]; then
  ditto "$sdk/Sparkle.framework" "$app/Contents/Frameworks/Sparkle.framework"
  cp "$sdk/LICENSE" "$res/Sparkle-LICENSE.txt"
  plutil -insert SUFeedURL -string 'https://github.com/SYMBaiEX/hall-pass/releases/latest/download/appcast.xml' "$plist"
  plutil -insert SUPublicEDKey -string "$(cat scripts/sparkle-public-key.txt)" "$plist"
  for key in SUEnableAutomaticChecks SUAutomaticallyUpdate SUVerifyUpdateBeforeExtraction SURequireSignedFeed SURequireFeedBundleIdentifier; do
    plutil -insert "$key" -bool YES "$plist"
  done
  plutil -insert SUScheduledCheckInterval -integer 86400 "$plist"
fi
plutil -lint "$plist"
.build/python/bin/python3.15 -ISB scripts/check-security.py --mac "$app"
if [ "$#" -eq 2 ]; then
  .build/python/bin/python3.15 -ISB scripts/sign_macos.py sign "$2" "$app"
else
  codesign --force --deep --sign - "$app"
  codesign --verify --deep --strict "$app"
fi
"$app/Contents/MacOS/Hall Pass" test-builtins
zipname="Hall-Pass-macOS-arm64.zip"
ditto -c -k --sequesterRsrc --keepParent "$app" "$stage/$zipname"
ditto -x -k "$stage/$zipname" "$stage/unpacked"
if [ "$#" -eq 2 ]; then
  .build/python/bin/python3.15 -ISB scripts/sign_macos.py verify "$2" "$stage/unpacked/Hall Pass.app"
  ./scripts/offline.sh "$stage/unpacked/Hall Pass.app"
else
  codesign --verify --deep --strict "$stage/unpacked/Hall Pass.app"
fi
(cd "$stage" && shasum -a 256 "$zipname" > "$zipname.sha256")
if [ -d "$out/Hall Pass.app" ]; then mv "$out/Hall Pass.app" "$stage/previous.app"; fi
mv "$app" "$stage/$zipname" "$stage/$zipname.sha256" "$out/"
echo "Built $PWD/$out/$zipname"
