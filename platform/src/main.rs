//! Local demonstration only. Personal practice stays usable without this binary.
mod evidence;
mod guardian;
mod practice;
mod room;
mod signon;

use anyhow::{Context, Result, ensure};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, password_hash::SaltString};
use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, Path, State},
    http::{HeaderMap, StatusCode, header},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, get_service, post},
};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use ed25519_dalek::SigningKey;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    path::PathBuf,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tower_http::services::{ServeDir, ServeFile};

struct App {
    path: PathBuf,
    host: String,
    signing: SigningKey,
    catalog: Value,
    slots: tokio::sync::Semaphore,
    writer: tokio::sync::Mutex<()>,
}
fn random<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|_| anyhow::anyhow!("random source unavailable"))?;
    Ok(bytes)
}
fn digest(raw: &str) -> Vec<u8> {
    Sha256::digest(raw).to_vec()
}
fn connect(path: &PathBuf) -> Result<Connection> {
    let db = Connection::open(path)?;
    db.busy_timeout(Duration::from_secs(5))?;
    db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA synchronous=FULL;")?;
    Ok(db)
}
fn setup(db: &Connection) -> Result<SigningKey> {
    db.execute_batch("PRAGMA journal_mode=WAL;
      CREATE TABLE IF NOT EXISTS accounts(name TEXT PRIMARY KEY,hash TEXT NOT NULL,teacher INTEGER NOT NULL DEFAULT 0);
      CREATE TABLE IF NOT EXISTS identities(provider TEXT, subject BLOB, actor TEXT UNIQUE REFERENCES accounts(name), PRIMARY KEY(provider,subject));
      CREATE TABLE IF NOT EXISTS sessions(digest BLOB PRIMARY KEY,actor TEXT REFERENCES accounts(name),expires INTEGER);
      CREATE TABLE IF NOT EXISTS demo_key(id INTEGER PRIMARY KEY,seed BLOB NOT NULL);
      CREATE TABLE IF NOT EXISTS awards(review TEXT PRIMARY KEY, teacher TEXT,learner TEXT, record TEXT);")?;
    practice::setup(db)?;
    guardian::setup(db)?;
    room::setup(db)?;
    evidence::setup(db)?;
    db.execute(
        "INSERT OR IGNORE INTO demo_key VALUES(1,?)",
        [random::<32>()?],
    )?;
    Ok(SigningKey::from_bytes(&db.query_row(
        "SELECT seed FROM demo_key WHERE id=1",
        [],
        |r| r.get(0),
    )?))
}
fn response(code: StatusCode, data: Value) -> Response {
    (code, Json(data)).into_response()
}
fn ok(data: Value) -> Response {
    Json(data).into_response()
}
fn cookie(mut res: Response, value: &str, age: u32) -> Response {
    res.headers_mut().insert(
        header::SET_COOKIE,
        format!("hp_portal={value}; HttpOnly; SameSite=Lax; Path=/; Max-Age={age}")
            .parse()
            .unwrap(),
    );
    res
}
fn session(h: &HeaderMap) -> String {
    signon::read_cookie(h, "hp_portal").to_owned()
}
fn clock() -> Result<i64> {
    Ok(SystemTime::now().duration_since(UNIX_EPOCH)?.as_secs() as i64)
}
fn owner(db: &Connection, session: &str, now: i64) -> Result<Option<(String, bool)>> {
    Ok(db.query_row(
        "SELECT actor, teacher FROM sessions JOIN accounts ON actor=name WHERE digest=? AND expires>?",
        (digest(session), now), |r| Ok((r.get(0)?, r.get(1)?))
    ).optional()?)
}
fn issue_session(db: &Connection, name: &str, old: &str, res: Response) -> Result<Response> {
    let token = URL_SAFE_NO_PAD.encode(random::<32>()?);
    let now = clock()?;
    db.execute(
        "DELETE FROM sessions WHERE expires<=? OR digest=?",
        (now, digest(old)),
    )?;
    db.execute(
        "INSERT INTO sessions VALUES(?,?,?)",
        (digest(&token), name, now + 28800),
    )?;
    Ok(cookie(res, &token, 28800))
}
fn run(app: &App, op: &str, session: &str, v: Value) -> Result<Response> {
    let mut db = connect(&app.path)?;
    let now = clock()?;
    let string = |field: &str| v[field].as_str().context("required");
    if op == "request-access" {
        let email = signon::email(string("email")?)?.context("email")?;
        let interest = string("interest")?;
        ensure!(matches!(
            interest,
            "student" | "self-host" | "cloud" | "general"
        ));
        db.execute_batch("CREATE TABLE IF NOT EXISTS access_requests (email_digest BLOB PRIMARY KEY, interest TEXT, created_at INTEGER)")?;
        db.execute(
            "INSERT OR IGNORE INTO access_requests VALUES (?,?,?)",
            (&email, interest, now),
        )?;
        return Ok(ok(json!({"ok":true,"pilot":true})));
    }
    if matches!(op, "register" | "login") {
        let supplied = string("name")?;
        let password = string("password")?;
        let identity = signon::email(supplied)?;
        let name = if let Some(ref subject) = identity {
            if op == "register" {
                signon::alias()?
            } else {
                signon::lookup(&db, "email", subject)?.context("login")?
            }
        } else {
            ensure!(
                (3..=32).contains(&supplied.len())
                    && supplied
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
            );
            supplied.to_owned()
        };
        ensure!((12..=128).contains(&password.len()));
        let alg = Argon2::default();
        if op == "register" {
            let salt = SaltString::encode_b64(&random::<16>()?)
                .ok()
                .context("salt")?;
            let hash = alg
                .hash_password(password.as_bytes(), &salt)
                .ok()
                .context("hash")?
                .to_string();
            let tx = db.transaction()?;
            tx.execute("INSERT INTO accounts(name,hash) VALUES(?,?)", (&name, hash))?;
            if let Some(subject) = identity {
                tx.execute(
                    "INSERT INTO identities VALUES('email',?,?)",
                    (subject, &name),
                )?;
            }
            tx.commit()?;
        } else {
            let hash: String =
                db.query_row("SELECT hash FROM accounts WHERE name=?", [&name], |r| {
                    r.get(0)
                })?;
            alg.verify_password(
                password.as_bytes(),
                &PasswordHash::new(&hash).ok().context("hash")?,
            )
            .ok()
            .context("login")?;
        }
        return issue_session(&db, &name, session, ok(json!({"name":name})));
    }
    if op == "logout" {
        db.execute("DELETE FROM sessions WHERE digest=?", [digest(session)])?;
        return Ok(cookie(ok(json!(true)), "", 0));
    }
    let session_owner = owner(&db, session, now)?;
    let Some((name, teacher)) = session_owner else {
        return Ok(response(StatusCode::UNAUTHORIZED, json!("Sign in again.")));
    };
    let actor = name.as_str();
    // Never apply a stale tab's work to a newly signed-in account.
    if op != "me" && v["expectedActor"] != actor {
        return Ok(response(
            StatusCode::UNAUTHORIZED,
            json!("Account changed."),
        ));
    }
    let result = match op {
        "me" => json!({"name":name,"teacher":teacher}),
        "list" => practice::list(&db, actor)?,
        "put" => match practice::put(&mut db, actor, &v)? {
            Some(n) => json!({"revision":n}),
            None => {
                return Ok(response(
                    StatusCode::CONFLICT,
                    json!("Changed elsewhere. Compare both copies again."),
                ));
            }
        },
        "invite" => {
            let code = URL_SAFE_NO_PAD.encode(random::<18>()?);
            guardian::invite(&db, actor, &code, now)?;
            json!(code)
        }
        "accept" => {
            guardian::accept(&db, actor, string("code")?, now)?;
            json!(true)
        }
        "remove" => {
            guardian::revoke(&db, actor, string("viewer")?)?;
            json!(true)
        }
        "summary" => {
            let tx = db.transaction()?;
            let mut rows = Vec::new();
            for learner in guardian::learners(&tx, actor)? {
                let n:i64=tx.query_row("SELECT count(*) FROM items WHERE owner=? AND kind='progress' AND body!='null' AND json_extract(body,'$.status')!='retry'",[&learner],|r|r.get(0))?;
                rows.push(json!({"learner":learner,"practiced":n}));
            }
            json!({"viewers":guardian::viewers(&tx,actor)?,"summaries":rows})
        }
        "rooms" | "assign" | "review" | "submit" => {
            if op == "assign" {
                let lesson = string("lesson")?;
                ensure!(
                    app.catalog
                        .as_array()
                        .unwrap()
                        .iter()
                        .flat_map(|m| m["courses"].as_array().unwrap())
                        .flat_map(|c| c["chapters"].as_array().unwrap())
                        .flat_map(|c| c["lessons"].as_array().unwrap())
                        .any(|l| l["id"] == lesson)
                );
            }
            let tx = db.transaction_with_behavior(if op == "rooms" {
                TransactionBehavior::Deferred
            } else {
                TransactionBehavior::Immediate
            })?;
            let out = room::run(&tx, actor, op, &v)?;
            tx.commit()?;
            out
        }
        "issue" => {
            ensure!(teacher);
            let tx = db.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let (learner, lesson, review) =
                room::approved(&tx, actor, v["id"].as_i64().context("assignment")?)?;
            let subject = URL_SAFE_NO_PAD.encode(digest(&format!("{learner}/{review}")));
            let record = evidence::issue(&tx, &app.signing, &subject, &lesson, &review)?;
            tx.execute(
                "INSERT OR IGNORE INTO awards VALUES(?,?,?,?)",
                (review, actor, learner, record.to_string()),
            )?;
            tx.commit()?;
            record
        }
        "awards" => {
            let mut stmt =
                db.prepare("SELECT record FROM awards WHERE learner=?1 OR teacher=?1")?;
            let mut records = Vec::new();
            for row in stmt.query_map([actor], |r| r.get::<_, String>(0))? {
                let record = serde_json::from_str(&row?)?;
                records.push(json!({"record":record,"valid":evidence::verify(&db,&app.signing.verifying_key(),&record)?}));
            }
            json!(records)
        }
        "withdraw" => {
            ensure!(teacher);
            let record = &v["record"];
            let owned: bool = db.query_row(
                "SELECT EXISTS(SELECT 1 FROM awards WHERE teacher=? AND record=?)",
                (actor, record.to_string()),
                |r| r.get(0),
            )?;
            ensure!(owned);
            evidence::revoke(&db, record["id"].as_str().context("id")?)?;
            json!(true)
        }
        "verify" => json!(evidence::verify(
            &db,
            &app.signing.verifying_key(),
            &v["record"]
        )?),
        _ => return Ok(StatusCode::NOT_FOUND.into_response()),
    };
    Ok(ok(result))
}
async fn api(
    State(app): State<Arc<App>>,
    Path(op): Path<String>,
    h: HeaderMap,
    Json(v): Json<Value>,
) -> Response {
    if h.get("host").and_then(|x| x.to_str().ok()) != Some(app.host.as_str())
        || h.get("origin").and_then(|x| x.to_str().ok())
            != Some(format!("http://{}", app.host).as_str())
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let session = session(&h);
    // Queue mutations in arrival order instead of letting writers race SQLite busy retries.
    let _write = if matches!(
        op.as_str(),
        "put"
            | "review"
            | "assign"
            | "submit"
            | "invite"
            | "accept"
            | "remove"
            | "issue"
            | "withdraw"
    ) {
        Some(app.writer.lock().await)
    } else {
        None
    };
    let Ok(_permit) = app.slots.acquire().await else {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    };
    let app = app.clone();
    let mut res = match tokio::task::spawn_blocking(move || run(&app, &op, &session, v)).await {
        Ok(Ok(r)) => r,
        _ => response(
            StatusCode::BAD_REQUEST,
            json!("Could not complete this request. Check your details and refresh."),
        ),
    };
    res.headers_mut()
        .insert(header::CACHE_CONTROL, "no-store".parse().unwrap());
    res
}
#[tokio::main]
async fn main() -> Result<()> {
    let path = PathBuf::from(
        std::env::var_os("HALL_PASS_DB").unwrap_or_else(|| ".build/connected/pilot.sqlite".into()),
    );
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?
    }
    let db = connect(&path)?;
    let signing = setup(&db)?;
    if let Some(name) = std::env::args().nth(1) {
        ensure!(
            name == "teacher",
            "Usage: hall-pass-platform [teacher alias]"
        );
        let actor = std::env::args()
            .nth(2)
            .context("Expected an existing alias")?;
        ensure!(
            db.execute("UPDATE accounts SET teacher=1 WHERE name=?", [actor])? == 1,
            "Unknown alias"
        );
        return Ok(());
    }
    drop(db);
    let site = PathBuf::from("website/.study");
    let catalog = serde_json::from_slice(
        &std::fs::read(site.join("data/catalog.json"))
            .context("Run sh website/sync.sh from the repository root")?,
    )?;
    let listener = tokio::net::TcpListener::bind((
        "127.0.0.1",
        std::env::var("HALL_PASS_PORT")
            .unwrap_or("7401".into())
            .parse::<u16>()?,
    ))
    .await?;
    let host = listener.local_addr()?.to_string();
    println!("Fictional accounts only · http://{host}");
    let state = Arc::new(App {
        path,
        host,
        signing,
        catalog,
        slots: tokio::sync::Semaphore::new(8),
        writer: tokio::sync::Mutex::new(()),
    });
    let guest = std::fs::read_to_string("website/public/index.html")?;

    let mut private = Router::new()
        .route("/study", get(|| async { Redirect::to("/") }))
        .route("/study/", get(|| async { Redirect::to("/") }))
        .route("/study/index.html", get(|| async { Redirect::to("/") }))
        .nest_service("/data", ServeDir::new(site.join("data")))
        .nest_service("/media", ServeDir::new(site.join("media")));
    for file in ["desk.js", "desk.css", "school.js", "transfer.js"] {
        private = private.route_service(
            &format!("/study/{file}"),
            get_service(ServeFile::new(format!("platform/web/{file}"))),
        );
    }
    for f in std::fs::read_dir(&site)? {
        let file = f?.path();
        if matches!(
            file.extension().and_then(|s| s.to_str()),
            Some("css" | "js")
        ) && !PathBuf::from("website/public")
            .join(file.file_name().unwrap())
            .exists()
        {
            private = private.route_service(
                &format!("/{}", file.file_name().unwrap().to_str().unwrap()),
                get_service(ServeFile::new(file)),
            );
        }
    }
    for page in ["", "learn", "curriculum", "certificates", "desktop"] {
        let html = if page.is_empty() {
            std::fs::read_to_string("platform/web/index.html")?
        } else {
            std::fs::read_to_string(site.join(format!("{page}.html")))?.replacen(
                "<body>",
                "<body data-pilot>",
                1,
            )
        };
        let view = get(
            move |axum::Extension(actor): axum::Extension<String>| async move {
                Html(html.replacen("<body ", &format!("<body data-actor=\"{actor}\" "), 1))
            },
        );
        private = private.route(&format!("/{page}"), view.clone());
        if !page.is_empty() {
            private = private.route(&format!("/{page}.html"), view);
        }
    }
    let mut router = private
        .route_layer(axum::middleware::from_fn_with_state(state.clone(), gate))
        .route("/api/{op}", post(api))
        .route("/sign-in", get(|| async { Redirect::to("/?signin=1") }))
        .route("/auth/options", get(signon::options))
        .route("/auth/{provider}/start", get(signon::start))
        .route("/auth/{provider}/callback", get(signon::callback));
    // Match the hosted clean URLs without changing the pilot's session-gated routes.
    for directory in ["website/public", "website/public/blog"] {
        for entry in std::fs::read_dir(directory)? {
            let file = entry?.path();
            if file.extension().and_then(|ext| ext.to_str()) != Some("html") {
                continue;
            }
            let path = file.strip_prefix("website/public")?.with_extension("");
            let route = path.to_string_lossy().replace('\\', "/");
            if !matches!(route.as_str(), "index" | "desktop" | "sign-in") {
                router =
                    router.route_service(&format!("/{route}"), get_service(ServeFile::new(file)));
            }
        }
    }
    for f in std::fs::read_dir("website/public/media")? {
        let file = f?.path();
        router = router.route_service(
            &format!("/media/{}", file.file_name().unwrap().to_str().unwrap()),
            get_service(ServeFile::new(file)),
        );
    }
    axum::serve(
        listener,
        router
            .fallback_service(ServeDir::new("website/public"))
            .layer(DefaultBodyLimit::max(128 * 1024))
            .layer(axum::middleware::from_fn_with_state(
                state.clone(),
                portal_headers,
            ))
            .layer(axum::Extension(Arc::new(guest)))
            .with_state(state),
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod simulation;

async fn portal_headers(
    State(app): State<Arc<App>>,
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let host = req
        .headers()
        .get(header::HOST)
        .and_then(|v| v.to_str().ok());
    if host == Some(&app.host.replace("127.0.0.1", "localhost"))
        && matches!(
            *req.method(),
            axum::http::Method::GET | axum::http::Method::HEAD
        )
    {
        let path = req.uri().path_and_query().map_or("/", |s| s.as_str());
        return Redirect::to(&format!("http://{}{path}", app.host)).into_response();
    }
    if host != Some(&app.host) {
        return StatusCode::FORBIDDEN.into_response();
    }
    let mut res = next.run(req).await;
    res.headers_mut()
        .insert(header::CACHE_CONTROL, "private, no-store".parse().unwrap());
    res.headers_mut()
        .insert(header::REFERRER_POLICY, "no-referrer".parse().unwrap());
    res
}
async fn gate(
    State(app): State<Arc<App>>,
    axum::Extension(landing): axum::Extension<Arc<String>>,
    mut req: axum::extract::Request,
    next: axum::middleware::Next,
) -> Response {
    let token = session(req.headers());
    if !token.is_empty() {
        let check =
            tokio::task::spawn_blocking(move || owner(&connect(&app.path)?, &token, clock()?))
                .await;
        if let Ok(Ok(Some((actor, _)))) = check {
            req.extensions_mut().insert(actor);
            return next.run(req).await;
        }
    }
    match req.uri().path().trim_end_matches(".html") {
        "/" => Html(landing.as_str().to_owned()).into_response(),
        "/learn" | "/curriculum" | "/desktop" | "/certificates" | "/study" | "/study/"
        | "/study/index" => {
            let url = form_urlencoded::Serializer::new(String::new())
                .append_pair("signin", "1")
                .append_pair("next", &req.uri().to_string())
                .finish();
            Redirect::to(&format!("/?{url}")).into_response()
        }
        _ => StatusCode::UNAUTHORIZED.into_response(),
    }
}
