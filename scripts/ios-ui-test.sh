#!/bin/bash
# Run from any directory. Only the new disposable simulator gets test data.
set -euo pipefail
cd "$(dirname "$0")/.."
# The optional small-phone run starts from a clean Marketplace as well.
# scripts/ios-ui-test.sh --rotation
derived="$PWD/.build/ios-ui-tests"
model=iPhone-17-Pro
filters=()
cases=(testWispDismissAndOpenGuide testWispFloatingRotation testWispFullGuideRotation)
if [[ ${1:-} == --rotation ]]; then
  shift
  derived="$derived-rotation"
  model=iPhone-16e
  policy=only
else
  policy=skip
fi
for test in "${cases[@]}"; do
  filters+=("-$policy-testing:HallPassUITests/HallPassUITests/$test")
done
mkdir -p "$derived"
device=$(xcrun simctl create "Hall Pass QA $$" "com.apple.CoreSimulator.SimDeviceType.$model")
cleanup() {
  xcrun simctl shutdown "$device" >/dev/null 2>&1 || true
  xcrun simctl delete "$device"
}
trap cleanup EXIT
echo "QA device $device"
xcrun simctl boot "$device"
args=(-project ios/HallPass.xcodeproj -scheme HallPassUITests -configuration Debug
  -destination "platform=iOS Simulator,id=$device" -derivedDataPath "$derived"
  -parallel-testing-enabled NO)
xcodebuild "${args[@]}" build-for-testing
xcrun simctl bootstatus "$device"
xcodebuild "${args[@]}" test-without-building -testLanguage en -testRegion US "${filters[@]}" "$@"
