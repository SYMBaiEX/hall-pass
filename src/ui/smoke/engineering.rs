//! Two launches of the offline desktop client, using the same actions as the workspace.
use super::*;
use hall_pass::achievements::Achievements;

const PATHS: [(&str, usize, usize); 2] = [
    ("org.hallpass.vibe-coding", 22, 340),
    ("org.hallpass.agentic-engineering", 40, 755),
];

const ACADEMY: [&str; 2] = ["org.hallpass.cs", "org.hallpass.general"];
const ALL: [&str; 8] = [
    "org.hallpass.chain",
    "org.hallpass.ai",
    "org.hallpass.quantum",
    "org.hallpass.web",
    PATHS[0].0,
    PATHS[1].0,
    ACADEMY[0],
    ACADEMY[1],
];

fn catalog(v: &Hall, academy: bool) -> Vec<(&'static str, usize, usize)> {
    if !academy {
        return PATHS.to_vec();
    }
    let ids: &[&str] = if std::env::var("HALL_PASS_SMOKE").as_deref() == Ok("all") {
        assert_eq!(v.lib.modules.len(), ALL.len());
        &ALL
    } else {
        &ACADEMY
    };
    ids.iter()
        .map(|&id| {
            let m = v.lib.modules.iter().find(|m| m.id == id).unwrap();
            let path = m.path();
            assert!(m.certificate && !path.is_empty());
            (
                id,
                path.len(),
                path.iter().map(|l| usize::from(l.exercise.xp)).sum(),
            )
        })
        .collect()
}

fn discover(v: &Hall, academy: bool) -> Vec<String> {
    assert!(v.lib.errors.is_empty(), "{:?}", v.lib.errors);
    let mut lessons = Vec::new();
    let mut diagrams = 0;
    for (id, count, xp) in catalog(v, academy) {
        let mut matches = v.lib.modules.iter().filter(|m| m.id == id);
        let m = matches.next().expect("missing official module");
        assert!(matches.next().is_none());
        assert_eq!(v.lib.origins[id].parent().unwrap(), local());
        let path = m.path();
        assert_eq!(path.len(), count);
        assert_eq!(
            path.iter()
                .map(|l| usize::from(l.exercise.xp))
                .sum::<usize>(),
            xp
        );
        for asset in &m.assets {
            if !academy {
                assert_eq!(asset.kind, "diagram");
            }
            assert!(!asset.data.trim().is_empty());
            assert!(path.iter().any(|l| l.assets.contains(&asset.id)));
            diagrams += 1;
        }
        for l in path {
            assert!(!l.body.is_empty() && !l.example.is_empty() && !l.exercise.task.is_empty());
            lessons.push(m.uid(l));
        }
    }
    if academy {
        assert!(diagrams >= 30);
    } else {
        assert_eq!(diagrams, 12);
    }
    lessons
}

fn check_profile(v: &Hall, academy: bool) {
    let p = &v.p;
    if academy {
        let mut total = 0;
        let mut points = 0;
        let mut courses = 0;
        let mut projects = 0;
        let mut chapters = 0;
        let mut coding = 0;
        let mut writing = 0;
        for (id, count, xp) in catalog(v, true) {
            assert!(p.credentials.contains_key(id));
            let m = v.lib.modules.iter().find(|m| m.id == id).unwrap();
            total += count;
            points += xp;
            writing += m.path().iter().filter(|l| l.exercise.portfolio()).count();
            coding += m.path().iter().filter(|l| l.exercise.code()).count();
            for c in &m.courses {
                if c.project {
                    projects += 1;
                } else {
                    courses += 1;
                }
                chapters += c.chapters.len();
            }
        }
        assert_eq!(
            (p.xp(), p.completed.len(), p.coding.len()),
            (points, total, coding)
        );
        assert_eq!(
            (p.courses.len(), p.projects.len(), p.chests.len()),
            (courses, projects, chapters)
        );
        assert_eq!(
            p.activity(today())
                .iter()
                .map(|d| d.submissions)
                .sum::<usize>(),
            2 * total + coding
        );
        assert_eq!(p.portfolios.len(), writing + coding);
        assert!(p.portfolios.values().all(|samples| samples.len() == 1));
        println!("Restored {writing} self-reviewed pieces and {coding} programs.");
        assert!(p.level() > 10 && Achievements::from_profile(p).earned() > 10);
        assert_eq!(p.level(), 1 + points / 150);
        println!(
            "Level {}, {} submissions, {chapters} chapters, {} certificates, {} medals.",
            p.level(),
            p.history.len(),
            p.credentials.len(),
            Achievements::from_profile(p).earned()
        );
        println!(
            "Verified {total} lessons, {points} XP, {coding} failed starters, {courses} courses, {projects} projects."
        );
        return;
    }
    assert_eq!((p.xp(), p.level(), p.completed.len()), (1095, 8, 62));
    assert_eq!((p.coding.len(), p.chests.len()), (21, 17));
    assert_eq!((p.courses.len(), p.projects.len()), (3, 2));
    for (id, _, _) in PATHS {
        assert!(p.credentials.contains_key(id));
    }
    let activity = p.activity(today());
    assert_eq!(activity.iter().map(|d| d.submissions).sum::<usize>(), 145);
    assert_eq!(activity.iter().map(|d| d.passed).sum::<usize>(), 124);
    assert_eq!(Achievements::from_profile(p).earned(), 16);
}

pub(super) async fn capture(cx: &mut AsyncWindowContext, name: &str) {
    cx.background_executor()
        .timer(Duration::from_millis(160))
        .await;
    cx.update(|w, cx| {
        w.refresh();
        w.draw(cx).clear(cx);
        w.render_to_image()
            .unwrap()
            .save(home().join(format!("{name}.png")))
            .unwrap();
    })
    .unwrap();
}

pub(super) async fn check(
    this: &WeakEntity<Hall>,
    cx: &mut AsyncWindowContext,
    submit: bool,
    pass: bool,
    award: u16,
) {
    let (before, attempts) = cx
        .update(|w, cx| {
            this.update(cx, |v, cx| {
                let before = (v.p.xp(), v.p.history.len());
                #[cfg(target_os = "macos")]
                if v.lesson_stage != mac::Stage::Exercise {
                    v.act(Act::LessonStage(mac::Stage::Exercise), w, cx);
                }
                v.act(Act::Run(submit), w, cx);
                assert_eq!(v.busy, v.review.is_empty());
                before
            })
            .unwrap()
        })
        .unwrap();
    for _ in 0..500 {
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
        let done = this
            .update(cx, |v, _| {
                if v.busy {
                    return false;
                }
                let (result, recorded, credit) = v.report.as_ref().expect("no result");
                assert_eq!(result.pass, pass, "{}\n{}", v.p.active, result.output);
                let accepted = submit && (v.review.is_empty() || pass);
                assert_eq!((*recorded, *credit), (accepted, award));
                assert_eq!(v.celebration.is_some(), award != 0);
                assert_eq!(v.p.xp(), before + usize::from(award));
                assert_eq!(v.p.history.len(), attempts + usize::from(accepted));
                let e = &v.lib.lookup(&v.p.active).unwrap().3.exercise;
                if let Some(diff) = &result.comparison {
                    assert_eq!(diff.expected, e.expected.trim_end_matches(['\r', '\n']));
                    assert_eq!(diff.expected == diff.actual, pass);
                    if diff.actual.is_empty() {
                        assert!(!pass);
                        println!("silent starter {}", v.p.active);
                    }
                } else if e.code() {
                    // A broken program (e.g. a failed assert) has a diagnostic instead of stdout.
                    assert!(!pass, "{}: {}", v.p.active, result.output);
                    let (diagnostic, expected) =
                        result.output.split_once("\n\nExpected\n").unwrap();
                    assert_eq!(expected, e.expected);
                    assert!(!diagnostic.trim().is_empty());
                    println!(
                        "diagnostic {} {}",
                        v.p.active,
                        diagnostic.trim().lines().last().unwrap()
                    );
                }
                true
            })
            .unwrap();
        if done {
            return;
        }
    }
    panic!("timed out waiting for the native grader");
}

pub(super) fn start(w: &Window, cx: &mut Cx, academy: bool) {
    cx.spawn_in(w, async move |this, cx| {
        let restarting = home().join("restart").exists();
        let lessons = this
            .update(cx, |v, _| {
                if restarting {
                    check_profile(v, academy);
                } else {
                    assert_eq!(v.p.xp(), 0);
                }
                discover(v, academy)
            })
            .unwrap();
        let count = lessons.len();
        let mut lines = 0;
        let mut captured_writing = false;
        if !restarting && academy {
            cx.update(|w, cx| {
                this.update(cx, |v, cx| v.act(Act::Go(Page::Plan), w, cx))
                    .unwrap()
            })
            .unwrap();
            capture(cx, "plan").await;
            cx.update(|w, cx| {
                this.update(cx, |v, cx| v.act(Act::ToggleGuide, w, cx))
                    .unwrap()
            })
            .unwrap();
            capture(cx, "guide").await;
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    assert!(v.show_guide && v.guide_sections.contains(&0));
                    for i in 0..7 {
                        v.act(Act::GuideSection(i), w, cx);
                    }
                    assert!(!v.guide_sections.contains(&0) && v.guide_sections.contains(&5));
                    v.act(Act::ToggleGuide, w, cx);
                    let keys = v.plan_queue();
                    if let Some(key) = keys.first() {
                        v.act(Act::Go(Page::Study(key.clone())), w, cx);
                        assert_eq!(v.queue, keys);
                        v.act(Act::Back, w, cx);
                        assert_eq!(v.page, Page::Plan);
                    }
                    v.act(Act::Go(Page::Home), w, cx);
                })
                .unwrap()
            })
            .unwrap();
        }
        // Each independent module is traversed in its authored order.
        cx.update(|w, cx| {
            this.update(cx, |v, cx| v.act(Act::Go(Page::Paths), w, cx))
                .unwrap()
        })
        .unwrap();
        for key in lessons {
            let (id, e) = cx
                .update(|w, cx| {
                    this.update(cx, |v, cx| {
                        v.act(Act::Go(Page::Study(key.clone())), w, cx);
                        let (m, _, _, l) = v.lib.lookup(&key).unwrap();
                        let e = &l.exercise;
                        if restarting {
                            assert!(v.p.done(m, l));
                            assert_eq!(v.p.drafts[&m.credit(l)], e.solution);
                            let text = if e.code() {
                                v.editor.read(cx).value()
                            } else if e.portfolio() {
                                assert!(v.review.iter().all(Option::is_none));
                                v.writing.read(cx).value()
                            } else {
                                v.entry.read(cx).value()
                            };
                            assert_eq!(text.as_str(), e.solution);
                            if e.portfolio() || e.code() {
                                assert_eq!(v.p.portfolios[&m.credit(l)][0].text, e.solution);
                            }
                        } else if e.code() {
                            assert_eq!(v.editor.read(cx).value().as_str(), e.starter);
                        }
                        (l.id.clone(), e.clone())
                    })
                    .unwrap()
                })
                .unwrap();
            #[cfg(target_os = "macos")]
            if id == "cs21-morning-ledger" {
                experiment(&this, cx, restarting).await;
            }
            if restarting {
                continue;
            }
            if matches!(
                id.as_str(),
                "loose-request"
                    | "route-model"
                    | "workflow"
                    | "cs05-probe-film"
                    | "ge05-hear-a-ratio"
                    | "cs01-algorithms-across-cultures"
                    | "ge01-units-and-conversions"
                    | "cs06-project-overview"
                    | "cs07-distributed-clocks"
            ) {
                capture(cx, &id).await;
            }
            // The learner can arrive on the overview or reader first. The
            // following fixture operates on the visible exercise workspace.
            #[cfg(target_os = "macos")]
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    v.act(Act::LessonStage(mac::Stage::Exercise), w, cx)
                })
                .unwrap()
            })
            .unwrap();
            if e.code() {
                check(&this, cx, false, false, 0).await;
                if id == "prompt-card" {
                    capture(cx, "run").await;
                }
                check(&this, cx, true, false, 0).await;
                if academy {
                    cx.update(|w, cx| {
                        this.update(cx, |v, cx| {
                            v.act(Act::Solution, w, cx);
                            assert!(!v.show_solution);
                            assert_eq!(v.editor.read(cx).value().as_str(), e.starter);
                            v.act(Act::Solution, w, cx);
                        })
                        .unwrap()
                    })
                    .unwrap();
                }
                if id == "prompt-card" {
                    capture(cx, "retry").await;
                }
                if id == "atlas-replay" {
                    cx.update(|w, cx| this.update(cx, |v, cx| v.act(Act::File(2), w, cx)).unwrap())
                        .unwrap();
                    capture(cx, "helper").await;
                    cx.update(|w, cx| this.update(cx, |v, cx| v.act(Act::File(0), w, cx)).unwrap())
                        .unwrap();
                }
                lines += e.expected.lines().count();
            } else if e.portfolio() {
                if !captured_writing {
                    capture(cx, "writing").await;
                }
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| {
                        v.act(Act::Input("Initial observation.".into()), w, cx);
                        v.act(Act::Reset, w, cx);
                        assert!(!v.confirm.is_empty());
                        assert_eq!(v.writing.read(cx).value().as_str(), "Initial observation.");
                    })
                    .unwrap()
                })
                .unwrap();
                check(&this, cx, false, false, 0).await;
                check(&this, cx, true, false, 0).await;
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| {
                        v.act(Act::Solution, w, cx);
                        assert!(!v.show_solution);
                        v.act(Act::Input(format!("{}\nRevision", e.solution)), w, cx);
                        for i in 0..e.options.len() {
                            v.act(Act::Review(i, i != 0), w, cx);
                        }
                    })
                    .unwrap()
                })
                .unwrap();
                check(&this, cx, true, false, 0).await;
            }
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    if e.code() {
                        v.editor.update(cx, |editor, cx| {
                            editor.replace_all(e.solution.clone(), w, cx)
                        });
                    } else {
                        v.act(Act::Input(e.solution.clone()), w, cx);
                    }
                })
                .unwrap()
            })
            .unwrap();
            check(&this, cx, false, true, 0).await;
            if e.portfolio() {
                check(&this, cx, true, false, 0).await;
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| {
                        assert!(v.review.iter().all(Option::is_none));
                        assert_eq!(v.writing.read(cx).value().as_str(), e.solution);
                        for i in 0..e.options.len() {
                            v.act(Act::Review(i, true), w, cx);
                        }
                    })
                    .unwrap()
                })
                .unwrap();
                if !captured_writing {
                    capture(cx, "rubric").await;
                }
            }
            check(&this, cx, true, true, e.xp).await;
            if e.portfolio() && !captured_writing {
                capture(cx, "writing-pass").await;
                captured_writing = true;
            }
            if matches!(id.as_str(), "prompt-card" | "trace-sql" | "atlas-replay") {
                capture(cx, &id).await;
            }
            check(&this, cx, true, true, 0).await;
            println!("verified {key} ({}) +{} XP", e.kind, e.xp);
        }
        this.update(cx, |v, _| check_profile(v, academy)).unwrap();
        if restarting {
            for (page, name) in [(Page::Profile, "profile"), (Page::Awards, "awards")] {
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| v.act(Act::Go(page), w, cx))
                        .unwrap()
                })
                .unwrap();
                capture(cx, name).await;
            }
            println!(
                "verified restored profile, all {count} drafts, credit, activity and achievements"
            );
        } else {
            println!("verified {lines} output lines, {count} passes, {count} repeats");
        }
        std::fs::write(
            home().join(if restarting { "complete" } else { "restart" }),
            "ok",
        )
        .unwrap();
        cx.update(|_, cx| cx.quit()).unwrap();
    })
    .detach();
}

#[cfg(target_os = "macos")]
async fn experiment(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext, restarting: bool) {
    const NOTE: &str = "values = [4, 7, 10]\nprint(sum(values) / len(values))";
    let before = cx
        .update(|w, cx| {
            this.update(cx, |v, cx| {
                let before = (v.p.xp(), v.p.history.len());
                v.act(Act::Notebook, w, cx);
                let editor = v.notebook.as_ref().unwrap().editor.clone();
                if restarting {
                    assert_eq!(editor.read(cx).value().as_str(), NOTE);
                } else {
                    v.act(Act::AppendDraft, w, cx);
                    let appended = editor.read(cx).value();
                    assert!(appended.ends_with(v.editor.read(cx).value().as_str()));
                    let files = &v.lib.lookup(&v.p.active).unwrap().3.exercise.files;
                    assert!(
                        files
                            .values()
                            .all(|value| appended.contains(value.as_str()))
                    );
                    editor.update(cx, |ed, cx| ed.replace_all(NOTE, w, cx));
                }
                before
            })
            .unwrap()
        })
        .unwrap();
    cx.update(|w, cx| {
        this.update(cx, |v, cx| {
            assert!(v.p.experiments.values().any(|v| v == NOTE));
            v.act(Act::Run(true), w, cx);
            assert!(!v.busy);
            v.act(Act::Run(false), w, cx);
        })
        .unwrap()
    })
    .unwrap();
    for _ in 0..500 {
        cx.background_executor()
            .timer(Duration::from_millis(10))
            .await;
        if this.update(cx, |v, _| !v.busy).unwrap() {
            capture(cx, "notebook").await;
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    assert_eq!(v.notebook.as_ref().unwrap().output.trim(), "7.0");
                    assert_eq!(before, (v.p.xp(), v.p.history.len()));
                    assert!(v.report.is_none() && v.celebration.is_none());
                    v.act(Act::Notebook, w, cx);
                })
                .unwrap()
            })
            .unwrap();
            return;
        }
    }
    panic!("Local notebook timed out");
}
