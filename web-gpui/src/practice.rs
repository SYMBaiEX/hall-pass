use super::*;
use wasm_bindgen::JsValue;
#[path = "../../src/ui/lesson_feedback.rs"]
mod feedback;
use feedback::{Feedback, Receipt};
#[path = "../../src/ui/lesson_recording.rs"]
mod recording;
#[path = "../../src/ui/reward_receipt.rs"]
mod reward_receipt;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name=hpReadPreference)]
    fn read_pref(name: &str) -> String;
    #[wasm_bindgen(js_name=hpPreference)]
    fn write_pref(name: &str, value: &str) -> bool;
    #[wasm_bindgen(catch,js_name=hpRetryLater)]
    fn retry_later(id: &str, revision: &str) -> Result<f64, JsValue>;
    #[wasm_bindgen(js_name = hpCanRead)]
    fn can_read() -> bool;
    #[wasm_bindgen(catch, js_name = hpReadTask)]
    async fn read_task(task: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = hpStopTask)]
    fn stop_task();
    #[wasm_bindgen(js_name = hpOpenRecording)]
    fn open_recording(id: &str, revision: &str, asset_id: &str);
    #[wasm_bindgen(catch, js_name = hpOpenLesson)]
    pub(super) async fn open_lesson(id: &str, slug: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = hpExecute)]
    async fn execute(exercise: &str, source: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_name = hpCancel)]
    pub(super) fn cancel();
    #[wasm_bindgen(catch,js_name=hpSaveDraft)]
    fn save_draft(
        id: &str,
        exercise: &str,
        revision: &str,
        value: &str,
        started: bool,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(catch,js_name=hpRecord)]
    fn record(id: &str, revision: &str, status: &str) -> Result<String, JsValue>;
}

#[derive(Clone)]
pub enum Act {
    Settings(appearance::Change),
    Large,
    Narrate,
    Bookmark,
    Notes,
    Notebook,
    AppendDraft,
    RetryLater,
    Recording(String),
    Chat(guide::Choice),
    Nav(Nav),
    Input(String),
    File(usize),
    EditAnswer,
    Run,
    Hint,
    ExploreAnswer(lesson_twist::Action),
    Recall(recall::Action),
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
    notes: Entity<TextareaState>,
    pub tab: usize,
    pub p: Preferences,
    exercise: Exercise,
    _subscriptions: Vec<Subscription>,
}
#[derive(Default)]
pub struct Practice {
    data: serde_json::Value,
    fields: Option<Fields>,
    report: Option<grade::Report>,
    insight: lesson_twist::Insight,
    saved: bool,
    awarded_xp: u16,
    milestones: Vec<reward_receipt::Unlock>,
    failed: bool,
    running: bool,
    hint: bool,
    reset: bool,
    sample: bool,
    show_task: bool,
    reviewed: Vec<Option<bool>>,
    draft_status: &'static str,
    epoch: usize,
    show_notes: bool,
    reading: bool,
    speech_error: bool,
    notes_error: bool,
    lab_error: bool,
    bookmark_error: bool,
    retry_error: bool,
    notebook: Option<notebook::Notebook>,
    notebook_subscription: Option<Subscription>,
}
impl Practice {
    fn tool_errors(&self) -> impl Iterator<Item = &'static str> {
        [
            self.notes_error
                .then_some("Notes could not be saved. Copy them before leaving."),
            self.lab_error
                .then_some("Lab could not be saved. Copy your code before leaving."),
            self.bookmark_error.then_some("Could not save bookmark."),
        ]
        .into_iter()
        .flatten()
    }
    pub(super) fn lab_open(&self) -> bool {
        self.notebook.is_some()
    }
    pub fn prepare(&mut self, large: bool, reduced: bool, w: &mut Window, cx: &mut Cx) {
        let reduce_motion = reduced || cx.reduce_motion();
        if let Some(fields) = self.fields.as_mut() {
            fields.p.reduce_motion = reduce_motion;
            return;
        }
        if self.data.is_null() || self.failed {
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
        let notes = cx.new(|cx| {
            TextareaState::new(w, cx)
                .placeholder("My notes…")
                .default_value(self.data["notes"].as_str().unwrap_or_default().to_owned())
        });
        let key = format!("notes.{}", self.data["id"].as_str().unwrap_or_default());
        let mut subscriptions = vec![
            cx.subscribe(&notes, move |v, field, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change)
                    && let Some(s) = &mut v.practice
                {
                    s.notes_error = !write_pref(&key, field.read(cx).value().as_str());
                    cx.notify();
                }
            }),
            cx.subscribe(&editor, |v, _, event: &InputEvent, cx| v.edited(event, cx)),
            cx.subscribe(&writing, |v, _, event: &InputEvent, cx| v.edited(event, cx)),
        ];
        // A pick uses the hidden field only for its draft. Act::Input handles
        // the tap explicitly so no delayed edit erases the private result.
        if e.kind != "pick" {
            subscriptions
                .push(cx.subscribe(&entry, |v, _, event: &InputEvent, cx| v.edited(event, cx)));
        }
        self.fields = Some(Fields {
            entry,
            editor,
            writing,
            notes,
            tab: 0,
            exercise: e,
            _subscriptions: subscriptions,
            p: Preferences {
                large,
                reduce_motion,
            },
        });
    }
    fn correct(&self) -> bool {
        self.report.as_ref().is_some_and(|report| report.pass)
    }
    fn can_record(&self) -> bool {
        self.correct()
            && !self.saved
            && (!self.fields.as_ref().unwrap().exercise.portfolio()
                || (!self.reviewed.is_empty() && self.reviewed.iter().all(|x| *x == Some(true))))
    }
    fn feedback_summary(&self) -> &str {
        let Some(report) = &self.report else {
            return "";
        };
        if self.fields.as_ref().unwrap().exercise.portfolio() {
            &report.output
        } else if report.pass {
            "Correct. Submit to record your practice."
        } else {
            "Try again. Edit your answer or open the hint."
        }
    }
    fn finish(&mut self, report: grade::Report, input: &str) {
        self.insight
            .checked(&self.fields.as_ref().unwrap().exercise, input, &report);
        self.running = false;
        self.report = Some(report);
        // Echo the learner-facing summary, never code execution output.
        if !self.feedback_summary().is_empty() {
            guide::speak(self.feedback_summary());
        }
        let fields = self.fields.as_mut().unwrap();
        self.show_task = true;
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
        s.report = None;
        s.saved = false;
        s.awarded_xp = 0;
        s.milestones.clear();
        s.reset = false;
        s.sample = false;
        s.reviewed.fill(None);
        let draft = f.value(cx);
        let id = s.data["id"].as_str().unwrap().to_owned();
        let started = !draft.trim().is_empty() && draft != f.exercise.initial();
        let stored = save_draft(
            s.data["id"].as_str().unwrap(),
            &f.exercise.id,
            s.data["revision"].as_str().unwrap(),
            &draft,
            started,
        )
        .is_ok();
        s.draft_status = if stored {
            "Draft saved on this device"
        } else {
            "Storage unavailable. Copy your work before leaving."
        };
        if stored {
            self.mark_queue_started(&id, started);
        }
        cx.notify();
    }
    pub fn act(&mut self, a: Act, w: &mut Window, cx: &mut Cx) {
        if let Act::Recall(action) = a {
            if self.page == Page::Practice && self.practice.is_none() {
                self.recall.apply(action);
                self.catalog_filters.scroll.set_offset(Point::default());
                cx.notify();
            }
            return;
        }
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
            Act::Bookmark => {
                let id = s.data["id"].as_str().unwrap().to_owned();
                let on = s.data["bookmarked"] != true;
                if write_pref(&format!("bookmark.{id}"), if on { "1" } else { "0" }) {
                    s.bookmark_error = false;
                    s.data["bookmarked"] = on.into();
                    self.mark_queue_saved(&id, on);
                } else {
                    s.bookmark_error = true;
                }
            }
            Act::RetryLater => {
                let id = s.data["id"].as_str().unwrap().to_owned();
                let revision = s.data["revision"].as_str().unwrap().to_owned();
                if let Ok(order) = retry_later(&id, &revision) {
                    s.retry_error = false;
                    s.data["retryLater"] = true.into();
                    self.mark_queue_missed(&id, &revision, order as u64);
                } else {
                    s.retry_error = true;
                }
            }
            Act::Narrate => {
                if s.reading {
                    stop_task();
                } else {
                    s.reading = true;
                    s.speech_error = false;
                    let task = e.task.clone();
                    let generation = self.generation;
                    cx.spawn(async move |this, cx| {
                        let failed = read_task(&task).await.is_err();
                        this.update(cx, |view, cx| {
                            if view.generation == generation
                                && let Some(state) = &mut view.practice
                            {
                                state.reading = false;
                                state.speech_error = failed;
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
                }
            }
            Act::Notes => s.show_notes = !s.show_notes,
            Act::Notebook => {
                if s.running {
                    return;
                }
                s.show_task = true;
                s.notebook_subscription = None;
                if s.notebook.take().is_none() {
                    let path = &self.paths[self.path];
                    let key = format!("lab.{}/{}", path.id, path.courses[self.course].id);
                    let editor = cx.new(|cx| {
                        EditorState::new(w, cx)
                            .language("python")
                            .line_number(true)
                            .placeholder("# Try print(2 + 2)")
                            .default_value(read_pref(&key))
                    });
                    s.notebook_subscription = Some(cx.subscribe(
                        &editor,
                        move |v, field, event: &InputEvent, cx| {
                            if matches!(event, InputEvent::Change)
                                && let Some(s) = &mut v.practice
                                && let Some(nb) = &mut s.notebook
                            {
                                if s.running {
                                    cancel();
                                }
                                s.running = false;
                                s.epoch += 1;
                                nb.output.clear();
                                nb.output_error = false;
                                s.lab_error = !write_pref(&key, field.read(cx).value().as_str());
                                cx.notify();
                            }
                        },
                    ));
                    s.notebook = Some(notebook::Notebook {
                        editor,
                        output: String::new(),
                        output_error: false,
                    });
                }
            }
            Act::AppendDraft => {
                if !s.running
                    && e.kind == "py"
                    && let Some(nb) = &s.notebook
                {
                    nb.append(e, &f.value(cx), w, cx);
                }
            }
            Act::Run if s.notebook.is_some() => {
                if s.running {
                    return;
                }
                let nb = s.notebook.as_mut().unwrap();
                let input = nb.editor.read(cx).value().to_string();
                let epoch = s.epoch;
                let generation = self.generation;
                s.running = true;
                nb.output.clear();
                nb.output_error = false;
                cx.spawn(async move |this, cx| {
                    let result = execute(r#"{"kind":"py"}"#, &input).await;
                    this.update(cx, |view, cx| {
                        if view.generation != generation {
                            return;
                        }
                        let Some(s) = &mut view.practice else { return };
                        if s.epoch != epoch {
                            return;
                        }
                        let Some(nb) = &mut s.notebook else { return };
                        s.running = false;
                        nb.output_error = result.is_err();
                        nb.output = result
                            .unwrap_or_else(|err| err)
                            .as_string()
                            .unwrap_or_default();
                        if nb.output.trim().is_empty() {
                            nb.output =
                                "Finished without output. Use print() to inspect a value.".into();
                        }
                        cx.notify();
                    })
                    .ok();
                })
                .detach();
            }
            Act::Recording(asset_id) => {
                guide::stop_speech();
                if let (Some(id), Some(revision)) =
                    (s.data["id"].as_str(), s.data["revision"].as_str())
                {
                    open_recording(id, revision, &asset_id);
                }
            }
            Act::File(n) => f.tab = n,
            Act::EditAnswer => {
                s.show_task = true;
                f.tab = 0;
                if e.code() {
                    f.editor.update(cx, |field, cx| field.focus(w, cx));
                } else if e.portfolio() {
                    f.writing.update(cx, |field, cx| field.focus(w, cx));
                } else if matches!(e.kind.as_str(), "answer" | "hash" | "sig" | "mine") {
                    f.entry.update(cx, |field, cx| field.focus(w, cx));
                }
            }
            Act::Input(value) => {
                if e.kind == "pick" {
                    if !e.options.contains(&value)
                        || (s.report.is_some() && f.entry.read(cx).value().as_str() == value)
                    {
                        return;
                    }
                    let result = evaluate(e, &value);
                    s.insight.checked(e, &value, &result);
                    s.hint = !result.pass && !e.hint.trim().is_empty();
                    f.entry
                        .update(cx, |field, cx| field.set_value(value, w, cx));
                    self.edited(&InputEvent::Change, cx);
                    if let Some(s) = &mut self.practice {
                        s.report = Some(result);
                    }
                    cx.notify();
                    return;
                }
                f.entry
                    .update(cx, |field, cx| field.set_value(value, w, cx));
                self.edited(&InputEvent::Change, cx);
            }
            Act::ExploreAnswer(action) => {
                if s.report.as_ref().is_some_and(|report| report.pass) {
                    s.insight.activate(action);
                }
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
            | Act::Recall(_)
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
                    let previous = shell::Stats::journey_for(&progress["before"]);
                    let stats = shell::Stats::from_progress(&self.paths, &progress);
                    s.milestones = reward_receipt::unlocks(
                        &previous,
                        &stats.journey,
                        self.guide.crew.selected.name(),
                    );
                    let before_xp = progress["before"]["rewards"]["xp"].as_u64().unwrap_or(0);
                    let after_xp = progress["rewards"]["xp"].as_u64().unwrap_or(0);
                    s.awarded_xp = after_xp.saturating_sub(before_xp).min(u16::MAX as u64) as u16;
                    self.stats = stats;
                    self.progress = progress;
                    s.saved = true;
                    s.insight = Default::default();
                    s.data["retryLater"] = false.into();
                    s.retry_error = false;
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
                s.report = None;
                s.saved = false;
                s.awarded_xp = 0;
                s.milestones.clear();
                s.reviewed.fill(None);
                if e.code() {
                    guide::stop_speech();
                    guide::prime();
                    s.running = true;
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
                            s.finish(report, &input);
                            cx.notify();
                        })
                        .ok();
                    })
                    .detach();
                } else {
                    let report = evaluate(e, &input);
                    s.finish(report, &input);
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
    fn earned_receipt(&self, state: &Practice) -> Option<AnyElement> {
        if state.milestones.is_empty() {
            return None;
        }
        let earned = col()
            .gap(px(space::XS))
            .children(reward_receipt::receipt(&state.milestones));
        let reduced = state.fields.as_ref().is_some_and(|f| f.p.reduce_motion)
            || self.progress["reduceMotion"] == true;
        Some(if reduced {
            earned.into_any_element()
        } else {
            earned
                .with_animation(
                    ("earned", self.generation as usize),
                    Animation::new(Duration::from_millis(520)).with_easing(ease_in_out),
                    |v, t| v.opacity(t).relative().top(px(12. * (1. - t))),
                )
                .into_any_element()
        })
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
                let cue = if state.correct() {
                    3
                } else if state.hint || state.report.is_some() {
                    1
                } else {
                    0
                };
                h.child(self.guide.actor(38., cue))
            })
            .when(state.fields.is_some(), |h| {
                h.child(key_chip(cx, "Standard reader", false, Act::Standard))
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

            let course = &self.paths[self.path].courses[self.course];
            body = lesson_tools::Tools {
                name: data["title"].as_str().unwrap_or_default(),
                title_size: ty::PAGE,
                compact: navigation_tokens::read_width() < 460.,
                project: course
                    .project
                    .then(|| course_kind(&self.paths[self.path].id, &course.id, true)),
                bookmarked: data["bookmarked"] == true,
                notes: &fields.notes,
                show_notes: state.show_notes,
                lab: state.notebook.is_some(),
                listen: can_read().then_some((state.reading, state.speech_error)),
                lab_available: true,
                error: None,
            }
            .render(body, cx)
            .children(
                state
                    .tool_errors()
                    .map(|message| txt(message, ty::META, c.red)),
            )
            .child(reader::lesson_body(
                data["body"].as_str().unwrap_or_default(),
                self.large,
            ));
            let materials = data["materials"].as_array().into_iter().flatten();
            let has_media = materials
                .clone()
                .any(|item| matches!(item["kind"].as_str(), Some("mp4" | "wav")));
            let sample = data["example"].as_str().filter(|s| !s.is_empty());
            if !has_media && let Some(sample) = sample {
                body = body.child(reader::example(sample, self.large));
            }
            for item in materials {
                let caption = item["caption"]
                    .as_str()
                    .unwrap_or("Lesson material")
                    .to_owned();
                let text = item["data"].as_str().unwrap_or_default();
                let material = match item["kind"].as_str() {
                    Some("mp4" | "wav") => recording::controls(
                        cx,
                        item["kind"] == "mp4",
                        Act::Recording(item["id"].as_str().unwrap_or_default().to_owned()),
                        None,
                        "Opens the browser player. You can also save a copy there.",
                    ),
                    Some("diagram") => reader::example(text, self.large),
                    _ => reader::rich(text, self.large),
                };
                body = body.child(col().gap(px(space::XS)).child(material).child(txt(
                    caption,
                    ty::CONTROL,
                    c.soft,
                )));
            }
            if has_media && let Some(sample) = sample {
                body = body.child(reader::example(sample, self.large));
            }
            let mut work = col()
                .min_w_0()
                .gap(px(space::MD))
                .child(cap(e.label()))
                .child(reader::rich(&e.task, self.large));
            let onward = self.next_lesson();
            let next = if onward.is_some() {
                ("Next lesson", Act::Next)
            } else {
                ("Back to overview", Act::Back)
            };
            let mut result = state.report.as_ref().filter(|_| !portfolio).map(|report| {
                let input = fields.value(cx);
                let receipt = if state.saved {
                    let chapter_done = course.chapters.iter().any(|chapter| {
                        chapter.lessons.iter().any(|l| data["id"] == l.id)
                            && chapter.lessons.iter().all(|l| self.stats.done(l))
                    });
                    Receipt::saved(
                        state.awarded_xp,
                        course.project,
                        course.lessons().all(|l| self.stats.done(l)),
                        chapter_done,
                    )
                } else {
                    Receipt::Check
                };
                let recorded = state.saved && report.pass;
                let suggestion = (recorded && self.progress["before"]["firstToday"] == true)
                    .then(|| self.quest_plan().suggestion);
                let feedback = Feedback {
                    report,
                    path_id: &self.paths[self.path].id,
                    lesson_id: data["id"].as_str().unwrap_or_default(),
                    revision: data["revision"].as_str().unwrap_or_default(),
                    insight: &state.insight,
                    exercise: e,
                    completed: recorded.then(|| feedback::Completion {
                        title: data["title"].as_str().unwrap_or_default(),
                        next: onward.and_then(|(p, c, i)| {
                            self.paths[p].courses[c]
                                .lessons()
                                .nth(i)
                                .map(|step| (step.id.as_str(), step.title.as_str()))
                        }),
                        suggestion: suggestion.as_ref().and_then(|step| step.id.as_deref()),
                    }),
                    input: &input,
                    receipt,
                    hint: state.hint,
                    large: self.large,
                };
                let mut info = feedback.panel(
                    cx,
                    state
                        .saved
                        .then(|| key_button(cx, next.0, "arrow-right", next.1.clone(), true)),
                    state
                        .saved
                        .then(|| self.progress["dailyStars"].as_u64().unwrap_or(0) as usize),
                    Act::EditAnswer,
                    Act::Hint,
                );
                info = info.children(self.earned_receipt(state));
                if let Some(step) = &suggestion {
                    info = info.child(journey::guidance(
                        self.guide.crew.selected.name(),
                        step,
                        |id| {
                            self.quest_target(id)
                                .map(|(lesson, act)| (lesson.title.clone(), act))
                        },
                        cx,
                    ));
                }
                feedback.details(info)
            });
            if e.code() {
                let status = state.report.as_ref().map(|report| {
                    super::exercise_view::CodeStatus::from_check(report.pass, state.saved)
                });
                let result = if fields.on_results_tab(e) {
                    result
                        .take()
                        .map(|info| info.when(look().modern(), |v| v.border_0().bg(rgba(0))))
                } else {
                    None
                };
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
                work = work.child(fields.lab(e, state.report.as_ref().map(|r| r.pass), cx));
            }
            let label = if state.running {
                "Running…"
            } else if e.code() {
                "Run code"
            } else if e.task.contains("Use **Run**") {
                "Run"
            } else if portfolio {
                "Check structure"
            } else {
                "Check answer"
            };
            let mut actions = row()
                .flex_wrap()
                .gap(px(space::XS))
                .when(e.kind != "pick" || state.report.is_none(), |v| {
                    v.child(key_button(cx, label, "", Act::Run, !state.correct()))
                })
                .when(!portfolio && state.can_record(), |v| {
                    v.child(
                        key_button(cx, "Submit practice", "check", Act::Record, true)
                            .aria_description(
                                "Records self-reported practice. A first pass awards XP.",
                            ),
                    )
                })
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
            if state.hint && (state.report.is_none() || state.correct() || portfolio) {
                work = work.child(reader::rich(&e.hint, self.large));
            }
            work = work.children(result);
            if portfolio && !state.draft_status.is_empty() {
                work = work.child(
                    txt(state.draft_status, ty::META, c.soft)
                        .id("draft-status")
                        .role(Role::Status)
                        .aria_label(state.draft_status),
                );
            }
            if portfolio && state.report.is_some() {
                let feedback = state.feedback_summary().to_owned();
                work = work.child(
                    txt(feedback.clone(), ty::BODY, c.ink)
                        .id("practice-feedback")
                        .role(Role::Status)
                        .aria_label(feedback),
                );
                if state.correct() {
                    work = work.child(reader::rich(&e.feedback, self.large));
                    let review = RubricProgress::new(&state.reviewed);
                    let summary = review.summary();
                    work = work
                        .child(
                            txt(
                                summary.clone(),
                                ty::CONTROL,
                                if review.all_met() { c.green } else { c.soft },
                            )
                            .font_weight(FontWeight::BOLD)
                            .id("rubric-progress")
                            .role(Role::Status)
                            .aria_label(summary),
                        )
                        .when(!state.saved, |v| {
                            v.child(txt(
                                review.guidance(),
                                ty::BODY,
                                if review.needs_revision() {
                                    c.accent
                                } else {
                                    c.soft
                                },
                            ))
                        })
                        .child(rubric_items(e, &state.reviewed, self.large, cx))
                        .child(key_chip(cx, "Sample response", state.sample, Act::Sample));
                    if state.sample {
                        work = work.child(reader::rich(&e.solution, self.large));
                    }
                } else if !state.running {
                    work = work.child(txt("Try again", ty::BODY, c.accent));
                }
            }
            if !state.correct() && !state.running && state.report.is_some() {
                work = if data["retryLater"] == true {
                    work.child(txt("Saved for retry", ty::META, c.soft))
                } else {
                    work.child(key_chip(cx, "Retry later", false, Act::RetryLater))
                };
            }
            if state.retry_error {
                work = work.child(txt("Could not save for retry. Try again.", ty::META, c.red));
            }
            if !portfolio && !state.draft_status.is_empty() {
                work = work.child(
                    txt(state.draft_status, ty::META, c.soft)
                        .id("draft-status")
                        .role(Role::Status)
                        .aria_label(state.draft_status),
                );
            }
            if portfolio && state.can_record() {
                work = work.child(key_button(cx, "Record self-review", "", Act::Record, true));
            }
            if portfolio && state.saved {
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
                work = work.children(self.earned_receipt(state));
            }
            let work = if let Some(nb) = &state.notebook {
                nb.render(e, viewport().height, state.running, Act::Run, cx)
            } else {
                work.p(px(space::LG))
            };
            let work = if navigation_tokens::stacked() && !state.show_task {
                work.children(
                    state
                        .tool_errors()
                        .map(|message| txt(message, ty::META, c.red)),
                )
            } else {
                work
            };
            let header = if navigation_tokens::stacked() {
                let total = self.paths[self.path].courses[self.course].lessons().count();
                col()
                    .flex_none()
                    .child(header)
                    .child(lesson_panes::switcher(
                        cx,
                        "Lesson",
                        if state.notebook.is_some() {
                            "Python lab"
                        } else if portfolio {
                            "Write"
                        } else {
                            "Exercise"
                        },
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
                        work_key: format!(
                            "{}-{}-{}",
                            self.generation,
                            fields.tab,
                            state.notebook.is_some()
                        ),
                        show_task: state.show_task,
                        reviewing: portfolio,
                    }
                    .render(header, body, work, None),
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
