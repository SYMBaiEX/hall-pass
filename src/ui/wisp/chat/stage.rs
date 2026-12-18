//! Live, draggable Guide portrait and the depth markers it moves past.
use super::*;

pub(super) fn glint(w: &mut Window, at: Point<Pixels>, radius: f32, ink: u32, alpha: f32) {
    if radius > 3. {
        let mut star = PathBuilder::fill();
        let p = |x: f32, y: f32| at + point(px(radius * x), px(radius * y));
        star.move_to(p(0., -1.));
        star.curve_to(p(0.78, 0.), p(0.10, -0.12));
        star.curve_to(p(0., 1.), p(0.10, 0.12));
        star.curve_to(p(-0.78, 0.), p(-0.10, 0.12));
        star.curve_to(p(0., -1.), p(-0.10, -0.12));
        star.close();
        if let Ok(path) = star.build() {
            w.paint_path(path, rgb(ink).opacity(alpha));
            return;
        }
    }
    for (x, y) in [(radius, 0.68), (0.68, radius), (1.36, 1.36)] {
        let extent = point(px(x), px(y));
        let color = rgba((ink << 8) | (255. * alpha.clamp(0., 1.)) as u32);
        w.paint_quad(quad(
            Bounds::new(at - extent, size(extent.x * 2., extent.y * 2.)),
            px(2.),
            color,
            px(0.),
            color,
            BorderStyle::Solid,
        ));
    }
}

// A celestial chart behind the rig. Its slow parallax follows the same
// clock as the cape, including pause and reduced-motion behavior.
fn chart(w: &mut Window, mid: Point<Pixels>, side: f32, drift: V, time: f32, tint: u32) {
    use std::f32::consts::TAU;
    let center = mid - point(px(side * drift.0 * 0.07), px(side * drift.1 * 0.07));
    let orbit = |radius: f32, angle: f32, squash: f32| {
        let (y, x) = angle.sin_cos();
        let r = side * radius;
        center
            + point(
                px(r * (0.91 * x + 0.41 * y * squash)),
                px(r * (0.91 * y * squash - 0.41 * x)),
            )
    };
    let mut marks = PathBuilder::stroke(px(0.9));
    for i in 0..96 {
        let angle = TAU * i as f32 / 96.;
        marks.move_to(orbit(0.462, angle, 1.));
        marks.line_to(orbit(if i % 8 == 0 { 0.482 } else { 0.467 }, angle, 1.));
    }
    if let Ok(path) = marks.build() {
        w.paint_path(path, rgb(tint).opacity(0.38));
    }
    for (r, squash, alpha) in [(0.438, 1., 0.22), (0.571, 0.28, 0.48)] {
        let mut line = PathBuilder::stroke(px(0.8));
        line.move_to(orbit(r, 0., squash));
        for i in 1..96 {
            line.line_to(orbit(r, TAU * i as f32 / 96., squash));
        }
        line.close();
        if let Ok(path) = line.build() {
            w.paint_path(path, rgb(tint).opacity(alpha));
        }
    }
    for (angle, r, squash, scale) in [
        (time * 0.12 + 3., 0.571, 0.28, 1.),
        (time * 0.041 - 0.52, 0.438, 1., 0.75),
    ] {
        let at = orbit(r, angle, squash);
        let radius = (side * 0.018).clamp(5., 9.) * scale;
        let c = colors();
        for (size_factor, offset, color) in [
            (1.55, 0., c.bg),
            (1.04, 0., tint),
            (0.89, 0., mix(c.bg, tint, 52)),
            (0.65, -0.16, mix(tint, c.ink, 28)),
            (0.31, -0.36, c.ink),
        ] {
            let extent = px(radius * size_factor);
            let d = px(radius * offset) - extent;
            w.paint_quad(quad(
                Bounds::new(at + point(d, d), size(extent * 2., extent * 2.)),
                extent,
                rgb(color),
                px(0.),
                rgb(color),
                BorderStyle::Solid,
            ));
        }
    }
}

impl Companion {
    // Hall owns layout and hit testing. Paint the live portrait in the stage
    // using the slot's scroll clip so the conversation can stay cached.
    pub(in crate::ui::wisp) fn stage_portrait(
        &mut self,
        w: &mut Window,
        cx: &mut Wcx,
    ) -> impl IntoElement + use<> {
        let hall = self.hall.read(cx);
        let slot = hall.chat.slot.clone();
        let crew = hall.chat.preview();
        let now = Instant::now();
        let dt = self
            .last
            .replace(now)
            .map_or(0., |last| (now - last).as_secs_f32().min(0.067));
        let dragging = self.grab.is_some();
        let awake = !hall.p.reduce_motion
            && !cx.reduce_motion()
            && (dragging || (w.is_visible() && w.is_window_active()));
        let (side, pointer) = slot.0.get().map_or((320., V::default()), |(b, _)| {
            (
                f32::from(b.size.width).max(1.),
                pos(w.mouse_position()) - pos(b.center()),
            )
        });
        let grip = self
            .grab
            .as_ref()
            .map(|g| (pointer + g.offset) * (1. / side));
        let cue = hall.chat.cue();
        if awake {
            self.flight
                .advance(dt, crew.selected, cue, pointer * (1. / side), grip);
            let gaze = pointer * (2.6 / side) - self.flight.offset * 2.6;
            self.body.cue = cue;
            self.body.articulation = hall.chat.articulation();
            self.body.simulate_cape = crew.selected == Character::Wisp;
            self.body
                .advance(dt, self.flight.velocity * side, gaze, grip.is_some(), false);
            let g = look().glow();
            if dragging || !g.enabled || !g.animate {
                w.request_animation_frame();
            }
        } else {
            if self.body.pose().phase != 0. {
                self.body = Rig::default();
            }
            self.body.pause(false, V(0.45, -0.27, 0.));
        }
        self.renderer.stream = awake;
        let drift = if awake {
            self.flight.offset
        } else {
            V::default()
        };
        let image = self.image(
            w,
            (side * w.scale_factor()).clamp(200., 576.) as usize,
            crew,
        );
        let entity = cx.weak_entity();
        let stars = mix(colors().soft, crew.color(), 44);
        let time = self.body.pose().phase;
        canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                let Some((b, mask)) = slot.0.get() else {
                    return;
                };
                let mid = b.center();
                let side = f32::from(b.size.width);
                let center = mid + point(px(side * drift.0), px(side * drift.1));
                let span = px(side * (0.97 + drift.2));
                let area = Bounds::new(center - point(span / 2., span / 2.), size(span, span));
                #[cfg(feature = "visual-tests")]
                {
                    smoke::companion::remember("Live portrait", center);
                    smoke::companion::remember("Portrait origin", mid);
                }
                w.with_content_mask(Some(mask), |w| {
                    if side >= 210. {
                        chart(w, mid, side, drift, time, mix(stars, colors().ink, 22));
                    }
                    // Slow foreground and distant particles give a depth reference.
                    for i in 0..12 {
                        let phase = i as f32 * 2.4;
                        let angle = phase + time * 0.051;
                        let radius = side * (0.39 + 0.084 * (phase * 3.).sin());
                        let shift = 0.12 + 0.18 * (phase * 5.).cos();
                        let at = mid
                            + point(
                                px(angle.cos() * radius - drift.0 * side * shift),
                                px(angle.sin() * radius - drift.1 * side * shift),
                            );
                        let twinkle = (time * 1.87 + phase).sin() * 0.5 + 0.5;
                        glint(
                            w,
                            at,
                            1.8 + twinkle.powi(4) * 4.6,
                            stars,
                            0.32 + 0.54 * twinkle,
                        );
                    }
                    let _ = w.paint_image(area, area, Corners::default(), image, 0, false);
                });
                let take = entity.clone();
                w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
                    let delta = pos(e.position) - pos(center);
                    if phase == DispatchPhase::Capture
                        && e.button == MouseButton::Left
                        && mask.bounds.contains(&e.position)
                        && b.contains(&e.position)
                        && delta.len() < side * 0.41
                    {
                        let _ = take.update(cx, |s, cx| {
                            s.grab = Some(Grab {
                                start: pos(e.position),
                                offset: delta * -1.,
                                moved: false,
                            });
                            w.prevent_default();
                            cx.stop_propagation();
                            cx.notify();
                        });
                    }
                });
                let moving = entity.clone();
                w.on_mouse_event(move |e: &MouseMoveEvent, phase, _, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = moving.update(cx, |s, cx| {
                            if e.pressed_button != Some(MouseButton::Left) {
                                if s.grab.take().is_some() {
                                    cx.notify();
                                }
                            } else if let Some(g) = &mut s.grab {
                                g.moved |= (pos(e.position) - g.start).len() > 4.;
                                cx.stop_propagation();
                                cx.notify();
                            }
                        });
                    }
                });
                w.on_mouse_event(move |e: &MouseUpEvent, phase, w, cx| {
                    if phase == DispatchPhase::Capture && e.button == MouseButton::Left {
                        let _ = entity.update(cx, |s, cx| {
                            if let Some(g) = s.grab.take() {
                                if !g.moved && (pos(e.position) - g.start).len() <= 4. {
                                    s.hall.update(cx, |h, cx| {
                                        h.act(
                                            Act::Chat(
                                                if h.chat.editing()
                                                    || h.chat.library.is_some()
                                                    || h.chat.agent.remote()
                                                {
                                                    Wave
                                                } else {
                                                    Hello
                                                },
                                            ),
                                            w,
                                            cx,
                                        )
                                    });
                                }
                                cx.stop_propagation();
                                cx.notify();
                            }
                        });
                    }
                });
            },
        )
        .absolute()
        .inset_0()
    }
}
