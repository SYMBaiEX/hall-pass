//! Interactive Mac drill with the system browser and genuine Keychain.
//! The unattended library test exercises the same scenario in isolation.
#![cfg(all(feature = "desktop", target_os = "macos"))]
use hall_pass as app;

#[path = "../src/cloud/cutover_drill.rs"]
mod drill;

#[test]
#[ignore = "requires scripts/test-cloud-cutover.cjs and interactive macOS sign-in"]
fn offline_cutover() -> anyhow::Result<()> {
    drill::run()
}
