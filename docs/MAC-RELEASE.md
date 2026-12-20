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

Build from a clean checkout of the tested merge commit. Signing embeds the
commit in the application as `HallPassSourceRevision`. The signed update
must match the checkout used for publication. Push a new matching tag once
all three platforms have passed review. For version 0.1.31, run

```sh
git tag v0.1.31
git push origin v0.1.31
gh run list --workflow desktop.yml --branch v0.1.31 --json databaseId,headSha,status,conclusion
```

Wait for the Windows and Linux packaging jobs to succeed for that exact tag
and commit. If a new run is needed, dispatch the workflow for the tag with
`gh workflow run desktop.yml --ref v0.1.31`. Use the successful run's numeric
ID as `RUN_ID` below. The working checkout, signed Mac packages and tagged
commit must all be from the same tested source revision.

```sh
npm run mac:publish -- .build/release-notes.md RUN_ID
gh release view v0.1.31 --json databaseId,isDraft,assets
```

The first command checks the tag, CI artifact provenance and checksums,
notarized Mac installers, signed Sparkle feed and increasing build number.
The draft contains nine assets including the five Mac files, Windows ZIP and
checksum, and Linux tar.gz and checksum. Review the draft for exactly those
files and record its numeric ID (`databaseId` in the command above).
The existing latest release remains public during staging.

After verifying the draft, publish the same release using its numeric
`DRAFT_ID` in the following command.

```sh
npm run mac:publish -- .build/release-notes.md RUN_ID --publish DRAFT_ID
```

This re-downloads and verifies the candidate draft before publishing it as
latest. It then downloads and checks all nine published files. If the
publish request times out or the post-publication check fails, the release
may already be live. Inspect its ID and the latest feed before any retry.
If staging is interrupted, inspect the existing draft
by tag and ID and compare its complete asset set with the verified local
files and CI artifacts. Resume publication by explicit draft ID when the
draft is complete. If files are missing or differ, resolve the draft
before attempting publication. Preserve the previous public release,
avoid overwriting assets or reusing a published tag, and never publish an
incomplete draft manually.

### Check what learners receive

In the clean checkout used for signing, run this check while the two native
artifacts are still available. Use the same desktop workflow run ID as
publication. Keep the packaged Python at `.build/python/bin/python3.15`
and all five files in `dist/notarized/`.

```sh
npm run mac:check-live -- RUN_ID "/path/to/previous/Hall Pass.app"
```

The check verifies the signed update and notarized installer. It uses GitHub CLI to read
the release, tag, native run and artifacts. It downloads the nine published
files and the latest DMG and appcast without GitHub credentials. They must
match the verified packages byte for byte. A changed tag, run attempt,
release or digest fails the check.

The app path is optional. Use the previous notarized app from its release
ZIP. The check verifies the app's signing team, notarization and update
key before loading its Sparkle framework in a temporary process. Sparkle
must discover the expected version, build and ZIP URL in an information-only
check. This does not launch the learner app or install the update. Omit
the path to check just the downloads and signatures.

If the check fails, inspect the reported version, run and URLs. Recheck
after a delayed public download becomes available. The command never
creates, edits or republishes a release.

After verifying delivery, update the site's links and checksums in
[`install.html`](../website/pages/install.html), [release history](../website/pages/releases.html),
[README](../README.md) and [browser checks](../scripts/test-public-shell.cjs).
Keep links to previous downloads in release history.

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
