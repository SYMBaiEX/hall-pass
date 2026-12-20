use super::*;

fn path_started(profile: &Profile, module: &Module) -> bool {
    let (active, _) = profile.resume_position();
    module.ordered().any(|lesson| {
        module.uid(lesson) == active
            || profile.done(module, lesson)
            || profile.started(module, lesson)
    }) || profile.history.iter().any(|(uid, _, _)| {
        uid.split_once('/')
            .is_some_and(|(path, _)| path == module.id)
    })
}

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
                    id: &step.id,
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
            started: path_started(&self.p, m),
            retry: !self.p.done(m, l) && self.p.unresolved_miss(m, l),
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
            prerequisite: &|i| {
                self.lib
                    .prerequisite(&self.p, &m.uid(ls[i]), self.p.in_plan)
                    .map(|(_, required)| required.title.as_str())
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
        let mut stages = Vec::new();
        let mut ready = true;
        for stage in study::installed_stages(&self.lib) {
            let lessons = stage.lessons(&self.lib);
            let Some(&first) = lessons.first() else {
                continue;
            };
            let done = lessons.iter().filter(|(m, l)| self.p.done(m, l)).count();
            let (m, l) = lessons
                .iter()
                .copied()
                .find(|(m, l)| !self.p.done(m, l))
                .unwrap_or(first);
            let (name, checkpoint) = if !stage.fully_installed(&self.lib)
                && let Some((_, course, _, _)) = self.lib.lookup(&m.uid(l))
            {
                (course.title.as_str(), course.description.as_str())
            } else {
                (stage.title, stage.checkpoint)
            };
            stages.push(study_plan::Stage {
                name,
                checkpoint,
                path: &m.title,
                lesson: &l.title,
                done,
                total: lessons.len(),
                open: ready.then(|| Act::Go(Page::Study(m.uid(l)))),
                warmup: ready.then(|| self.warmup(stages.len(), l, cx)),
            });
            ready &= done == lessons.len();
        }
        if stages.is_empty() {
            return self.empty_library("Study plan", cx);
        }
        study_plan::Plan {
            stages,
            shortcut: ("My portfolio", Act::Go(Page::Profile)),
            show_guide: self.show_guide,
            guide_sections: &self.guide_sections,
            large: self.p.large,
            toggle_guide: Act::ToggleGuide,
            toggle_section: Act::GuideSection,
        }
        .render(cx)
    }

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

#[cfg(test)]
mod tests {
    use super::{Profile, parse, path_started, today};

    #[test]
    fn work_in_one_path_does_not_start_another() {
        let first = parse(include_bytes!("../../templates/starter.json"), false).unwrap();
        let mut second = first.clone();
        second.id = "example.second".into();
        let lesson = first.ordered().next().unwrap();
        let mut profile = Profile::default();

        assert!(!path_started(&profile, &first));
        assert!(!path_started(&profile, &second));

        profile.active = first.uid(lesson);
        assert!(path_started(&profile, &first));
        assert!(!path_started(&profile, &second));

        profile.active.clear();
        profile.set_draft(&first, lesson, "synthetic answer".into());
        assert!(path_started(&profile, &first));
        assert!(!path_started(&profile, &second));

        profile.drafts.clear();
        profile.submit(&first, lesson, false, today());
        assert!(path_started(&profile, &first));
        assert!(!path_started(&profile, &second));
        assert!(profile.unresolved_miss(&first, lesson));

        profile.submit(&first, lesson, true, today());
        assert!(path_started(&profile, &first));
        assert!(!path_started(&profile, &second));
        assert!(!profile.unresolved_miss(&first, lesson));
    }
}
