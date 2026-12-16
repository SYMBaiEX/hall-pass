#!/bin/bash
# Local Mac distribution. Only "release" submits an archive to Apple.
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

zip=dist/developer-id/Hall-Pass-macOS-arm64.zip
if [[ $# == 1 && $1 == release ]]; then
  ./scripts/package.sh --developer-id "$team"
  echo "Submitting $zip to Apple for notarization"
  id=$(notary submit "$zip" --output-format json | plutil -extract id raw -)
elif [[ $# == 2 && $1 == finish ]]; then
  id=$2
else
  fail "Use npm run mac:sign, npm run mac:release or npm run mac:finish -- SUBMISSION_ID"
fi

[[ $id =~ ^[[:xdigit:]]{8}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{4}-[[:xdigit:]]{12}$ ]] || fail "Expected an Apple submission UUID"
echo "If interrupted, resume with npm run mac:finish -- $id"
status=$(notary wait "$id" --output-format json | plutil -extract status raw -)
echo "Apple notarization status: $status"
[[ $status == Accepted ]] || fail "Check the submission with xcrun notarytool log $id --keychain-profile \"$profile\""

# A later build may have replaced the ZIP during the wait.
digest=$(notary log "$id" | plutil -extract sha256 raw -)
[[ $digest =~ ^[[:xdigit:]]{64}$ ]] || fail "Missing SHA-256 in Apple's notarization log"
echo "$digest  $zip" | shasum -a 256 -c -
exec ./scripts/staple-macos.sh "$team"
