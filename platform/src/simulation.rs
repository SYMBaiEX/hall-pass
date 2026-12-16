//! Synthetic learners, isolated temporary database, actual in-process Axum handlers.
use super::*;
use axum::{body::Body, http::Request};
use std::time::Instant;
use tokio::task::JoinSet;
use tower::ServiceExt;

async fn request(router: Router, op: &str, body: Value, cookie: &str) -> (StatusCode, String) {
    let request = Request::post(format!("/api/{op}"))
        .header("host", "pilot.test")
        .header("origin", "http://pilot.test")
        .header("content-type", "application/json")
        .header("cookie", cookie)
        .body(Body::from(body.to_string()))
        .unwrap();
    let response = router.oneshot(request).await.unwrap();
    let cookie = response
        .headers()
        .get("set-cookie")
        .map(|v| v.to_str().unwrap().split(';').next().unwrap().to_owned())
        .unwrap_or_default();
    (response.status(), cookie)
}

fn report(label: &str, mut values: Vec<f64>, start: Instant) {
    let elapsed = start.elapsed().as_secs_f64();
    values.sort_by(f64::total_cmp);
    let p = |n: usize| values[(values.len() * n).div_ceil(100) - 1];
    eprintln!(
        "{label} · {} requests · {elapsed:.2}s · {:.0}/s · ms p50 {:.2} p95 {:.2} p99 {:.2} max {:.2}",
        values.len(),
        values.len() as f64 / elapsed,
        p(50),
        p(95),
        p(99),
        p(100)
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
#[ignore = "opt-in load rehearsal with 5000 fictional local accounts"]
async fn school_day() -> Result<()> {
    let temp = tempfile::tempdir()?;
    let path = temp.path().join("study.db");
    let db = connect(&path)?;
    let state = Arc::new(App {
        path,
        signing: setup(&db)?,
        host: "pilot.test".into(),
        catalog: json!([]),
        slots: tokio::sync::Semaphore::new(8),
        writer: tokio::sync::Mutex::new(()),
    });
    drop(db);
    let router = Router::new()
        .route("/api/{op}", post(api))
        .with_state(state);
    let mut users = Vec::new();
    let mut times = Vec::new();
    let start = Instant::now();
    let mut tasks = JoinSet::new();
    for i in 0..5000 {
        let router = router.clone();
        tasks.spawn(async move {
            let who = format!("pupil-{i}");
            let t = Instant::now();
            let (status, cookie) = request(
                router,
                "register",
                json!({"name":who,"password":URL_SAFE_NO_PAD.encode(random::<24>().unwrap())}),
                "",
            )
            .await;
            assert_eq!(status, StatusCode::OK);
            ((who, cookie), t.elapsed().as_secs_f64() * 1000.)
        });
        if tasks.len() == 16 {
            let (user, timing) = tasks.join_next().await.unwrap()?;
            users.push(user);
            times.push(timing);
        }
    }
    while let Some(result) = tasks.join_next().await {
        let (user, timing) = result?;
        users.push(user);
        times.push(timing);
    }
    assert_eq!(users.len(), 5000);
    report("Register (16 in flight)", times, start);
    for op in ["put", "list"] {
        let start = Instant::now();
        let mut times = Vec::new();
        for burst in users.chunks(100) {
            let mut calls = JoinSet::new();
            for (who, cookie) in burst {
                let router = router.clone();
                let cookie = cookie.clone();
                let v = if op == "put" {
                    json!({"expectedActor":who,"kind":"note","key":"lesson","body":"w".repeat(512),"base":0,"token":"practice-save-1"})
                } else {
                    json!({"expectedActor":who})
                };
                calls.spawn(async move {
                    let now = Instant::now();
                    assert_eq!(request(router, op, v, &cookie).await.0, StatusCode::OK);
                    now.elapsed().as_secs_f64() * 1000.
                });
            }
            while let Some(t) = calls.join_next().await {
                times.push(t?)
            }
        }
        report(op, times, start);
    }
    Ok(())
}
