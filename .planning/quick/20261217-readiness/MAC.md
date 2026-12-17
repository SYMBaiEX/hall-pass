# Mac recovery and shared editor checks

The Mac client now requires an identified provider from both exchange and sync. It accepts Google, GitHub, email and OIDC. The Keychain continues to hold an origin-bound credential and actor. The sign-in method is a separate per-actor preference, refreshed by authenticated sync. An unknown method is only a temporary local state while restoring an account. It cannot substitute for a provider on a network reply. Reauthentication still requires the original actor, even if another profile has the same email.

## Learner experience

- A timed-out sign-in offers a fresh browser attempt for the same account. Cancelled and late attempts cannot replace a newer attempt.
- Merging just one differing draft now prompts even when the import adds no other sync operations. It retains both versions and leaves the device profile in progress.json.
- Profile shows each conflicting lesson, the reason, both previews, full-text copy actions and a private JSON export. Choosing the current or alternate cloud draft queues an explicit resolution. The alternate stays in the account snapshot until the gateway confirms the choice. Device-only imports can be dismissed locally.
- Acknowledged competing edits are retained before the queue payload becomes a tombstone. A head hidden by a pending edit survives cursor advancement and restart. Mac captures conflicts from its own submission even if the remote history drops older entries. Another client can only recover what the gateway still retains.
- Signing out reports pending edits, rejections and conflicts. Keeping the local copy is the default. Separate removal requires confirmation and checks the selected account again inside the SQLite transaction. Pending, rejected and unresolved work blocks removal. Export includes the active profile and unacknowledged operations across all pages. Keep the JSON private.
- Profile links to Hall Pass help. The shared code editor has a spoken name. Mac notices and cloud status, plus GPUI web feedback and draft status, have explicit accessibility names.

## Local evidence

- `cargo test --release --locked --lib --bin hall-pass -- cloud::` passed 40 library and 8 app tests. The disposable Keychain and idle benchmark tests are opt-in and did not run.
- `cargo test --release --locked --test cloud_portability -- --include-ignored --skip browser_and_native_session` passed 6 tests. The Node-backed test uses the actual gateway reducer and pager with synthetic records. It covers a head received before pending upload or alongside acknowledgement, five conflicting edits exceeding four retained per lesson, a multi-page response, retry after an interrupted commit, SQLite reload and both resolution choices. The actor test verifies export isolation and guarded removal.
- `cargo clippy --release --locked --lib --bin hall-pass --test cloud_portability -- -D warnings` passed during implementation. Final repository checks are coordinated separately.
- `cargo check --locked --release --target wasm32-unknown-unknown` passed in web-gpui. The release WebAssembly bundle was rebuilt with scripts/build-web-gpui.sh and wasm-bindgen 0.2.130. Targeted rustfmt checks passed.

## Remaining external checks

This evidence does not certify the packaged Mac app, a live timed-out browser retry, hosted SpacetimeDB, actual OAuth consent cancellation or VoiceOver behavior. The tests used disposable local records and did not touch a user's real account.
