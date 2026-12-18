use anyhow::Result;
use hall_pass::{
    Profile, XP_PER_LEVEL,
    achievements::{Achievements, Track},
    date, parse,
};
use std::collections::HashSet;

fn track(profile: &Profile, title: &str) -> Track {
    Achievements::from_profile(profile)
        .tracks
        .into_iter()
        .find(|t| t.title == title)
        .expect("missing achievement")
}

#[test]
fn thresholds_are_reachable_and_each_step_is_inclusive() {
    let fresh = Achievements::from_profile(&Profile::default());
    assert_eq!(fresh.earned(), 0);
    assert_eq!(fresh.total(), 45);
    let mut names = HashSet::new();
    for mut track in fresh.tracks {
        assert!(names.insert(track.title));
        assert!(!track.instruction.is_empty());
        let mut previous = 0;
        for (i, tier) in track.tiers().into_iter().enumerate() {
            assert!(tier.goal > previous);
            previous = tier.goal;
            track.count = tier.goal - 1;
            assert_eq!(track.earned(), i);
            assert_eq!(track.tiers()[i].remaining, 1);
            assert!(!track.tiers()[i].unlocked());
            track.count += 1;
            assert_eq!(track.earned(), i + 1);
            assert!(track.tiers()[i].unlocked());
        }
        track.count += 1;
        assert!(track.tiers().iter().all(|tier| tier.unlocked()));
    }
}

#[test]
fn attempts_reviews_and_breaks_preserve_distinct_credit() -> Result<()> {
    let module = parse(include_bytes!("../templates/starter.json"), false)?;
    let lesson = module.path()[0];
    let mut p = Profile::default();
    p.submit(&module, lesson, false, date("2026-12-01")?);
    assert_eq!(Achievements::from_profile(&p).earned(), 0);
    let first = date("2026-12-02")?;
    p.submit(&module, lesson, true, first);
    p.submit(&module, lesson, true, first);
    assert_eq!(track(&p, "Scholar").count, 1);
    assert_eq!(track(&p, "Field journal").count, 1);
    assert_eq!(track(&p, "Recall").count, 0);
    for day in ["2026-12-03", "2026-12-04", "2026-12-09"] {
        p.submit(&module, lesson, true, date(day)?);
    }
    assert_eq!(p.xp(), lesson.exercise.xp as usize);
    assert_eq!(track(&p, "Recall").count, 1);
    assert_eq!(track(&p, "Daily ritual").count, 3);
    assert_eq!(track(&p, "Field journal").count, 4);
    let saved = serde_json::to_vec(&p)?;
    let loaded: Profile = serde_json::from_slice(&saved)?;
    assert_eq!(
        Achievements::from_profile(&loaded).earned(),
        Achievements::from_profile(&p).earned()
    );
    Ok(())
}

#[test]
fn completing_the_example_counts_code_projects_courses_and_levels_separately() -> Result<()> {
    let mut module = parse(
        include_bytes!("../marketplace/packages/edu.fieldnotes.json"),
        false,
    )?;
    let mut p = Profile::default();
    let day = date("2026-12-01")?;
    for course in &mut module.courses {
        for chapter in &mut course.chapters {
            for lesson in &mut chapter.lessons {
                lesson.exercise.xp = 75;
            }
        }
    }
    let lessons = module.path();
    p.submit(&module, lessons[0], true, day);
    assert_eq!(track(&p, "Level up").earned(), 0);
    p.submit(&module, lessons[1], true, day);
    assert_eq!(p.xp(), XP_PER_LEVEL);
    assert_eq!(track(&p, "Level up").earned(), 1);
    for lesson in lessons {
        p.submit(&module, lesson, true, day);
    }
    assert_eq!(track(&p, "Level up").count, p.level());
    assert_eq!(track(&p, "Pathfinder").count, 1);
    assert_eq!(track(&p, "Builder").count, 1);
    assert_eq!(track(&p, "Chapter chests").count, 4);
    assert_eq!(track(&p, "Code artisan").count, 2);
    assert_eq!(track(&p, "Scholar").count, 8);
    Ok(())
}

#[test]
fn mac_and_web_weekly_scenarios() -> Result<()> {
    use hall_pass::achievements::Journey;
    type Checkpoint = (String, [usize; 3], usize, usize, [usize; 9]);
    #[derive(serde::Deserialize)]
    struct Scenario {
        passes: Vec<(String, String)>,
        checkpoints: Vec<Checkpoint>,
    }
    let scenario: Scenario = serde_json::from_str(include_str!("fixtures/weekly-rewards.json"))?;
    for (day, expected, rank, stars, counts) in scenario.checkpoints {
        let now = date(&day)?;
        let mut p = Profile::default();
        for (when, id) in scenario.passes.iter().rev() {
            let d = date(when)?;
            if d > now {
                continue;
            }
            p.completed.insert(id.clone(), d);
            p.days.insert(d);
            p.history.push((id.clone(), d, true));
        }
        p.record = p.days.iter().map(|day| p.streak(*day)).max().unwrap_or(0);
        if p.completed.len() == 7 {
            p.chests.insert("chapter".into());
            p.courses.insert("course".into());
        }
        p.history.push(("miss".into(), now, false));
        let current = Journey::from_profile(&p, now);
        assert_eq!(current.quests.map(|q| q.count), expected, "{day}");
        assert_eq!((current.rank, current.stars), (rank, stars));
        assert_eq!(
            current.medals.tracks.map(|track| track.count),
            counts,
            "{day}"
        );
        assert!(current.milestones(&current, "Wisp").is_empty());
    }
    Ok(())
}

#[test]
fn each_promotion_is_shared_and_celebrated_once() {
    use hall_pass::achievements::Journey;
    let mut previous = Journey::default();
    for lessons in 1..=350 {
        let mut counts = [0; 9];
        counts[0] = lessons;
        let current = Journey::new(counts, [0; 3], 0);
        let promoted = previous.next().is_some_and(|next| next.goal == lessons);
        for guide in ["Wisp", "Kip", "Luma", "Byte", "Puff", "Sol"] {
            let messages = current.milestones(&previous, guide);
            assert_eq!(messages.len(), usize::from(promoted));
            if promoted {
                assert!(messages[0].contains(guide));
            }
            assert!(current.milestones(&current, guide).is_empty());
        }
        previous = current;
    }
    assert!(previous.next().is_none());
    let before = Journey::new([0; 9], [2, 5, 0], 2);
    let after = Journey::new([0; 9], [3, 6, 1], 3);
    assert_eq!(after.milestones(&before, "Wisp").len(), 5);
    assert!(before.milestones(&after, "Wisp").is_empty());
}
