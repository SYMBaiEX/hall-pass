//! Only exercise the checked-in curriculum and examples. Never scan installed packages here.
use anyhow::Result;
use chrono::Days;
use hall_pass::{
    Exercise, Library, Profile, date,
    grade::{answer_format_advice, evaluate, quantum},
    parse,
};
use tempfile::tempdir;

const STARTER: &[u8] = include_bytes!("../templates/starter.json");

#[test]
fn all_lessons_support_retry_credit_and_restart() -> Result<()> {
    let dir = tempdir()?;
    let file = dir.path().join("profile.json");
    let day = date("2026-12-15")?;
    let tomorrow = day + Days::new(1);
    let mut p = Profile::load(&file)?;
    let mut points = 0usize;
    let mut attempts = 0;
    let bundled = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("modules");
    let library = Library::load(&bundled, dir.path());
    assert!(library.errors.is_empty(), "{:?}", library.errors);
    assert!(!library.modules.is_empty());
    let examples = [
        parse(
            include_bytes!("../registry/packages/edu.fieldnotes.json"),
            false,
        )?,
        parse(STARTER, false)?,
    ];
    for m in library.modules.into_iter().chain(examples) {
        let lessons = m.path();
        let mut finished = 0;
        for l in &lessons {
            let e = &l.exercise;
            #[cfg(not(target_os = "macos"))]
            if e.kind == "py" {
                continue;
            }
            let uid = m.uid(l);
            let key = m.credit(l);
            assert!(
                !e.hint.trim().is_empty() && !e.feedback.trim().is_empty(),
                "{uid}"
            );

            // A circuit may legitimately target the empty sequence. Give it a different state.
            let wrong = match e.kind.as_str() {
                "circuit" | "pair" => {
                    let gate = if e.kind == "pair" { "X0" } else { "X" };
                    if evaluate(e, "").pass { gate } else { "" }
                }
                "pick" => e
                    .options
                    .iter()
                    .find(|v| **v != e.solution)
                    .unwrap()
                    .as_str(),
                "order" => e.solution.split('~').next().unwrap(),
                _ if e.code() => e.starter.as_str(),
                _ => "incorrect",
            };
            let failed = evaluate(e, wrong);
            assert!(!failed.pass, "{uid} unexpectedly passed with {wrong:?}");
            assert!(!failed.output.is_empty(), "{uid}");
            if e.code() {
                assert!(
                    failed.output.contains("Expected\n"),
                    "{uid}: {}",
                    failed.output
                );
            }
            assert_eq!(p.submit(&m, l, failed.pass, day), 0);
            assert!(!p.done(&m, l));
            assert_eq!(p.reviews[&key], (day, 0));

            // Run has no credit. Submit records its result, then a repeat earns zero.
            let run = evaluate(e, &e.solution);
            assert!(run.pass, "{uid}: {}", run.output);
            assert!(!run.output.is_empty(), "{uid}");
            if e.code() {
                let expected = e.expected.trim_end_matches(['\r', '\n']);
                assert_eq!(
                    run.output,
                    format!("Expected\n{expected}\n\nActual\n{expected}"),
                    "{uid}"
                );
            }
            assert_eq!(p.xp(), points);
            assert_eq!(p.history.len(), attempts + 1);
            assert!(!p.done(&m, l));
            assert_eq!(p.submit(&m, l, run.pass, day), e.xp);
            assert_eq!(p.submit(&m, l, run.pass, day), 0);
            assert_eq!(p.reviews[&key], (tomorrow, 1));
            assert_eq!(p.coding.contains(&key), e.code());
            assert_eq!(
                &p.history[attempts..],
                &[
                    (uid.clone(), day, false),
                    (uid.clone(), day, true),
                    (uid, day, true)
                ]
            );
            attempts += 3;
            points += usize::from(e.xp);
            finished += 1;
            assert_eq!(p.xp(), points);
            assert_eq!(
                p.credentials.contains_key(&m.id),
                m.certificate && finished == lessons.len()
            );
        }
        p.save(&file)?;
        p = Profile::load(&file)?;
        assert_eq!(p.xp(), points);
        assert_eq!(p.history.len(), attempts);
        assert_eq!(p.count(&m, &lessons), finished);
        assert_eq!(
            p.credentials.contains_key(&m.id),
            m.certificate && finished == lessons.len()
        );
        for course in &m.courses {
            let badges = if course.project {
                &p.projects
            } else {
                &p.courses
            };
            assert_eq!(
                badges.contains(&format!("{}/course/{}", m.id, course.id)),
                course.lessons().iter().all(|l| p.done(&m, l))
            );
        }
        for l in lessons {
            #[cfg(not(target_os = "macos"))]
            if l.exercise.kind == "py" {
                continue;
            }
            assert_eq!(p.points[&m.credit(l)], l.exercise.xp);
            assert_eq!(p.submit(&m, l, true, tomorrow), 0);
            assert_eq!(p.reviews[&m.credit(l)], (tomorrow + Days::new(2), 2));
            attempts += 1;
        }
        assert_eq!(p.xp(), points);
    }
    Ok(())
}

fn exercise(kind: &str, target: &str) -> Exercise {
    let mut e = parse(STARTER, false).unwrap().path()[0].exercise.clone();
    e.kind = kind.to_owned();
    e.solution = target.to_owned();
    e.expected = target.to_owned();
    e
}

#[test]
fn oracle_experiment_checks_both_queries() {
    let mut e = exercise("pair", "H0 X1 H1 CX H0");
    assert!(evaluate(&e, "X0 X1 H1").pass);
    e.compare_oracle = true;
    assert!(!evaluate(&e, "X0 X1 H1").pass);
    assert!(!evaluate(&e, "CX X0 X1 H1").pass);
    assert!(!evaluate(&e, "H0 X1 H1 CX CX CX H0").pass);
    assert!(evaluate(&e, "X1 H0 H1 CX H0").pass);
}

#[test]
fn answer_and_order_edges() {
    let pump = exercise("answer", "900");
    for input in ["900 L", "560 litres", "1,200"] {
        let result = evaluate(&pump, input);
        assert!(!result.pass && result.output.contains("units"));
        assert!(!result.output.contains("900"));
    }
    assert!(!evaluate(&pump, "560").output.contains("units"));
    assert!(evaluate(&pump, "900").pass);
    let number = exercise("answer", "2");
    assert!(evaluate(&number, " 2.000000001 ").pass);
    assert!(!evaluate(&number, "2.000001").pass);
    assert!(!evaluate(&number, "NaN").pass);
    assert!(evaluate(&exercise("answer", "Alpha"), " ALPHA ").pass);
    let mut order = exercise("order", "a~b~c");
    order.options = vec!["b".into(), "c".into(), "a".into()];
    let partial = evaluate(&order, "a~c~b");
    assert!(!partial.pass && partial.output.contains("1 / 3"));
    assert!(!evaluate(&order, "a~b~c~a").pass);
}

#[test]
fn simulations_check_boundaries_and_alternate_solutions() {
    for (kind, good, alternate, bad) in [
        ("hash", "HAll Pass", "Hall PasS", "Hall Pass"),
        ("sig", "Pay 5", "Pay 5", "Pay 5 "),
        ("mine", "52", "52", "-1"),
        ("utxo", "5+8", "8+5", "3+5+5"),
        ("locks", "A+C", "C+A", "A+B"),
        ("tlv", "7", "7", "6"),
        ("votes", "60,60", "79,100", "80,60"),
        ("votes", "60,60", "75,95", "60,59"),
        ("line", "2,1", "2,1", "1,2"),
        ("rate", "0.5", "0.50", "0.6"),
        ("pods", "5", "5", "6"),
    ] {
        let e = exercise(kind, good);
        assert!(evaluate(&e, alternate).pass, "{kind}: {alternate}");
        assert!(!evaluate(&e, bad).pass, "{kind}: {bad}");
    }
}

#[test]
fn circuits_compare_amplitudes_including_relative_signs() {
    let one = exercise("circuit", "H");
    assert!(evaluate(&one, "X Z X H").pass); // global minus
    assert!(!evaluate(&one, "H Z").pass);
    let bell = exercise("pair", "H0 CX");
    assert!(evaluate(&bell, "H0 CX X0 X1").pass);
    assert!(!evaluate(&bell, "H0 CX Z0").pass);
    assert_eq!(quantum("X0 CX", true).unwrap(), vec![0., 0., 0., 1.]);
    assert_eq!(quantum("X1 CX", true).unwrap(), vec![0., 1., 0., 0.]);
    assert!(quantum("H0", false).is_none());
    assert!(quantum("H", true).is_none());
    assert!(quantum(&"H ".repeat(91), false).is_none());
}

#[test]
fn javascript_shares_helpers_but_each_run_starts_fresh() {
    let mut e = exercise("js", "12\r\n");
    e.files.insert("b".into(), "let value = base + 1".into());
    e.files.insert("a".into(), "const base = 5".into());
    e.tests = "console.log(value)".into();
    assert!(evaluate(&e, "value *= 2").pass);
    let next = evaluate(&e, "");
    assert!(!next.pass && next.output.ends_with("Actual\n6"));
    e.tests.clear();
    assert!(!evaluate(&e, "console.log('12 ')").pass);
    let thrown = evaluate(&e, "throw new Error('bad input')");
    assert!(!thrown.pass && thrown.output.contains("bad input"));
    let oversized = evaluate(&e, &"a".repeat(96000));
    assert!(!oversized.pass && oversized.output.contains("Editor limit"));
}

#[test]
fn typescript_catches_type_errors_even_when_output_would_match() {
    let bad = evaluate(&exercise("ts", "3"), "const x: string = 3; console.log(x)");
    assert!(!bad.pass && bad.output.contains("TS2322"), "{}", bad.output);
}

#[test]
fn sqlite_formats_nulls_resets_and_bounds_output() {
    let mut e = exercise("sql", "3,NULL");
    e.tests = "CREATE TABLE t(a,b); INSERT INTO t VALUES (3,NULL);".into();
    assert!(evaluate(&e, "SELECT * FROM t").pass);
    let malformed = evaluate(&e, "SELECT * FROM missing");
    assert!(!malformed.pass && malformed.output.contains("missing"));
    let large = evaluate(&e, "SELECT hex(zeroblob(17000))");
    assert!(
        !large.pass && large.output.contains("32 KB"),
        "{}",
        large.output
    );
    assert!(evaluate(&e, "SELECT * FROM t").pass);
}

#[cfg(target_os = "macos")]
#[test]
fn python_reports_runtime_errors_and_rejects_excess_output() {
    let e = exercise("py", "3");
    let bad = evaluate(&e, "print(1 / 0)");
    assert!(
        !bad.pass && bad.output.contains("ZeroDivisionError"),
        "{}",
        bad.output
    );
    let large = evaluate(&e, "print('a' * 32768, end='')");
    assert!(
        !large.pass && large.output.contains("Too much output"),
        "{}",
        large.output
    );
}
#[test]
fn sql_rejects_fixed_answers_and_starts_every_dataset_clean() {
    let mut e = exercise("sql", "1\n--- edge ---\n4");
    e.tests = "CREATE TABLE t(v); INSERT INTO t VALUES (1);".into();
    e.files.insert(
        "edge".into(),
        "CREATE TABLE t(v); INSERT INTO t VALUES (2),(2);".into(),
    );
    let fixed = evaluate(&e, "SELECT 1");
    assert!(!fixed.pass);
    assert_eq!(fixed.comparison.unwrap().actual, "1\n--- edge ---\n1");
    for sql in ["SELECT sum(v) FROM t", "select SUM(t.v) as total from t"] {
        assert!(evaluate(&e, sql).pass);
    }
}

#[test]
fn recovery_numeric_units_get_format_help_without_new_scoring() {
    let e = exercise("answer", "900");
    for input in ["900 L", "900L", "900 litres"] {
        let advice = answer_format_advice(&e, input).unwrap();
        assert!(advice.contains("number only"), "{input}: {advice}");
        assert!(advice.contains("calculation looks right"));
    }
    let wrong = answer_format_advice(&e, "450 L").unwrap();
    assert!(wrong.contains("Check both the calculation"));
    assert!(!wrong.contains("calculation looks right"));
    assert!(answer_format_advice(&e, "900").is_none());
    assert!(answer_format_advice(&exercise("py", "900"), "900 L").is_none());
}

#[test]
fn recovery_blank_answer_points_to_practice() {
    let advice = answer_format_advice(&exercise("answer", "900"), "  ").unwrap();
    assert!(advice.contains("practice check"));
}
