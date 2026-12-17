# Hall Pass 0.1.19 · Mac build 21

[Published release](https://github.com/SYMBaiEX/hall-pass/releases/tag/v0.1.19) · [Website release notes](https://hallpasslabs.com/releases) · [Plan and review](PLAN.md)

Release commit `7b0bbf6793e61f183b05d56cae1ccd9baacdff12` was tagged and published on December 17, 2026. Apple accepted the Developer ID app and the disk image separately. Gatekeeper accepted both. The app in the DMG and the Sparkle ZIP had identical files and symlinks. Finder showed both labeled icons and the Applications shortcut. The signed test copy launched with an isolated profile and displayed Check for Updates.

The five assets downloaded from the public latest release were byte-identical to the local artifacts. Both checksums and stapled tickets passed. Sparkle checked the public feed using the previous 0.1.18 build 20 bundle and found 0.1.19 build 21 at the versioned ZIP URL. No installed app or personal profile was replaced. The production homepage, desktop and release notes pages displayed 0.1.19, the Wasm matched and the gateway reported hosted sign-in enabled.

| Artifact | SHA-256 |
| --- | --- |
| DMG | `4e2d6118f625daa5af89f0b96810d9d8ccc2332d1578c8422f307e54db80c22d` |
| ZIP | `4874a609b0a3f516e76f3398bc295b19fa1cfd271f06ef8ea31d016db8869899` |

## Verification

- Strict release Clippy passed with all targets, visual tests and warnings denied. No lint exceptions were added. The weekly checkpoint uses a named tuple alias. The portrait exporter swaps the red and blue channels in four-byte pixels.
- Native tests passed 200 with 11 ignored. Website tests passed 45 with two skipped. Eight registry tests, the 919-lesson inventory, the signed package offline checks and public browser tests at three viewport sizes passed. GSD verified all five artifacts.
- The automated `scripts/smoke.sh cloud-reveal` check passed. With reduced motion enabled, it hid the app, applied a synthetic ten-lesson batch through the real SQLite commit path, repeated the batch and polled again. The visible Achievements render showed ten lessons on return with one refresh event, no forced draw and no celebration.
- **Physical unlock remains unverified.** The Mac stayed unlocked during the interactive run. To repeat, run `HALL_PASS_WAIT_FOR_UNLOCK=1 scripts/smoke.sh cloud-reveal` from the checkout, wait for the zero-count message, press Control–Command–Q, wait ten seconds, then unlock normally. Leave the test window visible. The test checks the macOS session flag and the visible frame separately. [Previous signed-in production sync evidence](../20261217-mac-sync/SUMMARY.md) covers the hosted data path.
