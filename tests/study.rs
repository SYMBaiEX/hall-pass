use hall_pass::{Library, Profile, date, study::PLAN};
use std::{collections::BTreeSet, path::Path};

fn official() -> Library {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages");
    let dir = tempfile::tempdir().unwrap();
    let mut lib = Library::load(&root, dir.path());
    lib.modules.retain(|m| m.id.starts_with("org.hallpass."));
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    lib
}

#[test]
fn plan_covers_every_core_lesson_once_and_orders_prerequisites() {
    let lib = official();
    let new = Profile {
        in_plan: true,
        ..Profile::default()
    };
    assert!(
        lib.next(&new)
            .unwrap()
            .starts_with("org.hallpass.general/ge01-")
    );
    let mut seen = BTreeSet::new();
    let mut sections = Vec::new();
    for stage in PLAN {
        let ls = stage.lessons(&lib);
        assert!(!ls.is_empty(), "{}", stage.title);
        for (m, l) in ls {
            let key = m.uid(l);
            assert!(seen.insert(key.clone()), "Repeated lesson {key}");
            sections.push(key);
        }
    }
    for m in &lib.modules {
        if !matches!(m.id.as_str(), "org.hallpass.chain" | "org.hallpass.quantum") {
            for l in m.path() {
                assert!(seen.contains(&m.uid(l)), "Not scheduled {}", m.uid(l));
            }
        }
    }
    let pos = |prefix: &str| {
        sections
            .iter()
            .position(|x| x.starts_with(&format!("org.hallpass.{prefix}")))
            .unwrap()
    };
    for (a, b) in [
        ("general/ge01-", "web/"),
        ("web/", "cs/cs01-"),
        ("general/ge00-", "general/ge06-"),
        ("cs/cs02-", "cs/cs11-"),
        ("cs/cs03-", "cs/cs12-"),
        ("cs/cs12-", "cs/cs19-"),
        ("cs/cs13-", "cs/cs19-"),
        ("ai/", "cs/cs19-"),
        ("cs/cs19-", "cs/cs20-"),
        ("cs/cs20-", "cs/cs21-"),
    ] {
        assert!(pos(a) < pos(b), "{a} should precede {b}");
    }
    assert!(
        sections
            .last()
            .unwrap()
            .starts_with("org.hallpass.cs/cs21-")
    );
}

#[test]
fn work_samples_are_bounded_frozen_and_safe_to_export() -> anyhow::Result<()> {
    let lib = official();
    let mut p: Profile = serde_json::from_str(r#"{"name":"private name"}"#)?;
    let temp = tempfile::tempdir()?;
    let file = temp.path().join("progress.json");
    let day = date("2026-12-15")?;
    for kind in ["py", "portfolio"] {
        let (m, l) = PLAN
            .iter()
            .flat_map(|s| s.lessons(&lib))
            .find(|(_, l)| l.exercise.kind == kind)
            .unwrap();
        let key = m.credit(l);
        for step in m.ordered().take_while(|step| step.id != l.id) {
            p.submit(m, step, true, day);
        }
        p.submit(m, l, false, day);
        p.record_portfolio(m, l, "bad submission");
        assert!(!p.portfolios.contains_key(&key));
        let first = format!("{}\n```\n<script>example</script>", l.exercise.solution);
        let initial = p.xp();
        for text in [&first, "second version", "third version", "third version"] {
            p.submit(m, l, true, day);
            p.record_portfolio(m, l, text);
        }
        assert_eq!(p.xp(), initial + usize::from(l.exercise.xp));
        p.notes.insert(key.clone(), "private note".into());
        p.drafts.insert(key.clone(), "unsubmitted".into());
        p.submit(m, l, false, day);
        p.record_portfolio(m, l, "failed revision");
        p.save(&file)?;
        p = Profile::load(&file)?;
        let items = &p.portfolios[&key];
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].text, first);
        assert_eq!(items[1].text, "third version");
    }
    let md = p.portfolio_markdown();
    assert!(md.contains("````python") && md.contains("criteria marked met"));
    for hidden in [
        "private name",
        "second version",
        "private note",
        "unsubmitted",
        "failed revision",
        "bad submission",
    ] {
        assert!(!md.contains(hidden));
    }
    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn notebook_is_an_independent_fresh_interpreter() {
    use hall_pass::grade::experiment_python;
    assert_eq!(experiment_python("n = 3\nprint(n ** 2)").unwrap(), "9\n");
    assert!(
        experiment_python("print(n)")
            .unwrap_err()
            .to_string()
            .contains("NameError")
    );
    assert!(experiment_python(&"a".repeat(96_000)).is_err());
}

#[test]
fn plan_resume_crosses_module_boundaries_and_respects_credit() -> anyhow::Result<()> {
    let lib = official();
    let ls = PLAN[0].lessons(&lib);
    let pair = ls.windows(2).find(|w| w[0].0.id != w[1].0.id).unwrap();
    let (m, l) = pair[0];
    let mut profile = Profile {
        active: m.uid(l),
        in_plan: true,
        ..Profile::default()
    };
    for &(path, step) in ls.iter().take_while(|(path, _)| path.id == m.id) {
        profile.submit(path, step, true, date("2026-12-15")?);
    }
    let file = tempfile::NamedTempFile::new()?;
    profile.save(file.path())?;
    let mut restored = Profile::load(file.path())?;
    assert_eq!(lib.next(&restored), Some(pair[1].0.uid(pair[1].1)));
    restored.in_plan = false;
    assert!(lib.next(&restored).unwrap().starts_with(&m.id));
    Ok(())
}

#[test]
fn previous_release_keeps_credit_and_resumes_at_unfinished_work() -> anyhow::Result<()> {
    let lib = official();
    let dir = tempfile::tempdir()?;
    let day = date("2026-12-15")?;
    let file = dir.path().join("progress.json");
    let previous = include_str!("../marketplace/curriculum/baseline-0.1.1.tsv")
        .lines()
        .skip(1)
        .map(|line| lib.lookup(line.split('\t').next().unwrap()).unwrap())
        .collect::<Vec<_>>();
    let mut p = if let Some(folder) = std::env::var_os("HALL_PASS_011_TEST_PROFILE") {
        // Optional release-to-release replay. Only accept a completed QA fixture.
        let folder = Path::new(&folder);
        assert!(folder.join(".test-profile").is_file() && folder.join("complete").is_file());
        Profile::load(&folder.join("progress.json"))?
    } else {
        // Reproduce the old wire format without shipping a personal progress file.
        let mut old = Profile::default();
        for &(m, _, _, l) in &previous {
            old.active = m.uid(l);
            old.drafts.insert(m.credit(l), l.exercise.solution.clone());
            old.submit(m, l, true, day);
            old.credentials.insert(m.id.clone(), day);
        }
        let mut value = serde_json::to_value(old)?;
        for key in ["experiments", "portfolios", "in_plan"] {
            value.as_object_mut().unwrap().remove(key);
        }
        std::fs::write(&file, serde_json::to_vec(&value)?)?;
        Profile::load(&file)?
    };
    assert!(!p.in_plan && p.portfolios.is_empty() && p.experiments.is_empty());
    assert_eq!(
        (p.xp(), p.completed.len(), p.credentials.len()),
        (14_255, 774, 8)
    );
    assert_eq!(p.drafts.len(), 774);
    let (drafts, certs) = (p.drafts.clone(), p.credentials.clone());
    for &(m, _, _, l) in &previous {
        assert!(p.done(m, l) && p.drafts.contains_key(&m.credit(l)));
        assert_eq!(p.submit(m, l, true, day), 0);
    }
    let key = lib.next(&p).unwrap();
    assert!(key.starts_with("org.hallpass.general/ge00-"), "{key}");
    let (m, _, _, l) = lib.lookup(&key).unwrap();
    assert_eq!(p.submit(m, l, true, day), l.exercise.xp);
    assert_eq!(p.submit(m, l, true, day), 0);
    p.save(&file)?;
    let restored = Profile::load(&file)?;
    assert_eq!(restored.xp(), 14_255 + usize::from(l.exercise.xp));
    assert_eq!(restored.drafts, drafts);
    assert_eq!(restored.credentials, certs);
    Ok(())
}

#[test]
fn beginner_review_matches_real_plan_order_and_embedded_material() {
    let lib = official();
    let mut audit = include_str!("../marketplace/curriculum/beginner-audit.tsv")
        .lines()
        .skip(1);
    let bridges: Vec<serde_json::Value> =
        serde_json::from_str(include_str!("../marketplace/curriculum/bridges.json")).unwrap();
    assert_eq!(bridges.len(), PLAN.len());
    let mut count = 0;
    let mut seen = BTreeSet::new();
    for (i, stage) in PLAN.iter().enumerate() {
        for field in ["title", "explanation", "try_it", "answer"] {
            let part = bridges[i][field].as_str().unwrap().trim();
            assert!(!part.is_empty() && seen.insert(part));
        }
        for (m, l) in stage.lessons(&lib) {
            count += 1;
            let row = audit
                .next()
                .expect("missing review")
                .split('\t')
                .collect::<Vec<_>>();
            assert_eq!(row.len(), 6);
            assert_eq!(row[0], count.to_string());
            assert_eq!(row[1], (i + 1).to_string());
            assert_eq!(row[2], m.uid(l));
            assert!(!row[3].trim().is_empty());
            if l.primer.is_empty() {
                assert_eq!(row[4], "in lesson");
            } else {
                assert_eq!(row[4], "primer");
                assert!(seen.insert(&l.primer), "Duplicate at {}", row[2]);
                assert!(l.primer.split_whitespace().count() >= 18);
                assert!(
                    !l.primer.contains("](http") && l.primer.matches('`').count().is_multiple_of(2)
                );
                let answer = l.exercise.solution.trim();
                assert!(
                    answer.len() < 12 || !l.primer.to_lowercase().contains(&answer.to_lowercase()),
                    "Check answer at {}",
                    row[2]
                );
            }
        }
    }
    assert_eq!(count, 751);
    assert!(audit.next().is_none());
}

#[test]
fn display_upgrade_preserves_credit_and_work_from_012() -> anyhow::Result<()> {
    let lib = official();
    let day = date("2026-12-15")?;
    let dir = tempfile::tempdir()?;
    let file = dir.path().join("progress.json");
    let mut previous = Profile::default();
    let mut lessons = Vec::new();
    for row in include_str!("../marketplace/curriculum/baseline-0.1.2.tsv")
        .lines()
        .skip(1)
    {
        let fields = row.split('\t').collect::<Vec<_>>();
        let (m, _, _, l) = lib.lookup(fields[0]).unwrap();
        assert_eq!(l.exercise.id, fields[1]);
        assert_eq!(l.exercise.kind, fields[2]);
        let key = m.credit(l);
        previous.points.insert(key.clone(), fields[3].parse()?);
        previous.completed.insert(key.clone(), day);
        previous.drafts.insert(key, l.exercise.solution.clone());
        previous.credentials.insert(m.id.clone(), day);
        lessons.push((m, l));
    }
    let mut p = if let Some(folder) = std::env::var_os("HALL_PASS_012_TEST_PROFILE") {
        let folder = Path::new(&folder);
        assert!(folder.join(".test-profile").is_file() && folder.join("complete").is_file());
        let p = Profile::load(&folder.join("progress.json"))?;
        assert_eq!(
            (p.history.len(), p.portfolios.len(), p.experiments.len()),
            (2153, 346, 1)
        );
        p
    } else {
        previous.save(&file)?;
        Profile::load(&file)?
    };
    assert_eq!(
        (
            p.completed.len(),
            p.drafts.len(),
            p.credentials.len(),
            p.xp()
        ),
        (919, 919, 8, 20_040)
    );
    assert!(p.practice_origin.is_none());
    let original = p.clone();
    for (m, l) in lessons {
        assert!(p.done(m, l) && p.drafts.contains_key(&m.credit(l)));
        assert_eq!(p.submit(m, l, true, day), 0);
    }
    p.save(&file)?;
    let restored = Profile::load(&file)?;
    assert_eq!(restored.history.len(), original.history.len() + 919);
    assert_eq!(restored.points, original.points);
    assert_eq!(restored.completed, original.completed);
    assert_eq!(restored.drafts, original.drafts);
    assert_eq!(restored.experiments, original.experiments);
    assert_eq!(restored.credentials, original.credentials);
    assert_eq!(
        serde_json::to_value(restored.portfolios)?,
        serde_json::to_value(original.portfolios)?
    );
    Ok(())
}

#[test]
fn every_plan_step_is_reachable_without_skipping_a_path() {
    let lib = official();
    let mut p = Profile {
        in_plan: true,
        ..Profile::default()
    };
    let day = date("2026-12-15").unwrap();
    for (m, l) in hall_pass::study::route(&lib) {
        let key = m.uid(l);
        assert_eq!(lib.next(&p), Some(key.clone()));
        assert!(lib.prerequisite(&p, &key, true).is_none());
        assert!(lib.prerequisite(&p, &key, false).is_none(), "{key}");
        assert_eq!(p.submit(m, l, true, day), l.exercise.xp);
    }
}

#[test]
fn only_passes_unlock_and_old_gaps_keep_credit_without_skipping() {
    let lib = official();
    let day = date("2026-12-15").unwrap();
    let m = &lib.modules[0];
    let path = m.path();
    let next_course = m.courses[1].lessons()[0];
    let mut p = Profile {
        active: m.uid(next_course),
        ..Default::default()
    };
    let first = m.uid(path[0]);
    assert_eq!(lib.next(&p), Some(first.clone()));
    assert_eq!(p.submit(m, next_course, true, day), 0);
    assert!(p.history.is_empty() && p.completed.is_empty());
    p.set_draft(m, path[0], "draft".into());
    p.submit(m, path[0], false, day);
    assert_eq!(lib.next(&p), Some(first));
    p.completed.insert(m.credit(path[1]), day);
    assert!(lib.prerequisite(&p, &m.uid(path[2]), false).is_some());
    let available = hall_pass::practice::available(&lib, &p, "", "", "");
    assert_eq!(available.len(), lib.modules.len());
    assert!(!available.contains(&m.uid(path[1])));
    p.submit(m, path[0], true, day);
    assert_eq!(lib.next(&p), Some(m.uid(path[2])));
    assert_eq!(p.submit(m, path[0], true, day), 0);
    assert!(lib.prerequisite(&p, &m.uid(path[1]), false).is_none());
    assert!(lib.prerequisite(&p, &m.uid(next_course), false).is_some());
}
