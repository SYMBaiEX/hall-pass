//! The profile uses submission dates and stable learner records. No network or user files.
use anyhow::Result;
use chrono::{Datelike, Days};
use hall_pass::{ACTIVITY_DAYS, Profile, XP_PER_LEVEL, date, grade::evaluate, parse};
use tempfile::tempdir;

#[test]
fn activity_aligns_to_local_days_including_leap_day_and_excludes_other_dates() -> Result<()> {
    let end = date("2024-03-01")?;
    let leap_day = date("2024-02-29")?;
    let first = end - Days::new(364);
    let mut p = Profile::default();
    for (d, ok) in [
        (first - Days::new(1), true),
        (first, true),
        (leap_day, false),
        (end, false),
        (leap_day, true),
        (leap_day, true),
        (end + Days::new(1), true),
    ] {
        p.history.push(("example/one".into(), d, ok));
    }
    let days = p.activity(end);
    assert_eq!(ACTIVITY_DAYS, 365);
    assert_eq!(days.len(), ACTIVITY_DAYS);
    assert_eq!(days[0].date, first);
    assert_eq!(days[0].passed, 1);
    assert_eq!(days[1].submissions, 0);
    assert_eq!(days[363].date, leap_day);
    assert_eq!((days[363].submissions, days[363].passed), (3, 2));
    assert_eq!(days[364].date, end);
    assert_eq!((days[364].submissions, days[364].passed), (1, 0));
    assert_eq!(days.iter().map(|d| d.submissions).sum::<usize>(), 5);
    assert_eq!(days.iter().map(|d| d.passed).sum::<usize>(), 3);
    for i in 0..7 {
        let days = p.activity(end + Days::new(i));
        let padding = days[0].date.weekday().num_days_from_monday() as usize;
        assert_eq!((padding + days.len()).div_ceil(7), 53);
        assert!(
            days.windows(2)
                .all(|pair| pair[0].date + Days::new(1) == pair[1].date)
        );
    }
    Ok(())
}

#[test]
fn passing_runs_require_submission_and_repeat_passes_keep_one_reward() -> Result<()> {
    let tmp = tempdir()?;
    let file = tmp.path().join("profile.json");
    std::fs::write(&file, br#"{"name":"Sam","large":true}"#)?;
    let mut p = Profile::load(&file)?;
    assert!(p.large);
    assert!(!p.reduce_motion);
    assert!(p.course_titles.is_empty());
    p.reduce_motion = true;
    let m = parse(include_bytes!("../templates/starter.json"), false)?;
    let lesson = m.path()[0];
    let ex = &lesson.exercise;
    let day = date("2026-12-15")?;
    let run = evaluate(ex, &ex.solution);
    assert!(run.pass);
    assert_eq!(p.activity(day).last().unwrap().submissions, 0);
    assert_eq!(p.submit(&m, lesson, false, day), 0);
    assert_eq!(p.streak(day), 0);
    assert!(p.courses.is_empty());
    assert_eq!(p.submit(&m, lesson, run.pass, day), ex.xp);
    assert_eq!(p.submit(&m, lesson, run.pass, day), 0);
    assert_eq!(p.submit(&m, lesson, run.pass, day + Days::new(1)), 0);
    p.save(&file)?;

    let loaded = Profile::load(&file)?;
    assert_eq!(loaded.name, "Sam");
    assert!(loaded.reduce_motion);
    assert_eq!(loaded.courses.len(), 1);
    assert_eq!(
        loaded.course_titles.values().next(),
        Some(&m.courses[0].title)
    );
    assert_eq!(loaded.completed.len(), 1);
    assert_eq!(loaded.xp(), usize::from(ex.xp));
    assert_eq!(loaded.chests.len(), 1);
    assert_eq!(loaded.record, 2);
    assert_eq!(loaded.streak(day + Days::new(2)), 2);
    assert_eq!(loaded.streak(day + Days::new(3)), 0);
    let history = loaded.activity(day + Days::new(1));
    assert_eq!(history[363].submissions, 3);
    assert_eq!(history[363].passed, 2);
    assert_eq!(history[364].submissions, 1);
    Ok(())
}

#[test]
fn league_name_and_shield_advance_together() {
    let mut profile = Profile::default();
    for (level, index, league) in [
        (1, 0, "Bronze League"),
        (4, 1, "Silver League"),
        (9, 2, "Gold League"),
        (17, 3, "Sapphire League"),
    ] {
        let points = (level - 1) * XP_PER_LEVEL;
        if points > 0 {
            profile.points.insert("course".into(), (points - 1) as u16);
            assert_eq!(profile.league_index(), index - 1);
        }
        profile.points.insert("course".into(), points as u16);
        assert_eq!(profile.league_index(), index);
        assert_eq!(profile.league(), league);
    }
}

#[test]
fn lessons_award_levels_leagues_and_distinct_project_credit() -> Result<()> {
    let m = parse(
        include_bytes!("../marketplace/packages/org.hallpass.chain.json"),
        true,
    )?;
    let mut p = Profile::default();
    let day = date("2026-12-15")?;
    let mut points = 0;
    let mut coding = 0;
    let mut leagues = std::collections::BTreeSet::new();
    for l in m.path() {
        let earned = p.submit(&m, l, true, day);
        points += usize::from(earned);
        coding += usize::from(l.exercise.code());
        assert_eq!(p.level(), 1 + points / XP_PER_LEVEL);
        assert_eq!(p.xp(), points);
        assert_eq!(p.coding.len(), coding);
        leagues.insert(p.league());
    }
    assert!(leagues.contains("Bronze League"));
    assert!(leagues.contains("Silver League"));
    assert!(leagues.contains("Gold League"));
    assert_eq!(p.credentials.get(&m.id), Some(&day));
    assert_eq!(p.course_titles.len(), m.courses.len());
    assert_eq!(p.courses.len() + p.projects.len(), m.courses.len());
    for course in &m.courses {
        let id = format!("{}/course/{}", m.id, course.id);
        assert_eq!(p.projects.contains(&id), course.project);
        assert_eq!(p.courses.contains(&id), !course.project);
        assert_eq!(p.course_titles[&id], course.title);
    }
    Ok(())
}
