//! Shared queue ordering and search. Entries reference lessons by stable ID.
use crate::{Course, Exercise, Lesson, Library, Module, Profile};
use chrono::NaiveDate;
use std::collections::{HashMap, HashSet};

/// The editor and the Started filter must agree on the untouched answer.
pub fn initial(e: &Exercise) -> &str {
    e.initial()
}

pub const FILTERS: [&str; 9] = [
    "",
    "Missed",
    "Due",
    "Started",
    "Unfinished",
    "Bookmarks",
    "Code",
    "Labs",
    "History",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Recommendation {
    RetryMissed { key: String, count: usize },
    ReviewDue { key: String, since: NaiveDate },
    ContinueCourse { key: String },
    NextInCourse { key: String },
    Suggested { key: String },
}

impl Recommendation {
    pub fn key(&self) -> &str {
        match self {
            Self::RetryMissed { key, .. }
            | Self::ReviewDue { key, .. }
            | Self::ContinueCourse { key }
            | Self::NextInCourse { key }
            | Self::Suggested { key } => key,
        }
    }
}

fn matches(
    m: &Module,
    c: &Course,
    l: &Lesson,
    profile: &Profile,
    terms: &[&str],
    category: &str,
    filter: &str,
) -> bool {
    if !category.is_empty() && category != m.category {
        return false;
    }
    let include = match filter {
        "Unfinished" => !profile.done(m, l),
        "Bookmarks" => profile.bookmarks.contains(&m.uid(l)),
        "Code" => l.exercise.code(),
        "Labs" => l.exercise.lab(),
        "Started" => profile.started(m, l),
        _ => true,
    };
    if !include {
        return false;
    }
    if terms.is_empty() {
        return true;
    }
    // Match across fields without folding the whole lesson for each term.
    let mut remaining = terms.to_vec();
    for field in [
        l.title.as_str(),
        &c.title,
        &m.title,
        l.exercise.label(),
        &m.category,
        &m.author,
        &l.exercise.task,
        &l.body,
    ] {
        let text = field.to_lowercase();
        remaining.retain(|term| !text.contains(*term));
        if remaining.is_empty() {
            return true;
        }
    }
    false
}

/// The latest submission wins, and only a matching exercise revision can be retried.
pub fn missed(lib: &Library, profile: &Profile) -> Vec<String> {
    if profile.missed.is_empty() {
        return Vec::new();
    }
    let mut seen = HashSet::new();
    profile
        .history
        .iter()
        .rev()
        .filter_map(|(key, date, pass)| {
            if !profile.missed.contains_key(key) || !seen.insert(key) || *pass {
                return None;
            }
            let (m, _, _, l) = lib.lookup(key)?;
            profile.miss_matches(m, l, *date).then(|| key.clone())
        })
        .collect()
}

/// Use the same filtered list the learner sees, including search and subject.
pub fn recommend_from(lib: &Library, profile: &Profile, list: &[String]) -> Option<Recommendation> {
    if list.is_empty() {
        return None;
    }
    // Fully completed histories commonly have no work due. Avoid the history
    // index and the search through both plan and independent route in that case.
    let today = crate::today();
    let due = profile.reviews.values().any(|(date, _)| *date <= today);
    if !due
        && profile.missed.is_empty()
        && !profile.completed.is_empty()
        && lib
            .modules
            .iter()
            .all(|m| m.ordered().all(|l| profile.done(m, l)))
    {
        return None;
    }
    let visible: HashSet<_> = list.iter().collect();
    let retries = missed(lib, profile)
        .into_iter()
        .filter(|key| visible.contains(key))
        .collect::<Vec<_>>();
    if let Some(key) = retries.first() {
        return Some(Recommendation::RetryMissed {
            key: key.clone(),
            count: retries.len(),
        });
    }
    if due {
        let latest = profile
            .history
            .iter()
            .map(|(key, _, pass)| (key, *pass))
            .collect::<HashMap<_, _>>();
        for m in &lib.modules {
            for l in m.ordered() {
                if profile
                    .reviews
                    .get(&m.credit(l))
                    .is_none_or(|(date, _)| *date > today)
                {
                    continue;
                }
                let key = m.uid(l);
                if visible.contains(&key) && latest.get(&key) != Some(&false) {
                    return Some(Recommendation::ReviewDue {
                        key,
                        since: profile.reviews[&m.credit(l)].0,
                    });
                }
            }
        }
    }
    let (active, _) = profile.resume_position();
    if let Some((m, c, _, _)) = lib.lookup(active) {
        for l in c.chapters.iter().flat_map(|h| &h.lessons) {
            if profile.started(m, l) && visible.contains(&m.uid(l)) {
                return Some(Recommendation::ContinueCourse { key: m.uid(l) });
            }
        }
        for l in c.chapters.iter().flat_map(|h| &h.lessons) {
            if !profile.done(m, l) && visible.contains(&m.uid(l)) {
                return Some(Recommendation::NextInCourse { key: m.uid(l) });
            }
        }
    }
    // Look for plan work first. Only walk the other paths if no plan lesson matches.
    let candidate = |(m, l): (&Module, &Lesson)| {
        if profile.done(m, l) {
            return None;
        }
        let key = m.uid(l);
        visible.contains(&key).then_some(key)
    };
    let key = crate::study::route(lib).find_map(candidate).or_else(|| {
        lib.modules
            .iter()
            .flat_map(|m| m.ordered().map(move |l| (m, l)))
            .find_map(candidate)
    })?;
    Some(Recommendation::Suggested { key })
}

pub fn recommendation(
    lib: &Library,
    profile: &Profile,
    query: &str,
    category: &str,
    filter: &str,
) -> Option<Recommendation> {
    recommend_from(lib, profile, &queue(lib, profile, query, category, filter))
}

pub fn queue(
    lib: &Library,
    profile: &Profile,
    query: &str,
    category: &str,
    filter: &str,
) -> Vec<String> {
    build_queue(lib, profile, query, category, filter, false)
}

/// Practice uses the same earned prefix as the lesson picker, even for search hits.
pub fn available(
    lib: &Library,
    profile: &Profile,
    query: &str,
    category: &str,
    filter: &str,
) -> Vec<String> {
    build_queue(lib, profile, query, category, filter, true)
}

fn build_queue(
    lib: &Library,
    profile: &Profile,
    query: &str,
    category: &str,
    filter: &str,
    earned: bool,
) -> Vec<String> {
    let query = query.to_lowercase();
    let q: Vec<_> = query.split_whitespace().collect();
    let mut out = Vec::new();
    if filter == "Missed" {
        return missed(lib, profile)
            .into_iter()
            .filter(|key| {
                (!earned || lib.prerequisite(profile, key, false).is_none())
                    && lib
                        .lookup(key)
                        .is_some_and(|(m, c, _, l)| matches(m, c, l, profile, &q, category, ""))
            })
            .collect();
    }
    let recent = if filter == "History" {
        profile
            .history
            .iter()
            .enumerate()
            .map(|(n, (key, _, _))| (key, n))
            .collect::<HashMap<_, _>>()
    } else {
        HashMap::new()
    };
    let today = crate::today();
    let has_due = profile.reviews.values().any(|(d, _)| *d <= today);
    if filter == "Due" && !has_due {
        return Vec::new();
    }
    for m in &lib.modules {
        if !category.is_empty() && category != m.category {
            continue;
        }
        let mut locked = false;
        'path: for c in &m.courses {
            for l in c.chapters.iter().flat_map(|h| &h.lessons) {
                if locked {
                    break 'path;
                }
                locked = earned && !profile.done(m, l);
                let key = m.uid(l);
                if (filter == "History" && !recent.contains_key(&key))
                    || !matches(m, c, l, profile, &q, category, filter)
                {
                    continue;
                }
                let due = has_due
                    && profile
                        .reviews
                        .get(&m.credit(l))
                        .is_some_and(|(d, _)| *d <= today);
                if filter == "Due" && !due {
                    continue;
                }
                let rank = if filter == "History" {
                    usize::MAX - recent[&key]
                } else {
                    usize::from(!due)
                };
                out.push((rank, key))
            }
        }
    }
    out.sort_by_key(|(rank, _)| *rank);
    out.into_iter().map(|(_, key)| key).collect()
}
