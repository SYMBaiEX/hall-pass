//! A private Python scratchpad per course or project. It has no assessment
//! input or expected output and cannot call the submission path.
use super::{navigation_tokens as nav, *};

pub(super) struct Notebook {
    pub(super) editor: Entity<EditorState>,
    pub(super) output: String,
}

impl Hall {
    pub(super) fn toggle_notebook(&mut self, w: &mut Window, cx: &mut Cx) {
        if self.busy {
            return;
        }
        self.show_task = true;
        if self.notebook.take().is_some() {
            self.notebook_subscription = None;
            return;
        }
        let Some((m, c, _, _)) = self.lib.lookup(&self.p.active) else {
            return;
        };
        let key = format!("{}/course/{}", m.id, c.id);
        let text = self.p.experiments.get(&key).cloned().unwrap_or_default();
        let editor = cx.new(|cx| {
            EditorState::new(w, cx)
                .language("python")
                .line_number(true)
                .default_value(text)
        });
        self.notebook_subscription =
            Some(cx.subscribe(&editor, move |s, field, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    let Some(nb) = &mut s.notebook else { return };
                    nb.output.clear();
                    s.p.experiments
                        .insert(key.clone(), field.read(cx).value().to_string());
                    s.save();
                    s.epoch += 1;
                    s.busy = false;
                    cx.notify();
                }
            }));
        self.notebook = Some(Notebook {
            editor,
            output: String::new(),
        });
        self.celebration = None;
    }

    pub(super) fn experiment(&mut self, cx: &mut Cx) {
        let Some(nb) = &mut self.notebook else { return };
        if self.busy {
            return;
        }
        let input = nb.editor.read(cx).value().to_string();
        if input.trim().is_empty() {
            nb.output = "Write a Python expression inside print() to see its value here.".into();
            return;
        }
        self.busy = true;
        nb.output.clear();
        self.epoch += 1;
        let epoch = self.epoch;
        cx.spawn(async move |this, cx| {
            let out = cx
                .background_executor()
                .spawn(async move { experiment_python(&input) })
                .await;
            this.update(cx, |s, cx| {
                if s.epoch != epoch {
                    return;
                }
                s.busy = false;
                if let Some(nb) = &mut s.notebook {
                    nb.output = match out {
                        Ok(output) if output.trim().is_empty() => {
                            "Finished without output. Use print() to inspect a value.".into()
                        }
                        Ok(output) => output,
                        Err(err) => format!("{err:#}"),
                    };
                }
                cx.notify();
            })
            .ok();
        })
        .detach()
    }

    pub(super) fn notebook_view(&self, e: &Exercise, height: f32, cx: &Cx) -> Div {
        let nb = self.notebook.as_ref().unwrap();
        let short = height < 620.;
        col().gap(px(nav::gap())).p(px(nav::inset(nav::work_width()))).flex_none().min_w_0()
            .child(row().justify_between().flex_wrap()
                .child(title("Python lab", if short { ty::ROW_TITLE } else { ty::SECTION }))
                .child(link(cx,"Back to task",Act::Notebook)))
            .child(txt(if short { "Course notebook · Each run starts fresh without tests or XP." } else {
                "Test an idea or reproduce a result. This file stays with the course. Runs start fresh, use no assignment tests and earn no XP."
            },ty::CONTROL,colors().soft))
            .child(if look().modern(){
                card().overflow_hidden().child(row().gap(px(space::XS)).p(px(space::SM))
                    .child(icon("file-code",mark::SMALL,colors().soft)).child(cap("notebook.py"))).child(rule())
                    .child(surfaces::editor(&nb.editor,nav::editor_height()))
            }else{surfaces::editor(&nb.editor,nav::editor_height())})
            .child(row().flex_wrap().gap(px(space::SM))
                .child(button(cx,if self.busy {"Running…"}else{"Run experiment"},"play",Act::Run(false),true))
                .when(e.kind=="py",|v|v.child(button(cx,if e.files.is_empty() {"Append my code"} else if nav::work_width() < 500. {"Append all files"} else {"Append code and files"},"book-open",Act::AppendDraft,false))))
            .child(rule())
            .child(cap("OUTPUT"))
            .child(if nb.output.is_empty(){txt("Try print(sum([4, 7, 10]) / 3) to calculate a mean.",ty::CONTROL,colors().soft)}else{mono(nb.output.clone())})
    }
}
