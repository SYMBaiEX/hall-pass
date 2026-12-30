use super::reader::example;
pub(super) use super::reader::{block, rich};
use super::{navigation_tokens as nav, *};
use base64::{Engine, engine::general_purpose::STANDARD};
#[path = "lesson_feedback.rs"]
mod feedback;
#[path = "lesson_recording.rs"]
mod recording;
use feedback::{Feedback, Receipt};
#[cfg(test)]
use feedback::{
    comparison_line, first_mismatch, recovery_advice, result_status, split_error_output,
};

const STUDY_BAR_CLEARANCE: f32 = 52.0;
const COMPACT_PROMPT_HEIGHT: f32 = 26.0;
const COMPACT_PROMPT_HEIGHT_LARGE: f32 = 32.0;

// On a phone the report gets its own tab. Returning to the main file
// keeps the last result available without pushing the editor off screen.
pub(super) fn separate_results(e: &Exercise, stacked_ios: bool) -> Option<usize> {
    (stacked_ios && e.code()).then_some(e.files.len() + 2)
}

fn practice_label(e: &Exercise, compact: bool) -> &'static str {
    if e.task.contains("Use **Run**") {
        "Run"
    } else if e.code() {
        if compact { "Run" } else { "Run code" }
    } else if compact {
        "Check"
    } else {
        "Check answer"
    }
}

fn submit_label(compact: bool) -> &'static str {
    if compact { "Submit" } else { "Submit practice" }
}

fn exercise_prompt(e: &Exercise, large: bool) -> Div {
    material::surface(
        row()
            .items_start()
            .w_full()
            .min_w_0()
            .gap(px(space::SM))
            .p(px(space::SM))
            .child(icon("target", mark::MEDIUM, colors().accent))
            .child(rich(&e.task, large).flex_1().min_w_0()),
        Level::Panel,
    )
    .rounded(px(look().corner(radius::CONTROL)))
}

fn compact_exercise_prompt(
    e: &Exercise,
    large: bool,
    expanded: bool,
    toggle: Stateful<Div>,
) -> Div {
    row()
        .items_start()
        .w_full()
        .min_w_0()
        .gap(px(space::XS))
        .child(icon("target", mark::SMALL, colors().accent))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .when(!expanded, |v| {
                    v.max_h(px(if large {
                        COMPACT_PROMPT_HEIGHT_LARGE
                    } else {
                        COMPACT_PROMPT_HEIGHT
                    }))
                    .overflow_hidden()
                })
                .child(rich(&e.task, large).when(!expanded, |v| v.line_clamp(1).text_ellipsis())),
        )
        .child(
            toggle
                .aria_expanded(expanded)
                .flex_none()
                .flex()
                .items_center()
                .gap(px(space::XXS))
                .rounded(px(look().corner(radius::CHIP)))
                .bg(material::fill(Level::Well))
                .px(px(space::XS))
                .py(px(space::XXS))
                .hover(|v| v.bg(material::fill(Level::Selected)))
                .child(
                    txt(
                        if expanded { "Less" } else { "More" },
                        ty::CONTROL,
                        colors().soft,
                    )
                    .font_weight(FontWeight::SEMIBOLD),
                )
                .child(icon(
                    if expanded {
                        "chevron-up"
                    } else {
                        "chevron-down"
                    },
                    mark::SMALL,
                    colors().soft,
                )),
        )
}

impl Hall {
    fn flip_primer(&mut self, default_open: bool, w: &mut Window, cx: &mut Cx) {
        if self.primer_open.is_none() && default_open != look().primers {
            self.primer_open = Some(default_open);
        }
        self.act(Act::Primer, w, cx);
    }

    fn disclosure_toggle(&self, default_open: bool, label: &'static str, cx: &Cx) -> Stateful<Div> {
        interactive(("action", next_id()), label).on_click(cx.listener(move |s, _, w, cx| {
            s.flip_primer(default_open, w, cx);
        }))
    }

    fn compact_task_prompt(&self, e: &Exercise, cx: &Cx) -> Div {
        // A desktop window can scroll the full prompt. Keep it legible and
        // independent of the reader's First principles disclosure.
        if cfg!(target_os = "macos") {
            return rich(&e.task, self.p.large);
        }
        let expanded = self.primer_open.unwrap_or(false);
        compact_exercise_prompt(
            e,
            self.p.large,
            expanded,
            self.disclosure_toggle(
                false,
                if expanded {
                    "Collapse exercise prompt"
                } else {
                    "Expand exercise prompt"
                },
                cx,
            ),
        )
    }

    pub(super) fn receipt_step(&self) -> achievements::QuestStep {
        let day = today();
        let journey = achievements::Journey::from_profile(&self.p, day);
        learning::quest_plan(&self.lib, &self.p, day, &journey).suggestion
    }

    pub(super) fn receipt_guidance(&self, step: &achievements::QuestStep, cx: &Cx) -> Div {
        journey::guidance(
            self.chat.name(look().crew.selected),
            step,
            |key| self.quest_target(key),
            cx,
        )
    }

    pub(super) fn lesson_reader(
        &self,
        id: &str,
        m: &Module,
        c: &Course,
        l: &Lesson,
        reading_only: bool,
        cx: &Cx,
    ) -> Div {
        let e = &l.exercise;
        let narrow = nav::stacked();
        let short = nav::work_height() < 450.;
        let read_width = if reading_only {
            viewport().inner()
        } else {
            nav::read_width()
        };
        let compact = read_width < 510.;
        let tight = compact && short;
        let title_size = if tight {
            ty::ROW_TITLE
        } else if compact {
            ty::CARD_TITLE
        } else {
            nav::heading_size()
        };
        let bookmarked = self.p.bookmarks.contains(id);
        let mut left = col()
            .flex_none()
            .min_w_0()
            .p(px(nav::inset(read_width)))
            .gap(px(if tight { space::SM } else { nav::gap() }));
        // Skip expensive rich text, formulas and media for a hidden reader.
        // Writing and notebooks can still switch panes in a compact window.
        if !cfg!(target_os = "macos")
            || reading_only
            || !narrow
            || e.portfolio()
            || self.notebook.is_some()
        {
            left = lesson_tools::Tools {
                name: &l.title,
                title_size,
                compact,
                project: c.project.then(|| course_label(m, c)),
                bookmarked,
                notes: &self.notes,
                show_notes: self.show_notes,
                lab: self.notebook.is_some(),
                listen: None,
                lab_available: cfg!(any(
                    target_os = "macos",
                    target_os = "ios",
                    windows,
                    target_os = "linux"
                )),
                error: None,
            }
            .render(left, cx);
            if !l.primer.is_empty() {
                let default_open = look().primers && !(short && narrow);
                let expanded = self.primer_open.unwrap_or(default_open);
                let toggle = if short && narrow {
                    self.disclosure_toggle(default_open, "First principles", cx)
                } else {
                    key_tap(cx, "First principles", Act::Primer)
                };
                left = left.child(
                    col()
                        .gap(px(if compact { space::XS } else { space::SM }))
                        .when(cfg!(target_os = "macos"), |v| {
                            v.border_1()
                                .border_color(rgb(colors().edge))
                                .rounded(px(radius::CONTROL))
                        })
                        .when(!cfg!(target_os = "macos"), |v| {
                            v.border_l_2().border_color(rgb(colors().lilac))
                        })
                        .bg(rgb(colors().panel))
                        .px(px(space::SM))
                        .py(px(if compact { space::XS } else { space::SM }))
                        .child(
                            toggle
                                .aria_expanded(expanded)
                                .flex()
                                .items_center()
                                .gap(px(space::XS))
                                .child(icon("book-open", mark::MEDIUM, colors().lilac))
                                .child(
                                    txt("First principles", ty::BODY, colors().lilac)
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .flex_1(),
                                )
                                .child(icon(
                                    if expanded {
                                        "chevron-up"
                                    } else {
                                        "chevron-down"
                                    },
                                    mark::MEDIUM,
                                    colors().soft,
                                )),
                        )
                        .when(expanded, |v| v.child(rich(&l.primer, self.p.large))),
                );
            }
            let task_first = short && narrow && !e.portfolio();
            if !reading_only && e.portfolio() {
                left = self.task(left, e, cx).child(rule());
            } else if !reading_only && task_first {
                left = self.task(left, e, cx);
            }
            #[cfg(target_os = "macos")]
            let prose = if reading_only || narrow {
                reader::guided_body(&l.body, self.p.large)
            } else {
                reader::lesson_body(&l.body, self.p.large)
            };
            #[cfg(not(target_os = "macos"))]
            let prose = reader::lesson_body(&l.body, self.p.large);
            left = left.child(prose);
            let has_media = l.assets.iter().any(|id| {
                m.assets
                    .iter()
                    .any(|a| &a.id == id && matches!(a.kind.as_str(), "mp4" | "wav"))
            });
            if !reading_only && !has_media && !l.example.is_empty() {
                left = left.child(example(&l.example, self.p.large))
            }
            for a in l
                .assets
                .iter()
                .filter_map(|id| m.assets.iter().find(|a| a.id == *id))
            {
                let mut item = col().gap(px(space::XS));
                match a.kind.as_str() {
                    "mp4" | "wav" => {
                        item = recording::controls(
                            cx,
                            a.kind == "mp4",
                            Act::SaveAsset(a.id.clone(), true),
                            Some(Act::SaveAsset(a.id.clone(), false)),
                            if cfg!(target_os = "ios") {
                                "Play here or save a copy to Files."
                            } else {
                                "Opens in your local media player."
                            },
                        );
                    }
                    "png" => {
                        #[cfg(target_os = "macos")]
                        let source = self.reader_session.illustration(a);
                        #[cfg(not(target_os = "macos"))]
                        let source = STANDARD
                            .decode(&a.data)
                            .ok()
                            .map(|b| Arc::new(Image::from_bytes(ImageFormat::Png, b)));
                        if let Some(source) = source {
                            item = item.child(
                                img(source)
                                    .w_full()
                                    .max_h(px(layout::FIGURE_MAX))
                                    .object_fit(ObjectFit::Contain),
                            )
                        }
                    }
                    "diagram" => item = item.child(block(&a.data)),
                    _ => item = item.child(rich(&a.data, self.p.large)),
                }
                left = left.child(item.child(txt(a.caption.clone(), ty::CONTROL, colors().soft)))
            }
            if !reading_only && has_media && !l.example.is_empty() {
                left = left.child(example(&l.example, self.p.large));
            }
            if !reading_only && !e.portfolio() && !task_first {
                left = self.task(left, e, cx);
            }
            if !reading_only && narrow && self.notebook.is_none() {
                left = left.child(row().child(key_button(
                    cx,
                    if e.portfolio() {
                        "Open writing studio"
                    } else {
                        "Open exercise"
                    },
                    "arrow-right",
                    Act::ShowTask(true),
                    true,
                )));
            }
            if !l.sources.is_empty() {
                left = left.child(rule()).child(cap("SOURCES"));
            }
            for src in &l.sources {
                let name = url::Url::parse(&src.url)
                    .ok()
                    .and_then(|u| u.host_str().map(str::to_owned))
                    .unwrap_or_default();
                let label = format!("{name}   ·   Checked {}   {}", src.checked, src.revision);
                left = left.child(
                    key_tap(cx, label.clone(), Act::Link(src.url.clone()))
                        .flex()
                        .items_center()
                        .gap(px(space::XS))
                        .min_w_0()
                        .hover(|link| link.bg(rgb(colors().hover)))
                        .child(txt(label, ty::CONTROL, colors().soft).flex_1().min_w_0())
                        .child(icon("chevron-right", mark::SMALL, colors().soft)),
                )
            }
        }
        left
    }

    pub fn study(&self, id: &str, height: f32, cx: &Cx) -> Div {
        let Some((m, c, h, l)) = self.lib.lookup(id) else {
            return div();
        };
        let e = &l.exercise;
        #[cfg(target_os = "macos")]
        if matches!(
            self.lesson_stage,
            mac::Stage::Overview | mac::Stage::Example
        ) {
            return self.guided_page(m, c, h, l, None, cx);
        }
        #[cfg(target_os = "macos")]
        let reading_only = self.lesson_stage == mac::Stage::Read;
        #[cfg(not(target_os = "macos"))]
        let reading_only = false;
        let narrow = nav::stacked();
        let short = nav::work_height() < 450.;
        let reading = if self.p.large {
            ty::READING_LARGE
        } else {
            ty::READING
        };
        #[cfg(target_os = "macos")]
        let deferred = self.panels.split_reader.get();
        #[cfg(not(target_os = "macos"))]
        let deferred = false;
        let left = if deferred {
            div()
        } else {
            self.lesson_reader(id, m, c, l, reading_only, cx)
        };
        #[cfg(target_os = "macos")]
        if reading_only {
            return self.guided_page(m, c, h, l, Some(left), cx);
        }
        let (nav, next) = self.lesson_toolbar(m, c, h, l, cx);
        if self.notebook.is_some() {
            return self.lesson_panes(id, nav, left, self.notebook_view(e, height, cx));
        }
        if e.portfolio() {
            return self.writing_studio(m, l, nav, next, left, cx);
        }
        let save_failed = self.read_error || self.save_error;
        let earned = self.p.done(m, l);
        let inline_result =
            narrow && e.kind == "answer" && self.confirm.is_empty() && self.report.is_some();
        let results = self.on_results_tab(e);
        let stacked_ios = cfg!(target_os = "ios") && narrow;
        let report = self
            .report
            .as_ref()
            .filter(|_| separate_results(e, stacked_ios).is_none() || results);
        let code_status = self.report.as_ref().map(|(report, sent, _)| {
            super::exercise::CodeStatus::from_check(report.pass, *sent && !save_failed)
        });
        // In-place feedback must never move another answer under a second tap.
        let previewing_choice = e.kind == "pick" && report.is_some_and(|(_, sent, _)| !sent);
        let feedback_first =
            narrow && report.is_some() && !results && !inline_result && !previewing_choice;
        let inline_first_answer = cfg!(target_os = "macos")
            && e.kind == "answer"
            && self.report.is_none()
            && self.confirm.is_empty();
        let dock_controls = narrow
            && (short || (stacked_ios && report.is_some() && !previewing_choice))
            && !inline_first_answer
            && !viewport().editing_landscape();
        let compact_workspace = narrow && short;
        let mut header = if compact_workspace {
            row().items_center().gap(px(space::XS))
        } else {
            row().justify_between().flex_wrap().gap(px(space::XS))
        };
        header = header
            .child(
                title(
                    e.label().to_owned(),
                    if compact_workspace {
                        ty::SMALL_TITLE
                    } else if short {
                        ty::ROW_TITLE
                    } else {
                        ty::CARD_TITLE
                    },
                )
                .when(compact_workspace, |v| v.flex_1().min_w_0().truncate()),
            )
            .when(narrow && !e.code(), |row| {
                row.children(self.read_task_button(compact_workspace, cx))
            })
            .when(
                (short || narrow) && !feedback_first && !results && (!narrow || e.code()),
                |row| {
                    row.when_some(self.report.as_ref(), |row, (r, sent, _)| {
                        let (symbol, message, color) = match (r.pass, *sent && !save_failed) {
                            (true, true) => ("circle-check", "Recorded", colors().green),
                            (true, false) => (
                                "circle-check",
                                if cfg!(target_os = "macos") {
                                    "Correct"
                                } else {
                                    "Passed"
                                },
                                colors().green,
                            ),
                            _ => ("pencil", "Try again", colors().accent),
                        };
                        row.child(tag(symbol, message, color))
                    })
                },
            )
            .when(earned && !save_failed && self.report.is_none(), |row| {
                row.child(tag("circle-check", "Completed", colors().green))
            });
        let work_inset = nav::inset(nav::work_width());
        let mut right = col()
            .flex_none()
            .min_w_0()
            .gap(px(if compact_workspace {
                space::XXS
            } else {
                nav::gap()
            }))
            .px(px(work_inset))
            .py(px(if compact_workspace {
                space::XXS
            } else {
                work_inset
            }))
            .when(!viewport().editing_landscape(), |v| v.child(header))
            .when(!narrow, |v| v.child(exercise_prompt(e, self.p.large)))
            .when(
                narrow
                    && (!e.code() || (cfg!(target_os = "macos") && !results && !feedback_first))
                    && !inline_result,
                |v| {
                    if compact_workspace {
                        v.child(self.compact_task_prompt(e, cx))
                    } else {
                        v.child(rich(&e.task, self.p.large))
                    }
                },
            );
        let workspace = |height| {
            if e.code() {
                self.code(e, height, code_status, None, cx)
            } else {
                self.lab(e, report.map(|(r, _, _)| r.pass), cx)
            }
        };
        if !results && !inline_result && !feedback_first {
            right = right.child(workspace(nav::editor_height()));
        }
        let controls = || self.exercise_controls(e, self.p.done(m, l), cx);
        // In a short window Results brings the same comparison above the fold.
        // No second assessment is triggered, and the draft stays in its editor.
        if !results && !inline_result && !feedback_first && !dock_controls {
            right = right.child(controls());
        }
        let mut solution = col().gap(px(space::SM));
        if self.show_solution {
            let answer = match e.kind.as_str() {
                "order" => col().gap(px(space::XS)).children(
                    e.solution
                        .split('~')
                        .enumerate()
                        .map(|(i, item)| txt(format!("{}.  {item}", i + 1), reading, colors().ink)),
                ),
                "pick" => txt(e.solution.clone(), reading, colors().ink),
                _ => block(&e.solution),
            };
            solution = solution
                .child(cap("ONE SOLUTION"))
                .child(answer)
                .child(rich(&e.feedback, self.p.large))
        }
        let mut dock_notice = None;
        if let Some((r, submitted, xp)) = report {
            let input = if e.code() {
                self.editor.read(cx).value().to_string()
            } else {
                self.entry.read(cx).value().to_string()
            };
            let recorded = r.pass && *submitted && !save_failed;
            // Follow the toolbar's actual route, including a custom practice queue.
            // A final step that returns to a plan or path has no next lesson.
            let suggestion = (recorded && self.show_next_step).then(|| self.receipt_step());
            let onward = match &next.1 {
                Act::Go(Page::Study(id)) if recorded => self
                    .lib
                    .lookup(id)
                    .map(|(_, _, _, step)| (id.as_str(), step.title.as_str())),
                _ => None,
            };
            let feedback = Feedback {
                report: r,
                path_id: &m.id,
                lesson_id: &l.id,
                revision: lesson_twist::native_revision(&m.id, &l.id, e),
                insight: &self.insight,
                exercise: e,
                completed: recorded.then_some(feedback::Completion {
                    title: &l.title,
                    next: onward,
                    suggestion: suggestion.as_ref().and_then(|step| step.id.as_deref()),
                }),
                input: &input,
                receipt: if !submitted {
                    Receipt::Check
                } else if save_failed {
                    Receipt::Unsaved
                } else {
                    Receipt::saved(
                        *xp,
                        c.project,
                        *xp > 0
                            && c.chapters
                                .iter()
                                .flat_map(|chapter| &chapter.lessons)
                                .all(|step| self.p.done(m, step)),
                        *xp > 0 && h.lessons.iter().all(|step| self.p.done(m, step)),
                    )
                },
                hint: self.show_hint,
                large: self.p.large,
            };
            let mut info = feedback.panel(
                cx,
                recorded.then(|| key_button(cx, next.0, "arrow-right", next.1.clone(), true)),
                recorded.then(|| self.p.daily_stars(today())),
                Act::EditAnswer,
                Act::Hint,
            );
            if let Some(reward) = &self.celebration {
                info = info.children(reward.receipt());
            }
            if let Some(step) = &suggestion {
                info = info.child(self.receipt_guidance(step, cx));
            }
            info = feedback.details(info);
            if recorded && self.p.credentials.contains_key(&m.id) {
                info = info.child(link(cx, "View certificate", Act::Go(Page::Certificates)))
            }
            right = right.child(if results {
                self.code(
                    e,
                    nav::editor_height(),
                    code_status,
                    Some(info.when(look().modern(), |v| v.border_0().bg(rgba(0)))),
                    cx,
                )
            } else {
                info
            })
        } else if results {
            right = right.child(self.code(e, nav::editor_height(), code_status, None, cx));
        } else if !self.show_solution {
            let practice = practice_label(e, false);
            let message = if cfg!(target_os = "macos") {
                if e.kind == "pick" {
                    "Choose an answer for feedback. Submit records your attempt; a correct submission completes the lesson.".to_owned()
                } else {
                    format!(
                        "{practice} gives feedback without recording an attempt. Submit records your attempt; a correct submission completes the lesson."
                    )
                }
            } else {
                format!(
                    "{practice} gives feedback. Submit records your attempt as self-reported practice."
                )
            };
            let notice = txt(message, ty::CONTROL, colors().soft);
            // Keep both lines above the buttons when the keyboard shortens the editor.
            if stacked_ios && dock_controls && e.code() {
                dock_notice = Some(notice);
            } else {
                right = right.child(rule()).child(notice);
                if cfg!(target_os = "macos") && narrow && !e.code() && !e.hint.trim().is_empty() {
                    right = right.child(
                        row().child(
                            key_button(
                                cx,
                                if self.show_hint {
                                    "Hide hint"
                                } else {
                                    "Get a hint"
                                },
                                "lightbulb",
                                Act::Hint,
                                false,
                            )
                            .aria_expanded(self.show_hint),
                        ),
                    );
                    if self.show_hint {
                        right = right.child(rich(&e.hint, self.p.large));
                    }
                }
            }
        }
        if feedback_first {
            if !dock_controls {
                right = right.child(controls());
            }
            right = right.child(workspace(nav::editor_height()));
        }
        right = right
            .when(inline_result, |v| v.child(self.lab(e, None, cx)))
            .when(inline_result && compact_workspace, |v| {
                v.child(self.compact_task_prompt(e, cx))
            })
            .when(inline_result && !compact_workspace, |v| {
                v.child(rich(&e.task, self.p.large))
            })
            .when(self.show_solution, |v| v.child(solution));
        if (results || inline_result) && !dock_controls {
            right = right.child(controls());
        }
        if narrow && e.code() {
            if cfg!(target_os = "macos") && !results && !feedback_first {
                right = right.child(row().child(key_button(
                    cx,
                    if self.show_hint {
                        "Hide hint"
                    } else {
                        "Get a hint"
                    },
                    "lightbulb",
                    Act::Hint,
                    false,
                )));
                if self.show_hint {
                    right = right.child(rich(&e.hint, self.p.large));
                }
            } else {
                right = self.task(right, e, cx);
            }
        }
        if dock_controls {
            right = right.pb(px(STUDY_BAR_CLEARANCE));
        }
        let dock = dock_controls.then(|| match dock_notice {
            Some(notice) => col().gap(px(space::XXS)).child(notice).child(controls()),
            None => controls(),
        });
        self.lesson_panes_with_dock(id, nav, left, right, dock)
    }

    fn exercise_controls(&self, e: &Exercise, earned: bool, cx: &Cx) -> Div {
        let compact = nav::work_width() < 520.;
        if self.confirm == self.p.active {
            let target = if e.code() {
                "Restore starter?"
            } else {
                "Reset answer?"
            };
            let cancel = key_button(
                cx,
                if compact {
                    "Cancel"
                } else {
                    "Cancel · keep draft"
                },
                "x",
                Act::Dismiss,
                true,
            )
            .track_focus(&self.reset_focus);
            let confirm = key_button(cx, "Reset", "rotate-ccw", Act::Reset, false)
                .bg(material::fill(Level::Well))
                .shadow(vec![]);
            return col().child(
                row()
                    .flex_wrap()
                    .id("reset-confirmation")
                    .role(Role::Group)
                    .aria_label("Reset confirmation")
                    .capture_key_down(cx.listener(|s, e: &KeyDownEvent, w, cx| {
                        if e.keystroke.key == "escape" {
                            cx.stop_propagation();
                            w.prevent_default();
                            s.act(Act::Dismiss, w, cx);
                        }
                    }))
                    .gap(px(space::SM))
                    .p(px(space::SM))
                    .rounded(px(look().corner(radius::CONTROL)))
                    .border_1()
                    .border_color(rgb(colors().red))
                    .bg(material::fill(Level::Well))
                    .child(txt(target, ty::CONTROL, colors().ink))
                    .child(
                        row()
                            .flex_wrap()
                            .gap(px(space::XS))
                            .child(cancel)
                            .child(confirm),
                    ),
            );
        }

        let practice = if self.busy && !self.submitting {
            if e.code() {
                "Running…"
            } else {
                "Checking…"
            }
        } else {
            practice_label(e, compact)
        };
        let submit = if self.busy && self.submitting {
            "Submitting…"
        } else {
            submit_label(compact)
        };
        let ready_to_submit = self
            .report
            .as_ref()
            .is_some_and(|(r, submitted, _)| r.pass && !submitted);
        let practice_key = if cfg!(target_os = "macos") {
            "Meta+Enter"
        } else {
            "Control+Enter"
        };
        let submit_key = if cfg!(target_os = "macos") {
            "Meta+Shift+Enter"
        } else {
            "Control+Shift+Enter"
        };
        let submit_button = key_button(
            cx,
            submit,
            if compact { "" } else { "check" },
            Act::Run(true),
            ready_to_submit,
        )
        .aria_keyshortcuts(submit_key)
        .aria_description(if cfg!(target_os = "macos") {
            "Records this attempt. A first correct submission completes the lesson and earns XP."
        } else {
            "Records self-reported practice. A first pass awards XP."
        });
        #[cfg(all(feature = "visual-tests", not(target_family = "wasm")))]
        let submit_button = if e.kind == "pick" {
            smoke::companion::probe(submit_button, "Quick submit")
        } else {
            submit_button
        };
        row()
            .gap(px(space::XS))
            .flex_wrap()
            .when(e.kind != "pick" || self.report.is_none(), |v| {
                v.child(
                    key_button(
                        cx,
                        practice,
                        if compact {
                            ""
                        } else if e.code() {
                            "play"
                        } else {
                            "text-search"
                        },
                        Act::Run(false),
                        self.report.is_none(),
                    )
                    .aria_keyshortcuts(practice_key)
                    .aria_description(if cfg!(target_os = "macos") {
                        "Checks the answer without recording an attempt or earning XP."
                    } else {
                        "Practice only. Does not record history or XP."
                    }),
                )
            })
            .child(submit_button)
            .child(
                key_button(
                    cx,
                    "Reset",
                    if compact { "" } else { "rotate-ccw" },
                    Act::Reset,
                    false,
                )
                .aria_description("Ask for confirmation before replacing a changed draft.")
                .bg(material::fill(Level::Well))
                .shadow(vec![]),
            )
            .when(earned, |v| {
                v.child(
                    key_button(
                        cx,
                        if self.show_solution && compact {
                            "Hide"
                        } else if self.show_solution {
                            "Hide solution"
                        } else {
                            "Solution"
                        },
                        if compact { "" } else { "eye" },
                        Act::Solution,
                        false,
                    )
                    .bg(material::fill(if self.show_solution {
                        Level::Selected
                    } else {
                        Level::Well
                    }))
                    .shadow(vec![])
                    .aria_expanded(self.show_solution),
                )
            })
    }

    pub(super) fn lesson_panes(&self, id: &str, nav: Div, left: Div, right: Div) -> Div {
        self.lesson_panes_with_dock(id, nav, left, right, None)
    }

    fn lesson_panes_with_dock(
        &self,
        id: &str,
        nav: Div,
        left: Div,
        right: Div,
        dock: Option<Div>,
    ) -> Div {
        let mut work_key = format!("{id}-{}-{}", self.tab, self.notebook.is_some());
        // Start each new result at its status and recovery/next action, even
        // when the learner submitted from the bottom of a previous result.
        if cfg!(target_os = "ios")
            && nav::stacked()
            && self.report.is_some()
            && self.lib.lookup(id).is_some_and(|(_, _, _, lesson)| {
                !lesson.exercise.code() || self.on_results_tab(&lesson.exercise)
            })
        {
            work_key.push_str(&format!("-check-{}", self.epoch));
        }
        let panes = lesson_panes::Panes {
            lesson_key: id,
            work_key,
            show_task: self.show_task
                || (cfg!(target_os = "macos")
                    && self.notebook.is_none()
                    && self
                        .lib
                        .lookup(id)
                        .is_some_and(|(_, _, _, l)| !l.exercise.portfolio())),
            reviewing: !self.review.is_empty() && self.notebook.is_none(),
        };
        #[cfg(target_os = "macos")]
        if self.panels.split_reader.get() {
            return panes.with_reader(nav, self.panels.reader(), right, dock);
        }
        panes.render(nav, left, right, dock)
    }
    fn read_task_button(&self, compact: bool, cx: &Cx) -> Option<Div> {
        narration::Narration::available()
            .then(|| lesson_tools::listen(compact, self.reading.is_some(), self.speech_error, cx))
    }
    fn task(&self, left: Div, e: &Exercise, cx: &Cx) -> Div {
        let compact = nav::read_width() < 510.;
        let tight = compact && nav::work_height() < 450.;
        let hint = key_button(
            cx,
            if self.show_hint {
                "Hide hint"
            } else {
                "Get a hint"
            },
            "lightbulb",
            Act::Hint,
            false,
        );
        let mut content = vec![
            title(
                "Your task",
                if tight {
                    ty::SMALL_TITLE
                } else {
                    ty::CARD_TITLE
                },
            )
            .text_color(rgb(colors().accent)),
            rich(&e.task, self.p.large),
        ];
        if compact {
            content.push(
                row()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .children(self.read_task_button(tight, cx))
                    .child(hint),
            );
        } else {
            if let Some(read) = self.read_task_button(false, cx) {
                content.push(read);
            }
            content.push(row().child(hint));
        }
        if self.show_hint {
            content.push(
                div()
                    .bg(material::fill(Level::Selected))
                    .border_l_2()
                    .border_color(rgb(colors().accent))
                    .px(px(look().space(space::MD)))
                    .py(px(space::SM))
                    .child(rich(&e.hint, self.p.large)),
            )
        }
        if tight {
            left.child(col().gap(px(space::XXS)).children(content))
        } else {
            left.child(rule()).children(content)
        }
    }

    pub fn save_asset(&mut self, id: &str, play: bool, cx: &mut Cx) {
        let Some((m, _, _, l)) = self.lib.lookup(&self.p.active) else {
            return;
        };
        let Some(a) = m.assets.iter().find(|a| {
            a.id == id && l.assets.contains(&a.id) && matches!(a.kind.as_str(), "mp4" | "wav")
        }) else {
            return;
        };
        let Ok(bytes) = STANDARD.decode(&a.data) else {
            return;
        };
        let ext = a.kind.clone();
        #[cfg(target_os = "ios")]
        {
            let action = if play {
                ios_files::Action::Play
            } else {
                ios_files::Action::Share
            };
            ios_files::export(cx, action, format!("{id}.{ext}"), move || Ok(bytes));
        }
        #[cfg(not(target_os = "ios"))]
        {
            if play {
                let path = home()
                    .join("Media")
                    .join(format!("{}.{ext}", digest(&bytes)));
                self.msg = atomic(&path, &bytes)
                    .and_then(|_| Ok(open::that_detached(&path)?))
                    .map(|_| format!("Opened {id} in the local player."))
                    .unwrap_or_else(|e| {
                        format!("Could not play {id}. Save a copy to choose another player. {e}")
                    });
                cx.notify();
                return;
            }
            let rx = cx.prompt_for_new_path(
                &dirs::download_dir().unwrap_or_else(home),
                Some(&format!("{id}.{ext}")),
            );
            cx.spawn(async move |this, cx| {
                if let Ok(Ok(Some(p))) = rx.await {
                    let r = if p.extension().is_some_and(|s| s == ext.as_str()) {
                        atomic(&p, &bytes)
                    } else {
                        Err(anyhow::anyhow!("Use the .{ext} file extension"))
                    };
                    this.update(cx, |v, cx| {
                        v.msg = r
                            .map(|_| format!("Saved to {}", p.display()))
                            .unwrap_or_else(|e| e.to_string());
                        cx.notify()
                    })
                    .ok();
                }
            })
            .detach()
        }
    }
}
#[cfg(test)]
mod tests {
    use super::{
        Receipt, comparison_line, first_mismatch, practice_label, recovery_advice, result_status,
        split_error_output, submit_label,
    };
    use hall_pass::Exercise;

    fn exercise(kind: &str, solution: &str) -> Exercise {
        Exercise {
            id: "exercise".into(),
            kind: kind.into(),
            task: "task".into(),
            solution: solution.into(),
            hint: "hint".into(),
            feedback: "feedback".into(),
            xp: 1,
            options: vec![],
            min_words: 0,
            max_words: 0,
            starter: String::new(),
            files: Default::default(),
            tests: String::new(),
            expected: String::new(),
            compare_oracle: false,
        }
    }

    #[test]
    fn phone_code_checks_open_results_after_all_reference_files() {
        let mut code = exercise("py", "");
        assert_eq!(super::separate_results(&code, true), Some(2));
        code.files.insert("data".into(), "x = 1".into());
        assert_eq!(super::separate_results(&code, true), Some(3));
        assert_eq!(super::separate_results(&code, false), None);
        assert_eq!(super::separate_results(&exercise("answer", ""), true), None);
    }

    #[test]
    fn recovery_status_distinguishes_private_checks_from_recorded_practice() {
        let (visual, spoken) = result_status(false, Receipt::Check);
        assert_eq!(visual, "Try again");
        assert!(spoken.contains("Nothing was submitted"));

        let (visual, _) = result_status(false, Receipt::saved(0, false, false, false));
        assert!(visual.contains("Attempt recorded"));

        let (visual, spoken) = result_status(true, Receipt::Check);
        assert!(visual.contains("Correct"));
        assert!(spoken.contains("Submit to record"));

        for (project, course, chapter, expected) in [
            (false, false, false, "Lesson"),
            (false, false, true, "Chapter"),
            (false, true, true, "Course"),
            (true, true, true, "Project"),
        ] {
            let (visual, spoken) =
                result_status(true, Receipt::saved(12, project, course, chapter));
            assert_eq!(visual, format!("{expected} complete · +12 XP"));
            assert!(spoken.contains("12 XP awarded"));
            assert!(spoken.contains("Self-reported practice"));
        }
        let (visual, _) = result_status(true, Receipt::saved(0, false, true, true));
        assert_eq!(visual, "Review recorded");
        for passed in [true, false] {
            let (visual, spoken) = result_status(passed, Receipt::Unsaved);
            assert!(visual.contains("Couldn’t save"));
            assert!(!visual.contains("XP"));
            assert!(spoken.contains("could not be saved"));
        }
    }

    #[test]
    fn error_output_separates_the_diagnostic_from_expected_output() {
        let output = "Traceback\nRuntimeError: offline\n\nExpected\n[2, 4, 3]";
        assert_eq!(
            split_error_output(output),
            Some(("Traceback\nRuntimeError: offline", "[2, 4, 3]"))
        );
        assert_eq!(split_error_output("Expected\n[2, 4, 3]"), None);
        assert_eq!(split_error_output("\n\nExpected\n[2, 4, 3]"), None);
    }

    #[test]
    fn comparison_lines_keep_long_content_and_find_the_first_mismatch() {
        let long_expected = "expected output with much more than twenty characters";
        let long_actual = "actual output with much more than twenty characters";
        let expected = ["same", long_expected, "tail"];
        let actual = ["same", long_actual];
        assert_eq!(
            first_mismatch(&expected, &actual),
            Some((2, Some(long_expected), Some(long_actual)))
        );
        assert_eq!(comparison_line(Some(long_expected), true), long_expected);
        assert_eq!(comparison_line(None, true), "—");
        assert_eq!(comparison_line(Some(""), true), "(empty)");
        assert_eq!(comparison_line(Some(" padded "), true), "“ padded ”");
    }

    #[test]
    fn first_mismatch_reports_missing_lines() {
        let expected = ["one", "two", "three"];
        let actual = ["one", "two"];
        assert_eq!(
            first_mismatch(&expected, &actual),
            Some((3, Some("three"), None))
        );
        assert_eq!(first_mismatch(&actual, &actual), None);
    }

    #[test]
    fn recovery_controls_name_the_two_kinds_of_check() {
        assert_eq!(
            practice_label(&exercise("answer", "900"), false),
            "Check answer"
        );
        assert_eq!(practice_label(&exercise("py", ""), false), "Run code");
        assert_eq!(submit_label(false), "Submit practice");
        assert_eq!(practice_label(&exercise("answer", "900"), true), "Check");
        assert_eq!(practice_label(&exercise("py", ""), true), "Run");
        assert_eq!(submit_label(true), "Submit");
    }

    #[test]
    fn only_a_changed_checked_answer_counts_as_a_correction() {
        let e = exercise("answer", "900");
        let mut insight = super::lesson_twist::Insight::default();
        for (answer, expected) in [
            ("", false),
            ("900 L", false),
            ("900", false),
            ("740", false),
            ("900", true),
            ("900", false),
        ] {
            let report = hall_pass::grade::evaluate(&e, answer);
            insight.checked(&e, answer, &report);
            assert_eq!(insight.corrected(), expected, "{answer}");
        }
    }

    #[test]
    fn recovery_feedback_points_back_to_the_same_answer() {
        let numeric = exercise("answer", "900");
        let advice = recovery_advice(&numeric, "900 L");
        assert!(advice.contains("calculation looks right"));
        assert!(advice.contains("remove the unit"));

        let advice = recovery_advice(&exercise("pick", "yes"), "wrong choice");
        assert!(advice.contains("Choose another answer"));
        let mut tank = numeric;
        tank.id = "ge01-tank-change-checkpoint".into();
        assert!(recovery_advice(&tank, "740").contains("add 160 litres"));
        assert!(recovery_advice(&tank, "540").contains("Subtract"));
        assert!(recovery_advice(&tank, "900 L").contains("remove the unit"));

        let advice = recovery_advice(&exercise("py", ""), "print('draft')");
        assert!(advice.contains("edit the main file"));
        assert!(advice.contains("run the code again"));
    }
}
