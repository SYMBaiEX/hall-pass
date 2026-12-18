# Gateway incident checks

Use this alongside [release operations](RELEASE-OPERATIONS.md#service-interruption). The monitor checks the last five minutes of production gateway events. For an offline rehearsal run `node --test website/server/operations.test.js`. This test uses synthetic events and a simulated clock. It never contacts Vercel or sends notifications.

## Unattended Mac operation

Sign into the Vercel CLI as the release operator, enable local notifications and run `node scripts/operation-monitor.mjs --check` to confirm access to the production project. Stop any foreground `--watch` process before installing. Use a single writer.

```sh
node scripts/operation-agent.mjs plan
node scripts/operation-agent.mjs install
node scripts/operation-agent.mjs status
```

`plan` validates the launch property lists and optional delivery configuration without installing anything. `install` registers two per-user jobs with launchd. It copies the monitor scripts into the private directory `~/Library/Application Support/Hall Pass Operations` and records stable executable paths for Node, the Vercel CLI and, when available, the GitHub CLI. Reinstall after updating these tools or the monitor. The jobs start at login and continue after Terminal closes.

- `org.hallpass.monitor` checks immediately and every four minutes. Five-minute windows overlap by one minute so a short delay does not create a blind spot. Each window is evaluated separately. Never add these counts across windows.
- `org.hallpass.watchdog` checks the monitor timestamp every minute. At ten minutes without a completed poll, it issues one local alert and, if configured, an incident callback. It reports recovery when polls resume. A resumed poll also flags a ten-minute gap even when the watchdog was asleep.
- `status` emits JSON. Exit 0 requires both jobs registered, recent timestamps for both, no open alerts, and no outstanding notifications or delivery errors. Allow one minute after installation for the watchdog’s first check. During an outage inspect `window.json`, `watchdog.json` and the two jobs with `launchctl print gui/$(id -u)/org.hallpass.monitor` and the corresponding watchdog label. Check plan limits and CLI sign-in if reports show `monitor unavailable`.
- `node scripts/operation-agent.mjs uninstall` unloads both jobs and removes their plists. It leaves the private scripts, receipts, optional delivery settings and queued alerts intact. Reinstalling resumes pending work.

A user LaunchAgent cannot run while the Mac is asleep, powered off or logged out. Monitor the absence of heartbeats outside the Mac to cover those cases. A healthy local result cannot confirm that a person received the page.

## Optional HTTPS delivery

The default is macOS notifications only. To enable a separate incident receiver or heartbeat service, provision a private `delivery.json` in the monitor directory. The file must be a regular file owned by this user with permissions 0600. Keep routing credentials out of source control, shell arguments and launch plists. Use HTTPS endpoints under the operator’s control. The receiver must accept JSON POSTs and return a 2xx response directly. Redirects are refused.

```json
{
  "incidents": "https://alerts.example.invalid/hall-pass",
  "heartbeat": "https://checks.example.invalid/hall-pass"
}
```

Either key may be omitted. An incident request includes an opaque event ID, check timestamp and fixed notification messages. The monitor persists the transition before sending, and retries failed channels in order at each poll. Deduplicate by the `Idempotency-Key` header, which matches the event ID. During long outages each job retains the oldest event and the latest 63 events. Restore the endpoint and confirm zero pending events before removing the configuration. Local and remote delivery attempts are independent.

A heartbeat request includes an ID, timestamp and open alert count. Heartbeats signal completed checks and may include active incidents. Treat a nonzero count as unhealthy. An unavailable log window or undelivered notification suppresses heartbeats. Configure a missing-heartbeat alarm on the receiver and verify it independently, including losing access to the Mac. Never send a raw gateway event to the receiver.

## Supervised operation

1. For foreground operation only, start `node scripts/operation-monitor.mjs --watch` with an authenticated Vercel CLI and macOS notification access. Keep this process running. An incomplete window raises a monitor availability incident.
2. When alerted, inspect the counters and active incidents in `~/Library/Application Support/Hall Pass Operations/window.json`. After reviewing all open incidents, run `node scripts/operation-monitor.mjs --ack` on that Mac. This records their alert names and opening timestamps in `acknowledged.json`. The next poll reflects the acknowledgement. A recurrence has a new opening time.
3. If a second window still breaches the threshold at least five minutes after opening, the monitor sends a local escalation even if acknowledged. Contact the responsible operator. For unacknowledged incidents, further failing windows trigger reminders at least fifteen minutes apart. Quiet windows keep an incident open without repeated alerts.
4. Inspect the deployment and preserve queued edits. Follow the release runbook for remediation. For sync incidents other than latency, the monitor requires a clean window with an acknowledged operation. Confirm both clients converge before closing the incident record.

## Reading the sync counters

Each signal below needs at least three affected requests and at least 5% of all sync requests in the window. One batch with ten rejected operations counts as one affected request.

| Alert | Signal | Initial check |
| --- | --- | --- |
| sync requests invalid | HTTP 400 or 413 | Confirm the worker version and request limits. Preserve unsent edits. |
| sync throttled | HTTP 429 | Check request volume and server retry intervals. |
| sync database retries | Requests with a database compare-and-swap retry | Check contention and repeated submissions. A retry may still succeed. |
| sync writes rejected | Responses containing at least one rejected operation, including HTTP 200 | Check client and lesson revisions and the recovery queue. Individual rejections can be expected. |

The monitor also retains the existing server-error, pause and latency checks. It cannot see devices still offline. A local acknowledgement records an operator action on that Mac. It provides no independent proof of external paging, human response or unattended coverage.

## Off-device monitoring

[Hall Pass availability](https://github.com/SYMBaiEX/hall-pass/actions/workflows/availability.yml) probes public sign-in options, the home page, the offline worker and the guide Wasm from a GitHub runner. It runs every 15 minutes at minutes 7, 22, 37 and 52 UTC, or on manual dispatch. Scheduled runs can be delayed. A failed workflow is an external signal. Receipt by a human depends on [GitHub Actions notification preferences](https://docs.github.com/en/actions/concepts/workflows-and-actions/notifications-for-workflow-runs).

On the designated release Mac only, enable this integration by writing `{"enabled":true,"requireBackup":false}` to a private `external.json` next to the monitor. The signed-in GitHub CLI needs permission to set the repository variable HP_MONITOR_PULSE. A healthy poll reports the current time. A failed local check reports only the word incident. No account details, operation counts, destination URLs or credentials leave the Mac in this signal. Set requireBackup to true when the offsite writer is installed to require a verified round trip in the preceding ten minutes. Missing, unreadable, failed or expired backup status triggers a backup unavailable incident when required. The normal retry and acknowledgement rules apply. The first poll after installation may report an incident until the watchdog has run.

A missing signal or one at least 15 minutes old fails the workflow even if the public gateway still responds. If it fails, inspect `node scripts/operation-agent.mjs status`, the backup status and the last successful run. Check the Mac is awake and logged in and that the GitHub and Vercel CLIs still have access. Repair the underlying task and verify a new healthy scheduled signal. Never set a replacement timestamp by hand. When retiring the Mac, move monitoring before removing the jobs. To run the offline cases use `node --test scripts/test-operation-probe.mjs website/server/operations.test.js`.

### Test independent alert delivery

Use a signed-in operator account. The [scheduled workflow recipient](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#actor-for-scheduled-workflows) is the last user to change the cron expression. Check the actual operator inbox when that owner changes.

1. Confirm the Mac reports healthy. Dispatch `gh workflow run availability.yml --ref main -f stale_drill=true`. This manual run substitutes a fixed old timestamp on the runner only. It intentionally fails under the title “Hall Pass alert drill (expected stale signal failure)”. Scheduled runs and plain dispatches retain the real signal.
2. Open the resulting run. Verify the public site, gateway, offline worker and guide passed first, followed by “No recent healthy Hall Pass monitor signal”. Other failures require investigation.
3. Verify the failed Hall Pass alert drill reached the operator’s GitHub notifications or configured inbox. Match the run link and timestamp. A red check alone cannot prove delivery.
4. Run `gh workflow run availability.yml --ref main` with no inputs and confirm “Monitor signal current”. Record both public run links, the delivery channel and whether a human acknowledged. Keep private notification identifiers out of the report.
