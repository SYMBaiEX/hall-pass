//! Shared queue ordering and search. Entries reference lessons by stable ID.
use crate::{Exercise, Library, Profile};
use std::collections::HashMap;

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

pub const FILTERS: [&str; 8] = [
    "",
    "Due",
    "Started",
    "Unfinished",
    "Bookmarks",
    "Code",
    "Labs",
    "History",
];

pub fn queue(
    lib: &Library,
    profile: &Profile,
    query: &str,
    category: &str,
    filter: &str,
) -> Vec<String> {
    let q = query.trim().to_lowercase();
    let mut out = Vec::new();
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
        if !category.is_empty() && category != m.category {
            continue;
        }
        for c in &m.courses {
            for l in c.lessons() {
                let key = m.uid(l);
                let due = profile.due(m, l);
                let include = match filter {
                    "Due" => due,
                    "Unfinished" => !profile.done(m, l),
                    "Bookmarks" => profile.bookmarks.contains(&key),
                    "History" => recent.contains_key(&key),
                    "Code" => l.exercise.code(),
                    "Labs" => l.exercise.lab(),
                    "Started" => profile.started(m, l),
                    _ => true,
                };
                if !include {
                    continue;
                }
                if !q.is_empty()
                    && ![
                        l.title.as_str(),
                        &l.body,
                        l.exercise.label(),
                        &c.title,
                        &m.title,
                        &l.exercise.task,
                        &m.author,
                    ]
                    .iter()
                    .any(|value| value.to_lowercase().contains(&q))
                {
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
