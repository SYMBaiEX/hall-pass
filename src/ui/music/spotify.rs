//! No account is required for public links. Optional playback context uses
//! PKCE with a one-shot loopback callback and a device-local refresh token.
use super::keychain::{SAVE_ERROR, Slot};
use super::playlist::Track;
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use url::Url;

fn valid(s: &str) -> bool {
    s.len() == 22 && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

pub fn playlist_id(value: &str) -> Option<String> {
    let s = value.trim();
    if let Some(id) = s.strip_prefix("spotify:playlist:") {
        return valid(id).then(|| id.to_owned());
    }
    let url = Url::parse(s).ok()?;
    if url.scheme() != "https"
        || url.host_str() != Some("open.spotify.com")
        || url.port().is_some()
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    let parts: Vec<_> = url.path().trim_matches('/').split('/').collect();
    let id = match parts.as_slice() {
        ["playlist", id] => id,
        [prefix, "playlist", id] if prefix.starts_with("intl-") || *prefix == "embed" => id,
        _ => return None,
    };
    valid(id).then(|| id.to_string())
}
// Public application identity. Only the native process holds the PKCE verifier.
const CLIENT: &str = "66f1a553ad8741edb2e834319f2a5169";
const HOSTED: &str = "https://auth.hallpasslabs.com/spotify/callback";
pub fn client_id() -> Option<String> {
    std::env::var("HALL_PASS_SPOTIFY_CLIENT_ID")
        .ok()
        .or_else(|| std::fs::read_to_string(super::home().join("spotify-client-id.txt")).ok())
        .or_else(|| option_env!("HALL_PASS_SPOTIFY_CLIENT_ID").map(str::to_owned))
        .or_else(|| Some(CLIENT.to_owned()))
        .map(|s| s.trim().to_owned())
        .filter(|s| s.len() == 32 && s.bytes().all(|b| b.is_ascii_hexdigit()))
}
pub fn restore(client: String) -> Result<Option<Arc<Grant>>> {
    let slot = Slot::for_client(&client);
    let Some(refresh) = slot.load()? else {
        return Ok(None);
    };
    // Defer network access until the first library request.
    Ok(Some(Arc::new(Grant {
        client,
        slot: Some(slot),
        saved: AtomicBool::new(true),
        valid: AtomicBool::new(true),
        session: std::sync::Mutex::new(Session {
            expires: Instant::now(),
            token: Token {
                access_token: String::new(),
                refresh_token: Some(refresh),
                expires_in: 0,
            },
        }),
    })))
}
pub struct Grant {
    slot: Option<Slot>,
    saved: AtomicBool,
    valid: AtomicBool,
    client: String,
    session: std::sync::Mutex<Session>,
}
#[derive(Deserialize)]
struct Token {
    access_token: String,
    refresh_token: Option<String>,
    expires_in: u64,
}
struct Session {
    token: Token,
    expires: Instant,
}
impl Grant {
    pub fn warning(&self) -> Option<&'static str> {
        (self.current() && self.slot.is_some() && !self.saved.load(Ordering::Acquire))
            .then_some(SAVE_ERROR)
    }
    fn renew(&self, session: &mut Session, mut token: Token) {
        if token.refresh_token.as_deref().is_none_or(str::is_empty) {
            token.refresh_token = session.token.refresh_token.take();
        }
        if let (Some(slot), Some(value)) = (&self.slot, token.refresh_token.as_deref())
            && (!self.saved.load(Ordering::Acquire)
                || session.token.refresh_token.as_deref() != Some(value))
        {
            self.saved
                .store(slot.save(value, || self.current()), Ordering::Release);
        }
        session.expires =
            Instant::now() + Duration::from_secs(token.expires_in.min(3600).saturating_sub(20));
        session.token = token;
    }
    pub(super) fn disconnect(&self) {
        self.valid.store(false, Ordering::Release)
    }
    fn expired(&self) -> &'static str {
        self.disconnect();
        "Spotify session expired. Sign in again."
    }
    pub fn current(&self) -> bool {
        self.valid.load(Ordering::Acquire)
    }
    // Only called on the background executor. Concurrent requests share one renewal.
    fn bearer(&self) -> Result<String> {
        let mut session = self.session.lock().map_err(|_| FAILED)?;
        if !self.current() {
            return Err(self.expired());
        }
        if Instant::now() >= session.expires {
            let Some(refresh) = session.token.refresh_token.as_deref() else {
                return Err(self.expired());
            };
            let mut response = agent()
                .post("https://accounts.spotify.com/api/token")
                .config()
                .http_status_as_error(false)
                .build()
                .send_form([
                    ("grant_type", "refresh_token"),
                    ("refresh_token", refresh),
                    ("client_id", self.client.as_str()),
                ])
                .map_err(|_| "Can’t renew Spotify access. Check your connection and retry.")?;
            let status = response.status();
            let bytes = response
                .body_mut()
                .with_config()
                .limit(32_768)
                .read_to_vec()
                .map_err(|_| FAILED)?;
            if !status.is_success() {
                if status.as_u16() == 400
                    && serde_json::from_slice::<serde_json::Value>(&bytes)
                        .is_ok_and(|v| v["error"] == "invalid_grant")
                {
                    if let Some(slot) = &self.slot {
                        slot.invalidate(&self.valid);
                    }
                    return Err(self.expired());
                }
                return Err("Can’t renew Spotify access. Try again later.");
            }
            self.renew(
                &mut session,
                serde_json::from_slice(&bytes).map_err(|_| FAILED)?,
            );
        }
        if !self.current() {
            return Err(self.expired());
        }
        Ok(format!("Bearer {}", session.token.access_token))
    }
}
pub struct Login {
    socket: TcpListener,
    redirect: String,
    state: String,
    verifier: String,
    client: String,
}
fn random() -> Option<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).ok()?;
    Some(URL_SAFE_NO_PAD.encode(bytes))
}
const FAILED: &str = "Spotify couldn’t share this playlist. Try again or paste its public link.";
type Result<T> = std::result::Result<T, &'static str>;
fn agent() -> ureq::Agent {
    ureq::Agent::new_with_config(
        ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(9)))
            .max_redirects(0)
            .build(),
    )
}
fn callback(line: &str, state: &str) -> Option<String> {
    let mut parts = line.split_whitespace();
    if parts.next()? != "GET" {
        return None;
    }
    let query = parts.next()?.strip_prefix("/callback?")?;
    let fields: std::collections::HashMap<_, _> =
        url::form_urlencoded::parse(query.as_bytes()).collect();
    if fields.get("state")? != state || fields.contains_key("error") {
        return None;
    }
    fields
        .get("code")
        .filter(|v| !v.is_empty())
        .map(|v| v.to_string())
}

impl Login {
    pub fn start(client: String) -> Option<(Self, Url)> {
        let hosted = client == CLIENT;
        let socket = TcpListener::bind(("127.0.0.1", if hosted { 51763 } else { 0 })).ok()?;
        socket.set_nonblocking(true).ok()?;
        let redirect = if hosted {
            HOSTED.to_owned()
        } else {
            format!(
                "http://127.0.0.1:{}/callback",
                socket.local_addr().ok()?.port()
            )
        };
        let state = random()?;
        let verifier = random()?;
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        let url = Url::parse_with_params(
            "https://accounts.spotify.com/authorize",
            [
                ("client_id", client.as_str()),
                ("response_type", "code"),
                ("redirect_uri", &redirect),
                ("state", &state),
                ("scope", "user-read-playback-state user-modify-playback-state playlist-read-private playlist-read-collaborative playlist-modify-private"),
                ("code_challenge_method", "S256"),
                ("code_challenge", &challenge),
            ],
        )
        .ok()?;
        Some((
            Self {
                socket,
                redirect,
                state,
                verifier,
                client,
            },
            url,
        ))
    }
    pub fn finish(self, cancel: Arc<AtomicBool>, persist: bool) -> Result<Arc<Grant>> {
        let start = Instant::now();
        let code = loop {
            if cancel.load(Ordering::Relaxed) || start.elapsed() > Duration::from_secs(120) {
                return Err("Connection expired. Try again or paste a playlist link.");
            }
            match self.socket.accept() {
                Ok((mut conn, _)) => {
                    let _ = conn.set_read_timeout(Some(Duration::from_secs(2)));
                    let mut line = String::new();
                    let mut reader = BufReader::new((&conn).take(8192));
                    if reader.read_line(&mut line).is_err() || !line.starts_with("GET /callback?") {
                        continue;
                    }
                    let Some(query) = line
                        .split_whitespace()
                        .nth(1)
                        .and_then(|s| s.strip_prefix("/callback?"))
                    else {
                        continue;
                    };
                    if !url::form_urlencoded::parse(query.as_bytes())
                        .any(|(key, v)| key == "state" && v == self.state)
                    {
                        continue;
                    }
                    let code = callback(&line, &self.state);
                    let msg = if code.is_some() {
                        "Return to Hall Pass. You can close this tab."
                    } else {
                        "Connection cancelled. Return to Hall Pass."
                    };
                    let msg = format!(
                        r#"<!doctype html><html lang="en"><meta charset="utf-8"><title>Hall Pass · Study music</title><script>history.replaceState(null,"","/done")</script><style>body{{background:#101011;color:#eee;font:17px system-ui;margin:18vh auto;max-width:26em;padding:2em}}p{{color:#ccc}}</style><h1>Hall Pass</h1><p>{msg}</p></html>"#
                    );
                    let _ = write!(
                        conn,
                        "HTTP/1.1 200 OK\r\nReferrer-Policy: no-referrer\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nConnection: close\r\nContent-Length: {}\r\n\r\n{}",
                        msg.len(),
                        msg
                    );
                    break code
                        .ok_or("Connection cancelled. Paste a playlist link or try again.")?;
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(Duration::from_millis(120))
                }
                Err(_) => return Err(FAILED),
            }
        };
        if cancel.load(Ordering::Relaxed) {
            return Err(FAILED);
        }
        let bytes = agent()
            .post("https://accounts.spotify.com/api/token")
            .send_form([
                ("client_id", self.client.clone()),
                ("grant_type", "authorization_code".into()),
                ("code", code),
                ("redirect_uri", self.redirect),
                ("code_verifier", self.verifier),
            ])
            .map_err(|_| FAILED)?
            .body_mut()
            .with_config()
            .limit(32_768)
            .read_to_vec()
            .map_err(|_| FAILED)?;
        let token: Token = serde_json::from_slice(&bytes).map_err(|_| FAILED)?;
        let slot = persist.then(|| Slot::for_client(&self.client));
        let saved = slot.as_ref().is_some_and(|k| {
            token
                .refresh_token
                .as_deref()
                .is_some_and(|v| k.save(v, || !cancel.load(Ordering::Acquire)))
        });
        Ok(Arc::new(Grant {
            slot,
            saved: AtomicBool::new(saved),
            valid: AtomicBool::new(true),
            client: self.client,
            session: std::sync::Mutex::new(Session {
                expires: Instant::now()
                    + Duration::from_secs(token.expires_in.min(3600).saturating_sub(20)),
                token,
            }),
        }))
    }
}
const NO_MAC: &str = "Start Spotify on this Mac and select this computer as the playback device.";
fn local_device<'a>(devices: &'a serde_json::Value, host: &str) -> Result<&'a str> {
    let mut matching = devices["devices"]
        .as_array()
        .ok_or(NO_MAC)?
        .iter()
        .filter(|d| !host.is_empty() && d["type"] == "Computer" && d["name"] == host);
    let device = matching.next().ok_or(NO_MAC)?;
    if matching.next().is_some() || device["is_restricted"] != false {
        return Err(NO_MAC);
    }
    device["id"]
        .as_str()
        .filter(|s| !s.is_empty())
        .ok_or(NO_MAC)
}
fn play_body(id: &str, track: bool, list: Option<&str>) -> Result<serde_json::Value> {
    use serde_json::json;
    if !valid(id) || list.is_some_and(|s| !valid(s)) {
        return Err("Invalid Spotify selection.");
    }
    let uri = format!("spotify:track:{id}");
    Ok(match (track, list) {
        (true, Some(context)) => {
            json!({"context_uri":format!("spotify:playlist:{context}"),"offset":{"uri":uri},"position_ms":0})
        }
        (true, None) => json!({"uris":[uri]}),
        (false, _) => json!({"context_uri":format!("spotify:playlist:{id}")}),
    })
}
impl Grant {
    pub(super) fn start_track(&self, id: &str, track: bool, list: Option<&str>) -> Result<()> {
        if super::offline() {
            return Err(NO_MAC);
        }
        let body = play_body(id, track, list)?;
        let output = std::process::Command::new("/usr/sbin/scutil")
            .args(["--get", "ComputerName"])
            .output()
            .map_err(|_| NO_MAC)?;
        let host = String::from_utf8_lossy(&output.stdout);
        let devices = fetch(self, "/devices")?;
        let device = local_device(&devices, host.trim())?;
        let endpoint = Url::parse_with_params(
            "https://api.spotify.com/v1/me/player/play",
            [("device_id", device)],
        )
        .map_err(|_| NO_MAC)?;
        let response = agent()
            .put(endpoint.as_str())
            .header("Authorization", self.bearer()?)
            .header("Content-Type", "application/json")
            .send(body.to_string())
            .map_err(|e| match e {
                ureq::Error::StatusCode(401) => self.expired(),
                ureq::Error::StatusCode(403) => {
                    "Spotify requires Premium and playback permission to start a new track."
                }
                ureq::Error::StatusCode(404) => NO_MAC,
                ureq::Error::StatusCode(429) => "Spotify is busy. Try again later.",
                _ => "Spotify couldn’t start this selection. Check your connection.",
            })?;
        if !response.status().is_success() {
            return Err(NO_MAC);
        }
        Ok(())
    }
}

pub struct Context {
    pub playlist: Option<String>,
    pub queue: Vec<Track>,
}
fn fetch(grant: &Grant, path: &str) -> Result<serde_json::Value> {
    let mut response = agent()
        .get(format!("https://api.spotify.com/v1/me/player{path}"))
        .header("Authorization", grant.bearer()?)
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(401) => grant.expired(),
            ureq::Error::StatusCode(429) => "Spotify is busy. Try again later or paste a link.",
            _ => FAILED,
        })?;
    let data = response
        .body_mut()
        .with_config()
        .limit(2_000_000)
        .read_to_vec()
        .map_err(|_| FAILED)?;
    serde_json::from_slice(&data).map_err(|_| FAILED)
}
fn context(track: &str, now: &serde_json::Value, upcoming: &serde_json::Value) -> Result<Context> {
    let matches = |item: &serde_json::Value| {
        !track.is_empty()
            && (item["uri"].as_str() == Some(track) || item["id"].as_str() == Some(track))
    };
    if !matches(&now["item"]) {
        return Err("Spotify isn’t reporting the same song. Refresh or paste a playlist link.");
    }
    let playlist = now["context"]["uri"]
        .as_str()
        .filter(|s| s.starts_with("spotify:playlist:"))
        .and_then(playlist_id);
    let mut queue = Vec::new();
    if matches(&upcoming["currently_playing"])
        && let Some(items) = upcoming["queue"].as_array()
    {
        for item in items.iter().take(20) {
            let Some(name) = item["name"].as_str().filter(|s| !s.is_empty()) else {
                break;
            };
            let artist = item["artists"]
                .as_array()
                .iter()
                .flat_map(|a| a.iter())
                .filter_map(|a| a["name"].as_str())
                .collect::<Vec<_>>()
                .join(", ");
            queue.push(Track {
                title: name.into(),
                artist,
                current: false,
            });
        }
    }
    Ok(Context { playlist, queue })
}
pub fn lookup(grant: &Grant, track: &str) -> Result<Context> {
    if super::offline() || !grant.current() {
        return Err(FAILED);
    }
    let now = fetch(grant, "")?;
    let queue = fetch(grant, "/queue").unwrap_or_default();
    context(track, &now, &queue)
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub detail: String,
    pub art: String,
    pub track: bool,
}

pub enum Request {
    Library(usize),
    Search(String, usize),
    Create(String),
    Append(String, String),
    Tracks(String, usize),
}
pub enum Reply {
    Page(Vec<Item>, bool),
    Created(Item),
    Message(&'static str),
}
fn item(v: &serde_json::Value, track: bool) -> Option<Item> {
    let id = v["id"].as_str().filter(|id| valid(id))?.to_owned();
    let name = v["name"].as_str()?.to_owned();
    let detail = if track {
        v["artists"]
            .as_array()?
            .iter()
            .filter_map(|a| a["name"].as_str())
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        v["owner"]["display_name"]
            .as_str()
            .unwrap_or("Spotify playlist")
            .to_owned()
    };
    let images = if track { &v["album"] } else { v };
    let art = images["images"]
        .as_array()
        .and_then(|a| a.last())
        .and_then(|i| i["url"].as_str())
        .unwrap_or_default()
        .into();
    Some(Item {
        id,
        name,
        detail,
        art,
        track,
    })
}

impl Grant {
    pub fn request(&self, req: Request) -> Result<Reply> {
        use serde_json::json;
        if super::offline() || !self.current() {
            return Err("Connect Spotify again to continue.");
        }
        let base = "https://api.spotify.com/v1";
        let auth = self.bearer()?;
        let client = agent();
        let fail = |e| match e {
            ureq::Error::StatusCode(401) => self.expired(),
            ureq::Error::StatusCode(403) => {
                "Spotify denied this action. Check account permissions and Premium playback."
            }
            ureq::Error::StatusCode(404) => {
                "Spotify couldn’t find an active device or this item. Start Spotify and retry."
            }
            ureq::Error::StatusCode(429) => "Spotify is busy. Try again later.",
            _ => {
                "Spotify didn’t confirm the request. Check your connection and library before retrying."
            }
        };
        let (mut response, kind) = match req {
            Request::Library(offset) => (
                client
                    .get(format!("{base}/me/playlists?limit=10&offset={offset}"))
                    .header("Authorization", auth)
                    .call()
                    .map_err(fail)?,
                0,
            ),
            Request::Search(q, offset) => {
                let url = Url::parse_with_params(
                    &format!("{base}/search"),
                    [
                        ("q", q.as_str()),
                        ("type", "track"),
                        ("limit", "10"),
                        ("offset", &offset.to_string()),
                    ],
                )
                .map_err(|_| FAILED)?;
                (
                    client
                        .get(url.as_str())
                        .header("Authorization", auth)
                        .call()
                        .map_err(fail)?,
                    1,
                )
            }
            Request::Create(name) => (
                client
                    .post(format!("{base}/me/playlists"))
                    .header("Authorization", auth)
                    .header("Content-Type", "application/json")
                    .send(json!({"name":name,"public":false}).to_string())
                    .map_err(fail)?,
                2,
            ),
            Request::Append(playlist, track) if valid(&playlist) && valid(&track) => {
                let res = client
                    .post(format!("{base}/playlists/{playlist}/items"))
                    .header("Authorization", auth)
                    .header("Content-Type", "application/json")
                    .send(json!({"uris":[format!("spotify:track:{track}")]}).to_string())
                    .map_err(fail)?;
                return if res.status().is_success() {
                    Ok(Reply::Message("Track added to your playlist."))
                } else {
                    Err(FAILED)
                };
            }
            Request::Tracks(id, offset) if valid(&id) => (
                client
                    .get(format!(
                        "{base}/playlists/{id}/items?limit=20&offset={offset}"
                    ))
                    .header("Authorization", auth)
                    .call()
                    .map_err(fail)?,
                3,
            ),
            _ => return Err(FAILED),
        };
        let data = response
            .body_mut()
            .with_config()
            .limit(2_000_000)
            .read_to_vec()
            .map_err(|_| FAILED)?;
        let doc: serde_json::Value = serde_json::from_slice(&data).map_err(|_| FAILED)?;
        if kind == 2 {
            return item(&doc, false).map(Reply::Created).ok_or(FAILED);
        }
        let page = if kind == 1 { &doc["tracks"] } else { &doc };
        let items = page["items"]
            .as_array()
            .ok_or(FAILED)?
            .iter()
            .filter_map(|v| {
                if kind == 3 {
                    let entry = v.get("item").or_else(|| v.get("track"))?;
                    if entry["type"] != "track"
                        || entry["is_local"] == true
                        || entry["is_playable"] == false
                    {
                        return None;
                    }
                    item(entry, true)
                } else {
                    item(v, kind == 1)
                }
            })
            .collect();
        Ok(Reply::Page(items, page["next"].is_string()))
    }
}
#[cfg(test)]
mod tests {
    use super::super::playlist::{FLOW, SHARE};
    use super::*;
    use serde_json::json;
    #[test]
    #[ignore = "uses a disposable macOS Keychain item"]
    fn keychain_restore_rotate_and_logout() {
        const CHILD: &str = "HALL_PASS_KEYCHAIN_TEST_PID";
        let Ok(pid) = std::env::var(CHILD) else {
            let pid = std::process::id();
            let client = format!("fixture-{pid}");
            let key = Slot::for_client(&client);
            assert!(restore(client.clone()).unwrap().is_none());
            assert!(key.save("original", || true));
            // A fresh process must be able to restore without any shared state.
            let result = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "keychain_restore_rotate_and_logout"])
                .env(CHILD, pid.to_string())
                .status();
            let removed = restore(client).unwrap().is_none();
            key.clear().unwrap();
            assert!(result.unwrap().success() && removed);
            return;
        };
        let client = format!("fixture-{}", pid.parse::<u32>().unwrap());
        let key = Slot::for_client(&client);
        let grant = restore(client.clone()).unwrap().unwrap();
        let mut session = grant.session.lock().unwrap();
        assert!(session.token.access_token.is_empty() && session.expires <= Instant::now());
        let token = |refresh: Option<&str>| Token {
            access_token: "temporary".into(),
            expires_in: 3600,
            refresh_token: refresh.map(String::from),
        };
        grant.renew(&mut session, token(None));
        assert!(session.token.refresh_token.as_deref() == Some("original"));
        grant.renew(&mut session, token(Some("rotated")));
        assert!(key.load().unwrap().as_deref() == Some("rotated"));
        grant.disconnect();
        key.clear().unwrap();
        grant.renew(&mut session, token(Some("late")));
        assert!(restore(client).unwrap().is_none());
    }
    #[test]
    fn missing_refresh_grant_invalidates_all_views() {
        let grant = Arc::new(Grant {
            slot: None,
            saved: AtomicBool::new(false),
            client: String::new(),
            valid: AtomicBool::new(true),
            session: std::sync::Mutex::new(Session {
                expires: Instant::now(),
                token: Token {
                    access_token: String::new(),
                    expires_in: 0,
                    refresh_token: None,
                },
            }),
        });
        let other = grant.clone();
        assert!(grant.bearer().is_err());
        assert!(!other.current());
    }
    #[test]
    fn playback_targets_only_one_matching_mac() {
        let mac = json!({"name":"Desk","type":"Computer","is_restricted":false,"id":"local"});
        let phone = json!({"name":"Desk","type":"Smartphone","is_restricted":false,"id":"phone","is_active":true});
        assert_eq!(
            local_device(&json!({"devices":[phone,mac]}), "Desk").unwrap(),
            "local"
        );
        assert!(local_device(&json!({"devices":[mac,mac]}), "Desk").is_err());
        assert!(local_device(&json!({"devices":[phone]}), "Desk").is_err());
        assert!(local_device(&json!({"devices":[mac]}), "Other").is_err());
        let id = "0000000000000000000001";
        let single = play_body(id, true, None).unwrap();
        assert_eq!(single["uris"][0], format!("spotify:track:{id}"));
        let song = play_body(id, true, Some(FLOW)).unwrap();
        assert_eq!(song["offset"]["uri"], single["uris"][0]);
        assert_eq!(
            song["context_uri"],
            play_body(FLOW, false, None).unwrap()["context_uri"]
        );
        assert!(play_body("bad", false, None).is_err());
    }
    #[test]
    fn hosted_pkce_and_library_metadata() {
        let (session, url) = Login::start(CLIENT.into()).unwrap();
        let params: std::collections::HashMap<_, _> = url.query_pairs().collect();
        assert_eq!(params["redirect_uri"], HOSTED);
        assert_eq!(params["code_challenge_method"], "S256");
        assert_eq!(params["state"].len(), 43);
        assert!(
            params["scope"]
                .split_whitespace()
                .any(|s| s == "user-modify-playback-state")
        );
        assert!(!url.as_str().contains(&session.verifier));
        assert!(!params.contains_key("client_secret"));
        let track = item(
            &json!({"id":FLOW,"name":"Study","artists":[{"name":"a"},{"name":"b"}]}),
            true,
        )
        .unwrap();
        assert_eq!(track.detail, "a, b");
        assert!(track.art.is_empty());
        assert!(item(&json!({"id":"../","name":"bad"}), false).is_none());
    }
    #[test]
    fn accepts_only_spotify_playlist_links() {
        for s in [
            SHARE,
            &format!("spotify:playlist:{FLOW}"),
            &format!("https://open.spotify.com/intl-fr/playlist/{FLOW}"),
        ] {
            assert_eq!(playlist_id(s).as_deref(), Some(FLOW));
        }
        for s in [
            "https://open.spotify.com/track/5DFfo2cy4jdgz6F6RZuOJy",
            "https://other.example/playlist/5DFfo2cy4jdgz6F6RZuOJy",
            "spotify:playlist:bad",
            "file:///playlist/5DFfo2cy4jdgz6F6RZuOJy",
        ] {
            assert!(playlist_id(s).is_none())
        }
    }
    #[test]
    fn callback_is_state_bound() {
        assert_eq!(
            callback("GET /callback?state=s&code=a%2Bb HTTP/1.1", "s").unwrap(),
            "a+b"
        );
        for line in [
            "GET /?code=a&state=s",
            "GET /callback?code=x&state=m",
            "GET /callback?error=access_denied&state=s",
        ] {
            assert!(callback(line, "s").is_none())
        }
    }
    #[test]
    fn never_infers_a_queue_from_playlist_order() {
        let now =
            json!({"item":{"uri":"track-a"},"context":{"uri":format!("spotify:playlist:{FLOW}")}});
        let queue = json!({"currently_playing":{"uri":"track-a"},"queue":[{"name":"Next","artists":[{"name":"Composer"}]}]});
        assert!(context("track-b", &now, &queue).is_err());
        assert!(
            context("track-a", &now, &json!(null))
                .unwrap()
                .queue
                .is_empty()
        );
        let response = context("track-a", &now, &queue).unwrap();
        assert_eq!(response.playlist.as_deref(), Some(FLOW));
        assert_eq!(response.queue[0].artist, "Composer");
        assert!(
            context(
                "track-a",
                &json!({"item":{"uri":"track-a"},"context":{"uri":"spotify:album:other"}}),
                &queue
            )
            .unwrap()
            .playlist
            .is_none()
        );
    }

    #[test]
    #[ignore = "opens Spotify consent and reads playlists and search results"]
    fn live_account_read_only() {
        assert!(!super::super::offline());
        let (session, url) = Login::start(CLIENT.into()).unwrap();
        assert!(
            std::process::Command::new("/usr/bin/open")
                .args(["-a", "Google Chrome", url.as_str()])
                .status()
                .unwrap()
                .success()
        );
        let grant = session
            .finish(Arc::new(AtomicBool::new(false)), false)
            .expect("Spotify authorization");
        println!("PKCE exchange succeeded");
        grant.session.lock().unwrap().expires = Instant::now();
        grant.bearer().expect("session renewal");
        println!("Session renewed");
        for request in [
            Request::Library(0),
            Request::Search("instrumental piano".into(), 0),
            Request::Tracks(FLOW.into(), 0),
        ] {
            let Reply::Page(items, _) = grant.request(request).expect("Spotify page") else {
                panic!("Page expected")
            };
            assert!(!items.is_empty());
            println!("Received {} results", items.len());
        }
    }
}
