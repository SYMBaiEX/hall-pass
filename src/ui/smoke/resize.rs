//! Exercise actual resize handling. Only writes frames to a marked test profile.
use super::*;
use crate::ui::appearance::{Change, Scheme, Style};

use std::{
    cell::RefCell,
    collections::{BTreeMap, BTreeSet},
    panic::Location,
};
thread_local! {
    static WATCH: Cell<bool> = const { Cell::new(false) };
    static OVERFLOW: RefCell<BTreeSet<String>> = const { RefCell::new(BTreeSet::new()) };
    static LAST_TILE: Cell<Option<Bounds<Pixels>>> = const {Cell::new(None)};
}

#[track_caller]
pub(in crate::ui) fn observe(node: Div) -> Div {
    if !WATCH.get() {
        return node;
    }
    let line = Location::caller();
    node.on_children_prepainted(move |items, w, _| {
        let limit = w.viewport_size().width + px(1.);
        for item in items {
            if item.size.width > px(0.) && (item.left() < px(-1.) || item.right() > limit) {
                OVERFLOW.with_borrow_mut(|report| {
                    report.insert(format!("{line}   {:?}..{:?}", item.left(), item.right()));
                });
            }
        }
    })
}

pub(in crate::ui) fn remember_tiles(tiles: Vec<Bounds<Pixels>>) {
    if let Some(last) = tiles.last() {
        LAST_TILE.set(Some(*last))
    }
}

async fn scroll(cx: &mut AsyncWindowContext, filename: &str, in_workspace: bool) {
    cx.update(|w, cx| {
        let size = w.viewport_size();
        // In a single pane, scroll the gutter so the nested text editor
        // doesn't consume the gesture intended for the exercise controls.
        let x = if in_workspace {
            px(6.)
        } else {
            size.width / 2.
        };
        let position = point(x, size.height * 0.8);
        w.simulate_mouse_move(position, cx);
        w.dispatch_event(
            PlatformInput::Scroll(ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(-200_000.))),
                ..Default::default()
            }),
            cx,
        );
    })
    .unwrap();
    engineering::capture(cx, filename).await;
}

// Choose the busiest installed example of each interaction. Wide files and
// long option sets expose different layout problems from the opening lesson.
fn lab_routes(v: &Hall) -> BTreeMap<String, String> {
    let mut examples = BTreeMap::new();
    for m in &v.lib.modules {
        for l in m.path() {
            let e = &l.exercise;
            let weight = (
                e.files.len(),
                e.options.iter().map(String::len).sum::<usize>(),
                e.task.len(),
            );
            let entry = examples
                .entry(format!("lab-{}", e.kind))
                .or_insert_with(|| (weight, m.uid(l)));
            if weight > entry.0 {
                *entry = (weight, m.uid(l))
            }
        }
    }
    examples
        .into_iter()
        .map(|(kind, (_, id))| (kind, id))
        .collect()
}

async fn live_editor(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext, id: &str) {
    const DRAFT: &str = "// Draft while resizing\nfunction choose() { return false; }";
    cx.update(|w, cx| {
        this.update(cx, |v, cx| {
            seed_before(v, id, true);
            v.act(Act::Go(Page::Study(id.into())), w, cx);
            v.act(Act::ShowTask(true), w, cx);
        })
        .unwrap()
    })
    .unwrap();
    engineering::capture(cx, "multi-file").await;
    display::click(cx, -90., -20.);
    engineering::capture(cx, "files-menu").await;
    display::click(cx, -90., 44.);
    engineering::capture(cx, "named-file").await;
    cx.update(|w, cx| {
        this.update(cx, |v, cx| {
            assert!(v.tab >= 2 && !v.on_results_tab(&v.lib.lookup(id).unwrap().3.exercise));
            v.act(Act::File(0), w, cx);
            v.editor.update(cx, |e, cx| {
                e.replace_all(DRAFT, w, cx);
                e.focus(w, cx)
            });
        })
        .unwrap()
    })
    .unwrap();
    engineering::check(this, cx, false, false, 0).await;
    for (width, height) in [(1030., 640.), (480., 440.), (930., 540.)] {
        let target = size(px(width), px(height));
        cx.update(|w, _| w.resize(target)).unwrap();
        engineering::capture(cx, &format!("live-{width}")).await;
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                assert_eq!(w.viewport_size(), target);
                assert_eq!(v.editor.read(cx).value().as_str(), DRAFT);
                assert!(v.editor.read(cx).focus_handle(cx).is_focused(w));
                assert!(v.show_task && v.tab == 0 && v.report.is_some());
            })
            .unwrap()
        })
        .unwrap();
    }
}
// Exercise the rendered Home controls at both widths. The compact
// card sits below the first lesson and must be reached by scrolling.
async fn home_controls(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    this.update(cx, |v, _| {
        assert!(v.p.completed.is_empty());
        assert!(v.p.history.is_empty());
    })
    .unwrap();
    for (width, height, plan, profile, goal, medals) in [
        (
            480.,
            440.,
            (110., 198.),
            (185., 198.),
            (141., -99.),
            (-178., 98.),
        ),
        (
            1030.,
            640.,
            (122., 299.),
            (236., 299.),
            (409., -96.),
            (232., 109.),
        ),
    ] {
        let viewport = size(px(width), px(height));
        cx.update(|w, _| w.resize(viewport)).unwrap();
        cx.background_executor()
            .timer(Duration::from_millis(230))
            .await;
        for (name, coordinates, destination, weekly) in [
            ("plan", plan, Page::Plan, false),
            ("profile", profile, Page::Profile, false),
            ("goal", goal, Page::Profile, true),
            ("medals", medals, Page::Awards, true),
        ] {
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    assert_eq!(w.viewport_size(), viewport);
                    v.act(Act::Go(Page::Home), w, cx);
                    v.scroll.set_offset(Point::default());
                    cx.notify();
                })
                .unwrap()
            })
            .unwrap();
            engineering::capture(cx, &format!("{width}-{name}-home")).await;
            if weekly && width < 900. {
                scroll(cx, &format!("{width}-{name}-weekly"), false).await;
            }
            display::click(cx, coordinates.0, coordinates.1);
            engineering::capture(cx, &format!("{width}-{name}-destination")).await;
            this.update(cx, |v, _| {
                assert_eq!(v.page, destination, "{width}px Home {name}");
            })
            .unwrap();
        }
    }
}

async fn home_retry(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    let act = |cx: &mut AsyncWindowContext, action| {
        cx.update(|w, cx| this.update(cx, |v, cx| v.act(action, w, cx)).unwrap())
            .unwrap()
    };
    let (first, fresh, award) = this
        .update(cx, |v, _| {
            assert!(v.p.completed.is_empty() && v.p.history.is_empty());
            assert_eq!(v.p.xp(), 0);
            let first = v.lib.next(&v.p).unwrap();
            let (module, _, _, lesson) = v.lib.lookup(&first).unwrap();
            assert_eq!(lesson.id, "ge01-arithmetic-with-meaning");
            let (other, step) = study::route(&v.lib)
                .find(|(path, _)| path.id != module.id)
                .unwrap();
            (first, other.uid(step), lesson.exercise.xp)
        })
        .unwrap();
    cx.update(|w, _| w.resize(size(px(1320.), px(890.))))
        .unwrap();
    engineering::capture(cx, "home-retry-initial-start").await;
    companion::click(cx, "Start learning");
    this.update(cx, |v, _| assert_eq!(v.page, Page::Study(first.clone())))
        .unwrap();

    #[cfg(target_os = "macos")]
    act(cx, Act::LessonStage(mac::Stage::Exercise));
    act(cx, Act::Input("901".into()));
    engineering::check(this, cx, true, false, 0).await;
    act(cx, Act::Go(Page::Home));
    this.update(cx, |v, _| {
        let (m, _, _, l) = v.lib.lookup(&first).unwrap();
        let saved = Profile::load(&home().join("progress.json")).unwrap();
        assert!(saved.unresolved_miss(m, l));
        assert_eq!(saved.drafts[&m.credit(l)], "901");
        assert_eq!(v.lib.next(&v.p).as_deref(), Some(first.as_str()));
    })
    .unwrap();

    for (width, height) in [(1320., 890.), (480., 440.)] {
        cx.update(|w, _| w.resize(size(px(width), px(height))))
            .unwrap();
        engineering::capture(cx, &format!("home-retry-{width}-action")).await;
        companion::click(cx, "Retry lesson");
        this.update(cx, |v, cx| {
            let (m, _, _, l) = v.lib.lookup(&first).unwrap();
            assert_eq!(v.page, Page::Study(first.clone()));
            assert_eq!(v.entry.read(cx).value().as_str(), "901");
            assert!(!v.p.done(m, l) && v.p.unresolved_miss(m, l));
            assert_eq!((v.p.xp(), v.p.history.len()), (0, 1));
        })
        .unwrap();
        engineering::capture(cx, &format!("home-retry-{width}-saved-work")).await;
        if width != 480. {
            act(cx, Act::Go(Page::Home));
        }
    }

    act(cx, Act::Input("900".into()));
    engineering::check(this, cx, true, true, award).await;
    cx.update(|w, _| w.resize(size(px(1320.), px(890.))))
        .unwrap();
    let profile = this
        .update(cx, |v, _| serde_json::to_value(&v.p).unwrap())
        .unwrap();
    let twist = |cx: &mut AsyncWindowContext, expected| {
        this.update(cx, |v, _| {
            assert_eq!(v.insight.snapshot(), expected);
            assert_eq!(v.page, Page::Study(first.clone()));
            assert_eq!(serde_json::to_value(&v.p).unwrap(), profile);
            let (result, recorded, credit) = v.report.as_ref().unwrap();
            assert!(result.pass && *recorded);
            assert_eq!(*credit, award);
        })
        .unwrap();
    };
    twist(cx, (false, None));
    engineering::capture(cx, "home-retry-twist-available").await;
    companion::click(cx, "Lesson twist");
    twist(cx, (true, None));
    engineering::capture(cx, "home-retry-twist-open").await;
    companion::click(cx, "Lesson choice 1");
    twist(cx, (true, Some(1)));
    engineering::capture(cx, "home-retry-twist-wrong").await;
    companion::click(cx, "Lesson choice 0");
    twist(cx, (true, Some(0)));
    engineering::capture(cx, "home-retry-twist-correct").await;
    companion::click(cx, "Lesson twist");
    twist(cx, (false, Some(0)));
    companion::click(cx, "Lesson twist");
    twist(cx, (true, Some(0)));
    engineering::capture(cx, "home-retry-twist-restored").await;
    act(cx, Act::Go(Page::Home));
    cx.update(|w, _| w.resize(size(px(480.), px(440.))))
        .unwrap();
    let next = this
        .update(cx, |v, _| {
            let (m, _, _, l) = v.lib.lookup(&first).unwrap();
            assert!(v.p.done(m, l) && !v.p.unresolved_miss(m, l));
            assert_eq!((v.p.xp(), v.p.history.len()), (usize::from(award), 2));
            let next = v.lib.next(&v.p).unwrap();
            assert_ne!(next, first);
            assert_eq!(v.lib.lookup(&next).unwrap().0.id, m.id);
            next
        })
        .unwrap();
    engineering::capture(cx, "home-retry-480-continue").await;
    companion::click(cx, "Continue learning");
    this.update(cx, |v, _| {
        assert_eq!(v.page, Page::Study(next));
        assert_eq!(v.insight.snapshot(), (false, None));
        assert_eq!((v.p.xp(), v.p.history.len()), (usize::from(award), 2));
        // Simulate the intervening plan prerequisites already completed,
        // without entering the next subject or fabricating its history.
        seed_before(v, &fresh, true);
        let (m, _, _, _) = v.lib.lookup(&fresh).unwrap();
        assert!(m.path().iter().all(|l| !v.p.done(m, l)));
        assert_eq!(v.lib.next(&v.p).as_deref(), Some(fresh.as_str()));
    })
    .unwrap();
    act(cx, Act::Go(Page::Home));
    engineering::capture(cx, "home-retry-480-fresh-path").await;
    companion::click(cx, "Start learning");
    this.update(cx, |v, _| {
        assert_eq!(v.page, Page::Study(fresh));
        assert_eq!((v.p.xp(), v.p.history.len()), (usize::from(award), 2));
    })
    .unwrap();
    println!(
        "Verified first start, unresolved retry and saved work at both widths, one credit, continuation and untouched path start"
    );
}

async fn choice_feedback(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    async fn wait_report(
        this: &WeakEntity<Hall>,
        cx: &mut AsyncWindowContext,
        pass: bool,
        submitted: bool,
        xp: u16,
    ) {
        for _ in 0..500 {
            cx.background_executor()
                .timer(Duration::from_millis(10))
                .await;
            if this
                .update(cx, |v, _| {
                    !v.busy
                        && v.report.as_ref().is_some_and(|(report, recorded, credit)| {
                            (report.pass, *recorded, *credit) == (pass, submitted, xp)
                        })
                })
                .unwrap()
            {
                return;
            }
        }
        panic!("Choice did not produce the expected feedback");
    }

    let act = |cx: &mut AsyncWindowContext, action| {
        cx.update(|w, cx| this.update(cx, |v, cx| v.act(action, w, cx)).unwrap())
            .unwrap()
    };
    let lesson = "org.hallpass.ai/ml-first-what-makes-a-system-learn";
    let (wrong, correct, award) = this
        .update(cx, |v, _| {
            assert!(v.p.history.is_empty() && v.p.completed.is_empty());
            let (_, _, _, step) = v.lib.lookup(lesson).unwrap();
            let e = &step.exercise;
            assert_eq!(e.kind, "pick");
            assert_eq!(e.options[0], e.solution);
            assert_ne!(e.options[1], e.solution);
            (e.options[1].clone(), e.solution.clone(), e.xp)
        })
        .unwrap();
    cx.update(|w, _| w.resize(size(px(1320.), px(890.))))
        .unwrap();
    act(cx, Act::Go(Page::Paths));
    act(cx, Act::Go(Page::Study(lesson.into())));
    act(cx, Act::ShowTask(true));
    engineering::capture(cx, "choice-feedback-initial").await;
    this.update(cx, |v, _| assert!(v.report.is_none())).unwrap();

    companion::click(cx, "Quick choice 1");
    wait_report(this, cx, false, false, 0).await;
    this.update(cx, |v, cx| {
        assert_eq!(v.page, Page::Study(lesson.into()));
        assert_eq!(v.entry.read(cx).value().as_str(), wrong);
        assert!(!v.insight.corrected());
        assert!(v.p.history.is_empty() && v.p.missed.is_empty() && v.p.completed.is_empty());
        assert_eq!(v.p.xp(), 0);
        assert!(v.celebration.is_none());
    })
    .unwrap();
    engineering::capture(cx, "choice-feedback-wrong").await;

    companion::click(cx, "Quick choice 0");
    wait_report(this, cx, true, false, 0).await;
    this.update(cx, |v, cx| {
        assert_eq!(v.page, Page::Study(lesson.into()));
        assert_eq!(v.entry.read(cx).value().as_str(), correct);
        assert!(v.insight.corrected());
        assert!(v.p.history.is_empty() && v.p.missed.is_empty() && v.p.completed.is_empty());
        assert_eq!(v.p.xp(), 0);
        assert!(v.celebration.is_none());
    })
    .unwrap();
    engineering::capture(cx, "choice-feedback-corrected").await;
    cx.update(|w, _| w.resize(size(px(480.), px(440.))))
        .unwrap();
    engineering::capture(cx, "choice-feedback-compact").await;
    cx.update(|w, _| w.resize(size(px(1320.), px(890.))))
        .unwrap();

    companion::click(cx, "Quick submit");
    wait_report(this, cx, true, true, award).await;
    let next = this
        .update(cx, |v, _| {
            let (m, _, _, l) = v.lib.lookup(lesson).unwrap();
            assert!(v.p.done(m, l) && v.p.missed.is_empty());
            assert_eq!((v.p.xp(), v.p.history.len()), (usize::from(award), 1));
            assert_eq!(v.p.history[0].0, lesson);
            assert!(v.p.history[0].2);
            let next = v.lib.next(&v.p).unwrap();
            assert_ne!(next, lesson);
            next
        })
        .unwrap();
    engineering::capture(cx, "choice-feedback-recorded").await;
    act(cx, Act::Go(Page::Home));
    companion::click(cx, "Continue learning");
    this.update(cx, |v, _| {
        assert_eq!(v.page, Page::Study(next));
        assert!(v.report.is_none() && !v.insight.corrected());
        assert_eq!((v.p.xp(), v.p.history.len()), (usize::from(award), 1));
    })
    .unwrap();
    engineering::capture(cx, "choice-feedback-next").await;
    println!(
        "Verified wrong-to-correct choice feedback without credit, explicit submission and clean continuation"
    );
}

pub(super) fn start(w: &Window, cx: &mut Cx) {
    cx.spawn_in(w, async move |this, cx| {
        let pages = std::env::var("HALL_PASS_PAGES").unwrap_or_default();
        if matches!(
            pages.as_str(),
            "home-controls" | "home-retry" | "choice-feedback"
        ) {
            match pages.as_str() {
                "home-retry" => home_retry(&this, cx).await,
                "choice-feedback" => choice_feedback(&this, cx).await,
                _ => home_controls(&this, cx).await,
            }
            std::fs::write(home().join("complete"), "ok").unwrap();
            cx.update(|_, cx| cx.quit()).unwrap();
            return;
        }
        let labs = this.update(cx, |v, _| lab_routes(v)).unwrap();
        let routes = this
            .update(cx, |v, _| {
                let module = v
                    .lib
                    .modules
                    .iter()
                    .find(|m| m.id == "org.hallpass.cs")
                    .unwrap();
                let chapter = &module.courses[0];
                let mut routes = vec![
                    ("paths", Page::Paths),
                    ("map", Page::Map(module.id.clone())),
                    (
                        "syllabus",
                        Page::Syllabus(module.id.clone(), chapter.id.clone()),
                    ),
                    ("courses", Page::Courses),
                    ("guide", Page::Guide),
                    ("practice", Page::Practice),
                    ("home", Page::Home),
                    ("plan", Page::Plan),
                    ("market", Page::Shop),
                    ("profile", Page::Profile),
                    ("awards", Page::Awards),
                    ("certificates", Page::Certificates),
                    ("lesson", Page::Study(v.plan_queue()[0].clone())),
                    (
                        "code",
                        Page::Study("org.hallpass.cs/cs05-probe-film".into()),
                    ),
                    (
                        "report",
                        Page::Study("org.hallpass.cs/cs05-probe-film".into()),
                    ),
                    (
                        "results",
                        Page::Study("org.hallpass.cs/cs05-probe-film".into()),
                    ),
                    ("answer", Page::Study(v.plan_queue()[0].clone())),
                    (
                        "writing",
                        Page::Study(
                            module.uid(
                                module
                                    .path()
                                    .into_iter()
                                    .find(|l| l.exercise.portfolio())
                                    .unwrap(),
                            ),
                        ),
                    ),
                    ("notebook", Page::Study(v.plan_queue()[0].clone())),
                ];
                for name in ["colors", "type", "workspace", "dashboard", "ambient"] {
                    routes.push((name, Page::Home))
                }
                for (kind, id) in &labs {
                    routes.push((kind.as_str(), Page::Study(id.clone())));
                }
                routes
            })
            .unwrap();
        let filter = std::env::var("HALL_PASS_PAGES").unwrap_or_default();
        let sizes = std::env::var("HALL_PASS_SIZES")
            .unwrap_or("1320x890,480x440,840x540,1030x640,1600x940".into());
        let mut failed = false;
        println!(
            "{} exercise kinds, {} layout cases per size",
            labs.len(),
            routes.len()
        );
        WATCH.set(true);
        for pair in sizes.split(',') {
            let (a, b) = pair.split_once('x').unwrap();
            let size = size(px(a.parse().unwrap()), px(b.parse().unwrap()));
            cx.update(|w, _| w.resize(size)).unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(230))
                .await;
            cx.update(|w, cx| {
                let actual = w.viewport_size();
                println!("target {pair} actual {actual:?}");
                assert_eq!(actual, size);
                this.update(cx, |v, cx| {
                    let mut a = appearance::Appearance::default();
                    if std::env::var_os("HALL_PASS_STRESS").is_some() {
                        a.scheme = Scheme::Paper;
                        a.style = Style::Terminal;
                        a.leading = 180;
                        a.reverse = true;
                        a.reading = 56;
                        a.editor = 18;
                        v.p.large = true;
                    }
                    v.act(Act::Settings(Change::Apply(a)), w, cx)
                })
                .unwrap()
            })
            .unwrap();
            for (name, page) in &routes {
                if !filter.is_empty()
                    && !filter
                        .split(',')
                        .any(|s| s == *name || (s == "labs" && name.starts_with("lab-")))
                {
                    continue;
                }
                LAST_TILE.set(None);
                OVERFLOW.with_borrow_mut(|o| o.clear());
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| {
                        if v.settings.open {
                            v.act(Act::Settings(Change::Toggle), w, cx);
                        }
                        if let Page::Study(key) = page {
                            seed_before(v, key, true);
                        }
                        v.act(Act::Go(page.clone()), w, cx);
                        if name.starts_with("lab-")
                            || matches!(*name, "code" | "report" | "writing" | "answer")
                        {
                            v.act(Act::ShowTask(true), w, cx);
                        }
                        if *name == "notebook" {
                            v.act(Act::Notebook, w, cx);
                        }
                        if let Some(i) = ["colors", "type", "workspace", "dashboard", "ambient"]
                            .iter()
                            .position(|x| x == name)
                        {
                            v.act(Act::Settings(Change::Toggle), w, cx);
                            v.act(Act::Settings(Change::Tab(i)), w, cx);
                        }
                    })
                    .unwrap()
                })
                .unwrap();
                if matches!(*name, "report" | "results") {
                    engineering::check(&this, cx, false, false, 0).await;
                    if *name == "results" {
                        cx.update(|w, cx| {
                            this.update(cx, |v, cx| {
                                let index =
                                    v.lib.lookup(&v.p.active).unwrap().3.exercise.files.len() + 2;
                                v.act(Act::File(index), w, cx);
                            })
                            .unwrap()
                        })
                        .unwrap();
                    }
                }
                engineering::capture(cx, &format!("{pair}-{name}")).await;
                #[cfg(target_os = "macos")]
                if *name == "practice" && size.width >= px(1200.) && size.height >= px(840.) {
                    let (first, active, saved) = this
                        .update(cx, |v, cx| {
                            let first = v.filtered(cx)[0].clone();
                            let saved = v.p.bookmarks.contains(&first);
                            (first, v.p.active.clone(), saved)
                        })
                        .unwrap();
                    for expected in [!saved, saved] {
                        companion::click(cx, "practice-bookmark");
                        this.update(cx, |v, _| {
                            assert_eq!(v.page, Page::Practice);
                            assert_eq!(v.p.active, active);
                            assert_eq!(v.p.bookmarks.contains(&first), expected);
                        })
                        .unwrap();
                    }
                }
                let single_pane =
                    matches!(page, Page::Study(_)) && size.width < px(navigation_tokens::SPLIT);
                if single_pane
                    || matches!(
                        *name,
                        "paths"
                            | "map"
                            | "syllabus"
                            | "plan"
                            | "profile"
                            | "market"
                            | "guide"
                            | "practice"
                            | "courses"
                            | "awards"
                            | "certificates"
                            | "home"
                    )
                {
                    scroll(cx, &format!("{pair}-{name}-end"), single_pane).await;
                }
                if *name == "writing" {
                    cx.update(|w, cx| {
                        this.update(cx, |v, cx| {
                            v.act(Act::Input("Synthetic draft for review.".into()), w, cx);
                            assert!(!v.review.is_empty());
                            assert!(v.review.iter().all(Option::is_none));
                            v.act(Act::File(1), w, cx);
                            assert_eq!(v.tab, 1);
                        })
                        .unwrap()
                    })
                    .unwrap();
                    engineering::capture(cx, &format!("{pair}-rubric-pending")).await;
                    if single_pane {
                        scroll(cx, &format!("{pair}-rubric-pending-end"), true).await;
                    }
                    cx.update(|w, cx| {
                        this.update(cx, |v, cx| {
                            v.act(Act::Review(0, false), w, cx);
                            assert_eq!(v.review[0], Some(false));
                            assert_eq!(v.tab, 1);
                        })
                        .unwrap()
                    })
                    .unwrap();
                    engineering::capture(cx, &format!("{pair}-rubric-revise")).await;
                    if single_pane {
                        scroll(cx, &format!("{pair}-rubric-revise-end"), true).await;
                    }
                    cx.update(|w, cx| {
                        this.update(cx, |v, cx| {
                            v.act(Act::File(0), w, cx);
                            assert_eq!(v.tab, 0);
                            assert_eq!(
                                v.writing.read(cx).value().as_str(),
                                "Synthetic draft for review."
                            );
                            v.act(Act::Input("Synthetic revised draft.".into()), w, cx);
                            assert!(v.review.iter().all(Option::is_none));
                        })
                        .unwrap()
                    })
                    .unwrap();
                    engineering::capture(cx, &format!("{pair}-rubric-return")).await;
                }
                if *name == "paths" {
                    let tile = LAST_TILE.get().expect("last path card");
                    println!("{pair} bottom path {tile:?}");
                    assert!(tile.right() <= size.width && tile.bottom() <= size.height);
                    display::click(
                        cx,
                        (tile.right() - size.width / 2. - px(58.)).into(),
                        (tile.bottom() - size.height / 2. - px(38.)).into(),
                    );
                    this.update(cx, |v, _| {
                        assert_eq!(v.page, Page::Map(v.lib.modules.last().unwrap().id.clone()))
                    })
                    .unwrap();
                }
                for issue in OVERFLOW.take() {
                    eprintln!("overflow {pair} {name} {issue}");
                    failed = true;
                }
            }
            // Native buttons in the macOS traffic-light layout, measured from window center.
            if (filter.is_empty() || filter == "live")
                && cfg!(target_os = "macos")
                && size.width == px(480.)
                && size.height == px(440.)
            {
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| {
                        if v.settings.open {
                            v.act(Act::Settings(Change::Toggle), w, cx);
                        }
                        v.act(Act::Go(Page::Home), w, cx);
                        v.act(Act::Go(Page::Practice), w, cx);
                    })
                    .unwrap()
                })
                .unwrap();
                engineering::capture(cx, &format!("{pair}-compact")).await;
                display::click(cx, -136., -193.);
                cx.background_executor()
                    .timer(Duration::from_millis(260))
                    .await;
                engineering::capture(cx, &format!("{pair}-menu")).await;
                this.update(cx, |v, _| assert!(v.sidebar.drawer)).unwrap();
                display::click(cx, -148., -23.);
                cx.background_executor()
                    .timer(Duration::from_millis(260))
                    .await;
                engineering::capture(cx, &format!("{pair}-selection")).await;
                this.update(cx, |v, _| assert_eq!(v.page, Page::Courses))
                    .unwrap();
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| v.act(Act::Go(Page::Practice), w, cx))
                        .unwrap()
                })
                .unwrap();
                display::click(cx, -158., 41.);
                engineering::capture(cx, &format!("{pair}-subjects")).await;
                display::click(cx, -158., 55.);
                engineering::capture(cx, &format!("{pair}-filtered")).await;
                this.update(cx, |v, cx| {
                    assert_eq!(v.category, "AI");
                    let list = v.filtered(cx);
                    assert!(!list.is_empty());
                    assert!(
                        list.iter()
                            .all(|id| v.lib.lookup(id).unwrap().0.category == "AI")
                    );
                })
                .unwrap();
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| v.act(Act::Category(String::new()), w, cx))
                        .unwrap()
                })
                .unwrap();
                live_editor(&this, cx, &labs["lab-js"]).await;
            }
        }
        assert!(
            !failed,
            "Content overflowed horizontally. Check the resize log."
        );
        std::fs::write(home().join("complete"), "ok").unwrap();
        cx.update(|_, cx| cx.quit()).unwrap();
    })
    .detach();
}
