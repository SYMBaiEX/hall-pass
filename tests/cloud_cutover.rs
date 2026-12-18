//! Driven only by scripts/test-cloud-cutover.cjs against the loopback fixture.
//! The two processes exchange rendezvous markers and learner-visible totals,
//! never credentials. Every replay opens a new connection to the on-disk store.
#![cfg(all(feature = "desktop", target_os = "macos"))]
use anyhow::{Result, ensure};
use hall_pass::{
    Module, Profile,
    achievements::Journey,
    cloud::{bridge, store, transport},
    today,
};
use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    time::{Duration, Instant},
};

fn exchange(dir: &Path, actor: &str) -> Result<Profile> {
    let current = store::load(dir, actor)?.unwrap_or_default();
    store::save(dir, actor, &current, &[])?;
    let (cursor, pending) = store::pending(dir, actor)?;
    let reply = transport::sync(actor, cursor, &pending)?;
    assert_eq!(reply["more"], false);
    assert_eq!(reply["rejected"], json!([]));
    let next = store::replay_profile(dir, actor, &current, &reply)?;
    store::commit(dir, actor, &next, &reply)?;
    assert!(store::pending(dir, actor)?.1.is_empty());
    assert_eq!(store::rejected_count(dir, actor)?, 0);
    Ok(next)
}

fn signal(dir: &Path, phase: &str, wait: &str) -> Result<()> {
    fs::write(dir.join(phase), "")?;
    let start = Instant::now();
    while !dir.join(wait).exists() {
        ensure!(!dir.join("abort").exists(), "browser drill aborted");
        ensure!(start.elapsed().as_secs() < 45, "waiting for {wait}");
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

fn summary(p: &Profile, m: &Module) -> Value {
    let j = Journey::from_profile(p, today());
    json!({
        "draft": p.drafts[&m.credit(m.path()[0])],
        "next": m.ordered().find(|l| !p.done(m, l)).unwrap().id,
        "goal": p.weekly_goal,
        "xp": p.xp(),
        "stars": j.stars,
        "rank": j.rank,
        "quests": j.quests.map(|quest| quest.count),
        "medals": j.medals.tracks.map(|track| [track.count, track.earned()]),
    })
}

#[test]
#[ignore = "requires scripts/test-cloud-cutover.cjs, isolated local IdP and empty development account"]
fn offline_cutover() -> Result<()> {
    ensure!(std::env::var("HP_ORIGIN")? == "http://127.0.0.1:17402");
    let root = std::env::var("HP_TEST_CUTOVER")?;
    let control = Path::new(&root);
    let db = tempfile::tempdir()?;
    let dir = db.path();
    let m: Module = serde_json::from_str(include_str!(
        "../marketplace/packages/org.hallpass.general.json"
    ))?;
    let lesson = m.path()[0];
    let key = m.credit(lesson);
    ensure!(transport::current()?.is_none());
    let account = transport::login()?;
    struct Logout;
    impl Drop for Logout {
        fn drop(&mut self) {
            let _ = transport::logout();
        }
    }
    let guard = Logout;
    ensure!(account.email == "local-test-user@hallpasslabs.test");
    let actor = &account.actor;
    let initial = exchange(dir, actor)?;
    assert!(initial.completed.is_empty());
    let mut p = initial.clone();
    assert_eq!(p.submit(&m, lesson, false, today()), 0);
    assert_eq!(p.submit(&m, lesson, true, today()), lesson.exercise.xp);
    p.weekly_goal = 6;
    p.set_draft(&m, lesson, "902".into());
    store::save(dir, actor, &p, &bridge::diff(&initial, &p))?;
    let (cursor, queue) = store::pending(dir, actor)?;
    assert!(queue.iter().any(|op| op["kind"] == "draft"));
    signal(control, "queued", "paused")?;
    let paused = transport::sync(actor, cursor, &queue).unwrap_err();
    assert_eq!(
        paused.downcast_ref::<transport::SyncHold>(),
        Some(&transport::SyncHold::RetryAfter(60))
    );
    assert_eq!(store::pending(dir, actor)?, (cursor, queue));
    let cancelled = transport::LoginAttempt::default();
    assert!(cancelled.cancel());
    assert!(transport::login_for(&cancelled, Some((actor, account.provider))).is_err());
    assert_eq!(transport::current()?.unwrap().actor, *actor);
    signal(control, "paused-on-mac", "mac-online")?;
    exchange(dir, actor)?;
    signal(control, "sent", "both-online")?;
    let conflict = exchange(dir, actor)?;
    assert_eq!(conflict.draft_conflicts.len(), 1);
    let alternate = conflict.draft_conflicts.values().next().unwrap();
    assert_ne!(conflict.drafts[&key], alternate.text);
    assert!(["901", "902"].contains(&alternate.text.as_str()));
    signal(control, "review", "resolved")?;
    let final_profile = exchange(dir, actor)?;
    assert!(final_profile.draft_conflicts.is_empty());
    assert_eq!(final_profile.weekly_goal, 6);
    assert_eq!(final_profile.drafts[&key], "901");
    assert_eq!(final_profile.xp(), lesson.exercise.xp as usize);
    assert_eq!(final_profile.daily_stars(today()), 1);
    let expected = summary(&final_profile, &m);
    let idle = exchange(dir, actor)?;
    assert_eq!(summary(&idle, &m), expected);
    assert!(
        Journey::from_profile(&idle, today())
            .milestones(&Journey::from_profile(&final_profile, today()), "Wisp")
            .is_empty()
    );
    let fresh = tempfile::tempdir()?;
    let restored = exchange(fresh.path(), actor)?;
    assert_eq!(summary(&restored, &m), expected);
    assert!(restored.draft_conflicts.is_empty());
    fs::write(control.join("native.json"), expected.to_string())?;
    drop(guard);
    assert!(transport::current()?.is_none());
    Ok(())
}
