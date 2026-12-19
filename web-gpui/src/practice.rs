use super::*;
use wasm_bindgen::JsValue;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = hpOpenLesson)]
    pub(super) async fn open_lesson(id: &str, slug: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = hpExecute)]
    async fn execute(exercise: &str, source: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = hpCancel)]
    pub(super) fn cancel();
    #[wasm_bindgen(catch,js_name=hpSaveDraft)]
    fn save_draft(id: &str, exercise: &str, revision: &str, value: &str) -> Result<(), JsValue>;
    #[wasm_bindgen(catch,js_name=hpRecord)]
    fn record(id: &str, revision: &str, status: &str) -> Result<String, JsValue>;
}

#[derive(Clone)]
pub enum Act {
    Settings(appearance::Change),
    Large,
    Chat(guide::Choice),
    Nav(Nav),
    Input(String),
    File(usize),
    Run,
    Hint,
    Reset,
    Review(usize, bool),
    Sample,
    ShowTask(bool),
    Standard,
    Back,
    Next,
    Record,
}
pub struct Preferences {
    pub large: bool,
    pub reduce_motion: bool,
}
pub struct Fields {
    pub entry: Entity<InputState>,
    pub editor: Entity<EditorState>,
    writing: Entity<TextareaState>,
    pub tab: usize,
    pub p: Preferences,
    exercise: Exercise,
    _subscriptions: Vec<Subscription>,
}
#[derive(Default)]
pub struct Practice {
    data: serde_json::Value,
    fields: Option<Fields>,
    feedback: String,
    correct: bool,
    saved: bool,
    milestones: Vec<String>,
    failed: bool,
    running: bool,
    hint: bool,
    reset: bool,
    sample: bool,
    show_task: bool,
    reviewed: Vec<Option<bool>>,
    draft_status: &'static str,
    epoch: usize,
}
impl Practice {
    pub fn prepare(&mut self, large: bool, w: &mut Window, cx: &mut Cx) {
        if self.fields.is_some() || self.data.is_null() || self.failed {
            return;
        }
        let Ok(e) = serde_json::from_value::<Exercise>(self.data["exercise"].clone()) else {
            self.failed = true;
            return;
        };
        let value = self.data["draft"]
            .as_str()
            .unwrap_or_else(|| e.initial())
            .to_owned();
        self.reviewed = vec![None; e.options.len()];
        let entry = cx.new(|cx| {
            InputState::new(w, cx)
                .default_value(if e.code() || e.portfolio() {
                    String::new()
                } else {
                    value.clone()
                })
                .placeholder("Enter your answer…")
        });
        let editor = cx.new(|cx| {
            EditorState::new(w, cx)
                .language(e.editor_language())
                .line_number(true)
                .default_value(if e.code() {
                    value.clone()
                } else {
                    String::new()
                })
        });
        let writing = cx.new(|cx| {
            TextareaState::new(w, cx)
                .placeholder("Begin your draft…")
                .default_value(if e.portfolio() { value } else { String::new() })
        });
        let subscriptions = vec![
            cx.subscribe(&entry, |v, _, event: &InputEvent, cx| v.edited(event, cx)),
            cx.subscribe(&editor, |v, _, event: &InputEvent, cx| v.edited(event, cx)),
            cx.subscribe(&writing, |v, _, event: &InputEvent, cx| v.edited(event, cx)),
        ];
        self.fields = Some(Fields {
            entry,
            editor,
            writing,
            tab: 0,
            exercise: e,
            _subscriptions: subscriptions,
            p: Preferences {
                large,
                reduce_motion: cx.reduce_motion(),
            },
        });
    }
    fn can_record(&self) -> bool {
        self.correct
            && !self.saved
            && (!self.fields.as_ref().unwrap().exercise.portfolio()
                || (!self.reviewed.is_empty() && self.reviewed.iter().all(|x| *x == Some(true))))
    }
    fn feedback_summary(&self) -> &str {
        if !self.fields.as_ref().unwrap().exercise.code() {
            &self.feedback
        } else if self.correct {
            "Check passed."
        } else {
            "Check did not pass."
        }
    }
    fn finish(&mut self, report: grade::Report) {
        self.running = false;
        self.correct = report.pass;
        self.feedback = report.output;
        // Echo the learner-facing summary, never code execution output.
        if !self.feedback.is_empty() {
            guide::speak(self.feedback_summary());
        }
        let fields = self.fields.as_mut().unwrap();
        if fields.exercise.code() {
            fields.tab = fields.exercise.files.len() + 2
        }
    }
}
impl Fields {
    fn value(&self, cx: &Cx) -> String {
        if self.exercise.code() {
            self.editor.read(cx).value().to_string()
        } else if self.exercise.portfolio() {
            self.writing.read(cx).value().to_string()
        } else {
            self.entry.read(cx).value().to_string()
        }
    }
}
impl Workspace {
    fn edited(&mut self, event: &InputEvent, cx: &mut Cx) {
        if !matches!(event, InputEvent::Change) {
            return;
        }
        let Some(s) = &mut self.practice else { return };
        let Some(f) = &s.fields else { return };
        if s.running {
            cancel()
        }
        s.epoch += 1;
        s.running = false;
        s.correct = false;
        s.saved = false;
        s.reset = false;
        s.sample = false;
        s.feedback.clear();
        s.reviewed.fill(None);
        s.draft_status = if save_draft(
            s.data["id"].as_str().unwrap(),
            &f.exercise.id,
            s.data["revision"].as_str().unwrap(),
            &f.value(cx),
        )
        .is_ok()
        {
            "Draft saved on this device"
        } else {
            "Storage unavailable. Copy your work before leaving."
        };
        cx.notify();
    }
    pub fn act(&mut self, a: Act, w: &mut Window, cx: &mut Cx) {
        if let Act::Settings(change) = a {
            return self.customize(change, w, cx);
        }
        if matches!(a, Act::Large) {
            self.large = !self.large;
            self.save("large", if self.large { "1" } else { "0" }, cx);
            return;
        }
        if let Act::Chat(choice) = a {
            return self.chat_choice(choice, w, cx);
        }
        if let Act::Nav(nav) = a {
            self.navigate(nav, w, cx);
            return;
        }
        let Some(s) = &mut self.practice else { return };
        if matches!(a, Act::Back) {
            guide::stop_speech();
            cancel();
            self.practice = None;
            self.leave_reader(cx);
            cx.notify();
            return;
        }
        if matches!(a, Act::Standard) {
            if let Some(id) = s.data["id"].as_str() {
                go(&format!("/learn?id={id}"))
            }
            return;
        }
        if matches!(a, Act::Record) && !s.can_record() {
            return;
        }
        let Some(f) = &mut s.fields else { return };
        let e = &f.exercise;
        match a {
            Act::File(n) => f.tab = n,
            Act::Input(value) => {
                f.entry
                    .update(cx, |field, cx| field.set_value(value, w, cx));
                self.edited(&InputEvent::Change, cx);
            }
            Act::Hint => {
                s.hint = !s.hint;
                if s.hint {
                    guide::speak(&e.hint);
                } else {
                    guide::stop_speech();
                }
            }
            Act::ShowTask(task) => s.show_task = task,
            Act::Sample => s.sample = !s.sample,
            Act::Review(i, yes) => s.reviewed[i] = Some(yes),
            Act::Large
            | Act::Settings(_)
            | Act::Chat(_)
            | Act::Nav(_)
            | Act::Back
            | Act::Standard => unreachable!(),
            Act::Next => {
                if !s.saved {
                    return;
                }
                if let Some(next) = self.next_lesson() {
                    self.navigate(Nav::Open(next), w, cx)
                }
            }
            Act::Record => {
                let status = if e.portfolio() {
                    "self-reviewed"
                } else {
                    "checked"
                };
                let progress: Option<serde_json::Value> = record(
                    s.data["id"].as_str().unwrap(),
                    s.data["revision"].as_str().unwrap(),
                    status,
                )
                .ok()
                .and_then(|s| serde_json::from_str(&s).ok());
                if let Some(progress) = progress {
                    let previous = &shell::Stats::journey_for(&progress["before"]);
                    let stats = shell::Stats::from_progress(&self.paths, &progress);
                    s.milestones = stats
                        .journey
                        .milestones(previous, self.guide.crew.selected.name());
                    for (old, track) in previous
                        .medals
                        .tracks
                        .iter()
                        .zip(stats.journey.medals.tracks)
                    {
                        for i in old.earned()..track.earned() {
                            s.milestones.push(format!(
                                "{}  ·  {} medal",
                                track.title,
                                track.tiers()[i].name
                            ));
                        }
                    }
                    self.stats = stats;
                    self.progress = progress;
                    s.saved = true;
                    s.draft_status = "Practice recorded on this device.";
                    if self.progress["before"]["firstToday"] == true {
                        guide::speak(self.quest_plan().suggestion.hint);
                    }
                } else {
                    s.draft_status = "Could not save. Check browser storage and retry.";
                }
            }

            Act::Reset => {
                if s.reset {
                    f.editor.update(cx, |field, cx| {
                        field.set_value(e.initial().to_owned(), w, cx)
                    });
                    f.tab = 0;
                    self.edited(&InputEvent::Change, cx);
                } else {
                    s.reset = true;
                }
            }
            Act::Run => {
                if s.running {
                    return;
                }
                s.reset = false;
                let input = f.value(cx);
                if e.code() {
                    guide::stop_speech();
                    guide::prime();
                    s.running = true;
                    s.feedback.clear();
                    s.correct = false;
                    let epoch = s.epoch;
                    let generation = self.generation;
                    let json = s.data["exercise"].to_string();
                    cx.spawn(async move |this, cx| {
                        let output = execute(&json, &input).await;
                        this.update(cx, |view, cx| {
                            if view.generation != generation {
                                return;
                            }
                            let Some(s) = &mut view.practice else { return };
                            if s.epoch != epoch {
                                return;
                            }
                            let e = &s.fields.as_ref().unwrap().exercise;
                            let report = grade::evaluate_with(e, &input, |_, _| {
                                output
                                    .map_err(|err| {
                                        anyhow::anyhow!(
                                            "{}",
                                            err.as_string()
                                                .unwrap_or_else(|| "Execution failed".into())
                                        )
                                    })?
                                    .as_string()
                                    .ok_or_else(|| anyhow::anyhow!("Missing output"))
                            });
                            s.finish(report);
                            cx.notify();
                        })
                        .ok();
                    })
                    .detach();
                } else {
                    let report = evaluate(e, &input);
                    s.finish(report);
                }
            }
        }
        cx.notify();
    }
    pub fn open(&mut self, id: String, cx: &mut Context<Self>) {
        self.practice = Some(Practice::default());
        self.generation += 1;
        let version = self.generation;
        let slug = self.paths[self.path].slug.clone();
        cx.notify();
        cx.spawn(async move |this, cx| {
            let data = open_lesson(&id, &slug)
                .await
                .ok()
                .and_then(|v| v.as_string())
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
            this.update(cx, |view, cx| {
                if version != view.generation {
                    return;
                }
                if let Some(state) = &mut view.practice {
                    match data {
                        Some(value) if value["id"] == id => state.data = value,
                        _ => state.failed = true,
                    }
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
    pub fn reader(&self, state: &Practice, cx: &Context<Self>) -> Div {
        let c = colors();
        let data = &state.data;
        guide::begin_frame(false);
        let header = row()
            .flex_none()
            .p(px(space::SM))
            .justify_between()
            .child(key_chip(cx, "Back", false, Act::Back))
            .when(viewport().width >= 370., |h| {
                let cue = if state.correct {
                    3
                } else if state.hint || !state.feedback.is_empty() {
                    1
                } else {
                    0
                };
                h.child(self.guide.actor(38., cue))
            })
            .when(state.fields.is_some(), |h| {
                h.child(key_chip(cx, "Standard editor", false, Act::Standard))
            });
        let mut body = col()
            .gap(px(space::LG))
            .p(px(viewport().gutter()))
            .max_w(px(layout::SUMMARY_WIDTH))
            .mx_auto();
        if state.failed {
            let message = "Lesson unavailable. Return to courses and try again.";
            body = body.child(
                txt(message, ty::BODY, c.ink)
                    .id("lesson-error")
                    .role(Role::Status)
                    .aria_label(message),
            );
        } else if data.is_null() {
            body = body.child(cap("Opening lesson…"));
        } else {
            let fields = state.fields.as_ref().unwrap();
            let e = &fields.exercise;
            let portfolio = e.portfolio();

            body = body
                .child(title(
                    data["title"].as_str().unwrap_or_default().to_owned(),
                    ty::PAGE,
                ))
                .child(reader::rich(
                    data["body"].as_str().unwrap_or_default(),
                    self.large,
                ));
            for item in data["materials"].as_array().into_iter().flatten() {
                body = body.child(cap(item["caption"]
                    .as_str()
                    .unwrap_or("Lesson material")
                    .to_owned()));
                let text = item["data"].as_str().unwrap_or_default();
                body = if item["kind"] == "diagram" {
                    body.child(reader::example(text, self.large))
                } else {
                    body.child(reader::rich(text, self.large))
                };
            }
            if let Some(sample) = data["example"].as_str().filter(|s| !s.is_empty()) {
                body = body.child(reader::example(sample, self.large));
            }
            let mut work = col()
                .min_w_0()
                .gap(px(space::MD))
                .child(cap(e.label()))
                .child(reader::rich(&e.task, self.large));
            if e.code() {
                let result = (!state.feedback.is_empty()).then(|| reader::block(&state.feedback));
                let status = result.as_ref().map(|_| {
                    super::exercise_view::CodeStatus::from_check(state.correct, state.saved)
                });
                work = work.child(fields.code(
                    e,
                    navigation_tokens::editor_height(),
                    status,
                    result,
                    cx,
                ));
            } else if portfolio {
                let (words, paragraphs) = grade::portfolio_counts(&fields.value(cx));
                work = work
                    .child(
                        Textarea::new(&fields.writing)
                            .aria_label("Portfolio draft")
                            .h(px(navigation_tokens::editor_height())),
                    )
                    .child(mono(format!(
                        "{words} words · {paragraphs} qualifying paragraphs"
                    )));
            } else {
                work = work.child(fields.lab(e, cx));
            }
            let label = if state.running {
                "Running…"
            } else if e.code() {
                "Run code"
            } else if portfolio {
                "Check structure"
            } else {
                "Check answer"
            };
            let mut actions = row()
                .flex_wrap()
                .gap(px(space::XS))
                .child(key_button(cx, label, "", Act::Run, true))
                .child(key_chip(cx, "Hint", state.hint, Act::Hint));
            if e.code() {
                actions = actions.child(key_chip(
                    cx,
                    if state.reset {
                        "Confirm reset"
                    } else {
                        "Reset"
                    },
                    state.reset,
                    Act::Reset,
                ));
            }
            work = work.child(actions);
            if state.hint {
                work = work.child(reader::rich(&e.hint, self.large));
            }
            if !state.feedback.is_empty() {
                let feedback = state.feedback_summary().to_owned();
                work = work.child(
                    txt(feedback.clone(), ty::BODY, c.ink)
                        .id("practice-feedback")
                        .role(Role::Status)
                        .aria_label(feedback),
                );
                if state.correct {
                    work = work.child(reader::rich(&e.feedback, self.large));
                    if portfolio {
                        work = work
                            .child(txt(
                                "Mark each criterion Met or Revise. Editing resets your review.",
                                ty::BODY,
                                c.soft,
                            ))
                            .child(rubric_items(e, &state.reviewed, self.large, cx));
                        work =
                            work.child(key_chip(cx, "Sample response", state.sample, Act::Sample));
                        if state.sample {
                            work = work.child(reader::rich(&e.solution, self.large));
                        }
                    }
                } else if !state.running {
                    work = work.child(txt("Try again", ty::BODY, c.accent));
                }
            }
            if !state.draft_status.is_empty() {
                work = work.child(
                    txt(state.draft_status, ty::META, c.soft)
                        .id("draft-status")
                        .role(Role::Status)
                        .aria_label(state.draft_status),
                );
            }
            if state.can_record() {
                work = work.child(key_button(
                    cx,
                    if portfolio {
                        "Record self-review"
                    } else {
                        "Record practice"
                    },
                    "",
                    Act::Record,
                    true,
                ));
            }
            if state.saved {
                work = work.child(daily_stars(
                    self.progress["dailyStars"].as_u64().unwrap_or(0) as usize,
                ));
                let (label, act) = if self.next_lesson().is_some() {
                    ("Next lesson", Act::Next)
                } else {
                    ("Back to overview", Act::Back)
                };
                work = work.child(key_button(cx, label, "", act, true));
                if self.progress["before"]["firstToday"] == true {
                    work = work.child(journey::guidance(
                        self.guide.crew.selected.name(),
                        &self.quest_plan().suggestion,
                        |id| {
                            self.quest_target(id)
                                .map(|(lesson, act)| (lesson.title.clone(), act))
                        },
                        cx,
                    ));
                }
                if !state.milestones.is_empty() {
                    let earned = col()
                        .gap(px(space::XS))
                        .children(state.milestones.iter().map(|message| {
                            row()
                                .gap(px(space::SM))
                                .child(icon("trophy", 18, c.xp()))
                                .child(title(message.clone(), ty::CONTROL).min_w_0().flex_1())
                        }));
                    let earned = if fields.p.reduce_motion || self.progress["reduceMotion"] == true
                    {
                        earned.into_any_element()
                    } else {
                        earned
                            .with_animation(
                                ("earned", self.generation as usize),
                                Animation::new(Duration::from_millis(520)).with_easing(ease_in_out),
                                |v, t| v.opacity(t).relative().top(px(12. * (1. - t))),
                            )
                            .into_any_element()
                    };
                    work = work.child(earned);
                }
            }
            let header = if navigation_tokens::stacked() {
                let total = self.paths[self.path].courses[self.course].lessons().count();
                col()
                    .flex_none()
                    .child(header)
                    .child(lesson_panes::switcher(
                        cx,
                        "Lesson",
                        if portfolio { "Write" } else { "Exercise" },
                        state.show_task,
                        txt(format!("{}/{}", self.lesson + 1, total), ty::META, c.soft),
                    ))
            } else {
                header
            };
            return col()
                .size_full()
                .bg(rgb(c.bg))
                .text_color(rgb(c.ink))
                .font_family(ty::SANS)
                .child(
                    lesson_panes::Panes {
                        lesson_key: &self.generation.to_string(),
                        work_key: format!("{}-{}", self.generation, fields.tab),
                        show_task: state.show_task,
                        reviewing: portfolio,
                    }
                    .render(header, body, work.p(px(space::LG)), None),
                );
        }
        col()
            .size_full()
            .bg(rgb(c.bg))
            .text_color(rgb(c.ink))
            .font_family(ty::SANS)
            .child(header)
            .child(
                div()
                    .id(("reader", self.generation))
                    .flex_1()
                    .overflow_y_scroll()
                    .child(body),
            )
    }
}
