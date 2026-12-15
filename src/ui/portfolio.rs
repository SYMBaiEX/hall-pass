//! Local writing workspace. Structure is checked by the grader and content by the learner.
use super::{lesson::rich, navigation_tokens as nav, *};

impl Hall {
    pub(super) fn check_portfolio(&mut self, submit: bool, cx: &mut Cx) {
        let Some((_, _, _, l)) = self.lib.lookup(&self.p.active) else {
            return;
        };
        let input = self.writing.read(cx).value();
        let (report, ready) = review_writing(
            &l.exercise,
            &input,
            submit.then_some(self.review.as_slice()),
        );
        self.show_solution = false;
        self.celebration = None;
        self.confirm.clear();
        // Missing structure sends focus back to the draft. An incomplete review stays
        // on the rubric and never counts as an attempt, even via the keyboard shortcut.
        self.tab = usize::from(ready);
        let record = submit && report.pass;
        self.finish_check(report, record, &input, cx);
    }

    pub(super) fn writing_studio(
        &self,
        m: &Module,
        l: &Lesson,
        nav: Div,
        next: (&'static str, Act),
        brief: Div,
        cx: &Cx,
    ) -> Div {
        let e = &l.exercise;
        let short = nav::work_height() < 490.;
        let draft = self.writing.read(cx).value();
        let submitted = self
            .report
            .as_ref()
            .and_then(|(r, sent, xp)| (r.pass && *sent).then_some(*xp));
        let preview = self.tab == 1 && !draft.is_empty();
        let (panel, left) = if self.show_solution {
            (
                "model",
                col()
                    .flex_none()
                    .min_w_0()
                    .p(px(nav::inset(nav::read_width())))
                    .gap(px(nav::gap()))
                    .child(
                        row()
                            .justify_between()
                            .child(txt("Model response", ty::BODY, colors().accent))
                            .when(nav::stacked(), |v| {
                                v.child(chip(cx, "Back to studio", false, Act::Solution))
                            }),
                    )
                    .child(title(l.title.clone(), nav::heading_size()))
                    .child(rich(&e.solution, self.p.large))
                    .child(rule())
                    .child(title("What to notice", ty::CARD_TITLE))
                    .child(rich(&e.feedback, self.p.large)),
            )
        } else if preview {
            // Drafts are plain text. Never interpret a learner's text as Markdown or diagrams.
            (
                "preview",
                col()
                    .flex_none()
                    .min_w_0()
                    .p(px(nav::inset(nav::read_width())))
                    .gap(px(nav::gap()))
                    .child(cap(if submitted.is_some() {
                        "SUBMITTED RESPONSE"
                    } else {
                        "DRAFT PREVIEW"
                    }))
                    .when(draft.len() <= PORTFOLIO_MAX_BYTES, |preview| {
                        let (words, paragraphs) = portfolio_counts(&draft);
                        preview.child(txt(
                            format!("{words} words   ·   {paragraphs} qualifying paragraphs"),
                            ty::CONTROL,
                            colors().soft,
                        ))
                    })
                    .child(title(l.title.clone(), nav::heading_size()))
                    .child(
                        txt(
                            draft.clone(),
                            if self.p.large {
                                ty::READING_LARGE
                            } else {
                                ty::READING
                            },
                            colors().ink,
                        )
                        .line_height(relative(look().leading as f32 / 100.)),
                    )
                    .child(rule())
                    .child(cap("ASSIGNMENT"))
                    .child(rich(&e.task, self.p.large)),
            )
        } else {
            ("brief", brief)
        };
        let earned = self.p.done(m, l);
        let tight_draft = nav::work_height() < 296. && !preview && submitted.is_none();
        let mut right = col()
            .flex_1()
            .min_w_0()
            .min_h(px(if tight_draft {
                252.
            } else if short {
                296.
            } else {
                465.
            }))
            .px(px(nav::inset(nav::work_width())))
            .py(px(nav::gap()))
            .gap(px(if short { space::XXS } else { space::SM }))
            .when(!short, |v| {
                v.child(
                    row()
                        .flex_none()
                        .gap(px(space::SM))
                        .child(title("Writing studio", ty::SECTION))
                        .child(div().flex_1())
                        .child(tag(
                            if earned { "circle-check" } else { "sparkles" },
                            if earned {
                                "Completed".to_owned()
                            } else {
                                format!("{} XP", e.xp)
                            },
                            if earned {
                                colors().green
                            } else {
                                colors().accent
                            },
                        )),
                )
            })
            .child(
                row()
                    .flex_none()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(tag("notebook-pen", "Self-assessed", colors().lilac))
                    .when(short, |row| {
                        row.child(txt(
                            if earned {
                                "Completed".to_owned()
                            } else {
                                format!("{} XP", e.xp)
                            },
                            ty::META,
                            if earned {
                                colors().green
                            } else {
                                colors().accent
                            },
                        ))
                    })
                    .child(div().flex_1())
                    .child(chip(
                        cx,
                        if self.show_solution {
                            if preview {
                                "Show draft"
                            } else {
                                "Show assignment"
                            }
                        } else {
                            "Model response"
                        },
                        self.show_solution,
                        Act::Solution,
                    )),
            )
            .child(rule());
        if let Some(xp) = submitted {
            right = right.child(self.writing_receipt(e, xp, next, cx));
        } else if self.tab == 1 {
            right = right.child(self.rubric(e, cx));
        } else {
            right = right.child(self.draft_editor(e, &draft, cx));
        }
        self.lesson_panes(
            &format!("portfolio-{}-{panel}", self.p.active),
            nav,
            left,
            right,
        )
    }

    fn draft_editor(&self, e: &Exercise, draft: &str, cx: &Cx) -> Div {
        let large = if self.p.large {
            ty::READING_LARGE
        } else {
            ty::READING
        };
        let short = nav::work_height() < 490.;
        let mut page = col()
            .flex_1()
            .min_h_0()
            .gap(px(if short { space::XXS } else { space::SM }));
        if draft.len() > PORTFOLIO_MAX_BYTES {
            page = page.child(txt(
                format!("Draft exceeds the limit of {PORTFOLIO_MAX_BYTES} UTF-8 bytes. Shorten it before review."),
                ty::CONTROL, colors().red,
            ));
        } else {
            let (words, paragraphs) = portfolio_counts(draft);
            let (minimum, maximum) = e.word_bounds();
            let meter = |value: usize, target: usize, limit: Option<usize>, label: &str| {
                let high = limit.is_some_and(|n| value > n);
                let met = value >= target && !high;
                let range = limit.map_or_else(|| format!("{target}+"), |n| format!("{target}–{n}"));
                col()
                    .flex_1()
                    .gap(px(space::TINY))
                    .child(
                        row()
                            .flex_wrap()
                            .justify_between()
                            .child(txt(label.to_owned(), ty::CONTROL, colors().soft))
                            .child(
                                txt(
                                    format!("{value} / {range}"),
                                    ty::CONTROL,
                                    if high {
                                        colors().red
                                    } else if met {
                                        colors().green
                                    } else {
                                        colors().ink
                                    },
                                )
                                .font_weight(FontWeight::BOLD),
                            ),
                    )
                    .when(nav::work_height() >= 320., |v| {
                        v.child(bar(value, target, met))
                    })
            };
            page = page
                .when(!short, |v| v.child(cap("STRUCTURE CHECK").flex_none()))
                .child(
                    row()
                        .flex_none()
                        .gap(px(look().space(space::LG)))
                        .child(meter(words, minimum, maximum, "Words"))
                        .child(meter(
                            paragraphs,
                            PORTFOLIO_MIN_PARAGRAPHS,
                            None,
                            "Paragraphs",
                        )),
                );
        }
        if let Some((r, _, _)) = &self.report
            && draft.len() <= PORTFOLIO_MAX_BYTES
        {
            page = page.child(
                col()
                    .id("draft-format-feedback")
                    .max_h(px(if short {
                        layout::ACTION + space::XS
                    } else {
                        layout::NOTES
                    }))
                    .overflow_y_scroll()
                    .flex_none()
                    .child(txt(r.output.clone(), ty::CONTROL, colors().accent).flex_none()),
            );
        } else if draft.len() <= PORTFOLIO_MAX_BYTES {
            page = page.child(txt(
                if short {
                    format!("Separate paragraphs with blank lines. Each needs {PORTFOLIO_PARAGRAPH_WORDS}+ words and six different terms.")
                } else {
                    format!("Follow the length in your assignment. The app checks structure only. Leave blank lines between paragraphs of at least {PORTFOLIO_PARAGRAPH_WORDS} words and six different terms.")
                },
                ty::CONTROL, colors().soft,
            ).flex_none());
        }
        page = page
            .child(
                div()
                    .flex_1()
                    .min_h(px(if nav::work_height() < 296. {
                        58.
                    } else if short {
                        80.
                    } else {
                        layout::NOTES
                    }))
                    .child(
                        Textarea::new(&self.writing)
                            .aria_label("Portfolio draft. Separate paragraphs with blank lines.")
                            .accessibility_id("portfolio-draft")
                            .text_size(px(large as f32))
                            .line_height(relative(look().leading as f32 / 100.))
                            .bg(rgb(colors().code_surface))
                            .h(relative(1.)),
                    ),
            )
            .when(
                nav::work_height() >= 296. || self.read_error || self.save_error,
                |v| {
                    v.child(
                        txt(
                            if self.read_error || self.save_error {
                                "Saving paused. Copy your draft before leaving."
                            } else if draft.is_empty() {
                                "Drafts autosave on this device."
                            } else {
                                "Draft saved on this device."
                            },
                            ty::META,
                            if self.read_error || self.save_error {
                                colors().red
                            } else {
                                colors().soft
                            },
                        )
                        .flex_none(),
                    )
                },
            );
        if self.confirm == self.p.active {
            page.child(
                row()
                    .flex_none()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(txt("Clear your draft?", ty::CONTROL, colors().accent).flex_1())
                    .child(button(cx, "Cancel", "x", Act::Dismiss, false))
                    .child(button(cx, "Clear draft", "rotate-ccw", Act::Reset, false)),
            )
        } else {
            page.child(
                row()
                    .flex_none()
                    .flex_wrap()
                    .gap(px(space::XS))
                    .child(button(
                        cx,
                        "Check draft",
                        "text-search",
                        Act::Run(false),
                        true,
                    ))
                    .child(button(cx, "Rubric", "clipboard-list", Act::File(1), false))
                    .child(div().flex_1())
                    .child(button(cx, "Reset", "rotate-ccw", Act::Reset, false)),
            )
        }
    }

    fn rubric(&self, e: &Exercise, cx: &Cx) -> Div {
        let met = self.review.iter().filter(|v| **v == Some(true)).count();
        let total = e.options.len();
        let revise = self.review.contains(&Some(false));
        let mut list = col().gap(px(space::XS)).flex_none();
        for (index, criterion) in e.options.iter().enumerate() {
            let selected = self.review[index];
            let option = |yes: bool| {
                let label = if yes { "Met" } else { "Revise" };
                let chosen = selected == Some(yes);
                let color = if yes { colors().green } else { colors().accent };
                tap(
                    cx,
                    format!(
                        "{label} · {criterion}{}",
                        if chosen { " · selected" } else { "" }
                    ),
                    Act::Review(index, yes),
                )
                .flex()
                .items_center()
                .justify_center()
                .gap(px(space::TINY))
                .px(px(space::SM))
                .h(px(layout::ACTION))
                .rounded(px(look().corner(radius::CHIP)))
                .border_1()
                .bg(rgb(if chosen { colors().lift } else { colors().deep }))
                .border_color(rgb(if chosen { color } else { colors().edge }))
                .hover(|d| d.bg(rgb(colors().hover)).border_color(rgb(color)))
                .when(chosen, |d| d.child(icon("check", mark::SMALL, color)))
                .child(txt(
                    label,
                    ty::CONTROL,
                    if chosen { color } else { colors().soft },
                ))
            };
            list = list.child(
                card()
                    .p(px(space::SM))
                    .gap(px(space::XS))
                    .child(
                        row()
                            .gap(px(space::XS))
                            .child(cap(format!("{:02}", index + 1)))
                            .child(
                                txt(
                                    criterion.clone(),
                                    if self.p.large {
                                        ty::READING_LARGE
                                    } else {
                                        ty::BODY
                                    },
                                    colors().ink,
                                )
                                .min_w_0()
                                .flex_1(),
                            ),
                    )
                    .child(
                        row()
                            .justify_end()
                            .gap(px(space::XS))
                            .child(option(false))
                            .child(option(true)),
                    ),
            );
        }
        let guidance = match &self.report {
            Some((r, _, _)) if !r.pass => r.output.as_str(),
            Some((r, _, _)) if r.pass => {
                "Structure checked. Verify the assignment length and content yourself. Mark each criterion Met or Revise."
            }
            _ if revise => {
                "Edit the draft to address the criteria marked Revise. Editing resets all marks."
            }
            _ if met == total => {
                "Check the assignment length before you submit. All criteria are marked Met."
            }
            _ => {
                "You assess the content. Mark every criterion Met before submitting. Editing resets all marks."
            }
        };
        col()
            .min_h_0()
            .flex_1()
            .gap(px(if nav::work_height() < 490. {
                space::XXS
            } else {
                space::SM
            }))
            .child(
                row()
                    .justify_between()
                    .flex_none()
                    .child(title("Self-review", ty::CARD_TITLE))
                    .child(txt(
                        format!("{met} of {total} met"),
                        ty::CONTROL,
                        if met == total {
                            colors().green
                        } else {
                            colors().soft
                        },
                    )),
            )
            .child(
                col()
                    .id("rubric-guidance")
                    .overflow_y_scroll()
                    .max_h(px(if nav::work_height() < 490. {
                        64.
                    } else {
                        layout::NOTES
                    }))
                    .flex_none()
                    .child(
                        txt(
                            guidance,
                            ty::CONTROL,
                            if revise || self.report.as_ref().is_some_and(|r| !r.0.pass) {
                                colors().accent
                            } else {
                                colors().soft
                            },
                        )
                        .flex_none(),
                    ),
            )
            .child(
                col()
                    .id(SharedString::from(format!("rubric-{}", self.p.active)))
                    .min_h_0()
                    .flex_1()
                    .overflow_y_scroll()
                    .child(list),
            )
            .child(
                row()
                    .gap(px(space::XS))
                    .flex_none()
                    .child(button(cx, "Edit draft", "pencil", Act::File(0), false))
                    .child(div().flex_1())
                    .child(button(cx, "Submit", "check", Act::Run(true), met == total)),
            )
    }

    fn writing_receipt(&self, e: &Exercise, xp: u16, next: (&'static str, Act), cx: &Cx) -> Div {
        let body = col().flex_none().gap(px(space::SM))
            .child(tag("circle-check", if xp > 0 { format!("Self-assessed  ·  +{xp} XP") } else { "Self-assessed  ·  XP already earned".to_owned() }, colors().green))
            .child(title("Portfolio submitted", ty::SECTION))
            .children(self.celebration.iter().flat_map(|reward| reward.receipt()))
            .when(self.read_error || self.save_error, |body| {
                body.child(txt("Saving paused. Export your work before leaving.", ty::CONTROL, colors().red))
            })
            .child(txt(format!("You marked all {} criteria Met. Hall Pass checked the structure only.", e.options.len()), ty::BODY, colors().soft))
            .child(rule())
            .child(cap("REFLECTION"))
            .child(rich(&e.feedback, self.p.large))
            .child(rule())
            .child(txt("Your portfolio keeps the first and latest submissions. You can revise this piece at any time.", ty::CONTROL, colors().soft));
        col()
            .flex_1()
            .min_h_0()
            .gap(px(space::SM))
            .child(
                col()
                    .id("writing-receipt")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(body),
            )
            .child(
                row()
                    .flex_none()
                    .gap(px(space::XS))
                    .flex_wrap()
                    .child(button(cx, "Revise", "pencil", Act::File(0), false))
                    .child(button(
                        cx,
                        "Export portfolio",
                        "download",
                        Act::ExportPortfolio,
                        false,
                    ))
                    .child(div().flex_1())
                    .child(button(cx, next.0, "arrow-right", next.1, true)),
            )
    }
}
