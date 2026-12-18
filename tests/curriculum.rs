//! Check teaching contracts for all official courses, including non-code exercises.
use hall_pass::{Library, grade::evaluate};
use std::{collections::HashSet, path::Path};
#[test]
fn published_paths_have_complete_lessons_and_accessible_assets() {
    let empty = tempfile::tempdir().unwrap();
    let lib = Library::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages"),
        empty.path(),
    );
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    let mut seen = HashSet::new();
    let mut problems = Vec::new();
    for m in lib.modules {
        let path = m.path();
        for a in &m.assets {
            if !path.iter().any(|l| l.assets.contains(&a.id)) {
                problems.push(format!("Unlinked asset {} in {}", a.id, m.title));
            }
        }
        for l in path {
            let e = &l.exercise;
            let uid = m.uid(l);
            assert!(seen.insert(uid.clone()), "{uid}");
            for (name, field) in [
                ("example", &l.example),
                ("body", &l.body),
                ("hint", &e.hint),
                ("feedback", &e.feedback),
                ("task", &e.task),
            ] {
                if field.trim().is_empty() {
                    problems.push(format!("{uid} missing {name}"));
                }
            }
            match e.kind.as_str() {
                "pick" => {
                    let correct: Vec<_> =
                        e.options.iter().filter(|o| evaluate(e, o).pass).collect();
                    if correct.len() != 1 || correct[0] != &e.solution {
                        problems.push(format!("{uid} ambiguous key"));
                    }
                }
                "order" => {
                    let mut steps: Vec<_> = e.solution.split('~').collect();
                    steps.swap(0, 1);
                    if evaluate(e, &steps.join("~")).pass {
                        problems.push(format!("{uid} accepts swapped steps"));
                    }
                }
                "answer" => {
                    if let Ok(x) = e.solution.parse::<f64>()
                        && (!evaluate(e, &format!(" {x:.12} ")).pass
                            || evaluate(e, &format!("{}", x + 1.)).pass)
                    {
                        problems.push(format!("{uid} numeric alternatives"));
                    }
                }
                _ => {}
            }
        }
    }
    assert!(!seen.is_empty());
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}
