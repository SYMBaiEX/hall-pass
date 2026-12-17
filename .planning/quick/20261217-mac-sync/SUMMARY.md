# Mac refresh and hosted sync verification

On December 17, 2026, the portal gateway and web client went live on [hallpasslabs.com](https://hallpasslabs.com) in Vercel deployment `dpl_fZy183KxAAW4db88hGff91uR1Bqq`. The public Wasm matched the local release byte for byte. The existing production SpacetimeDB schema was unchanged. The Mac build was tested locally and has not been distributed.

## Signed-in production run

The test used a temporary account, an isolated Mac app with its own profile and Keychain service, and separate Chrome sessions on the same computer. A driver submitted successful exercise outcomes through the native profile and browser practice APIs. This tested synchronization after grading. It did not exercise entering every answer through the UI.

| Action | Observed |
| --- | --- |
| Complete three lessons on Mac across two study dates | Both clients reached Scout with 34 XP and three medals. |
| Review the first lesson and complete another on web | The Mac received a pass, review and recall. Both showed 48 XP, two stars and five medals. |
| Disconnect both clients and complete the same lesson on both, plus another review and a new lesson on Mac | The hosted cursor stayed at 6. All three Mac edits survived an offline restart. |
| Reconnect web, then launch Mac with its window hidden | The web upload advanced the cursor to 7. Mac automatically drained its queue and both reached cursor 10, six lessons and 72 XP. The shared lesson earned XP once. |
| Complete four more lessons offline in Chrome and reconnect | Mac received the changes in the background. A fresh browser login restored the same 10 lessons, 131 XP, Explorer rank, three stars, quest counts 3/3, 6/6 and 1/1, and six medals. |
| Repeat sync | Cursor 14, zero pending or rejected operations, no incoming changes. The account record stayed at version 5 in hosted SQL. |

The first run recorded the open Mac Achievements render reaching ten lessons without interaction. During the repeat run, macOS locked. The test exposed a startup dependency on rendering. After the fix the app adopted the account immediately and uploaded the same pending edits while hidden. Rebuilding the isolated app required a fresh sign-in to the same test account. The final run verified deferred invalidation and offscreen rendering. The physical unlock transition remains unobserved. Both test accounts were deleted, Mac sign-out succeeded and the second web session returned 401 after deletion.

## Regression checks

- Native release tests passed 200 with 11 ignored. Website tests passed 45 with two skipped. Cloud tests passed 90 with one ignored.
- The GPUI browser smoke test, native standard smoke test, cloud smoke test, formatting and four GSD artifact checks passed. The cloud smoke test checks a single refresh for a changed batch, duplicate replay and empty poll, with no celebration.
- Strict Clippy reported existing type complexity in tests/achievements.rs and chunk iteration in src/ui/wisp/render/web.rs. The rerun passed with only those two lint categories allowed.
