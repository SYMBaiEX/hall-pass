//! The same weekly study card backs the Mac dashboard and the Cloud workspace.
use super::*;
use material::{Level, fill as finish, number, surface};

#[cfg_attr(test, derive(Default))]
struct WeeklyProgress {
    has_history: bool,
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
            has_history: !self.p.history.is_empty() || !self.p.days.is_empty(),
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
            has_history: progress["rewards"]["counts"][7]
                .as_u64()
                .unwrap_or_default()
                > 0
                || progress["queue"]
                    .as_object()
                    .is_some_and(|queue| queue.values().any(|record| record["missed"] == true)),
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
    fn has_credit(&self) -> bool {
        self.lessons > 0 || self.xp > 0 || self.stars > 0 || self.passed_today || self.streak > 0
    }

    fn heading(&self) -> &'static str {
        if self.has_history || self.has_credit() || self.studied.contains(&true) {
            "This week"
        } else {
            "Your first study day"
        }
    }

    fn goal_label(&self, days: usize) -> String {
        match (days, self.target) {
            (0, 0) => "Study days".into(),
            (0, 1) => "1 day a week".into(),
            (0, target) => format!("{target} days a week"),
            (1, 0) => "1 day this week".into(),
            (_, 0) => format!("{days} days this week"),
            (_, 1) => format!("{days} of 1 study day"),
            (_, target) => format!("{days} of {target} study days"),
        }
    }

    fn guidance(&self) -> &'static str {
        if self.has_credit() {
            "Pass a new lesson or review one you’ve finished to earn a star."
        } else if cfg!(target_family = "wasm") {
            "Pass a lesson to mark a study day and earn a star. Retry at your own pace."
        } else {
            "Submit an answer to mark a study day. Pass the lesson to earn a star. Retry at your own pace."
        }
    }

    fn render(self, cx: &Cx, two_column: bool, set_goal: Act, medals: Act) -> Div {
        let days = self.studied.iter().filter(|&&done| done).count();
        let (tier, league) = achievements::league_for_xp(self.xp);
        let mut week = row().justify_between();
        let day_names = if cfg!(not(any(target_os = "ios", target_family = "wasm"))) {
            ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"]
        } else {
            ["M", "T", "W", "T", "F", "S", "S"]
        };
        for (i, day) in day_names.into_iter().enumerate() {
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
        if cfg!(not(any(target_os = "ios", target_family = "wasm"))) {
            #[cfg(target_os = "macos")]
            let summary =
                mac::kit::week_summary(self.heading(), self.goal_label(days), days, self.target);
            #[cfg(not(target_os = "macos"))]
            let summary = col()
                .min_w_0()
                .gap(px(space::XS))
                .child(
                    row()
                        .gap(px(space::XS))
                        .child(icon("calendar", mark::MEDIUM, colors().soft))
                        .child(title(self.heading(), ty::SMALL_TITLE)),
                )
                .child(txt(self.goal_label(days), ty::CONTROL, colors().ink))
                .when(self.target > 0, |v| v.child(bar(days, self.target, true)));
            let week = week.w_full().max_w(px(320.));
            let grid = if two_column {
                row().gap(px(space::LG)).child(summary.flex_1()).child(week)
            } else {
                col().gap(px(space::SM)).child(summary).child(week)
            };
            return card()
                .p(px(look().space(space::MD)))
                .gap(px(space::SM))
                .child(grid)
                .when(self.stars > 0, |v| v.child(daily_stars(self.stars)))
                .child(txt(self.guidance(), ty::META, colors().soft))
                .child(
                    row()
                        .flex_wrap()
                        .gap(px(space::SM))
                        .child({
                            #[cfg(target_os = "macos")]
                            {
                                mac::kit::weekly_goal(cx, self.target)
                            }
                            #[cfg(not(target_os = "macos"))]
                            {
                                link(cx, "Set goal", set_goal)
                            }
                        })
                        .child(link(cx, "Medals", medals)),
                );
        }
        let header = if self.streak == 0 {
            row()
                .gap(px(space::XS))
                .child(icon("calendar", mark::LARGE, colors().accent))
                .child(title(self.heading(), ty::SMALL_TITLE).flex_1().min_w_0())
        } else {
            row()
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
                            } else {
                                "A review counts too"
                            },
                            ty::META,
                            colors().soft,
                        )),
                )
        };
        let weekly = surface(
            col()
                .gap(px(space::SM))
                .child(
                    row()
                        .justify_between()
                        .gap(px(space::SM))
                        .child(
                            txt(self.goal_label(days), ty::CONTROL, colors().ink)
                                .font_weight(FontWeight::SEMIBOLD)
                                .flex_1()
                                .min_w_0(),
                        )
                        .child(link(cx, "Set goal", set_goal).flex_none()),
                )
                .when(days > 0 && self.target > 0, |v| {
                    v.child(bar(days, self.target, true))
                })
                .child(week),
            Level::Well,
        )
        .p(px(look().space(space::SM)))
        .rounded(px(look().corner(radius::CONTROL)));
        let activity = col()
            .gap(px(space::SM))
            .child(if self.stars > 0 {
                daily_stars(self.stars)
            } else {
                col()
                    .gap(px(space::XS))
                    .when(!self.has_credit(), |v| {
                        v.child(title("What counts", ty::CONTROL))
                    })
                    .child(txt(self.guidance(), ty::CONTROL, colors().soft))
            })
            .when(self.lessons > 0 && look().modern(), |v| {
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
            .when(self.has_credit(), |v| {
                v.child(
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
            })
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

#[cfg(test)]
mod tests {
    use super::WeeklyProgress;

    #[test]
    fn first_visit_explains_study_without_a_zero_score() {
        let fresh = WeeklyProgress {
            target: 3,
            ..Default::default()
        };
        assert!(!fresh.has_credit());
        assert_eq!(fresh.heading(), "Your first study day");
        assert_eq!(fresh.goal_label(0), "3 days a week");
        assert!(fresh.guidance().contains("Retry at your own pace"));
        assert_eq!(
            fresh.guidance().contains("Submit an answer"),
            !cfg!(target_family = "wasm")
        );
    }

    #[test]
    fn an_attempt_counts_on_the_calendar_without_awarding_a_star() {
        let mut week = WeeklyProgress {
            target: 1,
            has_history: true,
            ..Default::default()
        };
        assert_eq!(week.heading(), "This week");
        assert_eq!(week.goal_label(0), "1 day a week");
        week.studied[0] = true;
        assert_eq!(week.goal_label(1), "1 of 1 study day");
        assert!(!week.has_credit());
        assert!(week.guidance().contains("Retry"));
    }

    #[test]
    fn a_break_preserves_previous_lessons_and_invites_review() {
        let returning = WeeklyProgress {
            lessons: 2,
            target: 5,
            ..Default::default()
        };
        assert!(returning.has_credit());
        assert_eq!(returning.heading(), "This week");
        assert_eq!(returning.goal_label(0), "5 days a week");
        assert_eq!(returning.goal_label(1), "1 of 5 study days");
        assert!(returning.guidance().contains("review"));
    }
}
