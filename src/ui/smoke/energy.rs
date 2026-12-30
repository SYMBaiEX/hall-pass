//! Compare release builds in the same foreground window with a disposable profile.
//! Process energy excludes the display, WindowServer and other system costs.
use super::*;
use std::time::Instant;

#[derive(Default)]
#[repr(C)]
struct Counters {
    energy_nj: u64,
    wakeups: u64,
    instructions: u64,
    cpu_seconds: f64,
}
impl Counters {
    fn read() -> Self {
        unsafe extern "C" {
            fn hp_process_counters(out: *mut Counters) -> bool;
        }
        let mut counters = Self::default();
        // SAFETY: the native function writes one repr(C) value and retains no pointers.
        assert!(unsafe { hp_process_counters(&mut counters) });
        counters
    }
}

fn surfaces() -> (i32, i32) {
    unsafe extern "C" {
        fn hp_visible_surfaces(ink: bool) -> i32;
    }
    // SAFETY: this inspects the key window's layers synchronously on the main thread.
    unsafe { (hp_visible_surfaces(false), hp_visible_surfaces(true)) }
}

pub(super) fn lights() -> (i32, [f64; 8]) {
    unsafe extern "C" {
        fn hp_light_sample(out: *mut f64) -> i32;
    }
    let mut positions = [0.; 8];
    // SAFETY: this runs on the main thread. The probe writes two x/y pairs per view for at most two views.
    let count = unsafe { hp_light_sample(positions.as_mut_ptr()) };
    (count, positions)
}

async fn wait(cx: &AsyncWindowContext, ms: u64) {
    cx.background_executor()
        .timer(Duration::from_millis(ms))
        .await;
}

pub(super) async fn run(this: WeakEntity<Hall>, cx: &mut AsyncWindowContext) {
    cx.update(|w, _| w.resize(size(px(1320.), px(890.))))
        .unwrap();
    let act = |cx: &mut AsyncWindowContext, a| {
        cx.update(|w, cx| this.update(cx, |v, cx| v.act(a, w, cx)).unwrap())
            .unwrap()
    };
    let active = |cx: &mut AsyncWindowContext| {
        cx.update(|w, _| w.is_window_active() && w.is_visible())
            .unwrap()
    };
    let original = look();
    assert!(original.glow().enabled && original.glow().animate);
    let lesson = "org.hallpass.general/ge01-arithmetic-with-meaning";
    let changes = std::rc::Rc::new(Cell::new(0));
    let activity = changes.clone();
    cx.update(|w, cx| {
        this.update(cx, |_, cx| {
            cx.observe_window_activation(w, move |_, _, _| activity.set(activity.get() + 1))
                .detach();
            let visibility = changes.clone();
            cx.observe_window_visibility(w, move |_, _, _, _| visibility.set(visibility.get() + 1))
                .detach();
        })
        .unwrap()
    })
    .unwrap();
    let cases = std::env::var("HALL_PASS_ENERGY_CASES")
        .ok()
        .filter(|s| !s.is_empty());
    let native = std::env::var("HALL_PASS_NATIVE_LIGHT").as_deref() != Ok("0");
    let layered = std::env::var("HALL_PASS_PORTRAIT_LAYER").as_deref() != Ok("0");
    let reduced = cx.update(|_, cx| cx.reduce_motion()).unwrap();
    println!("Mac foreground benchmark native={native} layered={layered} system_reduced={reduced}");
    let mut measured = 0;
    let mut valid = true;
    for (label, action) in [
        ("courses", Act::Go(Page::Courses)),
        ("lesson", Act::Go(Page::Study(lesson.into()))),
        ("practice", Act::Go(Page::Practice)),
        ("awards", Act::Go(Page::Awards)),
        ("settings", Act::Settings(appearance::Change::Toggle)),
        (
            "ambient",
            Act::Settings(appearance::Change::OpenTab(appearance::AMBIENT_TAB)),
        ),
        ("paths", Act::Go(Page::Paths)),
        ("plan", Act::Go(Page::Plan)),
        ("explore", Act::Go(Page::Shop)),
        ("certificates", Act::Go(Page::Certificates)),
        ("profile", Act::Go(Page::Profile)),
        ("compact", Act::Go(Page::Home)),
        ("home", Act::Go(Page::Home)),
        ("guide", Act::Go(Page::Guide)),
        ("scroll", Act::Go(Page::Study(lesson.into()))),
        (
            "typing",
            Act::Go(Page::Study(
                "org.hallpass.web/python-hello-night-shift".into(),
            )),
        ),
        ("stream", Act::Go(Page::Guide)),
        ("rich", Act::Go(Page::Guide)),
        ("still", Act::Motion),
    ] {
        let stream = matches!(label, "stream" | "rich");
        let interactive = stream || matches!(label, "scroll" | "typing");
        if interactive && cases.is_none() {
            continue;
        }
        if cases
            .as_ref()
            .is_some_and(|list| !list.split(',').any(|item| item == label))
        {
            continue;
        }
        measured += 1;
        if label == "compact" {
            cx.update(|w, _| w.resize(size(px(1030.), px(640.))))
                .unwrap();
        }
        if label == "still" {
            act(cx, Act::Go(Page::Guide));
            // Let the native light attach even when running just this case.
            wait(cx, 350).await;
        }
        act(cx, action);
        let mut initial = 0;
        if label == "scroll" {
            act(cx, Act::LessonStage(mac::Stage::Read));
        } else if label == "typing" {
            act(cx, Act::LessonStage(mac::Stage::Exercise));
            initial = cx
                .update(|w, cx| {
                    this.update(cx, |h, cx| {
                        h.editor.update(cx, |field, cx| field.focus(w, cx));
                        h.editor.read(cx).value().len()
                    })
                    .unwrap()
                })
                .unwrap();
        } else if stream {
            act(cx, Act::Chat(wisp::Choice::Save));
            act(
                cx,
                Act::Settings(appearance::Change::Agent(wisp::AgentControl::Connect(1))),
            );
            wait(cx, 350).await;
            cx.update(|w, cx| {
                this.update(cx, |h, cx| {
                    h.chat.composer.update(cx, |field, cx| {
                        field.set_value(
                            if label == "stream" {
                                "energy plain"
                            } else {
                                "energy rich"
                            },
                            w,
                            cx,
                        );
                        field.focus(w, cx);
                    });
                })
                .unwrap()
            })
            .unwrap();
            wait(cx, 100).await;
            display::key(cx, "enter");
        }
        wait(cx, 1300).await;
        if stream {
            initial = this
                .update(cx, |h, _| h.chat.incoming().unwrap().len())
                .unwrap();
            assert!(initial > 0);
        }
        if interactive {
            println!("sampling {label}");
        }
        let reader_top = READER_TOP.get();
        let mut scrolled = false;
        let ink_frames = INK_FRAMES.get();
        let extensions = INK_EXTENSIONS.get();
        let focused = active(cx);
        let epoch = changes.get();
        let first = lights();
        let initial_layers = surfaces();
        let before = (MOTION.get(), FOREGROUND.get(), WISP_FRAMES.get());
        let start = Instant::now();
        let a = Counters::read();
        match label {
            "scroll" | "typing" => {
                let count = if label == "typing" { 30 } else { 180 };
                for i in 0..count {
                    cx.update(|w, cx| {
                        if label == "typing" {
                            let keystroke = Keystroke::parse("x").unwrap();
                            assert!(w.dispatch_keystroke(keystroke.clone(), cx));
                            w.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
                        } else {
                            let size = w.viewport_size();
                            let position = point(size.width * 0.55, size.height * 0.6);
                            if i == 0 {
                                w.simulate_mouse_move(position, cx);
                            }
                            let dy = if (i / 30) % 2 == 0 { -7. } else { 7. };
                            w.dispatch_event(
                                PlatformInput::Scroll(ScrollEvent {
                                    position,
                                    delta: ScrollDelta::Pixels(point(px(0.), px(dy))),
                                    ..Default::default()
                                }),
                                cx,
                            );
                        }
                    })
                    .unwrap();
                    scrolled |= READER_TOP.get() != reader_top;
                    let deadline =
                        start + Duration::from_secs_f64(3. * (i + 1) as f64 / count as f64);
                    cx.background_executor()
                        .timer(deadline.saturating_duration_since(Instant::now()))
                        .await;
                }
            }
            _ => wait(cx, 3000).await,
        }
        let b = Counters::read();
        let time = start.elapsed().as_secs_f64();
        let focused = focused && active(cx) && epoch == changes.get();
        valid &= focused;
        let rate = |n: u64| n as f64 / time;
        println!(
            "energy {label} active={focused} cpu={:.2} mW={:.2} wakeups={:.1} Mips={:.1} stage={:.1} workspace={:.1} portraits={:.1}",
            100. * (b.cpu_seconds - a.cpu_seconds) / time,
            rate(b.energy_nj - a.energy_nj) / 1e6,
            rate(b.wakeups - a.wakeups),
            rate(b.instructions - a.instructions) / 1e6,
            rate((MOTION.get() - before.0) as u64),
            rate((FOREGROUND.get() - before.1) as u64),
            rate((WISP_FRAMES.get() - before.2) as u64)
        );
        if interactive {
            if stream {
                let end = this
                    .update(cx, |h, _| h.chat.incoming().unwrap().len())
                    .unwrap();
                assert!(end > initial);
                let ink = rate((INK_FRAMES.get() - ink_frames) as u64);
                println!("{label} delivered {initial} → {end} bytes, ink {ink:.1}/s");
                if focused && layered && !reduced {
                    assert_eq!(
                        (initial_layers, surfaces()),
                        ((1, 1), (1, 1)),
                        "Guide and ink surfaces"
                    );
                    assert!(ink > 0.);
                    if label == "stream" && !cx.update(|w, _| w.is_a11y_active()).unwrap() {
                        assert!(
                            INK_EXTENSIONS.get() > extensions,
                            "plain Guide reply never extended its live layout"
                        );
                    }
                }
                if focused && !layered {
                    assert_eq!(surfaces(), (0, 0));
                }
                if focused && !reduced {
                    assert!(WISP_FRAMES.get() > before.2);
                }
                for _ in 0..100 {
                    if this.update(cx, |h, _| h.chat.incoming().is_none()).unwrap() {
                        break;
                    }
                    wait(cx, 100).await;
                }
                this.update(cx, |h, _| {
                    assert!(h.chat.incoming().is_none());
                    assert_eq!(h.chat.topic, wisp::Choice::AgentReply);
                })
                .unwrap();
                wait(cx, 100).await;
                if focused && active(cx) {
                    assert_eq!(surfaces().1, 0, "ink remained after the final reply");
                }
            } else if label == "typing" {
                this.update(cx, |h, cx| {
                    assert_eq!(h.editor.read(cx).value().len(), initial + 30)
                })
                .unwrap();
            } else if focused {
                assert!(scrolled && reader_top.is_some(), "reader did not move");
            }
            continue;
        }
        let expanded = matches!(label, "home" | "guide") && !reduced;
        if focused {
            let expected = i32::from(layered && expanded);
            assert_eq!(
                (initial_layers, surfaces()),
                ((expected, 0), (expected, 0)),
                "{label} portrait layer count or scale"
            );
            if expanded {
                assert!(WISP_FRAMES.get() > before.2, "{label} portrait stopped");
                if native && layered {
                    assert!(MOTION.get() - before.0 < 30, "{label} repainted the window");
                }
            }
        }
        if focused && native && !reduced {
            let last = lights();
            let count = if label == "ambient" { 2 } else { 1 };
            assert_eq!(
                (first.0, last.0),
                (count, count),
                "{label} light layers and bounds"
            );
            for i in 0..2 * count as usize {
                let delta =
                    (first.1[i * 2] - last.1[i * 2]).hypot(first.1[i * 2 + 1] - last.1[i * 2 + 1]);
                assert_eq!(
                    delta > 0.01,
                    label != "still",
                    "{label} light {i}, delta {delta}"
                );
            }
        }
        if focused && !reduced {
            let draws = MOTION.get() - before.0;
            if !expanded {
                assert_eq!(
                    WISP_FRAMES.get(),
                    before.2,
                    "{label} regenerated an idle portrait"
                );
            }
            if label == "still" || (native && !expanded) {
                // Allow occasional pointer or system invalidations, but catch
                // a light accidentally driving the window at display cadence.
                assert!(draws < 30, "{label} kept redrawing");
            } else if !native || !layered {
                assert!(draws > 0, "{label} stopped drawing the GPUI fallback");
            }
        }
        if label == "compact" {
            cx.update(|w, _| w.resize(size(px(1320.), px(890.))))
                .unwrap();
        }
        if matches!(label, "settings" | "ambient") {
            act(cx, Act::Settings(appearance::Change::Toggle));
        }
    }
    if valid && measured > 0 {
        std::fs::write(home().join("complete"), "energy").unwrap();
    } else {
        eprintln!("Incomplete run. Only foreground samples marked active=true are usable.");
    }
    cx.update(|_, cx| cx.quit()).unwrap();
}

#[cfg(test)]
mod tests {
    use gpui::{
        Bounds, ContentMask, DevicePixels, ScaledPixels, Scene, linear_color_stop, linear_gradient,
        point, rgb, size, transparent_black,
    };

    // Compare an erased root with the same foreground over a bare native view.
    // In particular the opaque pass must still visit the *last* quad.
    #[test]
    fn metal_backdrop_preserves_clipped_roots_and_foreground_depth() -> anyhow::Result<()> {
        use gpui::{HitboxId, NativeViewId, PaintNativeView, Quad};
        use gpui_platform_apple::metal_renderer::MetalRenderer;
        let mut renderer = MetalRenderer::new_headless(Default::default())?;
        let rect = |x, width| {
            Bounds::new(
                point(ScaledPixels(x), ScaledPixels(0.)),
                size(ScaledPixels(width), ScaledPixels(32.)),
            )
        };
        let bounds = rect(0., 64.);
        let root = Quad {
            bounds,
            content_mask: ContentMask { bounds },
            background: rgb(0xff0000).into(),
            ..Default::default()
        };
        let mut render = |with_root: bool, mask| {
            let mut scene = Scene::default();
            if with_root {
                scene.insert_primitive(root);
            }
            scene.insert_primitive(PaintNativeView {
                order: 0,
                id: NativeViewId::for_test(1),
                hitbox_id: HitboxId::placeholder(),
                bounds,
                content_mask: ContentMask { bounds: mask },
                background: transparent_black(),
            });
            scene.insert_primitive(Quad {
                bounds: rect(16., 32.),
                background: linear_gradient(
                    177.,
                    linear_color_stop(rgb(0xff0000), 0.),
                    linear_color_stop(rgb(0x0000ff), 1.),
                ),
                ..root
            });
            scene.insert_primitive(Quad {
                bounds: rect(28., 8.),
                background: rgb(0x00ff00).into(),
                ..root
            });
            scene.finish();
            renderer.render_scene_to_image(&scene, size(DevicePixels(64), DevicePixels(32)))
        };
        let full = render(true, bounds)?;
        assert_eq!(full, render(false, bounds)?);
        assert_eq!(full.get_pixel(1, 8).0[3], 0);
        assert_eq!(full.get_pixel(32, 8).0, [0, 255, 0, 255]);
        assert!(full.get_pixel(22, 3).0[0] > full.get_pixel(22, 28).0[0]);
        let clipped = render(true, rect(1., 63.))?;
        assert_eq!(clipped.get_pixel(0, 8).0, [255, 0, 0, 255]);
        assert_eq!(clipped.get_pixel(1, 8).0[3], 0);
        Ok(())
    }
}
