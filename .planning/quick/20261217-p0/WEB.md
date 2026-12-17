# Web release checks · 17 December 2026

## DATA-02

The public [early access guide](../../../website/pages/terms.html) describes independent practice on personal devices, separate sign-in methods, local and synced copies, fictional classroom data and the limits of practice credit. It appears in public navigation and on the registration page. This is a product usage guide. It makes no assertion of a binding agreement or legal approval.

[Privacy](../../../website/privacy.html) describes optional Guide context, returning to on-device replies, local deletion and the separate provider. Compared with [Guide integration](../../../docs/GUIDE-INTEGRATION.md#context-and-access) and [the actual history selection](../../../src/ui/wisp/chat/agent/mod.rs). Verified the cap of three earlier completed AI exchanges and the 240/480 character limits. The reader now distinguishes local practice from the signed-in experience. A local deletion leaves queued changes and synced drafts, which can return. Independent review of terms and provider retention remains open.

## HELP-01

The [private support route](../../../website/pages/help.html) explains the minimum report details and how to follow up. Verified four topics using only keyboard navigation. Each topic exposes the right mailbox and subject without preloading learner information. The keyboard checks sent no mail. One separately authorized fictional support request appeared in Sent. There was no independent receipt or response, so closure remains open.

For an authorized mailbox drill use a fictional learner and a single topic. Record the request time, topic, first response and resolution time without storing an address or the original message in this repository. Route missing work to the maintainer for device preservation before deletion or profile changes. Prioritize security reports and avoid forwarding personal data. Ask for confirmation of recovery and close the same thread. Confirm the receiving address and available coverage before publishing a response commitment. The inbound, response and closure steps have not been verified here.

## A11Y-01

[Keyboard and accessibility tests](../../../scripts/test-reader-access.cjs) use Chrome with generated pages, a synthetic account and intercepted network calls. On this Mac, four checks passed.

1. Reload a failed lesson, restore focus, read the question and format from the Chromium accessibility tree, enter a wrong answer, edit, retry, record and advance focus. A failed sign-out announces the error and retains keyboard focus for retry.
2. On a 390 px screen, request a simulated reset, correct an invalid code, reset and return to the password field. No live mailbox was used.
3. Navigate the help selector with the keyboard and verify private email destinations.
4. Load the real WebGPU workspace, Tab to the persistent standard reader link after the canvas appears and reopen the same lesson. The Mac-only check is skipped on Linux.

The isolated build also passed 12 existing reader checks, five public navigation and disclosure tests and the keyboard export and removal check. Repeat after generating the web build with `node --test scripts/test-reader-access.cjs scripts/test-device-data.cjs` and `node scripts/test-learn.cjs`.

Inspecting Chromium semantics does not establish what VoiceOver actually speaks. Mac and browser VoiceOver traversal, live reset and inbox reception require separate evidence.
