//! Explicit, practice-only export. Never serialize the profile into a transport record.
use crate::{Library, Profile, achievements::Achievements};
use serde_json::{Value, json};

pub fn export(lib: &Library, p: &Profile) -> Value {
    let mut rows = Vec::new();
    let (active, _) = p.resume_position();
    for m in &lib.modules {
        for l in m.path() {
            let uid = m.uid(l);
            // Native choices store labels. Browser form values are option indices.
            let draft = p.drafts.get(&m.credit(l)).and_then(|text| {
                if !matches!(l.exercise.kind.as_str(), "pick" | "order") {
                    return Some(text.clone());
                }
                text.split('~')
                    .map(|part| {
                        l.exercise
                            .options
                            .iter()
                            .position(|v| v == part)
                            .map(|n| n.to_string())
                    })
                    .collect::<Option<Vec<_>>>()
                    .map(|indices| indices.join("~"))
            });
            let note = p.notes.get(&uid);
            let saved = p.bookmarks.contains(&uid);
            let done = p.done(m, l);
            if done || saved || draft.is_some() || note.is_some() || active == uid {
                rows.push(json!({"module":m.id,"version":m.version,"lesson":l.id,"exercise":l.exercise.id,
                    "draft":draft,"note":note,"bookmark":saved,"practiced":done,"resume":active == uid}));
            }
        }
    }
    json!({"format":"hall-pass.practice/1","lessons":rows,"large":p.large,
        "goal":p.goal(),"medals":Achievements::from_profile(p).earned()})
}

/// Add missing material only. Practice, XP and credentials never enter from a file.
pub fn import(
    lib: &Library,
    profile: &mut Profile,
    bytes: &[u8],
) -> anyhow::Result<(usize, usize)> {
    let value: Value = serde_json::from_slice(bytes)?;
    anyhow::ensure!(
        value["format"] == "hall-pass.practice/1",
        "Choose a Hall Pass practice file"
    );
    let rows = value["lessons"]
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("Missing lessons"))?;
    anyhow::ensure!(rows.len() <= 10_000, "Practice file is too large");
    let mut imported = 0;
    let mut skipped = 0;
    for row in rows {
        let key = format!(
            "{}/{}",
            row["module"].as_str().unwrap_or_default(),
            row["lesson"].as_str().unwrap_or_default()
        );
        let Some((m, _, _, l)) = lib.lookup(&key) else {
            skipped += 1;
            continue;
        };
        if row["version"] != m.version || row["exercise"] != l.exercise.id {
            skipped += 1;
            continue;
        }
        if row["bookmark"] == true && profile.bookmarks.insert(key.clone()) {
            imported += 1;
        }
        if let Some(s) = row["note"].as_str().filter(|v| !v.is_empty()) {
            if s.len() <= 96 * 1024 && !profile.notes.contains_key(&key) {
                profile.notes.insert(key, s.to_owned());
                imported += 1;
            } else {
                skipped += 1;
            }
        }
        if let Some(raw) = row["draft"].as_str() {
            if profile.drafts.contains_key(&m.credit(l)) || raw.len() > 96 * 1024 {
                skipped += 1;
                continue;
            }
            let draft = if matches!(l.exercise.kind.as_str(), "pick" | "order") {
                let Some(labels) = raw
                    .split('~')
                    .map(|n| {
                        n.parse::<usize>()
                            .ok()
                            .and_then(|i| l.exercise.options.get(i))
                            .map(String::as_str)
                    })
                    .collect::<Option<Vec<_>>>()
                else {
                    skipped += 1;
                    continue;
                };
                if l.exercise.kind == "pick" && labels.len() != 1 {
                    skipped += 1;
                    continue;
                }
                labels.join("~")
            } else {
                raw.to_owned()
            };
            if draft != crate::practice::initial(&l.exercise) {
                profile.set_draft(m, l, draft);
                imported += 1;
            }
        }
    }
    Ok((imported, skipped))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_choices_and_keep_newer_work() {
        let lib = Library::load(
            &crate::resources().join("marketplace/packages"),
            &crate::resources().join("unused"),
        );
        let mut p = Profile::default();
        for m in &lib.modules {
            for l in m
                .path()
                .into_iter()
                .filter(|l| matches!(l.exercise.kind.as_str(), "pick" | "order"))
                .take(2)
            {
                p.drafts.insert(m.credit(l), l.exercise.options[0].clone());
                p.notes.insert(m.uid(l), "a note".into());
                p.bookmarks.insert(m.uid(l));
                p.completed.insert(m.credit(l), crate::today());
            }
        }
        assert!(!p.drafts.is_empty());
        let bytes = serde_json::to_vec(&export(&lib, &p)).unwrap();
        let mut dest = Profile::default();
        import(&lib, &mut dest, &bytes).unwrap();
        assert_eq!(dest.drafts, p.drafts);
        assert_eq!(dest.notes, p.notes);
        assert_eq!(dest.bookmarks, p.bookmarks);
        assert!(dest.completed.is_empty());
        for v in dest.drafts.values_mut() {
            *v = "newer".into()
        }
        assert_eq!(import(&lib, &mut dest, &bytes).unwrap().0, 0);
        assert!(dest.drafts.values().all(|v| v == "newer"));
    }
    #[test]
    fn handoff_is_scoped_to_current_library_and_omits_identity() {
        let lib = Library::load(
            &crate::resources().join("marketplace/packages"),
            &crate::resources().join("unused"),
        );
        let m = &lib.modules[0];
        let l = m
            .ordered()
            .find(|l| !matches!(l.exercise.kind.as_str(), "pick" | "order"))
            .unwrap();
        let mut p = Profile {
            name: "UNRELATED".into(),
            active: m.uid(l),
            ..Profile::default()
        };
        p.credentials.insert("UNRELATED".into(), crate::today());
        p.drafts.insert(m.credit(l), "working".into());
        p.notes.insert("orphan".into(), "UNRELATED".into());
        let out = export(&lib, &p);
        assert_eq!(out["lessons"][0]["draft"], "working");
        assert_eq!(out["lessons"][0]["resume"], true);
        assert!(!out.to_string().contains("UNRELATED"));
    }
}
