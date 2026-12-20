//! Blocking Apple client transport for the hosted Hall Pass portal.
//!
//! Credentials stay in the system Keychain, scoped to the exact configured
//! origin. Network calls are blocking, small, JSON-only, and never follow
//! redirects. Other targets fail closed.

#[cfg(target_os = "ios")]
#[path = "ios_auth.rs"]
mod ios_auth;

use anyhow::Result;
use serde_json::Value;

#[cfg(any(target_os = "macos", target_os = "ios"))]
use anyhow::{Context, bail, ensure};
#[cfg(any(target_os = "macos", target_os = "ios"))]
use base64::{Engine as _, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::{Deserialize, Serialize};
#[cfg(any(target_os = "macos", target_os = "ios"))]
use serde_json::json;
#[cfg(any(target_os = "macos", target_os = "ios"))]
use sha2::{Digest, Sha256};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
#[cfg(any(target_os = "macos", target_os = "ios"))]
use std::{
    collections::HashSet,
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    sync::Mutex,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
#[cfg(any(target_os = "macos", target_os = "ios"))]
use url::{Host, Url};

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Provider {
    Google,
    Github,
    Email,
    Oidc,
    #[default]
    Unknown,
}

impl Provider {
    pub fn label(self) -> &'static str {
        match self {
            Self::Google => "Google",
            Self::Github => "GitHub",
            Self::Email => "Email and password",
            Self::Oidc => "SpacetimeAuth",
            Self::Unknown => "Original sign-in method",
        }
    }
}

/// Automatic retry policy for an intact sync batch. No edits are settled on these replies.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SyncHold {
    RetryAfter(u64),
    UpdateRequired,
    SubscriptionRequired,
}

impl std::fmt::Display for SyncHold {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::RetryAfter(seconds) => write!(f, "Sync paused for {seconds} seconds."),
            Self::SubscriptionRequired => f.write_str("Sync paused. Check your Cloud plan, then choose Sync now. Your changes stay on this device."),
            Self::UpdateRequired => {
                f.write_str("Update Hall Pass and retry sync. Your changes are saved on this device.")
            }
        }
    }
}
impl std::error::Error for SyncHold {}

/// A typed signal lets the UI pause retries without inspecting network error text.
#[derive(Debug)]
pub struct SignInRequired;

impl std::fmt::Display for SignInRequired {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(
            "Sign in again with the same account. Your local progress stays on this device.",
        )
    }
}
impl std::error::Error for SignInRequired {}

/// Cancellation and credential installation compete to finish the same attempt.
/// A late browser callback cannot replace an account after cancellation.
#[derive(Clone, Debug, Default)]
pub struct LoginAttempt(Arc<AtomicBool>);

impl LoginAttempt {
    pub fn same_attempt(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }

    pub fn cancel(&self) -> bool {
        self.claim()
    }

    fn claim(&self) -> bool {
        !self.0.swap(true, Ordering::AcqRel)
    }

    #[cfg(any(target_os = "macos", target_os = "ios"))]
    fn ensure_pending(&self) -> Result<()> {
        ensure!(!self.0.load(Ordering::Acquire), "Sign-in cancelled.");
        Ok(())
    }
}

#[derive(Clone, Debug)]
pub struct Account {
    pub provider: Provider,
    pub actor: String,
    pub name: String,
    pub email: String,
    pub expires_at: u64,
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
const UNSUPPORTED_PLATFORM: &str = "Hall Pass Cloud is only available on macOS and iOS.";

#[cfg(any(target_os = "macos", target_os = "ios"))]
const DEFAULT_ORIGIN: &str = "https://hallpasslabs.com";
#[cfg(any(target_os = "macos", target_os = "ios"))]
const OFFLINE_ERROR: &str = "Offline mode is on. Hall Pass Cloud did not use the network.";
#[cfg(any(target_os = "macos", target_os = "ios"))]
const SERVICE: &str = "Hall Pass · Cloud";
#[cfg(any(target_os = "macos", target_os = "ios"))]
const NOT_FOUND: i32 = -25300; // errSecItemNotFound
#[cfg(any(target_os = "macos", target_os = "ios"))]
// Allow the shared browser flow to complete email verification and sign in again.
const LOGIN_TIMEOUT: Duration = Duration::from_secs(15 * 60);
#[cfg(any(target_os = "macos", target_os = "ios"))]
const REQUEST_LIMIT: usize = 256 * 1024;
#[cfg(any(target_os = "macos", target_os = "ios"))]
const REPLY_LIMIT: u64 = 1024 * 1024;
#[cfg(any(target_os = "macos", target_os = "ios"))]
const OP_VALUE_LIMIT: usize = 96 * 1024;
#[cfg(any(target_os = "macos", target_os = "ios"))]
const MAX_HEAD: u64 = 8192;
#[cfg(any(target_os = "macos", target_os = "ios"))]
static KEYCHAIN: Mutex<()> = Mutex::new(());

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Credential {
    version: u8,
    origin: String,
    token: String,
    actor: String,
    name: String,
    email: String,
    expires_at: u64,
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
impl Credential {
    fn account(&self) -> Account {
        Account {
            actor: self.actor.clone(),
            name: self.name.clone(),
            email: self.email.clone(),
            // Provider hints live outside the Keychain and refresh on each sync.
            provider: Provider::Unknown,
            expires_at: self.expires_at,
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExchangeReply {
    token: String,
    actor: String,
    name: String,
    email: String,
    provider: Provider,
    #[serde(rename = "expiresAt")]
    expires_at: u64,
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn offline() -> bool {
    std::env::var("HALL_PASS_OFFLINE").is_ok_and(|value| value == "1")
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis().min(u128::from(u64::MAX)) as u64)
        .unwrap_or(0)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn root_only(raw: &str) -> bool {
    let Some((scheme, rest)) = raw.split_once("://") else {
        return false;
    };
    if scheme.is_empty() || rest.is_empty() {
        return false;
    }
    match rest.find(['/', '?', '#', '\\']) {
        None => true,
        Some(index) => &rest[index..] == "/",
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn validate_origin(raw: &str) -> Result<String> {
    ensure!(
        !raw.is_empty() && raw.len() <= 200 && raw.bytes().all(|b| (0x21..=0x7e).contains(&b)),
        "invalid HP_ORIGIN"
    );
    ensure!(root_only(raw), "HP_ORIGIN must be an origin only");
    let url = Url::parse(raw).context("invalid HP_ORIGIN")?;
    ensure!(
        url.username().is_empty() && url.password().is_none(),
        "HP_ORIGIN must not contain credentials"
    );
    ensure!(
        matches!(url.path(), "" | "/") && url.query().is_none() && url.fragment().is_none(),
        "HP_ORIGIN must be an origin only"
    );
    let host = url.host().context("HP_ORIGIN needs a host")?;
    let loopback = match &host {
        Host::Ipv4(ip) => ip.is_loopback(),
        Host::Ipv6(ip) => ip.is_loopback(),
        Host::Domain(_) => false,
    };
    match url.scheme() {
        "https" => {}
        "http" => ensure!(loopback, "plain HTTP is only allowed on a loopback origin"),
        _ => bail!("HP_ORIGIN must use HTTPS, or HTTP only on loopback"),
    }
    let mut normalized = format!("{}://{}", url.scheme(), host);
    if let Some(port) = url.port() {
        normalized = format!("{normalized}:{port}");
    }
    Ok(normalized)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn origin() -> Result<String> {
    #[cfg(target_os = "ios")]
    return validate_origin(DEFAULT_ORIGIN);
    #[cfg(target_os = "macos")]
    validate_origin(&std::env::var("HP_ORIGIN").unwrap_or_else(|_| DEFAULT_ORIGIN.to_owned()))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn valid_actor(actor: &str) -> bool {
    actor.len() == 64
        && actor
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn valid_secret(token: &str) -> bool {
    !token.is_empty() && token.len() <= 4096 && token.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn clean_text(value: &str, max: usize) -> bool {
    value.len() <= max && value.chars().all(|c| !c.is_control())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn validate_account(actor: &str, name: &str, email: &str) -> Result<()> {
    ensure!(valid_actor(actor), "portal returned an invalid actor");
    ensure!(clean_text(name, 200), "portal returned an invalid name");
    ensure!(clean_text(email, 320), "portal returned an invalid email");
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn make_credential(origin: &str, token: String, account: &Account) -> Result<Credential> {
    validate_account(&account.actor, &account.name, &account.email)?;
    ensure!(valid_secret(&token), "portal returned an invalid token");
    ensure!(
        account.expires_at > now_ms(),
        "portal returned an expired sign-in"
    );
    Ok(Credential {
        version: 1,
        origin: origin.to_owned(),
        token,
        actor: account.actor.clone(),
        name: account.name.clone(),
        email: account.email.clone(),
        expires_at: account.expires_at,
    })
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn validate_credential(credential: &Credential, origin: &str) -> Result<()> {
    ensure!(
        credential.version == 1 && credential.origin == origin,
        "stored cloud sign-in is for another origin"
    );
    validate_account(&credential.actor, &credential.name, &credential.email)?;
    ensure!(
        valid_secret(&credential.token),
        "stored cloud token is invalid"
    );
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn key_options(origin: &str) -> security_framework::passwords::PasswordOptions {
    use security_framework::passwords::PasswordOptions;
    let digest = format!("{:x}", Sha256::digest(origin.as_bytes()));
    let account = format!("cloud-{}", &digest[..32]);
    let mut options = PasswordOptions::new_generic_password(SERVICE, &account);
    options.set_access_synchronized(Some(false));
    options
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn load_credential(origin: &str) -> Result<Option<Credential>> {
    #[cfg(all(test, target_os = "macos"))]
    if cutover::active() {
        return cutover::load(origin);
    }
    use security_framework::passwords::generic_password;
    let _lock = KEYCHAIN
        .lock()
        .map_err(|_| anyhow::anyhow!("Keychain access is unavailable"))?;
    decode_keychain_result(origin, generic_password(key_options(origin)))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn decode_keychain_result(
    origin: &str,
    result: security_framework::base::Result<Vec<u8>>,
) -> Result<Option<Credential>> {
    match result {
        Ok(bytes) => {
            let credential: Credential = serde_json::from_slice(&bytes)
                .map_err(|_| anyhow::anyhow!("stored cloud sign-in is invalid"))?;
            validate_credential(&credential, origin)?;
            Ok(Some(credential))
        }
        Err(e) if e.code() == NOT_FOUND => Ok(None),
        Err(e) => Err(anyhow::anyhow!(
            "could not read Hall Pass Cloud from Keychain (OSStatus {})",
            e.code()
        )),
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn save_credential(origin: &str, credential: &Credential) -> Result<()> {
    use security_framework::passwords::set_generic_password_options;
    validate_credential(credential, origin)?;
    let bytes = serde_json::to_vec(credential).context("could not encode cloud sign-in")?;
    #[cfg(all(test, target_os = "macos"))]
    if cutover::active() {
        return cutover::store(origin, Some(bytes));
    }
    let _lock = KEYCHAIN
        .lock()
        .map_err(|_| anyhow::anyhow!("Keychain access is unavailable"))?;
    let options = key_options(origin);
    #[cfg(target_os = "ios")]
    let options = {
        use security_framework::access_control::{ProtectionMode, SecAccessControl};
        let mut options = options;
        let access = SecAccessControl::create_with_protection(
            Some(ProtectionMode::AccessibleWhenUnlockedThisDeviceOnly),
            0,
        )
        .context("could not configure Keychain protection")?;
        options.set_access_control(access);
        options
    };
    set_generic_password_options(&bytes, options).map_err(|e| {
        anyhow::anyhow!(
            "could not save Hall Pass Cloud in Keychain (OSStatus {})",
            e.code()
        )
    })
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn clear_credential(origin: &str) -> Result<()> {
    #[cfg(all(test, target_os = "macos"))]
    if cutover::active() {
        return cutover::store(origin, None);
    }
    use security_framework::passwords::delete_generic_password_options;
    let _lock = KEYCHAIN
        .lock()
        .map_err(|_| anyhow::anyhow!("Keychain access is unavailable"))?;
    match delete_generic_password_options(key_options(origin)) {
        Ok(()) => Ok(()),
        Err(e) if e.code() == NOT_FOUND => Ok(()),
        Err(e) => Err(anyhow::anyhow!(
            "could not clear Hall Pass Cloud from Keychain (OSStatus {})",
            e.code()
        )),
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn expired(expires_at: u64, now: u64) -> bool {
    expires_at <= now
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn credential_for_network() -> Result<(String, Credential)> {
    ensure!(!offline(), OFFLINE_ERROR);
    let origin = origin()?;
    let credential = load_credential(&origin)?.ok_or(SignInRequired)?;
    if expired(credential.expires_at, now_ms()) {
        let _ = clear_credential(&origin);
        return Err(SignInRequired.into());
    }
    Ok((origin, credential))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn validate_api_path(path: &str) -> Result<()> {
    ensure!(
        path.starts_with("/api/")
            && path.len() <= 180
            && !path.contains("//")
            && !path.contains(['?', '#', '\\', '%'])
            && path.bytes().all(|b| (0x21..=0x7e).contains(&b))
            && path.split('/').all(|part| part != "." && part != ".."),
        "invalid portal API path"
    );
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn endpoint(origin: &str, path: &str) -> Result<String> {
    validate_api_path(path)?;
    let joined = format!("{origin}{path}");
    let parsed = Url::parse(&joined).context("invalid portal endpoint")?;
    ensure!(
        parsed.as_str() == joined.as_str()
            && parsed.username().is_empty()
            && parsed.password().is_none()
            && parsed.query().is_none()
            && parsed.fragment().is_none(),
        "portal endpoint failed strict validation"
    );
    let origin_url = Url::parse(origin).context("invalid portal origin")?;
    ensure!(
        parsed.scheme() == origin_url.scheme()
            && parsed.host_str() == origin_url.host_str()
            && parsed.port() == origin_url.port(),
        "portal endpoint origin mismatch"
    );
    Ok(joined)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn loopback_origin(origin: &str) -> bool {
    Url::parse(origin).ok().is_some_and(|url| match url.host() {
        Some(Host::Ipv4(ip)) => ip.is_loopback(),
        Some(Host::Ipv6(ip)) => ip.is_loopback(),
        _ => false,
    })
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn agent(direct: bool) -> ureq::Agent {
    let builder = crate::http_config()
        .timeout_global(Some(Duration::from_secs(12)))
        .max_redirects(0)
        .http_status_as_error(false)
        .max_response_header_size(16 * 1024)
        .user_agent(if cfg!(target_os = "ios") {
            "hall-pass-ios"
        } else {
            "hall-pass-desktop"
        });
    let builder = if direct { builder.proxy(None) } else { builder };
    ureq::Agent::new_with_config(builder.build())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn send_json(origin: &str, path: &str, body: &Value, bearer: Option<&str>) -> Result<Vec<u8>> {
    ensure!(!offline(), OFFLINE_ERROR);
    ensure!(body.is_object(), "portal writes require a JSON object");
    if let Some(token) = bearer {
        ensure!(valid_secret(token), "invalid stored cloud token");
    }
    let encoded = serde_json::to_string(body).context("could not encode portal request")?;
    ensure!(
        encoded.len() <= REQUEST_LIMIT,
        "portal request is too large"
    );
    let url = endpoint(origin, path)?;
    let direct = loopback_origin(origin);
    let mut request = agent(direct)
        .post(url)
        .content_type("application/json")
        .header("Accept", "application/json")
        .header("Cache-Control", "no-store");
    if let Some(token) = bearer {
        request = request.header("Authorization", format!("Bearer {token}"));
    }
    let mut response = request.send(encoded).context("portal request failed")?;
    if response.status().as_u16() == 401 && bearer.is_some() {
        return Err(SignInRequired.into());
    }
    if path == "/api/sync" {
        match response.status().as_u16() {
            402 => return Err(SyncHold::SubscriptionRequired.into()),
            400 | 413 => return Err(SyncHold::UpdateRequired.into()),
            429 | 503 => {
                // Our gateway emits Retry-After in seconds. Reject malformed or
                // unbounded values so a bad clock/header cannot disable sync.
                if let Some(seconds) = response
                    .headers()
                    .get("retry-after")
                    .and_then(|header| header.to_str().ok())
                    .filter(|value| value.bytes().all(|b| b.is_ascii_digit()))
                    .and_then(|value| value.parse::<u64>().ok())
                    .filter(|seconds| (1..=3600).contains(seconds))
                {
                    return Err(SyncHold::RetryAfter(seconds).into());
                }
            }
            _ => {}
        }
    }
    if response.status().as_u16() == 409 && path == "/api/auth/exchange" {
        bail!("That account does not match. Try again with your original sign-in method.");
    }
    ensure!(
        response.status().is_success(),
        "portal HTTP {}",
        response.status().as_u16()
    );
    response
        .body_mut()
        .with_config()
        .limit(REPLY_LIMIT)
        .read_to_vec()
        .context("could not read portal response")
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn parse_json(bytes: &[u8]) -> Result<Value> {
    if bytes.is_empty() {
        return Ok(Value::Null);
    }
    serde_json::from_slice(bytes).context("portal returned invalid JSON")
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn authenticated_post(path: &str, body: &Value) -> Result<Value> {
    let (origin, credential) = credential_for_network()?;
    parse_json(&send_json(&origin, path, body, Some(&credential.token))?)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn revoke_token(origin: &str, token: &str) -> Result<()> {
    send_json(origin, "/api/auth/sign-out", &json!({}), Some(token)).map(|_| ())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn random_token() -> Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)
        .map_err(|_| anyhow::anyhow!("could not create sign-in randomness"))?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn callback_code(target: &str, expected_state: &str) -> Option<String> {
    if target.len() > 4096 || !target.starts_with("/callback?") {
        return None;
    }
    let query = target.strip_prefix("/callback?")?;
    let mut state_seen = false;
    let mut error_seen = false;
    let mut code: Option<String> = None;
    for (key, value) in url::form_urlencoded::parse(query.as_bytes()) {
        match key.as_ref() {
            "state" => {
                if state_seen || !constant_time_eq(value.as_bytes(), expected_state.as_bytes()) {
                    return None;
                }
                state_seen = true;
            }
            "code" => {
                if code.is_some()
                    || value.is_empty()
                    || value.len() > 2048
                    || !value.bytes().all(|b| (0x21..=0x7e).contains(&b))
                {
                    return None;
                }
                code = Some(value.into_owned());
            }
            "error" => error_seen = true,
            _ => {}
        }
    }
    if state_seen && !error_seen {
        code
    } else {
        None
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn host_matches<'a>(lines: impl Iterator<Item = &'a str>, port: u16) -> bool {
    let expected = format!("127.0.0.1:{port}");
    let mut found = false;
    for line in lines {
        if line.is_empty() {
            break;
        }
        let Some((name, value)) = line.split_once(':') else {
            return false;
        };
        if name.trim().eq_ignore_ascii_case("host") {
            if found || value.trim() != expected {
                return false;
            }
            found = true;
        }
    }
    found
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn callback_code_from_head(head: &str, state: &str, port: u16) -> Option<String> {
    let mut lines = head.lines();
    let first = lines.next()?;
    let mut parts = first.split_whitespace();
    if parts.next()? != "GET" {
        return None;
    }
    let target = parts.next()?;
    if parts.next()? != "HTTP/1.1" || parts.next().is_some() {
        return None;
    }
    if !host_matches(lines, port) {
        return None;
    }
    callback_code(target, state)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn read_head(conn: &TcpStream) -> Option<String> {
    let mut reader = BufReader::new(conn.take(MAX_HEAD));
    let mut head = String::new();
    for _ in 0..64 {
        let mut line = String::new();
        let read = reader.read_line(&mut line).ok()?;
        if read == 0 {
            return None;
        }
        head.push_str(&line);
        if line == "\r\n" || line == "\n" {
            return Some(head);
        }
    }
    None
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn write_callback_response(conn: &mut TcpStream, success: bool) {
    let (status, message) = if success {
        (
            "200 OK",
            "Return to Hall Pass on your device to finish signing in. You can close this tab.",
        )
    } else {
        (
            "400 Bad Request",
            "This sign-in link is not valid. Return to Hall Pass and try again.",
        )
    };
    let body = format!(
        r#"<!doctype html><html lang="en"><meta charset="utf-8"><title>Hall Pass sign-in</title><script>history.replaceState(null,"","/done")</script><style>body{{background:#101011;color:#eee;font:17px system-ui;margin:18vh auto;max-width:26em;padding:2em}}p{{color:#ccc}}</style><h1>Hall Pass</h1><p>{message}</p></html>"#
    );
    let _ = write!(
        conn,
        "HTTP/1.1 {status}\r\nReferrer-Policy: no-referrer\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn wait_for_code(
    listener: &TcpListener,
    state: &str,
    port: u16,
    elapsed: impl Fn() -> Duration,
    pending: impl Fn() -> Result<()>,
) -> Result<String> {
    let check = || -> Result<()> {
        pending()?;
        ensure!(
            elapsed() < LOGIN_TIMEOUT,
            "Sign-in timed out. Start sign-in again from Hall Pass."
        );
        Ok(())
    };
    loop {
        check()?;
        match listener.accept() {
            Ok((mut conn, peer)) => {
                if !peer.ip().is_loopback() {
                    continue;
                }
                // The listener polls, but a browser can split its request over
                // several packets. Give the accepted socket a bounded read.
                let timeout = Some(Duration::from_millis(900));
                if conn.set_nonblocking(false).is_err()
                    || conn.set_read_timeout(timeout).is_err()
                    || conn.set_write_timeout(timeout).is_err()
                {
                    continue;
                }
                let code =
                    read_head(&conn).and_then(|head| callback_code_from_head(&head, state, port));
                // Cancellation or expiry can occur while a split request is read.
                check()?;
                write_callback_response(&mut conn, code.is_some());
                if let Some(code) = code {
                    return Ok(code);
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::sleep(Duration::from_millis(80));
            }
            Err(e) => return Err(e).context("loopback sign-in listener failed"),
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn parse_exchange(bytes: &[u8], now: u64) -> Result<(String, Account)> {
    let reply: ExchangeReply = serde_json::from_slice(bytes)
        .map_err(|_| anyhow::anyhow!("portal returned an invalid sign-in"))?;
    validate_account(&reply.actor, &reply.name, &reply.email)?;
    ensure!(
        valid_secret(&reply.token),
        "portal returned an invalid token"
    );
    ensure!(
        reply.provider != Provider::Unknown,
        "portal returned an invalid provider"
    );
    ensure!(reply.expires_at > now, "portal returned an expired sign-in");
    Ok((
        reply.token,
        Account {
            actor: reply.actor,
            name: reply.name,
            email: reply.email,
            provider: reply.provider,
            expires_at: reply.expires_at,
        },
    ))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
use super::valid_op_id;

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 180
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_:.".contains(&b))
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn required_string<'a>(
    object: &'a serde_json::Map<String, Value>,
    key: &str,
    max: usize,
) -> Result<&'a str> {
    let value = object
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty() && s.len() <= max)
        .with_context(|| format!("invalid sync {key}"))?;
    Ok(value)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn validate_ops(ops: &[Value]) -> Result<()> {
    ensure!(ops.len() <= 32, "sync batch has more than 32 ops");
    let mut ids = HashSet::new();
    for op in ops {
        let object = op.as_object().context("sync op must be an object")?;
        ensure!(object.len() == 5, "sync op has unexpected fields");
        let id = object
            .get("id")
            .and_then(Value::as_str)
            .filter(|id| valid_op_id(id))
            .context("sync op has an invalid id")?;
        ensure!(
            ids.insert(id.to_owned()),
            "sync batch has a duplicate op id"
        );
        let kind = object
            .get("kind")
            .and_then(Value::as_str)
            .context("sync op is missing kind")?;
        let key = object
            .get("key")
            .and_then(Value::as_str)
            .filter(|key| valid_key(key))
            .context("sync op has an invalid key")?;
        ensure!(
            object
                .get("at")
                .and_then(Value::as_u64)
                .is_some_and(|at| at > 0),
            "sync op has an invalid timestamp"
        );
        let value = object.get("value").context("sync op is missing value")?;
        ensure!(
            serde_json::to_vec(value)?.len() <= OP_VALUE_LIMIT,
            "sync op value is too large"
        );
        match kind {
            "pass" | "review" => {
                let value = value.as_object().context("pass value must be an object")?;
                ensure!(value.len() == 2, "pass value has unexpected fields");
                required_string(value, "exerciseId", 180)?;
                required_string(value, "revision", 180)?;
            }
            "draft" => {
                let value = value.as_object().context("draft value must be an object")?;
                ensure!(
                    matches!(value.len(), 3 | 4)
                        || (value.len() == 5
                            && value.contains_key("base")
                            && value
                                .get("resolves")
                                .is_some_and(super::bridge::valid_resolutions)),
                    "draft value has unexpected fields"
                );
                required_string(value, "exerciseId", 180)?;
                required_string(value, "revision", 180)?;
                ensure!(
                    value.get("text").is_some_and(Value::is_string),
                    "draft text must be a string"
                );
                if let Some(base) = value.get("base") {
                    let base = base.as_str().context("draft base must be a string")?;
                    ensure!(
                        base.is_empty() || valid_op_id(base),
                        "draft base is invalid"
                    );
                }
            }
            "pref" => match key {
                "goal" => ensure!(
                    value.as_u64().is_some_and(|goal| goal <= 7),
                    "goal preference must be 0 through 7"
                ),
                "large" => ensure!(value.is_boolean(), "large preference must be boolean"),
                _ => bail!("unknown preference key"),
            },
            "verified" => bail!("verified ops are server-only"),
            _ => bail!("unknown sync op kind"),
        }
    }
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn validate_sync_reply(reply: &Value) -> Result<()> {
    let object = reply.as_object().context("sync reply must be an object")?;
    ensure!(object.len() == 8, "sync reply has unexpected fields");
    ensure!(
        serde_json::from_value::<Provider>(reply["provider"].clone())
            .is_ok_and(|provider| provider != Provider::Unknown),
        "sync provider is invalid"
    );
    ensure!(
        reply["draftResults"]
            .as_array()
            .is_some_and(|rows| rows.len() <= 32
                && rows.iter().all(|row| {
                    row["id"].as_str().is_some_and(valid_op_id)
                        && ["headId", "conflictId"].iter().all(|field| {
                            row[field]
                                .as_str()
                                .is_some_and(|id| id.is_empty() || valid_op_id(id))
                        })
                })),
        "sync draft results are invalid"
    );
    ensure!(
        reply["resolvedConflictIds"]
            .as_array()
            .is_some_and(|rows| rows.len() <= 128
                && rows.iter().all(|id| id.as_str().is_some_and(valid_op_id))),
        "sync conflict resolutions are invalid"
    );
    ensure!(
        object.get("cursor").is_some_and(Value::is_u64),
        "sync cursor is invalid"
    );
    let changes = object
        .get("changes")
        .and_then(Value::as_array)
        .context("sync changes are invalid")?;
    for change in changes {
        let change = change
            .as_object()
            .context("sync change must be an object")?;
        ensure!(
            change.len() == 5
                && change.get("id").is_some_and(Value::is_string)
                && change.get("kind").is_some_and(Value::is_string)
                && change.get("key").is_some_and(Value::is_string)
                && change.contains_key("value")
                && change.get("at").is_some_and(Value::is_u64),
            "sync change has an invalid shape"
        );
    }
    ensure!(
        object
            .get("acked")
            .and_then(Value::as_array)
            .is_some_and(|ids| ids.iter().all(Value::is_string)),
        "sync acked list is invalid"
    );
    let rejected = object
        .get("rejected")
        .and_then(Value::as_array)
        .context("sync rejected list is invalid")?;
    ensure!(
        rejected.iter().all(|item| {
            item.as_object().is_some_and(|item| {
                item.len() == 2
                    && item.get("id").is_some_and(Value::is_string)
                    && item.get("reason").is_some_and(Value::is_string)
            })
        }),
        "sync rejection is invalid"
    );
    ensure!(
        object.get("more").is_some_and(Value::is_boolean),
        "sync more flag is invalid"
    );
    Ok(())
}

/// Open the system browser for hosted sign-in, wait for the loopback PKCE
/// callback, exchange the code, and store the bearer token in Keychain.
pub fn login() -> Result<Account> {
    login_for(&LoginAttempt::default(), None)
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
fn check_return(expected: Option<(&str, Provider)>, account: &Account) -> Result<()> {
    if let Some((actor, method)) = expected {
        ensure!(
            actor == account.actor && (method == Provider::Unknown || method == account.provider),
            "That account does not match. Sign in with the original account to resume your saved work."
        );
    }
    Ok(())
}

#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn login_for(attempt: &LoginAttempt, expected: Option<(&str, Provider)>) -> Result<Account> {
    ensure!(!offline(), OFFLINE_ERROR);
    attempt.ensure_pending()?;
    let origin = origin()?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .context("could not start the loopback sign-in listener")?;
    listener
        .set_nonblocking(true)
        .context("could not configure the loopback sign-in listener")?;
    let port = listener.local_addr()?.port();
    let state = random_token()?;
    let verifier = random_token()?;
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut login_url =
        Url::parse(&format!("{origin}/api/auth/login")).context("invalid portal login URL")?;
    {
        let port = port.to_string();
        let mut query = login_url.query_pairs_mut();
        query.append_pair("port", &port);
        query.append_pair("state", &state);
        query.append_pair("challenge", &challenge);
        if let Some((actor, method)) = expected {
            ensure!(valid_actor(actor), "Invalid saved profile");
            query.append_pair("resume", actor);
            if method != Provider::Unknown
                && let Value::String(label) = json!(method)
            {
                query.append_pair("method", &label);
            }
        }
    }
    attempt.ensure_pending()?;
    #[cfg(target_os = "ios")]
    let browser = ios_auth::Browser::present(&login_url)?;
    #[cfg(all(test, target_os = "macos"))]
    cutover::launch(&login_url, attempt)?;
    #[cfg(all(not(test), target_os = "macos"))]
    open::that_detached(login_url.as_str()).context("could not open the system browser")?;
    let started = Instant::now();
    let code = wait_for_code(
        &listener,
        &state,
        port,
        || started.elapsed(),
        || {
            #[cfg(target_os = "ios")]
            browser.check()?;
            attempt.ensure_pending()
        },
    )?;
    drop(listener);
    #[cfg(target_os = "ios")]
    drop(browser);
    attempt.ensure_pending()?;
    let bytes = send_json(
        &origin,
        "/api/auth/exchange",
        &json!({"code": code, "verifier": verifier}),
        None,
    )?;
    let (token, account) = parse_exchange(&bytes, now_ms())?;
    if let Err(error) = check_return(expected, &account) {
        let _ = revoke_token(&origin, &token);
        return Err(error);
    }
    let credential = make_credential(&origin, token, &account)?;
    if !attempt.claim() {
        let _ = revoke_token(&origin, &credential.token);
        bail!("Sign-in cancelled.");
    }
    if let Err(error) = save_credential(&origin, &credential) {
        let _ = revoke_token(&origin, &credential.token);
        return Err(error);
    }
    Ok(account)
}

/// Read the current unexpired account from Keychain. This performs no network access.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn current() -> Result<Option<Account>> {
    let origin = origin()?;
    let Some(credential) = load_credential(&origin)? else {
        return Ok(None);
    };
    if expired(credential.expires_at, now_ms()) {
        let _ = clear_credential(&origin);
        return Ok(None);
    }
    Ok(Some(credential.account()))
}

/// Revoke the server token when possible and always clear the local Keychain item.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn logout() -> Result<()> {
    let origin = origin()?;
    let Some(credential) = load_credential(&origin)? else {
        return Ok(());
    };
    let revoked = if offline() {
        Ok(())
    } else {
        revoke_token(&origin, &credential.token)
    };
    let cleared = clear_credential(&origin);
    cleared?;
    revoked.context("signed out locally, but the portal did not revoke the token")
}

/// Submit one sync batch and return the portal's validated JSON reply.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn sync(actor: &str, cursor: u64, ops: &[Value]) -> Result<Value> {
    ensure!(valid_actor(actor), "sync actor must be a sha256 hex string");
    validate_ops(ops)?;
    let body = json!({"actor": actor, "cursor": cursor, "ops": ops});
    ensure!(
        serde_json::to_vec(&body)?.len() <= REQUEST_LIMIT,
        "sync batch is too large"
    );
    let (origin, credential) = credential_for_network()?;
    ensure!(
        credential.actor == actor,
        "sync actor does not match the signed-in account"
    );
    let reply = parse_json(&send_json(
        &origin,
        "/api/sync",
        &body,
        Some(&credential.token),
    )?)?;
    validate_sync_reply(&reply)?;
    Ok(reply)
}

/// Make an authenticated JSON POST to a portal `/api/` path.
#[cfg(any(target_os = "macos", target_os = "ios"))]
pub fn post(path: &str, body: &Value) -> Result<Value> {
    validate_api_path(path)?;
    authenticated_post(path, body)
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
pub fn login_for(_attempt: &LoginAttempt, _expected: Option<(&str, Provider)>) -> Result<Account> {
    Err(anyhow::anyhow!(UNSUPPORTED_PLATFORM))
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
pub fn current() -> Result<Option<Account>> {
    Err(anyhow::anyhow!(UNSUPPORTED_PLATFORM))
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
pub fn logout() -> Result<()> {
    Err(anyhow::anyhow!(UNSUPPORTED_PLATFORM))
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
pub fn sync(_actor: &str, _cursor: u64, _ops: &[Value]) -> Result<Value> {
    Err(anyhow::anyhow!(UNSUPPORTED_PLATFORM))
}

#[cfg(not(any(target_os = "macos", target_os = "ios")))]
pub fn post(_path: &str, _body: &Value) -> Result<Value> {
    Err(anyhow::anyhow!(UNSUPPORTED_PLATFORM))
}

#[cfg(all(test, target_os = "macos"))]
#[path = "cutover.rs"]
mod cutover;

#[cfg(all(target_os = "ios", target_abi = "sim", debug_assertions))]
#[path = "../../ios/tests/cloud.rs"]
pub(crate) mod simulator;

#[cfg(all(test, any(target_os = "macos", target_os = "ios")))]
mod tests {
    use super::*;

    fn actor() -> String {
        "a".repeat(64)
    }

    fn pass_op(id: &str) -> Value {
        json!({
            "id": id,
            "kind": "pass",
            "key": "ge01-arithmetic-with-meaning",
            "value": {"exerciseId": "exercise", "revision": "revision"},
            "at": 1
        })
    }

    #[test]
    fn browser_cancellation_and_expiry_win_over_an_inflight_callback() {
        use std::cell::Cell;
        for cancel in [true, false] {
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
            listener.set_nonblocking(true).unwrap();
            let endpoint = listener.local_addr().unwrap();
            let mut browser = TcpStream::connect(endpoint).unwrap();
            write!(
                browser,
                "GET /callback?code=fixture&state=expected HTTP/1.1\r\nHost: {endpoint}\r\n\r\n"
            )
            .unwrap();
            let checked = Cell::new(false);
            let result = wait_for_code(
                &listener,
                "expected",
                endpoint.port(),
                || {
                    if cancel || !checked.replace(true) {
                        Duration::ZERO
                    } else {
                        LOGIN_TIMEOUT
                    }
                },
                || {
                    ensure!(!cancel || !checked.replace(true), "Sheet cancelled");
                    Ok(())
                },
            );
            let error = result.unwrap_err().to_string();
            assert!(error.contains(if cancel { "cancelled" } else { "timed out" }));
        }
    }

    #[test]
    fn email_callback_survives_three_minutes_and_expires_at_fifteen() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut browser = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        browser
            .write_all(b"GET /callback?code=abc123XYZ&state=exact-state HTTP/1.1\r\n")
            .unwrap();
        let sender = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(25));
            write!(browser, "Host: 127.0.0.1:{port}\r\n\r\n").unwrap();
            browser
                .set_read_timeout(Some(Duration::from_secs(2)))
                .unwrap();
            assert!(read_head(&browser).unwrap().contains("200 OK"));
        });
        let start = Instant::now();
        let elapsed = || {
            if start.elapsed() < Duration::from_secs(2) {
                Duration::from_secs(180)
            } else {
                LOGIN_TIMEOUT
            }
        };
        assert_eq!(
            wait_for_code(&listener, "exact-state", port, elapsed, || Ok(())).unwrap(),
            "abc123XYZ"
        );
        sender.join().unwrap();
        assert_eq!(LOGIN_TIMEOUT, Duration::from_secs(900));
        assert!(
            wait_for_code(&listener, "exact-state", port, || LOGIN_TIMEOUT, || Ok(()))
                .unwrap_err()
                .to_string()
                .contains("timed out")
        );
    }

    // These POST fixtures send an empty object. Drain it before closing the socket,
    // even if the body arrives separately, so the client always receives the status.
    fn read_fixture_post(stream: &TcpStream) {
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut reader = BufReader::new(stream.take(MAX_HEAD));
        loop {
            let mut line = String::new();
            assert!(reader.read_line(&mut line).unwrap() > 0);
            if line == "\r\n" {
                break;
            }
        }
        let mut body = [0; 2];
        reader.read_exact(&mut body).unwrap();
        assert_eq!(&body, b"{}");
    }

    #[test]
    fn expired_sync_guides_reauthentication_only_for_authenticated_requests() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let server = std::thread::spawn(move || {
            for _ in 0..2 {
                let (mut stream, _) = listener.accept().unwrap();
                read_fixture_post(&stream);
                stream.write_all(b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            }
        });
        let sync = send_json(&origin, "/api/sync", &json!({}), Some("fixture")).unwrap_err();
        assert!(sync.is::<SignInRequired>());
        let sync = sync.to_string();
        assert!(sync.contains("Sign in again with the same account"));
        assert!(sync.contains("local progress stays"));
        let exchange = send_json(&origin, "/api/auth/exchange", &json!({}), None)
            .unwrap_err()
            .to_string();
        assert_eq!(exchange, "portal HTTP 401");
        server.join().unwrap();
    }

    #[test]
    fn sync_delay_only_applies_to_bounded_gateway_responses() {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
        let origin = format!("http://{}", listener.local_addr().unwrap());
        let cases = [
            (503, "60", Some(SyncHold::RetryAfter(60))),
            (429, "5", Some(SyncHold::RetryAfter(5))),
            (400, "60", Some(SyncHold::UpdateRequired)),
            (413, "60", Some(SyncHold::UpdateRequired)),
            (402, "60", Some(SyncHold::SubscriptionRequired)),
            (503, "0", None),
            (503, "3601", None),
            (503, "later", None),
            (409, "60", None),
        ];
        let server = std::thread::spawn(move || {
            for (status, delay, _) in cases {
                let (mut stream, _) = listener.accept().unwrap();
                read_fixture_post(&stream);
                write!(stream, "HTTP/1.1 {status} Error\r\nRetry-After: {delay}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
            }
        });
        for (_, _, expected) in cases {
            let error = send_json(&origin, "/api/sync", &json!({}), Some("fixture")).unwrap_err();
            assert_eq!(
                error.downcast_ref::<SyncHold>().copied(),
                expected,
                "{error:#}"
            );
            assert!(!error.is::<SignInRequired>());
        }
        server.join().unwrap();
    }

    #[test]
    fn origins_are_strict() {
        assert_eq!(validate_origin(DEFAULT_ORIGIN).unwrap(), DEFAULT_ORIGIN);
        assert_eq!(
            validate_origin("https://hallpasslabs.com/").unwrap(),
            DEFAULT_ORIGIN
        );
        assert_eq!(
            validate_origin("http://127.0.0.1:7402").unwrap(),
            "http://127.0.0.1:7402"
        );
        assert_eq!(
            validate_origin("http://[::1]:7402").unwrap(),
            "http://[::1]:7402"
        );
        for bad in [
            "http://hallpasslabs.com",
            "http://localhost:7402",
            "https://user@hallpasslabs.com",
            "https://hallpasslabs.com/api",
            "https://hallpasslabs.com/./",
            "https://hallpasslabs.com/../",
            "https://hallpasslabs.com\\api",
            "https:hallpasslabs.com",
            "https://hallpasslabs.com/?x=1",
            "ftp://hallpasslabs.com",
            "https://hallpasslabs.com/with space",
        ] {
            assert!(validate_origin(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn api_paths_are_strict() {
        assert!(validate_api_path("/api/sync").is_ok());
        assert!(validate_api_path("/api/auth/sign-out").is_ok());
        for bad in [
            "/sync",
            "/api//sync",
            "/api/../sync",
            "/api/sync?x=1",
            "/api/sync%2e%2e",
            "/api/sync\\x",
            "/api/space here",
        ] {
            assert!(validate_api_path(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn callback_requires_exact_state_code_and_loopback_host() {
        let head = "GET /callback?code=abc123XYZ&state=exact-state HTTP/1.1\r\nHost: 127.0.0.1:43210\r\nUser-Agent: browser\r\n\r\n";
        assert_eq!(
            callback_code_from_head(head, "exact-state", 43210).as_deref(),
            Some("abc123XYZ")
        );
        assert!(callback_code_from_head(head, "other-state", 43210).is_none());
        assert!(callback_code_from_head(head, "exact-state", 43211).is_none());
    }

    #[test]
    fn callback_rejects_tampering() {
        let port = 43210;
        for target in [
            "/cb?code=abc&state=s",
            "/callback?code=abc&state=s&state=s",
            "/callback?code=abc&code=def&state=s",
            "/callback?code=&state=s",
            "/callback?code=abc&state=s&error=access_denied",
            "/callback?state=s",
        ] {
            let head = format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\r\n");
            assert!(
                callback_code_from_head(&head, "s", port).is_none(),
                "{target}"
            );
        }
        let duplicate_host = "GET /callback?code=abc&state=s HTTP/1.1\r\nHost: 127.0.0.1:43210\r\nHost: 127.0.0.1:43210\r\n\r\n";
        assert!(callback_code_from_head(duplicate_host, "s", port).is_none());
        let wrong_method =
            "POST /callback?code=abc&state=s HTTP/1.1\r\nHost: 127.0.0.1:43210\r\n\r\n";
        assert!(callback_code_from_head(wrong_method, "s", port).is_none());
    }

    #[test]
    fn pkce_values_are_url_safe() {
        let verifier = random_token().unwrap();
        assert_eq!(verifier.len(), 43);
        assert!(
            verifier
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        );
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        assert_eq!(challenge.len(), 43);
        assert!(!challenge.contains(['+', '/', '=']));
    }

    #[test]
    fn ops_are_client_bounded() {
        let valid = pass_op("0123456789abcdef");
        assert!(validate_ops(std::slice::from_ref(&valid)).is_ok());
        assert!(validate_ops(&[valid.clone(), valid]).is_err());
        let verified =
            json!({"id":"0123456789abcdef","kind":"verified","key":"k","value":{},"at":1});
        assert!(validate_ops(&[verified]).is_err());
        let mut many = Vec::new();
        for i in 0..33 {
            many.push(pass_op(&format!("{i:016x}")));
        }
        assert!(validate_ops(&many).is_err());
        let oversized = json!({
            "id":"0123456789abcdef",
            "kind":"draft",
            "key":"ge01-arithmetic-with-meaning",
            "value":{"text":"x".repeat(OP_VALUE_LIMIT),"exerciseId":"exercise","revision":"revision","base":""},
            "at":1
        });
        assert!(validate_ops(&[oversized]).is_err());
        let goal = json!({"id":"0123456789abcdef","kind":"pref","key":"goal","value":7,"at":1});
        assert!(validate_ops(&[goal]).is_ok());
        let bad_goal = json!({"id":"0123456789abcdef","kind":"pref","key":"goal","value":8,"at":1});
        assert!(validate_ops(&[bad_goal]).is_err());
    }

    #[test]
    fn sync_reply_shape_is_strict() {
        let valid = json!({"provider":"email","draftResults":[],"resolvedConflictIds":[],"cursor":2,"changes":[],"acked":["0123456789abcdef"],"rejected":[],"more":false});
        assert!(validate_sync_reply(&valid).is_ok());
        for bad in [
            json!({"cursor":2,"changes":[],"acked":[],"rejected":[]}),
            json!({"cursor":"2","changes":[],"acked":[],"rejected":[],"more":false}),
            json!({"cursor":2,"changes":[{}],"acked":[],"rejected":[],"more":false}),
            json!({"cursor":2,"changes":[{"id":"x","kind":"pass","key":"k","value":{},"at":1,"extra":true}],"acked":[],"rejected":[],"more":false}),
            json!({"cursor":2,"changes":[],"acked":[],"rejected":[{"id":"x"}],"more":false}),
            json!({"cursor":2,"changes":[],"acked":[],"rejected":[{"id":"x","reason":"bad","extra":true}],"more":false}),
        ] {
            assert!(validate_sync_reply(&bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn exchange_shape_is_strict() {
        let expires = now_ms() + 60_000;
        let bytes = serde_json::to_vec(&json!({
            "token":"token-123",
            "actor":actor(),
            "name":"Learner",
            "email":"learner@example.com",
            "expiresAt":expires
        }))
        .unwrap();
        assert!(parse_exchange(&bytes, now_ms()).is_err());
        let mut advertised: Value = serde_json::from_slice(&bytes).unwrap();
        advertised["provider"] = json!("github");
        let (token, account) =
            parse_exchange(&serde_json::to_vec(&advertised).unwrap(), now_ms()).unwrap();
        assert_eq!(token, "token-123");
        assert_eq!(account.actor, actor());
        assert_eq!(account.expires_at, expires);
        assert_eq!(account.provider, Provider::Github);

        let bad = serde_json::to_vec(&json!({
            "token":"token-123",
            "actor":"not-hex",
            "name":"Learner",
            "email":"learner@example.com",
            "expiresAt":expires
        }))
        .unwrap();
        assert!(parse_exchange(&bad, now_ms()).is_err());
    }

    #[test]
    fn same_email_cannot_resume_another_actor() {
        let identity = Account {
            actor: actor(),
            email: "same@example.test".into(),
            name: "A".into(),
            provider: Provider::Google,
            expires_at: now_ms() + 60000,
        };
        assert!(check_return(Some((&actor(), Provider::Google)), &identity).is_ok());
        assert!(check_return(Some((&actor(), Provider::Unknown)), &identity).is_ok());
        assert!(check_return(Some((&"b".repeat(64), Provider::Google)), &identity).is_err());
        assert!(check_return(Some((&actor(), Provider::Email)), &identity).is_err());
        let record =
            serde_json::to_value(make_credential(DEFAULT_ORIGIN, "new".into(), &identity).unwrap())
                .unwrap();
        assert!(record.get("provider").is_none());
        let keychain_record: Credential = serde_json::from_value(record).unwrap();
        assert_eq!(keychain_record.account().provider, Provider::Unknown);
    }

    #[test]
    fn cancelled_sign_in_cannot_claim_a_late_return() {
        let attempt = LoginAttempt::default();
        let pending = attempt.clone();
        assert!(attempt.cancel());
        assert!(pending.ensure_pending().is_err());
        assert!(!pending.claim());
        let finished = LoginAttempt::default();
        assert!(finished.claim());
        assert!(!finished.cancel());
    }

    #[test]
    fn only_a_missing_keychain_item_means_signed_out() {
        use security_framework::base::Error;
        let read = |code| decode_keychain_result(DEFAULT_ORIGIN, Err(Error::from_code(code)));
        assert!(matches!(read(NOT_FOUND), Ok(None)));
        for code in [-34018, -25308] {
            let error = read(code).err().expect("Keychain failure must be visible");
            assert!(error.to_string().contains(&code.to_string()));
        }
        assert!(decode_keychain_result(DEFAULT_ORIGIN, Ok(vec![])).is_err());
    }

    #[test]
    fn credentials_are_origin_bound() {
        let credential = make_credential(
            DEFAULT_ORIGIN,
            "token-123".into(),
            &Account {
                actor: actor(),
                name: "Learner".into(),
                email: "learner@example.com".into(),
                provider: Provider::Email,
                expires_at: now_ms() + 60_000,
            },
        )
        .unwrap();
        validate_credential(&credential, DEFAULT_ORIGIN).unwrap();
        assert!(validate_credential(&credential, "https://example.com").is_err());
    }

    #[test]
    #[ignore = "uses a disposable macOS Keychain item"]
    fn keychain_roundtrip() {
        let origin = "http://127.0.0.1:43999";
        let credential = make_credential(
            origin,
            "token-123".into(),
            &Account {
                actor: actor(),
                name: "Learner".into(),
                email: "learner@example.com".into(),
                provider: Provider::Email,
                expires_at: now_ms() + 60_000,
            },
        )
        .unwrap();
        save_credential(origin, &credential).unwrap();
        let loaded = load_credential(origin).unwrap().unwrap();
        assert_eq!(loaded.account().actor, actor());
        clear_credential(origin).unwrap();
        assert!(load_credential(origin).unwrap().is_none());
    }
}
