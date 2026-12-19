//! Exercise live theme changes in an existing session and a cold process.
use super::engineering::capture;
use super::*;
use crate::ui::appearance::{Appearance, Change, Scheme, Style};

pub(super) fn key(cx: &mut AsyncWindowContext, key: &'static str) {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.dispatch_keystroke(Keystroke::parse(key).unwrap(), cx);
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
async fn exercise_display(this: WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    let restarting = home().join("restart").exists();
    let act = |cx: &mut AsyncWindowContext, a: Act| {
        cx.update(|w, cx| this.update(cx, |v, cx| v.act(a, w, cx)).unwrap())
            .unwrap();
    };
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
