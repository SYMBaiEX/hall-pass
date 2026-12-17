# Hall Pass Cloud development

Run `npm run cloud:dev` from the repository root. Open [the local portal](http://127.0.0.1:7402/) and run `npm run cloud:desktop` in a second terminal. The second command launches the local Rust build and uses the same portal. A packaged release continues to use its own configured origin. Keep server credentials out of the desktop environment.

## Study on more than one device

1. On Mac, choose local study or sign in through the browser. The profile page lets you switch later. Local mode keeps the device's progress file. During sign-in choose whether to merge local practice. If the same lesson has two existing drafts, the account copy wins the initial merge and the original local file remains.
2. Sign in on the web with the same identity. The server derives an account from issuer and subject. Never assume two different providers with the same email belong to one account.
3. The web cloud menu shows sync status. On a private computer, opt into the offline download and wait for it to finish before disconnecting. Reopen the same origin and browser profile. A new browser needs an online sign-in. Cache Storage holds downloaded content and IndexedDB holds the sync queue. Sign-out clears downloads. Clear site data separately to remove working copies, after syncing wanted edits.
4. Practice passes, successful review dates, matching lesson drafts, weekly goal and large reading text sync. Desktop notes, custom modules, portfolio files, Guide conversations, local certificates and device settings stay local. A server-checked Python milestone is shown in the cloud lab. The Mac opens that lab in the browser.

Both clients save locally before syncing. Desktop stores cloud snapshots, draft parents, cursors and outgoing edits per account in SQLite, with session credentials in the macOS Keychain. Browser edits use account-scoped storage. Clients poll the portal with a cursor, send bounded batches and retry after reconnection. Stale preference writes are rejected. Conflicting drafts have bounded retention. Capture both versions before editing the same draft offline on two devices, as the UI does not yet provide a full conflict editor.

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

The shared [reward rules](../src/rewards.json) define the eight ranks, three weekly goals and 45 medals. The Rust and Wasm views use the same journey and medal components. The classic browser receives the same definitions during `website/sync.sh`. Each client calculates the current week from local Monday through Sunday. A promotion or medal appears only when a successful local save crosses its threshold. Refreshing an account updates progress silently.

For a current revision with a pass and a review on different dates, the gateway retains one undated `recall` marker per lesson, including reviews beyond the three daily slots. The marker has `at = 0` and the exercise ID and revision. It survives expiration of the dated evidence. A client applies it only to a matching completion. It contributes to the Recall medal alone. Clients cannot write markers, ranks, quests or medals. Practice remains self-reported and separate from verified assessments.

Deploy the gateway before updating clients. No SpacetimeDB table migration is required. Older gateways do not generate markers. Previously expired or unsent history cannot be reconstructed on a fresh device. Different local dates, old first-pass timestamps near midnight, custom lessons, and older local-only study records can yield different totals. Guide selection and appearance remain device preferences.

### Server assessments

Practice runs on device and can be repeated offline. Prerequisite and catalog checks enforce ordering on sync. A practice pass is self-reported and cannot establish mastery. Only the server can write verified credit. The online lab sends source to a separate service on port 7420. It uses disposable, resource-limited rootless containers without network, with randomized single-use challenges and hidden cases for the Python milestone. Never paste credentials into source. Run the service on dedicated isolated infrastructure before exposing it to public traffic.

## Verification

Run `npm run cloud:test` for the focused integration and browser fixture tests. The full stack tests below need Chrome, macOS and an empty development Keychain slot. Close other local clients and stop the normal portal first. The synthetic provider on port 7411 only runs with an explicit flag. Each launch uses a separate test database.

```sh
npm run cloud:dev -- --test-idp
# In another terminal
npm run cloud:test:live
```

The last test deletes the synthetic account and checks revocation across sessions. Restart without the flag for actual sign-in. When changing curriculum, refresh version metadata with `python3 website/generate.py --update-desktop` and review the resulting catalog alongside the module change.

## Production

The canonical origin is `https://hallpasslabs.com`. The Vercel project uses `HP_AUTH_MODE=direct`. The first-party page at `/sign-in` presents Google, GitHub and email. OAuth uses the existing production `HALL_PASS_GOOGLE_CLIENT_ID`, `HALL_PASS_GOOGLE_CLIENT_SECRET` and corresponding GitHub variables. Callbacks are `/api/auth/callback/google` and `/api/auth/callback/github`. The local SpacetimeAuth issuer and client are separate. Email accounts use salted scrypt hashes. Mailbox verification, recovery and account linking are not implemented. Use the same method on both devices. The Mac app exchanges a single-use loopback code with its own PKCE verifier.

The production gateway uses `HP_DB_MODE=portal`, `HP_DB_URL=https://maincloud.spacetimedb.com`, `HP_DB_NAME=hall-pass-labs-prod` and a dedicated server-only `HP_DB_TOKEN`. The module publisher grants a single portal identity via `set_portal`. This identity can call record operations, including `hp_get`, without receiving the publisher's CLI credentials. To rotate, prepare a replacement identity, change the grant and deploy the matching protected Vercel value together. Changing the grant immediately revokes the previous identity. Never put either token in a browser, client binary or Git.

The production site uses device execution for normal exercises. The dedicated cloud lab is available on the local development stack. It requires its own isolated service before remote assessments can run in production. The 0.1.17 public DMG predates sync. The local 0.1.18 build defaults to the public origin.

## Further rollout checks

For the optional cloud lab, set HP_RUNNER_URL and HP_RUNNER_TOKEN on the server only. Keep the production and development identities separate. Test backups, restore, account deletion, distributed load, runner isolation and provider login before switching production. See the [privacy checklist](CLOUD-PRIVACY.md). This setup does not import legacy Neon records.
