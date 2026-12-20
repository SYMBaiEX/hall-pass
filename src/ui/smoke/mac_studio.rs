//! Private Mac-only overview of the learning studio at two viewport sizes.
use super::{engineering::capture, *};

// A background window may not get a display tick until capture. Paint the
// entrance now so each screenshot includes the settled controls.
async fn settle_pane(cx: &mut AsyncWindowContext) {
    cx.update(|w, cx| w.draw(cx).clear(cx)).unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(effect::REVEAL_MS))
        .await;
}

pub(super) fn start(w: &Window, cx: &mut Cx) {
    cx.spawn_in(w, async move |this, cx| {
        let act = |cx: &mut AsyncWindowContext, action| {
            cx.update(|w, cx| this.update(cx, |v, cx| v.act(action, w, cx)).unwrap())
                .unwrap()
        };
        let math = "org.hallpass.general/ge01-arithmetic-with-meaning";
        let python = "org.hallpass.web/python-hello-night-shift";
        let (path, course) = this
            .update(cx, |v, _| {
                assert!(!v.lib.modules.is_empty());
                assert!(v.p.history.is_empty() && v.p.completed.is_empty());
                let (m, c, _, _) = v.lib.lookup(math).expect("installed General Education");
                assert!(v.lib.lookup(python).is_some(), "installed Python lesson");
                (m.id.clone(), c.id.clone())
            })
            .unwrap();
        for (width, height) in [(1320., 870.), (560., 610.)] {
            let viewport = size(px(width), px(height));
            cx.update(|w, _| w.resize(viewport)).unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(230))
                .await;
            cx.update(|w, _| assert_eq!(w.viewport_size(), viewport))
                .unwrap();
            this.update(cx, |_, _| {
                for (message, bytes) in [
                    ("Try $x$ next", " next".len()),
                    ("Try $x$", 0),
                    ("```python\nprint('π')\n```", "print('π')".len()),
                ] {
                    let (_, end) = reader::rich_layout(message, false);
                    assert_eq!(end.expect("Guide pen endpoint").1, bytes);
                }
            })
            .unwrap();
            let prefix = format!("mac-studio-{width}x{height}");
            for (name, page) in [
                ("explore", Page::Shop),
                ("home", Page::Home),
                ("paths", Page::Paths),
                ("courses", Page::Courses),
                ("path", Page::Map(path.clone())),
                ("syllabus", Page::Syllabus(path.clone(), course.clone())),
                ("practice", Page::Practice),
                ("plan", Page::Plan),
                ("profile", Page::Profile),
                ("awards", Page::Awards),
                ("certificates", Page::Certificates),
            ] {
                act(cx, Act::Go(page.clone()));
                this.update(cx, |v, _| assert_eq!(v.page, page)).unwrap();
                settle_pane(cx).await;
                capture(cx, &format!("{prefix}-{name}")).await;
                if page == Page::Plan {
                    for (label, open) in [("Study tips", true), ("Stages", false)] {
                        companion::click(cx, label);
                        this.update(cx, |v, _| assert_eq!(v.show_guide, open))
                            .unwrap();
                        if open {
                            settle_pane(cx).await;
                            capture(cx, &format!("{prefix}-study-tips")).await;
                        }
                    }
                }
                if page == Page::Plan && width < 1000. {
                    act(cx, Act::Go(Page::Study(math.into())));
                    this.update(cx, |v, _| {
                        assert!(v.p.in_plan);
                        assert_eq!(v.page, Page::Study(math.into()));
                        assert_eq!(v.queue, v.plan_queue());
                    })
                    .unwrap();
                }
                if page == Page::Practice && width > 1000. {
                    for (label, expected) in
                        [("History", "History"), ("Missed", "Missed"), ("All", "")]
                    {
                        companion::click(cx, label);
                        this.update(cx, |v, _| {
                            assert_eq!(v.filter, expected);
                            assert_eq!(v.selection.page, 0);
                        })
                        .unwrap();
                    }
                }
                if page == Page::Awards {
                    for (label, target) in [
                        ("Certificates", Page::Certificates),
                        ("Medals", Page::Awards),
                    ] {
                        companion::click(cx, label);
                        this.update(cx, |v, _| assert_eq!(v.page, target)).unwrap();
                    }
                }
                if page == Page::Paths {
                    companion::click(cx, "In progress");
                    this.update(cx, |v, _| {
                        assert!(v.selection.status == catalog::Status::Started)
                    })
                    .unwrap();
                    companion::click(cx, "Bookmarked");
                    this.update(cx, |v, _| {
                        assert!(v.selection.status == catalog::Status::Saved)
                    })
                    .unwrap();
                    capture(cx, &format!("{prefix}-paths-bookmarked")).await;
                    companion::click(cx, "All paths");
                    this.update(cx, |v, _| {
                        assert!(v.selection.status == catalog::Status::All)
                    })
                    .unwrap();
                }
                if page == Page::Courses && width > 800. {
                    // Select page 2 on Kit's numbered pager at 1320 × 870.
                    display::click(cx, 455., -209.);
                    this.update(cx, |v, _| assert_eq!(v.selection.page, 1))
                        .unwrap();
                    settle_pane(cx).await;
                    capture(cx, &format!("{prefix}-courses-page-two")).await;
                    companion::click(cx, "Projects");
                    this.update(cx, |v, cx| {
                        assert_eq!(v.selection.page, 0);
                        let hits = v.results(cx);
                        assert!(!hits.is_empty() && hits.iter().all(|r| r.course.project));
                    })
                    .unwrap();
                    settle_pane(cx).await;
                    capture(cx, &format!("{prefix}-projects")).await;
                    companion::click(cx, "All types");
                }
            }
            act(cx, Act::Go(Page::Home));
            super::companion::click(cx, "Home path menu");
            capture(cx, &format!("{prefix}-home-menu")).await;
            display::key(cx, "escape");
            if width > 800. {
                let goal = this.update(cx, |v, _| v.p.goal()).unwrap();
                companion::click(cx, "weekly-goal");
                capture(cx, &format!("{prefix}-goal-menu")).await;
                display::key(cx, "down");
                display::key(cx, "enter");
                this.update(cx, |v, _| {
                    assert_ne!(v.p.goal(), goal);
                    assert_eq!(v.page, Page::Home);
                })
                .unwrap();
                act(cx, Act::WeeklyGoal(goal));
            }
            for (index, section) in [(1, "path"), (2, "progress"), (0, "course")] {
                if index == 1 {
                    companion::click(cx, "overview-tabs");
                } else {
                    act(cx, Act::Overview(index));
                }
                this.update(cx, |h, _| assert_eq!(h.overview_tab, index))
                    .unwrap();
                settle_pane(cx).await;
                capture(cx, &format!("{prefix}-home-{section}")).await;
            }
            display::key(cx, "cmd-alt-s");
            settle_pane(cx).await;
            capture(cx, &format!("{prefix}-navigation")).await;
            if width < 800. {
                this.update(cx, |v, _| assert!(v.sidebar.drawer)).unwrap();
                display::key(cx, "end");
                display::key(cx, "enter");
                this.update(cx, |v, _| assert_eq!(v.page, Page::Practice))
                    .unwrap();
                act(cx, Act::Back);
            } else {
                this.update(cx, |v, _| assert!(v.settings.a.sidebar_collapsed))
                    .unwrap();
                super::companion::click(cx, "sidebar-practice");
                this.update(cx, |v, _| assert_eq!(v.page, Page::Practice))
                    .unwrap();
                act(cx, Act::Back);
                display::key(cx, "cmd-alt-s");
            }
            settle_pane(cx).await;
            this.update(cx, |v, _| assert_eq!(v.page, Page::Home))
                .unwrap();
            act(cx, Act::Finder);
            this.update(cx, |v, _| assert!(v.finder.open)).unwrap();
            capture(cx, &format!("{prefix}-finder")).await;
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    v.finder
                        .input
                        .update(cx, |s, cx| s.set_value("arithmetic", w, cx));
                    cx.notify();
                })
                .unwrap()
            })
            .unwrap();
            capture(cx, &format!("{prefix}-finder-search")).await;
            display::key(cx, "escape");
            this.update(cx, |v, _| assert!(!v.finder.open)).unwrap();

            use appearance::Change;
            display::key(cx, "cmd-k");
            cx.update(|w, cx| {
                this.update(cx, |h, cx| {
                    assert!(h.finder.open);
                    h.finder
                        .input
                        .update(cx, |s, cx| s.set_value("reduce motion", w, cx));
                    cx.notify();
                })
                .unwrap()
            })
            .unwrap();
            capture(cx, &format!("{prefix}-find-motion")).await;
            display::key(cx, "enter");
            this.update(cx, |h, _| {
                assert!(!h.finder.open && h.settings.open && h.settings.tab == 2)
            })
            .unwrap();
            act(cx, Act::Motion);
            act(cx, Act::Settings(Change::Tab(1)));
            if width > 800. {
                settle_pane(cx).await;
                this.update(cx, |_, cx| assert!(cx.reduce_motion()))
                    .unwrap();
                companion::click(cx, "interface-style");
                this.update(cx, |h, _| {
                    assert_eq!(h.settings.a.style, appearance::Style::Studio)
                })
                .unwrap();
                display::key(cx, "cmd-z");
                companion::click(cx, "large-lesson-text");
                this.update(cx, |h, _| assert!(h.p.large)).unwrap();
            } else {
                act(cx, Act::Large);
            }
            act(cx, Act::Settings(Change::ResetSection));
            this.update(cx, |h, _| assert!(!h.p.large && h.p.reduce_motion))
                .unwrap();
            capture(cx, &format!("{prefix}-reset-section")).await;
            assert!(!material::motion());
            display::key(cx, "cmd-z");
            this.update(cx, |h, _| assert!(h.p.large && h.p.reduce_motion))
                .unwrap();
            act(cx, Act::Large);
            act(cx, Act::Settings(Change::Tab(2)));
            act(cx, Act::Motion);
            display::key(cx, "cmd-8");
            this.update(cx, |h, _| assert_eq!(h.settings.tab, appearance::KEYS_TAB))
                .unwrap();
            settle_pane(cx).await;
            capture(cx, &format!("{prefix}-settings-shortcuts")).await;
            display::key(cx, "cmd-3");
            this.update(cx, |h, _| assert_eq!(h.settings.tab, 2))
                .unwrap();
            for (tab, name) in [
                (0, "colors"),
                (1, "type"),
                (2, "workspace"),
                (3, "dashboard"),
                (4, "ambient"),
                (5, "guide"),
                (6, "chat"),
            ] {
                act(cx, Act::Settings(Change::Tab(tab)));
                this.update(cx, |v, _| assert!(v.settings.open && v.settings.tab == tab))
                    .unwrap();
                settle_pane(cx).await;
                capture(cx, &format!("{prefix}-settings-{name}")).await;
            }
            act(cx, Act::Settings(Change::Toggle));
            this.update(cx, |v, _| assert!(!v.settings.open)).unwrap();

            act(cx, Act::Music(music::Control::Panel));
            this.update(cx, |v, _| assert!(v.player.open)).unwrap();
            capture(cx, &format!("{prefix}-music-sources")).await;
            this.update(cx, |v, cx| v.player.example("playing", cx))
                .unwrap();
            this.update(cx, |v, _| assert!(v.player.open && v.player.sample().1))
                .unwrap();
            capture(cx, &format!("{prefix}-music-playing")).await;
            act(cx, Act::Music(music::Control::Panel));
            act(cx, Act::Music(music::Control::Disconnect));
            this.update(cx, |v, _| assert!(!v.player.open)).unwrap();

            for (name, lesson) in [("math", math), ("python", python)] {
                // Choose the subject directly, not through the cross-path plan.
                act(cx, Act::Go(Page::Paths));
                act(cx, Act::Go(Page::Study(lesson.into())));
                this.update(cx, |v, _| {
                    assert_eq!(v.page, Page::Study(lesson.into()));
                    if width == 1320. && name == "math" {
                        assert!(
                            v.lesson_stage == mac::Stage::Overview,
                            "fresh first lesson did not open in Overview"
                        );
                    }
                })
                .unwrap();
                for (stage_name, stage) in [
                    ("orientation", mac::Stage::Overview),
                    ("read", mac::Stage::Read),
                    ("example", mac::Stage::Example),
                    ("exercise", mac::Stage::Exercise),
                ] {
                    if !(width == 1320. && name == "math" && stage == mac::Stage::Overview) {
                        companion::click(cx, stage.label(super::viewport().inner() < 510.));
                    }
                    this.update(cx, |v, _| {
                        assert!(v.lesson_stage == stage, "incorrect lesson stage");
                    })
                    .unwrap();
                    settle_pane(cx).await;
                    capture(cx, &format!("{prefix}-{name}-{stage_name}")).await;
                    if name == "math" && stage == mac::Stage::Overview && width == 1320. {
                        for litres in [6, 4, 2, 3, 8] {
                            act(cx, Act::TryPump);
                            this.update(cx, |v, _| {
                                assert_eq!(v.reader_session.pump.litres(), litres);
                                assert!(v.p.drafts.is_empty() && v.report.is_none());
                            })
                            .unwrap();
                            if litres == 3 {
                                settle_pane(cx).await;
                                capture(cx, &format!("{prefix}-math-refilled")).await;
                            }
                        }
                    }
                    if name == "math" && stage == mac::Stage::Read && width == 1320. {
                        companion::click(cx, "lesson-notes");
                        this.update(cx, |v, _| assert!(v.show_notes)).unwrap();
                        capture(cx, &format!("{prefix}-math-notes")).await;
                        companion::click(cx, "lesson-notes");
                        this.update(cx, |v, _| assert!(!v.show_notes)).unwrap();
                    }
                    if name == "math" && stage == mac::Stage::Example {
                        if width == 1320. {
                            act(cx, Act::PredictStep);
                            for digit in ["1", "6", "8"] {
                                display::key(cx, digit);
                            }
                            this.update(cx, |v, cx| {
                                assert_eq!(
                                    v.reader_session.smoke_prediction_input(cx).as_deref(),
                                    Some("168")
                                );
                                assert_eq!(v.example_part, 1);
                            })
                            .unwrap();
                            companion::click(cx, "Read");
                            companion::click(cx, "Example");
                            this.update(cx, |v, cx| {
                                assert_eq!(
                                    v.reader_session.smoke_prediction_input(cx).as_deref(),
                                    Some("168")
                                )
                            })
                            .unwrap();
                            settle_pane(cx).await;
                            capture(cx, &format!("{prefix}-math-prediction")).await;
                            display::key(cx, "enter");
                            this.update(cx, |v, _| {
                                assert_eq!(v.example_part, 2);
                                assert_eq!(
                                    v.reader_session.smoke_prediction(),
                                    Some((1, "168".into()))
                                );
                            })
                            .unwrap();
                            capture(cx, &format!("{prefix}-math-prediction-reviewed")).await;
                        } else {
                            act(cx, Act::ExamplePart(2));
                        }
                        this.update(cx, |v, _| {
                            assert_eq!(v.example_part, 2);
                            assert!(v.report.is_none());
                        })
                        .unwrap();
                        capture(cx, &format!("{prefix}-math-second-step")).await;
                        act(cx, Act::ExamplePart(usize::MAX));
                        this.update(cx, |v, _| {
                            assert!(v.lesson_stage == mac::Stage::Example);
                            assert_eq!(
                                v.example_part, 4,
                                "fixture contains four worked example paragraphs"
                            );
                            assert!(v.report.is_none());
                        })
                        .unwrap();
                        capture(cx, &format!("{prefix}-math-full-example")).await;
                    }
                }
                if name == "math" {
                    act(cx, Act::LessonStage(mac::Stage::Read));
                    act(cx, Act::Run(true));
                    this.update(cx, |v, _| {
                        assert!(v.lesson_stage == mac::Stage::Exercise);
                        assert!(v.report.is_none() && !v.busy);
                        assert!(v.p.history.is_empty() && v.p.completed.is_empty());
                    })
                    .unwrap();
                    capture(cx, &format!("{prefix}-math-shortcut-exercise")).await;
                }
            }
            let (lesson, stage) = this
                .update(cx, |h, _| (h.page.clone(), h.lesson_stage))
                .unwrap();
            act(cx, Act::Go(Page::Courses));
            display::key(cx, "cmd-[");
            this.update(cx, |h, _| {
                assert_eq!(h.page, lesson);
                assert_eq!(h.lesson_stage, stage);
            })
            .unwrap();
            capture(cx, &format!("{prefix}-forward")).await;
            display::key(cx, "cmd-]");
            this.update(cx, |h, _| assert_eq!(h.page, Page::Courses))
                .unwrap();
            act(cx, Act::Back);
            act(cx, Act::Go(Page::Plan));
            this.update(cx, |h, _| assert!(h.forward.is_empty()))
                .unwrap();
            act(cx, Act::Back);
            if width == 1320. {
                display::key(cx, "cmd-k");
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| {
                        assert!(v.finder.open);
                        v.finder
                            .input
                            .update(cx, |s, cx| s.set_value("workshop", w, cx));
                        cx.notify();
                    })
                    .unwrap()
                })
                .unwrap();
                capture(cx, &format!("{prefix}-workshop-search")).await;
                display::key(cx, "enter");
            } else {
                act(cx, Act::Go(Page::Shop));
                act(cx, Act::OpenWorkshop);
            }
            this.update(cx, |v, _| assert!(v.workshop_open)).unwrap();
            capture(cx, &format!("{prefix}-workshop")).await;
            use mac::workshop::{Action, PreviewStage, Section};
            if width == 1320. {
                act(cx, Act::Workshop(Action::Starter));
                this.update(cx, |v, _| {
                    assert!(!v.finder.open);
                    let (count, lesson) = v.workshop.as_ref().unwrap().selected_lesson();
                    assert_eq!(count, 1);
                    assert_eq!(lesson.id, "elapsed");
                })
                .unwrap();
            }
            for (name, section) in [
                ("path-details", Section::Path),
                ("lesson-form", Section::Lesson),
                ("preview", Section::Preview),
            ] {
                act(cx, Act::Workshop(Action::Section(section)));
                this.update(cx, |v, _| {
                    assert!(v.workshop_open);
                    let studio = v.workshop.as_ref().unwrap();
                    assert!(studio.snapshot() == (true, section));
                    if section == Section::Preview {
                        // Reopening the same draft should restore where we left it.
                        let expected = if width == 1320. {
                            PreviewStage::Opening
                        } else {
                            PreviewStage::Exercise
                        };
                        assert_eq!(studio.preview_stage(), expected);
                    }
                })
                .unwrap();
                if section == Section::Preview && width != 1320. {
                    act(cx, Act::Workshop(Action::PreviewOpening));
                }
                capture(cx, &format!("{prefix}-workshop-{name}")).await;
            }
            for (name, action, preview) in [
                ("preview-read", Action::PreviewRead, PreviewStage::Reading),
                (
                    "preview-exercise",
                    Action::PreviewExercise,
                    PreviewStage::Exercise,
                ),
            ] {
                act(cx, Act::Workshop(action));
                this.update(cx, |v, _| {
                    assert!(v.workshop_open);
                    let studio = v.workshop.as_ref().unwrap();
                    assert!(studio.snapshot() == (true, Section::Preview));
                    assert_eq!(studio.preview_stage(), preview);
                })
                .unwrap();
                capture(cx, &format!("{prefix}-workshop-{name}")).await;
            }
            if width == 560. {
                cx.update(|w, cx| {
                    this.update(cx, |_, cx| {
                        mac::workshop::Studio::check_imported_text(w, cx)
                    })
                    .unwrap()
                })
                .unwrap();
                let edit = |cx: &mut AsyncWindowContext, action| act(cx, Act::Workshop(action));
                edit(cx, Action::DuplicateLesson);
                this.update(cx, |v, _| {
                    let (count, copy) = v.workshop.as_ref().unwrap().selected_lesson();
                    assert_eq!(count, 2);
                    assert_ne!(copy.id, "elapsed");
                    assert_eq!(copy.exercise.solution, "25");
                })
                .unwrap();
                edit(cx, Action::RequestRemoveLesson);
                edit(cx, Action::CancelRemoveLesson);
                edit(cx, Action::RemoveLesson);
                this.update(cx, |v, _| {
                    assert_eq!(v.workshop.as_ref().unwrap().selected_lesson().0, 2)
                })
                .unwrap();
                edit(cx, Action::RequestRemoveLesson);
                edit(cx, Action::RemoveLesson);
                edit(cx, Action::AddChoiceLesson);
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| {
                        v.workshop
                            .as_ref()
                            .unwrap()
                            .enter_choices("15\n25\n30", w, cx);
                    })
                    .unwrap()
                })
                .unwrap();
                edit(cx, Action::ChooseSolution(1));
                edit(cx, Action::Section(Section::Preview));
                edit(cx, Action::PreviewExercise);
                edit(cx, Action::PreviewChoice(0));
                this.update(cx, |v, _| {
                    let (count, choice) = v.workshop.as_ref().unwrap().selected_lesson();
                    assert_eq!(count, 2);
                    assert_eq!(choice.exercise.kind, "pick");
                    assert_eq!(choice.exercise.solution, "25");
                })
                .unwrap();
                capture(cx, &format!("{prefix}-workshop-choices")).await;
            }
            act(cx, Act::CloseWorkshop);
            this.update(cx, |v, _| {
                assert!(!v.workshop_open);
                if width == 1320. {
                    assert_eq!(v.page, Page::Study(python.into()));
                    assert_eq!(v.lesson_stage, mac::Stage::Exercise);
                } else {
                    assert_eq!(v.page, Page::Shop);
                }
            })
            .unwrap();
            act(cx, Act::Go(Page::Guide));
            this.update(cx, |v, _| assert_eq!(v.page, Page::Guide))
                .unwrap();
            capture(cx, &format!("{prefix}-guide")).await;
            act(cx, Act::Go(Page::Home));
            capture(cx, &format!("{prefix}-wisp-home")).await;
            companion::click(cx, "Wisp");
            capture(cx, &format!("{prefix}-wisp-popover")).await;
            act(cx, Act::Finder); // Opening Finder closes the floating guide.
            display::key(cx, "escape");

            this.update(cx, |v, _| {
                assert!(v.p.history.is_empty() && v.p.completed.is_empty());
                assert_eq!(v.p.xp(), 0);
            })
            .unwrap();
        }
        // Keep the original first-visit captures before choosing the default guide.
        cx.update(|w, _| w.resize(size(px(1320.), px(870.))))
            .unwrap();
        act(cx, Act::Go(Page::Home));
        capture(cx, "mac-studio-guide-entry-home").await;
        companion::click(cx, "Wisp");
        capture(cx, "mac-studio-guide-entry-popover").await;
        companion::click(cx, "Open Guide");
        this.update(cx, |v, _| assert_eq!(v.page, Page::Guide))
            .unwrap();
        capture(cx, "mac-studio-guide-entry-choice").await;
        companion::click(cx, "Start with Wisp");
        assert_eq!(look().crew.selected, wisp::Character::Wisp);
        this.update(cx, |v, _| {
            assert_eq!(v.page, Page::Guide);
            assert_eq!(v.chat.name(wisp::Character::Wisp), "Wisp");
        })
        .unwrap();
        capture(cx, "mac-studio-guide-default-chat").await;
        companion::click(cx, "Quiz me");
        this.update(cx, |v, _| {
            assert_eq!(v.page, Page::Guide);
            assert_eq!(v.chat.topic, wisp::Choice::Quiz(0));
            assert!(v.p.history.is_empty() && v.p.completed.is_empty());
            assert_eq!(v.p.xp(), 0);
        })
        .unwrap();
        cx.background_executor()
            .timer(Duration::from_millis(600))
            .await;
        capture(cx, "mac-studio-guide-default-help").await;

        // Both routes into the same installed path must return to their own origin.
        for (name, origin) in [("explore", Page::Shop), ("my-paths", Page::Paths)] {
            act(cx, Act::Go(origin.clone()));
            act(cx, Act::BrowsePath(path.clone()));
            this.update(cx, |v, _| {
                assert_eq!(v.page, Page::Map(path.clone()));
                assert_eq!(v.trail.last().map(|visit| &visit.page), Some(&origin));
            })
            .unwrap();
            capture(cx, &format!("mac-studio-breadcrumb-from-{name}")).await;
            companion::click(cx, "Catalog breadcrumb");
            this.update(cx, |v, _| assert_eq!(v.page, origin)).unwrap();
            capture(cx, &format!("mac-studio-breadcrumb-return-{name}")).await;
        }

        // Record one real learning journey after the read-only overview captures.
        cx.update(|w, _| w.resize(size(px(1320.), px(870.))))
            .unwrap();
        act(cx, Act::Go(Page::Paths));
        act(cx, Act::Go(Page::Study(math.into())));
        act(cx, Act::LessonStage(mac::Stage::Exercise));
        let award = this
            .update(cx, |v, _| {
                let (_, _, _, lesson) = v.lib.lookup(math).unwrap();
                lesson.exercise.xp
            })
            .unwrap();
        act(cx, Act::Input("901".into()));
        engineering::check(&this, cx, true, false, 0).await;
        capture(cx, "mac-studio-first-math-wrong").await;
        act(cx, Act::Input("900".into()));
        engineering::check(&this, cx, false, true, 0).await;
        capture(cx, "mac-studio-first-math-corrected").await;
        engineering::check(&this, cx, true, true, award).await;
        capture(cx, "mac-studio-first-math-win").await;
        let next = this
            .update(cx, |v, _| {
                let (m, _, _, lesson) = v.lib.lookup(math).unwrap();
                assert!(v.p.done(m, lesson) && !v.p.unresolved_miss(m, lesson));
                assert_eq!((v.p.xp(), v.p.history.len()), (usize::from(award), 2));
                let next = v.lib.next(&v.p).unwrap();
                assert_ne!(next, math);
                next
            })
            .unwrap();
        act(cx, Act::Go(Page::Study(next.clone())));
        this.update(cx, |v, _| {
            assert_eq!(v.page, Page::Study(next));
            // The second lesson is in the same chapter, so skip its introduction.
            assert_eq!(v.lesson_stage, mac::Stage::Read);
            assert!(v.report.is_none());
            assert_eq!((v.p.xp(), v.p.history.len()), (usize::from(award), 2));
        })
        .unwrap();
        capture(cx, "mac-studio-first-math-next").await;

        // Two saved lessons in one course must be reachable independently.
        act(cx, Act::Bookmark);
        act(cx, Act::Go(Page::Study(math.into())));
        act(cx, Act::Bookmark);
        act(cx, Act::Go(Page::Paths));
        companion::click(cx, "Bookmarked");
        settle_pane(cx).await;
        capture(cx, "mac-studio-1320x870-saved-paths").await;
        companion::click(cx, "bookmarked-path");
        this.update(cx, |v, cx| {
            assert_eq!(v.page, Page::Map(path.clone()));
            assert!(v.selection.status == catalog::Status::Saved);
            let hits = v.results(cx);
            assert_eq!(hits.len(), 2);
            assert!(
                hits.iter()
                    .all(|r| r.hit.is_some() && r.course.id == course)
            );
        })
        .unwrap();
        settle_pane(cx).await;
        capture(cx, "mac-studio-1320x870-saved-lessons").await;
        act(cx, Act::Back);
        this.update(cx, |v, _| {
            assert!(v.page == Page::Paths && v.selection.status == catalog::Status::Saved)
        })
        .unwrap();
        companion::click(cx, "All paths");

        for (width, height) in [(1320., 870.), (560., 610.)] {
            let prefix = format!("mac-studio-{width}x{height}");
            cx.update(|w, _| w.resize(size(px(width), px(height))))
                .unwrap();
            act(cx, Act::Go(Page::Home));
            settle_pane(cx).await;
            capture(cx, &format!("{prefix}-home-after-win")).await;
            act(cx, Act::Go(Page::Profile));
            capture(cx, &format!("{prefix}-profile-after-win")).await;
            act(cx, Act::Go(Page::Awards));
            MEDAL.set(None);
            capture(cx, &format!("{prefix}-awards-after-win")).await;
            let mut opened = false;
            for _ in 0..8 {
                let target = cx
                    .update(|w, cx| {
                        MEDAL.set(None);
                        w.refresh();
                        w.draw(cx).clear(cx);
                        MEDAL.get().and_then(|(center, pinned)| {
                            let size = w.viewport_size();
                            (center.y > px(layout::SHORT_HEADER)
                                && center.y < size.height - px(layout::STUDY_BAR))
                            .then_some((center - point(size.width / 2., size.height / 2.), pinned))
                        })
                    })
                    .unwrap();
                if let Some((delta, pinned)) = target {
                    if pinned != Some(2) {
                        display::click(cx, delta.x.into(), delta.y.into());
                    }
                    capture(cx, &format!("{prefix}-medal-details")).await;
                    opened = MEDAL.get().is_some_and(|(_, pinned)| pinned == Some(2));
                    break;
                }
                cx.update(|w, cx| {
                    let size = w.viewport_size();
                    w.dispatch_event(
                        PlatformInput::Scroll(ScrollEvent {
                            position: point(size.width / 2., size.height * 0.7),
                            delta: ScrollDelta::Pixels(point(px(0.), px(-280.))),
                            ..Default::default()
                        }),
                        cx,
                    );
                })
                .unwrap();
                cx.background_executor()
                    .timer(Duration::from_millis(80))
                    .await;
            }
            if !opened {
                println!("Scholar detail unavailable at {width}x{height}");
            }
        }
        cx.update(|w, _| w.resize(size(px(480.), px(440.))))
            .unwrap();
        act(cx, Act::Go(Page::Study(math.into())));
        act(cx, Act::LessonStage(mac::Stage::Read));
        settle_pane(cx).await;
        cx.update(|w, _| assert_eq!(w.viewport_size(), size(px(480.), px(440.))))
            .unwrap();
        companion::click(cx, "Intro");
        this.update(cx, |v, _| assert_eq!(v.lesson_stage, mac::Stage::Overview))
            .unwrap();
        settle_pane(cx).await;
        capture(cx, "mac-studio-480x440-math-orientation").await;
        companion::click(cx, "Try");
        this.update(cx, |v, _| assert_eq!(v.lesson_stage, mac::Stage::Exercise))
            .unwrap();
        act(cx, Act::Go(Page::Home));
        settle_pane(cx).await;
        display::key(cx, "cmd-alt-s");
        display::key(cx, "end");
        settle_pane(cx).await;
        capture(cx, "mac-studio-short-drawer").await;
        let practice = companion::locate("sidebar-practice");
        let frame = image::open(home().join("mac-studio-short-drawer.png"))
            .unwrap()
            .into_luma8();
        let x = (f32::from(practice.x) + 52.) * frame.width() as f32 / 480.;
        let y = f32::from(practice.y) * frame.height() as f32 / 440.;
        assert!(
            frame.get_pixel(x as u32, y as u32)[0] < 110,
            "The focus ring obscured Practice"
        );
        display::key(cx, "enter");
        this.update(cx, |v, _| assert_eq!(v.page, Page::Practice))
            .unwrap();
        std::fs::write(home().join("complete"), "mac-studio").unwrap();
        println!("Captured the Mac study studio at wide and compact sizes");
        cx.update(|_, cx| cx.quit()).unwrap();
    })
    .detach();
}
