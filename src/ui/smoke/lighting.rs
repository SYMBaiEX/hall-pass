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
// Two real submissions on a fresh profile. The first earns three medals and
// the second earns only XP. The player stays disconnected throughout.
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
                    "org.hallpass.cs/cs05-probe-film"
                } else {
                    "org.hallpass.chain/chain-receipt-make-a-leaf"
                };
                let answer = v.lib.lookup(id).unwrap().3.exercise.solution.clone();
                v.act(Act::Go(Page::Study(id.into())), w, cx);
                v.editor.update(cx, |e, cx| e.replace_all(answer, w, cx));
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

async fn record(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext, mode: &str) {
    let interactive = matches!(mode, "interactions" | "rewards");
    let directory = home().join("frames");
    std::fs::create_dir(&directory).unwrap();
    let mut pending = Vec::new();
    let mut times = String::new();
    let start = Instant::now();
    for i in 0..240 {
        let due = Duration::from_secs_f64(i as f64 / 12.);
        cx.background_executor()
            .timer(due.saturating_sub(start.elapsed()))
            .await;
        match mode {
            "interactions" => interaction(i, this, cx),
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
    println!("240 frames in {:?}", start.elapsed());
}

pub(super) fn start(w: &Window, cx: &mut Cx) {
    cx.spawn_in(w, run).detach()
}
async fn run(this: WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    let act = |cx: &mut AsyncWindowContext, a| {
        cx.update(|w, cx| this.update(cx, |v, cx| v.act(a, w, cx)).unwrap())
            .unwrap()
    };
    let original = look();
    assert!(original.glow().enabled);
    let reduced = cx.update(|_, cx| cx.reduce_motion()).unwrap();
    for (width, height) in [(480., 440.), (1030., 640.), (1320., 890.)] {
        cx.update(|w, _| w.resize(size(px(width), px(height))))
            .unwrap();
        wait(cx, 450).await;
        let before = (MOTION.get(), FOREGROUND.get());
        let start = Instant::now();
        wait(cx, 2000).await;
        let active = cx
            .update(|w, _| w.is_window_active() && w.is_visible())
            .unwrap();
        let (ticks, content) = (MOTION.get() - before.0, FOREGROUND.get() - before.1);
        println!(
            "{width}x{height} active={active} reduced={reduced} in {:?} moving={ticks} foreground={content}",
            start.elapsed()
        );
        if reduced {
            assert_eq!(ticks, 0)
        } else if active {
            assert!(ticks > 0);
        }
    }
    if std::env::var_os("HALL_PASS_RECORD").is_some() {
        assert!(!reduced && cx.update(|w, _| w.is_window_active()).unwrap());
        let mode = std::env::var("HALL_PASS_RECORD").unwrap();
        record(&this, cx, &mode).await;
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
    wait(cx, 500).await;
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
    wait(cx, 350).await;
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
