//! Exercise the real Mac profile format and SQLite store without touching a user's profile.
#![cfg(feature = "desktop")]
use chrono::NaiveDate;
use hall_pass::{
    Module, Profile,
    cloud::{bridge, store},
};
use serde_json::{Value, json};

fn module() -> Module {
    serde_json::from_str(include_str!("../modules/8-org.hallpass.general.json")).unwrap()
}

#[test]
fn local_restart_replay_and_another_device() -> anyhow::Result<()> {
    let mac = tempfile::tempdir()?;
    let other = tempfile::tempdir()?;
    let actor = "a".repeat(64);
    let m = module();
    let first = m.path()[0];
    let mut p = Profile::default();
    let before = p.clone();
    p.submit(
        &m,
        first,
        true,
        NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(),
    );
    p.weekly_goal = 5;
    let ops = bridge::diff(&before, &p);
    assert!(
        ops.iter()
            .any(|op| op["kind"] == "pass" && op["key"] == first.id)
    );
    store::save(mac.path(), &actor, &p, &ops)?;
    drop(p);
    assert!(store::load(mac.path(), &"b".repeat(64))?.is_none());
    let p = store::load(mac.path(), &actor)?.unwrap();
    assert!(p.done(&m, first));
    let (cursor, outbox) = store::pending(mac.path(), &actor)?;
    assert_eq!(cursor, 0);
    assert_eq!(outbox.len(), ops.len());
    let mut replica = Profile::default();
    bridge::apply(&mut replica, &outbox)?;
    bridge::apply(&mut replica, &outbox)?;
    assert!(replica.done(&m, first));
    assert_eq!(replica.xp(), p.xp());
    assert_eq!(replica.weekly_goal, 5);
    let reply = json!({"acked":outbox.iter().map(|op|&op["id"]).collect::<Vec<_>>(),"rejected":[],"changes":outbox,"cursor":7,"more":false});
    store::commit(mac.path(), &actor, &p, &reply)?;
    let mut pulled = reply.clone();
    pulled["acked"] = json!([]);
    store::commit(other.path(), &actor, &replica, &pulled)?;
    for db in [mac.path(), other.path()] {
        assert_eq!(store::pending(db, &actor)?, (7, Vec::<Value>::new()));
        assert!(store::load(db, &actor)?.unwrap().done(&m, first));
    }
    Ok(())
}

#[test]
fn native_legacy_profile_stays_local_until_merge() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("progress.json");
    let mut p = Profile {
        name: "Local student".into(),
        ..Default::default()
    };
    p.notes.insert("scratch".into(), "Private note".into());
    p.save(&file)?;
    let original = std::fs::read(&file)?;
    store::save(temp.path(), "local", &Profile::load(&file)?, &[])?;
    let local = store::load(temp.path(), "local")?.unwrap();
    assert_eq!(local.notes, p.notes);
    assert!(store::pending(temp.path(), "local")?.1.is_empty());
    assert!(store::load(temp.path(), &"a".repeat(64))?.is_none());
    assert_eq!(std::fs::read(&file)?, original);
    Ok(())
}

/// Opt-in only. The test signs in with the loopback IdP, exercises the actual
/// Keychain item for the local development origin and revokes it on exit.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "requires scripts/cloud-dev.mjs --test-idp and an empty local development account slot"]
fn browser_and_native_session() -> anyhow::Result<()> {
    use hall_pass::cloud::transport;
    anyhow::ensure!(matches!(
        std::env::var("HP_ORIGIN").as_deref(),
        Ok("http://127.0.0.1:7402" | "http://127.0.0.1:17402")
    ));
    anyhow::ensure!(transport::current()?.is_none());
    let account = transport::login()?;
    struct SignOut;
    impl Drop for SignOut {
        fn drop(&mut self) {
            let _ = transport::logout();
        }
    }
    let guard = SignOut;
    anyhow::ensure!(account.email == "local-test-user@hallpasslabs.test");
    let actor = &account.actor;
    assert_eq!(transport::current()?.unwrap().actor, *actor);
    let temp = tempfile::tempdir()?;
    let mut profile = Profile::default();
    let initial = transport::sync(actor, 0, &[])?;
    bridge::apply(&mut profile, initial["changes"].as_array().unwrap())?;
    store::save(temp.path(), actor, &profile, &[])?;
    store::commit(temp.path(), actor, &profile, &initial)?;
    if std::env::var_os("HP_TEST_OFFLINE_HANDOFF").is_some() {
        assert_eq!(
            profile.weekly_goal, 3,
            "expected the browser's offline edit"
        );
    }
    let before = profile.clone();
    profile.weekly_goal = if before.weekly_goal == 4 { 6 } else { 4 };
    let ops = bridge::diff(&before, &profile);
    assert_eq!(ops.len(), 1);
    store::save(temp.path(), actor, &profile, &ops)?;
    let (cursor, queue) = store::pending(temp.path(), actor)?;
    assert_eq!(queue, ops);
    assert_eq!(account.provider, transport::Provider::Oidc);
    transport::post("/api/auth/sign-out", &json!({"actor":actor}))?;
    let expired = transport::sync(actor, cursor, &queue).unwrap_err();
    assert!(expired.is::<transport::SignInRequired>());
    let resumed = transport::login_for(
        &transport::LoginAttempt::default(),
        Some((actor, account.provider)),
    )?;
    assert_eq!(resumed.actor, *actor);
    assert_eq!(resumed.provider, account.provider);
    assert_eq!(store::pending(temp.path(), actor)?.1, queue);
    let reply = transport::sync(actor, cursor, &queue)?;
    assert_eq!(reply["acked"][0], ops[0]["id"]);
    store::commit(temp.path(), actor, &profile, &reply)?;
    assert!(store::pending(temp.path(), actor)?.1.is_empty());
    let second = transport::sync(actor, 0, &[])?;
    let mut fresh = Profile::default();
    bridge::apply(&mut fresh, second["changes"].as_array().unwrap())?;
    assert_eq!(fresh.weekly_goal, profile.weekly_goal);
    drop(guard);
    assert!(transport::current()?.is_none());
    Ok(())
}

#[test]
fn draft_base_survives_restarts_and_tracks_unsent_edits() -> anyhow::Result<()> {
    let tmp = tempfile::tempdir()?;
    let actor = &"c".repeat(64);
    let p = Profile::default();
    let op = |id: &str| json!({"kind":"draft","id":id,"key":"lesson","value":{"text":id,"exerciseId":"exercise","revision":"revision"},"at":123});
    let first = "11111111111111111111111111111111";
    let next = "22222222222222222222222222222222";
    let last = "33333333333333333333333333333333";
    store::commit(
        tmp.path(),
        actor,
        &p,
        &json!({"acked":[],"cursor":1,"changes":[op(first)],"rejected":[]}),
    )?;
    store::save(tmp.path(), actor, &p, &[op(next)])?;
    store::save(tmp.path(), actor, &p, &[op(last)])?;
    let (_, queue) = store::pending(tmp.path(), actor)?;
    assert_eq!(queue[0]["value"]["base"], first);
    assert_eq!(queue[1]["value"]["base"], next);
    Ok(())
}

#[test]
fn replay_protects_later_batches_and_edits_during_a_request() -> anyhow::Result<()> {
    let temp = tempfile::tempdir()?;
    let actor = &"d".repeat(64);
    let m = module();
    let lesson = m.path()[0];
    let credit = m.credit(lesson);
    let mut p = Profile::default();
    let mut ops = (0..32)
        .map(|n| {
            json!({
                "kind":"pref","id":format!("{n:032x}"),"key":"large","value":n%2==0,"at":n
            })
        })
        .collect::<Vec<_>>();
    p.drafts.insert(credit.clone(), "local".into());
    ops.extend(bridge::diff(&Profile::default(), &p));
    assert_eq!(ops.len(), 33);
    store::save(temp.path(), actor, &p, &ops)?;
    let (_, sent) = store::pending(temp.path(), actor)?;
    assert_eq!(sent, ops[..32]);
    let before = p.clone();
    p.weekly_goal = 6;
    let edit = bridge::diff(&before, &p);
    store::save(temp.path(), actor, &p, &edit)?;
    let mut remote = Profile {
        large: true,
        weekly_goal: 2,
        ..Default::default()
    };
    remote.drafts.insert(credit.clone(), "old".into());
    let reply = json!({
        "cursor":33,"acked":sent.iter().map(|op|&op["id"]).collect::<Vec<_>>(),
        "changes":bridge::diff(&Profile::default(), &remote),"more":false,"rejected":[]
    });
    let changes = store::replayable_changes(temp.path(), actor, &reply)?;
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["key"], "large");
    bridge::apply(&mut p, &changes)?;
    store::commit(temp.path(), actor, &p, &reply)?;
    let reloaded = store::load(temp.path(), actor)?.unwrap();
    assert_eq!(reloaded.drafts[&credit], "local");
    assert_eq!(reloaded.weekly_goal, 6);
    assert!(reloaded.large);
    let (cursor, remaining) = store::pending(temp.path(), actor)?;
    assert_eq!(cursor, 33);
    assert_eq!(remaining.len(), 2);
    assert_eq!(remaining[0]["id"], ops[32]["id"]);
    assert_eq!(remaining[1], edit[0]);
    Ok(())
}
