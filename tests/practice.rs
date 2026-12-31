//! Practice uses the same lesson credit as the main route, with a temporary cursor.
use anyhow::Result;
use hall_pass::{Library, Profile, date, parse, practice};
use std::fs;

fn library() -> Result<Library> {
    let mut library = Library::default();
    // Put the non-plan subject first so a fallback to module order is detectable.
    for (subject, course) in [("chain", "ledger"), ("general", "ge01"), ("web", "python")] {
        let mut m = parse(include_bytes!("../templates/starter.json"), false)?;
        m.id = format!("org.hallpass.{subject}");
        m.courses[0].id = course.into();
        library.modules.push(m);
    }
    Ok(library)
}

#[test]
fn leaving_practice_or_quitting_mid_queue_preserves_the_original_route() -> Result<()> {
    let lib = library()?;
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("My lessons – étude/progress.json");
    let (m, _, _, l) = lib.lookup("org.hallpass.chain/elapsed").unwrap();
    for (active, in_plan, next) in [
        ("", true, "org.hallpass.general/elapsed"),
        (
            "org.hallpass.web/elapsed",
            true,
            "org.hallpass.general/elapsed",
        ),
        (
            "org.hallpass.web/elapsed",
            false,
            "org.hallpass.web/elapsed",
        ),
        (
            "org.hallpass.general/elapsed",
            false,
            "org.hallpass.general/elapsed",
        ),
    ] {
        let mut p = Profile {
            active: active.into(),
            in_plan,
            ..Profile::default()
        };
        p.begin_practice();
        assert!(!p.in_plan);
        p.active = m.uid(l);
        p.set_draft(m, l, "25".into());
        p.submit(m, l, true, date("2026-12-15")?);
        p.begin_practice();
        p.active = "org.hallpass.general/elapsed".into();
        assert_eq!(lib.next(&p).as_deref(), Some(next));
        p.save(&file)?;
        let restored = Profile::load(&file)?;
        p.end_practice();
        for state in [p, restored] {
            assert_eq!(state.active, active);
            assert_eq!(state.in_plan, in_plan);
            assert!(state.practice_origin.is_none());
            assert_eq!(lib.next(&state).as_deref(), Some(next));
            assert_eq!(state.drafts[&m.credit(l)], "25");
            assert_eq!(state.history.len(), 1);
            assert_eq!(state.xp(), usize::from(l.exercise.xp));
        }
    }
    Ok(())
}

#[test]
fn practice_credit_advances_the_resume_target_across_the_plan_boundary() -> Result<()> {
    let lib = library()?;
    let (m, _, _, l) = lib.lookup("org.hallpass.general/elapsed").unwrap();
    let mut p = Profile {
        active: m.uid(l),
        in_plan: true,
        ..Profile::default()
    };
    p.begin_practice();
    p.submit(m, l, true, date("2026-12-15")?);
    p.active = "org.hallpass.chain/elapsed".into();
    p.end_practice();
    assert_eq!(lib.next(&p).as_deref(), Some("org.hallpass.web/elapsed"));
    p.active = "removed.module/old".into();
    assert_eq!(lib.next(&p).as_deref(), Some("org.hallpass.web/elapsed"));
    Ok(())
}

#[test]
fn reset_clears_started_for_legacy_and_current_drafts_without_erasing_credit() -> Result<()> {
    let mut lib = library()?;
    for (kind, starter, initial) in [
        ("answer", "", ""),
        ("portfolio", "", ""),
        ("py", "print(0)", "print(0)"),
        ("hash", "", "Hall Pass"),
        ("pods", "", "1"),
    ] {
        let e = &mut lib.modules[0].courses[0].chapters[0].lessons[0].exercise;
        e.kind = kind.into();
        e.starter = starter.into();
        let (m, _, _, l) = lib.lookup("org.hallpass.chain/elapsed").unwrap();
        assert_eq!(practice::initial(&l.exercise), initial);
        let mut p = Profile::default();
        let started = |p: &Profile| practice::queue(&lib, p, "", "", "Started");
        p.drafts.insert(m.credit(l), initial.into());
        assert!(started(&p).is_empty());
        p.set_draft(m, l, "partial attempt".into());
        assert_eq!(started(&p), vec![m.uid(l)]);
        p.set_draft(m, l, initial.into());
        assert!(started(&p).is_empty());
        assert!(!p.drafts.contains_key(&m.credit(l)));
        p.submit(m, l, true, date("2026-12-15")?);
        p.set_draft(m, l, "second attempt".into());
        assert!(started(&p).is_empty());
        p.set_draft(m, l, initial.into());
        assert!(p.done(m, l));
        assert_eq!(p.xp(), usize::from(l.exercise.xp));
        assert_eq!(p.history.len(), 1);
    }
    Ok(())
}

#[test]
fn corrupt_or_unwritable_record_is_an_error_but_a_missing_one_is_fresh() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("progress.json");
    let profile = Profile::load(&file)?;
    assert!(profile.active.is_empty());
    fs::write(&file, b"{broken")?;
    assert!(Profile::load(&file).is_err());
    assert_eq!(fs::read(&file)?, b"{broken");
    assert!(profile.save(&file.join("progress.json")).is_err());
    assert_eq!(fs::read(&file)?, b"{broken");
    Ok(())
}

#[test]
fn practice_search_combines_fields_without_bypassing_bookmarks() -> Result<()> {
    let lib = library()?;
    let mut p = Profile::default();
    let key = "org.hallpass.web/elapsed".to_owned();
    p.bookmarks.insert(key.clone());
    let search = |q| practice::available(&lib, &p, q, "Data Science", "Bookmarks");
    assert_eq!(search("  LOGGER    gaps intervals "), [key]);
    assert!(search("gaps absentword").is_empty());
    Ok(())
}
