//! Exercise the real Mac profile format and SQLite store without touching a user's profile.
#![cfg(feature = "desktop")]
use chrono::NaiveDate;
use hall_pass::{
    Module, Profile,
    cloud::{bridge, store},
};
use serde_json::{Value, json};

fn module() -> Module {
    serde_json::from_str(include_str!(
        "../marketplace/packages/org.hallpass.general.json"
    ))
    .unwrap()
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
fn native_device_profile_stays_local_until_merge() -> anyhow::Result<()> {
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
    // Exercise the same native login against an isolated, unsubscribed
    // profile. A billing hold must leave both the session and edit intact.
    if std::env::var_os("HP_TEST_BILLING_HOLD").is_some() {
        let before = profile.clone();
        profile.weekly_goal = if before.weekly_goal == 4 { 6 } else { 4 };
        let ops = bridge::diff(&before, &profile);
        assert_eq!(ops.len(), 1);
        store::save(temp.path(), actor, &profile, &ops)?;
        let (cursor, queue) = store::pending(temp.path(), actor)?;
        let err = transport::sync(actor, cursor, &queue).unwrap_err();
        assert!(matches!(
            err.downcast_ref::<transport::SyncHold>(),
            Some(transport::SyncHold::SubscriptionRequired)
        ));
        assert_eq!(store::pending(temp.path(), actor)?, (cursor, ops));
        assert_eq!(transport::current()?.unwrap().actor, *actor);
        drop(guard);
        assert!(transport::current()?.is_none());
        return Ok(());
    }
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

#[test]
fn export_and_clear_are_scoped_and_pending_work_is_protected() -> anyhow::Result<()> {
    let dir = tempfile::tempdir()?;
    let (a, b) = ("a".repeat(64), "b".repeat(64));
    let mut first = Profile::default();
    first
        .notes
        .insert("device".into(), "private account A".into());
    let second = Profile {
        weekly_goal: 6,
        ..Default::default()
    };
    let edits = bridge::diff(&Profile::default(), &second);
    store::save(dir.path(), &a, &first, &[])?;
    store::save(dir.path(), &b, &second, &edits)?;
    let export = store::export_account(dir.path(), &b, &second)?;
    assert!(!export.contains("private account A"));
    assert!(export.contains(edits[0]["id"].as_str().unwrap()));
    assert!(store::clear_account(dir.path(), &b).is_err());
    assert!(store::clear_account(dir.path(), "local").is_err());
    store::clear_account(dir.path(), &a)?;
    assert!(store::load(dir.path(), &a)?.is_none());
    assert_eq!(store::load(dir.path(), &b)?, Some(second));
    assert_eq!(store::pending(dir.path(), &b)?.1, edits);
    Ok(())
}

// Exercise the production JS reducer and pager in memory, without credentials,
// network access or a standalone mock of their retention rules.
fn gateway(state: &mut Value, cursor: u64, ops: &[Value]) -> anyhow::Result<Value> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut child = Command::new("node")
        .args([
            "--input-type=module",
            "-e",
            r#"
        import fs from 'node:fs'
        import {testing} from './website/server/sync.js'
        const {state, cursor, ops} = JSON.parse(fs.readFileSync(0,'utf8'))
        const index = testing.indexCatalog(JSON.parse(fs.readFileSync(process.env.HP_SYNC_KEYS,'utf8')))
        const plan = testing.applyBatch(state,ops,index,undefined,cursor)
        const {acked,rejected,draftResults} = plan
        process.stdout.write(JSON.stringify({state:plan.state,reply:{
            ...testing.pageChanges(plan.state, cursor),acked,rejected,draftResults,
            resolvedConflictIds:plan.state.resolved,provider:'google'
        }}))
    "#,
        ])
        .env("HP_SYNC_KEYS", concat!(env!("OUT_DIR"), "/sync.json"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    child.stdin.take().unwrap().write_all(&serde_json::to_vec(
        &json!({"state":state,"cursor":cursor,"ops":ops}),
    )?)?;
    let out = child.wait_with_output()?;
    anyhow::ensure!(out.status.success(), "gateway reducer failed");
    let mut result: Value = serde_json::from_slice(&out.stdout)?;
    *state = result["state"].take();
    let reply = result["reply"].take();
    assert_eq!(reply["rejected"], json!([]));
    Ok(reply)
}

#[test]
#[ignore = "requires Node.js for the actual gateway reducer"]
fn edit_before_next_page_builds_on_the_accepted_draft() -> anyhow::Result<()> {
    let home = tempfile::tempdir()?;
    let dir = home.path();
    let actor = &"c".repeat(64);
    let m = module();
    let mut state = Value::Null;
    let mut profile = Profile::default();
    // Three edits fit a 256 KiB request but only two fit a 192 KiB page.
    for lesson in &m.path()[..3] {
        profile
            .drafts
            .insert(m.credit(lesson), "a".repeat(68 * 1024));
    }
    let edits = bridge::diff(&Profile::default(), &profile);
    store::save(dir, actor, &profile, &edits)?;
    let (_, batch) = store::pending(dir, actor)?;
    assert_eq!(batch.len(), 3);
    let page = gateway(&mut state, 0, &batch)?;
    assert_eq!(page["changes"].as_array().unwrap().len(), 2);
    assert_eq!(page["more"], true);
    let applied = store::replay_profile(dir, actor, &profile, &page)?;
    store::commit(dir, actor, &applied, &page)?;

    let saved = store::load(dir, actor)?.unwrap();
    let mut next = saved.clone();
    let lesson = m
        .path()
        .into_iter()
        .find(|l| l.id == batch[2]["key"])
        .unwrap();
    next.drafts.insert(m.credit(lesson), "finished".into());
    store::save(dir, actor, &next, &bridge::diff(&saved, &next))?;
    let (cursor, edits) = store::pending(dir, actor)?;
    assert_eq!(edits[0]["value"]["base"], batch[2]["id"]);
    let page = gateway(&mut state, cursor, &edits)?;
    assert_eq!(page["draftResults"][0]["conflictId"], "");
    assert_eq!(page["more"], false);
    let applied = store::replay_profile(dir, actor, &next, &page)?;
    store::commit(dir, actor, &applied, &page)?;
    assert_eq!(store::load(dir, actor)?.unwrap(), next);
    Ok(())
}

#[test]
#[ignore = "requires Node.js for the actual gateway reducer"]
fn gateway_compaction_reconnect_resolution_and_restart() -> anyhow::Result<()> {
    let actor = &"a".repeat(64);
    let m = module();
    let credit = m.credit(m.path()[0]);
    for early_head in [true, false] {
        let home = tempfile::tempdir()?;
        let dir = home.path();
        let mut state = Value::Null;
        let mut working = Profile::default();
        let mut other = Profile::default();
        other.drafts.insert(credit.clone(), "remote".repeat(7500));
        let remote = bridge::diff(&working, &other);
        gateway(&mut state, 0, &remote)?;
        for n in 0..5 {
            let before = working.clone();
            working
                .drafts
                .insert(credit.clone(), format!("local{n}").repeat(7500));
            store::save(dir, actor, &working, &bridge::diff(&before, &working))?;
        }
        if early_head {
            let page = gateway(&mut state, 0, &[])?;
            working = store::replay_profile(dir, actor, &working, &page)?;
            assert!(working.drafts[&credit].starts_with("local4"));
            store::commit(dir, actor, &working, &page)?;
        }
        let (cursor, edits) = store::pending(dir, actor)?;
        assert_eq!(edits.len(), 5);
        let page = gateway(&mut state, cursor, &edits)?;
        assert_eq!(page["more"], !early_head);
        let original = store::load(dir, actor)?.unwrap();
        let next = store::replay_profile(dir, actor, &original, &page)?;
        assert_eq!(next.draft_conflicts.len(), 5);
        assert_eq!(next.drafts[&credit], other.drafts[&credit]);
        // Crash before committing the reply. The retry must retain all copies.
        assert_eq!(store::pending(dir, actor)?.1, edits);
        let replay = gateway(&mut state, cursor, &edits)?;
        let retry = store::replay_profile(dir, actor, &original, &replay)?;
        assert_eq!(retry, next);
        store::commit(dir, actor, &retry, &replay)?;
        let (cursor, queue) = store::pending(dir, actor)?;
        assert!(queue.is_empty());
        let page = gateway(&mut state, cursor, &[])?;
        let recovered =
            store::replay_profile(dir, actor, &store::load(dir, actor)?.unwrap(), &page)?;
        assert_eq!(recovered.draft_conflicts.len(), 5);
        store::commit(dir, actor, &recovered, &page)?;
        assert!(store::clear_account(dir, actor).is_err());
        let selected = recovered
            .draft_conflicts
            .iter()
            .find(|(_, c)| c.text.starts_with("local0"))
            .unwrap()
            .0;
        let (chosen, edits) = bridge::resolve_draft(&recovered, selected, !early_head)?;
        assert_eq!(edits.len(), 1);
        assert!(chosen.draft_conflicts.contains_key(selected));
        store::save(dir, actor, &chosen, &edits)?;
        let (cursor, queue) = store::pending(dir, actor)?;
        assert_eq!(queue[0]["value"]["base"], remote[0]["id"]);
        let page = gateway(&mut state, cursor, &queue)?;
        let settled = store::replay_profile(dir, actor, &chosen, &page)?;
        store::commit(dir, actor, &settled, &page)?;
        let reloaded = store::load(dir, actor)?.unwrap();
        assert!(!reloaded.draft_conflicts.contains_key(selected));
        assert!(reloaded.draft_choices.is_empty());
        assert_eq!(reloaded.draft_conflicts.len(), 4);
        assert!(reloaded.drafts[&credit].starts_with(if early_head { "remote" } else { "local0" }));
    }
    Ok(())
}

#[test]
#[ignore = "requires Node.js for the actual gateway reducer"]
fn lost_reply_with_an_open_editor() -> anyhow::Result<()> {
    let home = tempfile::tempdir()?;
    let dir = home.path();
    let actor = &"c".repeat(64);
    let m = module();
    let lesson = m.path()[0];
    let key = m.credit(lesson);
    let mut state = Value::Null;
    let mut p = Profile::default();
    p.submit(
        &m,
        lesson,
        true,
        NaiveDate::from_ymd_opt(2026, 12, 16).unwrap(),
    );
    p.set_draft(&m, lesson, "original".into());
    let xp = p.xp();
    store::save(dir, actor, &p, &bridge::diff(&Profile::default(), &p))?;
    let (_, original) = store::pending(dir, actor)?;
    let lost = gateway(&mut state, 0, &original)?;
    let editor = p.drafts[&key].clone(); // field initialized on entering the lesson
    let mut peer = p.clone();
    peer.set_draft(&m, lesson, "second device".into());
    let mut remote = bridge::diff(&p, &peer);
    remote[0]["value"]["base"] =
        original.iter().find(|op| op["kind"] == "draft").unwrap()["id"].clone();
    let receipt = gateway(&mut state, lost["cursor"].as_u64().unwrap(), &remote)?;
    assert_eq!(receipt["draftResults"][0]["conflictId"], "");
    let retry = gateway(&mut state, 0, &original)?;
    let applied = store::replay_profile(dir, actor, &p, &retry)?;
    store::commit(dir, actor, &applied, &retry)?;
    assert_eq!(applied.drafts[&key], "second device");
    assert_eq!(applied.xp(), xp);
    assert!(applied.done(&m, lesson));
    assert!(applied.draft_conflicts.is_empty());
    // Model the GPUI buffer retained across a profile swap, then exercise
    // the same change handler used by text, code and portfolio editors.
    let mut field = bridge::OpenDraft::default();
    assert!(field.observe(&key, &p, &applied));
    let mut changed = applied.clone();
    assert!(field.edit(&mut changed, &m, lesson, format!("{editor} plus")));
    assert!(field.edit(&mut changed, &m, lesson, format!("{editor} plus edits")));
    store::save(dir, actor, &changed, &bridge::diff(&applied, &changed))?;
    let (cursor, ops) = store::pending(dir, actor)?;
    assert!(ops.is_empty());
    let saved = store::load(dir, actor)?.unwrap();
    assert_eq!(saved.xp(), xp);
    assert_eq!(saved.drafts[&key], "second device");
    assert_eq!(saved.draft_conflicts.len(), 1);
    let (id, copy) = saved.draft_conflicts.first_key_value().unwrap();
    assert_eq!(copy.text, "original plus edits");
    let (kept, edits) = bridge::resolve_draft(&saved, id, false)?;
    assert!(edits.is_empty());
    assert_eq!(kept.drafts[&key], "second device");
    let (chosen, edits) = bridge::resolve_draft(&saved, id, true)?;
    store::save(dir, actor, &chosen, &edits)?;
    let (_, queue) = store::pending(dir, actor)?;
    assert_eq!(queue[0]["value"]["base"], remote[0]["id"]);
    let receipt = gateway(&mut state, cursor, &queue)?;
    let synced = store::replay_profile(dir, actor, &chosen, &receipt)?;
    assert_eq!(synced.drafts[&key], "original plus edits");
    assert!(synced.draft_conflicts.is_empty());
    assert_eq!(synced.xp(), xp);
    Ok(())
}
