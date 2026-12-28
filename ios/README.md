# Hall Pass for iPhone and iPad

The [HallPass scheme](HallPass.xcodeproj/xcshareddata/xcschemes/HallPass.xcscheme) builds an arm64 app for iOS and iPadOS 17 or later. Rust starts the shared GPUI workspace in a UIKit scene. Keep Cargo’s default `desktop` feature enabled. It includes the native UI for both Mac and iOS.

## Prepare a clean checkout

Use an Apple Silicon Mac with full Xcode 26 or later selected for command-line builds, the iOS SDK and an installed iOS simulator runtime. Install stable Rust through rustup, Git, Python 3.10+, CMake, Node.js 22 LTS and npm. Run these commands from the repository root with network access.

```sh
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
python3 -B scripts/marketplace.py setup
npm ci --workspace hall-pass-web --omit=dev
cargo fetch --locked --target aarch64-apple-ios --target aarch64-apple-ios-sim
```

[The Xcode build phase](build.sh) selects the Rust target and sets the SDK headers for QuickJS bindings. It verifies the locked Marketplace, copies the catalog and packages, and bundles Pyodide from `website/node_modules`, TypeScript, MathJax and [license notices](../THIRD_PARTY.md#iphone-and-ipad). Xcode compiles the icon and launch assets and includes the privacy manifest. Repeat setup when the locks change.

## Run in Simulator

A simulator needs no signing team. Pick an available iPhone or iPad UDID from `xcrun simctl list devices available` and replace the placeholder below. Keep the same shell for the smoke check.

```sh
device='<simulator-UDID>'
derived="$PWD/.build/ios-derived"
xcrun simctl bootstatus "$device" -b
xcodebuild -project ios/HallPass.xcodeproj -scheme HallPass \
  -configuration Debug -destination "platform=iOS Simulator,id=$device" \
  -derivedDataPath "$derived" build
app="$derived/Build/Products/Debug-iphonesimulator/HallPass.app"
bundle=$(plutil -extract CFBundleIdentifier raw "$app/Info.plist")
xcrun simctl install "$device" "$app"
xcrun simctl launch "$device" "$bundle"
```

### Check the interface

Run `scripts/ios-ui-test.sh` for the Wisp quiz and Python editing journey. Run `scripts/ios-ui-test.sh --rotation` for small-screen keyboard dismissal, rotation and Guide navigation. The [UI test guide](UITests/README.md) describes the temporary simulators and screenshots. No personal profiles are needed.

Compare the [original Guide flicker and corrected layouts](../docs/experience/evidence/ios/evidence.md) on phone and tablet. Use `--compare` to check switching subjects without losing a trial, then `--themes` and `--themes-ipad` to check appearance and saved progress after relaunch.

### Check offline study

The [engine smoke check](tests/engine.rs) runs only in Debug simulator builds. It uses a temporary library and profile. Clear any previous report before relaunching.

```sh
data=$(xcrun simctl get_app_container "$device" "$bundle" data)
report="${data:?Missing simulator container}/tmp/hall-pass-engine-smoke.txt"
rm -f "$report"
SIMCTL_CHILD_HALL_PASS_ENGINE_SMOKE=1 SIMCTL_CHILD_HALL_PASS_OFFLINE=1 \
  xcrun simctl launch --terminate-running-process "$device" "$bundle"
for attempt in {1..120}
do
  if grep -E '^(PASS|FAIL)' "$report" 2>/dev/null
  then
    break
  fi
  sleep 1
done
```

Expect a line beginning with `PASS`. If the loop ends without output, inspect the report. A missing report or `RUNNING` alone is inconclusive. The check installs every bundled path, grades first lessons, reloads XP and reviews, checks duplicate credit and exercises JavaScript, TypeScript, SQL and Python, including Python timeout and recovery. It also verifies a temporary Keychain entry, a loopback callback and timeout without signing into an account.

To check the device’s platform TLS connection separately, replace `SIMCTL_CHILD_HALL_PASS_OFFLINE=1` above with `SIMCTL_CHILD_HALL_PASS_TEST_PUBLIC_TLS=1`. This additionally loads the public Hall Pass privacy page without credentials. It does not test a provider login or an account sync.

## Run on a device

Sign in to Xcode with a development account. Add the following setting to the ignored `ios/Local.xcconfig`, replacing the placeholder. [HallPass.xcconfig](HallPass.xcconfig) includes it for automatic signing. Keep team settings out of the shared project.

```xcconfig
DEVELOPMENT_TEAM = <team-id>
```

If your team needs a different development identifier, override `PRODUCT_BUNDLE_IDENTIFIER` in the same local file. Open `ios/HallPass.xcodeproj`, select **HallPass**, pair the device, enable Developer Mode and run with **Product → Run**.

On both phone and tablet, try an offline install, edit and submit a lesson, then relaunch and check progress. Test rotation, keyboard dismissal, VoiceOver navigation and activation, file sharing and media playback separately.

## Differences from Mac

- The [registry](../src/registry.rs) reads the packaged Marketplace. Learners choose paths locally, even on first launch without a connection. Updating the bundled catalog requires a new build.
- Python uses a [disposable WebKit worker](../src/grade/ios_python.rs) with bundled Pyodide. QuickJS and the system SQLite library run locally. Network requests use the platform TLS implementation and trust store. The iOS entry point skips CLI commands. Study requires no desktop processes, shell tools or Mac Python installation.
- Local study starts without an account. **Profile** offers optional [Cloud sign-in](../src/cloud/ios_auth.m) through the system authentication sheet. Sync requires network access and an eligible account. The Mac plan button is hidden on iOS. Notes, portfolios and custom module data stay local. Check sign-in, cancellation and sync separately with offline mode disabled.

## Verify a TestFlight archive

Confirm the signing team and bundle identifier match the intended App Store Connect record. Check the marketing version and choose an unused build number for that version. Archive for a generic device with the Release configuration.

```sh
archive="$PWD/.build/HallPass.xcarchive"
xcodebuild -project ios/HallPass.xcodeproj -scheme HallPass \
  -configuration Release -destination 'generic/platform=iOS' \
  -archivePath "$archive" archive
app="$archive/Products/Applications/HallPass.app"
codesign --verify --strict --verbose=2 "$app"
python3 -B scripts/verify-ios-archive.py "$archive"
```

Run the read-only check from the checkout used to build the archive, with the same npm dependencies installed. It checks device targets, versions, matching symbols, simulator test markers, privacy metadata, locked Marketplace packages, fonts, runtimes and notices. If you overrode settings in HallPass.xcconfig, pass the expected values with `--version`, `--build` or `--bundle-id`.

Open the archive in Xcode Organizer and use **Validate App** to check the distribution signing and packaging. Keep the archive and matching symbols for crash reports. Upload and TestFlight group assignment are separate operations.
