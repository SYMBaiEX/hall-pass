//! Shared profile. The hosts provide account controls, an avatar and progress facts.
use super::profile_tokens as pt;
use super::*;
use achievements::{Achievements, XP_PER_LEVEL};
use chrono::{Datelike, NaiveDate};
use gpui_component::tooltip::Tooltip;

pub(super) struct Identity {
    pub name: String,
    pub xp: usize,
    pub streak: usize,
    pub record: usize,
    pub completed: usize,
    pub coding: usize,
    pub credentials: usize,
}

pub(super) fn heading(
    cx: &Cx,
    awards: &Achievements,
    motion: Option<Stateful<Div>>,
    open_awards: Act,
) -> Div {
    let narrow = viewport().columns(pt::RECORD_WIDTH, 2) == 1;
    let short = viewport().height < layout::COMPACT_HEIGHT;
    let compact = short && narrow;
    let achievement_label = if compact {
        format!("Awards {} / {}", awards.earned(), awards.total())
    } else {
        format!(
            "All achievements  ·  {} / {}",
            awards.earned(),
            awards.total()
        )
    };
    row()
        .flex_wrap()
        .gap(px(space::XS))
        .justify_between()
        .child(title(
            "Profile",
            if compact {
                ty::ROW_TITLE
            } else if short {
                ty::SECTION
            } else {
                ty::PAGE
            },
        ))
        .child(
            row()
                .flex_wrap()
                .items_center()
                .gap(px(look().space(if compact {
                    space::XS
                } else if narrow {
                    space::SM
                } else {
                    space::LG
                })))
                .when_some(motion, |v, motion| v.child(motion))
                .child(link(cx, &achievement_label, open_awards)),
        )
}

impl Identity {
    pub(super) fn render(
        self,
        avatar: impl FnOnce(f32) -> Div,
        emblem: Div,
        edit: Option<Div>,
    ) -> Div {
        let xp = self.xp;
        let level_number = achievements::level_for_xp(xp);
        let (_, league) = achievements::league_for_xp(xp);
        let progress = xp % XP_PER_LEVEL;
        let name = if self.name.trim().is_empty() {
            "Learner".to_owned()
        } else {
            self.name.clone()
        };
        let inner = viewport().inner();
        let stacked = inner < pt::FULL_PROFILE;
        let narrow = viewport().columns(pt::RECORD_WIDTH, 2) == 1;
        let short = viewport().height < layout::COMPACT_HEIGHT;
        let compact = short && narrow;
        let identity = row()
            .gap(px(look().space(if narrow { space::XS } else { space::MD })))
            .flex_1()
            .min_w_0()
            .child(
                div()
                    .flex_none()
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(colors().selected_edge))
                    .child(avatar(if compact {
                        mark::USER * 0.8
                    } else if short {
                        mark::USER
                    } else {
                        mark::PROFILE
                    })),
            )
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .child(
                        title(
                            name.clone(),
                            if compact {
                                ty::SMALL_TITLE
                            } else if short {
                                ty::ROW_TITLE
                            } else {
                                ty::SECTION
                            },
                        )
                        .truncate()
                        .id("profile-name")
                        .tooltip(move |w, cx| Tooltip::new(name.clone()).build(w, cx)),
                    )
                    .child(row().gap(px(space::XS)).child(emblem).child(txt(
                        league,
                        if compact { ty::META } else { ty::CONTROL },
                        colors().ink,
                    ))),
            );
        let level = col()
            .w(px(if narrow {
                pt::LEVEL_COMPACT
            } else {
                pt::LEVEL_WIDTH
            }))
            .flex_none()
            .gap(px(space::TINY))
            .child(
                row()
                    .flex_wrap()
                    .justify_between()
                    .child(title(
                        format!("Level {level_number}"),
                        if short {
                            ty::SMALL_TITLE
                        } else {
                            ty::ROW_TITLE
                        },
                    ))
                    .child(
                        txt(
                            format!("{xp} XP"),
                            if compact { ty::META } else { ty::CONTROL },
                            colors().accent,
                        )
                        .font_weight(FontWeight::BOLD),
                    ),
            )
            .child(goal_bar(
                "profile-level",
                "XP toward next level",
                progress,
                XP_PER_LEVEL,
                true,
            ))
            .when(!short, |v| {
                v.child(txt(
                    format!(
                        "{} XP to level {}",
                        XP_PER_LEVEL - progress,
                        level_number + 1
                    ),
                    ty::META,
                    colors().soft,
                ))
            });
        let phone = inner < 480.;
        let summary = if phone {
            col()
                .gap(px(space::SM))
                .child(identity.flex_none().w_full())
                .child(level.w_full())
        } else {
            row()
                .gap(px(look().space(if short || stacked {
                    space::SM
                } else {
                    space::XXL
                })))
                .child(identity)
                .child(level)
        };
        card()
            .bg(material::fill(Level::Hero))
            .px(px(look().space(if compact {
                space::SM
            } else if short {
                space::MD
            } else {
                space::LG
            })))
            .py(px(look().space(if short { space::XS } else { space::MD })))
            .gap(px(look().space(if compact {
                space::XS
            } else if short {
                space::SM
            } else {
                space::MD
            })))
            .child(summary)
            .child(rule())
            .child(stats(&self, short || phone))
            .when_some(edit, |v, edit| v.child(edit))
    }
}

pub(super) fn weekly_goal(cx: &Cx, goal: u8, choose: impl Fn(u8) -> Act) -> Div {
    card().p(px(look().space(space::MD))).child(
        col()
            .gap(px(space::SM))
            .child(title("Weekly study goal", ty::CARD_TITLE))
            .child(txt(
                if cfg!(target_family = "wasm") {
                    "Choose how many days to practice each week. Submit a correct answer to mark a study day."
                } else {
                    "Choose how many days to practice each week. Every submitted attempt counts."
                },
                ty::CONTROL,
                colors().soft,
            ))
            .child((1..=7).fold(row().flex_wrap().gap(px(space::XS)), |v, n| {
                v.child(button(
                    cx,
                    &format!("{n} {}", if n == 1 { "day" } else { "days" }),
                    "calendar",
                    choose(n),
                    goal == n,
                ))
            })),
    )
}

fn stats(p: &Identity, dense: bool) -> Div {
    let metrics = [
        ("flame", p.streak, "Current streak"),
        ("trophy", p.record, "Best streak"),
        ("graduation-cap", p.completed, "Exercises passed"),
        ("code-xml", p.coding, "Code challenges"),
        ("ribbon", p.credentials, "Certificates"),
    ];
    if dense {
        let cramped = viewport().inner() < 560.;
        let mut strip = row()
            .flex_wrap()
            .gap(px(look().space(if cramped {
                space::XS
            } else {
                space::SM
            })))
            .items_center()
            .when(cramped, |v| v.justify_between());
        for (symbol, n, label) in metrics {
            let label = if cramped {
                match label {
                    "Current streak" => "Streak",
                    "Best streak" => "Best",
                    "Exercises passed" => "Passed",
                    "Code challenges" => "Code",
                    "Certificates" => "Certs",
                    other => other,
                }
            } else {
                label
            };
            strip = strip.child(
                row()
                    .flex_none()
                    .items_center()
                    .gap(px(if cramped { space::TINY } else { space::XS }))
                    .child(insignia::badge(
                        symbol,
                        0,
                        insignia::Finish::Emblem,
                        f32::from(mark::MEDIUM),
                    ))
                    .child(material::number(
                        n.to_string(),
                        ty::SMALL_TITLE,
                        colors().ink,
                    ))
                    .child(txt(label, ty::LABEL, colors().soft)),
            );
        }
        return strip;
    }
    let compact = viewport().inner() < pt::FULL_PROFILE;
    let group =
        |indices: std::ops::Range<usize>| {
            let mut strip = row().gap(px(look().space(if compact {
                space::XS
            } else {
                space::MD
            })));
            for (position, index) in indices.enumerate() {
                if position > 0 {
                    strip = strip.child(
                        div()
                            .flex_none()
                            .w(px(layout::RULE))
                            .h(px(layout::ACTION))
                            .bg(rgb(colors().edge)),
                    );
                }
                let (symbol, n, label) = metrics[index];
                let value = if index < 2 {
                    count(n, "day", "days")
                } else {
                    n.to_string()
                };
                let text = txt(label, ty::META, colors().soft);
                let value = material::number(value, ty::CARD_TITLE, colors().ink);
                let icon =
                    insignia::badge(symbol, 0, insignia::Finish::Emblem, f32::from(mark::COURSE));
                let metric = if compact {
                    col()
                        .items_center()
                        .child(row().gap(px(space::XS)).child(icon).child(value))
                        .child(text.text_center())
                } else {
                    row()
                        .gap(px(space::SM))
                        .child(icon)
                        .child(col().child(value).child(text))
                };
                strip = strip.child(metric.flex_1().min_w_0().when(
                    look().modern() && !compact,
                    |v| {
                        v.p(px(space::SM))
                            .rounded(px(look().corner(radius::CONTROL)))
                            .bg(material::fill(Level::Well))
                            .border_1()
                            .border_color(rgb(colors().edge))
                    },
                ));
            }
            strip
        };
    if viewport().columns(pt::METRIC_WIDTH, metrics.len()) < metrics.len() {
        col()
            .gap(px(space::SM))
            .child(group(0..2))
            .child(group(2..metrics.len()))
    } else {
        group(0..metrics.len())
    }
}

fn heat(n: usize) -> u32 {
    pt::heat()[match n {
        0 => 0,
        1 => 1,
        2..=4 => 2,
        5..=9 => 3,
        _ => 4,
    }]
}

fn day_cell(day: CalendarDay, end: NaiveDate, index: usize, recorded: bool) -> Stateful<Div> {
    let date = day.date.format("%a, %b %-d, %Y");
    let label = if recorded {
        if day.submissions > 0 && day.passed == 0 {
            format!("{date}   ·   Practice recorded")
        } else {
            format!(
                "{date}   ·   {}",
                count(day.passed, "recorded pass", "recorded passes")
            )
        }
    } else {
        format!(
            "{date}   ·   {}   ·   {} passed",
            count(day.submissions, "submission", "submissions"),
            day.passed
        )
    };
    div()
        .id(("profile-day", index))
        .aria_label(label.clone())
        .w_full()
        .h(px(pt::CELL))
        .rounded(px(pt::CELL_RADIUS))
        .bg(rgb(heat(day.submissions)))
        .when(day.date == end, |v| {
            v.border_1().border_color(rgb(colors().accent))
        })
        .hover(|v| v.border_1().border_color(rgb(colors().ink)))
        .tooltip(move |window, cx| Tooltip::new(label.clone()).build(window, cx))
}

fn empty_activity(cx: &Cx, browse_courses: Act, recorded: bool) -> Div {
    let badge = row()
        .flex_none()
        .size(px(44.))
        .justify_center()
        .rounded_full()
        .bg(material::fill(Level::Well))
        .border_1()
        .border_color(rgb(colors().edge))
        .child(icon("calendar", mark::LARGE, colors().accent));
    let heading = title(
        if recorded {
            "No dated activity yet"
        } else {
            "No practice yet"
        },
        ty::SMALL_TITLE,
    );
    let guidance = txt(
        if recorded {
            "Pass an exercise to start a day-by-day record of your practice."
        } else {
            "Submit any exercise to start a day-by-day record of your practice."
        },
        ty::CONTROL,
        colors().soft,
    );
    let action = button(cx, "Browse courses", "book-open", browse_courses, true).flex_none();
    if viewport().inner() < 560. {
        col()
            .gap(px(space::XS))
            .child(row().gap(px(space::SM)).child(badge).child(heading))
            .child(guidance)
            .child(action)
    } else {
        row()
            .gap(px(look().space(space::MD)))
            .child(badge)
            .child(
                col()
                    .flex_1()
                    .min_w_0()
                    .gap(px(space::TINY))
                    .child(heading)
                    .child(guidance),
            )
            .child(action)
    }
    .py(px(space::XS))
}

#[derive(Clone, Copy, serde::Deserialize)]
pub(super) struct CalendarDay {
    pub date: NaiveDate,
    pub submissions: usize,
    pub passed: usize,
}

pub(super) fn calendar(days: &[CalendarDay], cx: &Cx, browse_courses: Act, recorded: bool) -> Div {
    let attempts = days.iter().map(|d| d.submissions).sum();
    let active = days.iter().filter(|d| d.submissions > 0).count();
    let panel = card()
        .px(px(look().space(space::LG)))
        .py(px(look().space(space::MD)))
        .gap(px(space::SM))
        .child(
            row()
                .flex_wrap()
                .gap(px(space::XS))
                .justify_between()
                .child(title("Study activity", ty::CARD_TITLE))
                .when(attempts > 0, |v| {
                    v.child(txt(
                        format!(
                            "{}   ·   {}",
                            if recorded {
                                count(attempts, "recorded submission", "recorded submissions")
                            } else {
                                count(attempts, "submission", "submissions")
                            },
                            count(active, "active day", "active days")
                        ),
                        ty::CONTROL,
                        colors().soft,
                    ))
                }),
        );
    if attempts == 0 {
        return panel.child(empty_activity(cx, browse_courses, recorded));
    }

    let start = days[0].date;
    let end = days[days.len() - 1].date;
    let offset = start.weekday().num_days_from_monday() as usize;
    let weeks = (days.len() + offset).div_ceil(7);
    let inset = look().space(space::LG);
    let available = viewport().inner() - 2. * (inset + layout::RULE) - pt::LABEL_WIDTH;
    let max_per_row = ((available + pt::CELL_GAP) / (pt::MIN_CELL_WIDTH + pt::CELL_GAP))
        .floor()
        .max(1.) as usize;
    let per_row = weeks.div_ceil(weeks.div_ceil(max_per_row));
    let rows = (0..weeks).step_by(per_row).map(|first| {
        calendar_row(
            days,
            end,
            offset,
            first..(first + per_row).min(weeks),
            recorded,
        )
    });
    let mut scale = row().flex_wrap().gap(px(space::SM)).child(txt(
        if recorded {
            "Recorded submissions per day"
        } else {
            "Submissions per day"
        },
        ty::LABEL,
        colors().soft,
    ));
    for (shade, label) in pt::heat().into_iter().zip(["0", "1", "2–4", "5–9", "10+"]) {
        scale = scale.child(
            row()
                .gap(px(space::TINY))
                .child(
                    div()
                        .size(px(pt::CELL))
                        .rounded(px(pt::CELL_RADIUS))
                        .bg(rgb(shade)),
                )
                .child(txt(label, ty::LABEL, colors().soft)),
        );
    }
    panel.children(rows).when(recorded, |panel| {
        panel.child(txt(
            "Cloud activity includes dated passes and reviews. Some local attempts are unavailable.",
            ty::META,
            colors().soft,
        ))
    }).child(
        row()
            .flex_wrap()
            .gap(px(space::XS))
            .justify_between()
            .child(txt(
                format!(
                    "{} – {}",
                    start.format("%b %-d, %Y"),
                    end.format("%b %-d, %Y")
                ),
                ty::META,
                colors().soft,
            ))
            .child(scale),
    )
}

// Offset and IDs stay relative to the first week of the rolling
// year, so splitting the chart never duplicates or reassigns a hover target.
fn calendar_row(
    days: &[CalendarDay],
    end: NaiveDate,
    offset: usize,
    weeks: std::ops::Range<usize>,
    recorded: bool,
) -> Div {
    let mut labels = col()
        .flex_none()
        .w(px(pt::LABEL_WIDTH))
        .gap(px(pt::CELL_GAP))
        .child(div().h(px(pt::MONTH_HEIGHT)));
    for weekday in ["Mon", "", "Wed", "", "Fri", "", "Sun"] {
        labels = labels.child(
            row()
                .h(px(pt::CELL))
                .child(txt(weekday, ty::LABEL, colors().soft)),
        );
    }
    let mut grid = div().flex().gap(px(pt::CELL_GAP)).child(labels);
    for week in weeks.clone() {
        let mut block = col().flex_1().min_w_0().gap(px(pt::CELL_GAP));
        let mut month = div().relative().h(px(pt::MONTH_HEIGHT));
        let mut cells = vec![];
        for weekday in 0..7 {
            let index = week * 7 + weekday;
            let day = index.checked_sub(offset).and_then(|i| days.get(i));
            if let Some(day) = day {
                // A month starting near the row edge has no room there.
                // Carry its name to the next row.
                let first = index == offset && day.date.day() <= 10;
                let carry = weeks.start > 0 && index == weeks.start * 7 && day.date.day() <= 15;
                if week + 2 < weeks.end && (day.date.day() == 1 || first || carry) {
                    month = month.child(
                        txt(day.date.format("%b").to_string(), ty::LABEL, colors().soft)
                            .absolute()
                            .left_0()
                            .top_0()
                            .w(px(pt::LABEL_WIDTH)),
                    );
                }
                cells.push(day_cell(*day, end, index, recorded).into_any_element());
            } else {
                cells.push(div().h(px(pt::CELL)).into_any_element());
            }
        }
        block = block.child(month).children(cells);
        grid = grid.child(block);
    }
    grid
}
