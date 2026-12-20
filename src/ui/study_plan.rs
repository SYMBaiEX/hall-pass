//! Both hosts pass the installed stages and their actions. Keep ordering and
//! access checks in the study route, and all presentation decisions here.
use super::*;
use std::collections::BTreeSet;

pub(super) struct Stage<'a> {
    pub name: &'a str,
    pub checkpoint: &'a str,
    pub path: &'a str,
    pub lesson: &'a str,
    pub done: usize,
    pub total: usize,
    pub open: Option<Act>,
    pub warmup: Option<Div>,
}

pub(super) struct Plan<'a> {
    pub stages: Vec<Stage<'a>>,
    pub shortcut: (&'static str, Act),
    pub show_guide: bool,
    pub guide_sections: &'a BTreeSet<usize>,
    pub large: bool,
    pub toggle_guide: Act,
    pub toggle_section: fn(usize) -> Act,
}

impl Plan<'_> {
    pub(super) fn render(self, cx: &Cx) -> Div {
        let mac = cfg!(target_os = "macos");
        let narrow = viewport().inner() < if mac { 760. } else { 620. };
        let heading = title(
            if mac {
                "Study plan across subjects"
            } else {
                "Your study plan"
            },
            if narrow { ty::SECTION } else { ty::PAGE },
        );
        let shortcut = link(cx, self.shortcut.0, self.shortcut.1);
        let guide = button(
            cx,
            if self.show_guide {
                "Close guide"
            } else {
                "Study tips"
            },
            "book-open",
            self.toggle_guide.clone(),
            false,
        );
        let tip = txt(
            "Read a worked example, try a new case, then explain one mistake.",
            ty::CONTROL,
            colors().soft,
        );
        let (heading, actions) = if narrow {
            (
                heading,
                col()
                    .gap(px(space::XS))
                    .child(row().justify_between().child(guide).child(shortcut))
                    .when(!mac, |v| v.child(tip)),
            )
        } else {
            (
                dashboard::heading_actions(heading, row().child(shortcut), false),
                row()
                    .gap(px(space::SM))
                    .child(guide)
                    .when(!mac, |v| v.child(tip.flex_1().min_w_0())),
            )
        };
        let introduction = if mac {
            "Study across your installed subjects if you choose. Finish each stage to unlock the next."
        } else {
            "These stages follow your installed paths. Finish each lesson to unlock the next. You can also study a path on its own."
        };
        let mut page = col()
            .gap(px(look().space(if narrow { space::SM } else { space::MD })))
            .child(heading)
            .child(txt(introduction, ty::BODY, colors().ink).max_w(px(780.)))
            .child(actions);
        #[cfg(target_os = "macos")]
        {
            page = page.child(
                row()
                    .flex_wrap()
                    .gap(px(space::SM))
                    .child(txt(
                        "Prefer to stay with one subject?",
                        ty::CONTROL,
                        colors().soft,
                    ))
                    .child(link(cx, "Choose a path", Act::Go(Page::Paths))),
            );
        }
        if self.show_guide {
            for (i, &(heading, body)) in STUDY_TIPS.iter().enumerate() {
                let body = if mac {
                    match i {
                        0 => {
                            "Install a subject in **Explore**. The optional cross-subject plan groups related courses here. Removing a path keeps your work, and reinstalling brings it back."
                        }
                        5 => {
                            "Open **My paths** and choose a subject to study it on its own. You keep credit for finished lessons when you return to the plan."
                        }
                        _ => body,
                    }
                } else {
                    body
                };
                let open = self.guide_sections.contains(&i);
                page = page.child(
                    card()
                        .gap(px(space::SM))
                        .child(
                            tap(cx, heading, (self.toggle_section)(i))
                                .aria_expanded(open)
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(space::SM))
                                .p(px(look().space(space::MD)))
                                .hover(|v| v.bg(rgb(colors().hover)))
                                .child(title(heading, ty::SECTION).flex_1().min_w_0())
                                .child(icon(
                                    if open { "chevron-up" } else { "chevron-down" },
                                    mark::MEDIUM,
                                    colors().soft,
                                )),
                        )
                        .when(open, |v| {
                            v.child(
                                lesson::rich(body, self.large)
                                    .px(px(look().space(space::MD)))
                                    .pb(px(look().space(space::MD))),
                            )
                        }),
                );
            }
            page = page.child(row().child(link(cx, "Back to my stages", self.toggle_guide)));
        }
        let count = self.stages.len();
        let mut previous_stage: Option<&str> = None;
        for (i, stage) in self.stages.into_iter().enumerate() {
            let Stage {
                name,
                checkpoint,
                path,
                lesson,
                done,
                total,
                open,
                warmup,
            } = stage;
            let finished = done == total;
            let active = open.is_some() && !finished;
            let locked = open.is_none();
            let label = if locked {
                "Locked"
            } else if finished {
                if mac { "Review stage" } else { "Review" }
            } else if done > 0 {
                if mac { "Continue plan" } else { "Continue" }
            } else if mac {
                if i == 0 { "Start plan" } else { "Start stage" }
            } else {
                "Start"
            };
            let stage_label = if narrow {
                format!("STAGE {:02}  /  {} OF {} LESSONS", i + 1, done, total)
            } else {
                format!("STAGE {:02}    /    {} OF {} LESSONS", i + 1, done, total)
            };
            let action = if let Some(action) = open {
                let control = button(
                    cx,
                    label,
                    if finished { "circle-check" } else { "play" },
                    action,
                    active,
                );
                let action = if narrow {
                    control
                        .h(px(layout::ACTION - space::TINY))
                        .px(px(space::SM))
                } else {
                    control
                };
                row().child(action)
            } else if mac {
                row().child(txt(
                    "Complete earlier stages first",
                    ty::CONTROL,
                    colors().soft,
                ))
            } else {
                tag("lock", label, colors().soft)
            };
            if mac {
                let context = col()
                    .min_w_0()
                    .gap(px(space::XS))
                    .child(txt(
                        format!("Stage {} of {count}", i + 1),
                        ty::CONTROL,
                        colors().soft,
                    ))
                    .child(title(
                        name.to_owned(),
                        if narrow { ty::CARD_TITLE } else { ty::SECTION },
                    ))
                    .child(txt(
                        if locked {
                            format!("Upcoming · {path} · {lesson}")
                        } else if finished {
                            format!("Review · {path} · {lesson}")
                        } else {
                            format!("Next lesson · {path} · {lesson}")
                        },
                        ty::CONTROL,
                        colors().ink,
                    ))
                    .child(txt(
                        if done == 0 {
                            format!("{total} lessons")
                        } else {
                            format!("{done} of {total} lessons complete")
                        },
                        ty::META,
                        colors().soft,
                    ));
                let destination = if narrow {
                    context.child(action)
                } else {
                    row()
                        .items_center()
                        .gap(px(space::MD))
                        .child(context.flex_1())
                        .child(action.flex_none())
                };
                page = page.child(
                    col()
                        .min_w_0()
                        .gap(px(space::SM))
                        .child(rule())
                        .child(destination)
                        .when_some(previous_stage, |v, previous| {
                            v.child(txt(
                                format!("Follows · {previous}"),
                                ty::META,
                                colors().soft,
                            ))
                        })
                        .child(title("Stage goal", ty::ROW_TITLE))
                        .child(txt(
                            checkpoint.to_owned(),
                            if self.large {
                                ty::READING_LARGE
                            } else {
                                ty::BODY
                            },
                            colors().ink,
                        ))
                        .children(warmup),
                );
                previous_stage = Some(name);
                continue;
            }
            let name = title(
                name.to_owned(),
                if narrow { ty::CARD_TITLE } else { ty::SECTION },
            )
            .min_w_0();
            let checkpoint = txt(
                checkpoint.to_owned(),
                if narrow { ty::CONTROL } else { ty::BODY },
                if narrow { colors().soft } else { colors().ink },
            );
            let description = if narrow {
                let mut summary = col().gap(px(space::XS)).child(cap(stage_label));
                let progress = bar(done, total, active);
                if viewport().inner() < 400. {
                    summary = summary.child(name).child(
                        row()
                            .items_center()
                            .gap(px(space::SM))
                            .child(progress.flex_1().min_w_0())
                            .child(action.flex_none()),
                    );
                } else {
                    summary = summary
                        .child(
                            row()
                                .items_center()
                                .gap(px(space::SM))
                                .child(name.flex_1().min_w_0())
                                .child(action.flex_none()),
                        )
                        .child(progress);
                }
                summary.child(checkpoint)
            } else {
                row()
                    .gap(px(look().space(space::MD)))
                    .child(
                        col()
                            .flex_1()
                            .min_w_0()
                            .gap(px(space::XS))
                            .child(cap(stage_label))
                            .child(name)
                            .child(checkpoint),
                    )
                    .child(action)
            };
            let stage_panel = card()
                .p(px(look().space(if narrow { space::SM } else { space::LG })))
                .gap(px(if narrow { space::XS } else { space::SM }))
                .when(active, |v| {
                    v.bg(grad(colors().lift, colors().panel_end))
                        .border_color(rgb(colors().accent))
                })
                .child(description)
                .when(!narrow, |v| v.child(bar(done, total, active)))
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(icon("book-open", mark::SMALL, colors().soft))
                        .child(
                            txt(
                                format!("{}   ·   {}", path, lesson),
                                ty::CONTROL,
                                colors().soft,
                            )
                            .flex_1()
                            .min_w_0(),
                        ),
                )
                .children(warmup);
            page = page.child(if look().modern() {
                let line = div().w(px(layout::RULE)).bg(rgb(if finished {
                    colors().green
                } else {
                    colors().strong_edge
                }));
                div()
                    .flex()
                    .gap(px(space::SM))
                    .child(
                        col()
                            .items_center()
                            .child(div().h(px(space::LG)))
                            .child(jewel(finished, active, mark::MEDAL as f32))
                            .when(i + 1 < count, |v| {
                                v.child(line.flex_1().mb(px(-look().space(space::MD) - space::LG)))
                            }),
                    )
                    .child(stage_panel.flex_1().min_w_0())
            } else {
                stage_panel
            });
        }
        page
    }
}

// These are client controls. All warm-up text comes from the learner’s installed lesson.
const STUDY_TIPS: &[(&str, &str)] = &[
    (
        "Build a plan",
        "Install a subject in **Marketplace**. Related courses appear together here. Removing a path keeps your work, and reinstalling brings it back.",
    ),
    (
        "Start your first session",
        "Open a **Warm-up**. Predict what the example will do, then compare it with the task. Choose **Start** to try the lesson.",
    ),
    (
        "Check an attempt",
        "Check your answer before submitting it. If the result surprises you, try one smaller input and see where your prediction changed.",
    ),
    (
        "Remember your reasoning",
        "Explain one choice in your own words. Write down a question to revisit while the example is still fresh.",
    ),
    (
        "Set a review routine",
        "Choose a completed lesson under **Courses** and review your work. Try answering from memory before you look at your earlier solution.",
    ),
    (
        "Study one subject",
        "Open **Paths** and pick a subject to study it on its own. You keep credit for finished lessons when you return to the plan.",
    ),
];
