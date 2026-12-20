#!/bin/bash
# Run from any directory. Only the new disposable simulator gets test data.
set -euo pipefail
cd "$(dirname "$0")/.."
# Each suite needs its own clean Marketplace.
derived="$PWD/.build/ios-ui-tests"
model=iPhone-17-Pro
filters=()
cases=(testWispDismissAndOpenGuide testWispFloatingRotation testWispFullGuideRotation)
compare=testCompareAndResume
themes=testThemeAndProgress
sampler=testSamplerTransferToLesson
if [[ ${1:-} == --sampler || ${1:-} == --sampler-small ]]; then
  if [[ $1 == --sampler-small ]]; then
    model=iPhone-16e
    derived="$derived-rotation"
  fi
  shift
  cases=("$sampler")
  policy=only
elif [[ ${1:-} == --rotation ]]; then
  shift
  derived="$derived-rotation"
  model=iPhone-16e
  policy=only
elif [[ ${1:-} == --compare ]]; then
  shift
  derived="$derived-compare"
  model=iPad-Pro-11-inch-M4-8GB
  cases=("$compare")
  policy=only
elif [[ ${1:-} == --themes || ${1:-} == --themes-ipad ]]; then
  if [[ $1 == --themes-ipad ]]; then
    derived="$derived-compare"
    model=iPad-Pro-11-inch-M4-8GB
  fi
  shift
  cases=("$themes")
  policy=only
else
  cases+=("$compare" "$themes" "$sampler")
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
