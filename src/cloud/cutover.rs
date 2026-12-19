//! Test-thread-only adapters for the unattended loopback release drill.
use super::{Credential, LoginAttempt, validate_credential};
use crate as app;
use anyhow::{Context, Result, ensure};
use std::{
    cell::{Cell, RefCell},
    io::Write,
    process::{Command, Stdio},
};
use url::Url;

#[path = "cutover_drill.rs"]
mod drill;

const ORIGIN: &str = "http://127.0.0.1:17402";

thread_local! {
    static ACTIVE: Cell<bool> = const { Cell::new(false) };
    static SESSION: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) };
}

pub(super) fn active() -> bool {
    ACTIVE.get()
}

pub(super) fn load(origin: &str) -> Result<Option<Credential>> {
    ensure!(origin == ORIGIN);
    SESSION.with_borrow(|bytes| {
        let Some(bytes) = bytes else { return Ok(None) };
        let record = serde_json::from_slice(bytes)?;
        validate_credential(&record, origin)?;
        Ok(Some(record))
    })
}

pub(super) fn store(origin: &str, bytes: Option<Vec<u8>>) -> Result<()> {
    ensure!(origin == ORIGIN);
    SESSION.set(bytes);
    Ok(())
}

pub(super) fn launch(url: &Url, attempt: &LoginAttempt) -> Result<()> {
    if !active() {
        return open::that_detached(url.as_str()).context("could not open the system browser");
    }
    ensure!(url.origin().ascii_serialization() == ORIGIN && url.path() == "/api/auth/login");
    let mut browser = Command::new("node")
        .args(["scripts/test-cloud-cutover.cjs", "--test-login"])
        .stdin(Stdio::piped())
        .spawn()?;
    let mut input = browser.stdin.take().context("missing browser input")?;
    // The loopback listener must accept the callback before the browser exits.
    let attempt = attempt.clone();
    std::thread::spawn(move || {
        if !browser.wait().is_ok_and(|status| status.success()) {
            attempt.cancel();
        }
    });
    input.write_all(url.as_str().as_bytes())?;
    Ok(())
}

#[test]
#[ignore = "requires the isolated loopback portal in scripts/test-cloud-cutover.cjs"]
fn offline_cutover() -> Result<()> {
    ensure!(std::env::var("HP_ORIGIN")? == ORIGIN);
    ensure!(std::env::var("HP_TEST_ALT_PORT")? == "1");
    ensure!(std::env::var("HP_AUTH_MODE")? == "oidc");
    ACTIVE.set(true);
    let result = drill::run();
    ACTIVE.set(false);
    SESSION.set(None);
    result
}
