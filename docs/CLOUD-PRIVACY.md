# Cloud privacy and data handling

This note defines the privacy boundary for the Hall Pass local-to-cloud migration described in [Cloud setup](CLOUD.md). It is a rollout contract and review checklist, not a claim that every adjacent implementation task is already complete.

## Data map

| Data | Where it is held | Cloud behavior | Important limit |
| --- | --- | --- | --- |
| Identity, name, email and session expiry | Production uses Google, GitHub or direct email accounts. Development also supports SpacetimeAuth. The portal stores identity and session records. | After verification, the direct email record stores a random salt, scrypt hash, verification time and rotating credential ID. | Each method has a separate profile. Deleting it leaves external provider accounts intact. |
| Mailbox verification and recovery | Cloudflare Email Service receives the destination address and code. The private password record holds a keyed proof, nonce, purpose, attempt count and deadline. | Codes expire after ten minutes. Confirmation removes the proof. Expired proofs are cleared on attempted use or replaced on resend. | The module cleans abandoned proofs and rate counters in bounded batches after expiry. |
| Actor identifier | Portal database and client sync state | Provider-specific digest and account generation. Each new registration after deletion has a fresh actor. | Use the same sign-in method on each device. |
| Display name | Portal profile record and client cache | Can override the provider name in the portal | Visible to anyone using the same local browser or device profile |
| Lesson passes | Browser storage or desktop SQLite first; cloud sync when signed in | `pass` operations record self-reported practice progress keyed by exact catalogue lesson id | Practice passes are unverified and must not be presented as assessed achievement |
| Recall medal evidence | Signed-in account sync record and local progress | The server keeps one undated lesson key, exercise ID and revision for a successful repeat on another date | Retained with account progress after dated reviews expire. No answers, extra dates or XP are stored in the marker. |
| Successful review dates | Local practice history and the signed-in account's sync record | `review` records a previously passed lesson, exercise ID, revision and calendar date | Sync returns up to three distinct review lessons per day for 366 days. Older entries are removed on the next write. No answers or failed attempts are included. |
| Exercise drafts | Browser storage or desktop SQLite first; cloud sync when signed in | `draft` operations synchronize the entered text and catalogue revision | Drafts can contain whatever the learner types; warn users not to enter passwords, keys or unrelated personal records |
| Study preferences | Browser storage or desktop SQLite first; cloud sync when signed in | `pref` operations synchronize the small supported preference values | No free-form profile fields belong in preference operations |
| Verified assessment credit | Server-owned sync state | Appended only by the server after the assessment service accepts a submission | Clients must not create or forge `verified` operations |
| Assessment prompt, language, source, result and feedback | Portal assessment state and private runner traffic | Used to run and grade the submission | Source is transmitted to the runner; do not place secrets in solutions |
| Runner output | Portal assessment response/state | Standard output, standard error and exit code are returned to the learner | Output may echo input or secrets included in source, so learner input guidance matters |
| Browser offline lesson downloads | Browser Cache Storage | No network use while offline; later sync occurs only after sign-in | Enable only on a trusted device; Hall Pass does not add a separate cache encryption layer |
| Desktop profile, notes, certificates, sync snapshot and pending operations | Local SQLite database in Application Support → Hall Pass | Pending operations upload when signed in; remote changes are committed atomically | Protected by the macOS account and device encryption, not a separate Hall Pass passphrase |
| Mac Guide | Local conversation history, optional Codex processing | Message, lesson or page, nickname, recent excerpts and requested progress or lesson context | See [Guide context](GUIDE-INTEGRATION.md#context-and-access). Scripted replies stay local. |
| Private help | Mail sent to hallpass@symbaiex.com | Reply address and learner-supplied report | Ask for a lesson, time and symptoms only. Keep exports and codes out of email. |
| Optional plan updates | Portal access-request storage | Email and preference for plan announcements, separate from registration | 90-day preference lifetime. A short-lived IP digest limits repeat submissions. |
| Music-provider tokens | macOS Keychain for the Spotify refresh token; memory for access tokens | Not part of cloud progress sync | Removing Hall Pass cloud data does not remove Spotify authorization at Spotify |

## Cloud flows

### Sign-in and sessions

Production uses [direct sign-in](CLOUD.md#production). The development OIDC flow uses PKCE. Browser sign-in establishes a portal session cookie. On Mac, iPhone and iPad, the app opens the portal with a loopback port, random state and S256 challenge, then exchanges the returned code for a bearer session. Loopback redirects are restricted to `http://127.0.0.1:PORT/callback` with matching state.

The portal derives `actor` as a stable SHA-256 hex value within each sign-in method. It stores or returns the actor, sign-in method, name, email and expiry needed by the client. The database token remains only in the server environment. No client, browser page, desktop binary or offline bundle may contain a direct SpacetimeDB credential.

### Local-first storage

Mac, iPhone and iPad study work without sign-in. The [iOS manifest](../ios/PrivacyInfo.xcprivacy) covers optional account-linked functionality. Name, email and account ID support sign-in. Lesson interaction and timing, user content such as draft text, and other data such as weekly goals and the larger text setting support sync. The iOS app uses the system sign-in sheet, a device-only Keychain item and the same account-scoped study store as the Mac. Cloud sync excludes local iOS Guide conversations and notes. Sign-out alone can leave profile hints, local work and pending edits. Use a separate device profile on shared hardware.

The web app requires sign-in before a first download. Browser progress, drafts, preferences and settings continue to use existing browser storage. Optional offline study copies lesson material into Cache Storage only after the learner chooses it. Mac keeps the local profile in `progress.json` and mirrors it to SQLite. Signed-in snapshots, draft heads, cursors and outgoing operations live in per-actor SQLite records. See [local storage](ARCHITECTURE.md#local-data-and-offline-operation). Anyone with the same browser or operating-system profile may be able to read local copies.

The browser stores account IDs and provider labels in `hallpass.signin.profiles.v1`. It keeps four recent entries plus hints flagged for pending edits. The flag helps locate work. IndexedDB holds the actual queue. Mac stores account IDs and provider labels alongside the existing merge choices in `cloud-ui.json` and finds pending changes in SQLite. These hints omit email addresses, names, passwords and tokens. They can survive sign-out. A return URL can include the full pseudonymous actor and method in browser history and server logs. Neither grants access. The gateway verifies the authenticated identity separately.

### Synchronization

Signed-in clients send small batches to `/api/sync` and receive the provider, cursor, remote changes, acknowledgements, rejections, draft results, resolved conflict IDs and a `more` flag. The sync limits are 32 operations and 256 KiB per batch, with each value at most 96 KiB. Operation ids must be unique random hex or UUID values. The server must bind operations to the authenticated actor, validate catalogue identifiers and revisions, reject malformed kinds and fail closed on size or validation errors.

`pass` and unverified practice state are learner-controlled. They are useful continuity data, not proof of mastery. `verified` operations are server-only and are appended through the assessment/grader path. A signed-in client must not be able to write them through ordinary sync.

Deletion or corruption of local data does not delete cloud state. The deletion form offers a separate choice to erase this browser’s copy. Remove copies on other devices independently. Both facts must be visible in product copy.

### Assessment and code execution

Ordinary practice executes on the device. When signed in, code drafts can still sync as text. Only the optional cloud lab sends assessment submissions to the private runner. See the [runner contract](../services/runner/README.md). The portal, database and web host must not execute learner source directly.

Treat all submitted source and output as learner-controlled content. Do not index it for a public feature, use it as authentication material or expose it to other learners. The product should tell learners not to include credentials or unrelated personal information in code or drafts.

## Threat model

### Assets

- Identity linkage: issuer subject, email, display name, actor id and active session.
- Learning state: passes, drafts, preferences, assessment state and verified credit.
- Credentials: session cookies, desktop bearer tokens, server database token and runner token.
- Availability and integrity of sync ordering, cursors and local pending operations.
- Lesson content and offline bundles, especially where completion state is attached to them.

### Adversaries and accidents in scope

- Another person using the same unlocked browser or macOS profile.
- A learner or malicious client modifying their own unverified progress or trying to mint verified credit.
- A network observer or person-in-the-middle attempting to read or alter portal traffic.
- A stolen browser cookie, desktop bearer token or exported local profile.
- Malformed, oversized, replayed or conflicting sync operations.
- Server-side accidental exposure of the database token or direct database access.
- Runner escape attempts, abusive resource use or malicious student source.
- Partial writes, device shutdowns and retries during sync.

### Required controls

- Hosted portal traffic uses TLS. Only the sign-in redirect on Mac, iPhone and iPad uses loopback.
- State and S256 PKCE validation for OIDC and the Mac handoff. Keep direct provider and password identities separate.
- Browser writes are same-origin JSON POSTs with `no-store`; desktop bearer requests do not rely on an Origin header.
- Server-only database token, publisher or delegated portal private SpacetimeDB gateway, strict key format and no client database credentials.
- Server-side validation of operation kind, key, catalogue id, revision, size, count and authenticated actor.
- Server-only creation of `verified` operations.
- Atomic local commit of snapshot, cursor, acknowledgements and rejections. Mac uses a SQLite transaction. Browser crash recovery across separate storage operations remains a [release gate](PRODUCTION-READINESS.md#sync-01).
- Isolated runner service reached only with server-held runner configuration; no unsandboxed execution in the portal or database.
- Sign-out and session revocation on the server; local sign-out removes the client credential.
- Plain-language trusted-device warnings for localStorage, IndexedDB and SQLite copies.

### Explicit non-guarantees

- Hall Pass does not make browser storage, IndexedDB or the desktop SQLite file unreadable to someone who already controls the unlocked device profile.
- Practice passes are not proof of identity, proctoring, independent assessment or academic credit.
- Cloud sync is not a backup commitment unless a separate backup/export feature says so.
- Account deletion cannot rewrite already-created local copies, identity-provider records, or backup/log media before their scheduled expiry.
- The runner reduces execution risk; it does not make malicious or secret-bearing source safe to paste.

## Deletion semantics and limits

A permanent digest and generation counter per deleted principal separate future registrations from old offline changes. Outstanding sessions are invalidated immediately and cleanup processes remaining grants in batches. Account deletion removes the cloud profile, linked sign-ins, sync state, passes, review dates, drafts, preferences, assessment state and server-owned verified credit associated with the actor. It should fail closed if the request is unauthenticated, for another actor or lacks the required confirmation.

Deletion has these limits:

1. The browser offers an export and a choice to remove the selected profile’s localStorage and IndexedDB data. Sign-out evicts downloaded lessons. On Mac, resolve pending work before removing a local copy. Clear other devices separately.
2. The identity-provider account remains governed by that provider.
3. Spotify or Apple Music authorization is separate and must be disconnected with the music provider or plugin flow.
4. Plan update preferences may need a separate removal path when they are not tied to a verified account.
5. Backups, abuse-prevention records and security logs expire under the operator retention schedule rather than being edited in place. The schedule must be documented before production launch; do not claim immediate erasure from those media.
6. If a certificate or credential must remain verifiable after account deletion, that exception needs a separate explicit design. Until then, do not promise post-deletion verification.

## Safe rollout checklist

Use the [release runbook](RELEASE-OPERATIONS.md) and [current evidence](../.planning/quick/20261217-p0/SUMMARY.md). Checked controls have automated candidate evidence. Hosted observations and remaining independent checks are listed separately in the evidence.

- [x] Contract conformance tests pass for auth, session, exchange, revoke, profile and delete-user routes.
- [x] The shared Mac and iOS sign-in code uses random state and S256 PKCE. It rejects invalid loopback redirects and mismatched state.
- [x] `/auth/options` accurately reports hosted and Spacetime support; signed-out users are not offered cloud sync as active.
- [x] Browser write requests enforce JSON POST, same origin and no-store; desktop bearer requests remain narrowly scoped.
- [ ] Database token appears only in server configuration; no token is present in client bundles, pages, source maps or desktop artifacts.
- [x] Production uses the delegated portal. Profile, assessment and sync access requires a matching live learner session. The hosted drill covers rotation and invalidation.
- [x] Sync rejects more than 32 operations, batches over 256 KiB, values over 96 KiB, unknown kinds, bad keys, bad catalogue ids and client-written `verified` operations.
- [x] Replayed operation ids are idempotent or rejected deterministically; acknowledgements and rejections are committed atomically on clients.
- [x] Cursor handling survives interruption, overlapping tabs/devices and `more` pagination without losing or duplicating operations.
- [x] Empty-operation reads are supported and signed-out clients cannot read another actor's state.
- [x] Draft conflict behavior is tested with two devices and the `base` operation id.
- [ ] Practice passes are labelled unverified wherever completion or certificates are displayed.
- [x] Assessment grading appends verified credit only after a passing server result.
- [ ] Runner service isolation, authentication, timeouts, output limits and resource limits are tested with hostile and oversized source.
- [x] [Source candidate](../.planning/quick/20261217-offsite/SYNC.md#candidate-follow-up) explains trusted-device risk and distinguishes download removal from queued edits.
- [ ] Check the released clients for clear removal choices covering Cache Storage downloads, IndexedDB sync state and localStorage working copies.
- [x] Account deletion test proves cloud state removal and documents remaining local, provider, backup and log copies.
- [x] Incident rollback disables sync and assessment writes without deleting local learner data.
- [x] The [recovery drills](BACKUP.md) check verified email ownership, billing references, assessment credit, queued writes and exclusion of deleted accounts. The encrypted archive excludes passwords, verifiers, challenges and sessions. A restored email account requires fresh mailbox verification.

## Before public deployment

- Document actual provider, backup and security-log retention and test restoration and erasure.
- Review the [runner isolation and host requirements](../services/runner/README.md) on the deployment host.
- Test account changes and local data removal on each supported browser and Mac version. Signing out revokes access to the portal. It does not erase every local working copy.
