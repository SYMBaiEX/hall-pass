//! Shape complete words in the real bubble, then paint the incoming glyphs
//! on the companion display clock. This keeps the lesson and old turns cached.
use super::*;
use std::cell::RefCell;

// Guide stars and writing effects share their paths across both paint targets.
pub(in super::super) trait SkyPainter {
    fn paint_path(&mut self, path: gpui::Path, color: Rgba);
    fn paint_quad(&mut self, quad: PaintQuad);
}
impl SkyPainter for Window {
    fn paint_path(&mut self, path: gpui::Path, color: Rgba) {
        Window::paint_path(self, path, color);
    }
    fn paint_quad(&mut self, quad: PaintQuad) {
        Window::paint_quad(self, quad);
    }
}

pub(in super::super) trait InkPainter: SkyPainter {
    fn glyph(
        &mut self,
        at: Point<Pixels>,
        font: FontId,
        id: GlyphId,
        size: Pixels,
        color: Option<Hsla>,
    );
}
impl InkPainter for Window {
    fn glyph(
        &mut self,
        at: Point<Pixels>,
        font: FontId,
        id: GlyphId,
        size: Pixels,
        color: Option<Hsla>,
    ) {
        let _ = if let Some(color) = color {
            self.paint_glyph(at, font, id, size, color)
        } else {
            self.paint_emoji(at, font, id, size)
        };
    }
}

pub(in super::super) fn glint(
    w: &mut impl SkyPainter,
    at: Point<Pixels>,
    radius: f32,
    ink: u32,
    alpha: f32,
) {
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

pub(super) const SETTLE: u64 = 215;

fn pen_opacity(age: f32) -> f32 {
    let remaining = ((SETTLE as f32 - age) / (SETTLE as f32 - 75.)).clamp(0., 1.);
    remaining * remaining * (3. - 2. * remaining)
}

type InkLayout = (TextLayout, ContentMask<Pixels>);
#[cfg(not(target_family = "wasm"))]
type PenFrame = (Point<Pixels>, Instant);
#[derive(Default, Clone)]
pub(super) struct Ink {
    layout: Rc<RefCell<Option<InkLayout>>>,
    times: Rc<[f32]>,
    destination: Rc<Cell<Option<Point<Pixels>>>>,
    #[cfg(not(target_family = "wasm"))]
    pen: Rc<Cell<Option<PenFrame>>>,
    previous: Rc<str>,
}
impl Ink {
    pub fn new(turn: &Turn) -> Self {
        let times = speech::onsets(&turn.reply, turn.duration() as u32);
        Self {
            destination: Default::default(),
            layout: Default::default(),
            times: times.into(),
            #[cfg(not(target_family = "wasm"))]
            pen: Default::default(),
            previous: Default::default(),
        }
    }
    pub fn score(&self, turn: &Turn, id: u8) -> speech::Score {
        speech::Score::timed(id, &turn.reply, turn.duration() as u32, &self.times)
    }
    // Keep the onsets of existing glyphs when a new token arrives. Switch
    // to the shared rich reader for formatted and longer responses.
    pub fn update_stream(&mut self, text: &str, ms: u64) {
        if !Self::simple(text) {
            self.times = Rc::default();
            self.previous = Rc::default();
            *self.layout.borrow_mut() = None;
            return;
        }
        let mut times = self.times.to_vec();
        let shared = self
            .previous
            .chars()
            .zip(text.chars())
            .take_while(|(old, new)| old == new)
            .map(|(ch, _)| ch.len_utf8())
            .sum::<usize>();
        times.truncate(shared);
        self.previous = Rc::from(text);
        let now = ms.saturating_sub(dialogue::THINK_MS) as f32;
        times.truncate(text.len());
        let start = text.floor_char_boundary(times.len());
        times.truncate(start);
        let incoming = &text[start..];
        let step = 16. / incoming.chars().count().max(1) as f32;
        for (i, ch) in incoming.chars().enumerate() {
            times.resize(times.len() + ch.len_utf8(), now + i as f32 * step);
        }
        self.times = times.into();
    }
    pub fn simple(text: &str) -> bool {
        !text.is_empty() && text.len() <= 4096 && !text.contains(['*', '`', '#', '$', '[', '\n'])
    }
    pub fn voiced(&self, ms: u64, turn: &Turn) -> u64 {
        let Some(t) = ms.checked_sub(dialogue::THINK_MS) else {
            return ms;
        };
        if t >= turn.duration() || self.times.is_empty() {
            return ms;
        }
        let index = self
            .times
            .partition_point(|&x| x <= t as f32)
            .saturating_sub(1);
        dialogue::THINK_MS + (index as u64 * turn.duration()).div_ceil(self.times.len() as u64)
    }
    pub fn thinking(&self) -> Div {
        let destination = self.destination.clone();
        div().w(px(38.)).h(px(22.)).child(
            canvas(
                move |b, w, _| {
                    destination.set(
                        w.content_mask()
                            .bounds
                            .contains(&b.center())
                            .then_some(b.center()),
                    );
                },
                |_, _, _, _| (),
            )
            .size_full(),
        )
    }

    // The guide casts a spark into the next bubble. Keep the arc local
    // when the portrait is above the viewport or the learner scrolls away.
    pub(super) fn cast(&self, ms: u64, origin: Option<Point<Pixels>>, crew: Crew, w: &mut Window) {
        let Some(end) = self.destination.get() else {
            return;
        };
        let c = colors();
        let color = mix(crew.color(), c.lilac, 44);
        let start = origin.unwrap_or(end - point(px(18.), px(0.)));
        let progress = ms as f32 / dialogue::THINK_MS as f32;
        for i in -1..=1 {
            let phase = progress * std::f32::consts::TAU + i as f32 * 2.09;
            glint(
                w,
                end + point(px(11. * phase.cos()), px(5. * phase.sin())),
                3.5,
                mix(color, c.ink, 45),
                0.93,
            );
        }
        if origin.is_none() {
            return;
        }
        let delta = end - start;
        let lift = px((f32::from(delta.x).abs() * 0.3).clamp(20., 79.));
        let curve = |t: f32| {
            let t = t * t * (3. - 2. * t);
            start + point(delta.x * t, delta.y * t - lift * (4. * t * (1. - t)))
        };
        for i in (0..24).rev() {
            let tail = i as f32 / 24.;
            let t = progress - 0.36 * tail;
            if t < 0. {
                continue;
            }
            let wave = (1. - tail) * (progress * 8.).min(1.) * ((1. - progress) * 6.).min(1.);
            let at = curve(t);
            let paint = mix(color, c.ink, (wave * 51.) as u32);
            if i == 0 {
                glint(w, at, 11., paint, wave);
            } else {
                let r = px(0.44 + wave * 1.76);
                let center =
                    at + point(px(0.), px((tail * 11. + progress * 17.).sin() * 8. * tail));
                w.paint_quad(quad(
                    Bounds::new(center - point(r, r), size(r * 2., r * 2.)),
                    r,
                    rgb(paint).opacity(wave),
                    px(0.),
                    rgb(paint),
                    BorderStyle::Solid,
                ));
                if i % 5 == 1 {
                    glint(
                        w,
                        at + point(px(0.), px((tail * 37.).cos() * 11.)),
                        4.3 * wave,
                        paint,
                        wave,
                    );
                }
            }
        }
    }

    // Share one pen between plain and formatted text. Break the trail on
    // line wraps, scroll jumps and pauses so it never crosses older replies.
    #[cfg(not(target_family = "wasm"))]
    fn follow(&self, target: Point<Pixels>, now: Instant) -> Point<Pixels> {
        let point = self.pen.get().map_or(target, |(from, last)| {
            let seconds = now.saturating_duration_since(last).as_secs_f32();
            let delta = target - from;
            if seconds > 0.25 || f32::from(delta.y).abs() > 14. || f32::from(delta.x).abs() > 100. {
                return target;
            }
            #[cfg(target_os = "macos")]
            let fraction = crate::ui::mac::motion::pen_follow(seconds);
            #[cfg(not(target_os = "macos"))]
            let fraction = (seconds * 24.).min(1.);
            from + delta * fraction
        });
        self.pen.set(Some((point, now)));
        point
    }

    #[cfg(not(target_family = "wasm"))]
    fn write_rich(
        &self,
        elapsed: u64,
        last_delta: Option<Instant>,
        crew: Crew,
        offset: Point<Pixels>,
        w: &mut impl SkyPainter,
    ) {
        let Some(target) = self.destination.get() else {
            self.pen.set(None);
            return;
        };
        let now = Instant::now();
        let point = self.follow(target, now) - offset;
        let age = last_delta.map_or(0., |last| now.saturating_duration_since(last).as_secs_f32());
        let fade = (1. - age / (SETTLE as f32 / 1000.)).clamp(0., 1.);
        let phase = elapsed as f32 * 0.018;
        let color = mix(colors().ink, crew.color(), 58);
        glint(w, point, 4.5 + phase.sin() * 1.2, color, fade);
        for i in 1..=3 {
            let t = i as f32 / 4.;
            let at = point + gpui::point(px(-t * 13.), px((phase - i as f32).sin() * 4.));
            glint(w, at, 2.5 * (1. - t), color, fade * (1. - t));
        }
    }

    pub fn track(&self, body: Div, last: Option<(TextLayout, usize)>) -> Div {
        let destination = self.destination.clone();
        body.relative().child(
            canvas(
                move |bounds, w, _| {
                    let tip = last
                        .and_then(|(layout, len)| {
                            Some(
                                layout.position_for_index(len)?
                                    + point(px(6.), layout.line_height() * 0.55),
                            )
                        })
                        .unwrap_or_else(|| bounds.bottom_left());
                    destination.set(w.content_mask().bounds.contains(&tip).then_some(tip));
                },
                |_, _, _, _| (),
            )
            .absolute()
            .inset_0(),
        )
    }

    pub fn measure(&self, text: &str, type_size: u16) -> Div {
        let styled = StyledText::new(text.to_owned());
        let layout = styled.layout().clone();
        let slot = self.layout.clone();
        div()
            .relative()
            .text_size(px(type_size as f32))
            .line_height(relative(ty::LEADING))
            .child(div().opacity(0.).child(styled))
            .child(
                canvas(
                    move |_, w, _| *slot.borrow_mut() = Some((layout, w.content_mask())),
                    |_, _, _, _| (),
                )
                .absolute()
                .inset_0(),
            )
    }
    fn paint(&self, ms: u64, crew: Crew, surface: Point<Pixels>, w: &mut impl InkPainter) {
        let view = self.layout.borrow();
        let Some((layout, _)) = view.as_ref() else {
            return;
        };
        let c = colors();
        let accent = mix(c.lilac, crew.color(), 58);
        let height = layout.line_height();
        let origin = layout.bounds().origin;
        let mut top = origin.y;
        let mut start = 0;
        let mut head = None;
        for line in layout.line_layouts() {
            let raw = &line.unwrapped_layout;
            let mut baseline = top + (height + raw.ascent - raw.descent) / 2.;
            let mut wrap = line.wrap_boundaries.iter().peekable();
            let mut anchor = px(0.);
            for (ri, run) in raw.runs.iter().enumerate() {
                for (gi, g) in run.glyphs.iter().enumerate() {
                    if wrap
                        .peek()
                        .is_some_and(|b| b.run_ix == ri && b.glyph_ix == gi)
                    {
                        wrap.next();
                        anchor = g.position.x;
                        baseline += height;
                    }
                    let index = start + g.index;
                    let Some(&at) = self.times.get(index) else {
                        continue;
                    };
                    let age = ms as f32 - at;
                    if age < 0. {
                        continue;
                    }
                    let t = (age / SETTLE as f32).min(1.);
                    let u = 1. - t;
                    let x = origin.x + (g.position.x - anchor);
                    let y = baseline + g.position.y;
                    let from = point(x, y);
                    if age < SETTLE as f32 {
                        head = Some((from, age));
                    }
                    let offset = if t >= 1. {
                        Point::default()
                    } else {
                        let curl = (index as f32 * 0.61).sin();
                        // Only the arriving letters move. Keep the shaped line,
                        // the speech clock and the pen endpoint independent.
                        #[cfg(target_os = "macos")]
                        let travel = 1. - crate::ui::mac::motion::reveal(t);
                        #[cfg(not(target_os = "macos"))]
                        let travel = u * u;
                        point(
                            px(travel * (6. + 3. * curl)),
                            px(travel * (8. + 4. * curl) - 2.7 * (t * std::f32::consts::PI).sin()),
                        )
                    };
                    let ink = mix(c.ink, accent, (u * 74.) as u32);
                    let color = (!g.is_emoji).then(|| rgb(ink).opacity((t * 2.6).min(1.)).into());
                    w.glyph(from + offset, run.font_id, g.id, raw.font_size, color);
                }
            }
            start += line.len() + 1;
            top += line.size(height).height;
        }
        if let Some((point_at, age)) = head {
            // A single moving pen point with short-lived, dye-colored sparks.
            let fade = pen_opacity(age);
            let time = ms as f32 * 0.001;
            let tip = point_at + point(px(8.), px(-6.));
            #[cfg(target_os = "macos")]
            let tip = self.follow(tip, Instant::now());
            let tip = tip - surface;
            glint(
                w,
                tip,
                6.2 + 1.7 * (time * 21.).sin(),
                mix(c.ink, accent, 33),
                0.94 * fade,
            );
            for i in 0..5 {
                let v = (time * 3.3 + i as f32 * 0.21).fract();
                let phase = time * 4. + i as f32 * 2.4;
                let at = tip
                    + point(
                        px(v * (phase.cos() * 20. - 7.)),
                        px(v * (phase.sin() * 13. - 8.)),
                    );
                glint(
                    w,
                    at,
                    2.7 * (1. - v),
                    mix(c.ink, accent, 64),
                    0.85 * (1. - v) * fade,
                );
            }
        }
    }
}

#[cfg(not(target_family = "wasm"))]
#[derive(Clone)]
pub(in super::super) struct Writing {
    ink: Ink,
    crew: Crew,
    formatted: bool,
    pub last_delta: Option<Instant>,
    elapsed: u64,
    sampled: Instant,
}
#[cfg(not(target_family = "wasm"))]
impl Writing {
    pub fn paint(&self, offset: Point<Pixels>, w: &mut impl InkPainter) {
        let t = self.elapsed + self.sampled.elapsed().as_millis() as u64;
        if self.formatted {
            self.ink
                .write_rich(t, self.last_delta, self.crew, offset, w);
        } else {
            self.ink.paint(t, self.crew, offset, w);
        }
    }
    #[cfg(target_os = "macos")]
    pub fn region(&self, w: &Window) -> Option<Bounds<Pixels>> {
        let region = if self.formatted {
            // The pen breaks its trail beyond 100 × 14 points. Reserve its
            // full reach and glints, even as the cursor wraps onto a new line.
            let tip = self.ink.destination.get()?;
            let reach = point(px(122.), px(27.));
            Bounds::from_corners(tip - reach, tip + reach)
        } else {
            let view = self.ink.layout.borrow();
            let (layout, mask) = view.as_ref()?;
            layout.bounds().dilate(px(42.)).intersect(&mask.bounds)
        };
        let region = region.intersect(&Bounds::new(Point::default(), w.viewport_size()));
        cover(region, w.scale_factor())
    }
}

// GPUI covers fractional content masks outwards. Rounding to the closest
// pixel here could shave a row of pixels from a partially scrolled glyph.
#[cfg(target_os = "macos")]
fn cover(region: Bounds<Pixels>, scale: f32) -> Option<Bounds<Pixels>> {
    (!region.is_empty()).then(|| {
        Bounds::from_corners(
            region
                .origin
                .map(|p| px((f32::from(p) * scale).floor() / scale)),
            region
                .bottom_right()
                .map(|p| px((f32::from(p) * scale).ceil() / scale)),
        )
    })
}

#[cfg(not(target_family = "wasm"))]
impl Chat {
    pub(in crate::ui::wisp) fn ink_layer(
        &self,
        reduced: bool,
        stage: Option<V>,
        _owner: WeakEntity<Companion>,
    ) -> impl IntoElement + use<> {
        let slot = self.slot.clone();
        let live = (self.typing.is_some() || self.agent.streaming())
            && self.library.is_none()
            && !reduced
            && !(stage.is_some() && self.editing());
        let ink = self.ink.clone();
        let elapsed = self.elapsed();
        let sampled = Instant::now();
        let last_delta = self.agent.last_delta;
        let waiting = self.agent.streaming()
            && self
                .agent
                .pending
                .as_ref()
                .is_some_and(|t| t.reply.is_empty());
        let formatted = self.agent.streaming()
            && self
                .agent
                .pending
                .as_ref()
                .is_some_and(|t| !Ink::simple(&t.reply));
        let crew = look().crew;
        canvas(
            |_, _, _| (),
            move |_, _, w, _cx| {
                let elapsed = elapsed + sampled.elapsed().as_millis() as u64;
                let writing = elapsed
                    .checked_sub(dialogue::THINK_MS)
                    .filter(|_| live && !waiting)
                    .map(|elapsed| Writing {
                        ink: ink.clone(),
                        crew,
                        formatted,
                        last_delta,
                        elapsed,
                        sampled: Instant::now(),
                    });
                #[cfg(target_os = "macos")]
                if stage.is_some() {
                    let separate = _owner
                        .update(_cx, |s, cx| s.overlay.layout_ink(writing.as_ref(), w, cx))
                        .unwrap_or(false);
                    if separate {
                        return;
                    }
                    // The cast crosses both panes. Use GPUI for that arc, for
                    // compact layouts without a stage, and on drawable failure.
                    if live && w.is_window_active() && w.is_visible() {
                        w.request_animation_frame();
                    }
                }
                if !live {
                    return;
                }
                if let Some(writing) = writing {
                    let mask = (!formatted)
                        .then(|| ink.layout.borrow().as_ref().map(|(_, m)| *m))
                        .flatten();
                    w.with_content_mask(mask, |w| writing.paint(Point::default(), w));
                } else if let Some(t) = elapsed.checked_sub(dialogue::THINK_MS) {
                    ink.cast(t % dialogue::THINK_MS, None, crew, w);
                } else {
                    let origin = stage.and_then(|drift| {
                        let (b, mask) = slot.0.get()?;
                        let side = b.size.width;
                        let source =
                            b.center() + point(side * (drift.0 + 0.13), side * (drift.1 - 0.10));
                        (mask.bounds.contains(&source) && side > px(295.)).then_some(source)
                    });
                    ink.cast(elapsed, origin, crew, w);
                }
            },
        )
        .absolute()
        .inset_0()
    }
}

#[cfg(test)]
mod tests {
    use super::{Choice, Ink, Turn, dialogue::THINK_MS};

    #[cfg(target_os = "macos")]
    #[test]
    fn ink_mask_covers_partially_scrolled_pixels_at_both_scales() {
        use gpui::{Bounds, point, px};
        let start = point(px(12.75), px(3.25));
        let end = point(px(28.125), px(41.625));
        let region = Bounds::from_corners(start, end);
        for (scale, top_left, bottom_right) in [
            (1., point(px(12.), px(3.)), point(px(29.), px(42.))),
            (2., point(px(12.5), px(3.)), point(px(28.5), px(42.))),
        ] {
            assert_eq!(
                super::cover(region, scale),
                Some(Bounds::from_corners(top_left, bottom_right))
            );
            assert!(super::cover(Bounds::from_corners(start, start), scale).is_none());
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn pen_glides_between_letters_and_snaps_to_new_lines_or_scroll_positions() {
        use gpui::{point, px};
        use std::time::{Duration, Instant};
        let ink = Ink::default();
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let p = |x, y| point(px(x), px(y));
        assert_eq!(ink.follow(p(1., 0.), start), p(1., 0.));
        let step = ink.follow(p(26., 0.), at(8));
        assert!(step.x > px(1.) && step.x < px(26.));
        assert_eq!(ink.follow(p(1., 20.), at(16)), p(1., 20.));
        assert_eq!(ink.follow(p(184., 20.), at(24)), p(184., 20.));
        assert_eq!(ink.follow(p(200., 20.), at(300)), p(200., 20.));
    }

    #[test]
    fn pen_fades_between_letters_and_vanishes_at_settle() {
        assert_eq!(super::pen_opacity(75.), 1.);
        assert!(super::pen_opacity(100.) > super::pen_opacity(150.));
        assert_eq!(super::pen_opacity(super::SETTLE as f32), 0.);
    }

    #[test]
    fn burst_letters_have_distinct_onsets_and_keep_utf8_clusters() {
        let mut ink = Ink::default();
        ink.update_stream("A🌙B", THINK_MS + 10);
        assert!(ink.times[0] < ink.times[1]);
        assert_eq!(ink.times[1], ink.times[4]);
        assert!(ink.times[4] < ink.times[5]);
        let first = ink.times.clone();
        ink.update_stream("A🌙B finished", THINK_MS + 30);
        assert_eq!(&ink.times[..6], first.as_ref());
        ink.update_stream("A☀️B finished", THINK_MS + 80);
        assert_eq!(ink.times[0], first[0]);
        assert!(ink.times[1] >= 80.);
    }

    #[test]
    fn letter_timing_and_voice_share_the_pause() {
        let t = Turn {
            provider: None,
            offers: vec![],
            sent_at: None,
            question: String::new(),
            reply: "Hi! 🌙 Hello.".into(),
            topic: Choice::Hello,
            lesson: None,
        };
        let ink = Ink::new(&t);
        assert_eq!(ink.times.len(), t.reply.len());
        assert_eq!(ink.times[4], ink.times[7]);
        assert!(ink.times[3] - ink.times[2] > 4. * ink.times[1]);
        let mut previous = 0;
        for ms in 0..=THINK_MS + t.duration() {
            let time = ink.voiced(ms, &t);
            assert!(time >= previous);
            previous = time;
        }
    }
}
