# Companion ranks, weekly quests and medals

Learners can inspect eight companion crests, complete three Monday–Sunday quests and see the next step for each of 45 medals. Changing guides keeps the rank. Completing practice compares the saved history with the history immediately before the attempt. An intervening cloud refresh can update the baseline without earning a second celebration.

## Changes

- 70c641e adds the definitions in `src/rewards.json`, the shared journey in `src/achievements.rs` and the server-generated Recall marker. The gateway retains one undated marker per reviewed lesson in the private account record. It uses the existing SpacetimeDB compare-and-swap transaction, revision validation and replay cursor.
- fa595f2 connects the Mac and Wasm interfaces to the same Rust panels and artwork. The classic dashboard and lesson results use the same bundled thresholds. Web Achievements retains the paths and weekly calendar.

## Acceptance evidence

| Scenario | Local result |
| --- | --- |
| Rank and medal continuity | Rust and Chrome agree at six checkpoints in `tests/fixtures/weekly-rewards.json` on all nine medal counts, rank, quest counts and daily stars. Rust exercises promotions through 350 lessons with each of six guides. |
| Repeats, offline work and rollover | Shared Sunday and Monday checks, a delayed earlier review, new-day study and an idle week passed. Local pass dates matched the gateway calendar in Chicago, UTC+14 and UTC−12. |
| Local feedback | Native tests cover milestone text and zero-XP reviews. Classic Chrome displays Scout and Scholar once. The Wasm workspace recording test injects a separate completion while a lesson is open and checks the before and after aggregates. |
| Bounded evidence | The local portal exercised concurrent sessions, exact replay with no version change, account separation and restoration. Gateway tests check review expiry, three dated slots, undated overflow, same-day repeats and rejected direct awards. Browser tests cover reload after a lesson visit. |
| Interaction and layout | Standard Mac smoke passed including pinned medal details. Inspected Mac with Wisp and web with Kip at desktop and phone widths. Classic Chrome covered widths from 320 to 1920 pixels. |

## Verification

- Native release suites passed 125 tests with ten ignored. The cloud command passed 76 Node and 14 Rust checks with one ignored.
- Website tests passed 45 checks with two database tests skipped by default. The isolated SpacetimeDB and sync run passed 18 with no skips. Some checks overlap across commands.
- Browser dashboard, account, lesson, Wasm workspace and workspace entry suites passed. Wasm release build, Rust formatting, direct formatting of the changed web Rust sources and diff whitespace checks passed.
- The [BMAD review](PLAN.md#code-review) records four independent review perspectives and fixes. GSD checked the four planned artifacts.

## Release scope

Deploy the gateway before the clients. No table migration is needed. The local portal used a test database and synthetic sessions. A hosted, signed-in Mac and browser session running together remains unverified. Local-only work, previously expired reviews and different local dates can produce different totals. Appearance and the selected guide stay on each device. No production changes were made.

## Self-Check

Passed.
