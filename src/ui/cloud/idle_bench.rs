//! Local work only. The synthetic server echoes the current cursor and no changes.
use super::{CloudUi, SyncPoll, bridge, store};
use hall_pass::{Library, Profile, today};
use serde_json::json;
use std::{hint::black_box, path::Path, time::Instant};

// Model the two snapshot transactions in 0.1.19, keeping the same store, input
// and SQLite settings on both paths. No UI, network or learner data involved.
fn poll(dir: &Path, actor: &str, profile: &Profile, saved: &mut CloudUi, baseline: bool) {
    if baseline {
        let base = saved.saved_profile.clone();
        assert_eq!(
            serde_json::to_vec(&base).unwrap(),
            serde_json::to_vec(profile).unwrap()
        );
        store::save(dir, actor, profile, &[]).unwrap();
        saved.saved_profile = profile.clone();
    } else {
        assert!(!saved.needs_snapshot(profile, false));
    }
    let (cursor, ops) = store::pending(dir, actor).unwrap();
    assert!(ops.is_empty());
    let reply =
        black_box(json!({"changes":[],"rejected":[],"acked":[],"cursor":cursor,"more":false}));
    if baseline {
        assert_eq!(
            serde_json::to_vec(&saved.saved_profile).unwrap(),
            serde_json::to_vec(profile).unwrap()
        );
        let changes = store::replayable_changes(dir, actor, &reply).unwrap();
        let mut next = profile.clone();
        bridge::apply(&mut next, &changes).unwrap();
        store::commit(dir, actor, &next, &reply).unwrap();
        saved.saved_profile = next;
        assert!(store::pending(dir, actor).unwrap().1.is_empty());
    } else {
        assert_eq!(&saved.saved_profile, profile);
        assert!(SyncPoll::new(cursor, ops.len(), reply).idle && !saved.dirty);
    }
}

#[test]
#[ignore = "run in release mode with --ignored --nocapture"]
fn idle_sync_cost() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages"),
        dir.path(),
    );
    assert!(lib.errors.is_empty());
    let mut full = Profile::default();
    let date = today();
    for module in &lib.modules {
        for lesson in module.path() {
            full.submit(module, lesson, true, date);
        }
    }
    assert!(full.completed.len() > 800);
    let actor = "a".repeat(64);
    for profile in [Profile::default(), full] {
        let db = tempfile::tempdir().unwrap();
        let mut saved = CloudUi::new(&profile);
        store::save(db.path(), &actor, &profile, &[]).unwrap();
        println!(
            "{} passes, {} bytes",
            profile.completed.len(),
            serde_json::to_vec(&profile).unwrap().len()
        );
        for round in 0..8 {
            for baseline in [round % 2 == 0, round % 2 != 0] {
                let start = Instant::now();
                for _ in 0..20 {
                    poll(db.path(), &actor, black_box(&profile), &mut saved, baseline);
                }
                let cost = start.elapsed().as_nanos() / 20;
                if round != 0 {
                    println!("baseline={baseline} {cost} ns/poll");
                }
                assert_eq!(
                    store::load(db.path(), &actor).unwrap().as_ref(),
                    Some(&profile)
                );
                assert_eq!(store::pending(db.path(), &actor).unwrap(), (0, vec![]));
            }
        }
    }
}
