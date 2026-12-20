//! Exercise live theme changes in an existing session and a cold process.
use super::engineering::capture;
use super::*;
use crate::ui::appearance::{Appearance, Change, Scheme, Style};

pub(super) fn key(cx: &mut AsyncWindowContext, key: &'static str) {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        // GPUI simulates the press and text input, but focused buttons
        // activate on release, as they do for a physical keyboard.
        let keystroke = Keystroke::parse(key).unwrap();
        w.dispatch_keystroke(keystroke.clone(), cx);
        w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
    })
    .unwrap()
}
// Exercise hit testing through the scrim, without moving the desktop pointer.
pub(super) fn click(cx: &mut AsyncWindowContext, dx: f32, dy: f32) {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let size = w.viewport_size();
        let position = point(size.width / 2. + px(dx), size.height / 2. + px(dy));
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
// Check the composited Home frame as well as the selected settings. A stale
// cached layer can keep the previous palette even when look() is correct.
fn check_home_surface(name: &str, scheme: Scheme) {
    let frame = image::open(home().join(format!("{name}.png")))
        .unwrap()
        .into_rgb8();
    // Broad ranges tolerate material gradients, display scale and animation.
    let matching = frame
        .pixels()
        .step_by(17)
        .filter(|pixel| {
            let [r, g, b] = pixel.0;
            match scheme {
                Scheme::Default => r < 50 && r.abs_diff(g) <= 2 && r.abs_diff(b) <= 2,
                Scheme::Grove => g < 80 && g > r.saturating_add(10) && g.abs_diff(b) < 10,
                _ => unreachable!(),
            }
        })
        .count();
    let samples = frame.pixels().len().div_ceil(17);
    assert!(
        matching * 2 > samples,
        "{name}: only {matching}/{samples} pixels match {scheme:?}"
    );
}

const NOTE: &str = "# Hello from the offline editor\nprint(7)";
fn custom() -> Appearance {
    let mut backgrounds = ambient::Backgrounds::default();
    backgrounds.set(
        Scheme::Default,
        ambient::Glow {
            enabled: true,
            color: Some(54621),
            intensity: ambient::Intensity::High,
            animate: false,
            speed: ambient::Speed::Brisk,
        },
    );
    Appearance {
        scheme: Scheme::Glacier,
        corners: appearance::Corners::Square,
        style: Style::Studio,
        texture: false,
        backgrounds,
        reverse: true,
        editor: 16,
        reading: 56,
        compact: true,
        accent: Some(54621),
        leading: 180,
        primers: false,
        serif: true,
        chapters: 2,
        rewards: false,
        overview: false,
        sidebar_collapsed: true,
        wisp: false,
        guide_muted: false,
        crew: wisp::Crew::default()
            .pick(wisp::Character::Sol)
            .dyed(Some(0x9944ee)),
        xp_bar: false,
        dots: false,
    }
}
pub(super) fn start(w: &Window, cx: &mut Cx) {
    cx.spawn_in(w, exercise_display).detach();
}
async fn check_locked_chapter(this: &WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    let (expected, active, trail) = this
        .update(cx, |h, cx| {
            assert!(h.page == Page::Home && h.msg.is_empty());
            let key = h.lib.next(&h.p).unwrap();
            let (_, _, _, first) = h.lib.lookup(&key).unwrap();
            cx.notify();
            (
                format!("Locked · Complete “{}” first.", first.title),
                h.p.active.clone(),
                h.trail.len(),
            )
        })
        .unwrap();
    let offset = cx
        .update(|w, cx| {
            w.draw(cx).clear(cx);
            let center = w.viewport_size().map(|side| side / 2.);
            let target = dashboard::LOCKED_CHAPTER
                .get()
                .expect("second chapter is locked");
            // Bring the chapter into view even when the compact window stacks cards.
            this.update(cx, |h, cx| {
                h.scroll
                    .set_offset(point(px(0.), (center.height - target.y).min(px(0.))));
                cx.notify();
            })
            .unwrap();
            w.draw(cx).clear(cx);
            dashboard::LOCKED_CHAPTER.get().unwrap() - point(center.width, center.height)
        })
        .unwrap();
    click(cx, offset.x.into(), offset.y.into());
    capture(cx, "locked-chapter").await;
    cx.update(|w, cx| {
        this.update(cx, |h, cx| {
            assert!(h.page == Page::Home);
            assert_eq!(h.msg, expected);
            assert_eq!(h.p.active, active);
            assert_eq!(h.trail.len(), trail);
            h.act(Act::Dismiss, w, cx);
            assert!(h.msg.is_empty() && h.page == Page::Home);
            // The next fixture replaces the focused chapter with another course.
            w.focus(&h.focus, cx);
            h.scroll.set_offset(Default::default());
            cx.notify();
        })
        .unwrap()
    })
    .unwrap();
}

async fn exercise_display(this: WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    let restarting = home().join("restart").exists();
    let act = |cx: &mut AsyncWindowContext, a: Act| {
        cx.update(|w, cx| this.update(cx, |v, cx| v.act(a, w, cx)).unwrap())
            .unwrap();
    };
    if !restarting {
        check_locked_chapter(&this, cx).await;
    }
    let lesson = this
        .update(cx, |v, _| {
            assert_eq!(v.p.xp(), 0);
            assert_eq!(v.plan_queue().len(), 751);
            assert_eq!(
                v.settings.a,
                if restarting {
                    custom()
                } else {
                    Appearance::default()
                }
            );
            assert_eq!(look(), v.settings.a);
            let key = v.plan_queue()[277].clone();
            seed_before(v, &key, true);
            key
        })
        .unwrap();
    if restarting {
        capture(cx, "restored-theme").await;
        act(cx, Act::Go(Page::Study(lesson.clone())));
        this.update(cx, |v, cx| {
            assert_eq!(v.editor.read(cx).value().as_str(), NOTE);
            assert!(v.p.large && v.p.reduce_motion);
        })
        .unwrap();
        capture(cx, "restored-workspace").await;
        act(cx, Act::Settings(Change::Toggle));
        act(cx, Act::Settings(Change::Reset));
        assert_eq!(look(), Appearance::default());
        this.update(cx, |v, cx| {
            assert!(!v.p.large && !v.p.reduce_motion);
            assert_eq!(v.editor.read(cx).value().as_str(), NOTE);
        })
        .unwrap();
    } else {
        capture(cx, "original").await;
        check_home_surface("original", Scheme::Default);
        for (scheme, name) in [
            (Scheme::Grove, "evergreen-home"),
            (Scheme::Default, "default-home"),
        ] {
            act(
                cx,
                Act::Settings(Change::Apply(Appearance { scheme, ..look() })),
            );
            capture(cx, name).await;
            check_home_surface(name, scheme);
        }
        insignia::collection_sheet();
        for (tab, name) in [(1, "path-tab"), (2, "reward-tab")] {
            act(cx, Act::Overview(tab));
            capture(cx, name).await;
        }
        act(cx, Act::Overview(0));
        let shortcut = if cfg!(target_os = "macos") {
            "cmd-,"
        } else {
            "ctrl-,"
        };
        key(cx, shortcut);
        this.update(cx, |v, _| assert!(v.settings.open, "Settings shortcut"))
            .unwrap();
        capture(cx, "settings").await;
        for (tab, name) in [
            (1, "typography"),
            (2, "workspace-settings"),
            (3, "dashboard-settings"),
            (5, "guide"),
            (4, "ambient"),
        ] {
            act(cx, Act::Settings(Change::Tab(tab)));
            capture(cx, name).await;
        }
        if std::env::var_os("HALL_PASS_COMPACT").is_none() {
            click(cx, 74., -62.);
            assert_eq!(look().glow().color, Some(0xeab791));
            capture(cx, "bronze").await;
            #[cfg(target_os = "macos")]
            super::companion::click(cx, "reset-settings-tab");
            #[cfg(not(target_os = "macos"))]
            click(cx, 315., -251.);
            assert_eq!(look().glow(), ambient::Glow::recommended(Scheme::Default));
            assert_eq!(look().glow().tint(Scheme::Default), 0xdcdcdc);
        }
        for input in ["invalid", " #00D55D "] {
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    v.settings
                        .glow_hex
                        .update(cx, |s, cx| s.set_value(input, w, cx));
                    v.act(Act::Settings(Change::GlowHex), w, cx);
                    assert_eq!(v.settings.error.is_empty(), input != "invalid");
                })
                .unwrap()
            })
            .unwrap();
        }
        assert_eq!(look().glow().color, Some(54621));
        act(cx, Act::Settings(Change::Tab(0)));
        click(cx, 12., -170.);
        assert_eq!(look().scheme, Scheme::Hall);
        assert!(!look().glow().enabled);
        assert_eq!(look().backgrounds.get(Scheme::Default).color, Some(54621));
        for input in ["bad", "  #00D55D "] {
            cx.update(|w, cx| {
                this.update(cx, |v, cx| {
                    v.settings
                        .hex
                        .update(cx, |entry, cx| entry.set_value(input, w, cx));
                    v.act(Act::Settings(Change::Hex), w, cx);
                    assert_eq!(v.settings.error.is_empty(), input != "bad");
                })
                .unwrap()
            })
            .unwrap();
        }
        assert_eq!(look().accent, custom().accent);
        click(cx, 350., 260.);
        this.update(cx, |v, _| assert!(!v.settings.open, "Done closes"))
            .unwrap();
        for (i, scheme) in Scheme::ALL.into_iter().enumerate() {
            for style in [Style::Studio, Style::Terminal, Style::Classic] {
                let a = Appearance {
                    scheme,
                    style,
                    ..Default::default()
                };
                act(cx, Act::Settings(Change::Toggle));
                act(cx, Act::Settings(Change::Apply(a)));
                act(cx, Act::Settings(Change::Toggle));
                assert_eq!(look(), a);
                let name = if style == Style::Classic {
                    format!("scheme-{i}")
                } else {
                    format!("scheme-{i}-{style:?}")
                };
                capture(cx, &name).await;
            }
        }
        act(cx, Act::Settings(Change::Apply(Appearance::default())));
        act(cx, Act::Go(Page::Plan));
        for i in 0..study::PLAN.len() {
            act(cx, Act::Bridge(i));
            this.update(cx, |v, _| assert!(!v.answer_visible)).unwrap();
            act(cx, Act::BridgeAnswer);
            if i == 0 {
                capture(cx, "warmup").await;
            }
        }
        let first = this.update(cx, |v, _| v.plan_queue()[0].clone()).unwrap();
        act(cx, Act::Go(Page::Study(first)));
        this.update(cx, |v, _| {
            assert!(!v.lib.lookup(&v.p.active).unwrap().3.primer.is_empty())
        })
        .unwrap();
        capture(cx, "first-principles").await;
        act(cx, Act::Primer);
        this.update(cx, |v, _| assert_eq!(v.primer_open, Some(false)))
            .unwrap();
        act(cx, Act::Go(Page::Study(lesson.clone())));
        this.update(cx, |v, _| assert!(v.primer_open.is_none()))
            .unwrap();
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                assert_eq!(v.queue.len(), 751);
                v.editor.update(cx, |e, cx| {
                    e.replace_all(NOTE, w, cx);
                    e.focus(w, cx)
                });
            })
            .unwrap()
        })
        .unwrap();
        capture(cx, "before-settings").await;
        engineering::check(&this, cx, false, false, 0).await;
        key(cx, shortcut);
        this.update(cx, |v, _| assert!(v.settings.open)).unwrap();
        act(cx, Act::Settings(Change::Apply(custom())));
        act(cx, Act::Settings(Change::Tab(1)));
        capture(cx, "custom-typography").await;
        act(cx, Act::Large);
        act(cx, Act::Motion);
        act(cx, Act::Settings(Change::Tab(2)));
        capture(cx, "custom-workspace-settings").await;
        act(cx, Act::Settings(Change::Tab(3)));
        capture(cx, "custom-dashboard-settings").await;
        key(
            cx,
            if cfg!(target_os = "macos") {
                "cmd-shift-enter"
            } else {
                "ctrl-shift-enter"
            },
        );
        key(cx, "escape");
        cx.update(|w, cx| {
            this.update(cx, |v, cx| {
                assert!(!v.settings.open && !v.busy);
                assert_eq!(v.page, Page::Study(lesson));
                assert_eq!(v.editor.read(cx).value().as_str(), NOTE);
                assert!(v.editor.read(cx).focus_handle(cx).is_focused(w));
                assert_eq!(v.queue.len(), 751);
                assert!(v.report.is_some() && v.p.history.is_empty());
            })
            .unwrap()
        })
        .unwrap();
        capture(cx, "studio").await;
    }
    std::fs::write(
        home().join(if restarting { "complete" } else { "restart" }),
        "ok",
    )
    .unwrap();
    println!(
        "Verified appearance, shortcuts, study queue and editor persistence, restarted={restarting}"
    );
    cx.update(|_, cx| cx.quit()).unwrap();
}
