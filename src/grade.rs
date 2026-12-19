#[path = "check_answer.rs"]
mod check_answer;
use crate::Exercise;
use check_answer::matches_answer;
#[cfg(not(target_arch = "wasm32"))]
#[path = "grade/runner.rs"]
mod runner;
use ed25519_dalek::{Signer, SigningKey, Verifier};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};

pub const PORTFOLIO_MIN_WORDS: usize = 90;
pub const PORTFOLIO_MIN_PARAGRAPHS: usize = 3;
pub const PORTFOLIO_PARAGRAPH_WORDS: usize = 12;
pub const PORTFOLIO_MAX_BYTES: usize = 65_536;
pub(crate) const PORTFOLIO_MODEL_WORDS: usize = 120;

#[derive(Default)]
struct Draft {
    words: usize,
    paragraphs: usize,
    repetitive: bool,
}

// Keep the same deterministic structure check in Hall Pass Marketplace’s catalog.py for author submissions.
fn inspect_draft(input: &str) -> Draft {
    if input.len() > PORTFOLIO_MAX_BYTES {
        return Draft::default();
    }
    let lower = input.to_lowercase();
    let mut seen = HashSet::new();
    let mut frequencies = HashMap::new();
    let mut paragraph = Vec::new();
    let mut draft = Draft::default();
    for line in lower.lines().chain([""]) {
        if !line.trim().is_empty() {
            paragraph.extend(line.split_whitespace().filter_map(|token| {
                let word = token.trim_matches(|ch: char| !ch.is_alphanumeric());
                (!word.is_empty()).then_some(word)
            }));
            continue;
        }
        if paragraph.is_empty() || !seen.insert(paragraph.join(" ")) {
            paragraph.clear();
            continue;
        }
        let length = paragraph.len();
        draft.words += length;
        let mut terms = HashSet::new();
        for word in paragraph.drain(..) {
            *frequencies.entry(word).or_insert(0usize) += 1;
            if word.chars().any(char::is_alphabetic) {
                terms.insert(word);
            }
        }
        if length >= PORTFOLIO_PARAGRAPH_WORDS && terms.len() >= 6 {
            draft.paragraphs += 1;
        }
    }
    draft.repetitive = frequencies.len() < 18 || frequencies.values().any(|n| *n > draft.words / 2);
    draft
}

/// Count words and substantive, distinct paragraphs for the live editor.
/// Oversized drafts return zero counts. Check the byte limit before displaying.
pub fn portfolio_counts(input: &str) -> (usize, usize) {
    let draft = inspect_draft(input);
    (draft.words, draft.paragraphs)
}

pub(crate) fn portfolio_check(
    input: &str,
    minimum: usize,
    maximum: Option<usize>,
) -> (bool, String) {
    if input.len() > PORTFOLIO_MAX_BYTES {
        return (
            false,
            format!(
                "Shorten your draft to {PORTFOLIO_MAX_BYTES} UTF-8 bytes or fewer. Rubric self-review is required before submission."
            ),
        );
    }
    let draft = inspect_draft(input);
    let mut missing = Vec::new();
    if draft.words < minimum {
        missing.push(format!("Write at least {minimum} words. Found {} after excluding duplicate paragraphs and standalone punctuation.", draft.words));
    }
    if let Some(cap) = maximum
        && draft.words > cap
    {
        missing.push(format!(
            "Revise to at most {cap} words. Found {}. Keep the evidence and remove repetition.",
            draft.words
        ));
    }
    if draft.paragraphs < PORTFOLIO_MIN_PARAGRAPHS {
        missing.push(format!("Separate at least {PORTFOLIO_MIN_PARAGRAPHS} distinct paragraphs with blank lines. Each needs {PORTFOLIO_PARAGRAPH_WORDS} words including six different terms with letters. Found {} qualifying paragraphs.", draft.paragraphs));
    }
    if draft.words >= minimum && draft.repetitive {
        missing.push("Replace repeated filler with concrete reasoning or evidence. Use at least 18 distinct terms and avoid repeating one word for over half the draft.".into());
    }
    if missing.is_empty() {
        (
            true,
            format!(
                "Structure ready for rubric self-review. {} words and {} qualifying paragraphs. Review every criterion yourself before submitting. Accuracy and reasoning have not been graded.",
                draft.words, draft.paragraphs
            ),
        )
    } else {
        (
            false,
            format!(
                "Structure check only. {}\nRubric self-review is required before submission.",
                missing.join("\n")
            ),
        )
    }
}

#[derive(Debug, Clone)]
pub struct Report {
    pub pass: bool,
    /// Plain text for terminal clients, interpreted as data by graphical clients.
    pub output: String,
    pub comparison: Option<Comparison>,
}
#[derive(Debug, Clone)]
pub struct Comparison {
    pub expected: String,
    pub actual: String,
}
pub fn hash(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
pub fn quantum(seq: &str, pair: bool) -> Option<Vec<f64>> {
    let n = if pair { 4 } else { 2 };
    let mut v = vec![0.; n];
    v[0] = 1.;
    if seq.len() > 180 {
        return None;
    }
    for g in seq.split_whitespace() {
        if pair && g == "CX" {
            v.swap(2, 3);
            continue;
        }
        let bit = match (g, pair) {
            ("X0" | "Z0" | "H0", true) => 2,
            ("X1" | "Z1" | "H1", true) | ("X" | "H" | "Z", false) => 1,
            _ => return None,
        };
        for i in 0..n {
            if i & bit == 0 {
                let (a, b) = (v[i], v[i + bit]);
                (v[i], v[i + bit]) = match g.as_bytes()[0] {
                    b'X' => (b, a),
                    b'Z' => (a, -b),
                    _ => (
                        (a + b) * std::f64::consts::FRAC_1_SQRT_2,
                        (a - b) * std::f64::consts::FRAC_1_SQRT_2,
                    ),
                };
            }
        }
    }
    Some(v)
}
fn same_state(input: &str, target: &str, pair: bool) -> bool {
    match (quantum(input, pair), quantum(target, pair)) {
        (Some(v), Some(t)) => [1., -1.]
            .iter()
            .any(|m| v.iter().zip(&t).all(|(a, b)| (a - b * m).abs() < 1e-6)),
        _ => false,
    }
}

/// Explain formatting without changing the pass rule or revealing a target.
pub fn answer_format_advice(e: &Exercise, input: &str) -> Option<String> {
    if e.kind != "answer" {
        return None;
    }
    let text = input.trim();
    if text.is_empty() {
        return Some("Enter an answer, then use the practice check.".into());
    }
    let expected = e.solution.trim().parse::<f64>().ok()?;
    if !expected.is_finite() || text.parse::<f64>().is_ok_and(f64::is_finite) {
        return None;
    }
    let number = text.trim_end_matches(|ch: char| {
        ch.is_alphabetic() || ch.is_whitespace() || matches!(ch, '%' | '°' | '/')
    });
    if number.len() < text.len()
        && number
            .parse::<f64>()
            .is_ok_and(|n| (n - expected).abs() < 1e-8)
    {
        return Some(
            "The calculation looks right. Enter the number only, remove the units and check again."
                .into(),
        );
    }
    Some("Check both the calculation and the format. Leave out units, words and commas.".into())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn evaluate(e: &Exercise, input: &str) -> Report {
    evaluate_with(e, input, runner::execute)
}

/// Hosts can supply their own execution adapter, keeping scoring and output
/// normalization consistent across local and hosted environments.
pub fn evaluate_with(
    e: &Exercise,
    input: &str,
    execute: impl FnOnce(&Exercise, &str) -> anyhow::Result<String>,
) -> Report {
    if e.portfolio() {
        let (minimum, maximum) = e.word_bounds();
        let (pass, output) = portfolio_check(input, minimum, maximum);
        return Report {
            pass,
            output,
            comparison: None,
        };
    }
    let s = input.trim();
    let target = &e.solution;
    let pair = || {
        s.split_once(',')
            .and_then(|(a, b)| Some((a.parse::<i32>().ok()?, b.parse::<i32>().ok()?)))
            .unwrap_or((0, 0))
    };
    let (pass, output) = match e.kind.as_str() {
        "hash" => {
            let a = hash("Hall Pass");
            let b = hash(input);
            let changed = a.bytes().zip(b.bytes()).filter(|(a, b)| a != b).count();
            (
                [
                    "HAll Pass",
                    "HaLl Pass",
                    "HalL Pass",
                    "Hall PAss",
                    "Hall PaSs",
                    "Hall PasS",
                ]
                .contains(&input),
                format!(
                    "{changed} of 64 hexadecimal characters changed. The digest still occupies 32 bytes."
                ),
            )
        }
        "sig" => {
            let k = SigningKey::from_bytes(&[37; 32]);
            let signature = k.sign(b"Pay 5");
            let ok = k
                .verifying_key()
                .verify(input.as_bytes(), &signature)
                .is_ok();
            (
                ok,
                format!(
                    "Ed25519 verification   {}  ·  64-byte signature",
                    if ok { "valid" } else { "invalid" }
                ),
            )
        }
        "mine" => {
            let d = hash(&format!("block:7:{s}"));
            (
                s.parse::<u32>().is_ok() && d.starts_with("00"),
                format!("Digest   {d}"),
            )
        }
        "line" => {
            let (w, b) = pair();
            let err = (0..3)
                .map(|x| ((w as f64 - 2.) * x as f64 + b as f64 - 1.).powi(2))
                .sum::<f64>()
                / 3.;
            (err == 0., format!("Mean squared error   {err:.3}"))
        }
        "rate" => {
            let a = s.parse::<f64>().unwrap_or(0.);
            (
                a == 0.5,
                format!("Updated value   {:.2}   ·   target   4.00", 2. + a * 4.),
            )
        }
        "votes" => {
            let (a, b) = pair();
            let ok = (60..80).contains(&a) && (60..=100).contains(&b);
            (
                ok,
                if a >= 80 {
                    "Fast path eligible"
                } else if ok {
                    "Two-round thresholds met"
                } else {
                    "Insufficient votes for finality"
                }
                .to_owned(),
            )
        }
        "pods" => {
            let n = s.parse::<u8>().unwrap_or(1);
            (
                n == 5,
                format!(
                    "Available capacity   {} req/s   ·   load   350 req/s",
                    n.saturating_sub(1) as u32 * 100
                ),
            )
        }
        "tlv" => (
            s == "7",
            format!("Selected offset   {s}   ·   TLV headers occupy four bytes."),
        ),
        "utxo" => {
            let total = s
                .split('+')
                .filter_map(|n| n.parse::<u16>().ok())
                .map(u64::from)
                .sum::<u64>();
            (
                matches!(s, "5+8" | "8+5"),
                format!("Inputs   {total}   ·   Required   13"),
            )
        }
        "locks" => (
            matches!(s, "A+C" | "C+A"),
            format!("Batch   {s}   ·   Check for a shared account with a writer."),
        ),
        "pair" | "circuit" => {
            let ok = same_state(s, target, e.kind == "pair");
            if e.compare_oracle && s.split_whitespace().filter(|g| *g == "CX").count() != 1 {
                (false, "Use exactly one CX for the oracle query".into())
            } else if !ok {
                (
                    false,
                    "Compare signs and probabilities with the target".into(),
                )
            } else if e.compare_oracle {
                // In the constant-zero experiment the query gate is the identity.
                let constant = same_state(&s.replace("CX", ""), &target.replace("CX", ""), true);
                (
                    constant,
                    if constant {
                        "Both oracle experiments passed"
                    } else {
                        "Balanced case passed. Remove CX and check the constant-zero case."
                    }
                    .into(),
                )
            } else {
                (true, "Target state reached".into())
            }
        }
        "answer" => {
            let ok = matches_answer("answer", s, target);
            let output = if ok {
                format!("Your answer   {s}")
            } else {
                answer_format_advice(e, s).unwrap_or_else(|| format!("Your answer   {s}"))
            };
            (ok, output)
        }
        "order" => {
            let hits = s
                .split('~')
                .zip(target.split('~'))
                .take_while(|(a, b)| a == b)
                .count();
            (
                matches_answer("order", s, target),
                format!("Correct leading steps   {hits} / {}", e.options.len()),
            )
        }
        "pick" => (
            matches_answer("pick", s, target),
            format!("Your choice   {s}"),
        ),
        _ if e.code() => {
            return match execute(e, input) {
                Ok(actual) => {
                    let actual = actual.trim_end_matches(['\n', '\r']);
                    let expected = e.expected.trim_end_matches(['\n', '\r']);
                    let pass = actual == expected;
                    let output = format!(
                        "Expected\n{expected}\n\nActual\n{}",
                        if actual.is_empty() {
                            "(no output)"
                        } else {
                            actual
                        }
                    );
                    Report {
                        pass,
                        output,
                        comparison: Some(Comparison {
                            expected: expected.into(),
                            actual: actual.into(),
                        }),
                    }
                }
                Err(err) => Report {
                    pass: false,
                    comparison: None,
                    output: format!("{err:#}\n\nExpected\n{}", e.expected),
                },
            };
        }
        _ => (false, "Unknown exercise".to_owned()),
    };
    Report {
        pass,
        output,
        comparison: None,
    }
}

/// Ungraded notebook. Use the same bounded, isolated interpreter as Python lessons.
/// Only the learner's notebook is executed, with no module-supplied harness.
#[cfg(not(target_arch = "wasm32"))]
pub fn experiment_python(text: &str) -> anyhow::Result<String> {
    runner::experiment(text)
}

fn review_complete(marks: &[Option<bool>], criteria: usize) -> bool {
    criteria > 0 && marks.len() == criteria && marks.iter().all(|mark| *mark == Some(true))
}

/// Checks for an attempted submission, including the learner's explicit marks.
/// The second value controls whether the UI should show the rubric or the draft.
/// A ready draft alone is never a completed self-assessment.
#[cfg(not(target_arch = "wasm32"))]
pub fn review_writing(e: &Exercise, input: &str, marks: Option<&[Option<bool>]>) -> (Report, bool) {
    if !e.portfolio() {
        return (
            Report {
                pass: false,
                output: "Expected a portfolio exercise.".into(),
                comparison: None,
            },
            false,
        );
    }
    let mut report = evaluate(e, input);
    let ready = report.pass;
    if ready
        && let Some(decisions) = marks
        && !review_complete(decisions, e.options.len())
    {
        report.pass = false;
        report.output =
            "Review each criterion. Mark it Met only when you can point to evidence in your draft."
                .into();
    }
    (report, ready)
}

#[cfg(test)]
mod review_tests {
    use super::review_complete;

    #[test]
    fn every_criterion_requires_a_positive_mark() {
        let yes = Some(true);
        assert!(review_complete(&[yes, yes, yes], 3));
        assert!(!review_complete(&[yes, yes, None], 3));
        assert!(!review_complete(&[yes, yes, Some(false)], 3));
        assert!(!review_complete(&[yes, yes, yes], 4));
        assert!(!review_complete(&[], 0));
    }
}
