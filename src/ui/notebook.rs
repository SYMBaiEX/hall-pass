//! A private Python scratchpad per course or project. It has no assessment
//! input or expected output and cannot call the submission path.
use super::{navigation_tokens as nav, *};

pub(super) struct Notebook {
    pub(super) editor: Entity<EditorState>,
    pub(super) output: String,
    pub(super) output_error: bool,
}

#[cfg(not(target_family = "wasm"))]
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
        self.notebook
            .as_ref()
            .unwrap()
            .render(e, height, self.busy, Act::Run(false), cx)
    }
}

impl Notebook {
    pub(super) fn append(&self, e: &Exercise, draft: &str, w: &mut Window, cx: &mut Cx) {
        let prior = self.editor.read(cx).value();
        let own = e
            .files
            .values()
            .map(String::as_str)
            .chain(std::iter::once(draft))
            .collect::<Vec<_>>()
            .join("\n");
        let next = if prior.is_empty() {
            own
        } else {
            format!("{prior}\n\n{own}")
        };
        self.editor
            .update(cx, |editor, cx| editor.replace_all(next, w, cx));
    }
    pub(super) fn render(&self, e: &Exercise, height: f32, busy: bool, run: Act, cx: &Cx) -> Div {
        let nb = self;
        let short = height < 620.;
        let compact = nav::work_width() < 520.;
        let tight = compact && short;
        let modern = look().modern();
        let run_label = if busy {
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
            let control = key_button(cx, run_label, "play", run.clone(), true)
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
            let append = button(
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
            )
            .bg(material::fill(Level::Well))
            .shadow(vec![]);
            controls = controls.child(if tight {
                append.h(px(31.)).px(px(space::SM))
            } else {
                append
            });
        }
        let editor_lines = nb.editor.read(cx).value().lines().count().max(1);
        let output_active = busy || nb.output_error || !nb.output.is_empty();
        let output_height = output_panel_height(&nb.output, output_active, compact, height);
        let show_output = tight
            || (modern && short)
            || !nb.output.is_empty()
            || nb.output_error
            || busy
            || !short;
        let feedback_height = if show_output { output_height } else { 0. };
        let editor_height = editor_height_for(
            editor_lines,
            height,
            feedback_height,
            short,
            modern,
            tight,
            compact,
        );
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
                            busy,
                            compact,
                            output_height,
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
                    busy,
                    compact,
                    output_height,
                    false,
                ))
            })
    }
}

const NOTEBOOK_FRAME_HEIGHT: f32 = 304.;

fn wrapped_line_count(text: &str, columns: usize) -> usize {
    text.lines()
        .map(|line| {
            let len = line.chars().count().max(1);
            len.div_ceil(columns)
        })
        .sum::<usize>()
        .max(1)
}

fn output_line_height(compact: bool) -> f32 {
    if compact { 17. } else { 19. }
}

fn output_chrome(compact: bool) -> f32 {
    if compact { 42. } else { 52. }
}

fn output_panel_height(output: &str, active: bool, compact: bool, viewport_height: f32) -> f32 {
    let minimum = if active {
        if compact { 110. } else { 147. }
    } else if compact {
        76.
    } else {
        109.
    };
    let maximum = if compact { 212. } else { 280. };
    let viewport_maximum = (viewport_height * 0.38).clamp(minimum, maximum);
    let columns = if compact { 44 } else { 64 };
    let lines = wrapped_line_count(output, columns);
    let content_height = output_chrome(compact) + lines as f32 * output_line_height(compact);
    content_height.clamp(minimum, viewport_maximum)
}

fn lines_that_fit(height: f32, line_height: f32, inset: f32, minimum: usize) -> usize {
    if height <= inset {
        return minimum;
    }
    (((height - inset) / line_height).floor() as usize).max(minimum)
}

fn editor_height_for(
    content_lines: usize,
    viewport_height: f32,
    feedback_height: f32,
    short: bool,
    modern: bool,
    tight: bool,
    compact: bool,
) -> f32 {
    let (line_height, inset, minimum_lines) = if compact {
        (20., 20., 3)
    } else {
        (22., 26., 4)
    };
    let existing_cap = if tight {
        (nav::editor_height() - 10.).max(72.)
    } else {
        nav::editor_height()
    };
    let cap_lines = lines_that_fit(existing_cap, line_height, inset, minimum_lines);
    let wanted_lines = content_lines.clamp(minimum_lines, cap_lines);
    let viewport_cap = if modern && short {
        (viewport_height - NOTEBOOK_FRAME_HEIGHT - feedback_height)
            .max(inset + minimum_lines as f32 * line_height)
    } else {
        existing_cap
    };
    let fit_lines = lines_that_fit(viewport_cap, line_height, inset, minimum_lines);
    let visible_lines = wanted_lines.min(fit_lines).max(minimum_lines);
    inset + visible_lines as f32 * line_height
}

fn output_panel(
    output: &str,
    error: bool,
    busy: bool,
    compact: bool,
    panel_height: f32,
    docked: bool,
) -> Div {
    let running = busy && output.is_empty();
    let body_height = (panel_height - output_chrome(compact)).max(output_line_height(compact));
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
        if running {
            row().items_center().gap(px(space::XS)).child(txt(
                "Python is evaluating notebook.py.",
                ty::CONTROL,
                colors().soft,
            ))
        } else {
            let prompt = if cfg!(target_os = "ios") {
                if compact {
                    "Tap Run"
                } else {
                    "Tap Run experiment"
                }
            } else {
                match (cfg!(target_os = "macos"), compact) {
                    (true, true) => "⌘ Enter",
                    (true, false) => "Press ⌘ Enter",
                    (false, true) => "Ctrl+Enter",
                    (false, false) => "Press Ctrl+Enter",
                }
            };
            let badge = || {
                row()
                    .size(px(24.))
                    .rounded_full()
                    .justify_center()
                    .border_1()
                    .border_color(rgb(colors().edge))
                    .bg(material::fill(Level::Panel))
                    .child(icon("play", mark::SMALL, colors().accent))
            };
            if compact {
                row()
                    .items_center()
                    .gap(px(space::XS))
                    .child(badge())
                    .child(txt(prompt, ty::CONTROL, colors().ink).font_weight(FontWeight::MEDIUM))
                    .child(txt(
                        "· runs fresh · no tests or XP",
                        ty::CONTROL,
                        colors().soft,
                    ))
            } else {
                col()
                    .items_center()
                    .gap(px(space::TINY))
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::XS))
                            .child(badge())
                            .child(
                                txt(prompt, ty::CONTROL, colors().ink)
                                    .font_weight(FontWeight::MEDIUM),
                            ),
                    )
                    .child(txt(
                        "Runs fresh · output appears here · no tests or XP",
                        ty::META,
                        colors().soft,
                    ))
            }
        }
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
                .child(cap("OUTPUT").flex_1().min_w_0())
                .when(error && !output.is_empty(), |v| {
                    v.child(icon("circle-x", mark::SMALL, colors().red))
                })
                .child(txt(status, ty::META, status_color).font_weight(FontWeight::MEDIUM)),
        )
        .child(
            col()
                .w_full()
                .min_w_0()
                .h(px(body_height))
                .overflow_y_scrollbar()
                .when(output.is_empty(), |v| v.justify_center().items_center())
                .child(body),
        );
    if docked {
        panel.border_t_1()
    } else {
        panel.border_1().rounded(px(look().corner(radius::CONTROL)))
    }
}
