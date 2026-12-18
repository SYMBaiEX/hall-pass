# Hall Pass 0.1.23 · 17 December 2026

[Plan and acceptance cases](PLAN.md) · [Release](https://github.com/SYMBaiEX/hall-pass/releases/tag/v0.1.23) · [Operations](../../../docs/RELEASE-OPERATIONS.md)

## Shipped

The Mac and web clients shipped from `8fbfd0d`. The [weekly quest changes](../20261217-quest-guide/SUMMARY.md) use existing study history and require no change to SpacetimeDB or the gateway.

- Apple notarized the app and installer. The mounted installer passed the application, signature and stapling checks. The public release has five assets whose sizes and SHA-256 digests match the local files. The latest public Sparkle feed matches the signed local feed and verifies at build 26.
- Vercel promoted `dpl_5KzbxybTaiapmcpLuhLcq37CC7tN`. The production homepage, desktop and releases pages advertise 0.1.23. The downloaded Wasm, loader, offline script and worker match the staged files byte for byte. The worker is `2026.12.17-cloud.7`.
- The signed Mac app ran with a disposable offline profile. Show up opened Units Are Part of the Number. Star collector offered the same lesson. Wisp recommended Arithmetic as a Model of Change for Second look. The window stopped accepting automated clicks, so the full interaction check below used an instrumented copy.
- Chrome ran the production Wasm and loader with the matching release reader and local test data. Show up, Star collector, Second look and Guide opened the expected lesson. Recording yesterday’s arithmetic lesson again left one completion and one dated review. Kip then recommended Units Are Part of the Number.
- Release checks passed 218 Rust tests with 14 ignored, strict Clippy, classic dashboard, 18 offline, reader and device tests, and the Wasm exercise sweep after correcting a test click position. GSD validated the three tasks and all four artifacts against the release archive. BMAD acceptance cases were applied directly because the existing workspace had an unrelated edit.

## Follow-up in source

The first saved pass of each lesson per day now carries a companion suggestion or a reason to pause in Mac, WebAssembly and the standard reader. This work includes the next worker version `2026.12.17-cloud.8` and is outside the 0.1.23 release.

- `bash scripts/smoke.sh quests` ran a private test build in a copy of the signed Mac bundle. All three quest actions opened the right lesson. A wrong answer gave no suggestion. A correct review gave a star with no additional XP. Following the suggestion exited the review queue, and repeating the review suppressed the prompt.
- Both Mac and Chrome showed Show up 2/3, Star collector 2/6 and Second look 1/1 after the review. The rebuilt Wasm test followed the new Study action to lesson two. Standard reader tests covered the selected guide, a wrong answer, a later review, repeats, the daily cap and ordinary onward navigation. The full Rust suite, strict Clippy with visual tests, and the three web suites passed again.
- These were independent learner fixtures. No signed-in cross-device sync test or full infrastructure cutover drill was run.
