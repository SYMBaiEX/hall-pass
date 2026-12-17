# Hall Pass 0.1.20 · Apple silicon build 23

[BMAD scenarios and GSD plan](PLAN.md) · [Earlier gateway rollout](../261217-jdj-auth-01-auth-02-hosted-rollout-and-packa/SUMMARY.md) · [Readiness backlog](../../../docs/PRODUCTION-READINESS.md)

## Production acceptance · December 17, 2026

The web and Mac clients ran on one physical Mac with distinct profiles. The canonical Hall Pass gateway used the existing production Maincloud database. The disposable Gmail alias, credentials and browser state are excluded from this report.

| Scenario | Observation |
| --- | --- |
| AUTH-01 · Verified email | Cloudflare delivered a fresh registration message. The production gateway accepted the supplied proof. The profile returned the expected email address, account ID and email method. |
| AUTH-02 · Startup and replay | A browser write set the weekly goal to six. A retry with the same operation ID left the server cursor at 1. A separate Mac PKCE exchange read the same goal and provider. A clean Chrome sign-in restored the six-day goal in the Wasm workspace. |
| AUTH-02 · Device profile | A two-day local profile prompted for a merge. Choosing Keep separate left the local goal at two and restored six in the email profile. The account ID in SQLite matched the production email learner. |
| Offline restart | With connectivity disabled for the Mac test copy, a five-day goal produced one pending SQLite operation at cursor 1. Quitting and reopening offline retained the operation. The browser independently queued a four-day goal. |
| AUTH-01 · First reset request | The first message arrived but expired before submission. The fresh request and completed reset are documented below. |
| AUTH-02 · Web resume | Signing out the browser session while the workspace was offline paused sync on reconnect. The resume link identified the same email method and account. Signing back in restored the queued four-day goal. A native read saw it at cursor 2. |
| AUTH-02 · Mac resume and conflict | The isolated build signed out offline, offered the original email method and completed another browser return and PKCE exchange. Both clients had changed the same preference from cursor 1. The server retained four days and rejected the older write as a stale preference. Mac retained five locally with one rejected operation and zero pending at cursor 2. Offline sign-out does not prove server revocation. |
| Independent draft and convergence | At cursor 2 a separate native API session submitted one practice draft twice with the same operation ID. Both requests were acknowledged at cursor 3. The web session received exactly one draft, then explicitly set a seven-day goal. The running Mac test copy pulled the goal and draft at cursor 4. SQLite showed a single copy of the draft, zero pending operations, the prior rejection and an unchanged two-day local profile. |
| Clean browser verification | A fresh Chrome workspace restored seven days and the draft. A repeated sync returned no changes at cursor 4. The reader restored the exact answer through **Restore saved draft**. Settings and the deletion preview displayed the expected provider and short ID. No deletion was submitted. Browser sign-out succeeded. |

The seven-day change was an explicit new choice after reading the shared value. The competing offline preferences did not converge automatically. The draft originated in the native protocol test, not the Mac editor.

### Fresh reset and recovery · 21:07–21:11 UTC

- **AUTH-01 passed for the verified learner.** Chrome requested a new reset email from the production form. The owner supplied the proof. The QA harness submitted it to the normal Hall Pass reset endpoint and received success. This tests the hosted API and delivery. The final submit button was not exercised in production.
- **Revocation passed.** The prior password, a browser session, a native session and a pending Mac exchange each returned HTTP 401. The exchange was 45 seconds old, within its 60-second lifetime. The running Mac app independently received HTTP 401 when it reconnected.
- **Browser recovery passed.** A disconnected Chrome workspace queued large text at cursor 4. When the session expired, the browser preserved the preference and offered the email method for the original account. Signing back in with the new password restored the same learner. A fresh native exchange read the preference at cursor 5, unchanged after retry.
- **Mac recovery passed.** The isolated Mac build saved a three-day goal offline. After the reset it showed **Sign in again**. Changing to six days left two operations pending at cursor 4. The browser returned to the app with the email method and the exchange succeeded. A response at cursor 7 acknowledged two edits and delivered the browser preference. Repeating sync produced zero acknowledgments and no cursor change. SQLite showed zero pending, two acknowledged and the previous stale preference rejection. The unlinked local profile still had a two-day goal with large text off.
- **Fresh read passed.** A clean Chrome session loaded the same ID, email method, six-day goal, large text and one matching lesson draft. The reader restored the answer. Settings and the deletion preview identified the same profile. Another sync at cursor 7 returned zero changes. Mac sign-out returned HTTP 200 and offered the correct email profile for resume.
- **Provider cancellation coverage.** Both real provider redirects pointed to the correct callback. For Google and GitHub on both web and Mac, the production gateway handled a simulated denial, preserved the destination for retry and left the browser signed out. This did not exercise a provider consent screen.

### Test boundaries

The desktop acceptance copy used the packaged Mac executable with a separate bundle ID, ad hoc signature, updates disabled and a separate home. A temporary loopback adapter isolated the QA Keychain origin, opened the hosted login in a dedicated browser, and forwarded the Mac exchange, identity, sync and sign-out calls to the production gateway. No database token, locally issued session or simulated mail was used for this production test. Neither the adapter nor the QA profile ships. Installer and update checks use the original Developer ID artifacts.

Live consent and cross-provider switching require approved identities. Same-mailbox isolation and replay while another profile is active have isolated coverage. The abandoned browser return no longer had a listening socket after the timeout window, but the timeout message and retry were not observed. Legacy verification, resend invalidation, proof expiry and single-use checks have isolated coverage. The unverified legacy password support decision remains open.

### Remaining acceptance

Keep the broader production readiness items open until the legacy recovery decision and remaining hosted provider and device scenarios are resolved. See the readiness backlog for scope.

## Release checks

Build 22 remained private. The first-run explanation extended beyond the setup dialog. Build 23 constrains the text column and shortens the copy. Visual review confirmed it fits. Both builds passed formatting, release Clippy with warnings denied, and 209 native tests with 12 ignored. The corrected build passed the packaged offline checks. Browser shell checks passed at 1440, 390 and 320 pixels, including reduced motion. The website suite passed 57 with five opt-in database cases skipped. Cloud checks passed 95 JavaScript cases and 14 Rust checks plus the simulated email flows.

### Distribution artifacts

Apple accepted the build 23 app archive and disk image separately. Developer ID validation covered the main application and 76 nested binaries. Both stapled tickets, Gatekeeper assessments, the Applications link and the Sparkle feed passed. The mounted DMG and unzipped app matched across 2,520 entries including 18 symlinks.

| File | SHA-256 |
| --- | --- |
| Hall-Pass-macOS-arm64.dmg | `392b5d0ca700ad40619c164d4f27543aab1691e4958c9762de870c0cc3125d26` |
| Hall-Pass-macOS-arm64.zip | `64b6a220d64a67b8f2919dbf4986e28ac66f33746dc94d90e4bbadb6e841c119` |

### Public distribution · December 17, 2026

[Hall Pass 0.1.20](https://github.com/SYMBaiEX/hall-pass/releases/tag/v0.1.20) shipped at 21:14:52 UTC from [53e56fd](https://github.com/SYMBaiEX/hall-pass/commit/53e56fd70b9bc3a7716aac3c65f832e8f1f92440). The release contains the signed Apple silicon installer and update ZIP, both checksum files and the signed feed. All five downloaded assets matched the notarized originals byte for byte. Both SHA-256 checks passed again. Gatekeeper and the stapled ticket passed on the downloaded installer. The latest installer link returned HTTP 200. The [release commit checks](https://github.com/SYMBaiEX/hall-pass/actions/runs/50159325203) passed, including the browser and Mac callback email tests.

A native Sparkle probe using the signed 0.1.19 build 21 host bundle discovered 0.1.20 build 23 and selected the version-specific ZIP through the public latest feed. This checked update discovery without replacing the personal installation.

The [staged Vercel deployment](https://vercel.com/symbiexs-projects/hall-pass/DWFSRkvjFBpuN95VeGuiRQUiw2cE) was promoted to [hallpasslabs.com](https://hallpasslabs.com/). The changed inputs relative to the prior deployment were the homepage, desktop page and release history. All three returned 200 and displayed 0.1.20. The identity script, sign-in script, offline worker and Wasm binary matched local assets. Direct sign-in and SpacetimeDB were enabled.

After promotion, a clean browser signed back into the same disposable account at cursor 7. The six-day goal, larger text and original draft were intact. The reader restored the saved answer. Both account screens identified the original profile. The QA copy signed out and closed separately from the personal app.

After the test learner reached the shared login rate limit (HTTP 429), the native recheck waited for the ten-minute window to expire. A new PKCE exchange then succeeded, and both current and legacy sync requests returned HTTP 200. Both saw the same three records at cursor 7. The legacy response correctly omitted provider metadata. The native test session signed out successfully.
