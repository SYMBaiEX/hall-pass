//! Confirm the exact programs the two official AI engineering paths grade offline.
use anyhow::Result;
use hall_pass::{Library, Profile, grade::evaluate, practice::queue};
use std::path::Path;

#[test]
fn both_installed_paths_are_discoverable_offline() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages");
    let lib = Library::load(&root, dir.path());
    assert!(lib.errors.is_empty(), "{:?}", lib.errors);
    let p = Profile::default();
    for (slug, title, total, coded) in [
        ("vibe-coding", "vibe coding", 22, 6),
        ("agentic-engineering", "agentic engineering", 40, 15),
    ] {
        let official = format!("org.hallpass.{slug}");
        let m = lib.modules.iter().find(|m| m.id == official).unwrap();
        assert!(!lib.origins.contains_key(&format!("local.hallpass.{slug}")));
        assert_eq!(m.path().len(), total);
        assert!(m.certificate);
        for (filter, expected) in [("", total), ("Code", coded)] {
            let hits = queue(&lib, &p, title, "AI", filter);
            assert_eq!(
                hits.iter()
                    .filter(|key| key.starts_with(&format!("{official}/")))
                    .count(),
                expected
            );
        }
    }
    Ok(())
}

#[test]
fn grader_distinguishes_equivalent_programs_from_incomplete_checks() -> Result<()> {
    let dir = tempfile::tempdir()?;
    let lib = Library::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages"),
        dir.path(),
    );
    let verify = |step: &str, source: &str, should_pass: bool| {
        let e = &lib
            .lookup(&format!("org.hallpass.{step}"))
            .unwrap()
            .3
            .exercise;
        let r = evaluate(e, source);
        assert!(r.comparison.is_some(), "{step} did not run: {}", r.output);
        assert_eq!(r.pass, should_pass, "{step}: {}", r.output);
    };
    for (size, valid) in [("0", false), ("0.5", false), ("1", true)] {
        verify(
            "vibe-coding/test-the-test",
            &format!("function check(book) {{ return book({size}, {size}) === 'book' }}"),
            valid,
        );
    }
    verify(
        "agentic-engineering/atlas-lookup",
        r#"
        function observe(id) {
          return scope.includes(id) ? cards.find(c => c.id === id)?.count ?? null : null
        }
    "#,
        false,
    );
    verify(
        "agentic-engineering/atlas-lookup",
        r#"
        function observe(id) {
          return cards.find(c => c.id === id && c.verified)?.count ?? null
        }
    "#,
        false,
    );
    verify(
        "agentic-engineering/atlas-policy",
        r#"
        function choose(id, seen) {
          const row = seen.find(x => x.id === id)
          return row ? {op:'draft', id, count:row.count} : {op:'read', id}
        }
    "#,
        false,
    );
    let reordered = r#"
        function advance(rows, action) {
          if (action.op === 'draft' && supported(rows, action)) return 'review'
          if (action.op !== 'read') return 'blocked'
          const count = observe(action.id)
          if (count === null) return 'blocked'
          rows.push({count, verified:true, id:action.id})
          return 'continue'
        }
    "#;
    verify("agentic-engineering/atlas-transition", reordered, true);
    verify(
        "agentic-engineering/atlas-transition",
        &reordered.replace("verified:true", "verified:false"),
        false,
    );
    Ok(())
}
