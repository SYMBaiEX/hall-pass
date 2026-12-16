//! Shared queue ordering and search. Entries reference lessons by stable ID.
use crate::{Course, Exercise, Lesson, Library, Module, Profile};
use chrono::NaiveDate;
use std::collections::{HashMap, HashSet};

/// The editor and the Started filter must agree on the untouched answer.
pub fn initial(e: &Exercise) -> &str {
    if !e.starter.is_empty() {
        return &e.starter;
    }
    match e.kind.as_str() {
        "hash" => "Hall Pass",
        "sig" => "Pay 6",
        "mine" | "rate" => "0",
        "votes" => "50,40",
        "line" => "0,0",
        "pods" => "1",
        _ => "",
    }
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
    q: &str,
    category: &str,
    filter: &str,
) -> bool {
    if !category.is_empty() && category != m.category {
        return false;
    }
    let key = m.uid(l);
    let include = match filter {
        "Due" => profile.due(m, l),
        "Unfinished" => !profile.done(m, l),
        "Bookmarks" => profile.bookmarks.contains(&key),
        "Code" => l.exercise.code(),
        "Labs" => l.exercise.lab(),
        "Started" => profile.started(m, l),
        _ => true,
    };
    if !include {
        return false;
    }
    q.is_empty()
        || [
            l.title.as_str(),
            &l.body,
            l.exercise.label(),
            &c.title,
            &m.title,
            &l.exercise.task,
            &m.author,
        ]
        .iter()
        .any(|value| value.to_lowercase().contains(q))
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
    if !profile.reviews.is_empty() {
        let latest = profile
            .history
            .iter()
            .map(|(key, _, pass)| (key, *pass))
            .collect::<HashMap<_, _>>();
        for m in &lib.modules {
            for l in m.path() {
                if !profile.due(m, l) {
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
        for l in c.lessons() {
            if profile.started(m, l) && visible.contains(&m.uid(l)) {
                return Some(Recommendation::ContinueCourse { key: m.uid(l) });
            }
        }
        for l in c.lessons() {
            if !profile.done(m, l) && visible.contains(&m.uid(l)) {
                return Some(Recommendation::NextInCourse { key: m.uid(l) });
            }
        }
    }
    let plan = crate::study::PLAN
        .iter()
        .flat_map(|stage| stage.lessons(lib));
    let other = lib
        .modules
        .iter()
        .flat_map(|m| m.path().into_iter().map(move |l| (m, l)));
    plan.chain(other).find_map(|(m, l)| {
        let key = m.uid(l);
        (visible.contains(&key) && !profile.done(m, l)).then_some(Recommendation::Suggested { key })
    })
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
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
    if filter == "Missed" {
        return missed(lib, profile)
            .into_iter()
            .filter(|key| {
                lib.lookup(key)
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
    for m in &lib.modules {
        for c in &m.courses {
            for l in c.lessons() {
                let key = m.uid(l);
                if (filter == "History" && !recent.contains_key(&key))
                    || !matches(m, c, l, profile, &q, category, filter)
                {
                    continue;
                }
                let due = profile.due(m, l);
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
