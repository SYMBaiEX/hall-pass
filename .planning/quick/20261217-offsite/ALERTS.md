# OPS-02 · Off-device alert delivery

On December 17, 2026 in Chicago, the release Mac and the GitHub runner used the [availability workflow](../../../.github/workflows/availability.yml) from [2ea3eb6](https://github.com/SYMBaiEX/hall-pass/commit/2ea3eb6c7aa1ed1c56dcacd06a3f03c29296faf7). The operator who created the schedule matched the signed-in dispatch account. The Mac had both launch agents registered, recent timestamps, zero pending notices and no open alerts.

## Evidence

Times below use UTC on December 18. The drill changed only the runner's input. No live signal, monitoring preferences or notification settings were modified.

| Time | Observation |
| --- | --- |
| 00:42:15 | The [manual alert drill](https://github.com/SYMBaiEX/hall-pass/actions/runs/50194686565) passed the public site, gateway, offline worker and Wasm checks. It then rejected a deliberately stale timestamp and exited with code 1. The failed result was expected. |
| 00:42:38 | The operator’s connected Gmail account received GitHub’s automated failure message. Its title matched the drill and its link contained the exact failed run ID. |
| 00:42:41 | The operator’s GitHub notifications contained an unread CI failure alert naming this drill on main. |
| 00:42:56 | The [normal manual run](https://github.com/SYMBaiEX/hall-pass/actions/runs/50194808947) passed the same public probes and reported “Monitor signal current” with the live signal. |

After two successful launchd invocations, the operator enabled requireBackup and the Mac published a fresh healthy signal. The [backup-aware probe](https://github.com/SYMBaiEX/hall-pass/actions/runs/50195431259) passed. A missing, unreadable or failed status, or a receipt at least ten minutes old, now raises the same incident as a missed gateway check.

The signed-in operator’s two services received the alert. No separate message was sent. The normal run proves the live signal still worked. Both runs were manually dispatched. Human acknowledgement, delivery to a physical phone and scheduled trigger timing remain unverified. Check the [run history](https://github.com/SYMBaiEX/hall-pass/actions/workflows/availability.yml?query=event%3Aschedule) for an automatic run. Repeat the [drill](../../../docs/OPERATION-CHECKS.md#test-independent-alert-delivery) if the workflow owner or notification channel changes.
