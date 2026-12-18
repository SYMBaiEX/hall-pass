# Weekly quest guidance

The companion suggests one useful lesson. An eligible review comes first when it can finish Second look. Otherwise the guide chooses the next unlocked lesson. Show up pauses after a successful study day. Star collector pauses after three distinct successes that day. Completing all three quests ends the prompts until Monday.

Mac and WebAssembly use the same Rust decision logic and panel. The classic dashboard uses the same reward definitions and messages. All three read existing study history. Opening an action writes no reward, and changing companions cannot change eligibility.

## Local checks

- Rust passed 218 tests with 14 ignored. The final Mac navigation change passed a focused rerun of 88 tests with 10 ignored. Strict Clippy passed.
- The Rust and JavaScript scenarios in `src/learning.rs` and `scripts/test-dashboard.cjs` cover same-day repeats, later review, the daily cap, weekly completion, Monday rollover and locked lessons.
- The rebuilt WebAssembly workspace opened Arithmetic as a Model of Change from Show up, Star collector and Study next with Kip selected in an isolated Chrome session.
- The classic browser check opened all three quest links, confirmed the selected guide changed to Luma, recorded a review and verified the shortcut disappeared. The layout passed at 320 px.

No packaged Mac walkthrough or production rollout was performed. BMAD Build Auto stopped at its clean-tree check. The feature used the [acceptance cases and GSD tasks](PLAN.md) directly.
