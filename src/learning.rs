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
            &crate::resources().join("modules"),
            &crate::resources().join("unused"),
        )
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
