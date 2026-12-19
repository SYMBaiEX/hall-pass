//! Local fixtures for the native iOS integrations. No learner accounts.
use super::*;

pub(crate) fn check() -> Result<()> {
    // Use an impossible network destination and a unique test key.
    let origin = format!("https://{}.invalid", now_ms());
    let fixture = Credential {
        version: 1,
        origin: origin.clone(),
        actor: "a".repeat(64),
        name: "Simulator".into(),
        email: "study@example.invalid".into(),
        token: "test-only".into(),
        expires_at: now_ms() + 60_000,
    };
    ensure!(load_credential(&origin)?.is_none());
    save_credential(&origin, &fixture)?;
    let read = load_credential(&origin);
    clear_credential(&origin)?;
    ensure!(read?.is_some_and(|v| v.token == fixture.token));
    ensure!(load_credential(&origin)?.is_none());

    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0))?;
    listener.set_nonblocking(true)?;
    let endpoint = listener.local_addr()?;
    let mut browser = std::net::TcpStream::connect(endpoint)?;
    write!(
        browser,
        "GET /callback?code=practice&state=expected HTTP/1.1\r\nHost: {endpoint}\r\n\r\n"
    )?;
    let start = std::time::Instant::now();
    let code = wait_for_code(
        &listener,
        "expected",
        endpoint.port(),
        || start.elapsed(),
        || {
            ensure!(start.elapsed() < Duration::from_secs(3));
            Ok(())
        },
    )?;
    ensure!(code == "practice");
    ensure!(
        wait_for_code(
            &listener,
            "expected",
            endpoint.port(),
            || LOGIN_TIMEOUT,
            || Ok(())
        )
        .is_err()
    );

    if !offline() && std::env::var("HALL_PASS_TEST_PUBLIC_TLS").as_deref() == Ok("1") {
        let response = agent(false)
            .get(format!("{DEFAULT_ORIGIN}/privacy"))
            .call()?;
        ensure!(
            response.status().is_success(),
            "Public privacy page unavailable"
        );
    }
    Ok(())
}
