# Learning screen review

19 December 2026 · Reviewed rendered Mac, browser, iPhone and iPad interfaces with synthetic learners and anonymous public pages. Default remains graphite. Evergreen remains a deliberately selected theme with its own color and typography. Device interaction evidence comes from automation and simulators. Physical touch, screen reader use, classroom comprehension and live Cloud interoperability remain outside these checks.

## CD-01 · P1 · Home and study bar

**Closed.** Before, the weekly card and footer repeated empty reward counts and introduced a league before a learner had started. Home now leads with Start learning and a clear weekly goal. Returning learners see Continue and earned progress.

- Mac owner. At 480 × 440 and 1030 × 640, eight hit-tested actions reached the expected study plan, profile, goal and awards destinations. An unsuccessful submission marks a weekly study day without earning a star or streak. With rewards off, Review and practice remains available.
- Browser owner. Three dashboard tests passed at 390 and 1400 px, including theme persistence and first lesson navigation. At 1400 px, a separate learner journey changed the goal from three to five days and verified persistence after reload. Checking an incorrect answer and choosing Retry later preserved the draft with zero study days, stars and streak. Checking the correct answer and explicitly submitting earned 10 XP, one daily star and one study day. Continue opened the next lesson after reload. Turning rewards off persisted, removed the reward panel and reward footer, and retained ordinary lesson completion. Profile continued to report the earned progress. Browser Home and Settings accurately describe successful submission as the event that marks a study day.
- iOS owner. Final iPhone and iPad theme suites passed (56.993 s and 44.543 s). The first Home keeps Start and Plan visible, and Set goal is reachable. Returning iPad Home shows lesson 2 of 19, 10 XP, one of five study days, one of three stars and a one-day streak. Native Home and profile describe submitted attempts accurately. Opting into Evergreen and back to Default preserves the learner's lesson and chosen preferences.

Evidence: [Browser before](evidence/home/browser-before.png), [first Home](evidence/home/browser-first.png), [goal settings](evidence/home/browser-goal.png), [retry](evidence/home/browser-retry.png), [returning Home](evidence/home/browser-return.png), [rewards off](evidence/home/browser-rewards-off.png), [Mac first](evidence/home/mac-first.png), [Mac compact](evidence/home/mac-compact.png), [iPhone first](evidence/home/iphone-first.png), [iPad returning](evidence/home/ipad-return.png).

## CD-02 · P1 · iPhone lesson editor

**Closed.** Before, the keyboard and action bar clipped the Submit explanation at 402 × 874 points. The complete two-line notice now sits directly above Run, Submit and Reset in both initial and retry states, with the editor and software keyboard visible. The focused test failed before at 26/30 pt and passed after with at least 39 pt in each state. The integrated portrait suite passed both tests in 60.889 s. Corrected input survives resume. Run provides feedback, Submit records practice, and the completion receipt names the next action and displays the earned 30 XP and one daily star.

Evidence: [Retry before](evidence/home/iphone-retry-before.png), [retry after](evidence/home/iphone-retry.png).

## CD-03 · P2 · Browser learning paths

**Closed for the assembled page.** The previous introduction referred to Marketplace, while the dashboard uses Explore. The revised introduction names View in Hall Pass, the visible action in the path card. At 320 and 1400 px, a keyboard search for “AI storm” returned one matching path and opened the AI curriculum with the expected destination. The anonymous sign-in transition retains the exact return destination.

Evidence: [Explore destination](evidence/home/explore.png).

## CD-04 · P3 · iPhone Home metadata

**Closed.** Returning Evergreen Home at 402 pt previously truncated the lesson ordinal in the General Education card. The final matching capture displays the path and “LESSON 2 OF 19” on separate lines, with the title, Continue learning, completion and warm-up visible. The Default graphite first Home preserves the original compact card layout. The final theme suite passed.

Evidence: [Before](evidence/home/iphone-before.png), [Default first Home](evidence/home/iphone-first.png), [Evergreen returning Home](evidence/home/iphone-return.png).

## CD-05 · P2 · Browser downloads

**Closed for the staged design.** The downloads page provides a Mac, Windows, Linux and Intel Mac platform choice. Windows and Linux previews identify their unsigned status, supported architecture and local work storage. A persistent link to browser study with a Cloud account and a free lesson appears above the platform selector. At 320 and 1400 px, Chrome checks passed for the platform choices, keyboard and click access, exact download destinations and free lesson destination. The website suite reported 94 passed, 9 skipped and zero failures. Actual published package availability and checksums require release verification.

Evidence: [Phone](evidence/downloads/phone.png), [Desktop](evidence/downloads/desktop.png).
