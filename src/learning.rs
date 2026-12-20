use crate::{Lesson, Library, Profile, today};
use chrono::{Datelike, Duration, NaiveDate};
use serde::Serialize;

#[derive(Debug, Serialize)]
pub struct Week {
    /// Monday first. Keep the tool payload limited to aggregate counts.
    #[serde(skip)]
    pub studied: [bool; 7],
    pub days: usize,
    pub target: usize,
    pub attempts: usize,
}

#[derive(Debug, Serialize)]
pub struct Topic {
    pub name: String,
    pub key: String,
    pub total: usize,
    pub completed: usize,
    pub retries: usize,
    pub due: usize,
}

/// Pick the least recently passed lesson still reachable in the current catalog.
/// The quest uses successful history, including later reviews, rather than XP.
pub fn second_look<'a>(
    lib: &'a Library,
    profile: &Profile,
    day: NaiveDate,
) -> Option<(String, &'a Lesson)> {
    let mut latest = std::collections::HashMap::new();
    for (key, date, passed) in &profile.history {
        if *passed && *date <= day {
            let last = latest.entry(key.as_str()).or_insert(*date);
            *last = (*last).max(*date);
        }
    }
    lib.modules
        .iter()
        .flat_map(|m| {
            m.ordered()
                .take_while(|l| profile.done(m, l))
                .map(move |l| (m.uid(l), l))
        })
        .filter_map(|(key, lesson)| {
            let last = *latest.get(key.as_str())?;
            (last < day).then_some((last, key, lesson))
        })
        .min_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)))
        .map(|(_, key, lesson)| (key, lesson))
}

pub fn quest_plan(
    lib: &Library,
    p: &Profile,
    day: NaiveDate,
    journey: &crate::achievements::Journey,
) -> crate::achievements::QuestPlan {
    let review = second_look(lib, p, day).map(|(key, _)| key);
    let next = lib
        .next(p)
        .filter(|key| lib.lookup(key).is_some_and(|(m, _, _, l)| !p.done(m, l)))
        .or_else(|| {
            if review.is_some() {
                return None;
            }
            lib.modules
                .iter()
                .find_map(|m| m.ordered().find(|l| !p.done(m, l)).map(|l| m.uid(l)))
        });
    journey.plan(journey.stars > 0 || p.days.contains(&day), next, review)
}

/// Guide requests can still continue the learner's path after quests are done.
pub fn recommended_lesson(
    lib: &Library,
    p: &Profile,
    day: NaiveDate,
) -> Option<(String, &'static str)> {
    let journey = crate::achievements::Journey::from_profile(p, day);
    let step = quest_plan(lib, p, day, &journey).suggestion;
    Some((step.id.or_else(|| lib.next(p))?, step.hint))
}

pub fn week(profile: &Profile, day: chrono::NaiveDate, target: u8) -> Week {
    let start = day - Duration::days(i64::from(day.weekday().num_days_from_monday()));
    let current = |date: &NaiveDate| *date >= start && *date <= day;
    let mut studied = [false; 7];
    for date in profile
        .history
        .iter()
        .map(|item| &item.1)
        .chain(profile.days.iter())
        .filter(|date| current(date))
    {
        studied[date.weekday().num_days_from_monday() as usize] = true;
    }
    Week {
        studied,
        days: studied.iter().filter(|day| **day).count(),
        target: usize::from(target.clamp(1, 7)),
        attempts: profile
            .history
            .iter()
            .filter(|item| current(&item.1))
            .count(),
    }
}

pub fn mastery(lib: &Library, profile: &Profile) -> Vec<Topic> {
    let now = today();
    let mut topics = Vec::new();
    for module in &lib.modules {
        for course in &module.courses {
            let lessons = course.lessons();
            let mut completed = 0;
            let mut retries = 0;
            let mut due = 0;
            let mut retry = None;
            let mut review: Option<(&Lesson, NaiveDate)> = None;
            for lesson in lessons.iter().copied() {
                if profile.done(module, lesson) {
                    completed += 1;
                }
                if profile.missed.contains_key(&module.uid(lesson))
                    && profile.unresolved_miss(module, lesson)
                {
                    retry.get_or_insert(lesson);
                    retries += 1;
                }
                if let Some((date, _)) = profile.reviews.get(&module.credit(lesson))
                    && *date <= now
                {
                    due += 1;
                    if review.is_none_or(|(_, review_date)| *date < review_date) {
                        review = Some((lesson, *date));
                    }
                }
            }
            let key = retry
                .or_else(|| review.map(|(lesson, _)| lesson))
                .or_else(|| {
                    lessons
                        .iter()
                        .copied()
                        .find(|lesson| !profile.done(module, lesson))
                })
                .or_else(|| lessons.first().copied())
                .map(|lesson| module.uid(lesson))
                .unwrap_or_default();
            topics.push(Topic {
                name: course.title.clone(),
                key,
                total: lessons.len(),
                completed,
                retries,
                due,
            });
        }
    }
    topics
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i32, month: u32, day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(year, month, day).unwrap()
    }

    fn library() -> Library {
        Library::load(
            &crate::resources().join("marketplace/packages"),
            &crate::resources().join("unused"),
        )
    }

    #[test]
    fn guide_and_quests_follow_passes_and_reset_on_monday() {
        use crate::achievements::Journey;
        let lib = library();
        // On Mac the starter path is chosen for learners, independently of disk order.
        #[cfg(target_os = "macos")]
        let m = lib
            .modules
            .iter()
            .find(|m| m.id == "org.hallpass.general")
            .expect("General Education starter path");
        #[cfg(not(target_os = "macos"))]
        let m = &lib.modules[0];
        let lessons = m.ordered().take(6).collect::<Vec<_>>();
        let mut p = Profile::default();
        let ids = lessons.iter().map(|l| m.uid(l)).collect::<Vec<_>>();
        let plan = |p: &Profile, day| quest_plan(&lib, p, day, &Journey::from_profile(p, day));
        let mon = date(2026, 12, 14);
        let tue = mon + Duration::days(1);
        let wed = mon + Duration::days(2);
        let fresh = plan(&p, mon);
        assert_eq!(
            fresh.steps.map(|s| s.id),
            [Some(ids[0].clone()), Some(ids[0].clone()), None]
        );
        p.submit(m, lessons[0], false, mon);
        assert_eq!(plan(&p, mon).suggestion.id.as_ref(), Some(&ids[0]));
        p.submit(m, lessons[0], true, mon);
        p.submit(m, lessons[0], true, mon);
        let after = plan(&p, mon);
        assert!(after.steps[0].id.is_none());
        assert_eq!(after.steps[1].id.as_ref(), Some(&ids[1]));
        assert!(after.steps[2].id.is_none());
        let next_day = plan(&p, tue);
        assert_eq!(next_day.suggestion.id.as_ref(), Some(&ids[0]));
        assert!(next_day.suggestion.hint.contains("all three"));
        assert_eq!(recommended_lesson(&lib, &p, tue).unwrap().0, ids[0]);
        for l in &lessons[1..4] {
            p.submit(m, l, true, tue);
        }
        let capped = plan(&p, tue);
        assert!(capped.steps[1].id.is_none());
        assert_eq!(capped.suggestion.id.as_ref(), Some(&ids[0]));
        p.submit(m, lessons[0], true, tue);
        assert!(plan(&p, tue).suggestion.id.is_none());
        for l in &lessons[4..] {
            p.submit(m, l, true, wed);
        }
        let done = plan(&p, wed);
        assert!(done.steps.iter().all(|s| s.id.is_none()));
        assert!(done.suggestion.id.is_none());
        assert_eq!(Journey::from_profile(&p, wed).completed(), 3);
        let again = plan(&p, mon + Duration::days(7));
        assert!(again.steps.iter().all(|s| s.id.is_some()));
    }

    #[test]
    fn week_counts_monday_through_sunday_without_future_data() {
        let mut profile = Profile::default();
        let day = date(2025, 1, 8);
        for date in [
            date(2025, 1, 6),
            date(2025, 1, 8),
            date(2025, 1, 9),
            date(2025, 1, 5),
        ] {
            profile.days.insert(date);
        }
        for (key, date) in [
            ("a", date(2025, 1, 6)),
            ("a", date(2025, 1, 6)),
            ("b", date(2025, 1, 7)),
            ("c", date(2025, 1, 9)),
            ("d", date(2024, 12, 30)),
        ] {
            profile.history.push((key.into(), date, true));
        }
        let stats = week(&profile, day, 9);
        assert_eq!(
            stats.studied,
            [true, true, true, false, false, false, false]
        );
        assert_eq!((stats.days, stats.target, stats.attempts), (3, 7, 3));
        assert_eq!(week(&profile, day, 0).target, 1);
    }

    #[test]
    fn second_look_uses_latest_pass_and_excludes_today_and_locked_lessons() {
        let lib = library();
        let m = &lib.modules[0];
        let lessons = m.courses[0].lessons();
        let mut p = Profile::default();
        let monday = date(2026, 12, 21);
        let pick = |p: &Profile| second_look(&lib, p, monday).map(|(key, _)| key);
        p.submit(m, lessons[0], true, monday - Duration::days(8));
        p.submit(m, lessons[1], true, monday - Duration::days(6));
        p.submit(m, lessons[0], true, monday - Duration::days(2));
        p.submit(m, lessons[1], false, monday);
        p.history.reverse();
        assert_eq!(pick(&p), Some(m.uid(lessons[1])));
        p.completed.remove(&m.credit(lessons[0]));
        assert!(pick(&p).is_none());
        p.submit(m, lessons[0], true, monday);
        assert_eq!(pick(&p), Some(m.uid(lessons[1])));
        p.submit(m, lessons[1], true, monday);
        assert!(pick(&p).is_none());
    }

    #[test]
    fn mastery_uses_first_unfinished_before_course_fallback() {
        let lib = library();
        let module = &lib.modules[0];
        let lessons = module.courses[0].lessons();
        let mut profile = Profile::default();
        profile.completed.insert(module.credit(lessons[0]), today());
        let topic = mastery(&lib, &profile).remove(0);
        assert_eq!(topic.name, module.courses[0].title);
        assert_eq!(topic.key, module.uid(lessons[1]));
        assert_eq!(
            (topic.total, topic.completed, topic.retries, topic.due),
            (lessons.len(), 1, 0, 0)
        );
    }

    #[test]
    fn mastery_counts_only_recorded_reviews_and_unresolved_retries() {
        let lib = library();
        let module = &lib.modules[0];
        let lessons = module.courses[0].lessons();
        let mut profile = Profile::default();
        let now = today();
        profile.submit(module, lessons[0], true, now);
        profile.submit(module, lessons[1], true, now - Duration::days(1));
        profile.submit(module, lessons[1], false, now);
        let topic = mastery(&lib, &profile).remove(0);
        assert_eq!(topic.key, module.uid(lessons[1]));
        assert_eq!(
            (topic.total, topic.completed, topic.retries, topic.due),
            (lessons.len(), 2, 1, 1)
        );
    }
}
