#!/bin/bash
# The application entry point is GPUI's UIKit platform. Xcode packages and
# signs the Mach-O produced by Cargo alongside the native launch assets.
set -euo pipefail
cd "$SRCROOT/.."
export PATH="$HOME/.cargo/bin:/opt/homebrew/bin:/usr/local/bin:$PATH"
export IPHONEOS_DEPLOYMENT_TARGET
case "$PLATFORM_NAME" in
  iphoneos)
    target=aarch64-apple-ios
    export BINDGEN_EXTRA_CLANG_ARGS_aarch64_apple_ios="--target=arm64-apple-ios$IPHONEOS_DEPLOYMENT_TARGET -isysroot $SDKROOT"
    export CARGO_TARGET_DIR="$PWD/.build/ios-target"
    ;;
  iphonesimulator)
    target=aarch64-apple-ios-sim
    export BINDGEN_EXTRA_CLANG_ARGS_aarch64_apple_ios_sim="--target=arm64-apple-ios$IPHONEOS_DEPLOYMENT_TARGET-simulator -isysroot $SDKROOT"
    export CARGO_TARGET_DIR="$PWD/.build/ios-native"
    ;;
  *) echo "error: Hall Pass requires an iOS device or arm64 simulator" >&2; exit 1 ;;
esac
# Host build scripts must use the Mac SDK. cc-rs selects the appropriate iOS
# SDK for each target from Cargo's target triple and the deployment target.
unset SDKROOT CC CXX CFLAGS CXXFLAGS LD AR RANLIB
if [[ $CONFIGURATION == Release ]]; then
  profile=release
  export CARGO_PROFILE_RELEASE_STRIP=none
  export CARGO_PROFILE_RELEASE_DEBUG=line-tables-only
  export CARGO_PROFILE_RELEASE_SPLIT_DEBUGINFO=packed
else
  profile=dev
fi
if [[ $PLATFORM_NAME == iphonesimulator ]]; then
  # Xcode's linker normally embeds these sections for the simulated Keychain.
  # Rust links our executable instead. Scope the simulated identifier to this
  # bundle even for developers who run the simulator without an Apple team.
  app_id="${DEVELOPMENT_TEAM:-SIMULATOR}.$PRODUCT_BUNDLE_IDENTIFIER"
  entitlements="$TARGET_TEMP_DIR/$app_id.plist"
  plutil -create xml1 "$entitlements"
  plutil -insert application-identifier -string "$app_id" "$entitlements"
  xcrun derq query -f xml -i "$entitlements" -o "$entitlements.der" --raw
  cargo rustc --locked --bin hall-pass --target "$target" --profile "$profile" -- \
    -C "link-arg=-Wl,-sectcreate,__TEXT,__entitlements,$entitlements" \
    -C "link-arg=-Wl,-sectcreate,__TEXT,__ents_der,$entitlements.der"
else
  cargo build --locked --bin hall-pass --target "$target" --profile "$profile"
fi
if [[ $profile == dev ]]; then profile=debug; fi
binary="$CARGO_TARGET_DIR/$target/$profile/hall-pass"
app="$TARGET_BUILD_DIR/$UNLOCALIZED_RESOURCES_FOLDER_PATH"
mkdir -p "$app"/{marketplace/packages,Python,Vendor}
install -m 755 "$binary" "$TARGET_BUILD_DIR/$EXECUTABLE_PATH"
if [[ $CONFIGURATION == Release ]]; then
  # Ask rustc to package symbols before its temporary object files disappear.
  dsym="$DWARF_DSYM_FOLDER_PATH/$DWARF_DSYM_FILE_NAME"
  ditto "$binary.dSYM" "$dsym"
  dwarf="$dsym/Contents/Resources/DWARF"
  # rustc normalizes the crate name, regardless of the Cargo binary name.
  mv "$dwarf/hall_pass" "$dwarf/$EXECUTABLE_NAME"
  plutil -replace CFBundleIdentifier -string "com.apple.xcode.dsym.$PRODUCT_BUNDLE_IDENTIFIER" "$dsym/Contents/Info.plist"
  xcrun strip -x "$TARGET_BUILD_DIR/$EXECUTABLE_PATH"
fi
python3 -B scripts/marketplace.py verify
install -m 644 marketplace/catalog.json "$app/marketplace/"
install -m 644 marketplace/packages/*.json "$app/marketplace/packages/"
cp -R Vendor/TypeScript Vendor/MathJax "$app/Vendor/"
cp -R ios/Notices "$app/"
install -m 644 Vendor/gpui_platform_ios/LICENSE-APACHE "$app/Notices/GPUI-iOS.txt"
for family in Geist GeistMono Alegreya; do
  mkdir -p "$app/Vendor/$family"
  install -m 644 "Vendor/$family/OFL.txt" "$app/Vendor/$family/"
done
install -m 644 website/node_modules/pyodide/{pyodide.js,pyodide.asm.js,pyodide.asm.wasm,python_stdlib.zip,pyodide-lock.json} "$app/Python/"
install -m 644 LICENSE THIRD_PARTY.md "$app/"
cargo metadata --format-version 1 --locked --offline --filter-platform "$target" | python3 -B scripts/notices.py > "$app/Cargo-notices.txt"
