//! Live, draggable Guide portrait and the depth markers it moves past.
use super::*;

// A single sweep through the chart's stars, timed to the gesture.
fn shimmer((mood, age): (Emotion, f32), angle: f32) -> f32 {
    use std::f32::consts::TAU;
    let strength = match mood {
        Emotion::Greeting => 0.68,
        Emotion::Celebrating => 1.,
        _ => return 0.,
    };
    let delay = (angle + 1.2).rem_euclid(TAU) / TAU * 0.65;
    let t = (age - delay) / 0.48;
    if !(0. ..1.).contains(&t) {
        return 0.;
    }
    strength * (4. * t * (1. - t)).powi(2)
}

// A celestial chart behind the rig. Its slow parallax follows the same
// clock as the cape, including pause and reduced-motion behavior.
fn chart(w: &mut impl SkyPainter, mid: Point<Pixels>, side: f32, drift: V, time: f32, tint: u32) {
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

// The window and the small Mac layer paint the exact same paths and quads.
#[derive(Clone, Copy)]
pub(in crate::ui::wisp) struct Sky {
    pub side: f32,
    pub drift: V,
    pub time: f32,
    pub stars: u32,
    pub cue: (Emotion, f32),
    pub animate: bool,
}
impl Sky {
    pub(in crate::ui::wisp) fn paint(self, w: &mut impl SkyPainter, mid: Point<Pixels>) {
        let Self {
            side,
            drift,
            time,
            stars,
            cue,
            animate,
        } = self;
        let ink = colors().ink;
        if side >= 210. {
            chart(w, mid, side, drift, time, mix(stars, ink, 22));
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
            let flash = if animate { shimmer(cue, angle) } else { 0. };
            glint(
                w,
                at,
                1.8 + twinkle.powi(4) * 4.6 + flash * (side * 0.018).min(7.),
                mix(stars, ink, (flash * 70.) as u32),
                (0.32 + 0.54 * twinkle + flash * 0.55).min(1.),
            );
        }
    }
    pub(in crate::ui::wisp) fn area(self, mid: Point<Pixels>) -> Bounds<Pixels> {
        let center = mid + point(px(self.side * self.drift.0), px(self.side * self.drift.1));
        let span = px(self.side * (0.97 + self.drift.2));
        Bounds::new(center - point(span / 2., span / 2.), size(span, span))
    }
}

impl Companion {
    pub(in crate::ui::wisp) fn stage_frame(
        &mut self,
        w: &mut Window,
        cx: &mut Wcx,
    ) -> (Sky, Portrait, bool) {
        let hall = self.hall.read(cx);
        let slot = hall.chat.slot.clone();
        self.body.articulation = if w.is_window_active()
            && w.is_visible()
            && !hall.p.reduce_motion
            && !cx.reduce_motion()
        {
            hall.chat.articulation(true)
        } else {
            hall.chat.silence();
            V::default()
        };
        let crew = hall.chat.preview();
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
        #[cfg(target_os = "macos")]
        let already_advanced = self.overlay.on_stage() && !dragging && !hall.chat.writing();
        #[cfg(not(target_os = "macos"))]
        let already_advanced = false;
        if !already_advanced || !awake {
            let now = Instant::now();
            let dt = self
                .last
                .replace(now)
                .map_or(0., |last| (now - last).as_secs_f32().min(0.067));
            if awake {
                self.flight
                    .advance(dt, crew.selected, cue, pointer * (1. / side), grip);
                let gaze = pointer * (2.6 / side) - self.flight.offset * 2.6;
                self.body.cue = cue;
                self.body.simulate_cape = crew.selected == Character::Wisp;
                self.body
                    .advance(dt, self.flight.velocity * side, gaze, grip.is_some(), false);
            } else {
                if self.body.pose().phase != 0. {
                    self.body = Rig::default();
                }
                self.flight = flight::Flight::default();
                self.body.pause(false, V(0.45, -0.27, 0.));
            }
        }
        self.renderer.stream = awake;
        let drift = self.flight.offset;
        self.renderer.prepare();
        let image = self.image(w, self.stage_resolution(side, w.scale_factor()), crew);

        let sky = Sky {
            side,
            drift,
            time: self.body.pose().phase,
            stars: mix(colors().soft, crew.color(), 44),
            cue,
            animate: awake && !dragging,
        };
        (sky, image, awake)
    }
    #[cfg(target_os = "macos")]
    pub(in crate::ui::wisp) fn stage_slot(&self, cx: &App) -> Option<SlotBounds> {
        self.hall.read(cx).chat.slot.0.get()
    }

    // Hall owns layout and hit testing. Paint the live portrait in the stage
    // using the slot's scroll clip so the conversation can stay cached.
    pub(in crate::ui::wisp) fn stage_portrait(
        &mut self,
        w: &mut Window,
        cx: &mut Wcx,
    ) -> impl IntoElement + use<> {
        let slot = self.hall.read(cx).chat.slot.clone();
        let (sky, image, awake) = self.stage_frame(w, cx);
        #[cfg(not(target_os = "macos"))]
        {
            let g = look().glow();
            if awake && (self.grab.is_some() || !g.enabled || !g.animate) {
                w.request_animation_frame();
            }
        }
        let entity = cx.weak_entity();
        canvas(
            |_, _, _| (),
            move |_, _, w, _cx| {
                // The slot's bounds and scroll mask are written during Hall
                // prepaint. Only commit this frame after those are current.
                let Some((b, mask)) = slot.0.get() else {
                    #[cfg(target_os = "macos")]
                    let _ = entity.update(_cx, |s, _| s.overlay.stop());
                    return;
                };
                let mid = b.center();
                let side = f32::from(b.size.width);
                let sky = Sky { side, ..sky };
                let area = sky.area(mid);
                #[cfg(feature = "visual-tests")]
                {
                    smoke::companion::remember("Live portrait", area.center());
                    smoke::companion::remember("Portrait origin", mid);
                }
                #[cfg(target_os = "macos")]
                let separate = entity
                    .update(_cx, |s, cx| {
                        if awake && s.present_guide(sky, &image, w, cx) {
                            return true;
                        }
                        s.overlay.stop();
                        if awake {
                            w.request_animation_frame();
                        }
                        false
                    })
                    .unwrap_or(false);
                #[cfg(not(target_os = "macos"))]
                let separate = false;
                if !separate {
                    w.with_content_mask(Some(mask), |w| {
                        sky.paint(w, mid);
                        image.paint(w, area);
                    });
                }
                let take = entity.clone();
                w.on_mouse_event(move |e: &MouseDownEvent, phase, w, cx| {
                    // The cached hit target follows the live flight even between layout passes.
                    let Some(offset) = take.upgrade().map(|s| s.read(cx).flight.offset) else {
                        return;
                    };
                    let delta = pos(e.position) - pos(mid) - V(offset.0, offset.1, 0.) * side;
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

#[cfg(test)]
mod tests {
    use super::{Emotion, shimmer};

    #[test]
    fn shimmer_travels_once_and_settles_before_the_gesture_ends() {
        let first = -1.2;
        let later = first + std::f32::consts::PI;
        for mood in [Emotion::Greeting, Emotion::Celebrating] {
            assert_eq!(shimmer((mood, 0.), first), 0.);
            assert!(shimmer((mood, 0.24), first) > 0.6);
            assert_eq!(shimmer((mood, 0.24), later), 0.);
            assert!(shimmer((mood, 0.56), later) > 0.6);
            assert_eq!(shimmer((mood, 1.2), later), 0.);
        }
        assert_eq!(shimmer((Emotion::Idle, 0.24), first), 0.);
    }
}
