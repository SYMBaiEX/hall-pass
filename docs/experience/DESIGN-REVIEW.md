# Learning screen review

19 December 2026 · Reviewed rendered Mac, browser, iPhone and iPad interfaces with synthetic learners and anonymous public pages. Default remains graphite. Evergreen remains a deliberately selected theme with its own color and typography. Device interaction evidence comes from automation and simulators. Physical touch, screen reader use, classroom comprehension and live Cloud interoperability remain outside these checks.

## CD-01 · P1 · Home and study bar

**Closed.** Before, the weekly card and footer repeated empty reward counts and introduced a league before a learner had started. Home now leads with Start learning and a clear weekly goal. Returning learners see Continue and earned progress.

- Mac owner. At 480 × 440 and 1030 × 640, eight hit-tested actions reached the expected study plan, profile, goal and awards destinations. An unsuccessful submission marks a weekly study day without earning a star or streak. With rewards off, Review and practice remains available.
- Browser owner. Three dashboard tests passed at 390 and 1400 px, including theme persistence and first lesson navigation. At 1400 px, a separate learner journey changed the goal from three to five days and verified persistence after reload. Checking an incorrect answer and choosing Retry later preserved the draft with zero study days, stars and streak. Checking the correct answer and explicitly submitting earned 10 XP, one daily star and one study day. Continue opened the next lesson after reload. Turning rewards off persisted, removed the reward panel and reward footer, and retained ordinary lesson completion. Profile continued to report the earned progress. Browser Home and Settings accurately describe successful submission as the event that marks a study day.
- iOS owner. The iPhone and iPad theme suites passed, including the rerun on build 2. The first Home keeps Start and Plan visible, and Set goal is reachable. Returning iPad Home shows lesson 2 of 19, 10 XP, one of five study days, one of three stars and a one-day streak. Native Home and profile describe submitted attempts accurately. Opting into Evergreen and back to Default preserves the learner's lesson and chosen preferences.

[Browser before](evidence/home/browser-before.png), [first Home](evidence/home/browser-first.png), [goal settings](evidence/home/browser-goal.png), [retry](evidence/home/browser-retry.png), [returning Home](evidence/home/browser-return.png), [rewards off](evidence/home/browser-rewards-off.png), [Mac first](evidence/home/mac-first.png), [Mac compact](evidence/home/mac-compact.png), [iPhone first](evidence/home/iphone-first.png), [iPad returning](evidence/home/ipad-return.png).

## CD-02 · P1 · iPhone lesson editor

**Closed.** Before, the keyboard and action bar clipped the Submit explanation at 402 × 874 points. The complete two-line notice now sits directly above Run, Submit and Reset in both initial and retry states, with the editor and software keyboard visible. The focused test failed before at 26/30 pt and passed after with at least 39 pt in each state. The integrated portrait suite passed both tests in 60.889 s. Corrected input survives resume. Run provides feedback, Submit records practice, and the completion receipt names the next action and displays the earned 30 XP and one daily star.

[Retry before](evidence/home/iphone-retry-before.png), [retry after](evidence/home/iphone-retry.png).

## CD-03 · P2 · Browser learning paths

**Closed.** The previous introduction referred to Marketplace, while the dashboard uses Explore. The revised introduction names View in Hall Pass, the visible action in the path card. At 320 and 1400 px, a keyboard search for “AI storm” returned one matching path and opened the AI curriculum with the expected destination. The anonymous sign-in transition retains the exact return destination.

[Explore destination](evidence/home/explore.png).

## CD-04 · P3 · iPhone Home metadata

**Closed.** Returning Evergreen Home at 402 pt previously truncated the lesson ordinal in the General Education card. The final matching capture displays the path and “LESSON 2 OF 19” on separate lines, with the title, Continue learning, completion and warm-up visible. The Default graphite first Home preserves the original compact card layout. The final theme suite passed.

[Before](evidence/home/iphone-before.png), [Default first Home](evidence/home/iphone-first.png), [Evergreen returning Home](evidence/home/iphone-return.png).

## CD-05 · P2 · Browser downloads

**Closed.** The downloads page provides a Mac, Windows, Linux and Intel Mac platform choice. Windows and Linux previews identify their unsigned status, supported architecture and local work storage. A persistent link to browser study with a Cloud account and a free lesson appears above the platform selector. At 320 and 1400 px, Chrome checks passed for the platform choices, keyboard and click access, exact download destinations and free lesson destination. The final install instructions name the nine included paths as available offline, with reconnection needed for newer paths. SHA-256 links and the Linux command remain legible without horizontal overflow at 320 px. The updated website suite passed 95 tests with nine skipped. The FAQ and both preview guides explain the difference between an initial offline install and a newer catalog version that needs a connection. The [public release](https://github.com/SYMBaiEX/hall-pass/releases/tag/v0.1.31) passed all eleven anonymous download checks. On the live guide, isolated Chrome tests with simulated device information confirmed Windows and Linux defaults, mobile and ChromeOS fallback, Skip to content, refresh, explicit links and Back.

[Phone](evidence/downloads/phone.png), [Desktop](evidence/downloads/desktop.png).

## CD-06 · P3 · Platform-neutral download action

**Closed.** The homepage and the free desktop pricing card previously favored Mac in their main action. Both now offer “Choose your desktop download,” leading to the operating-system selector, with supported architectures and preview status visible. The mobile pricing button wraps to two lines without clipping. At 320 and 1400 px, the browser tests confirmed both entry points and kept the Cloud action independent. On the live site, both 320 and 1366 px showed **View Cloud plan** linking to billing and a separate free desktop download. The comparison table restored all rows after toggling **Differences only** at five widths.

[Homepage download section](evidence/downloads/home.png), [Local pricing cards](evidence/downloads/pricing.png), [Live pricing cards](evidence/downloads/pricing-live.png).

## Guide interaction verification

**Simulator evidence accepted.** The original recording showed the Guide panel open, disappear and reappear after one Wisp tap on the tank exercise. On the subsequent iPhone 17 Pro simulator run with revision 84f1ec9, analysis of 436 recording frames found one panel opening and continuous visibility throughout the remaining 317 frames. The composer was untouched, and the software keyboard was absent in all 15 XCTest checks. A [repeat on 0.1.31 build 2](evidence/ios/evidence.md) found the Guide visible continuously for 306 recorded frames. Physical-device recurrence and VoiceOver still require separate testing.

[Before](evidence/ios/guide-flutter.png), [After](evidence/ios/guide-after.png).

## CD-07 · P2 · Pricing architecture caption contrast

**Closed.** The desktop plan lists Apple silicon, Windows x64 and Linux x86_64 in 15 px text. At some widths, the pale moon behind that caption made the supported architectures difficult to read. A desktop-card-only gradient now darkens the lower portion of the artwork. The upper moon, both CTA treatments and the Cloud card retain their appearance.

The browser measurement sampled the composited background behind the caption by temporarily hiding only its text and calculating the contrast of its #ddd foreground across the actual text-line bounds. At 320, 390, 768, 1180 and 1440 px, the minimum measured ratios improved from 1.46, 1.91, 1.39, 1.87 and 1.83 to 5.91, 6.91, 5.73, 6.79 and 6.71 respectively. Each exceeds 4.5:1 across the measured caption region. The Cloud captions retained their original measured contrast of at least 5.51:1. No horizontal overflow was detected at these widths. The paired captures confirm improved legibility without losing the price or platform-neutral download action. These measurements cover the caption and its background.

[Caption before](evidence/downloads/caption-before.png), [Caption after](evidence/downloads/caption-after.png).

## CD-08 · P2 · Keyboard recovery after an empty search

**Closed in source.** At 390 × 844, clearing a search could send a learner from Learning paths to Courses. The application dispatched the action on key down. GPUI also issued a click on release, by which time the layout had changed. Clickable controls now have a single activation path. The focus outline paints its inner surface last so transparent links keep readable text in the selected theme.

The [browser test](../../scripts/test-dashboard-theme.cjs) presses Tab twice from a no-match search, holds Enter or Space, releases it and checks both the route and the rendered result. Separate browser checks at 390 and 1400 pixels covered held Space, Ctrl+Enter and moving focus before release. On Mac, the [navigation smoke](../../src/ui/smoke/flow.rs) clicks the rendered Clear filters and Clear search controls. Both restore the unfiltered list on the same page.

[Empty search](evidence/study-controls/paths-empty.png) · [Unexpected page change](evidence/study-controls/paths-before.png) · [Low contrast after the first fix](evidence/study-controls/focus-before.png) · [Final focus and restored results](evidence/study-controls/paths-after.png)

## CD-09 · P2 · Writing review on short screens

**Closed in source.** Writing review now separates criteria marked Met, marked Revise and still unreviewed. It says when editing resets those marks. A failed save or structure check takes priority over the hint. At 480 × 440 the initial change pushed the actions under the study bar. The first correction clipped the instruction. The final review at 480 × 440, 840 × 540 and 1320 × 890 confirmed the instruction, Edit draft and Submit were readable and the draft survived a return trip.

In a synthetic browser exercise, marking every item Met left the work unsubmitted. Recording the self-review preserved the draft and produced a single self-review receipt. The learner still judges their own work. A structure check does not grade the reasoning.

[Original](evidence/study-controls/review-before.png) · [Unreviewed](evidence/study-controls/review-after.png) · [One item to revise](evidence/study-controls/review-revise.png)

## CD-10 · P2 · Playlist controls and track status

**Closed in source.** The playlist now keeps its count outside the scrolling rows and sizes itself to the enclosing player. On short panels each title and artist share a line. The [Mac smoke](../../src/ui/smoke/player.rs) clicks the third visible track at each size, checks the selected track ID and verifies the count is above the study bar. It also scrolls to and selects the sixth track at 480 × 440. Screenshot review covered Default and Blue at all three sizes.

The studio shows Now playing or Paused only for the matching track and provider. The fixtures cover idle, error, a different track and another provider. These checks use a simulated player and never control a learner’s music.

[Clipped list](evidence/study-controls/list-before.png) · [Revised list](evidence/study-controls/list-after.png) · [End of list](evidence/study-controls/list-end.png) · [Paused track](evidence/study-controls/studio-paused.png)

## CD-11 · Return to a missed lesson

Home offers **Retry lesson** when the current lesson has an unresolved attempt. A check of 901 in the arithmetic lesson restored that answer on the next visit. Correcting it to 900 earned credit once. The following visit offered **Continue learning**. The Mac smoke journey clicked the rendered action at 1320 and 480 pixels. Chrome also checked the stored draft, goal and stars on reload.

[Mac compact Home](evidence/recovery/mac-retry.png) · [Browser after a missed check](evidence/recovery/browser-retry.png)

## CD-12 · Read an award on a phone

The transient study bar shows a medal, a short message and earned XP. The receipt keeps the full award names and reasons. On the iPhone 17 Pro simulator, the Python result wrapped the Code artisan reason onto a second line. The controls remained separate from Music and Wisp.

[Previous result](evidence/ios/19-iphone17pro-submitted-result.png) · [Readable receipt](evidence/recovery/phone-receipt.png)

## CD-13 · Switch subjects without losing a draft

Work in AI leaves the first General Education action at **Start learning**. The standard reader can resume a compatible saved draft in a selected subject. Successfully opening another lesson takes priority, while a failed load keeps the previous selection. The Chrome test covered this round trip, a locked lesson and an older revision, using a synthetic learner.

[Fresh subject after switching](evidence/recovery/browser-new-subject.png)

## CD-14 · A picture that responds to the answer

A learner who just closed a flower with 24 circles now has only 12. Reusing 15 degrees draws half a flower. Changing to 30 closes it, and the equation explains why. On a phone, moving the refill before the pump changes the water level. The learner can move between topics, revisit the original question or start over without recording progress.

[Mac half turn](evidence/practice/half-turn.jpg) · [Mac full turn](evidence/practice/full-turn.jpg) · [iPhone refill](evidence/practice/refill.jpg) · [Public drawing lesson](evidence/practice/public-flower.png)

## CD-15 · Room to change an answer

A first choice gets a hint about what to look for. A revised choice gets an explanation and an explicit way to record it. The learner keeps the same answer controls in place. A draft can survive a reload without counting as a submission. The phone screenshots show the standard reader at 390 pixels.

[First choice](evidence/practice/first-choice.png) · [Revised choice](evidence/practice/revised-choice.png)

## CD-16 · What did I just learn?

After a correct submission, try the same situation with a single change. The extra minute of pumping takes another 45 litres out of the tank. The practice result stays at one lesson and one award. Returning Home shows the previous lesson under Practiced and a direction for the next one.

[An extra minute](evidence/practice/recorded.png) · [Home after reloading](evidence/practice/practiced.jpg)

## CD-17 · Try a subject before choosing a course

The previous directory asked a visitor to search or choose from nine paths. The new first screen offers a question with a working illustration. An early phone layout put the choices below the fold. At 320 × 844, all three answers now fit, and changing the question keeps the selected subject clear of the sticky navigation. The forecast drawing labels the prediction and the actual weather.

[Previous directory](evidence/discovery/previous.png) · [First question](evidence/discovery/question.png) · [Small phone](evidence/discovery/refill.png) · [Forecast](evidence/discovery/weather.png) · [Desktop](evidence/discovery/desktop.png)

## CD-18 · Keep the free route visible

After the weather question, the learner can open Artificial Intelligence and choose between the free desktop app and Cloud. The download page names Machine Learning Foundations. Switching operating systems or reloading keeps that guidance. The link does not install a course automatically. A teacher can share a clean starting question even after answering it. If the browser declines to copy the link, it selects the address for manual copying.

[The two study options](evidence/discovery/choice.png) · [The first course on the download page](evidence/discovery/download.png)
