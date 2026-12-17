# Mac release workflow

Use an Apple silicon Mac with Xcode selected, the Rust toolchain, Python 3,
npm and the GitHub CLI. Run commands from the repository root. No npm
dependencies are needed for these commands.

## Local signing setup

The signing Mac needs a Developer ID Application identity with its private
key, an existing notary Keychain profile for the same team, and the original
Sparkle signing key in the Keychain account `org.hallpass.desktop`. Replace
`TEAM_ID` with the 10-character signing team ID.

```sh
git config --local hallpass.signingTeam TEAM_ID
git config --local hallpass.notaryProfile hall-pass-notary
```

Keep the private keys in Keychain and maintain an encrypted backup outside
the checkout. Only the public Sparkle key belongs in
`scripts/sparkle-public-key.txt`. If a Mac lacks the matching key, restore it
from the signing Mac or an encrypted backup. Generating another key can
strand existing users. See [Sparkle key management](https://sparkle-project.org/documentation/).

## Build and test

1. Update the version in Cargo.toml and Cargo.lock. Match it in
   `CFBundleShortVersionString` and increment the numeric `CFBundleVersion`
   in `scripts/package.sh`. Sparkle compares build numbers.
2. Run `npm run mac:release`. This downloads the checksum-pinned Sparkle
   distribution, signs embedded code first, runs offline tests, and submits
   the ZIP to Apple. After acceptance it staples the app and creates the
   Sparkle ZIP. The script then builds a drag-to-Applications DMG, signs
   it, submits it separately, staples the disk and checks Gatekeeper. The
   DMG builder uses a dedicated Python environment under `.build/`.
3. Open the final DMG in Finder and check both icons, labels and shortcut.
   Test the installed app and the update menu. The two installers should
   contain the same app. The script checks every file and symlink.
4. Keep the five files together in `dist/notarized/`. The Ed25519 signature
   covers the finished ZIP. The signed XML binds the bundle identifier,
   build number and versioned URL to this update. Changing the files after
   signing invalidates the feed.

If interrupted while waiting on Apple, run
`npm run mac:finish -- SUBMISSION_ID` with the most recent ID. Resuming the
ZIP also creates and submits the DMG. Use `xcrun notarytool history --keychain-profile "hall-pass-notary"`
to recover an ID or `xcrun notarytool log SUBMISSION_ID --keychain-profile "hall-pass-notary"`
to review a rejection. Keep the input and checksums unchanged until done.

For development, `./scripts/package.sh` makes an ad hoc build without Sparkle.
`npm run mac:sign` creates the signed app and ZIP without submitting them.
Neither command publishes anything.

## Publish the release

Commit the tested sources, push the matching tag, and publish all assets together.
For example, with version 0.1.17 and a local release notes file, run

```sh
git tag v0.1.17
git push origin v0.1.17
npm run mac:publish -- .build/release-notes.md
git push origin main
```

The publish command checks the remote tag, notarized DMG, ZIP, feed, and
checksums before creating a public GitHub release. Use a new tag for every
release. A push to main alone does not trigger an update. Avoid publishing
a latest release without these assets or replacing a versioned ZIP.

The website links to the latest DMG. Sparkle checks
[the latest feed](https://github.com/SYMBaiEX/hall-pass/releases/latest/download/appcast.xml)
daily on macOS 12 and later, then uses the version-specific ZIP. Test
**Hall Pass → Check for Updates…** on a previously installed Sparkle build
after publishing. Users of version 0.1.16 and earlier install once manually.

[Apple notarization](https://developer.apple.com/documentation/security/customizing-the-notarization-workflow) · [Sparkle configuration](https://sparkle-project.org/documentation/customization/)

## Preview installer artwork

Open the [mascot board](../Art/Mascots/index.html) locally to try all 18 designs.
The default artwork uses Kip (01). See the [proof instructions](../Art/Mascots/README.md)
to render another character at 1× and 2× without signing. The optional study
number is for proofs only. To change the release choice, update the default
in `scripts/dmg-background.swift` and recapture the mounted window for
`docs/screens/installer.png` before publishing. Both website guides use that
capture. Their animation plays only in the browser.
