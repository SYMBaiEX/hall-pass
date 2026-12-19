//! The same weekly study card backs the Mac dashboard and the Cloud workspace.
use super::*;
use material::{Level, fill as finish, number, surface};

struct WeeklyProgress {
    studied: [bool; 7],
    today_index: usize,
    passed_today: bool,
    target: usize,
    streak: usize,
    stars: usize,
    lessons: usize,
    xp: usize,
}

#[cfg(not(target_family = "wasm"))]
impl Hall {
    pub(super) fn dashboard_week(&self, cx: &Cx, two_column: bool) -> Div {
        use chrono::Datelike;
        let day = today();
        let week = learning::week(&self.p, day, self.p.goal());
        WeeklyProgress {
            studied: week.studied,
            today_index: day.weekday().num_days_from_monday() as usize,
            passed_today: self.p.days.contains(&day),
            target: week.target,
            streak: self.p.streak(day),
            stars: self.p.daily_stars(day),
            lessons: self.p.completed.len(),
            xp: self.p.xp(),
        }
        .render(
            cx,
            two_column,
            Act::Go(Page::Profile),
            Act::Go(Page::Awards),
        )
    }
}

#[cfg(target_family = "wasm")]
impl Workspace {
    pub(super) fn dashboard_week(&self, cx: &Cx, two_column: bool) -> Div {
        let progress = &self.progress;
        let today_index = progress["todayIndex"].as_u64().unwrap_or(0).min(6) as usize;
        WeeklyProgress {
            studied: std::array::from_fn(|i| i <= today_index && progress["week"][i] == true),
            today_index,
            passed_today: progress["rewards"]["todayCounted"] == true,
            target: progress["goal"].as_u64().unwrap_or(3).min(7) as usize,
            streak: progress["streak"].as_u64().unwrap_or_default() as usize,
            stars: progress["dailyStars"].as_u64().unwrap_or_default() as usize,
            lessons: self.stats.lessons_passed(),
            xp: progress["rewards"]["xp"].as_u64().unwrap_or_default() as usize,
        }
        .render(
            cx,
            two_column,
            Act::Nav(Nav::To(Page::Settings)),
            Act::Nav(Nav::To(Page::Achievements)),
        )
    }
}

impl WeeklyProgress {
    fn render(self, cx: &Cx, two_column: bool, set_goal: Act, medals: Act) -> Div {
        let days = self.studied.iter().filter(|&&done| done).count();
        let (tier, league) = achievements::league_for_xp(self.xp);
        let mut week = row().justify_between();
        for (i, day) in ["M", "T", "W", "T", "F", "S", "S"].into_iter().enumerate() {
            let today = i == self.today_index;
            let done = self.studied[i];
            week = week.child(
                col()
                    .items_center()
                    .gap(px(space::XS))
                    .child(
                        txt(
                            day,
                            ty::LABEL,
                            if today {
                                colors().accent
                            } else {
                                colors().soft
                            },
                        )
                        .font_weight(FontWeight::BOLD),
                    )
                    .child(
                        row()
                            .size(px(layout::CALENDAR_DAY))
                            .rounded_full()
                            .border_1()
                            .border_color(rgb(if today || done {
                                colors().accent
                            } else {
                                colors().edge
                            }))
                            .bg(rgb(if done {
                                colors().studied
                            } else {
                                colors().deep
                            }))
                            .items_center()
                            .justify_center()
                            .when(done, |v| {
                                v.child(
                                    row()
                                        .size(px(layout::CALENDAR_DAY - space::XS))
                                        .rounded_full()
                                        .bg(rgb(colors().accent))
                                        .items_center()
                                        .justify_center()
                                        .child(icon("check", mark::SMALL, colors().on_primary)),
                                )
                            })
                            .when(!done && today, |v| {
                                v.child(
                                    div()
                                        .size(px(layout::TODAY_DOT))
                                        .rounded_full()
                                        .bg(rgb(colors().ink)),
                                )
                            }),
                    ),
            )
        }
        let header = row()
            .gap(px(space::SM))
            .child(
                row()
                    .size(px(layout::STREAK))
                    .shadow(material::contact())
                    .bg(grad(colors().ember_top, colors().ember_bottom))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(colors().ember_edge))
                    .justify_center()
                    .child(insignia::badge(
                        "flame",
                        0,
                        insignia::Finish::Emblem,
                        mark::FLAME as f32,
                    )),
            )
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .child(
                        row()
                            .gap(px(space::XS))
                            .flex_wrap()
                            .child(number(self.streak.to_string(), ty::COUNTER, colors().ink))
                            .child(title("day streak", ty::SMALL_TITLE)),
                    )
                    .child(txt(
                        if self.passed_today {
                            "Today’s practice is complete"
                        } else if self.streak > 0 {
                            "Keep your streak alive"
                        } else {
                            "Finish a lesson to start"
                        },
                        ty::META,
                        colors().soft,
                    )),
            );
        let weekly = surface(
            col()
                .gap(px(space::SM))
                .child(
                    row()
                        .justify_between()
                        .gap(px(space::SM))
                        .child(
                            txt(
                                if self.target > 0 {
                                    format!("{days} of {} study days", self.target)
                                } else {
                                    format!("{days} days this week")
                                },
                                ty::CONTROL,
                                colors().ink,
                            )
                            .font_weight(FontWeight::SEMIBOLD)
                            .flex_1()
                            .min_w_0(),
                        )
                        .child(link(cx, "Set goal", set_goal).flex_none()),
                )
                .when(self.target > 0, |v| v.child(bar(days, self.target, true)))
                .child(week),
            Level::Well,
        )
        .p(px(look().space(space::SM)))
        .rounded(px(look().corner(radius::CONTROL)));
        let activity = col()
            .gap(px(space::SM))
            .child(daily_stars(self.stars))
            .when(look().modern(), |v| {
                v.child(
                    row()
                        .justify_between()
                        .child(txt("Lessons passed", ty::CONTROL, colors().soft))
                        .child(
                            txt(self.lessons.to_string(), ty::BODY, colors().ink)
                                .font_family(look().mono()),
                        ),
                )
            });
        let footer = row()
            .justify_between()
            .child(
                row()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::XS))
                    .child(insignia::badge(
                        "shield",
                        tier,
                        insignia::Finish::Emblem,
                        f32::from(mark::LARGE),
                    ))
                    .child(title(league, ty::SMALL_TITLE).flex_1().min_w_0()),
            )
            .child(link(cx, "Medals", medals).flex_none());
        if two_column {
            card()
                .px(px(look().space(space::LG)))
                .py(px(look().space(space::MD)))
                .bg(finish(Level::Panel))
                .child(
                    row()
                        .items_start()
                        .gap(px(look().space(space::XL)))
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .gap(px(space::MD))
                                .child(header)
                                .child(weekly),
                        )
                        .child(
                            col()
                                .flex_1()
                                .min_w_0()
                                .gap(px(space::MD))
                                .child(activity)
                                .child(rule())
                                .child(footer),
                        ),
                )
        } else {
            // On short dashboards the weekly sidebar sets the height of both
            // cards. Leave room for the overview tabs above the study bar.
            let width = viewport().inner();
            let compact = width < 620.;
            let gap = if width >= 900. && viewport().height < layout::COMPACT_HEIGHT {
                space::XS
            } else if compact {
                space::SM
            } else {
                space::MD
            };
            card()
                .px(px(look().space(if compact {
                    space::MD
                } else {
                    space::LG
                })))
                .py(px(look().space(if compact {
                    space::SM
                } else {
                    space::MD
                })))
                .gap(px(gap))
                .bg(finish(Level::Panel))
                .child(header)
                .child(weekly)
                .child(activity)
                .child(rule())
                .child(footer)
        }
    }
}
