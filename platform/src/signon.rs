//! Provider credentials stay on the server. Accounts are keyed by provider and subject,
//! never merged by a claimed email address. Local pilot only.
use super::*;
use axum::extract::Query;
use std::collections::HashMap;

pub fn read_cookie<'a>(h: &'a HeaderMap, key: &str) -> &'a str {
    h.get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| {
            s.split(';')
                .filter_map(|p| p.trim().split_once('='))
                .find(|(k, _)| *k == key)
                .map(|(_, v)| v)
        })
        .unwrap_or("")
}
pub fn email(name: &str) -> Result<Option<Vec<u8>>> {
    let Some((left, right)) = name.split_once('@') else {
        return Ok(None);
    };
    ensure!(name.len() <= 254 && !left.is_empty() && left.len() <= 64);
    ensure!(!left.starts_with('.') && !left.ends_with('.') && !left.contains(".."));
    let local_ok = left
        .bytes()
        .all(|c| c.is_ascii_alphanumeric() || b".!#$%&'*+-/=?^_`{|}~".contains(&c));
    let domain_ok = right.contains('.')
        && right.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
        });
    ensure!(local_ok && domain_ok);
    Ok(Some(digest(&name.to_ascii_lowercase())))
}
pub fn alias() -> Result<String> {
    Ok(format!("student-{:016x}", u64::from_le_bytes(random()?)))
}
pub fn lookup(db: &Connection, provider: &str, subject: &[u8]) -> Result<Option<String>> {
    Ok(db
        .query_row(
            "SELECT actor FROM identities WHERE provider=? AND subject=?",
            (provider, subject),
            |r| r.get(0),
        )
        .optional()?)
}
struct Provider {
    id: String,
    secret: String,
    authorize: &'static str,
    token: &'static str,
    profile: &'static str,
    scope: &'static str,
}
fn config(key: &str) -> Option<Provider> {
    let (authorize, token, profile, scope) = match key {
        "google" => (
            "https://accounts.google.com/o/oauth2/v2/auth",
            "https://oauth2.googleapis.com/token",
            "https://openidconnect.googleapis.com/v1/userinfo",
            "openid profile",
        ),
        "github" => (
            "https://github.com/login/oauth/authorize",
            "https://github.com/login/oauth/access_token",
            "https://api.github.com/user",
            "read:user",
        ),
        "facebook" => (
            "https://www.facebook.com/dialog/oauth",
            "https://graph.facebook.com/oauth/access_token",
            "https://graph.facebook.com/me?fields=id",
            "public_profile",
        ),
        _ => return None,
    };
    let env = |suffix: &str| {
        std::env::var(format!("HALL_PASS_{}_CLIENT_{suffix}", key.to_uppercase()))
            .ok()
            .filter(|s| !s.trim().is_empty())
    };
    Some(Provider {
        id: env("ID")?,
        secret: env("SECRET")?,
        authorize,
        token,
        profile,
        scope,
    })
}
pub async fn options() -> Response {
    let providers: Vec<_> = ["google", "github", "facebook"]
        .into_iter()
        .filter(|s| config(s).is_some())
        .collect();
    ok(json!({"providers":providers,"password":true}))
}
fn uri(app: &App, key: &str) -> String {
    format!("http://{}/auth/{key}/callback", app.host)
}
fn failed() -> Response {
    Redirect::to("/?signin=error").into_response()
}
fn state(key: &str, nonce: &str) -> String {
    URL_SAFE_NO_PAD.encode(digest(&format!("{key}/{nonce}")))
}
pub async fn start(State(app): State<Arc<App>>, Path(key): Path<String>, h: HeaderMap) -> Response {
    let Some(cfg) = config(&key) else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if h.get(header::HOST).and_then(|v| v.to_str().ok()) != Some(&app.host) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(bytes) = random::<32>() else {
        return failed();
    };
    let nonce = URL_SAFE_NO_PAD.encode(bytes);
    let mut params = form_urlencoded::Serializer::new(String::new());
    params.extend_pairs([
        ("client_id", cfg.id.as_str()),
        ("redirect_uri", &uri(&app, &key)),
        ("scope", cfg.scope),
        ("response_type", "code"),
        ("state", &state(&key, &nonce)),
    ]);
    if key != "facebook" {
        params
            .append_pair("code_challenge_method", "S256")
            .append_pair("code_challenge", &URL_SAFE_NO_PAD.encode(digest(&nonce)));
    }
    let mut res = Redirect::to(&format!("{}?{}", cfg.authorize, params.finish())).into_response();
    res.headers_mut().insert(
        header::SET_COOKIE,
        format!("hp_login={nonce}; Path=/auth; HttpOnly; SameSite=Lax; Max-Age=300")
            .parse()
            .unwrap(),
    );
    res
}
fn exchange(
    app: &App,
    cfg: Provider,
    key: &str,
    code: &str,
    nonce: &str,
    old: &str,
) -> Result<Response> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .max_redirects(0)
        .timeout_global(Some(Duration::from_secs(12)))
        .build()
        .into();
    let redirect = uri(app, key);
    let mut form = vec![
        ("client_id", cfg.id.as_str()),
        ("client_secret", &cfg.secret),
        ("code", code),
        ("grant_type", "authorization_code"),
        ("redirect_uri", &redirect),
    ];
    if key != "facebook" {
        form.push(("code_verifier", nonce));
    }
    let mut token = agent
        .post(cfg.token)
        .header("Accept", "application/json")
        .send_form(form)?;
    ensure!(token.status().is_success());
    let body: Value = serde_json::from_str(&token.body_mut().read_to_string()?)?;
    let bearer = body["access_token"].as_str().context("token")?;
    let mut profile = agent
        .get(cfg.profile)
        .header("Authorization", format!("Bearer {bearer}"))
        .header("User-Agent", "Hall-Pass")
        .call()?;
    ensure!(profile.status().is_success());
    let person: Value = serde_json::from_str(&profile.body_mut().read_to_string()?)?;
    let id = match key {
        "github" => person["id"].as_u64().context("id")?.to_string(),
        "google" => person["sub"].as_str().context("sub")?.to_owned(),
        _ => person["id"].as_str().context("id")?.to_owned(),
    };
    ensure!(!id.is_empty());
    let subject = digest(&format!("{}/{id}", cfg.id));
    let mut db = connect(&app.path)?;
    let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let actor = if let Some(name) = lookup(&tx, key, &subject)? {
        name
    } else {
        let name = alias()?;
        tx.execute("INSERT INTO accounts(name,hash) VALUES(?,'')", [&name])?;
        tx.execute(
            "INSERT INTO identities VALUES(?,?,?)",
            (key, subject, &name),
        )?;
        name
    };
    let res = issue_session(
        &tx,
        &actor,
        old,
        Redirect::to("/index.html?resume=1").into_response(),
    )?;
    tx.commit()?;
    Ok(res)
}
pub async fn callback(
    State(app): State<Arc<App>>,
    Path(key): Path<String>,
    h: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
) -> Response {
    let nonce = read_cookie(&h, "hp_login").to_owned();
    let mut res = failed();
    if let (Some(cfg), Some(code)) = (config(&key), query.get("code").cloned())
        && h.get(header::HOST).and_then(|v| v.to_str().ok()) == Some(&app.host)
        && nonce.len() == 43
        && query.get("state") == Some(&state(&key, &nonce))
    {
        let old = session(&h);
        let Ok(_permit) = app.slots.acquire().await else {
            return failed();
        };
        let app = app.clone();
        if let Ok(Ok(result)) =
            tokio::task::spawn_blocking(move || exchange(&app, cfg, &key, &code, &nonce, &old))
                .await
        {
            res = result;
        }
    }
    res.headers_mut().append(
        header::SET_COOKIE,
        "hp_login=; Path=/auth; HttpOnly; SameSite=Lax; Max-Age=0"
            .parse()
            .unwrap(),
    );
    res
}
