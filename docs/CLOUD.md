# Hall Pass Cloud development

Run `npm run cloud:dev` from the repository root. Open [the local portal](http://127.0.0.1:7402/) and run `npm run cloud:desktop` in a second terminal. The second command launches the local Rust build and uses the same portal. A packaged release continues to use its own configured origin. Keep server credentials out of the desktop environment.

## Study on more than one device

1. On Mac, choose local study or sign in through the browser. The profile page lets you switch later. Local mode keeps the device's progress file. During sign-in choose whether to merge local practice. If the same lesson has two existing drafts, the account copy wins the initial merge and the original local file remains.
2. Sign in on the web with the same identity. The server derives an account ID from the provider and its stable subject, or from the normalized address for an email and password account. Never assume two different providers with the same email belong to one account.
3. The web cloud menu shows sync status. On a private computer, opt into the offline download and wait for it to finish before disconnecting. Reopen the same origin and browser profile. A new browser needs an online sign-in. Cache Storage holds downloaded content and IndexedDB holds the sync queue. Sign-out clears downloads. Clear site data separately to remove working copies, after syncing wanted edits.
4. Practice passes, successful review dates, matching lesson drafts, weekly goal and large reading text sync. Desktop notes, custom modules, portfolio files, Guide conversations, local certificates and device settings stay local. A server-checked Python milestone is shown in the cloud lab. The Mac opens that lab in the browser.

Both clients save locally before syncing. Desktop stores cloud snapshots, draft parents, cursors and outgoing edits per account in SQLite, with session credentials in the macOS Keychain. Browser edits use account-scoped storage. Clients poll the portal with a cursor, send bounded batches and retry after reconnection. Stale preference writes are rejected. Conflicting drafts have bounded retention. Capture both versions before editing the same draft offline on two devices, as the UI does not yet provide a full conflict editor.

## Returning to the same account

Check the sign-in method and the first eight characters of the account ID on both devices. Two profiles can use the same email address. If a profile looks empty, compare the IDs before merging or deleting anything.

- **Mac** · Choose **Sign in again** after expiry. Continue with the original account in the system browser. A cancelled or timed-out return leaves the editor and its queue on the Mac. Cancel the waiting attempt and start again from the app. To change accounts, sign out and select another profile. A local merge requires a separate choice.
- **Web** · Keep the original tab open and choose **Sign in again**. After authentication, return to the original tab. It checks the signed-in account before sending pending edits. **Retry sync** repeats the check. A different account can use this browser while the original queue waits. After signing out, use **Profiles on this browser** on the sign-in page to return to an earlier account. Save form changes explicitly after returning.
- **Both** · The short ID is a visual hint. The gateway compares the full expected ID with the authenticated identity. A wrong account cannot complete a resumed handoff. Deleting local storage before pending edits reach the cloud can permanently remove them.

### AUTH-02 rollout and acceptance

Deploy the database, gateway, website, offline worker and Mac build as a coordinated release. Provider is mandatory on session records, desktop grants and sync replies. Use `actor` for the account ID and `displayName` for presentation in web profiles. A deleted account cannot reclaim its previous actor or queue by registering again.

For isolated local acceptance, use the synthetic identity provider in [Verification](#verification). With the default development port occupied, set `HP_TEST_ALT_PORT=1` for both the local test server and `node scripts/test-cloud-handoff.cjs` to use port 17402. Use a disposable local test database and an empty development Keychain slot. This test revokes synthetic sessions and checks browser and native replay.

Before release, test the installed Mac candidate and the hosted web candidate with a test learner. Compare the IDs and methods, save a draft offline, expire the session, cancel consent, try another profile with the same mailbox, then resume the original one. Confirm the other profile is unchanged and the new draft appears once on both clients. Repeat in reverse. Verify the Mac timeout, explicit merge choice, sign-out and deletion confirmation. Use a disposable account for any completed deletion.

## Bootstrap a fresh development host

Use Node 22 or newer, npm, Python 3, Rust, OpenSSL, curl, Chrome for tests and a rootless container runtime. Install the desktop prerequisites from the repository README. Install the Rust target and dependencies.

```sh
rustup target add wasm32-unknown-unknown
npm ci
npm --prefix website ci
sh scripts/spacetime-local.sh install
```

The install helper verifies the pinned SpacetimeDB 2.18.0 binary for Apple silicon or Linux x86-64. Development data, local owner credentials and signing keys live in ignored `.build/cloud`. Protect and back these up together. Removing this directory also loses local databases.

On this Mac, the execution service uses a dedicated Colima VM with no project mounts. These commands are for initial setup on a fresh Mac.

```sh
brew install colima docker
colima start hall-pass --cpu 3 --memory 3 --disk 28 --mount none --activate=false
colima ssh -p hall-pass -- sh -lc 'sudo apt-get update -qq && sudo DEBIAN_FRONTEND=noninteractive apt-get install -y -qq uidmap dbus-user-session docker-ce-rootless-extras slirp4netns && sudo loginctl enable-linger "$USER" && dockerd-rootless-setuptool.sh install --force'
```

The startup helper forwards the guest user's rootless socket to a private local socket and provisions the locked images on first use. The VM persists across portal restarts. Stop the portal before running `colima stop hall-pass`. For another host, configure a dedicated rootless Docker or Podman runtime as described in the [runner guide](../services/runner/README.md). After reviewing any change to the container script or image list, re-provision and restart. On this Mac while the VM tunnel is active, use the following commands.

```sh
unset DOCKER_CONTEXT
export DOCKER_HOST="unix://$PWD/.build/cloud/private/docker.sock"
node services/runner/provision.mjs
node scripts/test-cloud-runners.mjs
```

## Service boundaries

The portal on port 7402 uses a private SpacetimeDB database on port 3700. The development database is `hall-pass-dev2`. The separate Maincloud project `hall-pass-labs-dev` provides hosted SpacetimeAuth. Local learner writes stay on this computer. Opening localhost on another computer will not reach this database.

Set `HP_AUTH_CLIENT_ID` to a public SpacetimeAuth web client's ID or use the existing local setup. The issuer is `https://auth.spacetimedb.com/oidc`. Register the exact redirect `http://127.0.0.1:7402/api/auth/callback`, use authorization code with S256 PKCE and token endpoint authentication method `none`. The Mac exchanges a separate one-use loopback code. Configure upstream Google and GitHub clients in the SpacetimeAuth project using the provider-specific callback shown there. Keep their secrets in the provider dashboard.

The gateway authenticates each request, binds writes to the session, and uses owner-only reducers to store versioned records in private tables. Each account has a compacted sync record. Its write cost grows with saved work. The clients have no database owner token. The classroom simulator on port 7401 is separate.

### Daily stars and study dates

Each different lesson passed on a local calendar day earns one star, up to three. The immutable first pass supplies XP. A later successful review can extend a streak and earn a star. Failed attempts and custom lessons stay on the original device.

For a previously passed catalog lesson, the client sends a `review` with the lesson key, exercise ID and revision. Its `at` field represents the learner's calendar date as noon UTC. Read the UTC date directly, without converting to the receiving device's time zone. Existing first passes keep their timestamps. New clients keep the first pass within the intersection of its local and UTC calendar day so the gateway can compare its day with a review. The browser preserves the original time locally. A review cannot satisfy a prerequisite or add verified credit.

The gateway validates the matching pass and current revision, then uses the same per-account compare-and-swap operation and cursor as other practice edits. Retries reuse the operation ID. Concurrent reviews of the same lesson and date count once. Sync returns at most three distinct review lessons per date in a rolling 366-day window. Older reviews drop out of reads and are compacted on the next write. The Mac keeps its full local history, so detailed attempt counts can differ between devices.

### Companion ranks, weekly quests and medals

The shared [reward rules](../src/rewards.json) define the eight ranks, three weekly goals and 45 medals. The Rust and Wasm views use the same journey and medal components. The standard lesson reader receives the same definitions during `website/sync.sh`. Each client calculates the current week from local Monday through Sunday. A promotion or medal appears only when a successful local save crosses its threshold. Refreshing an account updates progress silently.

For a current revision with a pass and a review on different dates, the gateway retains one undated `recall` marker per lesson, including reviews beyond the three daily slots. The marker has `at = 0` and the exercise ID and revision. It survives expiration of the dated evidence. A client applies it only to a matching completion. It contributes to the Recall medal alone. Clients cannot write markers, ranks, quests or medals. Practice remains self-reported and separate from verified assessments.

The [v2 cutover](RELEASE-OPERATIONS.md) applies to the full study record, including recall markers. Previously expired or unsent history cannot be reconstructed on a fresh device. Different local dates, old first-pass timestamps near midnight, custom lessons, and older local-only study records can yield different totals. Guide selection and appearance remain device preferences.

### Server assessments

Practice runs on device and can be repeated offline. Prerequisite and catalog checks enforce ordering on sync. A practice pass is self-reported and cannot establish mastery. Only the server can write verified credit. The online lab sends source to a separate service on port 7420. It uses disposable, resource-limited rootless containers without network, with randomized single-use challenges and hidden cases for the Python milestone. Never paste credentials into source. Run the service on dedicated isolated infrastructure before exposing it to public traffic.

## Verification

Run `npm run cloud:test` for the focused integration and browser fixture tests. The full stack tests below need Chrome, macOS and an empty development Keychain slot. Close other local clients and stop the normal portal first. The synthetic provider on port 7411 only runs with an explicit flag. Each launch uses a separate test database.

```sh
npm run cloud:dev -- --test-idp
# In another terminal
npm run cloud:test:live
```

The last test deletes the synthetic account and checks revocation across sessions. Restart without the flag for actual sign-in. After publishing curriculum, [advance the Marketplace lock](MARKETPLACE.md#promote-a-revision) and verify both the hosted study data and the Mac sync keys from that revision.

## Production

The canonical origin is `https://hallpasslabs.com`. The Vercel project uses `HP_AUTH_MODE=direct`. The first-party page at `/sign-in` presents Google, GitHub and email. OAuth uses the existing production `HALL_PASS_GOOGLE_CLIENT_ID`, `HALL_PASS_GOOGLE_CLIENT_SECRET` and corresponding GitHub variables. Callbacks are `/api/auth/callback/google` and `/api/auth/callback/github`. The local SpacetimeAuth issuer and client are separate. Email accounts use salted scrypt hashes. See the [email rollout](#email-verification-and-recovery) before deploying the new gateway. Provider accounts remain separate. Use the same method on both devices. The Mac app exchanges a single-use loopback code with its own PKCE verifier.

The production gateway uses `HP_DB_URL=https://maincloud.spacetimedb.com`, `HP_DB_NAME=hall-pass-labs-prod` and a dedicated server-only `HP_DB_TOKEN`. The module publisher grants a single portal identity via `set_portal`. The portal authenticates the learner and supplies a session key to `hp_actor_get` and `hp_actor_cas`. Both validate session expiry, account generation, applicable password generation and the key's actor in the transaction. The generic portal calls `hp_get` and `hp_cas` cannot read or change sync, profile or assessment rows. Only `hp_delete_account` can advance the deletion marker for the portal. The publisher retains administrative access. The gateway still manages session issuance and credential records and must be trusted. To rotate, prepare a replacement identity, change the grant and deploy the matching protected Vercel value together. Changing the grant immediately revokes the previous identity. Never put either token in a browser, client binary or Git.

The production site uses device execution for normal exercises. The dedicated cloud lab is available on the local development stack. It requires its own isolated service before remote assessments can run in production. The [0.1.20 Mac release](../.planning/quick/20261217-mac20-auth-acceptance/SUMMARY.md) includes sync, email recovery and saved-profile resume. Clients on 0.1.17 need to update to use it.

## Email verification and recovery

The production gateway uses Cloudflare Email Sending. See the [rollout record](../.planning/quick/261217-jdj-auth-01-auth-02-hosted-rollout-and-packa/SUMMARY.md) for verified flows and outstanding acceptance checks.

- Use the same email and password method on both clients. New accounts need an eight-digit code before a password or session is issued. Codes expire after ten minutes, allow five incorrect entries and are replaced on successful resend.
- Registration is open through Google, GitHub and verified email. Mac can also stay local. The optional plan updates form saves an email and preference independently of learner records.
- There are no known accounts to upgrade from the pre-verification format. Hash-only records are ineligible for login, registration over existing data, recovery and protected writes. No records were auto-verified or removed.
- Forgot password sends a reset code only for a verified password account. Google and GitHub users recover through their provider. The public response is the same for unknown and ineligible accounts. The hosted handler uses [Vercel waitUntil](https://vercel.com/docs/functions/functions-api-reference/vercel-functions-package) to keep delivery off the response path. Acknowledgment does not guarantee delivery. Monitor generic send failures and provider delivery status without logging addresses or codes.
- The private password record uses the same actor and salt/hash format as before. A conditional write consumes the proof and changes the credential ID. The gateway checks this ID for sessions and Mac exchanges. The reducer checks it in the protected write transaction. Completing a reset invalidates previous sessions. Sign in again on each device. On Mac, sign out first if the old account is still shown. A new Mac build allows 15 minutes for the browser to return.

### Release order

1. Configure server-only Vercel variables in the target environment. Use a dedicated Cloudflare token with only Email Sending Write for the sending account in `HP_EMAIL_API_TOKEN`, its account ID in `HP_EMAIL_ACCOUNT_ID`, a bare sender address on an enabled domain in `HP_EMAIL_FROM` and an independent high-entropy `HP_EMAIL_CODE_KEY` of at least 32 bytes shared by all gateway instances. Rotation of the code key invalidates pending codes. See the [Cloudflare Email Sending](https://developers.cloudflare.com/email-service/api/send-emails/rest-api/) and [recovery guidance](https://cheatsheetseries.owasp.org/cheatsheets/Forgot_Password_Cheat_Sheet.html). Production direct-auth builds check for these settings. This check cannot validate delivery.
2. Follow the [module and study record cutover](RELEASE-OPERATIONS.md) first, preserving the existing database. The retention tables and scheduled cleanup require the matching module. Deploy the gateway and sign-in page together, then distribute the Mac update. Keep the credential checks in place during rollback. An older gateway cannot enforce credential rotation.
3. In an isolated environment with authorized inboxes, check delivery, resend, new-account verification and password reset. Confirm the same profile, study goal, progress and pending edits after signing back in on both clients. Check that the old browser, old Mac session and earlier pending exchange are refused. Repeat on the intended hosted candidate before closing AUTH-01.
4. Run `npm test --prefix website` and `npm run cloud:test` with root and website dependencies installed. With the local service running, publish to a fresh `HP_LOCAL_DATABASE=hall-pass-test-<unique>` via `sh scripts/spacetime-local.sh publish`. Use that same variable for `sh scripts/spacetime-local.sh test`. These tests use synthetic mail. The local and hosted gateways use the same hp_get procedure.

## Further rollout checks

For the optional cloud lab, set HP_RUNNER_URL and HP_RUNNER_TOKEN on the server only. Keep the production and development identities separate. Test backups, restore, account deletion, distributed load, runner isolation and provider login before switching production. See the [privacy checklist](CLOUD-PRIVACY.md). This setup does not import legacy Neon records.
