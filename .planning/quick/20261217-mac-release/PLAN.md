---
phase: quick
plan: mac-release
type: execute
must_haves:
  artifacts:
    - path: "Cargo.toml"
      contains: "0.1.19"
    - path: "scripts/package.sh"
      contains: "CFBundleVersion</key><string>21"
    - path: "src/ui/cloud.rs"
      contains: "cloud-reveal"
    - path: "tests/achievements.rs"
      contains: "Checkpoint"
    - path: "src/ui/wisp/render/web.rs"
      contains: "as_chunks_mut::<4>"
---
# Mac release 0.1.19

- Verify a reduced-motion Achievements view refreshes after a committed change while hidden, without a forced draw. Record real lock and unlock separately.
- Clear both Clippy findings with no exceptions. Run native release tests and validate the website download information.
- Sign and notarize build 21 and its disk image. Validate the Sparkle feed, publish the tested revision and verify the downloadable assets.

## Code Review

### 2026-12-17

0 decision-needed, 2 patch, 0 defer, 0 rejected.

- [x] [Review][Patch] Require a visible Achievements render after the hidden commit [src/ui/cloud.rs:1120]
- [x] [Review][Patch] Verify the OS lock independently from app visibility in manual mode [src/ui/cloud.rs:1146]

#### Rejected

None.
