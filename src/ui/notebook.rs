//! A private Python scratchpad per course or project. It has no assessment
//! input or expected output and cannot call the submission path.
use super::{navigation_tokens as nav, *};

pub(super) struct Notebook {
    pub(super) editor: Entity<EditorState>,
    pub(super) output: String,
    pub(super) output_error: bool,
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
                .placeholder("# Try: print(sum([4, 7, 10]) / 3)")
                .default_value(text)
        });
        self.notebook_subscription =
            Some(cx.subscribe(&editor, move |s, field, ev: &InputEvent, cx| {
                if matches!(ev, InputEvent::Change) {
                    let Some(nb) = &mut s.notebook else { return };
                    nb.output.clear();
                    nb.output_error = false;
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
            output_error: false,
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
            nb.output_error = false;
            return;
        }
        self.busy = true;
        nb.output.clear();
        nb.output_error = false;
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
                    let (output, error) = match out {
                        Ok(output) if output.trim().is_empty() => (
                            "Finished without output. Use print() to inspect a value.".into(),
                            false,
                        ),
                        Ok(output) => (output, false),
                        Err(err) => (format!("{err:#}"), true),
                    };
                    nb.output = output;
                    nb.output_error = error;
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
        let compact = nav::work_width() < 520.;
        let tight = compact && short;
        let modern = look().modern();
        let run_label = if self.busy {
            "Running…"
        } else if compact {
            "Run"
        } else {
            "Run experiment"
        };
        let run_key = if cfg!(target_os = "macos") {
            "Meta+Enter"
        } else {
            "Control+Enter"
        };
        let run_button = |cx: &Cx| {
            let control = key_button(cx, run_label, "play", Act::Run(false), true)
                .aria_keyshortcuts(run_key)
                .aria_description("Run the notebook experiment without tests or XP.");
            if tight {
                control.h(px(31.)).px(px(space::SM))
            } else {
                control
            }
        };
        let mut controls = row().flex_wrap().gap(px(space::SM));
        if !modern {
            controls = controls.child(run_button(cx));
        }
        if e.kind == "py" {
            controls = controls.child(button(
                cx,
                if e.files.is_empty() {
                    "Append my code"
                } else if nav::work_width() < 500. {
                    "Append all files"
                } else {
                    "Append code and files"
                },
                "book-open",
                Act::AppendDraft,
                false,
            ));
        }
        let editor_height = if tight {
            (nav::editor_height() - 10.).max(72.)
        } else if modern && short {
            nav::editor_height().min((height - 384.).max(96.))
        } else {
            nav::editor_height()
        };
        let show_output =
            tight || (modern && short) || !nb.output.is_empty() || self.busy || !short;
        col()
            .gap(px(nav::gap()))
            .p(px(nav::inset(nav::work_width())))
            .flex_none()
            .min_w_0()
            .child(
                row()
                    .justify_between()
                    .flex_wrap()
                    .child(title(
                        "Python lab",
                        if tight {
                            ty::SMALL_TITLE
                        } else if short {
                            ty::ROW_TITLE
                        } else {
                            ty::SECTION
                        },
                    ))
                    .child(link(cx, "Back to task", Act::Notebook)),
            )
            .when(!tight, |v| {
                v.child(txt(
                    if short {
                        "Course notebook · Each run starts fresh without tests or XP."
                    } else {
                        "Test an idea or reproduce a result. This file stays with the course. Runs start fresh, use no assignment tests and earn no XP."
                    },
                    ty::CONTROL,
                    colors().soft,
                ))
            })
            .child(if modern {
                card()
                    .overflow_hidden()
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::SM))
                            .px(px(space::SM))
                            .py(px(if tight { space::TINY } else { space::XXS }))
                            .child(icon("file-code", mark::SMALL, colors().soft))
                            .child(cap("notebook.py").flex_1().min_w_0())
                            .child(run_button(cx)),
                    )
                    .child(rule())
                    .child(surfaces::editor(&nb.editor, editor_height))
                    .when(show_output, |v| {
                        v.child(output_panel(
                            &nb.output,
                            nb.output_error,
                            self.busy,
                            compact,
                            true,
                        ))
                    })
            } else {
                surfaces::editor(&nb.editor, editor_height)
            })
            .when(!modern || e.kind == "py", |v| v.child(controls))
            .when(show_output && !modern, |v| {
                v.child(output_panel(
                    &nb.output,
                    nb.output_error,
                    self.busy,
                    compact,
                    false,
                ))
            })
    }
}

fn output_panel(output: &str, error: bool, busy: bool, compact: bool, docked: bool) -> Div {
    let running = busy && output.is_empty();
    let (status, status_color) = if running {
        ("Running…", colors().soft)
    } else if output.is_empty() {
        ("No run yet", colors().soft)
    } else if error {
        ("Error", colors().red)
    } else {
        ("Latest run", colors().soft)
    };
    let body = if output.is_empty() {
        txt(
            if running {
                "Python is evaluating notebook.py."
            } else if compact {
                "Runs start fresh — no tests or XP."
            } else {
                "Run the notebook to see output here."
            },
            ty::CONTROL,
            colors().soft,
        )
    } else {
        mono(output.to_owned()).min_w_0().w_full()
    };
    let edge = if error && !output.is_empty() {
        mix(colors().edge, colors().red, 32)
    } else {
        colors().edge
    };
    let panel = col()
        .w_full()
        .min_w_0()
        .gap(px(space::XS))
        .bg(material::fill(Level::Well))
        .border_color(rgb(edge))
        .px(px(look().space(space::SM)))
        .py(px(look().space(if compact {
            space::XS
        } else {
            space::SM
        })))
        .child(
            row()
                .items_center()
                .gap(px(if compact { space::SM } else { space::XS }))
                .child(cap("OUTPUT").when(!compact, |v| v.flex_1().min_w_0()))
                .when(error && !output.is_empty(), |v| {
                    v.child(icon("circle-x", mark::SMALL, colors().red))
                })
                .child(txt(status, ty::META, status_color).font_weight(FontWeight::MEDIUM)),
        )
        .child(body);
    if docked {
        panel.border_t_1()
    } else {
        panel.border_1().rounded(px(look().corner(radius::CONTROL)))
    }
}
