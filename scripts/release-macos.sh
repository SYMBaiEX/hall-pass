#!/bin/bash
# Local Mac distribution. A resumed ZIP submission also submits the resulting DMG.
set -euo pipefail
cd "$(dirname "$0")/.."

fail() {
  echo "$*" >&2
  exit 1
}

team=$(git config --local --get hallpass.signingTeam || true)
[[ $team =~ ^[A-Z0-9]{10}$ ]] || fail "Set hallpass.signingTeam as described in docs/MAC-RELEASE.md"
if [[ $# == 1 && $1 == sign ]]; then
  exec ./scripts/package.sh --developer-id "$team"
fi

profile=$(git config --local --get hallpass.notaryProfile || true)
[[ -n $profile ]] || fail "Set hallpass.notaryProfile as described in docs/MAC-RELEASE.md"
notary() {
  local action=$1
  shift
  xcrun notarytool "$action" --keychain-profile "$profile" "$@"
}

base=Hall-Pass-macOS-arm64
python=.build/python/bin/python3.15
sdk=$(./scripts/sparkle.sh)
[[ $("$sdk/bin/generate_keys" --account org.hallpass.desktop -p) == "$(cat scripts/sparkle-public-key.txt)" ]] ||
  fail "The local Sparkle key does not match the pinned public key"

submit() {
  echo "Submitting $1 to Apple for notarization"
  id=$(notary submit "$1" --output-format json | plutil -extract id raw -)
}

accepted() {
  [[ $id =~ ^[[:xdigit:]]{8}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{12}$ ]] || fail "Expected an Apple submission UUID"
  echo "If interrupted, resume with npm run mac:finish -- $id"
  status=$(notary wait "$id" --output-format json | plutil -extract status raw -)
  echo "Apple notarization status: $status"
  [[ $status == Accepted ]] || fail "Check the submission with xcrun notarytool log $id --keychain-profile \"$profile\""
  log=$(notary log "$id")
  name=$(plutil -extract archiveFilename raw - <<< "$log")
  [[ $name == "$base.zip" || $name == "$base.dmg" ]] || fail "Unexpected notarization archive"
  digest=$(plutil -extract sha256 raw - <<< "$log")
  [[ $digest =~ ^[[:xdigit:]]{64}$ ]] || fail "Missing SHA-256 in Apple's notarization log"
  echo "$digest  dist/developer-id/$name" | shasum -a 256 -c -
}

if [[ $# == 1 && $1 == release ]]; then
  ./scripts/package.sh --developer-id "$team"
  submit "dist/developer-id/$base.zip"
elif [[ $# == 2 && $1 == finish ]]; then
  id=$2
else
  fail "Use npm run mac:sign, npm run mac:release or npm run mac:finish -- SUBMISSION_ID"
fi
accepted
if [[ $name == "$base.zip" ]]; then
  ./scripts/staple-macos.sh "$team"
  ./scripts/dmg-macos.sh "$team"
  ./scripts/verify-dmg.sh "dist/developer-id/$base.dmg" "$team" before-notarization
  submit "dist/developer-id/$base.dmg"
  accepted
fi
[[ $name == "$base.dmg" ]] || fail "Expected a notarized disk image"
stage=$(mktemp -d "$PWD/.build/staple-dmg.XXXXXX")
trap 'rm -rf "$stage"' EXIT
cp "dist/developer-id/$name" "$stage/"
xcrun stapler staple "$stage/$name"
./scripts/verify-dmg.sh "$stage/$name" "$team"
(cd "$stage" && shasum -a 256 "$name" > "$name.sha256")
mv "$stage/$name" "$stage/$name.sha256" dist/notarized/
"$python" -ISB scripts/appcast.py "$sdk" sign
