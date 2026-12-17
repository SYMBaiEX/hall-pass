#[cfg(target_os = "macos")]
use hall_pass::grade::experiment_python;
use hall_pass::{Exercise, grade::evaluate, parse};
use std::time::{Duration, Instant};

const STARTER: &[u8] = include_bytes!("../templates/starter.json");

fn exercise(kind: &str) -> Exercise {
    let mut e = parse(STARTER, false).unwrap().path()[0].exercise.clone();
    e.kind = kind.into();
    e.expected.clear();
    e.tests.clear();
    e.files.clear();
    e
}

#[test]
fn web_execution_keeps_opaque_cancelable_bounded_contract() {
    let web = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/website/execution.js"))
        .unwrap();
    for needle in [
        "frame.sandbox = 'allow-scripts'",
        "default-src 'none'",
        "worker-src blob:",
        "Run cancelled.",
        "port1.postMessage('stop')",
        "w.terminate()",
        "Math.max(1, deadline - Date.now())",
        "buffer.slice(0)",
        "outputBytes >= outputLimit",
        "Unsupported exercise runtime.",
    ] {
        assert!(web.contains(needle), "missing {needle}");
    }
}

#[test]
fn malformed_harness_fails_closed_before_execution() {
    let mut e = exercise("js");
    e.files
        .insert("BAD".into(), "console.log('escaped')".into());
    let report = evaluate(&e, "console.log('escaped')");
    assert!(!report.pass);
    assert!(
        report.output.contains("Invalid exercise files"),
        "{}",
        report.output
    );

    e.files.clear();
    e.tests = "x".repeat(96000);
    let report = evaluate(&e, "console.log('escaped')");
    assert!(!report.pass);
    assert!(
        report.output.contains("Exercise harness limit"),
        "{}",
        report.output
    );
}

#[test]
fn input_limit_is_enforced_in_utf8_bytes() {
    let e = exercise("js");
    let report = evaluate(&e, &"é".repeat(48000));
    assert!(!report.pass);
    assert!(report.output.contains("Editor limit"), "{}", report.output);
}

#[test]
fn javascript_output_limit_is_immediate_and_bounded() {
    let e = exercise("js");
    let report = evaluate(&e, "for (let i = 0; i < 6000; i++) console.log('abcdef')");
    assert!(!report.pass);
    assert!(report.output.contains("32 KB"), "{}", report.output);
    assert!(
        report.output.len() < 6000,
        "unbounded report: {} bytes",
        report.output.len()
    );

    let source = format!("console.log('{}')", "é".repeat(16384));
    let report = evaluate(&e, &source);
    assert!(!report.pass);
    assert!(report.output.contains("32 KB"), "{}", report.output);
}

#[test]
fn javascript_errors_are_bounded() {
    let e = exercise("js");
    let source = format!("throw '{}'", "x".repeat(20000));
    let report = evaluate(&e, &source);
    assert!(!report.pass);
    assert!(
        report.output.len() < 6000,
        "unbounded error report: {} bytes",
        report.output.len()
    );
}

#[test]
fn javascript_infinite_loop_is_interrupted() {
    let e = exercise("js");
    let start = Instant::now();
    let report = evaluate(&e, "while (true) {}");
    assert!(!report.pass);
    assert!(!report.output.is_empty());
    assert!(
        start.elapsed() < Duration::from_secs(6),
        "interrupt took {:?}",
        start.elapsed()
    );
}

#[test]
fn sql_rejects_escape_hatches() {
    let e = exercise("sql");
    for sql in [
        "ATTACH DATABASE '/tmp/hall-pass-runner-limit.db' AS attached",
        "PRAGMA database_list",
        "SELECT load_extension('/tmp/hall-pass-runner-limit.so')",
    ] {
        let report = evaluate(&e, sql);
        assert!(!report.pass, "{sql} unexpectedly passed");
    }
}

#[test]
fn sql_recursive_query_is_interrupted() {
    let e = exercise("sql");
    let start = Instant::now();
    let report = evaluate(
        &e,
        "WITH RECURSIVE x(n) AS (SELECT 1 UNION ALL SELECT n + 1 FROM x) SELECT count(n) FROM x",
    );
    assert!(!report.pass);
    assert!(!report.output.is_empty());
    assert!(
        start.elapsed() < Duration::from_secs(5),
        "interrupt took {:?}",
        start.elapsed()
    );
}

#[cfg(target_os = "macos")]
#[test]
fn python_resource_limits_are_installed_before_user_code() -> anyhow::Result<()> {
    let output =
        experiment_python("import resource\nprint(resource.getrlimit(resource.RLIMIT_CPU)[1])")?;
    let mut lines = output.lines();
    assert_eq!(lines.next(), Some("3"));

    Ok(())
}

#[cfg(target_os = "macos")]
#[test]
fn python_wall_clock_timeout_and_error_output_are_bounded() {
    let start = Instant::now();
    let err = experiment_python("import time\ntime.sleep(30)").unwrap_err();
    assert!(format!("{err:#}").contains("Time limit"), "{err:#}");
    assert!(
        start.elapsed() < Duration::from_secs(8),
        "timeout took {:?}",
        start.elapsed()
    );

    let err = experiment_python("import sys\nsys.stderr.write('x' * 20000)\nraise SystemExit(1)")
        .unwrap_err();
    assert!(
        format!("{err:#}").len() < 5000,
        "unbounded error: {} bytes",
        format!("{err:#}").len()
    );
}
