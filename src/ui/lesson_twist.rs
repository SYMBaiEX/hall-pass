//! Private, optional practice within the current result. Nothing here records a grade.
use super::*;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::LazyLock;

#[derive(serde::Deserialize)]
struct Twist {
    lesson: String,
    exercise: String,
    prompt: String,
    choices: [String; 2],
    correct: usize,
    replies: [String; 2],
}

static TWISTS: LazyLock<Vec<Twist>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../lesson_twists.json")).expect("bundled lesson questions")
});

fn question(lesson: &str, exercise: &str) -> Option<&'static Twist> {
    TWISTS
        .iter()
        .find(|t| t.lesson == lesson && t.exercise == exercise)
}

#[derive(Clone, Copy)]
pub enum Action {
    Toggle,
    Predict(usize),
}

#[derive(Default)]
pub(super) struct Insight {
    // Compare the accepted evaluations without retaining another copy of a learner's work.
    missed: Option<u64>,
    corrected: bool,
    expanded: bool,
    answer: Option<usize>,
}

impl Insight {
    pub(super) fn checked(&mut self, e: &Exercise, input: &str, report: &grade::Report) {
        self.expanded = false;
        self.answer = None;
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
        lesson: &str,
        exercise: &Exercise,
        recorded: bool,
        large: bool,
    ) -> Option<Div> {
        let twist = question(lesson, &exercise.id)?;
        if !recorded
            && !(exercise.id == "ge01-tank-change-checkpoint" && exercise.solution == "900")
        {
            return None;
        }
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
            return Some(panel.child(tank_steps(size)));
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
                        colors().ink
                    };
                    v.child(
                        row()
                            .items_start()
                            .gap(px(space::XS))
                            .child(icon(
                                if correct { "circle-check" } else { "lightbulb" },
                                mark::LARGE,
                                tone,
                            ))
                            .child(
                                txt(reply.clone(), size, colors().ink)
                                    .flex_1()
                                    .min_w_0()
                                    .id("twist-feedback")
                                    .role(Role::Status)
                                    .aria_label(reply),
                            ),
                    )
                })
                .child(txt(
                    "For practice only. Your result stays the same.",
                    ty::CONTROL,
                    colors().soft,
                )),
        )
    }
}

fn tank_steps(size: u16) -> Div {
    let c = colors();
    col().gap(px(space::SM)).children(
        [
            ("Start with 1280 litres.", 1280.),
            ("Pump out 45 × 12 = 540 litres. That leaves 740.", 740.),
            ("Refill once. 740 + 160 = 900 litres.", 900.),
        ]
        .into_iter()
        .map(|(text, litres)| {
            col()
                .gap(px(space::XS))
                .child(txt(text, size, c.ink))
                .child(
                    div().w_full().rounded_full().bg(rgb(c.edge)).child(
                        div()
                            .h(px(6.))
                            .rounded_full()
                            .bg(rgb(c.accent))
                            .w(relative(litres / 1280.)),
                    ),
                )
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::{Action, Insight, TWISTS, question};

    #[test]
    fn twists_require_both_ids_and_have_two_distinct_responses() {
        assert_eq!(TWISTS.len(), 4);
        for t in TWISTS.iter() {
            assert!(question(&t.lesson, &t.exercise).is_some());
            assert!(question("unrelated", &t.exercise).is_none());
            assert!(question(&t.lesson, "different").is_none());
            assert!(t.correct < t.choices.len());
            assert_ne!(t.choices[0], t.choices[1]);
            assert!(t.replies.iter().all(|reply| !reply.trim().is_empty()));
        }
    }

    #[test]
    fn a_prediction_belongs_only_to_the_open_receipt() {
        let mut insight = Insight::default();
        insight.activate(Action::Predict(0));
        assert!(insight.answer.is_none());
        insight.activate(Action::Toggle);
        insight.activate(Action::Predict(1));
        insight.activate(Action::Predict(0));
        insight.activate(Action::Toggle);
        insight.activate(Action::Toggle);
        assert_eq!(insight.answer, Some(0));
    }
}
