//! Native search, navigation and return trips in a disposable learner profile.
use super::*;
use super::{display::key, engineering::capture};
use discovery::{Kind, Status};

pub(super) fn start(w: &Window, cx: &mut Cx) {
    cx.spawn_in(w, async move |this, cx| {
        let mac = cfg!(target_os = "macos");
        let find = if mac { "cmd-k" } else { "ctrl-k" };
        let back = if mac { "cmd-[" } else { "alt-left" };
        let act = |cx: &mut AsyncWindowContext, a| {
            cx.update(|w, cx| this.update(cx, |v, cx| v.act(a, w, cx)).unwrap())
                .unwrap()
        };
        let enter = |cx: &mut AsyncWindowContext, q: &'static str| {
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    assert!(v.finder.open);
                    v.finder.input.update(cx, |s, cx| s.set_value(q, w, cx));
                    cx.notify();
                })
                .unwrap()
            })
            .unwrap()
        };
        let sidebar = if mac { "cmd-alt-s" } else { "ctrl-alt-s" };
        key(cx, sidebar);
        cx.background_executor()
            .timer(Duration::from_millis(290))
            .await;
        capture(cx, "sidebar-collapsed").await;
        this.update(cx, |v, _| assert!(v.settings.a.sidebar_collapsed))
            .unwrap();
        if mac {
            // Exercise both controls in the empty space left by the dock.
            // Coordinates are window-local at 1320 × 890, including the title bar.
            display::click(cx, -516., -413.);
            this.update(cx, |v, _| {
                assert!(v.finder.open);
                assert!(v.settings.a.sidebar_collapsed);
            })
            .unwrap();
            key(cx, "escape");
            display::click(cx, -556., -413.);
        } else {
            key(cx, sidebar);
        }
        cx.background_executor()
            .timer(Duration::from_millis(290))
            .await;
        this.update(cx, |v, _| assert!(!v.settings.a.sidebar_collapsed))
            .unwrap();
        key(cx, find);
        enter(cx, "binary search");
        capture(cx, "finder").await;
        key(cx, "escape");
        this.update(cx, |v, _| {
            assert_eq!(v.page, Page::Home);
            assert!(!v.finder.open);
        })
        .unwrap();
        act(cx, Act::SearchCourses("binary search".into()));
        capture(cx, "course-search").await;
        let lesson = this
            .update(cx, |v, cx| {
                let results = v.results(cx);
                let hit = results.iter().find(|r| r.hit.is_some()).unwrap();
                hit.path.uid(hit.hit.unwrap())
            })
            .unwrap();
        act(cx, Act::ClearFilters);
        act(cx, Act::Category("org.hallpass.cs".into()));
        act(cx, Act::Kind(Kind::Projects));
        act(cx, Act::Results(1));
        capture(cx, "course-filter").await;
        let dest = this
            .update(cx, |v, cx| {
                let items = v.results(cx);
                assert_eq!(items.len(), 19);
                assert!(items.iter().all(|r| r.course.project));
                let r = &items[8];
                Page::Syllabus(r.path.id.clone(), r.course.id.clone())
            })
            .unwrap();
        act(cx, Act::Go(dest));
        capture(cx, "project-syllabus").await;
        key(cx, back);
        this.update(cx, |v, cx| {
            assert_eq!(v.page, Page::Courses);
            assert_eq!(v.selection.page, 1);
            assert_eq!(v.results(cx).len(), 19);
        })
        .unwrap();
        act(cx, Act::Status(Status::Complete));
        this.update(cx, |v, cx| {
            assert!(v.results(cx).is_empty() && v.selection.page == 0)
        })
        .unwrap();
        capture(cx, "course-filter-empty").await;
        companion::click(cx, "Clear filters");
        this.update(cx, |v, cx| {
            assert_eq!(v.page, Page::Courses);
            assert!(v.query(cx).is_empty());
            assert!(v.category.is_empty());
            assert!(v.selection.kind == Kind::All && v.selection.status == Status::All);
            assert_eq!(v.selection.page, 0);
            assert_eq!(v.results(cx).len(), 110);
        })
        .unwrap();
        capture(cx, "course-filter-reset").await;
        key(cx, if mac { "cmd-f" } else { "ctrl-f" });
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                assert!(v.search.read(cx).focus_handle(cx).is_focused(w))
            })
            .unwrap()
        })
        .unwrap();
        key(cx, find);
        key(cx, "up");
        capture(cx, "last-page").await;
        cx.update(|w, _| w.resize(size(px(480.), px(440.))))
            .unwrap();
        capture(cx, "last-page-short").await;
        this.update(cx, |v, _| v.finder.assert_selection_visible())
            .unwrap();
        for letter in ["h", "o", "m", "e"] {
            key(cx, letter);
        }
        capture(cx, "finder-home").await;
        this.update(cx, |v, cx| {
            assert_eq!(v.finder.input.read(cx).value().as_str(), "home");
            v.finder.assert_selection_visible();
        })
        .unwrap();
        key(cx, "escape");
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                assert!(v.search.read(cx).focus_handle(cx).is_focused(w));
            })
            .unwrap()
        })
        .unwrap();
        capture(cx, "narrow-courses").await;
        act(
            cx,
            Act::SearchCourses("smoke-no-matching-course-2026".into()),
        );
        this.update(cx, |v, cx| {
            assert!(!v.query(cx).is_empty());
            assert!(v.results(cx).is_empty());
        })
        .unwrap();
        capture(cx, "narrow-search-empty").await;
        companion::click(cx, "Clear search");
        this.update(cx, |v, cx| {
            assert_eq!(v.page, Page::Courses);
            assert!(v.query(cx).is_empty());
            assert!(v.category.is_empty());
            assert!(v.selection.kind == Kind::All && v.selection.status == Status::All);
            assert_eq!(v.selection.page, 0);
            assert_eq!(v.results(cx).len(), 110);
        })
        .unwrap();
        capture(cx, "narrow-search-reset").await;
        key(cx, sidebar);
        cx.background_executor()
            .timer(Duration::from_millis(290))
            .await;
        capture(cx, "sidebar-drawer").await;
        this.update(cx, |v, _| assert!(v.sidebar.drawer)).unwrap();
        key(cx, "end");
        capture(cx, "sidebar-end").await;
        let practice = companion::locate("sidebar-practice");
        assert!(practice.y + px(layout::ACTION / 2.) <= px(440. - layout::STUDY_BAR));
        // Sample the empty end of the focused row in the default dark theme.
        let frame = image::open(home().join("sidebar-end.png"))
            .unwrap()
            .into_luma8();
        let x = (f32::from(practice.x) + 52.) * frame.width() as f32 / 480.;
        let y = f32::from(practice.y) * frame.height() as f32 / 440.;
        assert!(
            frame.get_pixel(x as u32, y as u32)[0] < 110,
            "Focus ring filled the Practice row"
        );
        key(cx, "escape");
        cx.background_executor()
            .timer(Duration::from_millis(290))
            .await;
        this.update(cx, |v, _| assert!(!v.sidebar.drawer)).unwrap();
        key(cx, find);
        this.update(cx, |v, _| seed_before(v, &lesson, false))
            .unwrap();
        enter(cx, "binary search");
        capture(cx, "narrow-finder").await;
        key(cx, "down");
        key(cx, "up");
        key(cx, "enter");
        this.update(cx, |v, _| assert_eq!(v.page, Page::Study(lesson.clone())))
            .unwrap();
        act(cx, Act::Bookmark);
        act(cx, Act::Back);
        act(cx, Act::Status(Status::Saved));
        this.update(cx, |v, cx| {
            let items = v.results(cx);
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].path.uid(items[0].hit.unwrap()), lesson);
        })
        .unwrap();
        act(cx, Act::Go(Page::Practice));
        capture(cx, "practice-recommendation").await;
        act(cx, Act::Results(2));
        let ids = this.update(cx, |v, cx| v.filtered(cx)).unwrap();
        act(cx, Act::Go(Page::Study(ids[16].clone())));
        act(cx, Act::Go(Page::Courses));
        act(cx, Act::Back);
        this.update(cx, |v, _| {
            assert_eq!(v.queue, ids);
            assert!(v.p.practice_origin.is_some())
        })
        .unwrap();
        act(cx, Act::Back);
        this.update(cx, |v, _| {
            assert!(
                v.page == Page::Practice && v.selection.page == 2 && v.p.practice_origin.is_none()
            )
        })
        .unwrap();
        key(cx, find);
        enter(cx, "Certificates");
        key(cx, "enter");
        this.update(cx, |v, _| assert_eq!(v.page, Page::Certificates))
            .unwrap();
        key(cx, back);
        this.update(cx, |v, _| {
            assert_eq!(v.page, Page::Practice);
            assert_eq!(v.selection.page, 2);
        })
        .unwrap();
        if mac {
            use music::{Control, Service, Verb};
            // At minimum size the player should remain operable while the
            // long track label truncates. Both clients use simulated data.
            display::click(cx, -212., 198.);
            this.update(cx, |v, _| assert!(v.player.open)).unwrap();
            for service in [Service::Spotify, Service::Apple] {
                act(cx, Act::Music(Control::Select(service)));
                capture(
                    cx,
                    if service == Service::Spotify {
                        "sample-spotify"
                    } else {
                        "sample-apple"
                    },
                )
                .await;
                this.update(cx, |v, _| {
                    assert_eq!(
                        v.player.sample(),
                        (Some(service), true, "Courtyard in winter")
                    )
                })
                .unwrap();
                act(
                    cx,
                    Act::Music(Control::Browse(music::playlist::Action::Current)),
                );
                capture(
                    cx,
                    if service == Service::Apple {
                        "playlist-apple"
                    } else {
                        "playlist-spotify"
                    },
                )
                .await;
                this.update(cx, |v, _| {
                    assert_eq!(
                        v.player.playlist_sample(),
                        if service == Service::Apple {
                            (false, 3)
                        } else {
                            (true, 0)
                        }
                    )
                })
                .unwrap();
                key(cx, "escape");
                this.update(cx, |v, _| {
                    assert!(v.player.open && !v.player.browser_visible())
                })
                .unwrap();
                for (verb, playing, song) in [
                    (Verb::SetPlaying(false), false, "Courtyard in winter"),
                    (Verb::Next, true, "Evening light"),
                    (Verb::Previous, true, "First light"),
                ] {
                    act(cx, Act::Music(Control::Command(verb)));
                    cx.background_executor()
                        .timer(Duration::from_millis(120))
                        .await;
                    this.update(cx, |v, _| {
                        assert_eq!(v.player.sample(), (Some(service), playing, song))
                    })
                    .unwrap();
                }
            }
            act(cx, Act::Music(Control::Disconnect));
            key(cx, "escape");
            this.update(cx, |v, _| {
                assert!(!v.player.open && v.player.sample().0.is_none());
                assert_eq!(v.page, Page::Practice);
            })
            .unwrap();
            key(cx, sidebar);
            key(cx, "home");
            key(cx, "enter");
            this.update(cx, |v, _| assert_eq!(v.page, Page::Home))
                .unwrap();
            println!("verified both simulated players and drawer keyboard navigation");
        }
        let pump = this
            .update(cx, |v, _| {
                let m = v
                    .lib
                    .modules
                    .iter()
                    .find(|m| m.id == "org.hallpass.general")
                    .unwrap();
                m.uid(
                    m.path()
                        .into_iter()
                        .find(|l| l.id == "ge01-arithmetic-with-meaning")
                        .unwrap(),
                )
            })
            .unwrap();
        act(cx, Act::Go(Page::Study(pump.clone())));
        #[cfg(target_os = "macos")]
        act(cx, Act::LessonStage(mac::Stage::Exercise));
        act(cx, Act::Input("900 L".into()));
        super::engineering::check(&this, cx, false, false, 0).await;
        capture(cx, "numeric-format").await;
        act(cx, Act::Reset);
        capture(cx, "confirm-reset").await;
        this.update(cx, |v, cx| {
            assert_eq!(v.entry.read(cx).value().as_str(), "900 L");
            assert!(!v.confirm.is_empty());
        })
        .unwrap();
        key(cx, "escape");
        this.update(cx, |v, cx| {
            assert!(v.confirm.is_empty());
            assert_eq!(v.entry.read(cx).value().as_str(), "900 L");
        })
        .unwrap();
        act(cx, Act::Input("900".into()));
        act(cx, Act::Back);
        this.update(cx, |v, _| {
            let saved = Profile::load(&home().join("progress.json")).unwrap();
            let (m, _, _, l) = v.lib.lookup(&pump).unwrap();
            assert_eq!(saved.drafts[&m.credit(l)], "900");
        })
        .unwrap();
        act(cx, Act::Go(Page::Study(pump)));
        this.update(cx, |v, cx| {
            assert_eq!(v.entry.read(cx).value().as_str(), "900");
            assert!(v.confirm.is_empty());
        })
        .unwrap();
        super::engineering::check(&this, cx, false, true, 0).await;
        println!("verified changed answer reset, recovery, and unrecorded practice");
        key(cx, find);
        enter(cx, "Home");
        key(cx, "enter");
        this.update(cx, |v, _| assert_eq!(v.page, Page::Home))
            .unwrap();
        std::fs::write(home().join("complete"), "navigation").unwrap();
        println!("verified finder, results, return navigation, practice and saved lessons");
        cx.update(|_, cx| cx.quit()).unwrap();
    })
    .detach()
}
