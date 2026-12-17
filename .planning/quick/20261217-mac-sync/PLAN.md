---
phase: quick
plan: mac-sync
type: execute
must_haves:
  artifacts:
    - path: "src/ui/cloud.rs"
      contains: "cx.emit(ProfileSynced)"
    - path: "src/ui/ambient.rs"
      contains: "refresh_on_show"
    - path: "scripts/smoke.sh"
      contains: "cloud|"
    - path: "src/ui/smoke.rs"
      contains: "cloud::check_refresh"
---
# Mac refresh and production sync

- Repaint the cached workspace when a committed sync changes the profile. If hidden, repaint when visible. Keep empty polls and acknowledgments cheap.
- Exercise the open Achievements view with reduced motion and no input. Remote work must not trigger a celebration.
- Deploy the matching web client and gateway. Check the production Wasm and hosted data using only an isolated account. Compare rank, weekly quests, stars, medals and XP after concurrent offline activity and restart.
