//! Short, session-only transfer questions for previously completed lessons.
use super::*;
use lesson_twist::TWISTS as QUESTIONS;
use std::collections::VecDeque;

const ROUND_SIZE: usize = 5;

pub(super) struct Entry {
    pub lesson: String,
    pub exercise: String,
    pub revision: String,
    pub path: String,
    pub title: String,
    pub due: bool,
    pub open: Act,
}

#[derive(Clone)]
pub enum Action {
    Start(Vec<usize>),
    Answer(usize, usize),
    Next(usize),
    Skip(usize),
    Revisit,
    Stop,
}

#[derive(Default)]
pub(super) struct State {
    round: Option<Round>,
    rotation: usize,
}

struct Round {
    items: Vec<Attempt>,
    queue: VecDeque<usize>,
    revisiting: bool,
}

struct Attempt {
    question: usize,
    answer: Option<usize>,
    retried: bool,
}

impl Attempt {
    fn correct(&self) -> bool {
        self.answer == Some(QUESTIONS[self.question].correct)
    }
}

impl Round {
    fn new(questions: Vec<usize>) -> Self {
        let queue = (0..questions.len()).collect();
        Self {
            items: questions
                .into_iter()
                .map(|question| Attempt {
                    question,
                    answer: None,
                    retried: false,
                })
                .collect(),
            queue,
            revisiting: false,
        }
    }

    fn current(&self) -> Option<&Attempt> {
        self.queue.front().map(|&index| &self.items[index])
    }

    fn current_mut(&mut self) -> Option<&mut Attempt> {
        let index = *self.queue.front()?;
        self.items.get_mut(index)
    }

    fn revisit(&mut self) {
        if !self.queue.is_empty() {
            return;
        }
        for (index, item) in self.items.iter_mut().enumerate() {
            if !item.correct() {
                item.answer = None;
                self.queue.push_back(index);
            }
        }
        self.revisiting = !self.queue.is_empty();
    }
}

impl State {
    pub(super) fn apply(&mut self, action: Action) {
        match action {
            Action::Start(questions) => {
                let mut ids = Vec::new();
                for id in questions {
                    if QUESTIONS
                        .get(id)
                        .is_some_and(|q| q.correct < q.choices.len())
                        && !ids.contains(&id)
                        && ids.len() < ROUND_SIZE
                    {
                        ids.push(id);
                    }
                }
                if !ids.is_empty() {
                    self.round = Some(Round::new(ids));
                    self.rotation = self.rotation.wrapping_add(1);
                }
            }
            Action::Stop => self.round = None,
            Action::Answer(id, choice) => {
                if let Some(item) = self.round.as_mut().and_then(Round::current_mut)
                    && item.question == id
                    && !item.correct()
                    && choice < QUESTIONS[id].choices.len()
                {
                    item.answer = Some(choice);
                    item.retried |= !item.correct();
                }
            }
            Action::Next(id) | Action::Skip(id) => {
                let skip = matches!(action, Action::Skip(_));
                if let Some(round) = &mut self.round
                    && round
                        .current()
                        .is_some_and(|item| item.question == id && (item.correct() || skip))
                {
                    round.queue.pop_front();
                }
            }
            Action::Revisit => {
                if let Some(round) = &mut self.round {
                    round.revisit();
                }
            }
        }
    }

    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }
}

fn matching_entry(id: usize, entries: &[Entry]) -> Option<&Entry> {
    let q = QUESTIONS.get(id)?;
    if q.path.is_empty() || q.revision.is_empty() {
        return None;
    }
    entries.iter().find(|entry| {
        entry.path == q.path
            && entry.lesson == q.lesson
            && entry.exercise == q.exercise
            && entry.revision == q.revision
    })
}

fn eligible(entries: &[Entry], rotation: usize) -> Vec<usize> {
    let mut due = Vec::new();
    let mut other = Vec::new();
    for entry in entries {
        if let Some(id) = lesson_twist::index(&entry.path, &entry.lesson, &entry.exercise)
            && !entry.revision.is_empty()
            && QUESTIONS[id].revision == entry.revision
            && QUESTIONS[id].correct < QUESTIONS[id].choices.len()
            && !due.contains(&id)
            && !other.contains(&id)
        {
            if entry.due {
                due.push(id);
            } else {
                other.push(id);
            }
        }
    }
    for group in [&mut due, &mut other] {
        if !group.is_empty() {
            let offset = rotation % group.len();
            group.rotate_left(offset);
        }
    }
    due.into_iter().chain(other).take(ROUND_SIZE).collect()
}

fn recall(action: Action) -> Act {
    Act::Recall(action)
}

fn action_button(
    cx: &Cx,
    label: &str,
    symbol: &str,
    action: Action,
    primary: bool,
) -> Stateful<Div> {
    button(cx, label, symbol, recall(action), primary).min_h(px(44.))
}

fn panel() -> Div {
    card()
        .min_w_0()
        .w_full()
        .gap(px(space::SM))
        .p(px(look().space(space::MD)))
}

fn session_note() -> Div {
    txt(
        "A short review. Your answers aren’t saved.",
        ty::META,
        colors().soft,
    )
}

fn feedback(text: &str, correct: bool) -> Div {
    let color = if correct {
        colors().green
    } else {
        colors().accent
    };
    row()
        .items_start()
        .gap(px(space::XS))
        .child(icon(
            if correct { "circle-check" } else { "lightbulb" },
            mark::LARGE,
            color,
        ))
        .child(
            txt(text.to_owned(), ty::BODY, color)
                .min_w_0()
                .flex_1()
                .id("recall-feedback")
                .role(Role::Status)
                .aria_label(text.to_owned()),
        )
}

pub(super) fn render(state: &State, entries: &[Entry], cx: &Cx) -> Option<Div> {
    let ids = eligible(entries, state.rotation);
    let Some(round) = &state.round else {
        if ids.is_empty() {
            return None;
        }
        let count = match ids.len() {
            1 => "1 short question".to_owned(),
            n => format!("{n} short questions"),
        };
        return Some(
            row()
                .flex_wrap()
                .gap(px(space::SM))
                .child(action_button(
                    cx,
                    "Quick review",
                    "book-check",
                    Action::Start(ids),
                    false,
                ))
                .child(
                    txt(
                        format!("{count} from past lessons · No grades"),
                        ty::CONTROL,
                        colors().soft,
                    )
                    .min_w_0(),
                ),
        );
    };

    // A filter, install, profile or curriculum revision may change while a
    // session is open. Never show a question or lesson link from stale entries.
    if round
        .items
        .iter()
        .any(|item| matching_entry(item.question, entries).is_none())
    {
        return Some(
            panel()
                .child(title("Your available review changed", ty::ROW_TITLE))
                .child(txt(
                    "Start a new review of the lessons that are available now.",
                    ty::BODY,
                    colors().soft,
                ))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::XS))
                        .when(!ids.is_empty(), |v| {
                            v.child(action_button(
                                cx,
                                "Start a new review",
                                "rotate-ccw",
                                Action::Start(ids),
                                true,
                            ))
                        })
                        .child(action_button(cx, "Stop", "", Action::Stop, false)),
                ),
        );
    }

    let total = round.items.len();
    let Some(&position) = round.queue.front() else {
        let correct = round.items.iter().filter(|item| item.correct()).count();
        let gaps = total - correct;
        let retried = round
            .items
            .iter()
            .filter(|item| item.correct() && item.retried)
            .count();
        let next = round
            .items
            .iter()
            .find(|item| !item.correct())
            .or_else(|| round.items.last());
        return Some(
            panel()
                .child(title("Review complete", ty::CARD_TITLE))
                .child(txt(
                    format!("{correct} of {total} questions answered correctly."),
                    ty::BODY,
                    colors().ink,
                ))
                .when(retried > 0, |v| {
                    v.child(txt(
                        format!("{retried} corrected after another try."),
                        ty::CONTROL,
                        colors().soft,
                    ))
                })
                .when(gaps > 0, |v| {
                    v.child(txt(
                        if gaps == 1 {
                            "One question could use another look.".to_owned()
                        } else {
                            format!("{gaps} questions could use another look.")
                        },
                        ty::CONTROL,
                        colors().soft,
                    ))
                })
                .when_some(
                    next.and_then(|item| matching_entry(item.question, entries)),
                    |v, entry| {
                        v.child(rule())
                            .child(txt(entry.title.clone(), ty::BODY, colors().ink))
                            .child(
                                row().child(
                                    button(
                                        cx,
                                        "Open related lesson",
                                        "arrow-right",
                                        entry.open.clone(),
                                        false,
                                    )
                                    .min_h(px(44.))
                                    .aria_label(format!("Open related lesson · {}", entry.title)),
                                ),
                            )
                    },
                )
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::XS))
                        .when(gaps > 0, |v| {
                            v.child(action_button(
                                cx,
                                "Revisit gaps",
                                "rotate-ccw",
                                Action::Revisit,
                                true,
                            ))
                        })
                        .when(!ids.is_empty(), |v| {
                            v.child(action_button(
                                cx,
                                "Another review",
                                "",
                                Action::Start(ids),
                                gaps == 0,
                            ))
                        })
                        .child(action_button(cx, "Done", "", Action::Stop, false)),
                )
                .child(session_note()),
        );
    };

    let item = &round.items[position];
    let question = &QUESTIONS[item.question];
    let entry = matching_entry(item.question, entries)?;
    let correct = item.correct();
    let mut content = panel()
        .child(
            row()
                .flex_wrap()
                .justify_between()
                .gap(px(space::XS))
                .child(cap(if round.revisiting {
                    format!("Revisit · {} remaining", round.queue.len())
                } else {
                    format!("Question {} of {total}", position + 1)
                }))
                .child(action_button(cx, "Stop review", "", Action::Stop, false)),
        )
        .child(title(entry.title.clone(), ty::ROW_TITLE))
        .child(txt(question.prompt.clone(), ty::BODY, colors().ink));
    for (index, choice) in question.choices.iter().enumerate() {
        let selected = item.answer == Some(index);
        let tone = if correct && selected {
            colors().green
        } else if selected {
            colors().accent
        } else {
            colors().ink
        };
        let label = txt(choice.clone(), ty::BODY, tone).flex_1().min_w_0();
        content = if correct {
            content.child(
                row()
                    .min_h(px(44.))
                    .gap(px(space::XS))
                    .child(label)
                    .when(selected, |v| v.child(icon("check", mark::SMALL, tone))),
            )
        } else {
            content.child(
                tap(
                    cx,
                    choice.clone(),
                    recall(Action::Answer(item.question, index)),
                )
                .w_full()
                .min_h(px(44.))
                .flex()
                .items_center()
                .gap(px(space::XS))
                .px(px(space::SM))
                .py(px(space::XS))
                .rounded(px(look().corner(radius::CONTROL)))
                .border_1()
                .border_color(rgb(if selected { tone } else { colors().edge }))
                .bg(material::fill(if selected {
                    material::Level::Selected
                } else {
                    material::Level::Well
                }))
                .hover(|v| v.bg(rgb(colors().hover)))
                .aria_selected(selected)
                .child(label),
            )
        };
    }
    if let Some(answer) = item.answer {
        content = content.child(feedback(&question.replies[answer], correct));
    }
    Some(
        content
            .child(
                row()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .when(correct, |v| {
                        v.child(action_button(
                            cx,
                            "Next",
                            "arrow-right",
                            Action::Next(item.question),
                            true,
                        ))
                    })
                    .when(!correct, |v| {
                        v.child(action_button(
                            cx,
                            "Come back to this",
                            "",
                            Action::Skip(item.question),
                            false,
                        ))
                    }),
            )
            .child(session_note()),
    )
}

#[cfg(test)]
mod tests {
    use super::{Action, Attempt, Entry, QUESTIONS, State, eligible, matching_entry, recall};

    #[test]
    fn eligible_questions_prioritize_due_rotate_and_reject_changed_revisions() {
        let mut entries: Vec<_> = QUESTIONS
            .iter()
            .take(3)
            .enumerate()
            .map(|(i, q)| Entry {
                lesson: q.lesson.clone(),
                exercise: q.exercise.clone(),
                revision: q.revision.clone(),
                path: q.path.clone(),
                title: format!("Lesson {i}"),
                due: i != 0,
                open: recall(Action::Stop),
            })
            .collect();
        assert_eq!(eligible(&entries, 0), vec![1, 2, 0]);
        assert_eq!(eligible(&entries, 1), vec![2, 1, 0]);
        entries[1].revision.push_str("-changed");
        assert_eq!(eligible(&entries, 0), vec![2, 0]);
        assert!(matching_entry(1, &entries).is_none());
    }

    #[test]
    fn wrong_then_right_advances_and_revisits_skipped_questions() {
        let mut state = State::default();
        state.apply(Action::Start(vec![0, 1, 0]));
        assert_eq!(state.round.as_ref().unwrap().items.len(), 2);
        let correct = QUESTIONS[0].correct;
        state.apply(Action::Answer(0, 1 - correct));
        state.apply(Action::Next(0));
        assert_eq!(state.round.as_ref().unwrap().current().unwrap().question, 0);
        state.apply(Action::Answer(0, correct));
        state.apply(Action::Answer(0, 1 - correct));
        assert!(state.round.as_ref().unwrap().items[0].correct());
        assert!(state.round.as_ref().unwrap().items[0].retried);
        state.apply(Action::Next(0));
        state.apply(Action::Skip(1));
        state.apply(Action::Revisit);
        assert_eq!(state.round.as_ref().unwrap().current().unwrap().question, 1);
        state.apply(Action::Answer(1, QUESTIONS[1].correct));
        state.apply(Action::Next(1));
        assert!(
            state
                .round
                .as_ref()
                .unwrap()
                .items
                .iter()
                .all(Attempt::correct)
        );
        assert!(state.round.as_ref().unwrap().queue.is_empty());
        state.apply(Action::Stop);
        assert!(state.round.is_none());
        assert_eq!(state.rotation, 1);
        state.clear();
        assert_eq!(state.rotation, 0);
    }
}
