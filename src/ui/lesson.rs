use super::reader::example;
pub(super) use super::reader::{block, rich};
use super::{navigation_tokens as nav, *};
use base64::{Engine, engine::general_purpose::STANDARD};

const STUDY_BAR_CLEARANCE: f32 = 52.0;
const COMPACT_PROMPT_HEIGHT: f32 = 26.0;
const COMPACT_PROMPT_HEIGHT_LARGE: f32 = 32.0;

fn practice_label(e: &Exercise, compact: bool) -> &'static str {
    if e.code() {
        if compact { "Run" } else { "Run code" }
    } else if compact {
        "Check"
    } else {
        "Check answer"
    }
}

fn submit_label(compact: bool) -> &'static str {
    if compact { "Submit" } else { "Submit for XP" }
}

fn result_status(pass: bool, submitted: bool, xp: u16) -> (String, String) {
    match (pass, submitted, xp) {
        (true, true, 0) => (
            "Practice recorded · No new XP".into(),
            "Self-reported practice. This pass was already recorded, so no new XP was awarded.".into(),
        ),
        (true, true, n) => (
            format!("Practice recorded   ·   +{n} XP"),
            format!("Self-reported practice. {n} XP awarded."),
        ),
        (true, false, _) => (
            "Practice check passed · Not submitted".into(),
            "Practice check passed. Nothing was submitted. Submit for XP when ready, or keep editing."
                .into(),
        ),
        (false, true, _) => (
            "Practice attempt · Needs revision".into(),
            "Practice attempt recorded. It needs revision. Show the hint or edit the answer.".into(),
        ),
        (false, false, _) => (
            "Practice check failed · Not submitted".into(),
            "Practice check failed. Nothing was submitted. Show the hint or edit the answer.".into(),
        ),
    }
}

fn recovery_advice(e: &Exercise, input: &str) -> String {
    if let Some(advice) = answer_format_advice(e, input) {
        return advice;
    }
    if e.code() {
        "Compare the first different line, edit the main file, then run the practice check again."
            .into()
    } else if input.trim().is_empty() {
        "Enter or choose an answer, then use the practice check. Nothing is submitted yet.".into()
    } else {
        "Edit the same answer and check it again. Open the hint if you want a next step.".into()
    }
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
        interactive(("action", next_id()), label)
            .on_click(cx.listener(move |s, _, w, cx| {
                s.flip_primer(default_open, w, cx);
            }))
            .on_key_down(cx.listener(move |s, e: &KeyDownEvent, w, cx| {
                let activation = matches!(e.keystroke.key.as_str(), "enter" | "space")
                    && e.keystroke.modifiers == Modifiers::default();
                if activation {
                    cx.stop_propagation();
                    w.prevent_default();
                    if activation_press(e.keystroke.key.as_str(), e.keystroke.modifiers, e.is_held)
                    {
                        s.flip_primer(default_open, w, cx);
                    }
                }
            }))
    }

    fn compact_task_prompt(&self, e: &Exercise, cx: &Cx) -> Div {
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

    pub(super) fn receipt_guidance(&self, cx: &Cx) -> Div {
        let day = today();
        let journey = achievements::Journey::from_profile(&self.p, day);
        let plan = learning::quest_plan(&self.lib, &self.p, day, &journey);
        journey::guidance(
            self.chat.name(look().crew.selected),
            &plan.suggestion,
            |key| self.quest_target(key),
            cx,
        )
    }

    pub fn study(&self, id: &str, height: f32, cx: &Cx) -> Div {
        let Some((m, c, h, l)) = self.lib.lookup(id) else {
            return div();
        };
        let e = &l.exercise;
        let (nav, next) = self.lesson_toolbar(m, c, h, l, cx);
        let narrow = nav::stacked();
        let short = nav::work_height() < 450.;
        let compact = nav::read_width() < 510.;
        let tight = compact && short;
        let reading = if self.p.large {
            ty::READING_LARGE
        } else {
            ty::READING
        };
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
            .p(px(nav::inset(nav::read_width())))
            .gap(px(if tight { space::SM } else { nav::gap() }));
        if compact {
            let mut aids = vec![
                (
                    if bookmarked { "Bookmarked" } else { "Bookmark" }.to_owned(),
                    bookmarked,
                    Act::Bookmark,
                ),
                ("My notes".to_owned(), self.show_notes, Act::Notes),
            ];
            if cfg!(target_os = "macos") {
                aids.push((
                    "Python lab".to_owned(),
                    self.notebook.is_some(),
                    Act::Notebook,
                ));
            }
            left = left.child(
                row()
                    .gap(px(space::XS))
                    .child(
                        title(l.title.clone(), title_size)
                            .flex_1()
                            .min_w_0()
                            .truncate(),
                    )
                    .child(action_menu(cx, "lesson-aids", "Lesson tools".into(), aids)),
            );
        } else {
            left = left.child(
                row()
                    .gap(px(space::XS))
                    .flex_wrap()
                    .when(c.project, |row| {
                        row.child(txt(course_label(m, c), ty::META, colors().accent))
                            .child(div().flex_1())
                    })
                    .child(key_chip(
                        cx,
                        if bookmarked { "Bookmarked" } else { "Bookmark" },
                        bookmarked,
                        Act::Bookmark,
                    ))
                    .child(key_chip(cx, "My notes", self.show_notes, Act::Notes))
                    .when(cfg!(target_os = "macos"), |v| {
                        v.child(key_chip(
                            cx,
                            "Python lab",
                            self.notebook.is_some(),
                            Act::Notebook,
                        ))
                    }),
            );
        }
        if self.show_notes {
            left = left
                .child(Textarea::new(&self.notes).h(px(layout::NOTES)))
                .child(txt(
                    "Private notes save on this device.",
                    ty::META,
                    colors().soft,
                ))
        }
        if !compact {
            left = left.child(title(l.title.clone(), title_size).min_w_0());
        }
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
                    .border_l_2()
                    .border_color(rgb(colors().lilac))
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
        if e.portfolio() {
            left = self.task(left, e, cx).child(rule());
        } else if task_first {
            left = self.task(left, e, cx);
        }
        left = left.child(rich(&l.body, self.p.large));
        let has_media = l.assets.iter().any(|id| {
            m.assets
                .iter()
                .any(|a| &a.id == id && matches!(a.kind.as_str(), "mp4" | "wav"))
        });
        if !has_media && !l.example.is_empty() {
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
                    let video = a.kind == "mp4";
                    item = item
                        .bg(rgb(colors().panel))
                        .border_1()
                        .border_color(rgb(colors().edge))
                        .rounded(px(look().corner(radius::CONTROL)))
                        .p(px(space::SM));
                    item = item
                        .child(
                            row()
                                .flex_wrap()
                                .gap(px(space::XS))
                                .child(key_button(
                                    cx,
                                    if video { "Play video" } else { "Play audio" },
                                    "play",
                                    Act::SaveAsset(a.id.clone(), true),
                                    true,
                                ))
                                .child(key_button(
                                    cx,
                                    "Save a copy…",
                                    "download",
                                    Act::SaveAsset(a.id.clone(), false),
                                    false,
                                )),
                        )
                        .child(txt(
                            "Opens in your local media player.",
                            ty::META,
                            colors().soft,
                        ))
                }
                "png" => {
                    if let Ok(b) = STANDARD.decode(&a.data) {
                        item = item.child(
                            img(Arc::new(Image::from_bytes(ImageFormat::Png, b)))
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
        if has_media && !l.example.is_empty() {
            left = left.child(example(&l.example, self.p.large));
        }
        if !e.portfolio() && !task_first {
            left = self.task(left, e, cx);
        }
        if narrow && self.notebook.is_none() {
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
        if self.notebook.is_some() {
            return self.lesson_panes(id, nav, left, self.notebook_view(e, height, cx));
        }
        if e.portfolio() {
            return self.writing_studio(m, l, nav, next, left, cx);
        }
        let earned = self.p.done(m, l);
        let inline_result =
            narrow && e.kind == "answer" && self.confirm.is_empty() && self.report.is_some();
        let results = self.on_results_tab(e);
        let code_status = self
            .report
            .as_ref()
            .map(|(report, sent, _)| super::exercise::CodeStatus::from_check(report.pass, *sent));
        let feedback_first = narrow && self.report.is_some() && !results && !inline_result;
        let dock_controls = narrow && short;
        let compact_workspace = dock_controls;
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
                        let (symbol, message, color) = match (r.pass, sent) {
                            (true, true) => ("circle-check", "Submitted", colors().green),
                            (true, false) => ("circle-check", "Passed", colors().green),
                            _ => ("circle-x", "Try again", colors().red),
                        };
                        row.child(tag(symbol, message, color))
                    })
                },
            )
            .child(tag(
                if earned { "circle-check" } else { "sparkles" },
                if earned {
                    "Completed".into()
                } else {
                    format!("{} XP", e.xp)
                },
                if earned {
                    colors().green
                } else {
                    colors().xp()
                },
            ));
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
            .child(header)
            .when(!narrow, |v| v.child(exercise_prompt(e, self.p.large)))
            .when(narrow && !e.code() && !inline_result, |v| {
                if compact_workspace {
                    v.child(self.compact_task_prompt(e, cx))
                } else {
                    v.child(rich(&e.task, self.p.large))
                }
            });
        let workspace = |height| {
            if e.code() {
                self.code(e, height, code_status, None, cx)
            } else {
                self.lab(e, cx)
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
        if let Some((r, submitted, xp)) = &self.report {
            let color = if r.pass { colors().green } else { colors().red };
            let (status, announcement) = result_status(r.pass, *submitted, *xp);
            let mut info = card()
                .when(look().modern(), |v| {
                    v.border_color(rgb(mix(colors().edge, color, 24)))
                })
                .gap(px(space::SM))
                .p(px(look().space(space::MD)))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::XS))
                        .justify_between()
                        .child(
                            tag(
                                if r.pass { "circle-check" } else { "circle-x" },
                                status,
                                color,
                            )
                            .id("exercise-result-status")
                            .role(Role::Status)
                            .aria_label(announcement),
                        )
                        .when(r.pass && *submitted, |v| {
                            v.child(key_button(cx, next.0, "arrow-right", next.1.clone(), false))
                        }),
                );
            if r.pass && *submitted {
                info = info.child(daily_stars(self.p.daily_stars(today())));
            }
            if !r.pass {
                let input = if e.code() {
                    self.editor.read(cx).value().to_string()
                } else {
                    self.entry.read(cx).value().to_string()
                };
                let recovery_compact = nav::work_width() < 520.;
                let mut actions = row()
                    .when(recovery_compact, |row| row.flex_wrap())
                    .gap(px(space::XS))
                    .child(key_button(
                        cx,
                        if recovery_compact {
                            "Edit"
                        } else {
                            "Edit answer"
                        },
                        if recovery_compact { "" } else { "pencil" },
                        Act::EditAnswer,
                        true,
                    ));
                if !e.hint.trim().is_empty() {
                    actions = actions.child(
                        key_button(
                            cx,
                            if self.show_hint {
                                if recovery_compact {
                                    "Hide"
                                } else {
                                    "Hide hint"
                                }
                            } else if recovery_compact {
                                "Hint"
                            } else {
                                "Show hint"
                            },
                            if recovery_compact { "" } else { "lightbulb" },
                            Act::Hint,
                            false,
                        )
                        .aria_expanded(self.show_hint),
                    );
                }
                let mismatch = r.comparison.as_ref().and_then(mismatch_focus);
                let mut recovery = col()
                    .id("failure-recovery")
                    .gap(px(space::SM))
                    .child(actions);
                if let Some(mismatch) = mismatch {
                    recovery = recovery.child(mismatch);
                }
                recovery =
                    recovery.child(txt(recovery_advice(e, &input), ty::CONTROL, colors().ink));
                if self.show_hint && !e.hint.trim().is_empty() {
                    recovery = recovery.child(
                        div()
                            .id("failure-hint")
                            .role(Role::Group)
                            .aria_label("Hint")
                            .bg(material::fill(Level::Selected))
                            .border_l_2()
                            .border_color(rgb(colors().accent))
                            .px(px(look().space(space::MD)))
                            .py(px(space::SM))
                            .child(rich(&e.hint, self.p.large)),
                    );
                }
                info = info.child(recovery);
            }
            if let Some(reward) = &self.celebration {
                info = info.children(reward.receipt());
            }
            if *submitted && r.pass && self.show_next_step {
                info = info.child(self.receipt_guidance(cx));
            }
            if let Some(diff) = &r.comparison {
                info = info.child(comparison(diff, *submitted));
            } else if !r.output.is_empty()
                && (r.pass
                    || e.kind != "answer"
                    || answer_format_advice(e, self.entry.read(cx).value().as_str()).is_none())
            {
                info = info.child(if e.code() && !r.pass {
                    diagnostic_output(&r.output)
                } else {
                    mono(r.output.clone())
                })
            }
            if r.pass {
                info = info.child(rich(&e.feedback, self.p.large))
            }
            if *submitted && r.pass && self.p.credentials.contains_key(&m.id) {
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
            right = right.child(rule()).child(txt(
                format!(
                    "{practice} lets you retry privately. Submit records self-reported practice. Your first pass earns XP."
                ),
                ty::CONTROL,
                colors().soft,
            ))
        }
        if feedback_first {
            if !dock_controls {
                right = right.child(controls());
            }
            right = right.child(workspace(nav::editor_height()));
        }
        right = right
            .when(inline_result, |v| v.child(self.lab(e, cx)))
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
            right = self.task(right, e, cx);
        }
        if dock_controls {
            right = right.pb(px(STUDY_BAR_CLEARANCE));
        }
        self.lesson_panes_with_dock(id, nav, left, right, dock_controls.then(|| controls()))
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
        row()
            .gap(px(space::XS))
            .flex_wrap()
            .child(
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
                    true,
                )
                .aria_keyshortcuts(practice_key)
                .aria_description("Practice only. Does not record history or XP."),
            )
            .child(
                key_button(
                    cx,
                    submit,
                    if compact { "" } else { "check" },
                    Act::Run(true),
                    false,
                )
                .aria_keyshortcuts(submit_key)
                .aria_description("Records self-reported practice. A first pass awards XP."),
            )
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
        let single = nav::stacked();
        let left_open = !single || !self.show_task;
        let right_open = !single || self.show_task;
        let reading = col()
            .min_w_0()
            .min_h_0()
            .when(!single, |v| {
                v.w(relative(look().share()))
                    .when(look().reverse, |v| v.border_l_1())
                    .when(!look().reverse, |v| v.border_r_1())
                    .border_color(rgb(colors().edge))
            })
            .when(single, |v| v.flex_1())
            .when(!left_open, |v| v.hidden())
            .child(
                col()
                    .flex_1()
                    .min_h_0()
                    .items_center()
                    .child(left.w_full().max_w(px(nav::READING_MAX)))
                    .overflow_y_scrollbar()
                    .id(SharedString::from(format!("lesson-{id}"))),
            );
        let scroll = col()
            .flex_1()
            .min_h_0()
            .items_center()
            .child(right.w_full().max_w(px(
                if !self.review.is_empty() && self.notebook.is_none() {
                    nav::DRAFT_MAX
                } else {
                    nav::LAB_MAX
                },
            )))
            .overflow_y_scrollbar()
            .id(SharedString::from(format!(
                "lab-{id}-{}-{}",
                self.tab,
                self.notebook.is_some()
            )));
        let work = col()
            .flex_1()
            .min_w_0()
            .min_h_0()
            .bg(rgba(colors().workspace_overlay))
            .when(!right_open, |v| v.hidden())
            .child(scroll)
            .when_some(dock, |v, dock| {
                v.child(
                    col()
                        .w_full()
                        .flex_none()
                        .border_t_1()
                        .border_color(rgb(colors().edge))
                        .bg(material::fill(Level::Panel))
                        .px(px(nav::inset(nav::work_width())))
                        .py(px(space::XS))
                        .child(dock),
                )
            });
        col().flex_1().min_h_0().min_w_0().child(nav).child(
            div()
                .flex()
                .flex_1()
                .min_h_0()
                .min_w_0()
                .when(look().reverse && !single, |v| v.flex_row_reverse())
                .child(reading)
                .child(work),
        )
    }
    fn read_task_button(&self, compact: bool, cx: &Cx) -> Option<Div> {
        narration::Narration::available().then(|| {
            let label = if self.reading.is_some() {
                if compact { "Stop" } else { "Stop reading" }
            } else if compact {
                "Listen"
            } else {
                "Read task aloud"
            };
            row()
                .flex_wrap()
                .gap(px(space::XS))
                .when(!compact, |v| {
                    v.child(button(cx, label, "audio-lines", Act::Narrate, false))
                })
                .when(compact, |v| {
                    v.child(
                        key_tap(cx, label, Act::Narrate)
                            .flex()
                            .items_center()
                            .gap(px(space::XXS))
                            .rounded(px(look().corner(radius::CHIP)))
                            .px(px(space::XS))
                            .py(px(space::XXS))
                            .hover(|v| v.bg(rgb(colors().hover)))
                            .child(icon("audio-lines", mark::SMALL, colors().soft))
                            .child(
                                txt(label, ty::CONTROL, colors().soft)
                                    .font_weight(FontWeight::SEMIBOLD),
                            ),
                    )
                })
                .when(self.speech_error, |v| {
                    v.child(txt(
                        "Couldn’t start the local voice. Check system speech settings.",
                        ty::CONTROL,
                        colors().soft,
                    ))
                })
        })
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
fn split_error_output(output: &str) -> Option<(&str, &str)> {
    output
        .split_once("\n\nExpected\n")
        .filter(|(error, _)| !error.trim().is_empty())
}

fn diagnostic_output(output: &str) -> Div {
    let Some((error, expected)) = split_error_output(output) else {
        return mono(output.to_owned());
    };
    let expected = if expected.is_empty() {
        "(no expected output)".into()
    } else {
        expected.to_owned()
    };
    let tight = nav::work_width() < 520.;
    let horizontal = if tight { space::XS } else { space::SM };
    let section = if tight { space::XXS } else { space::XS };
    let body = if tight { space::XS } else { space::SM };
    col()
        .min_w_0()
        .overflow_hidden()
        .rounded(px(look().corner(radius::CONTROL)))
        .border_1()
        .border_color(rgb(mix(colors().edge, colors().red, 28)))
        .bg(material::fill(Level::Well))
        .child(
            row()
                .gap(px(space::XS))
                .px(px(horizontal))
                .py(px(section))
                .border_b_1()
                .border_color(rgb(colors().edge))
                .child(icon("circle-x", mark::SMALL, colors().red))
                .child(
                    txt("Error details", ty::META, colors().red).font_weight(FontWeight::SEMIBOLD),
                ),
        )
        .child(
            mono(error.trim_end().to_owned())
                .min_w_0()
                .px(px(horizontal))
                .py(px(body)),
        )
        .child(
            row()
                .px(px(horizontal))
                .py(px(section))
                .border_t_1()
                .border_color(rgb(colors().edge))
                .child(cap("EXPECTED OUTPUT")),
        )
        .child(
            mono(expected)
                .min_w_0()
                .px(px(horizontal))
                .pb(px(body))
                .pt(px(section)),
        )
}

fn comparison_line(line: Option<&str>, mismatched: bool) -> String {
    match line {
        None => "—".to_owned(),
        Some("") => "(empty)".to_owned(),
        Some(value) if mismatched && value.trim() != value => format!("“{value}”"),
        Some(value) => value.to_owned(),
    }
}

fn first_mismatch<'a>(
    expected: &[&'a str],
    actual: &[&'a str],
) -> Option<(usize, Option<&'a str>, Option<&'a str>)> {
    (0..expected.len().max(actual.len())).find_map(|i| {
        let expected = expected.get(i).copied();
        let actual = actual.get(i).copied();
        (expected != actual).then_some((i + 1, expected, actual))
    })
}

fn mono_scroll(value: String, color: u32) -> Div {
    div().min_w_0().child(
        div()
            .w_full()
            .min_w_0()
            .overflow_x_scrollbar()
            .child(mono(value).text_color(rgb(color)).min_w_0()),
    )
}

fn mono_pair(label: &'static str, value: String, color: u32) -> Div {
    col()
        .gap(px(space::XXS))
        .min_w_0()
        .child(cap(label))
        .child(mono_scroll(value, color).w_full())
}

fn mono_inline_pair(label: &'static str, value: String, color: u32) -> Div {
    row()
        .items_center()
        .gap(px(space::XS))
        .min_w_0()
        .child(cap(label))
        .child(mono_scroll(value, color).flex_1().min_w_0())
}

fn mismatch_focus(diff: &Comparison) -> Option<Stateful<Div>> {
    let expected = diff.expected.split('\n').collect::<Vec<_>>();
    let actual = diff.actual.split('\n').collect::<Vec<_>>();
    let (line, expected, actual) = first_mismatch(&expected, &actual)?;
    let compact = nav::work_width() < 520.;
    Some(
        col()
            .id("first-mismatch")
            .role(Role::Group)
            .aria_label(format!("First difference on line {line}"))
            .gap(px(space::XS))
            .overflow_hidden()
            .rounded(px(look().corner(radius::CONTROL)))
            .border_1()
            .border_color(rgb(mix(colors().edge, colors().red, 32)))
            .bg(rgb(colors().signal(false)))
            .p(px(if compact { space::XS } else { space::SM }))
            .child(
                row()
                    .gap(px(space::XS))
                    .child(icon("circle-x", mark::SMALL, colors().red))
                    .child(
                        txt(
                            format!("First difference · line {line}"),
                            ty::CONTROL,
                            colors().red,
                        )
                        .font_weight(FontWeight::SEMIBOLD),
                    ),
            )
            .when(compact, |v| {
                v.child(mono_inline_pair(
                    "EXPECTED",
                    comparison_line(expected, true),
                    colors().ink,
                ))
                .child(mono_inline_pair(
                    "ACTUAL",
                    comparison_line(actual, true),
                    colors().red,
                ))
            })
            .when(!compact, |v| {
                v.child(mono_pair(
                    "EXPECTED",
                    comparison_line(expected, true),
                    colors().ink,
                ))
                .child(mono_pair(
                    "ACTUAL",
                    comparison_line(actual, true),
                    colors().red,
                ))
            }),
    )
}

fn comparison(diff: &Comparison, submitted: bool) -> Div {
    let expected = diff.expected.split('\n').collect::<Vec<_>>();
    let actual = diff.actual.split('\n').collect::<Vec<_>>();
    let total = expected.len().max(actual.len());
    let matched = expected.iter().zip(&actual).filter(|(x, y)| x == y).count();
    let action = if submitted {
        "Submission"
    } else {
        "Practice check"
    };
    let unit = if total == 1 { "line" } else { "lines" };
    let summary = txt(
        format!("{action}   ·   {matched} of {total} {unit} matched"),
        ty::META,
        colors().soft,
    );
    if total > 50 {
        return col()
            .gap(px(space::XS))
            .child(summary)
            .child(rule())
            .child(cap("EXPECTED"))
            .child(mono(diff.expected.clone()))
            .child(cap("ACTUAL"))
            .child(mono(if diff.actual.is_empty() {
                "(no output)".to_owned()
            } else {
                diff.actual.clone()
            }));
    }
    if nav::work_width() < 520. {
        let mut lines = col().gap(px(space::XS)).child(summary);
        for i in 0..total {
            let (a, b) = (expected.get(i).copied(), actual.get(i).copied());
            let ok = a == b;
            let color = if ok { colors().green } else { colors().red };
            let state = if ok {
                "Matched"
            } else if a.is_none() || b.is_none() {
                "Missing"
            } else {
                "Different"
            };
            lines = lines.child(
                col()
                    .w_full()
                    .gap(px(space::XS))
                    .overflow_hidden()
                    .rounded(px(look().corner(radius::CHIP)))
                    .border_1()
                    .border_color(rgb(if ok {
                        colors().edge
                    } else {
                        mix(colors().edge, colors().red, 32)
                    }))
                    .bg(rgb(colors().signal(ok)))
                    .p(px(space::XS))
                    .child(
                        row()
                            .gap(px(space::XS))
                            .child(icon(if ok { "check" } else { "x" }, mark::MEDIUM, color))
                            .child(
                                txt(format!("Line {}", i + 1), ty::META, color)
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .flex_1(),
                            )
                            .child(txt(state, ty::META, color)),
                    )
                    .child(mono_pair("EXPECTED", comparison_line(a, !ok), colors().ink))
                    .child(mono_pair("ACTUAL", comparison_line(b, !ok), color)),
            );
        }
        return lines;
    }
    let mut table = col().gap(px(space::XS)).child(summary).child(rule()).child(
        row()
            .gap(px(space::SM))
            .child(div().w(px(mark::MEDIUM as f32)))
            .child(cap("EXPECTED").flex_1())
            .child(cap("ACTUAL").flex_1()),
    );
    for i in 0..total {
        let (a, b) = (expected.get(i).copied(), actual.get(i).copied());
        let ok = a == b;
        let color = if ok { colors().green } else { colors().red };
        table = table.child(
            row()
                .gap(px(space::SM))
                .when(look().modern(), |v| {
                    v.rounded(px(look().corner(radius::CHIP)))
                        .bg(rgb(colors().signal(ok)))
                        .p(px(space::XS))
                })
                .child(icon(if ok { "check" } else { "x" }, mark::MEDIUM, color))
                .child(
                    mono_scroll(comparison_line(a, !ok), colors().ink)
                        .flex_1()
                        .min_w_0(),
                )
                .child(
                    mono_scroll(comparison_line(b, !ok), color)
                        .flex_1()
                        .min_w_0(),
                ),
        )
    }
    table
}

#[cfg(test)]
mod tests {
    use super::{
        comparison_line, first_mismatch, practice_label, recovery_advice, result_status,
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
    fn recovery_status_distinguishes_private_checks_from_recorded_practice() {
        let (visual, spoken) = result_status(false, false, 0);
        assert!(visual.contains("Practice check failed"));
        assert!(visual.contains("Not submitted"));
        assert!(spoken.contains("Nothing was submitted"));
        assert!(spoken.contains("Show the hint or edit the answer"));

        let (visual, spoken) = result_status(false, true, 0);
        assert!(visual.contains("Practice attempt"));
        assert!(!visual.contains("Practice check"));
        assert!(spoken.contains("needs revision"));

        let (visual, spoken) = result_status(true, false, 0);
        assert!(visual.contains("Practice check passed"));
        assert!(visual.contains("Not submitted"));
        assert!(spoken.contains("Submit for XP"));

        let (visual, spoken) = result_status(true, true, 12);
        assert!(visual.contains("Practice recorded"));
        assert!(visual.contains("+12 XP"));
        assert!(spoken.contains("12 XP awarded"));
        assert!(spoken.contains("Self-reported practice"));

        let (visual, spoken) = result_status(true, true, 0);
        assert!(visual.contains("Practice recorded"));
        assert!(visual.contains("No new XP"));
        assert!(spoken.contains("Self-reported practice"));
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
        assert_eq!(submit_label(false), "Submit for XP");
        assert_eq!(practice_label(&exercise("answer", "900"), true), "Check");
        assert_eq!(practice_label(&exercise("py", ""), true), "Run");
        assert_eq!(submit_label(true), "Submit");
    }

    #[test]
    fn recovery_feedback_points_back_to_the_same_answer() {
        let numeric = exercise("answer", "900");
        let advice = recovery_advice(&numeric, "900 L");
        assert!(advice.contains("calculation looks right"));
        assert!(advice.contains("remove the unit"));

        let advice = recovery_advice(&exercise("pick", "yes"), "wrong choice");
        assert!(advice.contains("Edit the same answer"));
        assert!(advice.contains("Open the hint"));

        let advice = recovery_advice(&exercise("py", ""), "print('draft')");
        assert!(advice.contains("edit the main file"));
        assert!(advice.contains("practice check"));
    }
}
