//! Exercise a completely empty Mac profile against an offline checkout.
use super::engineering::capture;
use super::*;

fn click(cx: &mut AsyncWindowContext, label: &'static str) {
    #[cfg(target_os = "macos")]
    if let Some(topic) = label.strip_prefix("topic-") {
        companion::click(
            cx,
            ["Math", "AI", "Coding", "Logic"][topic.parse::<usize>().unwrap()],
        );
        return;
    }
    cx.update(|w, cx| {
        sampler::TRIAL_BUTTONS.with_borrow_mut(|items| items.clear());
        w.refresh();
        w.draw(cx).clear(cx);
        let bounds = sampler::TRIAL_BUTTONS.with_borrow(|items| items[label]);
        let position = bounds.center();
        assert!(
            position.y > px(0.) && position.y < w.viewport_size().height - px(layout::STUDY_BAR)
        );
        if label == "open" {
            assert!(bounds.size.height >= px(44.));
        }
        w.simulate_mouse_move(position, cx);
        w.dispatch_event(
            PlatformInput::MouseDown(MouseDownEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }),
            cx,
        );
        w.dispatch_event(
            PlatformInput::MouseUp(MouseUpEvent {
                position,
                button: MouseButton::Left,
                modifiers: Modifiers::default(),
                click_count: 1,
            }),
            cx,
        );
    })
    .unwrap();
}

pub(super) async fn run(this: WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    let act = |cx: &mut AsyncWindowContext, a| {
        cx.update(|w, cx| this.update(cx, |v, cx| v.act(a, w, cx)).unwrap())
            .unwrap()
    };
    let id = "org.hallpass.general";
    let lesson = "org.hallpass.general/ge01-arithmetic-with-meaning";
    this.update(cx, |v, _| {
        assert_eq!(v.page, Page::Shop);
        assert!(v.lib.modules.is_empty());
        assert!(v.lib.errors.is_empty());
        assert!(v.lib.next(&v.p).is_none());
    })
    .unwrap();
    capture(cx, "browse").await;
    let search = |cx: &mut AsyncWindowContext, text: &'static str| {
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                v.search
                    .update(cx, |input, cx| input.set_value(text, w, cx));
                cx.notify();
            })
            .unwrap();
        })
        .unwrap();
    };
    search(cx, "AI");
    capture(cx, "search-ai").await;
    search(cx, "");
    let sample = |cx: &mut AsyncWindowContext, index, minutes, answer| {
        let trial = this
            .update(cx, |v, _| v.sample.select(index).update(minutes, answer))
            .unwrap();
        act(cx, Act::Sample(trial));
    };
    let check = |cx: &mut AsyncWindowContext, expected| {
        this.update(cx, |v, _| {
            assert_eq!(v.sample.test_state(), expected);
            assert!(v.lib.modules.is_empty() && v.p.history.is_empty());
            assert!(v.p.active.is_empty() && v.p.completed.is_empty() && v.p.drafts.is_empty());
            assert!(v.p.points.is_empty());
            assert_eq!(v.p.xp(), 0);
        })
        .unwrap();
    };
    for minute in 1..=3 {
        click(cx, "pump");
        check(cx, (0, false, minute, None, None, false, false));
    }
    capture(cx, "pump").await;
    click(cx, "answer-0");
    check(cx, (0, false, 3, Some(0), None, false, false));
    capture(cx, "try-again").await;
    let experiment = |cx: &mut AsyncWindowContext, expected| {
        this.update(cx, |v, _| assert_eq!(v.sample.test_experiment(), expected))
            .unwrap();
        check(cx, (0, false, 3, Some(0), None, false, false));
    };
    click(cx, "experiment");
    experiment(cx, (true, [3, 4]));
    capture(cx, "sample-experiment").await;
    click(cx, "experiment-plus");
    experiment(cx, (true, [4, 4]));
    capture(cx, "sample-experiment-adjusted").await;
    click(cx, "experiment-back");
    experiment(cx, (false, [4, 4]));
    click(cx, "compare");
    capture(cx, "compare-paths").await;
    click(cx, "back-example");
    check(cx, (0, false, 3, Some(0), None, false, false));
    click(cx, "answer-1");
    check(cx, (0, false, 3, Some(1), None, true, true));
    capture(cx, "sample-solved").await;
    click(cx, "twist");
    check(cx, (0, true, 3, Some(1), None, true, false));
    click(cx, "answer-0");
    check(cx, (0, true, 3, Some(1), Some(0), true, false));
    capture(cx, "math-twist-wrong").await;
    click(cx, "answer-2");
    check(cx, (0, true, 3, Some(1), Some(2), true, true));
    capture(cx, "math-twist-solved").await;
    click(cx, "back-example");
    check(cx, (0, false, 3, Some(1), Some(2), true, true));

    click(cx, "topic-1");
    check(cx, (1, false, 0, None, None, false, false));
    click(cx, "answer-0");
    check(cx, (1, false, 0, Some(0), None, false, false));
    capture(cx, "ai-try-again").await;
    click(cx, "answer-1");
    check(cx, (1, false, 0, Some(1), None, true, true));
    capture(cx, "ai-solved").await;
    click(cx, "twist");
    click(cx, "answer-1");
    check(cx, (1, true, 0, Some(1), Some(1), true, false));
    capture(cx, "ai-twist-wrong").await;
    click(cx, "answer-0");
    check(cx, (1, true, 0, Some(1), Some(0), true, true));
    capture(cx, "ai-twist-solved").await;
    // The optional second round must not hide the first round's onward route.
    click(cx, "coding");
    capture(cx, "ai-to-coding").await;
    check(cx, (2, false, 0, None, None, false, false));
    click(cx, "answer-1");
    check(cx, (2, false, 0, Some(1), None, false, false));
    click(cx, "answer-0");
    check(cx, (2, false, 0, Some(0), None, true, true));
    click(cx, "twist");
    click(cx, "answer-0");
    check(cx, (2, true, 0, Some(0), Some(0), true, false));
    capture(cx, "coding-twist-wrong").await;
    click(cx, "answer-1");
    check(cx, (2, true, 0, Some(0), Some(1), true, true));
    capture(cx, "coding-twist-solved").await;

    click(cx, "topic-3");
    check(cx, (3, false, 0, None, None, false, false));
    click(cx, "answer-0");
    check(cx, (3, false, 0, Some(0), None, false, false));
    click(cx, "answer-1");
    check(cx, (3, false, 0, Some(1), None, true, true));
    click(cx, "twist");
    click(cx, "answer-1");
    check(cx, (3, true, 0, Some(1), Some(1), true, false));
    capture(cx, "logic-twist-wrong").await;
    click(cx, "answer-0");
    check(cx, (3, true, 0, Some(1), Some(0), true, true));
    capture(cx, "logic-twist-solved").await;

    click(cx, "topic-0");
    check(cx, (0, false, 3, Some(1), Some(2), true, true));
    click(cx, "twist");
    check(cx, (0, true, 3, Some(1), Some(2), true, true));
    capture(cx, "math-twist-restored").await;
    click(cx, "reset");
    check(cx, (0, false, 0, None, None, false, false));
    capture(cx, "sample-reset").await;
    click(cx, "topic-1");
    check(cx, (1, true, 0, Some(1), Some(0), true, true));
    click(cx, "topic-0");
    check(cx, (0, false, 0, None, None, false, false));
    assert!(Library::scan().modules.is_empty());
    if home().join("progress.json").is_file() {
        let saved = Profile::load(&home().join("progress.json")).unwrap();
        assert!(saved.history.is_empty() && saved.completed.is_empty() && saved.drafts.is_empty());
        assert!(saved.active.is_empty() && saved.points.is_empty());
    }
    for page in [
        Page::Home,
        Page::Paths,
        Page::Courses,
        Page::Plan,
        Page::Practice,
    ] {
        act(cx, Act::Go(page));
        cx.update(|w, cx| w.draw(cx).clear(cx)).unwrap();
    }
    act(cx, Act::Go(Page::Shop));
    for (name, count) in [(id, 1), ("edu.fieldnotes", 2), (id, 2)] {
        let checksum = this
            .update(cx, |v, _| {
                v.catalog
                    .entries
                    .iter()
                    .find(|e| e.id == name)
                    .unwrap()
                    .sha256
                    .clone()
            })
            .unwrap();
        if count == 1 {
            click(cx, "compare");
            capture(cx, "before-install").await;
            // Fixtures make the transient and failure states reproducible even
            // when the local installation finishes in less than one frame.
            this.update(cx, |v, cx| {
                v.installing = Some(id.into());
                cx.notify();
            })
            .unwrap();
            capture(cx, "compare-pending").await;
            this.update(cx, |v, cx| {
                v.installing = None;
                v.failed_install = Some(id.into());
                cx.notify();
            })
            .unwrap();
            capture(cx, "compare-failed").await;
            click(cx, "install");
        } else {
            act(cx, Act::Install(checksum));
        }
        for _ in 0..200 {
            if this.update(cx, |v, _| v.installing.is_none()).unwrap() {
                break;
            }
            cx.background_executor()
                .timer(Duration::from_millis(50))
                .await;
        }
        this.update(cx, |v, _| {
            assert_eq!(v.lib.modules.len(), count, "{}", v.msg);
            assert!(v.lib.origins.contains_key(name));
            if count == 1 {
                let stage = study::installed_stages(&v.lib).next().unwrap();
                assert!(!stage.fully_installed(&v.lib));
            }
            assert!(v.lib.errors.is_empty());
        })
        .unwrap();
        if count == 1 {
            capture(cx, "compare-installed").await;
            click(cx, "open");
            this.update(cx, |v, _| assert_eq!(v.page, Page::Study(lesson.into())))
                .unwrap();
            capture(cx, "first-lesson").await;
            #[cfg(target_os = "macos")]
            act(cx, Act::LessonStage(mac::Stage::Exercise));
            act(cx, Act::Input("900".into()));
            act(cx, Act::Bookmark);
            act(cx, Act::Go(Page::Shop));
            sample(cx, 0, 0, None);
            capture(cx, "installed").await;
        } else if name != id {
            act(cx, Act::Remove(id.into()));
            act(cx, Act::ConfirmRemove(id.into()));
            this.update(cx, |v, _| {
                assert!(v.lib.lookup(lesson).is_none());
                assert_eq!(v.lib.modules.len(), 1);
                assert!(v.plan_queue().is_empty());
            })
            .unwrap();
            act(cx, Act::Go(Page::Home));
            capture(cx, "community-only").await;
            act(cx, Act::Go(Page::Shop));
        }
    }
    this.update(cx, |v, _| {
        let (m, _, _, step) = v.lib.lookup(lesson).unwrap();
        let saved = Profile::load(&home().join("progress.json")).unwrap();
        for profile in [&v.p, &saved] {
            assert_eq!(profile.drafts[&m.credit(step)], "900");
            assert!(profile.bookmarks.contains(lesson));
        }
        assert_eq!(Library::scan().modules.len(), 2);
    })
    .unwrap();
    act(cx, Act::Go(Page::Plan));
    capture(cx, "restored").await;
    std::fs::write(home().join("complete"), "ok").unwrap();
    println!(
        "Verified empty startup, official and community installs, offline removal and restored work."
    );
    cx.update(|_, cx| cx.quit()).unwrap();
}
