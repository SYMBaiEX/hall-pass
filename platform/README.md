# Hall Pass study desk

This is a **local pilot for fictional accounts**. One web origin serves the public homepage and the signed-in study desk. The offline desktop app and [classroom rehearsal](../classroom/README.md) run independently. The desktop app requires no account.

[Open the dependency graph](../docs/roadmap.html) · [Storage decision and measurements](../docs/STORAGE.md)

## Run locally

From the repository root with Rust and Python 3 installed, run

```sh
sh website/sync.sh
cargo run --locked --manifest-path platform/Cargo.toml --bin hall-pass-platform
```

Go to [the study desk](http://127.0.0.1:7401). The server binds only to IPv4 loopback. Use the printed address. Set `HALL_PASS_PORT` or `HALL_PASS_DB` to isolate another rehearsal. Use a different port **and browser profile** for a fresh rehearsal. The default database is in the ignored directory `.build/connected/pilot.sqlite`. Use a disposable folder and stop the process before discarding it.

On the homepage choose **Sign in → Email & password → Create an account**. Use a fictional address ending in `.test` or a lowercase alias and a unique test password of 12–128 bytes. An email login gets a generated alias for the classroom. The local server stores a digest of the normalized address. Email ownership and recovery are unverified. The browser gets an eight-hour session. Older sessions scoped to the API require a fresh sign-in.

1. On **Today**, select **Study plan** to choose a path, experience level, focus time and weekly goal. Open a lesson, save a draft, then use the Hall Pass logo to return. Notebook stores private notes and bookmarks locally.
2. In the new Mac build, open **Profile → Save practice file**. Keep this plaintext file private. In **Transfer**, select the file. Review individual records or add missing ones to the browser. Unknown modules, changed versions and mismatched exercises are skipped. A completion from desktop appears as practice only.
3. Expand a record, check the preview and choose **Save to account**. In another browser profile, sign in and choose **Use account copy**. Open the lesson and choose **Restore saved draft**. Concurrent revisions require another comparison. The browser keeps its own copy after sign-out. On shared hardware use separate OS and browser profiles.
4. To return to desktop, choose **Transfer → Take browser work back to Mac**. **Import practice** adds missing drafts, notes and bookmarks only. It never grants XP, medals or certificates. The practice file and account transfers are manual. File imports never initiate a network write.
5. In **Sharing**, a learner can issue a 10-minute single-use code for a count-only view. Accept it from another account. The learner can remove the viewer. New invitations invalidate earlier pending codes. Anyone with a valid code can redeem it. This demonstrates consent controls and cannot establish guardianship.
6. Create a separate fictional teacher account. From the repository root, with the same database path, promote that alias locally and refresh the teacher page.

```sh
platform/target/debug/hall-pass-platform teacher tutor
```

In **Classroom**, assign a lesson to an existing learner. Submit a response from the learner browser. Refresh the teacher view, request a revision, submit again and approve. Both attempts remain visible to the participants. Issue a local demo record, download it, check it after restarting the server, then revoke it. Signing covers a pseudonymous subject, lesson and review reference. The server also checks the current database status. This demonstrates integrity of a review record. It cannot establish independent authorship or academic accreditation.

## Optional provider tests

The dialog checks `/auth/options` when it opens. Configure both environment variables on the server for each test app you want to enable. Use the exact printed origin and port for its callback. A provider may require a different development environment if it does not accept a loopback callback.

| Provider | Server environment variables | Callback path |
| --- | --- | --- |
| [Google](https://developers.google.com/identity/protocols/oauth2/web-server) | `HALL_PASS_GOOGLE_CLIENT_ID`, `HALL_PASS_GOOGLE_CLIENT_SECRET` | `/auth/google/callback` |
| [GitHub](https://docs.github.com/en/apps/oauth-apps/building-oauth-apps/authorizing-oauth-apps) | `HALL_PASS_GITHUB_CLIENT_ID`, `HALL_PASS_GITHUB_CLIENT_SECRET` | `/auth/github/callback` |
| [Facebook](https://developers.facebook.com/docs/facebook-login/guides/advanced/manual-flow/) | `HALL_PASS_FACEBOOK_CLIENT_ID`, `HALL_PASS_FACEBOOK_CLIENT_SECRET` | `/auth/facebook/callback` |

The server exchanges the code for a token, looks up the provider subject and issues its own session. Each provider has a separate account mapping. Provider tokens are discarded after the lookup. Keep credentials out of the static build. The browser test checks outgoing redirect parameters and cancellation locally with placeholder configuration. A live provider exchange requires a separate test.

## Boundaries

- The Rust pilot uses the existing lightweight web lesson renderer and catalog. The native client keeps GPUI and its offline profile. A full GPUI web port would need a separate accessibility, input and startup comparison.
- Browser records have separate keys for each alias. Anyone with access to the browser profile can still read its underlying storage. Old unassigned records remain in browser storage and are never automatically assigned to a new account. **Account → Clear browser work** removes local practice. **Remove account copy** writes a revision tombstone. Neither operation is a secure erasure guarantee. Signing out invalidates the current server session.
- The pilot uses Argon2 password hashes, expiring HTTP-only SameSite cookies, exact loopback origin checks and server-derived actors. The demo signing seed resides alongside the local database. There is no hosted identity service, verified recovery, production key management, school roster or retention system. Do not expose the listener publicly or put learner data in it.
- The Python rehearsal retains its own fixture roster, private deadlines, frozen lesson snapshots and delivery receipts. The Rust classroom tests the new account flow separately. There is no automatic migration. Keep both datasets disposable.
- The graph marks real identity, private native sync, school operations, independent exams and commercial decisions separately. No subscriptions, third-party accounts or real certificates are provisioned.

## Verify

```sh
cargo test --locked --manifest-path platform/Cargo.toml
cargo build --locked --manifest-path platform/Cargo.toml
node scripts/test-platform.cjs
python3 -B scripts/test_roadmap.py
python3 -B scripts/roadmap.py --check
```

The browser check needs Playwright and Chrome locally or Playwright Chromium in CI. It launches an isolated server and removes its test database afterwards. Edit [roadmap.json](../docs/roadmap.json) and run `python3 -B scripts/roadmap.py` to regenerate the offline viewer. A wave is the earliest dependency level, independent of elapsed time or team size.
