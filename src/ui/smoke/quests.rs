//! Run with a disposable learner whose first pass was yesterday.
use super::engineering::capture;
use super::*;

pub(super) fn start(w: &Window, cx: &mut Cx) {
    cx.spawn_in(w, async move |this, cx| {
        let review = "org.hallpass.general/ge01-arithmetic-with-meaning";
        let next = "org.hallpass.general/ge01-units-and-conversions";
        let plan = |v: &Hall| {
            let j = achievements::Journey::from_profile(&v.p, today());
            learning::quest_plan(&v.lib, &v.p, today(), &j)
        };
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                v.p.in_plan = false;
                let (m, _, _, l) = v.lib.lookup(review).unwrap();
                v.p.submit(m, l, true, today().pred_opt().unwrap());
                v.p.active = review.into();
                v.act(Act::Go(Page::Awards), w, cx);
                assert_eq!(plan(v).suggestion.id.as_deref(), Some(review));
            })
            .unwrap()
        })
        .unwrap();
        // RankStrip opens and closes the focused crest on two successive frames.
        // Stay on Awards until its second frame has run on the UI thread.
        let keyboard = home().join("after-journey-crests-keyboard.png");
        for _ in 0..120 {
            if keyboard.is_file() {
                break;
            }
            cx.update(|w, _| w.refresh()).unwrap();
            cx.background_executor()
                .timer(Duration::from_millis(25))
                .await;
        }
        assert!(keyboard.is_file(), "Rank keyboard check did not complete");
        capture(cx, "weekly").await;
        for (i, id) in [next, next, review].into_iter().enumerate() {
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    v.act(Act::Go(Page::Awards), w, cx);
                    let target = plan(v).steps[i].id.clone().unwrap();
                    assert_eq!(target, id);
                    let (_, action) = v.quest_target(&target).unwrap();
                    v.act(action, w, cx);
                    assert_eq!(v.p.active, id);
                    assert!(matches!(&v.page, Page::Study(key) if key == id));
                })
                .unwrap()
            })
            .unwrap();
        }
        let check = |cx: &mut AsyncWindowContext, answer: &str, expected: bool| {
            this.update(cx, |v, cx| {
                let (_, _, _, l) = v.lib.lookup(review).unwrap();
                let result = evaluate(&l.exercise, answer);
                let xp = v.p.xp();
                v.finish_check(result, true, answer, cx);
                assert_eq!(v.show_next_step, expected);
                assert_eq!(v.p.xp(), xp);
            })
            .unwrap();
        };
        check(cx, "901", false);
        check(cx, "900", true);
        this.update(cx, |v, _| {
            let updated = plan(v);
            assert_eq!(updated.suggestion.id.as_deref(), Some(next));
            assert!(updated.steps[0].id.is_none() && updated.steps[2].id.is_none());
            assert_eq!(v.p.daily_stars(today()), 1);
        })
        .unwrap();
        capture(cx, "review-receipt").await;
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                let (_, study) = v.quest_target(next).unwrap();
                v.act(study, w, cx);
                assert_eq!(v.p.active, next);
                assert!(v.p.practice_origin.is_none() && v.queue.is_empty());
                v.act(Act::QuestReview(review.into()), w, cx);
            })
            .unwrap()
        })
        .unwrap();
        check(cx, "900", false);
        cx.update(|w, cx| {
            this.update(cx, |v, cx| v.act(Act::Go(Page::Awards), w, cx))
                .unwrap()
        })
        .unwrap();
        capture(cx, "weekly-after").await;
        std::fs::write(home().join("complete"), "ok").unwrap();
        cx.update(|_, cx| cx.quit()).unwrap();
    })
    .detach()
}
