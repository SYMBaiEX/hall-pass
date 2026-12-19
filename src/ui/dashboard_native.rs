use super::*;
use dashboard::heading_actions;

impl Hall {
    pub fn dashboard(&self, cx: &Cx) -> Div {
        let Some(key) = self.lib.next(&self.p) else {
            return self.empty_library("Dashboard", cx);
        };
        let (m, c, _, l) = self.lib.lookup(&key).unwrap();
        let stage = self
            .p
            .in_plan
            .then(|| {
                study::installed_stages(&self.lib)
                    .enumerate()
                    .find(|(_, stage)| {
                        stage
                            .iter(&self.lib)
                            .any(|(path, step)| path.id == m.id && step.id == l.id)
                    })
            })
            .flatten()
            .map(|(i, stage)| {
                let title = if stage.fully_installed(&self.lib) {
                    stage.title
                } else {
                    &c.title
                };
                (i, study::installed_stages(&self.lib).count(), title)
            });
        let ls = c.lessons();
        let at = ls.iter().position(|p| p.id == l.id).unwrap();
        dashboard::Dashboard {
            path_title: &m.title,
            path_id: &m.id,
            course: m.courses.iter().position(|v| v.id == c.id).unwrap(),
            at,
            lessons: ls
                .iter()
                .map(|step| dashboard::Step {
                    title: &step.title,
                    done: self.p.done(m, step),
                    xp: usize::from(step.exercise.xp),
                })
                .collect(),
            chapters: dashboard::chapters(
                c.chapters
                    .iter()
                    .map(|v| (v.title.as_str(), v.lessons.len())),
            ),
            courses: m
                .courses
                .iter()
                .map(|v| {
                    let list = v.lessons();
                    dashboard::CourseRow {
                        id: &v.id,
                        title: &v.title,
                        section: &v.section,
                        project: v.project,
                        done: self.p.count(m, &list),
                        total: list.len(),
                        syllabus: Act::Go(Page::Syllabus(m.id.clone(), v.id.clone())),
                    }
                })
                .collect(),
            started: self.lib.lookup(&self.p.active).is_some(),
            stage,
            warmup: stage.map(|(i, ..)| self.warmup(i, l, cx)),
            bridge_open: stage.is_some_and(|(i, ..)| self.bridge == Some(i)),
            landmark: Some(self.landmarks.mark(wisp::Stop::Lesson).into_any_element()),
            reduce_motion: self.p.reduce_motion || cx.reduce_motion(),
            overview_tab: self.overview_tab,
            overview: Act::Overview,
            plan: Act::Go(Page::Plan),
            paths: Act::Go(Page::Paths),
            map: Act::Go(Page::Map(m.id.clone())),
            awards: Act::Go(Page::Awards),
            open: &|i| Act::Go(Page::Study(m.uid(ls[i]))),
            available: &|i, rail| {
                self.lib
                    .prerequisite(&self.p, &m.uid(ls[i]), rail && self.p.in_plan)
                    .is_none()
            },
            week: &|two| self.dashboard_week(cx, two),
            journey: &|| {
                self.journey_panel(&achievements::Journey::from_profile(&self.p, today()), cx)
            },
        }
        .render(cx)
    }
    pub(super) fn plan_queue(&self) -> Vec<String> {
        study::route(&self.lib).map(|(m, l)| m.uid(l)).collect()
    }

    pub(super) fn study_plan(&self, cx: &Cx) -> Div {
        let narrow = viewport().inner() < 620.;
        if study::route(&self.lib).next().is_none() {
            return self.empty_library("Study plan", cx);
        }
        let heading = title(
            "Your study plan",
            if narrow { ty::SECTION } else { ty::PAGE },
        );
        let portfolio = link(cx, "My portfolio", Act::Go(Page::Profile));
        let guide = button(
            cx,
            if self.show_guide {
                "Close guide"
            } else {
                "Study tips"
            },
            "book-open",
            Act::ToggleGuide,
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
                    .child(row().justify_between().child(guide).child(portfolio))
                    .child(tip),
            )
        } else {
            (
                heading_actions(heading, row().child(portfolio), false),
                row()
                    .gap(px(space::SM))
                    .child(guide)
                    .child(tip.flex_1().min_w_0()),
            )
        };
        let introduction = "These stages follow your installed paths. Finish each lesson to unlock the next. You can also study a path on its own.";
        let mut page = col()
            .gap(px(look().space(if narrow { space::SM } else { space::MD })))
            .child(heading)
            .child(txt(introduction, ty::BODY, colors().ink).max_w(px(780.)))
            .child(actions);
        if self.show_guide {
            for (i, &(heading, body)) in STUDY_TIPS.iter().enumerate() {
                let open = self.guide_sections.contains(&i);
                page = page.child(
                    card()
                        .gap(px(space::SM))
                        .child(
                            tap(cx, heading, Act::GuideSection(i))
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
                                lesson::rich(body, self.p.large)
                                    .px(px(look().space(space::MD)))
                                    .pb(px(look().space(space::MD))),
                            )
                        }),
                );
            }
            page = page.child(row().child(link(cx, "Back to my stages", Act::ToggleGuide)));
        }
        let mut recommended = true;
        let stages = study::installed_stages(&self.lib).collect::<Vec<_>>();
        for (i, stage) in stages.iter().enumerate() {
            let ls = stage.lessons(&self.lib);
            let Some(&first) = ls.first() else { continue };
            let done = ls.iter().filter(|(m, l)| self.p.done(m, l)).count();
            let finished = done == ls.len();
            let active = recommended && !finished;
            recommended &= finished;
            let (m, l) = ls
                .iter()
                .copied()
                .find(|(m, l)| !self.p.done(m, l))
                .unwrap_or(first);
            let locked = !active && !finished;
            let label = if locked {
                "Locked"
            } else if finished {
                "Review"
            } else if done > 0 {
                "Continue"
            } else {
                "Start"
            };
            let stage_label = if narrow {
                format!("STAGE {:02}  /  {} OF {} LESSONS", i + 1, done, ls.len())
            } else {
                format!(
                    "STAGE {:02}    /    {} OF {} LESSONS",
                    i + 1,
                    done,
                    ls.len()
                )
            };
            let action = button(
                cx,
                label,
                if locked {
                    "lock"
                } else if finished {
                    "circle-check"
                } else {
                    "play"
                },
                Act::Go(Page::Study(m.uid(l))),
                active,
            );
            let action = if narrow {
                action.h(px(layout::ACTION - space::TINY)).px(px(space::SM))
            } else {
                action
            };
            let (name, checkpoint) = if !stage.fully_installed(&self.lib)
                && let Some((_, course, _, _)) = self.lib.lookup(&m.uid(l))
            {
                (course.title.clone(), course.description.clone())
            } else {
                (stage.title.to_owned(), stage.checkpoint.to_owned())
            };
            let name = title(name, if narrow { ty::CARD_TITLE } else { ty::SECTION }).min_w_0();
            let checkpoint = txt(
                checkpoint,
                if narrow { ty::CONTROL } else { ty::BODY },
                if narrow { colors().soft } else { colors().ink },
            );
            let description = if narrow {
                col()
                    .gap(px(space::XS))
                    .child(cap(stage_label))
                    .child(
                        row()
                            .items_center()
                            .gap(px(space::SM))
                            .child(name.flex_1().min_w_0())
                            .child(action.flex_none()),
                    )
                    .child(bar(done, ls.len(), active))
                    .child(checkpoint)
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
                .when(!narrow, |v| v.child(bar(done, ls.len(), active)))
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(icon("book-open", mark::SMALL, colors().soft))
                        .child(
                            txt(
                                format!("{}   ·   {}", m.title, l.title),
                                ty::CONTROL,
                                colors().soft,
                            )
                            .flex_1()
                            .min_w_0(),
                        ),
                )
                .child(self.warmup(i, l, cx));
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
                            .when(i + 1 < stages.len(), |v| {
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
        "Use **Run** for a draft and **Submit** to record an attempt. If the result surprises you, try one smaller input and see where your prediction changed.",
    ),
    (
        "Remember your reasoning",
        "In **My notes**, explain one choice in your own words. Save a question to revisit while the example is still fresh.",
    ),
    (
        "Set a review routine",
        "Open **Practice** to review saved work or revisit mistakes. Try answering from memory before you look at your earlier solution.",
    ),
    (
        "Study one subject",
        "Open **Learning paths** and pick a subject to study it on its own. You keep credit for finished lessons when you return to the plan.",
    ),
];

impl Hall {
    fn warmup(&self, i: usize, lesson: &Lesson, cx: &Cx) -> Div {
        let body = (self.bridge == Some(i)).then(|| {
            dashboard::warmup_content(
                cx,
                &lesson.example,
                &lesson.exercise.task,
                &lesson.exercise.hint,
                self.p.large,
                self.answer_visible,
                Act::BridgeAnswer,
            )
        });
        dashboard::warmup(cx, i, Act::Bridge(i), body)
    }
}
