use super::*;
use wasm_bindgen::JsValue;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = hpOpenLesson)]
    async fn open_lesson(id: &str, slug: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = hpEnterAnswer)]
    async fn enter_answer(question: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = hpPractice)]
    async fn practice_editor(lesson: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(catch, js_name = hpRecord)]
    fn record(id: &str, revision: &str, status: &str) -> Result<String, JsValue>;
}

#[derive(Default)]
pub struct Practice {
    data: serde_json::Value,
    selection: Vec<usize>,
    feedback: String,
    correct: bool,
    saved: bool,
    failed: bool,
}
fn control(id: &'static str, label: &'static str) -> Stateful<Div> {
    row()
        .id(id)
        .cursor_pointer()
        .rounded(px(radius::CONTROL))
        .bg(rgb(colors().ink))
        .px(px(space::MD))
        .py(px(space::SM))
        .hover(|v| v.opacity(0.85))
        .child(txt(label, ty::CONTROL, colors().deep))
}
impl Workspace {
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
    fn check(&mut self, input: &str, cx: &mut Context<Self>) {
        let Some(state) = self.practice.as_mut() else {
            return;
        };
        let e = &state.data["exercise"];
        let Some(target) = e["solution"].as_str() else {
            return;
        };
        state.correct =
            check_answer::matches_answer(e["kind"].as_str().unwrap_or_default(), input, target);
        state.feedback = if state.correct {
            format!("Correct. {}", e["feedback"].as_str().unwrap_or_default())
        } else {
            format!("Try again. {}", e["hint"].as_str().unwrap_or_default())
        };
        cx.notify();
    }
    pub fn reader(&self, state: &Practice, cx: &Context<Self>) -> Div {
        let c = colors();
        let data = &state.data;
        let back = control("back", "Back to courses").on_click(cx.listener(|this, _, _, cx| {
            this.practice = None;
            cx.notify()
        }));
        let mut body = col()
            .gap(px(space::LG))
            .p(px(viewport().gutter()))
            .max_w(px(layout::SUMMARY_WIDTH))
            .mx_auto();
        if state.failed {
            body = body.child(txt(
                "Lesson unavailable. Return to courses and try again.",
                ty::BODY,
                c.ink,
            ));
        } else if data.is_null() {
            body = body.child(cap("Opening lesson…"));
        } else {
            let e = &data["exercise"];
            let kind = e["kind"].as_str().unwrap_or_default();
            let url = format!("/learn?id={}", data["id"].as_str().unwrap());
            let portfolio = kind == "portfolio";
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
            body = body
                .child(rule())
                .child(cap("YOUR TURN"))
                .child(reader::rich(
                    e["task"].as_str().unwrap_or_default(),
                    self.large,
                ));
            if !state.correct && matches!(kind, "pick" | "order") {
                let options = e["options"].as_array().unwrap();
                for (i, option) in options.iter().enumerate() {
                    let selected = state.selection.iter().position(|&v| v == i);
                    let name = option.as_str().unwrap().to_owned();
                    let order = kind == "order";
                    let label = if order {
                        selected
                            .map(|n| format!("{}. {}", n + 1, name))
                            .unwrap_or_else(|| name.clone())
                    } else {
                        name.clone()
                    };
                    body = body.child(
                        entry("option", i, &label, selected.is_some(), false).on_click(
                            cx.listener(move |this, _, _, cx| {
                                let state = this.practice.as_mut().unwrap();
                                if order {
                                    if let Some(n) = selected {
                                        state.selection.remove(n);
                                    } else {
                                        state.selection.push(i);
                                    }
                                    state.feedback.clear();
                                    cx.notify();
                                } else {
                                    state.selection = vec![i];
                                    this.check(&name, cx);
                                }
                            }),
                        ),
                    );
                }
                if kind == "order" {
                    body = body.child(control("check", "Check order").on_click(cx.listener(
                        |this, _, _, cx| {
                            let state = this.practice.as_ref().unwrap();
                            let input = state
                                .selection
                                .iter()
                                .filter_map(|&i| state.data["exercise"]["options"][i].as_str())
                                .collect::<Vec<_>>()
                                .join("~");
                            this.check(&input, cx);
                        },
                    )));
                }
            } else if !state.correct && kind == "answer" {
                let question = e["task"].as_str().unwrap_or_default().to_owned();
                body = body.child(control("answer", "Enter answer").on_click(cx.listener(
                    move |this, _, _, cx| {
                        let q = question.clone();
                        let generation = this.generation;
                        cx.spawn(async move |this, cx| {
                            if let Some(input) =
                                enter_answer(&q).await.ok().and_then(|v| v.as_string())
                            {
                                this.update(cx, |v, cx| {
                                    if v.generation == generation {
                                        v.check(&input, cx)
                                    }
                                })
                                .ok();
                            }
                        })
                        .detach();
                    },
                )));
            } else if !state.correct
                && let Ok(exercise) = serde_json::from_value::<Exercise>(e.clone())
            {
                let label = if exercise.code() {
                    "Write and run code"
                } else if portfolio {
                    "Open writing desk"
                } else {
                    "Open lab"
                };
                let lesson = data.to_string();
                body =
                    body.child(cap(exercise.label()))
                        .child(control("practice", label).on_click(cx.listener(
                            move |this, _, _, cx| {
                                let generation = this.generation;
                                let lesson = lesson.clone();
                                cx.spawn(async move |this, cx| {
                                    let result = practice_editor(&lesson).await;
                                    this.update(cx, |v, cx| {
                                        if generation != v.generation {
                                            return;
                                        }
                                        let Some(state) = v.practice.as_mut() else {
                                            return;
                                        };
                                        match result {
                                            Ok(value) if value.as_bool() == Some(true) => {
                                                state.correct = true;
                                                let message = if portfolio {
                                                    "Rubric reviewed."
                                                } else {
                                                    "Checks passed."
                                                };
                                                let feedback = state.data["exercise"]["feedback"]
                                                    .as_str()
                                                    .unwrap_or_default();
                                                state.feedback = format!("{message} {feedback}");
                                            }
                                            Err(_) => state.feedback =
                                                "Unable to open activity. Try the standard editor."
                                                    .into(),
                                            _ => return,
                                        }
                                        cx.notify();
                                    })
                                    .ok();
                                })
                                .detach();
                            },
                        )));
            }
            if !state.feedback.is_empty() {
                body = body.child(reader::rich(&state.feedback, self.large));
            }
            if state.correct && !state.saved {
                let (label, status) = if portfolio {
                    ("Record self-review", "self-reviewed")
                } else {
                    ("Record practice", "checked")
                };
                let save = cx.listener(move |this: &mut Self, _: &ClickEvent, _, cx| {
                    let practice = this.practice.as_mut().unwrap();
                    let data = &practice.data;
                    let progress = record(
                        data["id"].as_str().unwrap(),
                        data["revision"].as_str().unwrap(),
                        status,
                    )
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok());
                    if let Some(progress) = progress {
                        this.progress = progress;
                        practice.saved = true;
                        practice.feedback = "Practice recorded on this device.".into();
                    } else {
                        practice.feedback =
                            "Could not save progress. Check your browser storage and try again."
                                .into();
                    }
                    cx.notify();
                });
                body = body.child(control("record", label).on_click(save));
            }
            if state.saved
                && let Some(next) = self.paths[self.path].courses[self.course]
                    .chapters
                    .iter()
                    .flat_map(|ch| &ch.lessons)
                    .nth(self.lesson + 1)
            {
                let id = next.id.clone();
                body = body.child(control("next", "Next lesson").on_click(cx.listener(
                    move |this, _, _, cx| {
                        this.lesson += 1;
                        this.open(id.clone(), cx);
                    },
                )));
            }
            body = body.child(
                control("editor", "Open full practice editor").on_click(move |_, _, _| go(&url)),
            );
        }
        col()
            .size_full()
            .bg(rgb(c.bg))
            .text_color(rgb(c.ink))
            .font_family(ty::SANS)
            .child(row().flex_none().p(px(space::SM)).child(back))
            .child(
                div()
                    .id(("reader", self.generation as usize))
                    .flex_1()
                    .overflow_y_scroll()
                    .child(body),
            )
    }
}
