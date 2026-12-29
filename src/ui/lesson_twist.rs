//! Private, optional practice within the current result. Nothing here records a grade.
use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
pub(super) struct Twist {
    pub(super) lesson: String,
    pub(super) exercise: String,
    pub(super) path: String,
    pub(super) revision: String,
    #[cfg(not(target_family = "wasm"))]
    #[serde(rename = "nativeDigest")]
    pub(super) native_digest: String,
    pub(super) steps: Vec<String>,
    pub(super) prompt: String,
    pub(super) choices: [String; 2],
    pub(super) correct: usize,
    pub(super) replies: [String; 2],
}

pub(super) static TWISTS: LazyLock<Vec<Twist>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../lesson_twists.json")).expect("bundled lesson questions")
});

// A single index backs lesson feedback and the practice queue. Match all
// identities again on use, since installed courses can supply arbitrary IDs.
static BY_LESSON: LazyLock<std::collections::HashMap<&'static str, usize>> = LazyLock::new(|| {
    TWISTS
        .iter()
        .enumerate()
        .map(|(index, t)| (t.lesson.as_str(), index))
        .collect()
});

pub(super) fn index(path: &str, lesson: &str, exercise: &str) -> Option<usize> {
    let i = *BY_LESSON.get(lesson)?;
    let t = &TWISTS[i];
    (t.path == path && t.exercise == exercise).then_some(i)
}

// Native lessons deserialize the exercise with defaults. The bank records the
// same normalized fingerprint, in addition to the raw catalog revision used by web.
#[cfg(not(target_family = "wasm"))]
pub(super) fn native_revision(path: &str, lesson: &str, exercise: &Exercise) -> &'static str {
    index(path, lesson, &exercise.id)
        .map(|i| &TWISTS[i])
        .filter(|t| t.native_digest == crate::progress::fingerprint(exercise))
        .map_or("", |t| t.revision.as_str())
}

fn question(path: &str, lesson: &str, exercise: &str, revision: &str) -> Option<&'static Twist> {
    let t = &TWISTS[index(path, lesson, exercise)?];
    (!revision.is_empty() && t.revision == revision && (2..=3).contains(&t.steps.len()))
        .then_some(t)
}

#[derive(Clone, Copy)]
pub enum Action {
    Toggle,
    RevealStep,
    Predict(usize),
}

#[derive(Default)]
pub(super) struct Insight {
    // Compare the accepted evaluations without retaining another copy of a learner's work.
    missed: Option<u64>,
    corrected: bool,
    expanded: bool,
    answer: Option<usize>,
    revealed_steps: usize,
}

impl Insight {
    pub(super) fn checked(&mut self, e: &Exercise, input: &str, report: &grade::Report) {
        self.expanded = false;
        self.answer = None;
        self.revealed_steps = 0;
        self.corrected = false;
        if e.portfolio()
            || input.trim().is_empty()
            || grade::answer_format_advice(e, input).is_some()
            || (e.code() && report.comparison.is_none())
        {
            return;
        }
        let mut signature = DefaultHasher::new();
        (e.id.as_str(), input).hash(&mut signature);
        let response = signature.finish();
        if report.pass {
            self.corrected = self.missed.take().is_some_and(|last| last != response);
        } else {
            self.missed = Some(response);
        }
    }

    pub(super) fn corrected(&self) -> bool {
        self.corrected
    }

    pub(super) fn activate(&mut self, action: Action) {
        match action {
            Action::Toggle => self.expanded = !self.expanded,
            Action::RevealStep if self.expanded => {
                self.revealed_steps = (self.revealed_steps.max(1) + 1).min(3)
            }
            Action::RevealStep => {}
            Action::Predict(i) if self.expanded && i < 2 => self.answer = Some(i),
            Action::Predict(_) => {}
        }
    }

    #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
    pub(crate) fn snapshot(&self) -> (bool, Option<usize>) {
        (self.expanded, self.answer)
    }

    pub(super) fn panel(
        &self,
        cx: &Cx,
        (path, lesson): (&str, &str),
        revision: &str,
        exercise: &Exercise,
        recorded: bool,
        large: bool,
    ) -> Option<Div> {
        let twist = question(path, lesson, &exercise.id, revision)?;
        let label = match (recorded, self.expanded) {
            (false, false) => "See why",
            (false, true) => "Hide steps",
            (true, false) => "Try a twist",
            (true, true) => "Close twist",
        };
        let toggle = row().child(
            key_button(cx, label, "", Act::ExploreAnswer(Action::Toggle), false)
                .aria_expanded(self.expanded),
        );
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let toggle = toggle.on_children_prepainted(move |bounds, _, _| {
            if recorded {
                smoke::companion::remember("Lesson twist", bounds[0].center());
            }
        });
        let panel = col().min_w_0().gap(px(space::SM)).child(toggle);
        if !self.expanded {
            return Some(panel);
        }
        let size = if large { ty::READING_LARGE } else { ty::BODY };
        if !recorded {
            let tank = exercise.id == "ge01-tank-change-checkpoint" && exercise.solution == "900";
            return Some(panel.child(worked_steps(
                twist,
                tank,
                self.revealed_steps.max(1),
                size,
                cx,
            )));
        }
        let options =
            row()
                .flex_wrap()
                .gap(px(space::XS))
                .children(twist.choices.iter().enumerate().map(|(index, text)| {
                    key_chip(
                        cx,
                        text,
                        self.answer == Some(index),
                        Act::ExploreAnswer(Action::Predict(index)),
                    )
                    .min_h(px(if cfg!(target_os = "ios") { 44. } else { 36. }))
                }));
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let options = options.on_children_prepainted(|bounds, _, _| {
            smoke::companion::remember("Lesson choice 0", bounds[0].center());
            smoke::companion::remember("Lesson choice 1", bounds[1].center());
        });
        Some(
            panel
                .child(txt(twist.prompt.clone(), size, colors().ink))
                .child(options)
                .when_some(self.answer, |v, i| {
                    let correct = twist.correct == i;
                    let reply = format!(
                        "{} {}",
                        if correct { "Correct." } else { "Try again." },
                        twist.replies[i]
                    );
                    let tone = if correct {
                        colors().green
                    } else {
                        colors().accent
                    };
                    let feedback = row()
                        .items_start()
                        .gap(px(space::XS))
                        .child(answer_mark(correct, mark::LARGE, tone, !material::motion()))
                        .child(
                            txt(reply.clone(), size, tone)
                                .flex_1()
                                .min_w_0()
                                .id("twist-feedback")
                                .role(Role::Status)
                                .aria_label(reply),
                        );
                    v.child(material::reveal(("twist-feedback", i), feedback))
                })
                .child(txt(
                    "For practice only. Your result stays the same.",
                    ty::CONTROL,
                    colors().soft,
                )),
        )
    }
}

fn worked_steps(twist: &Twist, tank: bool, revealed: usize, size: u16, cx: &Cx) -> Div {
    let c = colors();
    let count = twist.steps.len().min(revealed);
    let progress = format!("Step {count} of {}", twist.steps.len());
    let announcement = format!("{progress}. {}", twist.steps[count - 1]);
    col()
        .min_w_0()
        .gap(px(space::SM))
        .child(
            txt(progress, ty::CONTROL, c.soft)
                .id("worked-step-progress")
                .role(Role::Status)
                .aria_label(announcement),
        )
        .children(twist.steps.iter().take(count).enumerate().map(|(i, text)| {
            let step = col()
                .min_w_0()
                .gap(px(space::XS))
                .child(txt(text.clone(), size, c.ink));
            if tank {
                let litres = [1280., 740., 900.][i];
                let fraction = litres / 1280.;
                let fill = div()
                    .h(px(6.))
                    .rounded_full()
                    .bg(rgb(c.accent))
                    .w(relative(fraction));
                #[cfg(target_os = "macos")]
                if material::motion() && look().modern() {
                    let animation =
                        Animation::new(Duration::from_millis(280)).with_easing(mac::motion::reveal);
                    let fill = fill.with_animation(("tank-step", i), animation, move |v, t| {
                        v.w(relative(fraction * t))
                    });
                    return step.child(div().w_full().rounded_full().bg(rgb(c.edge)).child(fill));
                }
                step.child(div().w_full().rounded_full().bg(rgb(c.edge)).child(fill))
            } else {
                step
            }
        }))
        .when(count < twist.steps.len(), |v| {
            v.child(
                row().child(
                    key_button(
                        cx,
                        "Next step",
                        "arrow-right",
                        Act::ExploreAnswer(Action::RevealStep),
                        false,
                    )
                    .min_h(px(if cfg!(target_os = "ios") { 44. } else { 36. })),
                ),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::{Action, Insight, TWISTS, question};

    #[test]
    fn twists_require_both_ids_and_have_two_distinct_responses() {
        assert!(TWISTS.len() >= 4);
        for t in TWISTS.iter() {
            assert!(question(&t.path, &t.lesson, &t.exercise, &t.revision).is_some());
            assert!(question("unrelated", &t.lesson, &t.exercise, &t.revision).is_none());
            assert!(question(&t.path, "unrelated", &t.exercise, &t.revision).is_none());
            assert!(question(&t.path, &t.lesson, "different", &t.revision).is_none());
            assert!(question(&t.path, &t.lesson, &t.exercise, "stale").is_none());
            assert!((2..=3).contains(&t.steps.len()));
            assert!(t.steps.iter().all(|step| !step.trim().is_empty()));
            assert!(t.correct < t.choices.len());
            assert_ne!(t.choices[0], t.choices[1]);
            assert!(t.replies.iter().all(|reply| !reply.trim().is_empty()));
        }
    }

    #[cfg(not(target_family = "wasm"))]
    #[test]
    fn explanations_match_the_actual_installed_exercises() {
        let mut modules = std::collections::BTreeMap::new();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("marketplace/packages");
        for t in TWISTS.iter() {
            let module: &hall_pass::Module = modules.entry(&t.path).or_insert_with(|| {
                let file = root.join(format!("{}.json", t.path));
                serde_json::from_slice(&std::fs::read(file).unwrap()).unwrap()
            });
            let mut exercise = module
                .ordered()
                .find(|l| l.id == t.lesson)
                .unwrap()
                .exercise
                .clone();
            assert_eq!(
                super::native_revision(&t.path, &t.lesson, &exercise),
                t.revision,
                "{}",
                t.lesson
            );
            exercise.task.push('!');
            assert!(super::native_revision(&t.path, &t.lesson, &exercise).is_empty());
        }
        assert_eq!(super::BY_LESSON.len(), TWISTS.len());
    }

    #[test]
    fn a_prediction_belongs_only_to_the_open_receipt() {
        let mut insight = Insight::default();
        insight.activate(Action::Predict(0));
        insight.activate(Action::RevealStep);
        assert!(insight.answer.is_none());
        assert_eq!(insight.revealed_steps, 0);
        insight.activate(Action::Toggle);
        insight.activate(Action::RevealStep);
        assert_eq!(insight.revealed_steps, 2);
        insight.activate(Action::RevealStep);
        assert_eq!(insight.revealed_steps, 3);
        insight.activate(Action::Predict(1));
        insight.activate(Action::Predict(0));
        insight.activate(Action::Toggle);
        insight.activate(Action::Toggle);
        assert_eq!(insight.answer, Some(0));
    }
}
