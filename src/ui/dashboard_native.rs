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

#[cfg(not(target_os = "ios"))]
fn lesson_purpose(lesson: &Lesson, course: &Course) -> String {
    // The opening prose gives the learner context without exposing the answer.
    // Skip headings, code and markup rather than displaying their raw syntax.
    let prose = lesson
        .body
        .split("\n\n")
        .map(str::trim)
        .find(|part| {
            !part.is_empty()
                && !part.starts_with(['#', '-', '>', '|'])
                && !part.contains(['`', '[', '<', '$'])
                && !part.contains("**")
        })
        .unwrap_or(&course.description);
    let mut excerpt = String::new();
    for sentence in prose.split_inclusive(['.', '?', '!']).take(2) {
        let sentence = sentence.trim();
        if excerpt.chars().count() + sentence.chars().count() > 160 {
            break;
        }
        if !excerpt.is_empty() {
            excerpt.push(' ');
        }
        excerpt.push_str(sentence);
    }
    if excerpt.is_empty() {
        let words = prose.split_whitespace().collect::<Vec<_>>();
        excerpt = words.iter().take(20).copied().collect::<Vec<_>>().join(" ");
        if words.len() > 20 {
            excerpt.push('…');
        }
    }
    excerpt
}

impl Hall {
    pub fn dashboard(&self, cx: &Cx) -> Div {
        let Some(key) = self.lib.next(&self.p) else {
            #[cfg(not(target_os = "ios"))]
            if self.lib.modules.is_empty() {
                return self.empty_home(cx);
            }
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
        #[cfg(not(target_os = "ios"))]
        let purpose = lesson_purpose(l, c);
        let ls = c.lessons();
        let at = ls.iter().position(|p| p.id == l.id).unwrap();
        #[cfg(not(target_os = "ios"))]
        let path_menu = {
            let options = self
                .lib
                .modules
                .iter()
                .map(|path| {
                    (
                        path.title.clone(),
                        path.id == m.id,
                        Act::Go(Page::Map(path.id.clone())),
                    )
                })
                .chain([("All my paths".to_owned(), false, Act::Go(Page::Paths))])
                .collect();
            let label = if m.title.chars().count() > 28 {
                "My paths".to_owned()
            } else {
                m.title.clone()
            };
            let menu = div().id("home-path-picker").child(action_menu(
                cx,
                "home-path-menu",
                label,
                options,
            ));
            #[cfg(feature = "visual-tests")]
            let menu = smoke::companion::probe(menu, "Home path menu");
            menu.into_any_element()
        };
        dashboard::Dashboard {
            #[cfg(not(target_os = "ios"))]
            path_menu,
            #[cfg(target_os = "macos")]
            practice_links: self.home_practice_links(cx),
            #[cfg(target_os = "ios")]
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
            #[cfg(not(target_os = "ios"))]
            purpose: &purpose,
            #[cfg(not(target_os = "ios"))]
            upcoming_project: if c.project {
                None
            } else {
                m.courses
                    .iter()
                    .skip_while(|course| course.id != c.id)
                    .skip(1)
                    .find(|course| course.project)
                    .map(|course| course.title.as_str())
            },
            #[cfg(not(target_os = "ios"))]
            current_started: self.p.started(m, l),
            #[cfg(not(target_os = "ios"))]
            last_completed: m
                .ordered()
                .take_while(|step| step.id != l.id)
                .filter(|step| self.p.done(m, step))
                .last()
                .map(|step| step.title.as_str()),
            #[cfg(not(target_os = "ios"))]
            large: self.p.large,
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
    #[cfg(target_os = "macos")]
    fn home_practice_links(&self, cx: &Cx) -> Vec<AnyElement> {
        // Use the same unlocked exercises as Practice, including revision checks.
        [
            ("Missed", "Retry missed", !self.p.missed.is_empty()),
            ("Due", "Review due", !self.p.reviews.is_empty()),
            ("Bookmarks", "Saved exercises", !self.p.bookmarks.is_empty()),
        ]
        .into_iter()
        .filter(|&(_, _, has_work)| has_work)
        .filter_map(|(filter, label, _)| {
            let count = practice::available(&self.lib, &self.p, "", "", filter).len();
            (count > 0).then(|| {
                link(cx, &format!("{label} · {count}"), Act::PickPractice(filter))
                    .into_any_element()
            })
        })
        .collect()
    }

    #[cfg(not(target_os = "ios"))]
    fn empty_home(&self, cx: &Cx) -> Div {
        let width = viewport().inner();
        let roomy = width >= 700. && viewport().height >= layout::COMPACT_HEIGHT;
        let restoring = !self.p.active.is_empty()
            || !self.p.history.is_empty()
            || !self.p.completed.is_empty()
            || !self.p.drafts.is_empty();
        let (heading, detail, action) = if restoring {
            (
                "Pick up where you left off",
                "Reinstall your path to continue from your saved work on this device.",
                "Find your path",
            )
        } else {
            (
                "What would you like to learn?",
                "Start with a short, interactive question. When you find a subject you like, choose and install its learning path.",
                "Try a subject",
            )
        };
        let context = col()
            .flex_1()
            .min_w_0()
            .gap(px(space::SM))
            .child(title(heading, if roomy { ty::PAGE } else { ty::SECTION }))
            .child(txt(detail, if self.p.large { ty::READING_LARGE } else { ty::BODY }, colors().ink))
            .child(row().pt(px(space::XS)).child(button(
                cx,
                action,
                "arrow-right",
                Act::Go(Page::Shop),
                true,
            ).min_h(px(layout::ACTION))))
            .child(txt(
                "Examples and installed lessons work offline. Some paths need a connection to install.",
                ty::CONTROL,
                colors().soft,
            ));
        col()
            .gap(px(space::LG))
            .child(title("Home", if roomy { ty::PAGE } else { ty::SECTION }))
            .child(
                material::surface(row(), material::Level::Hero)
                    .rounded(px(look().corner(radius::CARD)))
                    .p(px(space::LG))
                    .items_center()
                    .gap(px(space::LG))
                    .child(context)
                    .when(roomy, |v| {
                        v.child(artwork::brand((width * 0.23).clamp(112., 192.)))
                    }),
            )
    }

    pub(super) fn plan_queue(&self) -> Vec<String> {
        study::route(&self.lib).map(|(m, l)| m.uid(l)).collect()
    }

    pub(super) fn study_plan(&self, cx: &Cx) -> Div {
        let mut stages = Vec::new();
        let mut ready = true;
        // Use the authored index for disclosures even when earlier paths are absent.
        for (_plan_index, stage) in study::PLAN.iter().enumerate() {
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
                #[cfg(target_os = "macos")]
                plan_index: _plan_index,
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
