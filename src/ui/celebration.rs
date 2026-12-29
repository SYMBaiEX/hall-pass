//! Present only the changes caused by this submission. Nothing here grants credit.
use super::*;
use achievements::Journey;
#[path = "reward_receipt.rs"]
mod reward_receipt;
use insignia::Finish;
use reward_receipt::Unlock;
use std::{f32::consts::TAU, time::Instant};

pub(super) struct Celebration {
    start: Instant,
    medals: Vec<Unlock>,
    xp: u16,
    total: usize,
    milestone: &'static str,
}

const REWARD_MARK: f32 = 72.;
const REWARD_EDGE_MARGIN: f32 = 48.;
const REWARD_COMPACT_BREAKPOINT: f32 = 740.;
const REWARD_MEDIUM_BREAKPOINT: f32 = 1120.;
const REWARD_COMPACT_WIDTH: f32 = 332.;
const REWARD_MEDIUM_WIDTH: f32 = 420.;
const REWARD_DESKTOP_WIDTH: f32 = 500.;
const XP_COLUMN_COMPACT: f32 = 56.;
const XP_COLUMN: f32 = 68.;

fn reward_max_width(viewport_width: f32) -> f32 {
    let preferred = if viewport_width < REWARD_COMPACT_BREAKPOINT {
        REWARD_COMPACT_WIDTH
    } else if viewport_width < REWARD_MEDIUM_BREAKPOINT {
        REWARD_MEDIUM_WIDTH
    } else {
        REWARD_DESKTOP_WIDTH
    };
    let inside_window = viewport_width - REWARD_EDGE_MARGIN - space::SM;
    preferred.min(inside_window.max(0.))
}

// Let the completed track register before the next one starts filling.
#[cfg(target_os = "macos")]
fn level_crossing(previous: usize, total: usize, t: f32) -> (usize, f32) {
    let threshold = (previous / XP_PER_LEVEL + 1) * XP_PER_LEVEL;
    let to_level = threshold - previous;
    let remainder = total - threshold;
    let added = if t < 0.4 {
        (to_level as f32 * mac::motion::reveal(t / 0.4)).round() as usize
    } else if t < 0.55 {
        to_level
    } else {
        to_level + (remainder as f32 * mac::motion::reveal((t - 0.55) / 0.45)).round() as usize
    };
    let progress = if added == to_level && t < 0.55 {
        1.
    } else {
        ((previous + added) % XP_PER_LEVEL) as f32 / XP_PER_LEVEL as f32
    };
    (added, progress)
}

impl Celebration {
    pub fn earned(
        xp: u16,
        profile: &Profile,
        before: Journey,
        milestone: &'static str,
        day: chrono::NaiveDate,
        name: &str,
    ) -> Option<Self> {
        let after = Journey::from_profile(profile, day);
        let medals = reward_receipt::unlocks(&before, &after, name);
        (xp > 0 || !medals.is_empty()).then(|| Self {
            start: Instant::now(),
            medals,
            xp,
            total: profile.xp(),
            milestone,
        })
    }

    pub fn receipt(&self) -> impl Iterator<Item = Stateful<Div>> + use<'_> {
        reward_receipt::receipt(&self.medals)
    }

    // The dock shares this saved event's clock, even across redraws and
    // successive medal cards. An unsaved submission has no celebration.
    #[cfg(target_os = "macos")]
    pub(super) fn companion_beat(&self) -> Option<f32> {
        let t = self.start.elapsed().as_secs_f32() / 0.85;
        (t < 1.).then_some(t)
    }

    fn interval(&self) -> f32 {
        if self.medals.is_empty() {
            effect::XP_SECONDS
        } else {
            effect::MEDAL_SECONDS
        }
    }

    // Sleep during the reading pause. Reduced motion needs only the page changes.
    pub fn schedule(&self, cx: &mut Cx) {
        let start = self.start;
        let interval = self.interval();
        let cards = self.medals.len().max(1);
        cx.spawn(async move |this, cx| {
            for i in 1..=cards {
                for offset in [0.26, 0.] {
                    let due = Duration::from_secs_f32(interval * i as f32 - offset);
                    cx.background_executor()
                        .timer(due.saturating_sub(start.elapsed()))
                        .await;
                    let current = this.update(cx, |s, cx| {
                        let active = s.celebration.as_ref().is_some_and(|r| r.start == start);
                        if active {
                            cx.notify()
                        }
                        active
                    });
                    if !matches!(current, Ok(true)) {
                        return;
                    }
                }
            }
        })
        .detach();
    }

    pub fn display(&self, w: &Window, reduced: bool) -> Option<Stateful<Div>> {
        let elapsed = self.start.elapsed().as_secs_f32();
        let i = (elapsed / self.interval()) as usize;
        if i >= self.medals.len().max(1) {
            return None;
        }
        let age = elapsed - self.interval() * i as f32;
        let remaining = self.interval() - age;
        if !reduced && (age < 1.45 || remaining <= 0.27) {
            w.request_animation_frame();
        }
        let c = colors();
        let level = 1 + self.total / XP_PER_LEVEL;
        let previous = self.total.saturating_sub(self.xp.into());
        let promoted = level > 1 + previous / XP_PER_LEVEL;
        let detail = if promoted {
            format!("Level {level} unlocked")
        } else {
            format!(
                "{} XP to level {}",
                XP_PER_LEVEL - self.total % XP_PER_LEVEL,
                level + 1
            )
        };
        let (symbol, tier, finish, name, reason) = match self.medals.get(i) {
            Some(m) => (
                m.symbol,
                m.tier,
                Finish::Earned,
                m.name.clone(),
                m.reason.clone(),
            ),
            None => (
                "xp",
                2,
                Finish::Emblem,
                self.milestone.to_string(),
                detail.clone(),
            ),
        };
        let viewport_width = viewport().width;
        let compact = viewport_width < REWARD_COMPACT_BREAKPOINT;
        let tight = viewport_width < REWARD_MEDIUM_BREAKPOINT;
        let max_width = reward_max_width(viewport_width);
        let xp_width = if compact {
            XP_COLUMN_COMPACT
        } else {
            XP_COLUMN
        };
        let opacity = if reduced {
            1.
        } else {
            (age * 8.).min(remaining * 4.).min(1.)
        };
        let t = if reduced {
            1.
        } else {
            (elapsed / 1.05).min(1.)
        };
        let added = (self.xp as f32 * (1. - (1. - t).powi(3))).round() as usize;
        let progress = ((previous + added) % XP_PER_LEVEL) as f32 / XP_PER_LEVEL as f32;
        #[cfg(target_os = "macos")]
        let (added, progress) = if promoted && !reduced && look().modern() {
            level_crossing(previous, self.total, t)
        } else {
            (added, progress)
        };
        // Fade the old level's full stripe before resetting its width.
        #[cfg(target_os = "macos")]
        let fill_opacity = if promoted && !reduced && look().modern() {
            ((t - 0.55).abs() / 0.08).min(1.)
        } else {
            1.
        };
        #[cfg(not(target_os = "macos"))]
        let fill_opacity = 1.;
        let tempo = if reduced { 2. } else { age };
        let size = match finish {
            Finish::Emblem => 38.,
            _ => 52.,
        };
        #[cfg(target_os = "macos")]
        let scale = mac::motion::medal_scale(tempo);
        #[cfg(not(target_os = "macos"))]
        let scale = 1. - 0.72 * (-7.6 * tempo).exp() * (14. * tempo).cos();
        let side = size * scale;
        let label = if self.xp > 0 {
            format!("{name}. {reason}. Plus {} XP. {detail}", self.xp)
        } else {
            format!("{name}. {reason}")
        };
        // Phone study bars share a narrow row with music, keyboard and Guide.
        // Keep the transient success short; the receipt contains every medal and reason.
        if cfg!(target_os = "ios") && compact {
            let status = if self.medals.get(i).is_some() {
                "Reward earned"
            } else {
                self.milestone
            };
            return Some(
                row()
                    .id("study-reward")
                    .role(Role::Status)
                    .aria_label(label)
                    .opacity(opacity)
                    .flex_none()
                    .gap(px(space::XS))
                    .child(insignia::badge(symbol, tier, finish, 24.))
                    .child(
                        col()
                            .child(
                                txt(status, ty::CONTROL, c.ink).font_weight(FontWeight::SEMIBOLD),
                            )
                            .when(self.xp > 0, |v| {
                                v.child(material::number(
                                    format!("+{} XP", self.xp),
                                    ty::CONTROL,
                                    c.xp(),
                                ))
                            }),
                    ),
            );
        }
        let level_label = if tight {
            format!("Lv. {level}")
        } else if promoted {
            detail
        } else {
            format!("Level {level}")
        };
        let mark = div()
            .relative()
            .w(px(REWARD_MARK))
            .h(px(42.))
            .flex_none()
            .when(tempo < 1.45, |v| v.child(sparks(tempo, c.medals[tier])))
            .child(
                div()
                    .absolute()
                    .left(px((REWARD_MARK - side) / 2.))
                    .bottom(px(1. + (size - side) * 0.5))
                    .child(insignia::badge(symbol, tier, finish, side)),
            );
        Some(
            row()
                .id("study-reward")
                .role(Role::Status)
                .aria_label(label)
                .opacity(opacity)
                .min_w_0()
                .max_w(px(max_width))
                .mr(px(REWARD_EDGE_MARGIN))
                .overflow_hidden()
                .gap(px(space::XS))
                .child(mark)
                .child(
                    col()
                        .min_w_0()
                        .child(
                            txt(name, ty::CONTROL, c.ink)
                                .font_weight(FontWeight::SEMIBOLD)
                                .line_height(px(18.))
                                .truncate(),
                        )
                        .child(
                            txt(reason, ty::META, c.soft)
                                .line_height(px(17.))
                                .truncate(),
                        ),
                )
                .when(self.xp > 0, |r| {
                    r.child(
                        col()
                            .flex_none()
                            .w(px(xp_width))
                            .ml(px(if compact { 0. } else { space::SM }))
                            .gap(px(3.))
                            .child(
                                material::number(
                                    format!("+{added} XP"),
                                    if compact { ty::CONTROL } else { ty::BODY },
                                    c.xp(),
                                )
                                .line_height(px(if compact { 18. } else { 20. }))
                                .truncate(),
                            )
                            .child(
                                div()
                                    .w(px(xp_width))
                                    .h(px(3.))
                                    .rounded_full()
                                    .bg(rgb(c.strong_edge))
                                    .child(
                                        div()
                                            .h_full()
                                            .rounded_full()
                                            .bg(rgb(c.xp()))
                                            .opacity(fill_opacity)
                                            .w(relative(progress)),
                                    ),
                            ),
                    )
                    .when(!compact && !self.medals.is_empty(), |r| {
                        r.child(
                            txt(level_label, ty::META, c.ink)
                                .flex_none()
                                .line_height(px(17.))
                                .truncate(),
                        )
                    })
                }),
        )
    }
}

// A paired orbit breaks into small, staggered glints around the die.
// All trajectories are local to the seal, independent of window size.
fn sparks(age: f32, metal: u32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |area, (), w, _| {
            let origin = area.center() - point(px(0.), px(6.));
            let pos = |theta: f32, radius: f32| {
                origin + point(px(theta.cos() * radius), px(theta.sin() * radius))
            };
            for side in [0., TAU / 2.] {
                let t = (age / 0.95).min(1.);
                let start = side + TAU * t * (1.5 - 0.5 * t);
                let mut arc = PathBuilder::stroke(px(1.5));
                for j in 0..=32 {
                    let p = pos(start + 2.4 * j as f32 / 32., 20. + 16. * t);
                    if j == 0 {
                        arc.move_to(p)
                    } else {
                        arc.line_to(p)
                    }
                }
                if let Ok(path) = arc.build() {
                    w.paint_path(path, rgba(metal << 8 | ((1. - t) * 220.) as u32));
                }
            }
            for j in 0..24 {
                let seed = j as f32;
                let theta = 2.399963 * seed;
                let t =
                    (age - (seed * 0.378).fract() * 0.32) / (0.72 + 0.35 * (seed * 0.77).fract());
                if !(0.0..1.0).contains(&t) {
                    continue;
                }
                let radius = 15. + (1. - (1. - t).powi(3)) * (17. + 22. * (seed * 0.53).fract());
                let center =
                    pos(theta + 0.38 * t, radius) + point(px(0.), px(40. * t * t - 25. * t));
                let shine = (t * TAU * 0.5).sin();
                let color = if j % 3 == 0 {
                    metal
                } else {
                    colors().confetti[j % 7]
                };
                let a = rgba(color << 8 | (shine * 235.) as u32);
                let len = (1.4 + 2.7 * (seed * 0.31).fract()) * shine;
                for (x, y) in [(len, 0.65), (0.65, len)] {
                    w.paint_quad(fill(
                        Bounds::new(center - point(px(x), px(y)), size(px(x * 2.), px(y * 2.))),
                        a,
                    ));
                }
            }
        },
    )
    .absolute()
    .inset_0()
    .size_full()
}
#[cfg(test)]
mod tests {
    use super::{
        Celebration, Journey, Profile, REWARD_COMPACT_WIDTH, REWARD_DESKTOP_WIDTH,
        REWARD_EDGE_MARGIN, REWARD_MEDIUM_WIDTH, reward_max_width, today,
    };

    #[cfg(target_os = "macos")]
    #[test]
    fn crossing_a_level_holds_the_full_track_and_lands_on_the_saved_total() {
        let level = super::XP_PER_LEVEL;
        for remainder in [0, 17] {
            let sample = |t| super::level_crossing(level - 3, level + remainder, t);
            assert_eq!(sample(0.), (0, (level - 3) as f32 / level as f32));
            assert_eq!(sample(0.45), (3, 1.));
            assert_eq!(sample(1.), (3 + remainder, remainder as f32 / level as f32));
            for frame in 1..=120 {
                let (added, fill) = sample(frame as f32 / 120.);
                assert!(added >= sample((frame - 1) as f32 / 120.).0);
                assert!((0.0..=1.0).contains(&fill));
            }
        }
    }

    #[test]
    fn reward_width_tightens_by_breakpoint_and_stays_inside_the_window() {
        assert_eq!(reward_max_width(1440.), REWARD_DESKTOP_WIDTH);
        assert_eq!(reward_max_width(1000.), REWARD_MEDIUM_WIDTH);
        assert_eq!(reward_max_width(700.), REWARD_COMPACT_WIDTH);
        for width in [320., 700., 1000., 1440.] {
            assert!(reward_max_width(width) + REWARD_EDGE_MARGIN < width);
        }
    }

    #[test]
    fn first_code_pass_yields_all_medals_then_only_new_credit() {
        let mut p = Profile::default();
        let before = Journey::from_profile(&p, today());
        let date = today();
        p.days.insert(date);
        p.completed.insert("one".into(), date);
        p.history.push(("one".into(), date, true));
        p.coding.insert("one".into());
        p.points.insert("one".into(), 30);
        let first = Celebration::earned(30, &p, before, "Lesson complete", date, "Wisp").unwrap();
        let symbols = first.medals.iter().map(|m| m.symbol).collect::<Vec<_>>();
        assert_eq!(
            symbols,
            ["graduation-cap", "code-xml", "calendar-days", "book-check"]
        );
        assert_eq!(first.receipt().count(), 3);
        assert_eq!((first.xp, first.total), (30, 30));
        assert_eq!(first.medals[0].name, "Scholar  ·  Bronze");
        assert_eq!(first.medals[0].reason, "Passed 1 lesson");
        assert_eq!(first.medals[1].name, "Code artisan  ·  Bronze");
        assert_eq!(first.medals[1].reason, "Solved 1 coding exercise");
        assert_eq!(first.medals[2].reason, "First day of study");
        let before = Journey::from_profile(&p, today());
        p.history.push(("one".into(), date, true));
        assert!(Celebration::earned(0, &p, before, "Review", date, "Kip").is_none());
        let before = Journey::from_profile(&p, today());
        p.completed.insert("two".into(), date);
        p.points.insert("two".into(), 10);
        let next = Celebration::earned(10, &p, before, "Lesson complete", date, "Wisp").unwrap();
        assert!(next.medals.is_empty());
        assert_eq!((next.xp, next.total), (10, 40));
    }

    #[test]
    fn next_day_review_can_earn_medals_without_xp() {
        let mut p = Profile::default();
        let date = today();
        let yesterday = date.pred_opt().unwrap();
        p.days.insert(yesterday);
        p.history.push(("one".into(), yesterday, true));
        let before = Journey::from_profile(&p, today());
        p.history.push(("one".into(), date, true));
        p.days.insert(date);
        p.record = 2;
        let result = Celebration::earned(0, &p, before, "Review", date, "Kip").unwrap();
        assert_eq!(result.xp, 0);
        assert_eq!(result.medals.len(), 3);
        assert_eq!(result.medals[2].name, "Quest complete  ·  Second look");
        assert_eq!(result.medals[0].reason, "Studied 2 days in a row");
        assert_eq!(result.medals[1].name, "Recall  ·  Bronze");
    }
}
