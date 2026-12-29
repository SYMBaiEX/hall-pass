//! Time real renderer ticks separately from optional app-only frame readback.
use super::*;
use ambient::{Glow, Intensity};
use appearance::{Change, Scheme};
use std::time::Instant;

async fn wait(cx: &AsyncWindowContext, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
}

// The recording drives the native views. Progress events use a disposable
// profile, with no changes to the learner's own submissions or preferences.
fn interaction(frame: usize, this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    let key = |cx: &mut AsyncWindowContext, name| display::key(cx, name);
    match frame {
        10 => key(cx, "tab"),
        17 => key(
            cx,
            if cfg!(target_os = "macos") {
                "cmd-k"
            } else {
                "ctrl-k"
            },
        ),
        37 => key(cx, "down"),
        50 => key(cx, "escape"),
        22 | 25 | 28 | 32 | 54 | 69 | 83 | 97 | 111 | 127 | 148 | 167 | 185 | 204 | 220 => {
            cx.update(|w, cx| {
                this.update(cx, |v, cx| match frame {
                    22 | 25 | 28 | 32 => {
                        let q = match frame {
                            22 => "bin",
                            25 => "binary",
                            28 => "binary se",
                            _ => "binary search",
                        };
                        v.finder.input.update(cx, |s, cx| s.set_value(q, w, cx));
                    }
                    54 => w.simulate_mouse_move(point(px(130.), px(377.)), cx),
                    69 | 83 | 97 | 111 => {
                        let id = v.lib.next(&v.p).unwrap();
                        let (m, _, _, l) = v.lib.lookup(&id).unwrap();
                        v.p.submit(m, l, true, today());
                        cx.notify();
                    }
                    127 => v.act(Act::Overview(1), w, cx),
                    148 => v.act(Act::Overview(2), w, cx),
                    167 => v.act(Act::Overview(0), w, cx),
                    185 => v.act(Act::Go(Page::Awards), w, cx),
                    204 => w.simulate_mouse_move(MEDAL.get().unwrap().0, cx),
                    220 => w.simulate_mouse_move(point(px(2.), px(2.)), cx),
                    _ => unreachable!(),
                })
                .unwrap()
            })
            .unwrap();
        }
        _ => {}
    }
}
// Each path's opening lesson is available without seeding credit. The first
// submission earns a multi-medal receipt, the second earns only XP.
fn rewards(frame: usize, this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    if !matches!(frame, 6 | 18 | 32 | 172 | 182 | 195 | 224) {
        return;
    }
    cx.update(|w, cx| {
        this.update(cx, |v, cx| match frame {
            6 | 172 => {
                if frame == 172 {
                    assert_eq!(v.celebration.as_ref().unwrap().receipt().count(), 3)
                }
                let id = if frame == 6 {
                    "org.hallpass.web/python-hello-night-shift"
                } else {
                    "org.hallpass.general/ge01-arithmetic-with-meaning"
                };
                let answer = v.lib.lookup(id).unwrap().3.exercise.solution.clone();
                v.act(Act::Go(Page::Study(id.into())), w, cx);
                assert_eq!(v.page, Page::Study(id.into()));
                #[cfg(target_os = "macos")]
                v.act(Act::LessonStage(mac::Stage::Exercise), w, cx);
                if frame == 6 {
                    v.editor.update(cx, |e, cx| e.replace_all(answer, w, cx));
                } else {
                    v.act(Act::Input(answer), w, cx);
                }
            }
            18 | 182 => v.act(Act::ToggleSidebar, w, cx),
            32 | 195 => v.act(Act::Run(true), w, cx),
            224 => v.act(Act::Music(music::Control::Panel), w, cx),
            _ => unreachable!(),
        })
        .unwrap()
    })
    .unwrap();
}

// Use the same input, Return handler and animation clock as the workspace.
fn guide_chat(frame: usize, this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    if frame == 0 {
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                v.act(Act::Go(Page::Guide), w, cx);
                v.act(Act::Chat(wisp::Choice::Save), w, cx);
            })
            .unwrap()
        })
        .unwrap();
        return;
    }
    for (start, text) in [
        (10, "Hi Wisp!"),
        (55, "Quiz me"),
        (104, "I'm stuck"),
        (165, "16"),
        (205, "Thanks!"),
    ] {
        if frame == start + text.len() + 3 {
            display::key(cx, "enter");
        } else if (start..start + text.len()).contains(&frame) {
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    v.chat.composer.update(cx, |field, cx| {
                        field.focus(w, cx);
                        field.set_value(&text[..=frame - start], w, cx);
                    });
                })
                .unwrap()
            })
            .unwrap();
        }
    }
}

async fn record(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext, mode: &str) {
    let interactive = matches!(mode, "interactions" | "rewards" | "guide-chat");
    let directory = home().join("frames");
    std::fs::create_dir(&directory).unwrap();
    let mut pending = Vec::new();
    let mut times = String::new();
    // The other recordings keep their existing event schedule. Sample
    // between Guide inputs to capture the fast glyph and flight motion.
    let samples = if mode == "guide-chat" {
        match std::env::var("HALL_PASS_GUIDE_FPS").as_deref() {
            Ok("60") => 5,
            Ok("36") => 3,
            Ok("12") => 1,
            _ => 2,
        }
    } else {
        1
    };
    let rate = 12 * samples;
    std::fs::write(directory.join("fps"), rate.to_string()).unwrap();
    let start = Instant::now();
    for i in 0..240 * samples {
        let due = Duration::from_secs_f64(i as f64 / rate as f64);
        cx.background_executor()
            .timer(due.saturating_sub(start.elapsed()))
            .await;
        match mode {
            "interactions" => interaction(i, this, cx),
            "guide-chat" if i % samples == 0 => guide_chat(i / samples, this, cx),
            "rewards" => rewards(i, this, cx),
            _ => {}
        }
        let frame = cx
            .update(|w, cx| {
                if interactive {
                    w.draw(cx).clear(cx);
                }
                w.render_to_image().unwrap()
            })
            .unwrap();
        times.push_str(&format!("{i},{}\n", start.elapsed().as_millis()));
        let path = directory.join(format!("{i:04}.png"));
        pending.push(
            cx.background_executor()
                .spawn(async move { frame.save(path).unwrap() }),
        );
        if pending.len() >= 6 {
            pending.remove(0).await;
        }
    }
    for task in pending {
        task.await;
    }
    std::fs::write(directory.join("timestamps.csv"), times).unwrap();
    println!("{} frames in {:?}", 240 * samples, start.elapsed());
}

pub(super) fn start(w: &Window, cx: &mut Cx) {
    cx.spawn_in(w, run).detach()
}
#[cfg(target_os = "macos")]
fn cpu_seconds() -> f64 {
    unsafe extern "C" {
        fn hp_cpu_seconds() -> f64;
    }
    // SAFETY: no arguments or borrowed memory, returns the process clock in seconds.
    unsafe { hp_cpu_seconds() }
}
async fn run(this: WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    let act = |cx: &mut AsyncWindowContext, a| {
        cx.update(|w, cx| this.update(cx, |v, cx| v.act(a, w, cx)).unwrap())
            .unwrap()
    };
    let guide_page = std::env::var_os("HALL_PASS_GUIDE_PAGE_BENCH").is_some();
    if guide_page {
        act(cx, Act::Go(Page::Guide));
        act(cx, Act::Chat(wisp::Choice::Save));
    }
    let original = look();
    assert!(original.glow().enabled);
    let reduced = cx.update(|_, cx| cx.reduce_motion()).unwrap();
    let mut runs = vec![
        (480., 440., original.crew),
        (1030., 640., original.crew),
        (1320., 890., original.crew),
    ];
    if std::env::var_os("HALL_PASS_CREW_BENCH").is_some() {
        runs.extend(
            wisp::Character::ALL
                .iter()
                .skip(1)
                .map(|&id| (1320., 890., original.crew.pick(id))),
        );
    }
    for (width, height, crew) in runs {
        if crew != look().crew {
            act(
                cx,
                Act::Settings(Change::Apply(appearance::Appearance { crew, ..original })),
            );
        }
        if guide_page && std::env::var_os("HALL_PASS_CHAT_BENCH").is_some() {
            for _ in 0..25 {
                act(cx, Act::Chat(wisp::Choice::Next));
                act(cx, Act::Chat(wisp::Choice::Progress));
            }
            wait(cx, 3150).await;
        }
        cx.update(|w, _| w.resize(size(px(width), px(height))))
            .unwrap();
        // Both short Home windows use the parked orb. Let the move
        // between its footer and side positions finish before sampling.
        let parked = !guide_page && height < layout::COMPACT_HEIGHT;
        wait(cx, if parked { 950 } else { 450 }).await;
        let dock = parked.then(|| companion::locate(crew.selected.name()));
        let refresh = cx.update(|w, cx| w.refresh_interval(cx)).unwrap();
        METAL_FRAMES.set(0);
        WISP_FRAMES.set(0);
        WISP_COST.set(Duration::ZERO);
        let before = (MOTION.get(), FOREGROUND.get());
        let start = Instant::now();
        #[cfg(target_os = "macos")]
        let cpu = cpu_seconds();
        wait(cx, 2000).await;
        let active = cx
            .update(|w, _| w.is_window_active() && w.is_visible())
            .unwrap();
        let (ticks, content) = (MOTION.get() - before.0, FOREGROUND.get() - before.1);
        println!(
            "{width}x{height} active={active} reduced={reduced} in {:?} moving={ticks} foreground={content}",
            start.elapsed()
        );
        let elapsed = start.elapsed().as_secs_f64();
        #[cfg(target_os = "macos")]
        println!(
            "process CPU {:.1}% of one core",
            100. * (cpu_seconds() - cpu) / elapsed
        );
        let frames = WISP_FRAMES.get();
        println!(
            "{} metal={}/{} refresh={refresh:?} stage={:.1}/s guide={:.1}/s render={:.2}ms/frame",
            crew.selected.name(),
            METAL_FRAMES.get(),
            frames,
            ticks as f64 / elapsed,
            frames as f64 / elapsed,
            1000. * WISP_COST.get().as_secs_f64() / frames.max(1) as f64
        );
        if reduced {
            assert_eq!(ticks, 0)
        } else if active {
            // Use the actual attachment. A failed native light still needs
            // GPUI ticks, even if the portrait is parked or on its own layer.
            #[cfg(target_os = "macos")]
            let native = energy::lights().0 == 1;
            #[cfg(not(target_os = "macos"))]
            let native = false;
            if !native {
                assert!(ticks > 0, "GPUI lighting stopped");
            }
            if let Some(at) = dock {
                let drift = companion::locate(crew.selected.name()) - at;
                // The spring can retain a fractional point of settling error.
                assert!(
                    drift.x.abs() < px(0.5) && drift.y.abs() < px(0.5),
                    "Moving dock {drift:?}"
                );
                assert_eq!(frames, 0, "A rested orb should reuse its texture");
            } else {
                assert!(
                    frames > 0,
                    "An active guide must animate with the background"
                );
            }
        }
    }
    if guide_page {
        act(cx, Act::Go(Page::Home));
    }
    if look() != original {
        act(cx, Act::Settings(Change::Apply(original)));
    }
    if std::env::var_os("HALL_PASS_RECORD").is_some() {
        assert!(!reduced && cx.update(|w, _| w.is_window_active()).unwrap());
        let mode = std::env::var("HALL_PASS_RECORD").unwrap();
        record(&this, cx, &mode).await;
        if mode == "guide-chat" {
            this.update(cx, |v, _| assert_eq!(v.chat.topic, wisp::Choice::Thanks))
                .unwrap();
            std::fs::write(home().join("complete"), "guide-chat").unwrap();
            cx.update(|_, cx| cx.quit()).unwrap();
            return;
        }
        if mode == "rewards" {
            this.update(cx, |v, _| {
                assert_eq!(v.p.completed.len(), 2);
                assert_eq!(v.celebration.as_ref().unwrap().receipt().count(), 0);
                assert!(v.player.open);
            })
            .unwrap();
            std::fs::write(home().join("complete"), "rewards").unwrap();
            cx.update(|_, cx| cx.quit()).unwrap();
            return;
        }
        if mode == "interactions" {
            this.update(cx, |v, _| {
                assert_eq!(v.page, Page::Awards);
                assert_eq!(v.p.completed.len(), 4);
            })
            .unwrap();
            std::fs::write(home().join("complete"), "interactions").unwrap();
            cx.update(|_, cx| cx.quit()).unwrap();
            return;
        }
    }
    for (level, name) in [
        (Intensity::Low, "low"),
        (Intensity::Medium, "medium"),
        (Intensity::High, "high"),
    ] {
        let g = Glow {
            animate: false,
            intensity: level,
            ..original.glow()
        };
        act(cx, Act::Settings(Change::Apply(original.with_glow(g))));
        engineering::capture(cx, name).await;
        let n = MOTION.get();
        wait(cx, 360).await;
        assert_eq!(MOTION.get(), n);
    }
    act(cx, Act::Motion);
    act(cx, Act::Settings(Change::Apply(original)));
    engineering::capture(cx, "still").await;
    let n = MOTION.get();
    let resting = WISP_FRAMES.get();
    wait(cx, 500).await;
    assert_eq!(WISP_FRAMES.get(), resting, "Reduced motion must stop Wisp");
    assert_eq!(MOTION.get(), n);
    act(cx, Act::Motion);
    wait(cx, 450).await;
    if !reduced && cx.update(|w, _| w.is_window_active()).unwrap() {
        assert!(MOTION.get() > n);
    }
    act(
        cx,
        Act::Settings(Change::Apply(original.with_glow(Glow {
            enabled: false,
            ..original.glow()
        }))),
    );
    wait(cx, 200).await;
    let n = MOTION.get();
    let before = WISP_FRAMES.get();
    wait(cx, 350).await;
    if !reduced
        && cx
            .update(|w, _| w.is_window_active() && w.is_visible())
            .unwrap()
    {
        assert!(
            WISP_FRAMES.get() > before,
            "Wisp must animate on a static theme"
        );
    }
    assert_eq!(MOTION.get(), n);
    for scheme in Scheme::ALL {
        let a = appearance::Appearance { scheme, ..original };
        let g = Glow {
            enabled: true,
            animate: false,
            intensity: Intensity::High,
            ..a.glow()
        };
        act(cx, Act::Settings(Change::Apply(a.with_glow(g))));
        engineering::capture(cx, &format!("{}-high", scheme.label())).await;
    }
    std::fs::write(home().join("complete"), "ambient").unwrap();
    cx.update(|_, cx| cx.quit()).unwrap();
}
