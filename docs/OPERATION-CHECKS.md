# Gateway incident checks

Use this alongside [release operations](RELEASE-OPERATIONS.md#service-interruption). The monitor checks the last five minutes of production gateway events. For an offline rehearsal run `node --test website/server/operations.test.js`. This test uses synthetic events and a simulated clock. It never contacts Vercel or sends notifications.

## Supervised operation

1. On the release Mac, start `node scripts/operation-monitor.mjs --watch` with an authenticated Vercel CLI and macOS notification access. Keep this process running. An incomplete window raises a monitor availability incident.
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
