# Mac and Chrome replay · December 17, 2026

The accepted setup for this pass is one Mac and a separate Chrome profile. The native SQLite transport, Chrome and the identity provider run in isolated processes. A local gateway connects to disposable SpacetimeDB Maincloud databases. The test uses synthetic learners and leaves production accounts untouched.

## Hosted result

`node scripts/check-maincloud.mjs --maincloud --cutover` passed all seven checks in 169.8 seconds on commit `6c954ed`. Both test databases were removed and their absence confirmed. The original preview and test identity provider resumed on ports 17402 and 7411.

The reconnect matrix took 77.6 seconds. Both orders preserved two competing drafts through a paused server, offline Chrome restart and client rollback. Choosing 901 over 902 yielded a goal of six, 10 XP, one star, Scout, quest counts 1/1/0 and the same nine medal tracks. Both clients advanced to `ge01-units-and-conversions`, recovered the selection in fresh local stores and finished with empty queues. Repeat practice showed no duplicate awards.

The same run checked encrypted recovery against synthetic study rows. Import and readback after capture took 685 ms. The separate logical recovery and replay check took 2,223 ms. Idle cleanup removed an aged record after 60.7 seconds and preserved its control. These timings cover the isolated test databases only.

## Supporting checks

- The developer-signed Hall Pass 0.1.22 (25) bundle passed strict signature verification. The UI check used an instrumented private copy and isolated profile. After two deliveries of a simulated remote batch, GPUI showed Scholar 10 with one refresh. The first correct submission showed +10 XP, Scholar Bronze, Field journal Bronze and Wisp Scout. After switching away, reopening SQLite and repeating the same answer, the receipt showed “No new XP” without repeated awards. Both screenshots were inspected. The standard release build was restored.
- The web client, offline and recovery suites passed 56 checks, including interrupted commits, offline cache isolation, draft recovery, multiple tabs and restart. Five Mac portability tests and the additional gateway compaction and reconnect test passed.

## Candidate follow-up

After the hosted exercise, the Mac and web clients gained trusted-device guidance. The Mac rechecks the queue after saving and before removing the local profile. The browser reports incomplete download removal and retains queued work and other profiles. The practice record changes distinguish self-reported work from verified assessments on Mac, web and PDF. These changes are pending release. Repeat the sign-out and record checks on the shipped clients.

The release Rust suite passed 216 tests with 14 ignored. Formatting, strict Clippy and byte comparison of both rebuilt GPUI assets passed. The website server suite passed 76 with nine skipped. All 18 offline, reader and device-data checks passed, including failed download removal with pending edits.
