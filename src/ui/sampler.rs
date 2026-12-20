//! A small, reversible experiment before installation. Never writes a Profile.
use super::*;
use std::{cell::RefCell, collections::HashMap, sync::LazyLock};

#[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
thread_local! {
    pub(super) static TRIAL_BUTTONS: RefCell<HashMap<&'static str, Bounds<Pixels>>> = RefCell::new(HashMap::new());
}

#[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
pub(super) fn probe(row: Div, label: &'static str, index: usize) -> Div {
    row.on_children_prepainted(move |bounds, _, _| {
        TRIAL_BUTTONS.with_borrow_mut(|items| {
            items.insert(label, bounds[index]);
        });
    })
}

#[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
fn probes(row: Div, labels: &'static [&'static str]) -> Div {
    row.on_children_prepainted(move |bounds, _, _| {
        TRIAL_BUTTONS.with_borrow_mut(|items| {
            for (label, bound) in labels.iter().zip(bounds) {
                items.insert(*label, bound);
            }
        });
    })
}

#[derive(serde::Deserialize)]
struct Sample {
    path: String,
    topic: String,
    goal: String,
    work: String,
    role: String,
    #[serde(rename = "tryAtWork")]
    try_at_work: String,
    project: String,
    start: String,
    art: String,
    title: String,
    prompt: String,
    choices: Vec<String>,
    correct: usize,
    replies: Vec<String>,
    next: String,
    twist: Twist,
}

#[derive(serde::Deserialize)]
struct Twist {
    title: String,
    prompt: String,
    choices: Vec<String>,
    correct: usize,
    replies: Vec<String>,
}

const SAMPLE_COUNT: usize = 4;
static SAMPLES: LazyLock<[Sample; SAMPLE_COUNT]> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../samples.json")).expect("bundled sample activities")
});

#[derive(Clone, Copy, Default)]
struct Attempt {
    answer: Option<u8>,
    minutes: u8,
    twist: bool,
    twist_answer: Option<u8>,
}

#[derive(Clone, Copy, Default)]
pub struct State {
    index: usize,
    comparing: bool,
    work_open: Option<usize>,
    attempts: [Attempt; SAMPLE_COUNT],
    experiments: [experiment::State; SAMPLE_COUNT],
    experiment_open: [bool; SAMPLE_COUNT],
}

impl State {
    pub(super) fn compare(self) -> Self {
        Self {
            comparing: true,
            ..self
        }
    }

    pub(super) fn select(self, index: usize) -> Self {
        Self {
            index,
            comparing: false,
            ..self
        }
    }

    fn select_example(self, index: usize) -> Self {
        self.select(index).show_experiment(false)
    }

    fn show_experiment(mut self, open: bool) -> Self {
        self.experiment_open[self.index] = open;
        self
    }

    fn with_experiment(mut self, state: experiment::State) -> Self {
        self.experiments[self.index] = state;
        self
    }

    fn in_experiment(self) -> bool {
        self.experiment_open[self.index]
    }

    fn experiment_view(
        self,
        cx: &Cx,
        change: impl Fn(State) -> Act + Copy + 'static,
        target: Div,
    ) -> Div {
        self.experiments[self.index].render(
            &SAMPLES[self.index].topic,
            cx,
            move |state| change(self.with_experiment(state)),
            change(self.show_experiment(false)),
            target,
        )
    }

    fn experiment_button(self, cx: &Cx, change: impl Fn(State) -> Act) -> Stateful<Div> {
        button(
            cx,
            "Try an experiment",
            "",
            change(self.show_experiment(true)),
            false,
        )
        .min_h(px(44.))
    }

    fn toggle_work(mut self, index: usize) -> Self {
        self.work_open = (self.work_open != Some(index)).then_some(index);
        self
    }

    fn attempt(self) -> Attempt {
        self.attempts[self.index]
    }

    pub(super) fn update(mut self, minutes: u8, answer: Option<u8>) -> Self {
        let attempt = &mut self.attempts[self.index];
        if attempt.twist {
            attempt.twist_answer = answer;
        } else {
            attempt.minutes = minutes.min(3);
            attempt.answer = answer;
        }
        self
    }

    pub(super) fn with_twist(mut self, twist: bool) -> Self {
        if self.solved() {
            self.attempts[self.index].twist = twist;
        }
        self
    }

    pub(super) fn reset(mut self) -> Self {
        self.attempts[self.index] = Attempt::default();
        self
    }

    #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
    pub(super) fn test_state(self) -> (usize, bool, u8, Option<u8>, Option<u8>, bool, bool) {
        let attempt = self.attempt();
        (
            self.index,
            attempt.twist,
            attempt.minutes,
            attempt.answer,
            attempt.twist_answer,
            self.solved(),
            self.round_solved(),
        )
    }

    #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
    pub(super) fn test_experiment(self) -> (bool, [i32; 2]) {
        (
            self.in_experiment(),
            self.experiments[self.index].test_values(&SAMPLES[self.index].topic),
        )
    }

    pub fn apply(&mut self, next: Self, scroll: &ScrollHandle) {
        // Bring a new question into view without discarding the other answers.
        if self.comparing != next.comparing
            || self.index != next.index
            || self.attempt().twist != next.attempt().twist
            || self.in_experiment() != next.in_experiment()
        {
            scroll.set_offset(Point::default());
        }
        *self = next;
    }

    fn solved(self) -> bool {
        self.attempt().answer.map(usize::from) == Some(SAMPLES[self.index].correct)
    }

    fn answer(self) -> Option<usize> {
        let attempt = self.attempt();
        if attempt.twist {
            attempt.twist_answer
        } else {
            attempt.answer
        }
        .map(usize::from)
    }

    fn round_solved(self) -> bool {
        let sample = &SAMPLES[self.index];
        self.answer()
            == Some(if self.attempt().twist {
                sample.twist.correct
            } else {
                sample.correct
            })
    }

    fn heading(self) -> &'static str {
        let sample = &SAMPLES[self.index];
        if self.attempt().twist {
            &sample.twist.title
        } else {
            &sample.title
        }
    }

    fn prompt(self) -> &'static str {
        let sample = &SAMPLES[self.index];
        if self.attempt().twist {
            &sample.twist.prompt
        } else {
            &sample.prompt
        }
    }

    fn litres(self) -> u8 {
        let attempt = self.attempt();
        if attempt.twist {
            self.answer()
                .and_then(|i| [7, 1, 5].get(i).copied())
                .unwrap_or(3)
        } else {
            self.answer()
                .and_then(|i| [2, 3, 5].get(i).copied())
                .unwrap_or(8 - 2 * attempt.minutes)
        }
    }

    fn visual_state(self) -> u8 {
        if SAMPLES[self.index].art == "tank" {
            return self.litres();
        }
        self.answer()
            .map(|i| (if self.attempt().twist { 4 } else { 1 }) + i as u8)
            .unwrap_or(0)
    }

    fn changed(self) -> bool {
        let attempt = self.attempt();
        attempt.minutes != 0 || attempt.answer.is_some() || attempt.twist_answer.is_some()
    }

    fn twist_controls(self, cx: &Cx, change: impl Fn(State) -> Act) -> Option<Div> {
        if !self.solved() {
            return None;
        }
        let twist = self.attempt().twist;
        let controls = row().flex_wrap().gap(px(space::XS)).child(button(
            cx,
            if twist {
                "Back to example"
            } else {
                "Try a twist"
            },
            if twist { "arrow-left" } else { "" },
            change(self.with_twist(!twist)),
            false,
        ));
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let controls = probe(controls, if twist { "back-example" } else { "twist" }, 0);
        Some(controls)
    }

    fn trial_label(self) -> String {
        let attempt = self.attempt();
        let finished = self.solved() && (!attempt.twist || self.round_solved());
        let verb = if finished {
            "Review"
        } else if self.changed() {
            "Resume"
        } else {
            "Try"
        };
        format!("{verb} {}", SAMPLES[self.index].topic)
    }

    fn comparison(
        self,
        cx: &Cx,
        change: fn(State) -> Act,
        target: impl Fn(&str) -> Destination,
    ) -> Div {
        let compact = viewport().inner()
            < if cfg!(target_os = "macos") {
                760.
            } else {
                660.
            };
        let short = !compact && viewport().height < 760.;
        let spacing = if short { space::XS } else { space::SM };
        let art_width = if short { 64. } else { 88. };
        let c = colors();
        let header = row()
            .flex_wrap()
            .justify_between()
            .gap(px(space::XS))
            .child(title(
                if compact {
                    "Compare paths"
                } else {
                    "What would you like to do?"
                },
                ty::SECTION,
            ))
            .child(button(
                cx,
                "Back to example",
                "arrow-left",
                change(self.select_example(self.index)),
                false,
            ));
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let header = probe(header, "back-example", 1);
        let surface = material::surface(col(), Level::Hero);
        surface
            .p(px(if cfg!(target_os = "macos") {
                space::SM
            } else if compact || short {
                space::MD
            } else {
                space::XL
            }))
            .gap(px(spacing))
            .rounded(px(look().corner(radius::CARD)))
            .child(header)
            .child(txt("Try any example in this session.", ty::CONTROL, c.soft))
            .children(SAMPLES.iter().enumerate().map(|(index, item)| {
                let trial = self.select_example(index);
                let (detail, actions) = target(&item.path).comparison_actions(cx, trial, change);
                let goal = title(item.goal.clone(), ty::ROW_TITLE);
                let path = txt(detail, ty::CONTROL, c.soft);
                let description = txt(item.work.clone(), ty::BODY, c.ink);
                let role = txt(item.role.clone(), ty::CONTROL, c.ink);
                let task = col()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .when(!compact, |v| v.flex_1());
                let task = if short {
                    task.child(row().flex_wrap().gap(px(space::SM)).child(goal).child(path))
                        .child(role)
                        .child(description)
                } else {
                    task.child(goal).child(role).child(description).child(path)
                };
                let expanded = self.work_open == Some(index);
                let label = if expanded {
                    "Hide the work"
                } else {
                    "See the work"
                };
                let disclosure = button(cx, label, "", change(self.toggle_work(index)), false)
                    .min_h(px(44.))
                    .aria_label(format!("{label} · {}", item.topic))
                    .aria_expanded(expanded);
                let controls = col()
                    .gap(px(space::XS))
                    .child(actions)
                    .child(row().child(disclosure));
                col()
                    .gap(px(spacing))
                    .child(rule())
                    .child(
                        div()
                            .flex()
                            .gap(px(space::SM))
                            .when(compact, |v| v.flex_col())
                            .when(!compact, |v| {
                                v.items_center().child(illustration(
                                    item,
                                    trial.visual_state(),
                                    art_width,
                                ))
                            })
                            .child(task)
                            .child(controls),
                    )
                    .when(expanded, |row| {
                        row.child(
                            col()
                                .min_w_0()
                                .gap(px(space::XS))
                                .child(title("At work", ty::ROW_TITLE))
                                .child(txt(item.try_at_work.clone(), ty::BODY, c.ink))
                                .child(title("Project", ty::ROW_TITLE))
                                .child(txt(item.project.clone(), ty::BODY, c.ink))
                                .child(title("Start with", ty::ROW_TITLE))
                                .child(txt(item.start.clone(), ty::BODY, c.ink)),
                        )
                    })
            }))
    }

    // Keep the unfiltered sampler's selected tab and comparison mode intact
    // while a search result updates its own attempt.
    fn with_attempts(self, trial: Self) -> Self {
        Self {
            attempts: trial.attempts,
            experiments: trial.experiments,
            experiment_open: trial.experiment_open,
            ..self
        }
    }

    pub fn search_example(
        self,
        id: &str,
        cx: &Cx,
        reduced: bool,
        change: fn(State) -> Act,
    ) -> Option<Div> {
        let index = SAMPLES.iter().position(|s| s.path == id)?;
        let sample = &SAMPLES[index];
        let trial = self.select(index);
        let update = move |s| change(self.with_attempts(s));
        // The search result already supplies its install/open controls next
        // to the sampler, so an embedded experiment needs no second target.
        if trial.in_experiment() {
            return Some(trial.experiment_view(cx, update, div()));
        }
        let work = col()
            .min_w_0()
            .gap(px(space::XS))
            .child(
                row()
                    .gap(px(space::SM))
                    .child(illustration(sample, trial.visual_state(), 64.))
                    .child(title(trial.heading(), ty::ROW_TITLE).min_w_0().flex_1()),
            )
            .child(txt(trial.prompt(), ty::BODY, colors().ink));
        Some(
            trial
                .question(cx, work, reduced, update)
                .children(trial.twist_controls(cx, update))
                .child(row().child(trial.experiment_button(cx, update)))
                .when(trial.changed(), |v| {
                    let controls = row().child(button(
                        cx,
                        "Start over",
                        "rotate-ccw",
                        update(trial.reset()),
                        false,
                    ));
                    #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
                    let controls = probe(controls, "reset", 0);
                    v.child(controls)
                })
                .child(txt("This example isn’t saved.", ty::META, colors().soft)),
        )
    }

    fn question(self, cx: &Cx, mut work: Div, reduced: bool, change: impl Fn(State) -> Act) -> Div {
        let c = colors();
        let sample = &SAMPLES[self.index];
        let attempt = self.attempt();
        let answer = self.answer();
        let solved = self.round_solved();
        let (options, replies) = if attempt.twist {
            (&sample.twist.choices, &sample.twist.replies)
        } else {
            (&sample.choices, &sample.replies)
        };
        if sample.art == "tank" {
            let mut controls = row().gap(px(space::SM)).flex_wrap();
            if !attempt.twist && !self.solved() && attempt.minutes < 3 {
                controls = controls.child(button(
                    cx,
                    "Pump for 1 minute",
                    "play",
                    change(self.update(attempt.minutes + 1, None)),
                    false,
                ));
                #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
                {
                    controls = probe(controls, "pump", 0);
                }
            }
            let litres = self.litres();
            let volume = format!("{litres} {}", if litres == 1 { "litre" } else { "litres" });
            let status = if solved {
                if attempt.twist {
                    "Refill, then pump"
                } else {
                    "Pump, then refill"
                }
                .into()
            } else if answer.is_some() {
                format!("Your prediction · {volume}")
            } else if attempt.twist {
                "Start with 3 litres".into()
            } else if attempt.minutes == 0 {
                "Start with 8 litres".into()
            } else {
                format!(
                    "After {} {} · {volume}",
                    attempt.minutes,
                    if attempt.minutes == 1 {
                        "minute"
                    } else {
                        "minutes"
                    }
                )
            };
            work = work.child(controls.child(message("pump-level", status, c.soft)));
        }
        let mut choices = row().flex_wrap().gap(px(space::XS));
        for (i, option) in options.iter().enumerate() {
            let selected = answer == Some(i);
            let tone = c.flame;
            if solved {
                if selected {
                    choices = choices.child(row().h(px(layout::ACTION)).child(title(
                        if sample.art == "tank" {
                            let calculation = if attempt.twist {
                                "3 + 4 − 2"
                            } else {
                                "8 − (2 × 3) + 1"
                            };
                            format!("{calculation} = {option}")
                        } else {
                            option.clone()
                        },
                        ty::ANSWER,
                    )));
                }
                continue;
            }
            choices = choices.child(
                button(
                    cx,
                    option,
                    "",
                    change(self.update(attempt.minutes, Some(i as u8))),
                    false,
                )
                .aria_selected(selected)
                .when(selected, |v| {
                    v.border_color(rgb(tone)).bg(rgb(mix(c.panel, tone, 13)))
                }),
            );
        }
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let choices = if !solved {
            probes(choices, &["answer-0", "answer-1", "answer-2"])
        } else {
            choices
        };
        work = work.child(choices);
        if let Some(answer) = answer {
            let tone = if solved { c.green } else { c.flame };
            work = work.child(
                row()
                    .gap(px(space::XS))
                    .items_start()
                    .child(answer_mark(
                        solved,
                        mark::LARGE,
                        tone,
                        reduced || cx.reduce_motion(),
                    ))
                    .child(
                        message("sample-result", replies[answer].clone(), tone)
                            .flex_1()
                            .min_w_0(),
                    ),
            );
        }
        work
    }

    pub fn render(
        self,
        cx: &Cx,
        reduced: bool,
        change: fn(State) -> Act,
        target: impl Fn(&str) -> Destination,
    ) -> Div {
        if self.comparing {
            return self.comparison(cx, change, target);
        }
        let sample = &SAMPLES[self.index];
        let width = viewport().inner();
        let narrow = width
            < if cfg!(target_os = "macos") {
                760.
            } else {
                650.
            };
        let small = width < 490.;
        let compact_mac = cfg!(target_os = "macos") && narrow;
        let beside_tabs = !compact_mac && narrow && width >= 336. && viewport().height < 560.;
        let c = colors();
        #[cfg(target_os = "macos")]
        let tabs = mac::kit::segments(
            cx,
            "explore-trials",
            SAMPLES
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    let trial = self.select(index);
                    (
                        item.topic.as_str(),
                        trial.trial_label(),
                        index == self.index,
                        change(trial),
                    )
                })
                .collect(),
        );
        #[cfg(not(target_os = "macos"))]
        let tabs = row()
            .flex_wrap()
            .gap(px(space::TINY))
            .children(SAMPLES.iter().enumerate().map(|(index, item)| {
                let current = index == self.index;
                tap(
                    cx,
                    self.select(index).trial_label(),
                    change(self.select(index)),
                )
                .aria_selected(current)
                .flex()
                .items_center()
                .justify_center()
                .h(px(layout::ACTION))
                .px(px(if small { space::XS } else { space::MD }))
                .border_b_2()
                .border_color(rgb(if current { c.accent } else { c.edge }))
                .hover(|v| v.bg(rgb(c.hover)))
                .child(
                    txt(
                        item.topic.clone(),
                        ty::CONTROL,
                        if current { c.accent } else { c.soft },
                    )
                    .font_weight(FontWeight::SEMIBOLD),
                )
            }));
        #[cfg(all(
            feature = "visual-tests",
            not(target_family = "wasm"),
            not(target_os = "macos")
        ))]
        let tabs = probes(tabs, &["topic-0", "topic-1", "topic-2", "topic-3"]);
        if self.in_experiment() {
            let surface = material::surface(col(), Level::Hero);
            return surface
                .min_w_0()
                .p(px(if cfg!(target_os = "macos") {
                    space::SM
                } else if small {
                    space::MD
                } else {
                    space::XL
                }))
                .gap(px(space::SM))
                .rounded(px(look().corner(radius::CARD)))
                .child(tabs)
                .child(self.experiment_view(cx, change, target(&sample.path).render(cx)));
        }
        // Keep the pump and answers in reach when the window is short.
        let tabs = if beside_tabs {
            row()
                .gap(px(space::XS))
                .child(tabs.min_w_0().flex_1())
                .child(illustration(sample, self.visual_state(), 72.))
        } else {
            tabs
        };
        let heading = title(
            self.heading(),
            if cfg!(target_os = "macos") || small {
                ty::SECTION
            } else {
                ty::HERO
            },
        );
        #[cfg(target_os = "macos")]
        let heading = material::reveal(("trial-title", self.index), heading);
        let prompt = txt(
            self.prompt(),
            if cfg!(target_os = "macos") {
                ty::BODY
            } else {
                ty::ANSWER
            },
            c.ink,
        )
        .max_w(px(590.));
        #[cfg(target_os = "macos")]
        let prompt = material::reveal(("trial-prompt", self.index), prompt);
        let mut work = col()
            .min_w_0()
            .gap(px(if cfg!(target_os = "macos") {
                space::XS
            } else {
                space::SM
            }))
            .when(!narrow, |v| v.flex_1())
            .child(tabs);
        if compact_mac {
            let art = if width < 420. { 104. } else { 136. };
            work = work.child(
                row()
                    .items_center()
                    .gap(px(space::SM))
                    .child(
                        col()
                            .min_w_0()
                            .flex_1()
                            .gap(px(space::XS))
                            .child(heading)
                            .child(prompt),
                    )
                    .child(interactive_art(sample, self.visual_state(), art)),
            );
        } else {
            work = work
                .when(narrow && !beside_tabs, |v| {
                    v.child(row().justify_center().child(illustration(
                        sample,
                        self.visual_state(),
                        if viewport().height < 650. { 90. } else { 144. },
                    )))
                })
                .child(heading)
                .child(prompt);
        }
        work = self.question(cx, work, reduced, change);
        if self.solved() {
            let mut next = target(&sample.path).render(cx);
            if sample.path == "org.hallpass.ai"
                && let Some(index) = SAMPLES.iter().position(|s| s.path == "org.hallpass.web")
            {
                let coding = self.select_example(index);
                let related = row().child(
                    button(cx, &coding.trial_label(), "", change(coding), false).min_h(px(44.)),
                );
                #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
                let related = probe(related, "coding", 0);
                next = next.child(related);
            }
            work = work
                .child(txt(sample.next.clone(), ty::BODY, c.ink))
                .child(next);
        }
        work = work.children(self.twist_controls(cx, change));
        let footer = row().flex_wrap().gap(px(space::XS)).child(button(
            cx,
            "Compare paths",
            "",
            change(self.compare()),
            false,
        ));
        let mut footer = footer;
        if self.changed() {
            footer = footer.child(button(
                cx,
                "Start over",
                "rotate-ccw",
                change(self.reset()),
                false,
            ));
        }
        let footer = footer.child(self.experiment_button(cx, change));
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let footer = if self.changed() {
            probes(footer, &["compare", "reset", "experiment"])
        } else {
            probes(footer, &["compare", "experiment"])
        };
        work = work.child(footer.child(txt(
            if cfg!(target_os = "macos") {
                "Private practice · nothing saved"
            } else {
                "Try as often as you like. This example isn’t saved."
            },
            ty::META,
            c.soft,
        )));

        let surface = material::surface(row(), Level::Hero);
        surface
            .min_w_0()
            .p(px(if cfg!(target_os = "macos") {
                space::SM
            } else if small {
                space::MD
            } else {
                space::XL
            }))
            .gap(px(space::LG))
            .rounded(px(look().corner(radius::CARD)))
            .child(work.when(narrow, |v| v.w_full()))
            .when(!narrow, |v| {
                v.child(interactive_art(
                    sample,
                    self.visual_state(),
                    (width
                        * if cfg!(target_os = "macos") {
                            0.38
                        } else {
                            0.30
                        })
                    .min(if cfg!(target_os = "macos") {
                        297.
                    } else {
                        315.
                    }),
                ))
            })
    }
}

fn message(id: &'static str, text: String, color: u32) -> Stateful<Div> {
    txt(text.clone(), ty::BODY, color)
        .id(id)
        .role(Role::Status)
        .aria_label(text)
}

pub enum Destination {
    Install(String, Act, bool),
    Open(String, Act),
    Waiting(String, bool),
    Note(String),
}
impl Destination {
    fn comparison_actions(self, cx: &Cx, trial: State, change: fn(State) -> Act) -> (String, Div) {
        let sample = button(cx, &trial.trial_label(), "", change(trial), false).min_h(px(44.));
        let actions = row().flex_wrap().gap(px(space::XS));
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let actions = if trial.index == 0 {
            match &self {
                Self::Open(..) => probe(actions, "open", 0),
                Self::Install(..) => probe(actions, "install", 1),
                _ => actions,
            }
        } else {
            actions
        };
        match self {
            Self::Open(name, act) => {
                let open = button(cx, "Open lesson", "", act, true)
                    .min_h(px(44.))
                    .aria_label(format!("Open lesson in {name}"));
                (
                    format!("{name} · In your library"),
                    actions.child(open).child(sample),
                )
            }
            Self::Install(name, act, failed) => {
                let label = if failed {
                    "Retry install"
                } else {
                    "Install path"
                };
                let install = button(cx, label, "", act, false)
                    .min_h(px(44.))
                    .aria_label(format!("{label} · {name}"));
                let controls = actions.child(sample).child(install);
                let controls = if failed {
                    col()
                        .gap(px(space::XS))
                        .child(message(
                            "sample-install",
                            "Install failed".into(),
                            colors().flame,
                        ))
                        .child(controls)
                } else {
                    controls
                };
                (name, controls)
            }
            Self::Waiting(name, current) => (
                name,
                actions.child(sample).when(current, |v| {
                    v.child(message(
                        "sample-install",
                        "Installing…".into(),
                        colors().soft,
                    ))
                }),
            ),
            Self::Note(note) => (note, actions.child(sample)),
        }
    }

    fn render(self, cx: &Cx) -> Div {
        match self {
            Self::Note(note) => {
                row()
                    .flex_wrap()
                    .gap(px(space::SM))
                    .child(txt(note, ty::CONTROL, colors().soft))
            }
            Self::Waiting(name, current) => row()
                .flex_wrap()
                .gap(px(space::SM))
                .child(title(name, ty::ROW_TITLE))
                .when(current, |v| {
                    v.child(message(
                        "sample-install",
                        "Installing…".into(),
                        colors().soft,
                    ))
                }),
            Self::Install(name, act, failed) => {
                let label = if failed {
                    "Retry install"
                } else if name == "Artificial Intelligence" {
                    "Install AI path"
                } else {
                    "Install path"
                };
                pathway(cx, name, label, act).when(failed, |v| {
                    v.child(message(
                        "sample-install",
                        "Install failed".into(),
                        colors().flame,
                    ))
                })
            }
            Self::Open(name, act) => pathway(cx, name, "Open lesson", act),
        }
    }
}

fn pathway(cx: &Cx, name: String, label: &str, act: Act) -> Div {
    let controls = row()
        .flex_wrap()
        .gap(px(space::SM))
        .child(title(name.clone(), ty::ROW_TITLE))
        .child(
            button(cx, label, "arrow-right", act, true)
                .min_h(px(44.))
                .aria_label(format!("{label} · {name}")),
        );
    #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
    let controls = probe(
        controls,
        if label == "Open lesson" {
            "open"
        } else {
            "install"
        },
        1,
    );
    controls
}

#[cfg(target_os = "macos")]
pub(super) fn tank_art(litres: u8, width: f32) -> Option<Div> {
    SAMPLES
        .iter()
        .find(|s| s.art == "tank")
        .map(|item| interactive_art(item, litres.min(8), width))
}

pub fn lesson_art(lesson: &str, width: f32) -> Option<Div> {
    let path = match lesson {
        "ge01-arithmetic-with-meaning" => "org.hallpass.general",
        "ml-first-what-makes-a-system-learn" => "org.hallpass.ai",
        "cs01-algorithms-across-cultures" => "org.hallpass.cs",
        "python-hello-night-shift" => "org.hallpass.web",
        _ => return None,
    };
    SAMPLES
        .iter()
        .find(|sample| sample.path == path)
        .map(|item| {
            illustration(
                item,
                if item.art == "tank" { 8 } else { 0 },
                width.min(270.),
            )
        })
}

fn diagram(art: &str, state: u8, ink: u32) -> String {
    let template = match art {
        "tank" => include_str!("../../Art/FieldGuide/tank.svg"),
        "rain" => include_str!("../../Art/FieldGuide/rain.svg"),
        "flower" => include_str!("../../Art/FieldGuide/flower.svg"),
        "search" => include_str!("../../Art/FieldGuide/search.svg"),
        _ => unreachable!("bundled sample artwork"),
    };
    let svg = template.replace("currentColor", &format!("#{ink:06x}"));
    if art == "tank" {
        // One 15-unit tick per litre. Move the entire surface inside the vessel clip.
        let drop = 15 * (8 - state);
        svg.replace("translate(0 0)", &format!("translate(0 {drop})"))
    } else if state > 0 {
        svg.replace(r#"id="view-0" opacity="1""#, r#"id="view-0" opacity="0""#)
            .replace(
                &format!(r#"id="view-{state}" opacity="0""#),
                &format!(r#"id="view-{state}" opacity="1""#),
            )
    } else {
        svg
    }
}

fn interactive_art(item: &'static Sample, state: u8, width: f32) -> Div {
    #[cfg(target_os = "macos")]
    if item.art == "tank" && material::motion() {
        return mac::tank::render(state, width);
    }
    illustration(item, state, width)
}

fn illustration(item: &'static Sample, state: u8, width: f32) -> Div {
    type Images = HashMap<(&'static str, u8, u32), Arc<RenderImage>>;
    thread_local! { static ART: RefCell<Images> = RefCell::new(HashMap::new()); }
    let ink = colors().ink;
    let level = state;
    let image = ART.with_borrow_mut(|images| {
        images
            .entry((&item.art, level, ink))
            .or_insert_with(|| artwork::raster(&diagram(&item.art, level, ink), 340, 270, false))
            .clone()
    });
    div()
        .flex_none()
        .w(px(width))
        .h(px(width * 270. / 340.))
        .child(img(image).size_full())
}

#[cfg(test)]
mod tests {
    use super::{SAMPLES, State, diagram};
    use gpui::{ScrollHandle, point, px};
    use resvg::usvg;

    #[test]
    fn sampler_diagrams_follow_the_current_theme_and_pump() {
        use super::{
            appearance::{Appearance, Scheme},
            tokens::color::Palette,
        };
        let ink = |scheme| {
            Palette::new(Appearance {
                scheme,
                ..Appearance::default()
            })
            .ink
        };
        for item in SAMPLES.iter() {
            let state = if item.art == "tank" { 8 } else { 0 };
            let dark = diagram(&item.art, state, ink(Scheme::Default));
            let light = diagram(&item.art, state, ink(Scheme::Paper));
            assert_ne!(dark, light);
            for svg in [dark, light] {
                usvg::Tree::from_str(&svg, &usvg::Options::default()).unwrap();
            }
        }
        for (litres, drop) in [(8, 0), (6, 30), (4, 60), (2, 90), (3, 75)] {
            let svg = diagram("tank", litres, ink(Scheme::Default));
            assert!(svg.contains(&format!(r#"id="water" transform="translate(0 {drop})""#)));
        }
    }

    #[test]
    fn samples_have_feedback_for_every_choice() {
        for item in SAMPLES.iter() {
            assert!(
                [&item.role, &item.try_at_work, &item.project, &item.start]
                    .iter()
                    .all(|value| !value.is_empty())
            );
            assert_eq!(item.choices.len(), item.replies.len());
            assert!(item.correct < item.choices.len());
            assert!(item.replies.iter().all(|v| !v.is_empty()));
            assert_eq!(item.twist.choices.len(), item.twist.replies.len());
            assert!((2..=3).contains(&item.twist.choices.len()));
            assert!(item.twist.correct < item.twist.choices.len());
            assert!(item.twist.replies.iter().all(|v| !v.is_empty()));
            assert!(matches!(
                item.art.as_str(),
                "tank" | "rain" | "flower" | "search"
            ));
        }
    }
    #[test]
    fn comparing_keeps_trials_separate_until_each_is_reset() {
        let scroll = ScrollHandle::new();
        let mut state = State::default().update(2, Some(0));
        scroll.set_offset(point(px(0.), px(-240.)));
        state.apply(state.compare(), &scroll);
        assert_eq!(scroll.offset().y, px(0.));
        state = state.toggle_work(0);
        assert_eq!(state.work_open, Some(0));
        state = state.toggle_work(1);
        assert_eq!(state.work_open, Some(1));
        scroll.set_offset(point(px(0.), px(-180.)));
        state.apply(state.select(1), &scroll);
        assert_eq!(scroll.offset().y, px(0.));
        assert_eq!(state.trial_label(), "Try AI");
        assert_eq!(state.work_open, Some(1));
        state = state.toggle_work(1);
        assert_eq!(state.work_open, None);
        state = state.update(0, Some(1));
        assert_eq!(state.trial_label(), "Review AI");
        state = state.select(0);
        assert_eq!(state.litres(), 2);
        assert_eq!(state.attempt().answer, Some(0));
        let exploring = state.show_experiment(true);
        assert!(exploring.in_experiment());
        assert!(!exploring.select(1).in_experiment());
        assert!(exploring.select(1).select(0).in_experiment());
        assert!(!exploring.show_experiment(false).in_experiment());
        assert_eq!(exploring.show_experiment(false).attempt().answer, Some(0));
        assert_eq!(state.trial_label(), "Resume Math");
        state = state.reset();
        assert_eq!(state.trial_label(), "Try Math");
        assert!(state.select(1).solved());
        assert!(!State::default().select(1).solved());
    }

    #[test]
    fn a_search_attempt_keeps_the_previous_tab_and_comparison() {
        let previous = State::default().update(2, Some(0)).compare();
        let ai = SAMPLES
            .iter()
            .position(|item| item.path == "org.hallpass.ai")
            .unwrap();
        let trial = previous
            .select(ai)
            .update(0, Some(SAMPLES[ai].correct as u8));
        let after = previous.with_attempts(trial);
        assert!(after.comparing);
        assert_eq!(after.index, previous.index);
        assert_eq!(after.litres(), 2);
        assert!(after.select(ai).solved());
        assert!(!previous.select(ai).solved());
    }

    #[test]
    fn pump_is_reversible_and_refill_happens_once() {
        let mut step = State::default();
        for i in 0..=3 {
            step = step.update(i, None);
            assert_eq!(step.litres(), 8 - 2 * i);
        }
        step = step.update(3, Some(0));
        assert!(!step.solved());
        step = step.update(3, Some(1));
        assert!(step.solved());
        assert_eq!(step.litres(), 3);
        assert_eq!(State::default().litres(), 8);
    }

    #[test]
    fn optional_twist_keeps_first_win_and_both_answers_until_reset() {
        let base = State::default();
        assert!(!base.with_twist(true).attempt().twist);
        let wrong = base.update(3, Some(2));
        assert_eq!(wrong.litres(), 5);
        assert!(!wrong.solved());
        let solved = wrong.update(3, Some(1));
        let twist = solved.with_twist(true);
        assert!(twist.solved());
        assert!(!twist.round_solved());
        assert_eq!(twist.trial_label(), "Resume Math");
        assert_eq!(twist.with_twist(false).trial_label(), "Review Math");
        assert_eq!(twist.litres(), 3);
        let wrong = twist.update(0, Some(0));
        assert_eq!(wrong.litres(), 7);
        assert!(wrong.solved());
        assert!(!wrong.round_solved());
        assert_eq!(wrong.trial_label(), "Resume Math");
        let correct = wrong.update(0, Some(2));
        assert!(correct.round_solved());
        assert_eq!(correct.trial_label(), "Review Math");
        assert_eq!(correct.litres(), 5);
        let back = correct.with_twist(false);
        assert_eq!(back.answer(), Some(1));
        assert_eq!(back.litres(), 3);
        let returned = back.select(1).select(0).with_twist(true);
        assert_eq!(returned.answer(), Some(2));
        assert!(returned.round_solved());
        let reset = returned.reset();
        assert!(!reset.changed());
        assert!(!reset.solved());
        assert_eq!(reset.litres(), 8);
    }

    #[test]
    fn prediction_art_selects_round_specific_view() {
        let ink = super::tokens::color::Palette::new(Default::default()).ink;
        for (index, item) in SAMPLES.iter().enumerate().skip(1) {
            let base = State::default().select(index);
            assert_eq!(base.visual_state(), 0);
            let solved = base.update(0, Some(item.correct as u8));
            assert_eq!(solved.visual_state(), 1 + item.correct as u8);
            let twist = solved.with_twist(true);
            assert_eq!(twist.visual_state(), 0);
            for answer in 0..item.twist.choices.len() {
                let selected = twist.update(0, Some(answer as u8));
                let state = 4 + answer as u8;
                assert_eq!(selected.visual_state(), state);
                let svg = diagram(&item.art, state, ink);
                assert!(svg.contains(&format!(r#"id="view-{state}" opacity="1""#)));
                assert!(svg.contains(r#"id="view-0" opacity="0""#));
                usvg::Tree::from_str(&svg, &usvg::Options::default()).unwrap();
            }
        }
    }
}
