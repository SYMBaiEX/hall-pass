use anyhow::Result;
use chrono::Days;
use hall_pass::{Library, Module, Profile, grade::evaluate, parse, practice, today};

fn module(id: &str, category: &str, course: &str, lessons: usize) -> Result<Module> {
    let mut m = parse(include_bytes!("../templates/starter.json"), false)?;
    m.id = id.into();
    m.category = category.into();
    m.courses[0].id = course.into();
    let template = m.courses[0].chapters[0].lessons[0].clone();
    let target = &mut m.courses[0].chapters[0].lessons;
    target.clear();
    for n in 0..lessons {
        let mut l = template.clone();
        l.id = format!("lesson-{n}");
        l.title = format!("Lesson {n}");
        l.exercise.id = format!("exercise-{n}");
        target.push(l);
    }
    Ok(m)
}

fn library() -> Result<Library> {
    let mut library = Library::default();
    library
        .modules
        .push(module("org.hallpass.chain", "Blockchain", "ledger", 1)?);
    library.modules.push(module(
        "org.hallpass.general",
        "General Education",
        "ge01-quantitative-evidence",
        2,
    )?);
    library
        .modules
        .push(module("org.hallpass.web", "Web", "python", 1)?);
    Ok(library)
}

fn key<'a>(lib: &'a Library, key: &str) -> (&'a Module, &'a hall_pass::Lesson) {
    let (m, _, _, l) = lib.lookup(key).unwrap();
    (m, l)
}

#[test]
fn retry_missed_is_separate_while_due_keeps_reviews_and_excludes_untouched() -> Result<()> {
    let lib = library()?;
    let day = today();
    let passed_at = day - Days::new(10);
    let (passed_m, passed_l) = key(&lib, "org.hallpass.chain/lesson-0");
    let (missed_m, missed_l) = key(&lib, "org.hallpass.general/lesson-0");
    let mut p = Profile::default();
    assert_eq!(
        p.submit(passed_m, passed_l, true, passed_at),
        passed_l.exercise.xp
    );
    assert!(p.due(passed_m, passed_l));
    assert_eq!(p.submit(missed_m, missed_l, false, day), 0);
    assert!(p.due(missed_m, missed_l));

    assert_eq!(
        practice::missed(&lib, &p),
        vec!["org.hallpass.general/lesson-0"]
    );
    assert_eq!(
        practice::queue(&lib, &p, "", "", "Missed"),
        vec!["org.hallpass.general/lesson-0"]
    );
    let due = practice::queue(&lib, &p, "", "", "Due");
    assert_eq!(due.len(), 2);
    assert!(due.contains(&"org.hallpass.chain/lesson-0".to_owned()));
    assert!(due.contains(&"org.hallpass.general/lesson-0".to_owned()));
    assert!(!due.contains(&"org.hallpass.web/lesson-0".to_owned()));
    assert_eq!(
        practice::recommendation(&lib, &p, "", "", ""),
        Some(practice::Recommendation::RetryMissed {
            key: "org.hallpass.general/lesson-0".into(),
            count: 1,
        })
    );

    let run = evaluate(&missed_l.exercise, &missed_l.exercise.solution);
    assert!(run.pass);
    assert_eq!(p.history.len(), 2);
    assert_eq!(
        practice::missed(&lib, &p),
        vec!["org.hallpass.general/lesson-0"]
    );

    let xp = p.xp();
    assert_eq!(
        p.submit(missed_m, missed_l, true, day),
        missed_l.exercise.xp
    );
    assert!(practice::missed(&lib, &p).is_empty());
    assert!(practice::queue(&lib, &p, "", "", "Missed").is_empty());
    assert_eq!(practice::recommendation(&lib, &p, "", "", "Missed"), None);
    assert_eq!(p.history.len(), 3);
    assert_eq!(p.xp(), xp + usize::from(missed_l.exercise.xp));
    assert!(p.reviews[&missed_m.credit(missed_l)].0 > day);
    assert_eq!(
        p.history
            .iter()
            .map(|(_, _, pass)| *pass)
            .collect::<Vec<_>>(),
        vec![true, false, true]
    );
    Ok(())
}

#[test]
fn repeated_misses_count_once_and_the_latest_unresolved_miss_starts_retry() -> Result<()> {
    let lib = library()?;
    let day = today();
    let (chain_m, chain_l) = key(&lib, "org.hallpass.chain/lesson-0");
    let (general_m, general_l) = key(&lib, "org.hallpass.general/lesson-0");
    let mut p = Profile::default();
    p.submit(chain_m, chain_l, false, day);
    p.submit(chain_m, chain_l, false, day);
    p.submit(general_m, general_l, false, day);
    assert_eq!(
        practice::missed(&lib, &p),
        vec![
            "org.hallpass.general/lesson-0",
            "org.hallpass.chain/lesson-0"
        ]
    );
    assert_eq!(
        practice::recommendation(&lib, &p, "", "", ""),
        Some(practice::Recommendation::RetryMissed {
            key: "org.hallpass.general/lesson-0".into(),
            count: 2,
        })
    );
    Ok(())
}

#[test]
fn successful_review_retry_preserves_original_credit_and_awards_no_duplicate_xp() -> Result<()> {
    let lib = library()?;
    let day = today();
    let first = day - Days::new(10);
    let (m, l) = key(&lib, "org.hallpass.chain/lesson-0");
    let mut p = Profile::default();
    assert_eq!(p.submit(m, l, true, first), l.exercise.xp);
    let completed = p.completed[&m.credit(l)];
    let xp = p.xp();
    assert_eq!(p.submit(m, l, false, day), 0);
    assert_eq!(
        practice::missed(&lib, &p),
        vec!["org.hallpass.chain/lesson-0"]
    );
    assert_eq!(p.submit(m, l, true, day), 0);
    assert!(practice::missed(&lib, &p).is_empty());
    assert_eq!(p.xp(), xp);
    assert_eq!(p.completed[&m.credit(l)], completed);
    assert_eq!(p.history.len(), 3);
    assert!(p.reviews[&m.credit(l)].0 > day);
    Ok(())
}

#[test]
fn missed_evidence_survives_restart_and_a_submitted_pass_stays_cleared() -> Result<()> {
    let lib = library()?;
    let day = today();
    let (m, l) = key(&lib, "org.hallpass.general/lesson-0");
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("progress.json");
    let mut p = Profile::default();
    p.submit(m, l, false, day);
    p.save(&file)?;
    let mut restored = Profile::load(&file)?;
    assert_eq!(
        practice::missed(&lib, &restored),
        vec!["org.hallpass.general/lesson-0"]
    );
    restored.submit(m, l, true, day);
    restored.save(&file)?;
    let restored = Profile::load(&file)?;
    assert!(practice::missed(&lib, &restored).is_empty());
    assert_eq!(restored.history.len(), 2);
    assert_eq!(restored.xp(), usize::from(l.exercise.xp));
    Ok(())
}

#[test]
fn incompatible_missing_or_evidence_free_history_is_not_a_retry() -> Result<()> {
    let day = today();
    let key = "org.hallpass.general/lesson-0";

    let mut changed = library()?;
    let (m, l) = self::key(&changed, key);
    let mut p = Profile::default();
    p.submit(m, l, false, day);
    assert_eq!(practice::missed(&changed, &p), vec![key]);
    changed.modules[1].courses[0].chapters[0].lessons[0]
        .exercise
        .solution = "26".into();
    assert!(practice::missed(&changed, &p).is_empty());

    let mut renamed = library()?;
    let (m, l) = self::key(&renamed, key);
    let mut p = Profile::default();
    p.submit(m, l, false, day);
    renamed.modules[1].courses[0].chapters[0].lessons[0]
        .exercise
        .id = "changed-exercise".into();
    assert!(practice::missed(&renamed, &p).is_empty());

    let mut uninstalled = library()?;
    let (m, l) = self::key(&uninstalled, key);
    let mut p = Profile::default();
    p.submit(m, l, false, day);
    uninstalled
        .modules
        .retain(|m| m.id != "org.hallpass.general");
    assert!(practice::missed(&uninstalled, &p).is_empty());

    let stale_lib = library()?;
    let mut stale = Profile::default();
    let (m, l) = self::key(&stale_lib, key);
    stale.submit(m, l, false, day);
    stale.history.clear();
    assert!(practice::missed(&stale_lib, &stale).is_empty());

    let legacy: Profile = serde_json::from_value(serde_json::json!({
        "history": [[key, day.to_string(), false]]
    }))?;
    let lib = library()?;
    assert!(practice::missed(&lib, &legacy).is_empty());
    assert!(practice::queue(&lib, &legacy, "", "", "Missed").is_empty());
    assert_eq!(practice::queue(&lib, &legacy, "", "", "History"), vec![key]);
    Ok(())
}

#[test]
fn due_recommendation_skips_unresolved_or_evidence_free_misses() -> Result<()> {
    let lib = library()?;
    let day = today();
    let passed_at = day - Days::new(10);
    let (chain_m, chain_l) = key(&lib, "org.hallpass.chain/lesson-0");
    let (general_m, general_l) = key(&lib, "org.hallpass.general/lesson-0");
    let mut p = Profile::default();
    p.history
        .push(("org.hallpass.chain/lesson-0".into(), day, false));
    p.reviews.insert(chain_m.credit(chain_l), (day, 0));
    p.submit(general_m, general_l, true, passed_at);
    assert_eq!(
        practice::recommendation(&lib, &p, "", "", ""),
        Some(practice::Recommendation::ReviewDue {
            key: "org.hallpass.general/lesson-0".into(),
            since: passed_at + Days::new(1),
        })
    );
    Ok(())
}

#[test]
fn recommendation_prioritizes_due_draft_incomplete_and_filters() -> Result<()> {
    let lib = library()?;
    let day = today();
    let passed_at = day - Days::new(10);
    let due_at = passed_at + Days::new(1);
    let (chain_m, chain_l) = key(&lib, "org.hallpass.chain/lesson-0");
    let mut p = Profile {
        active: "org.hallpass.general/lesson-0".into(),
        ..Profile::default()
    };
    p.submit(chain_m, chain_l, true, passed_at);
    assert_eq!(
        practice::recommendation(&lib, &p, "", "", ""),
        Some(practice::Recommendation::ReviewDue {
            key: "org.hallpass.chain/lesson-0".into(),
            since: due_at,
        })
    );

    let mut p = Profile {
        active: "org.hallpass.general/lesson-0".into(),
        ..Profile::default()
    };
    assert_eq!(
        practice::recommendation(&lib, &p, "", "", ""),
        Some(practice::Recommendation::NextInCourse {
            key: "org.hallpass.general/lesson-0".into(),
        })
    );
    let (general_m, second) = key(&lib, "org.hallpass.general/lesson-1");
    p.set_draft(general_m, second, "partial attempt".into());
    assert_eq!(
        practice::recommendation(&lib, &p, "", "", ""),
        Some(practice::Recommendation::ContinueCourse {
            key: "org.hallpass.general/lesson-1".into(),
        })
    );
    assert_eq!(
        practice::recommendation(&lib, &p, "", "Other subject", ""),
        None
    );
    assert_eq!(practice::recommendation(&lib, &p, "", "", "Code"), None);

    let mut without_draft = p.clone();
    without_draft.drafts.clear();
    assert_eq!(
        practice::recommendation(&lib, &without_draft, "lesson 1", "", ""),
        Some(practice::Recommendation::NextInCourse {
            key: "org.hallpass.general/lesson-1".into(),
        })
    );
    Ok(())
}

#[test]
fn general_education_with_no_history_offers_the_first_arithmetic_lesson() -> Result<()> {
    let mut lib = Library::default();
    lib.modules.push(parse(
        include_bytes!("../marketplace/packages/org.hallpass.general.json"),
        true,
    )?);
    let p = Profile::default();
    assert_eq!(
        practice::recommendation(&lib, &p, "", "General Education", ""),
        Some(practice::Recommendation::Suggested {
            key: "org.hallpass.general/ge01-arithmetic-with-meaning".into(),
        })
    );
    Ok(())
}
