//! Exercise a completely empty Mac profile against an offline checkout.
use super::engineering::capture;
use super::*;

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
    let sample = |cx: &mut AsyncWindowContext, index, minutes, answer| {
        act(
            cx,
            Act::Sample(sampler::State {
                index,
                minutes,
                answer,
            }),
        );
    };
    sample(cx, 0, 1, None);
    capture(cx, "pump").await;
    sample(cx, 0, 3, Some(0));
    capture(cx, "try-again").await;
    sample(cx, 0, 3, Some(1));
    capture(cx, "sample-solved").await;
    sample(cx, 1, 0, Some(1));
    capture(cx, "ai-solved").await;
    this.update(cx, |v, _| {
        assert!(v.lib.modules.is_empty() && v.p.history.is_empty() && v.p.active.is_empty());
        assert_eq!(v.p.xp(), 0);
    })
    .unwrap();
    sample(cx, 0, 0, None);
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
        act(cx, Act::Install(checksum));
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
            act(cx, Act::Go(Page::Map(name.into())));
            act(cx, Act::Go(Page::Study(lesson.into())));
            capture(cx, "first-lesson").await;
            act(cx, Act::Input("900".into()));
            act(cx, Act::Bookmark);
            act(cx, Act::Go(Page::Shop));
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
