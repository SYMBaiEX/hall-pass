use hall_pass::{
    Exercise, Module,
    grade::{PORTFOLIO_MAX_BYTES, evaluate, evaluate_with, portfolio_counts},
    parse,
};

const MODEL: &str = "The sum of the first n positive odd numbers equals the square of n for every positive integer n. I will show this by induction. For one term the sum is one, which is the square of one, so the claim starts correctly.

Assume the equality holds for the first k terms, with k a positive integer. The next odd term after twice k minus one is twice k plus one. Adding that term to the assumed sum gives the square of k plus twice k plus one.

That expression factors as the square of the quantity k plus one. We have obtained exactly the required sum for the next index using only the previous equality. The base case and implication establish the claim for every positive integer by induction.";

const ALTERNATIVE: &str = "Picture a square of unit tiles. Start with one tile and build a larger square by adding a border along two adjacent sides at each stage. The side length increases by one after each addition.

When the old side length is k, the border consists of a row of k tiles and a column of k tiles plus a corner tile. This counts the corner exactly once and adds an odd number of tiles.

These borders never overlap and fill the final square. Their sizes start at one and increase by two every time. Counting the tiles by border or by the final side length gives the same total, proving the equality.";

fn exercise() -> Exercise {
    let mut source: Module =
        serde_json::from_slice(include_bytes!("../marketplace/templates/module.json")).unwrap();
    let e = &mut source.courses[0].chapters[0].lessons[0].exercise;
    e.kind = "portfolio".into();
    e.task = "Prove that the first n positive odd integers sum to n squared.".into();
    e.hint = "Try adding one row and one column to a square.".into();
    e.feedback = "Check how your argument accounts for the shared corner or the next term.".into();
    e.solution = MODEL.into();
    e.options = [
        "I stated the range of n.",
        "I justified the size of each added term.",
        "I connected the counting argument to the square.",
    ]
    .map(str::to_string)
    .into();
    e.clone()
}

fn accepts(e: &Exercise) -> bool {
    let mut source: Module =
        serde_json::from_slice(include_bytes!("../marketplace/templates/module.json")).unwrap();
    source.courses[0].chapters[0].lessons[0].exercise = e.clone();
    parse(&serde_json::to_vec(&source).unwrap(), false).is_ok()
}

fn excerpt(sizes: [usize; 3]) -> String {
    MODEL
        .split("\n\n")
        .zip(sizes)
        .map(|(text, size)| {
            text.split_whitespace()
                .take(size)
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[test]
fn a_different_proof_is_ready_for_human_review() {
    let e = exercise();
    assert!(e.portfolio() && !e.lab() && !e.code());
    assert_eq!(e.label(), "Portfolio");
    assert!(accepts(&e));
    for text in [MODEL, ALTERNATIVE] {
        let report = evaluate_with(&e, text, |_, _| panic!("portfolio must never run code"));
        assert!(report.pass, "{}", report.output);
        assert!(report.output.contains("rubric self-review"));
        assert!(report.output.contains("have not been graded"));
        assert!(report.comparison.is_none());
        assert!(!report.output.contains(MODEL));
    }
}

#[test]
fn thresholds_and_line_endings_match_the_editor_counts() {
    let mut e = exercise();
    let response = excerpt([30, 30, 30]);
    assert_eq!(portfolio_counts(&response), (90, 3));
    assert!(evaluate(&e, &response).pass);
    let crlf = response
        .replace("\n\n", "\r\n  \t\r\n")
        .replace("square of", "square\r\nof");
    assert_eq!(portfolio_counts(&crlf), (90, 3));
    assert!(evaluate(&e, &crlf).pass);
    let short = evaluate(&e, &excerpt([30, 29, 30]));
    assert!(!short.pass && short.output.contains("90 words") && short.output.contains("89"));
    assert!(evaluate(&e, &excerpt([40, 38, 12])).pass);
    assert!(!evaluate(&e, &excerpt([40, 39, 11])).pass);
    e.solution = excerpt([40, 40, 40]).replace('\n', "\r\n");
    assert!(accepts(&e));
    e.solution = excerpt([39, 40, 40]);
    assert!(evaluate(&e, &e.solution).pass);
    assert!(!accepts(&e), "a model needs 120 words");
}

#[test]
fn duplicates_trivial_paragraphs_and_filler_do_not_count_as_complete_work() {
    let e = exercise();
    let paragraph = MODEL.split("\n\n").next().unwrap();
    let duplicate = format!(
        "{paragraph}\n\n{}\n\n{}!!!",
        paragraph.to_uppercase(),
        paragraph.replace(' ', " \t ")
    );
    assert_eq!(portfolio_counts(&duplicate), portfolio_counts(paragraph));
    let one = MODEL.replace("\n\n", "\n");
    for bad in [
        String::new(),
        duplicate,
        one.clone(),
        format!("{one}\n\nTitle\n\nConclusion"),
        "⚪ ! # .\n\n".repeat(100),
        "alpha ".repeat(120),
        format!("{}\n\n{}", "filler ".repeat(200), MODEL),
        format!(
            "{}\n\n{}\n\n{}",
            "a b c d e f ".repeat(5),
            "b c d e f a ".repeat(5),
            "c d e f a b ".repeat(5)
        ),
    ] {
        let report = evaluate(&e, &bad);
        assert!(
            !report.pass && report.output.contains("self-review"),
            "{}",
            report.output
        );
    }
    let failure = evaluate(&e, &one);
    assert!(failure.output.contains("blank lines"));
}

#[test]
fn limit_counts_raw_utf8_bytes_before_normalization() {
    let e = exercise();
    let at_limit = format!("{MODEL}{}", " ".repeat(PORTFOLIO_MAX_BYTES - MODEL.len()));
    assert!(evaluate(&e, &at_limit).pass);
    let over = format!("{}Δ", &at_limit[..PORTFOLIO_MAX_BYTES - 1]);
    assert_eq!(over.chars().count(), PORTFOLIO_MAX_BYTES);
    let result = evaluate(&e, &over);
    assert!(!result.pass && result.output.contains("UTF-8 bytes"));
    assert_eq!(portfolio_counts(&over), (0, 0));
    assert!(!accepts(&Exercise {
        solution: over,
        ..e
    }));
}

#[test]
fn authoring_rejects_invalid_rubrics_and_code_only_fields() {
    let mut e = exercise();
    for n in 0..=6 {
        e.options = (0..n)
            .map(|i| format!("I justified step {i} of the proof."))
            .collect();
        assert_eq!(accepts(&e), (3..=5).contains(&n));
    }
    for invalid in [
        "  ",
        "one~two",
        "I stated the range of n.",
        " I  STATED the range of N.",
    ] {
        let mut e = exercise();
        e.options[1] = invalid.into();
        assert!(!accepts(&e), "accepted {invalid:?}");
    }
    for bad in [
        Exercise {
            solution: MODEL.replace("\n\n", " "),
            ..exercise()
        },
        Exercise {
            expected: "1".into(),
            ..exercise()
        },
        Exercise {
            starter: "draft".into(),
            ..exercise()
        },
        Exercise {
            tests: "test".into(),
            ..exercise()
        },
        Exercise {
            files: [("draft".into(), "copy".into())].into(),
            ..exercise()
        },
        Exercise {
            compare_oracle: true,
            ..exercise()
        },
    ] {
        assert!(!accepts(&bad));
    }
}

#[test]
fn assignment_lengths_apply_before_review_and_to_the_authored_model() {
    let mut e = exercise();
    let n = portfolio_counts(MODEL).0 as u16;
    e.min_words = 100;
    e.max_words = n;
    assert!(accepts(&e));
    assert!(evaluate(&e, MODEL).pass);
    let short = evaluate(&e, &excerpt([30, 29, 40]));
    assert!(
        !short.pass && short.output.contains("100 words"),
        "{}",
        short.output
    );
    assert!(evaluate(&e, &excerpt([30, 30, 40])).pass);
    let long = evaluate(&e, &format!("{MODEL} Reconsider."));
    assert!(!long.pass && long.output.contains("at most"));
    e.max_words = n - 1;
    assert!(!accepts(&e));
    e.max_words = 0;
    e.min_words = n + 1;
    assert!(!accepts(&e));
    e.min_words = 89;
    assert!(!accepts(&e));
    e.min_words = 120;
    e.max_words = 119;
    assert!(!accepts(&e));
    e.kind = "answer".into();
    e.options.clear();
    e.solution = "1".into();
    assert!(!accepts(&e));
}
