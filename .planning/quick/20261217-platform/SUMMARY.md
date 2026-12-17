# Platform and web candidate · 17 December 2026

[Plan](PLAN.md) · [Delivery](SECURITY.md) · [Backup](BACKUP.md) · [Mac and web replay](SYNC.md) · [Expansion gates](../../../docs/PRODUCTION-READINESS.md)

## Scope

This candidate leaves the installed Mac app, production database and public deployment unchanged. Development used synthetic learners. The browser worker version is `2026.12.17-cloud.4`.

- SEC-01 adds deployment target checks, protected bundle validation and Mac distribution checks. The gateway and the publisher have distinct duties.
- OPS-01 and DATA-01 add publisher-only capture, independent deletion evidence, an encrypted checkpoint command, offline verification and atomic restore into an empty database. The [recovery procedure](../../../docs/BACKUP.md) describes independent storage and the later changes needed to recover through an incident.
- SYNC-03 and AUTH-02 preserve edits while the server asks clients to wait or a learner needs to sign in again. A rejected batch stays local. Both client orders converged on the same progress, draft and awards.
- The signed-in web workspace now uses a single worker to render the shared Rust companion. The toolbar, Guide, Settings and GPUI lesson header use the same instance. Selection, custom colors, pointer tracking and lesson feedback control its pose. A learner's saved choice takes precedence over the public choice on a shared computer. Motion changes invalidate paint without reopening the current lesson. Reduced motion and rendering failure use a still pose.
- The homepage links the selected character to the Python turtle exercise. After a complete turn, the learner can put the drawing into the guide's orbit. This geometry survives client-side public navigation. The public sidebar covers all 21 product, learning, resource and policy routes, including blog posts. Mobile uses a Browse disclosure. The landing page and sign-in retain their dedicated layouts.

## Acceptance evidence

| Scenario | Result |
| --- | --- |
| Mac release checks | `npm run check:release` exited successfully. Both Wasm builds matched their checked-in assets. Strict native and database Clippy passed. The site passed 68 checks and seven artifact tests. All nine database checks deferred by the site suite passed in the database stage. |
| Hosted lifecycle | `node scripts/check-maincloud.mjs --maincloud` passed five checks. Two disposable databases exercised account deletion, registration, isolated logical restore, replay, idle retention and delegated access rotation. Teardown verified removal of both databases. |
| Encrypted recovery | The local checkpoint wrote and verified separate study, journal and receipt files. The release test exercised restore, deletion reconciliation and rejection of stale or invalid inputs. The hosted logical rehearsal did not exercise provider disaster recovery. |
| Browser to Mac and back | Authenticated GPUI navigation and the Chrome to Keychain and SQLite handoff passed against the loopback identity provider. Chrome offline storage and native transport ran on one Mac. |
| Interactive guide | Browser tests checked changing worker pixels, all six choices, the same canvas through navigation, reduced motion and resuming inside a lesson. The public suite passed desktop, phone, video fallback and reduced motion. The browser retained the same rig when visiting product pages and navigating history. |
| Layout and copy | Reviewed the homepage at five Taste viewports. The static preview lacked the auth endpoint. A second check through the local gateway loaded the page and completed the flower interaction without HTTP errors. The 320px Help controls now wrap. All 23 routes fit at 320, 390, 768, 920, 921, 1024, 1150 and 1400 pixels. |
| Planning | GSD verified all three tasks and all three required artifacts. The BMAD browser scenarios run through the existing release scripts. |

Native formatting and direct formatting checks on the changed Rust files passed. Recursive formatting from the separate web manifest cannot resolve the native-only appearance panel through the included source path.

## Remaining release work

Confirm credential custody, independent storage and scheduling, retention, current deletion coverage, identity recovery and a timed production-equivalent restore. Rehearse both replay orders on two physical devices with the packaged app and verify celebrations. The remaining [readiness criteria](../../../docs/PRODUCTION-READINESS.md#expansion) stay open until their own acceptance evidence is available.
