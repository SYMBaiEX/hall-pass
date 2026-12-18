//! Independently implemented programs and plausible near misses against the real lesson harnesses.
use hall_pass::{Library, grade::evaluate};
use std::path::Path;

#[test]
fn proof_numeric_and_inference_labs_grade_behavior() {
    let dir = tempfile::tempdir().unwrap();
    let lib = Library::load(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages"),
        dir.path(),
    );
    let check = |id: &str, source: &str, expected: bool| {
        let e = &lib
            .lookup(&format!("org.hallpass.cs/{id}"))
            .unwrap()
            .3
            .exercise;
        let result = evaluate(e, source);
        assert!(
            result.comparison.is_some(),
            "{id} did not run: {}",
            result.output
        );
        assert_eq!(result.pass, expected, "{id}: {}", result.output);
    };
    let search = r#"
def lower_bound(values, target):
    def find(i, j):
        if i == j:
            return i
        m = i + (j - i) // 2
        return find(m + 1, j) if values[m] < target else find(i, m)
    return find(0, len(values))
"#;
    let id = "cs11-half-open-binary-search";
    check(id, search, true);
    check(id, &search.replace("< target", "<= target"), false);
    check(
        id,
        "def lower_bound(values, target):\n    return sum(x < target for x in values)",
        false,
    );
    let projection = r#"
def project_onto_line(v, d):
    norm = sum(x*x for x in d)
    factor = sum(a*b for a,b in zip(v,d)) / norm if norm else 0
    return [round(x*factor, 6) for x in d]
"#;
    let id = "cs12-projection-line";
    check(id, projection, true);
    check(id, &projection.replace("x*factor", "x*abs(factor)"), false);
    let id = "cs12-vectors-bases-rank";
    let rank = &lib
        .lookup(&format!("org.hallpass.cs/{id}"))
        .unwrap()
        .3
        .exercise
        .solution;
    check(id, rank, true);
    check(id, &rank.replace("1e-12", "1e-14"), false);
    let exact = r#"
def exact_signflip_pvalue(before, after):
    diff = [y-x for x,y in zip(before, after)]
    threshold = abs(sum(diff))
    totals = [0]
    for d in diff:
        totals = [a+b for a in totals for b in (d, -d)]
    return sum(abs(x) + 1e-12 >= threshold for x in totals) / len(totals)
"#;
    let id = "cs13-exact-permutation-enumeration";
    check(id, exact, true);
    check(id, &exact.replace("abs(x)", "x"), false);
}
