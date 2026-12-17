# Hall Pass 0.1.21 · 17 December 2026

[Plan](PLAN.md) · [Mac](MAC.md) · [Browser](WEB.md) · [Storage and restore](DATA.md) · [Release operations](../../../docs/RELEASE-OPERATIONS.md) · [Readiness](../../../docs/PRODUCTION-READINESS.md)

## One current contract

The gateway uses the restricted database procedures. Provider identity, draft parents, receipts and resolution IDs now have one wire format across Mac and web. The default database build excludes the one-time migration and refuses old study documents. A deleted identity has a new learner ID when registered again. Account-scoped export and removal distinguish cloud data from device copies.

## Hosted deployment

The publisher upgraded both existing study records on hall-pass-labs-prod. The count-checked reducer succeeded twice, the default module replaced it, the retention cursor reached done, and the final study row count remained two. No wipe was needed. The default module SHA-256 is 701e70208accffeb61721fad20c1f0612bfd0fd0f6b3ab2fb3c0232a74b96258.

Promoted dpl_AbZBFDJ66MJ3cJSzRvp2rWpAsXTg to hallpasslabs.com. Checked direct account options, help, privacy, installer version, sign-in and worker version. Chrome at 1440 and 390 pixels reached signup, recovery entry and pricing from the live homepage. The live checks did not send or consume a code.

## Local release evidence

- The Mac release suite, strict Clippy, both Wasm rebuild comparisons and catalog comparison passed. Website tests passed 61 and cloud tests passed 111. Separate database tests passed eight with migration enabled and eight after replacing it with the strict build. The latter synthetic restore took 103 ms for two actors with one subsequent deletion and an unsent draft. Six portable client checks passed.
- Real Chrome, a loopback provider, local SpacetimeDB and a disposable Mac profile exercised browser login, offline edits, Keychain reauthentication, SQLite replay and return to the browser. Reopen, local download eviction, two-session deletion, re-entry, keyboard export and cancellation passed. Public pages passed desktop, mobile, reduced-motion and WebGL fallback checks.
- The signed Mac app passed offline smoke. Apple accepted the ZIP. The DMG had been submitted when the profile became unavailable to notarytool. Stapling fetched Apple's ticket directly. Validation, Gatekeeper, the mounted app and 76 nested binaries passed. Sparkle verified build 24 and the signed feed.

## Remaining proof

The [backlog](../../../docs/PRODUCTION-READINESS.md#expansion) distinguishes the hosted and fixture checks. This run did not exercise another physical device, VoiceOver, a live reset submission, hosted disaster recovery, production account deletion, inbox intake, external paging or policy approval.

## Distribution and final checks

[Release v0.1.21](https://github.com/SYMBaiEX/hall-pass/releases/tag/v0.1.21) points to 9c3d3c6. [CI passed](https://github.com/SYMBaiEX/hall-pass/actions/runs/50170636793). All five uploaded artifact digests and sizes matched the local files. The public latest appcast matched the signed feed byte-for-byte. The installed Mac app was updated from 0.1.19, relaunched and accepted by Gatekeeper. This was a local installation of the signed archive. The in-app updater and interactive signed-in behavior were not exercised on this build.

Enabled aggregate operation events in Vercel Production and rechecked hosted pages on desktop and mobile after the Git deployment. The Maincloud schema exposed the current procedures without the one-time migration. The mobile and desktop checks used public routes.

The follow-up gate ran eight tests with the migration module and nine with the final module. Two fresh portal identities on an isolated loopback host exercised grant rotation. The old delegate lost both read and write access. The replacement read the unchanged v2 record and advanced it with a conditional write. The test revoked the remaining grant and removed its fixture. No production credential changed. A filename check found no environment files, provisioning keys, owner files, portal implementation or source maps in the public build or installed app. This is a packaging check only.
