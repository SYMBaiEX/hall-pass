//! Native GPUI visual and persistence checks, only compiled with visual-tests.
use super::*;
use std::cell::Cell;
pub(super) mod companion;
mod display;
#[cfg(target_os = "macos")]
mod energy;
mod engineering;
mod flow;
mod lighting;
#[cfg(target_os = "macos")]
mod mac_studio;
mod marketplace_check;
mod player;
mod quests;
pub(super) mod resize;

type MedalProbe = (Point<Pixels>, Option<usize>);
thread_local! {
    pub(super) static DEFERRED_REFRESH: Cell<bool> = const { Cell::new(false) };
    pub(super) static SYNC_REFRESH: Cell<usize> = const { Cell::new(0) };
    pub(super) static VISIBLE_FRAME: Cell<bool> = const { Cell::new(false) };
    pub(super) static SCHOLAR_COUNT: Cell<Option<(usize, bool)>> = const { Cell::new(None) };
    pub(super) static FOREGROUND: Cell<usize> = const { Cell::new(0) };
    #[cfg(target_os = "macos")]
    pub(super) static INK_EXTENSIONS: Cell<usize> = const { Cell::new(0) };
    #[cfg(target_os = "macos")]
    pub(super) static INK_FRAMES: Cell<usize> = const { Cell::new(0) };
    #[cfg(target_os = "macos")]
    pub(super) static READER_TOP: Cell<Option<Pixels>> = const { Cell::new(None) };
    pub(super) static METAL_FRAMES: Cell<usize> = const { Cell::new(0) };
    pub(super) static WISP_FRAMES: Cell<usize> = const { Cell::new(0) };
    pub(super) static WISP_COST: Cell<Duration> = const { Cell::new(Duration::ZERO) };
    pub(super) static MOTION: Cell<usize> = const { Cell::new(0) };
    pub(super) static MEDAL: Cell<Option<MedalProbe>> = const { Cell::new(None) };
    pub(super) static CERT_PREVIEW: Cell<Option<(Point<Pixels>, bool)>> = const { Cell::new(None) };
    pub(super) static TOOLTIP: Cell<Option<(&'static str, &'static str, usize)>> = const { Cell::new(None) };
}

// Send events to this GPUI window only. Never move the desktop pointer.
async fn check_medal(cx: &mut AsyncWindowContext) {
    let (position, pinned) = MEDAL.get().expect("Scholar medal bounds");
    assert_eq!(pinned, None);
    TOOLTIP.set(None);
    // Native restart can deliver a late pointer update while the first tooltip
    // is pending. Keep the synthetic hover on the tile until GPUI paints it.
    for frame in 0..30 {
        cx.update(|w, cx| {
            if frame == 0 || w.mouse_position() != position {
                w.simulate_mouse_move(position, cx);
            }
            w.draw(cx).clear(cx);
        })
        .unwrap();
        if TOOLTIP.get().is_some() {
            break;
        }
        cx.background_executor()
            .timer(Duration::from_millis(100))
            .await;
    }
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(TOOLTIP.get(), Some(("Scholar", "Gold", 8)));
        w.render_to_image()
            .unwrap()
            .save(home().join("hover.png"))
            .unwrap();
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
        w.simulate_mouse_move(point(px(2.), px(2.)), cx);
    })
    .unwrap();
    cx.background_executor()
        .timer(Duration::from_millis(200))
        .await;
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(MEDAL.get().unwrap().1, Some(2));
        w.render_to_image()
            .unwrap()
            .save(home().join("pinned.png"))
            .unwrap();
    })
    .unwrap();
    println!("verified medal tooltip and pinned details");
}

// Visual fixtures exercise deep lessons without changing production navigation.
fn seed_before(v: &mut Hall, key: &str, plan: bool) {
    assert!(home().join(".test-profile").is_file());
    let (m, _, _, l) = v.lib.lookup(key).unwrap();
    if plan && study::route(&v.lib).any(|(p, s)| p.id == m.id && s.id == l.id) {
        for (path, step) in study::route(&v.lib).take_while(|(p, s)| p.id != m.id || s.id != l.id) {
            v.p.completed.insert(path.credit(step), today());
        }
    } else {
        for step in m.ordered().take_while(|s| s.id != l.id) {
            v.p.completed.insert(m.credit(step), today());
        }
    }
}

// Legacy exercise fixtures opt in to all official paths through the same
// verified installer. A fresh Marketplace drill always starts with zero paths.
pub(super) fn install_fixtures() {
    let Ok(mode) = std::env::var("HALL_PASS_SMOKE") else {
        return;
    };
    assert!(home().join(".test-profile").is_file() && remote().is_none() && offline());
    if mode == "marketplace" {
        return;
    }
    let catalog = Registry::sync().expect("linked Marketplace");
    for entry in catalog.entries.iter().filter(|e| e.official()) {
        let lib = Library::scan();
        if !lib.origins.contains_key(&entry.id) {
            lib.install_listing(&local(), entry, &entry.fetch_current().unwrap())
                .unwrap();
        }
    }
}

pub(super) fn start(w: &Window, cx: &mut Cx) {
    assert!(home().join(".test-profile").is_file() && remote().is_none() && offline());
    let mode = std::env::var("HALL_PASS_SMOKE").unwrap_or_default();
    if matches!(mode.as_str(), "cloud" | "cloud-reveal") {
        return cx.spawn_in(w, cloud::check_refresh).detach();
    }
    if mode == "marketplace" {
        return cx.spawn_in(w, marketplace_check::run).detach();
    }
    #[cfg(target_os = "macos")]
    if mode == "mac-studio" {
        return mac_studio::start(w, cx);
    }
    if mode == "quests" {
        return quests::start(w, cx);
    }
    if mode == "wisp" {
        return companion::start(w, cx);
    }
    if mode == "music" {
        return player::start(w, cx);
    }
    if mode == "navigation" {
        return flow::start(w, cx);
    }
    #[cfg(target_os = "macos")]
    if mode == "energy" {
        return cx.spawn_in(w, energy::run).detach();
    }
    if mode == "ambient" {
        return lighting::start(w, cx);
    }
    if mode == "resize" {
        return resize::start(w, cx);
    }
    if mode == "appearance" {
        return display::start(w, cx);
    }
    if matches!(mode.as_str(), "engineering" | "academy" | "all") {
        return engineering::start(w, cx, mode != "engineering");
    }
    cx.spawn_in(w, async move |this, cx| {
        let key = "org.demo.intervals/elapsed";
        let restarting = home().join("restart").exists();
        let pages = if restarting {
            vec!["retained", "profile", "market", "awards"]
        } else {
            vec![
                "home",
                "first",
                "hash-run",
                "courses",
                "practice",
                "code",
                "run",
                "failed-submission",
                "edit",
                "correct",
                "market",
                "install",
                "example",
                "import",
                "wrong",
                "right",
                "submit",
                "indexed",
                "removed",
                "field0",
                "field1",
                "field2",
                "field3",
                "field4",
                "field5",
                "field6",
                "field7",
                "restored-code",
                "level-up",
                "music",
                "repeat",
                "profile",
                "awards",
            ]
        };
        for page in pages {
            cx.background_executor()
                .timer(Duration::from_millis(200))
                .await;
            cx.update(|w, cx| {
                this.update(cx, |v, cx| match page {
                    "home" => {
                        assert_eq!(v.p.xp(), 0);
                        assert_eq!(v.p.in_plan, !cfg!(target_os = "macos"));
                        assert_eq!(v.lib.next(&v.p).as_ref(), v.plan_queue().first());
                    }
                    "first" => {
                        v.act(Act::Go(Page::Paths), w, cx);
                        let key = "org.hallpass.chain/foundations-digital-fingerprints";
                        v.act(Act::Go(Page::Study(key.into())), w, cx);
                        #[cfg(target_os = "macos")]
                        v.act(Act::LessonStage(mac::Stage::Exercise), w, cx);
                        assert!(!v.p.in_plan);
                    }
                    "hash-run" => {
                        v.act(Act::Input("Hall PasS".into()), w, cx);
                        v.act(Act::Run(false), w, cx)
                    }
                    "courses" => {
                        assert!(v.report.as_ref().unwrap().0.pass);
                        v.act(Act::Go(Page::Courses), w, cx)
                    }
                    "practice" => v.act(Act::Go(Page::Practice), w, cx),
                    "code" => {
                        let locked = "org.hallpass.chain/chain-receipt-make-a-leaf";
                        let active = v.p.active.clone();
                        v.act(Act::Go(Page::Study(locked.into())), w, cx);
                        assert_eq!(v.page, Page::Practice);
                        assert_eq!(active, v.p.active);
                        assert!(v.p.practice_origin.is_none() && v.msg.contains("Locked"));
                        seed_before(v, locked, false);
                        let k = v
                            .filtered(cx)
                            .into_iter()
                            .find(|k| k == "org.hallpass.chain/chain-receipt-make-a-leaf")
                            .unwrap();
                        v.act(Act::Go(Page::Study(k)), w, cx);
                        #[cfg(target_os = "macos")]
                        v.act(Act::LessonStage(mac::Stage::Exercise), w, cx);
                    }
                    "run" => v.act(Act::Run(false), w, cx),
                    "failed-submission" => {
                        assert_eq!(v.p.xp(), 0);
                        assert!(v.p.history.is_empty());
                        let report = &v.report.as_ref().unwrap().0;
                        assert!(!report.pass && report.comparison.is_some());
                        v.act(Act::Run(true), w, cx)
                    }
                    "edit" => {
                        assert_eq!(v.p.history.len(), 1);
                        assert!(v.celebration.is_none());
                        assert!(!v.report.as_ref().unwrap().0.pass);
                        let solution = v
                            .lib
                            .lookup(&v.p.active)
                            .unwrap()
                            .3
                            .exercise
                            .solution
                            .clone();
                        v.editor.update(cx, |s, cx| s.replace_all(solution, w, cx))
                    }
                    "correct" => v.act(Act::Run(false), w, cx),
                    "market" => {
                        if !restarting {
                            assert!(v.report.as_ref().unwrap().0.pass)
                        }
                        v.act(Act::Go(Page::Shop), w, cx)
                    }
                    "install" => {
                        let checksum = v
                            .catalog
                            .entries
                            .iter()
                            .find(|e| e.id == "edu.fieldnotes")
                            .unwrap()
                            .sha256
                            .clone();
                        v.act(Act::Install(checksum), w, cx);
                    }
                    "example" => {
                        let m = v
                            .lib
                            .modules
                            .iter()
                            .find(|m| m.id == "edu.fieldnotes")
                            .expect("marketplace install");
                        v.act(Act::Go(Page::Study(m.uid(m.path()[0]))), w, cx)
                    }
                    "import" => {
                        v.install(read(&home().join("demo.json")));
                        assert!(v.lib.lookup(key).is_some());
                        v.act(Act::Go(Page::Study(key.into())), w, cx);
                        #[cfg(target_os = "macos")]
                        v.act(Act::LessonStage(mac::Stage::Exercise), w, cx);
                        v.act(Act::Bookmark, w, cx);
                        v.notes
                            .update(cx, |s, cx| s.replace_all("Five gaps", w, cx))
                    }
                    "wrong" => {
                        v.act(Act::Input("30".into()), w, cx);
                        v.act(Act::Run(true), w, cx)
                    }
                    "right" => {
                        assert_eq!(v.p.xp(), 0);
                        assert_eq!(v.p.history.len(), 2);
                        v.act(Act::Input("25".into()), w, cx);
                        v.act(Act::Run(false), w, cx)
                    }
                    "submit" => {
                        assert!(v.report.as_ref().unwrap().0.pass);
                        assert_eq!(v.p.xp(), 0);
                        v.act(Act::Run(true), w, cx);
                        std::fs::write(
                            local().join("drop.json"),
                            include_bytes!("../../templates/starter.json"),
                        )
                        .unwrap();
                        std::fs::write(local().join("broken.json"), "{").unwrap();
                    }
                    "indexed" => {
                        assert!(v.lib.lookup("example.readings/elapsed").is_some());
                        assert_eq!(v.lib.errors.len(), 1);
                        assert_eq!(v.page, Page::Study(key.into()));
                        std::fs::remove_file(local().join("drop.json")).unwrap();
                        std::fs::remove_file(local().join("broken.json")).unwrap()
                    }
                    "removed" => {
                        assert!(v.lib.errors.is_empty());
                        assert!(v.lib.lookup("example.readings/elapsed").is_none())
                    }
                    field if field.starts_with("field") => {
                        let position = field[5..].parse::<usize>().unwrap();
                        let m = v
                            .lib
                            .modules
                            .iter()
                            .find(|m| m.id == "edu.fieldnotes")
                            .unwrap();
                        let step = m.path()[position];
                        let answer = step.exercise.solution.clone();
                        let code = step.exercise.code();
                        v.act(Act::Go(Page::Study(m.uid(step))), w, cx);
                        #[cfg(target_os = "macos")]
                        v.act(Act::LessonStage(mac::Stage::Exercise), w, cx);
                        if code {
                            v.editor.update(cx, |s, cx| s.set_value(answer, w, cx));
                        } else {
                            v.act(Act::Input(answer), w, cx);
                        }
                        v.act(Act::Run(true), w, cx);
                    }
                    "restored-code" => {
                        assert_eq!(v.p.xp(), 145);
                        assert_eq!(v.p.level(), 1);
                        assert_eq!(v.p.projects.len(), 1);
                        assert_eq!(v.p.courses.len(), 2);
                        let id = "org.hallpass.chain/chain-receipt-make-a-leaf";
                        let solution = v.lib.lookup(id).unwrap().3.exercise.solution.clone();
                        v.act(Act::Go(Page::Study(id.into())), w, cx);
                        #[cfg(target_os = "macos")]
                        v.act(Act::LessonStage(mac::Stage::Exercise), w, cx);
                        assert_eq!(v.editor.read(cx).value().to_string(), solution);
                    }
                    "level-up" => v.act(Act::Run(true), w, cx),
                    "music" => {
                        assert_eq!(v.celebration.as_ref().unwrap().receipt().count(), 3);
                        v.act(Act::Solution, w, cx);
                        assert!(v.show_solution);
                        v.act(Act::Solution, w, cx);
                        v.act(Act::Music(music::Control::Panel), w, cx);
                        assert!(v.player.open);
                    }
                    "repeat" => {
                        assert!(!v.player.open);
                        assert_eq!(v.p.level(), 2);
                        assert_eq!(v.p.xp(), 175);
                        assert!(v.celebration.is_some());
                        v.act(Act::Run(true), w, cx)
                    }
                    "profile" => {
                        assert_eq!(v.p.xp(), 175);
                        assert!(v.celebration.is_none());
                        assert_eq!(v.p.completed.len(), 32 + 10);
                        assert!(achievements::Achievements::from_profile(&v.p).earned() >= 6);
                        v.act(Act::Go(Page::Profile), w, cx);
                    }
                    "retained" => {
                        assert_eq!(v.p.xp(), 175);
                        assert_eq!(v.p.level(), 2);
                        assert_eq!(v.p.projects.len(), 1);
                        assert_eq!(v.p.courses.len(), 4);
                        assert!(v.p.bookmarks.contains(key));
                        assert_eq!(v.p.notes[key], "Five gaps");
                        assert_eq!(v.p.history.len(), 13);
                        assert_eq!(v.p.drafts["org.demo.intervals/exercise/count-gaps"], "25");
                        assert!(v.p.credentials.contains_key("org.demo.intervals"));
                        assert!(v.lib.lookup(key).is_some());
                    }
                    "awards" => v.act(Act::Go(Page::Awards), w, cx),
                    _ => unreachable!(),
                })
                .unwrap()
            })
            .unwrap();
            for _ in 0..120 {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                if !this
                    .update(cx, |s, _| s.busy || s.installing.is_some())
                    .unwrap()
                {
                    break;
                }
            }
            if page == "level-up" {
                cx.background_executor()
                    .timer(Duration::from_millis(710))
                    .await;
            }
            cx.update(|w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
                w.render_to_image()
                    .unwrap()
                    .save(home().join(format!("{page}.png")))
                    .unwrap();
            })
            .unwrap();
            if std::env::var_os("HALL_PASS_COMPACT").is_some() {
                if page == "home" {
                    let center = companion::locate("Wisp");
                    cx.update(|w, _| {
                        let size = w.viewport_size();
                        assert!(center.x > size.width - px(viewport().gutter()));
                        assert!(center.y < size.height - px(layout::STUDY_BAR));
                    })
                    .unwrap();
                }
                if page == "failed-submission" {
                    let draft = cx
                        .update(|w, cx| {
                            for action in ["Retry edit", "Retry hint"] {
                                let center = companion::locate(action);
                                assert!(
                                    center.y + px(layout::ACTION / 2.)
                                        <= w.viewport_size().height - px(layout::STUDY_BAR),
                                    "{action} below fold"
                                );
                            }
                            this.update(cx, |h, cx| {
                                let e = &h.lib.lookup(&h.p.active).unwrap().3.exercise;
                                assert!(h.on_results_tab(e));
                                h.editor.read(cx).value().to_string()
                            })
                            .unwrap()
                        })
                        .unwrap();
                    companion::click(cx, "Retry edit");
                    engineering::capture(cx, "retry-editor").await;
                    cx.update(|w, cx| {
                        this.update(cx, |h, cx| {
                            assert_eq!(h.tab, 0);
                            assert!(h.editor.read(cx).focus_handle(cx).is_focused(w));
                            assert_eq!(h.editor.read(cx).value().as_str(), draft);
                            assert_eq!(h.p.history.len(), 1);
                        })
                        .unwrap()
                    })
                    .unwrap();
                }
            }
            if page == "music" {
                display::key(cx, "escape");
            }
            println!("verified {page}");
            if restarting && page == "awards" {
                check_medal(cx).await;
                cx.update(|w, cx| {
                    this.update(cx, |v, cx| v.act(Act::Go(Page::Certificates), w, cx))
                        .unwrap()
                })
                .unwrap();
                // The first draw starts the thumbnail workers. Drive frames while
                // waiting for their buttons even if macOS pauses window redraws.
                for _ in 0..30 {
                    cx.update(|w, cx| w.draw(cx).clear(cx)).unwrap();
                    if CERT_PREVIEW.get().is_some() {
                        break;
                    }
                    cx.background_executor()
                        .timer(Duration::from_millis(50))
                        .await;
                }
                engineering::capture(cx, "certificates").await;
                for open in [true, false] {
                    let (button, expanded) =
                        CERT_PREVIEW.get().expect("certificate preview button");
                    assert_ne!(expanded, open);
                    let delta = cx
                        .update(|w, _| {
                            button
                                - point(w.viewport_size().width / 2., w.viewport_size().height / 2.)
                        })
                        .unwrap();
                    display::click(cx, delta.x.into(), delta.y.into());
                    cx.update(|w, cx| w.draw(cx).clear(cx)).unwrap();
                    cx.background_executor()
                        .timer(Duration::from_millis(effect::REVEAL_MS))
                        .await;
                    engineering::capture(
                        cx,
                        if open {
                            "certificate-preview"
                        } else {
                            "certificate-closed"
                        },
                    )
                    .await;
                    assert_eq!(CERT_PREVIEW.get().unwrap().1, open);
                }
                println!("verified certificate preview and dismissal");
            }
            if matches!(page, "submit" | "indexed") {
                cx.background_executor()
                    .timer(Duration::from_millis(2300))
                    .await;
            }
        }
        std::fs::write(
            home().join(if restarting { "complete" } else { "restart" }),
            "ok",
        )
        .unwrap();
        cx.update(|_, cx| cx.quit()).unwrap();
    })
    .detach()
}
