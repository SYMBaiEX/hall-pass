# Local Mac releases

Run these commands from the Hall Pass repository root. The website has a
separate package in `website/`. The desktop commands need no npm install.

## One-time setup per checkout

Use an Apple Silicon Mac with Xcode selected, Rust, npm, and one valid Developer
ID Application identity with its private key for your team. Replace `TEAM_ID`
with the 10-character team ID on the certificate. Use an existing notary
Keychain profile for the same team.

```sh
git config --local hallpass.signingTeam TEAM_ID
git config --local hallpass.notaryProfile hall-pass-notary
```

These settings stay in this checkout's Git configuration. Store only the
team ID and profile name here. The private key and password stay in Keychain.

## Build a distribution ZIP

```sh
npm run mac:release
```

This signs and tests a new build, **uploads the signed ZIP to Apple**, waits
for acceptance and matches Apple's SHA-256 to the local ZIP. It staples the
ticket to the app, repacks it and checks the extracted result with stapler,
codesign and Gatekeeper. Use the ZIP and checksum in `dist/notarized/` after
a successful run. It does not publish files or replace the installed app.

Do not start another build in this checkout during notarization. If the wait
is interrupted, use the printed submission ID to resume without uploading again.

```sh
npm run mac:finish -- SUBMISSION_ID
```

If the submission ID wasn't printed, use
`xcrun notarytool history --keychain-profile "hall-pass-notary"`.
For a rejection, inspect `xcrun notarytool log SUBMISSION_ID --keychain-profile "hall-pass-notary"`
before rebuilding.

## Sign without submitting

```sh
npm run mac:sign
```

This creates the signed ZIP in `dist/developer-id/`. Signing needs network
access for secure timestamps. The script signs embedded code before the outer
app. Only the outer app gets the Apple Events entitlement for music controls.
It verifies the bundle ID, Developer ID, team, secure timestamps and hardened
runtime. It repeats the checks on a fresh extraction and runs the offline tests.

For a manual submission of this exact ZIP, run the following command and pass
the resulting ID to `npm run mac:finish -- SUBMISSION_ID`.

```sh
xcrun notarytool submit dist/developer-id/Hall-Pass-macOS-arm64.zip --keychain-profile "hall-pass-notary"
```

The default `./scripts/package.sh` still makes an ad hoc build in `dist/`.
To sign without Git or npm, use `./scripts/package.sh --developer-id TEAM_ID`.
After manual acceptance, use `./scripts/staple-macos.sh TEAM_ID` with the
unchanged submission ZIP and checksum.

Check a quarantined download on a clean Apple Silicon Mac before release.
See [Apple’s notarization workflow](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow).
